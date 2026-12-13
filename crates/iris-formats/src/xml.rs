use quick_xml::events::{BytesCData, BytesRef, BytesStart, BytesText, Event};
use quick_xml::{Reader, Writer, XmlVersion};

use crate::error::FormatError;

const NAMED_ENTITIES: [(&str, &str); 6] = [
    ("amp", "&"),
    ("lt", "<"),
    ("gt", ">"),
    ("quot", "\""),
    ("apos", "'"),
    ("nbsp", "\u{a0}"),
];

pub(crate) enum Node {
    Element(Element),
    Text(BytesText<'static>),
    Reference(BytesRef<'static>),
    CData(BytesCData<'static>),
    Other(Event<'static>),
}

pub(crate) struct Element {
    pub(crate) start: BytesStart<'static>,
    pub(crate) children: Vec<Node>,
    pub(crate) self_closing: bool,
}

pub(crate) struct XmlDocument {
    pub(crate) nodes: Vec<Node>,
}

impl XmlDocument {
    pub(crate) fn parse(source: &str) -> Result<Self, FormatError> {
        let mut reader = Reader::from_str(source);
        let mut stack: Vec<Element> = Vec::new();
        let mut nodes = Vec::new();
        loop {
            let node = match reader.read_event()?.into_owned() {
                Event::Eof => break,
                Event::Start(start) => {
                    stack.push(Element {
                        start,
                        children: Vec::new(),
                        self_closing: false,
                    });
                    continue;
                }
                Event::End(_) => Node::Element(stack.pop().ok_or(FormatError::Unbalanced)?),
                Event::Empty(start) => Node::Element(Element {
                    start,
                    children: Vec::new(),
                    self_closing: true,
                }),
                Event::Text(text) => Node::Text(text),
                Event::GeneralRef(reference) => Node::Reference(reference),
                Event::CData(data) => Node::CData(data),
                other => Node::Other(other),
            };
            match stack.last_mut() {
                Some(parent) => parent.children.push(node),
                None => nodes.push(node),
            }
        }
        if !stack.is_empty() {
            return Err(FormatError::Unbalanced);
        }
        Ok(Self { nodes })
    }

    pub(crate) fn serialize(&self) -> Result<String, FormatError> {
        let mut writer = Writer::new(Vec::new());
        for node in &self.nodes {
            write_node(&mut writer, node)?;
        }
        String::from_utf8(writer.into_inner()).map_err(|_| FormatError::Encoding)
    }

    pub(crate) fn find_path(&self, predicate: &dyn Fn(&Element) -> bool) -> Option<Vec<usize>> {
        find_in(&self.nodes, predicate)
    }

    pub(crate) fn find(&self, predicate: &dyn Fn(&Element) -> bool) -> Option<&Element> {
        let path = self.find_path(predicate)?;
        self.element(&path)
    }

    pub(crate) fn element(&self, path: &[usize]) -> Option<&Element> {
        let (first, rest) = path.split_first()?;
        let mut current = as_element(self.nodes.get(*first)?)?;
        for index in rest {
            current = as_element(current.children.get(*index)?)?;
        }
        Some(current)
    }

    pub(crate) fn element_mut(&mut self, path: &[usize]) -> Option<&mut Element> {
        let (first, rest) = path.split_first()?;
        let mut current = as_element_mut(self.nodes.get_mut(*first)?)?;
        for index in rest {
            current = as_element_mut(current.children.get_mut(*index)?)?;
        }
        Some(current)
    }
}

fn find_in(nodes: &[Node], predicate: &dyn Fn(&Element) -> bool) -> Option<Vec<usize>> {
    for (index, node) in nodes.iter().enumerate() {
        let Node::Element(element) = node else {
            continue;
        };
        if predicate(element) {
            return Some(vec![index]);
        }
        if let Some(mut rest) = find_in(&element.children, predicate) {
            rest.insert(0, index);
            return Some(rest);
        }
    }
    None
}

fn as_element(node: &Node) -> Option<&Element> {
    match node {
        Node::Element(element) => Some(element),
        _ => None,
    }
}

fn as_element_mut(node: &mut Node) -> Option<&mut Element> {
    match node {
        Node::Element(element) => Some(element),
        _ => None,
    }
}

fn write_node(writer: &mut Writer<Vec<u8>>, node: &Node) -> Result<(), FormatError> {
    match node {
        Node::Element(element) => {
            if element.self_closing && element.children.is_empty() {
                writer.write_event(Event::Empty(element.start.borrow()))?;
            } else {
                writer.write_event(Event::Start(element.start.borrow()))?;
                for child in &element.children {
                    write_node(writer, child)?;
                }
                writer.write_event(Event::End(element.start.to_end()))?;
            }
        }
        Node::Text(text) => writer.write_event(Event::Text(text.borrow()))?,
        Node::Reference(reference) => writer.write_event(Event::GeneralRef(reference.borrow()))?,
        Node::CData(data) => writer.write_event(Event::CData(data.borrow()))?,
        Node::Other(event) => writer.write_event(event.borrow())?,
    }
    Ok(())
}

impl Node {
    pub(crate) fn text(value: &str) -> Node {
        Node::Text(BytesText::new(value).into_owned())
    }

    pub(crate) fn as_element(&self) -> Option<&Element> {
        as_element(self)
    }

    pub(crate) fn as_element_mut(&mut self) -> Option<&mut Element> {
        as_element_mut(self)
    }

    pub(crate) fn character_data(&self) -> Option<String> {
        match self {
            Node::Text(text) => Some(text.xml10_content().into_owned()),
            Node::CData(data) => Some(data.xml10_content().into_owned()),
            Node::Reference(reference) => Some(resolve_reference(reference)),
            _ => None,
        }
    }
}

fn resolve_reference(reference: &BytesRef<'_>) -> String {
    if let Ok(Some(character)) = reference.resolve_char_ref() {
        return character.to_string();
    }
    let name = reference.xml10_content();
    NAMED_ENTITIES
        .iter()
        .find(|(entity, _)| *entity == name)
        .map(|(_, value)| (*value).to_owned())
        .unwrap_or_default()
}

impl Element {
    pub(crate) fn new(name: &str) -> Element {
        Element {
            start: BytesStart::new(name.to_owned()),
            children: Vec::new(),
            self_closing: false,
        }
    }

    pub(crate) fn empty(name: &str) -> Element {
        Element {
            start: BytesStart::new(name.to_owned()),
            children: Vec::new(),
            self_closing: true,
        }
    }

    pub(crate) fn with_attribute(mut self, name: &str, value: &str) -> Element {
        self.start.push_attribute((name, value));
        self
    }

    pub(crate) fn with_child(mut self, child: Node) -> Element {
        self.children.push(child);
        self
    }

    pub(crate) fn is(&self, qualified: &str) -> bool {
        self.start.name().as_ref() == qualified
    }

    pub(crate) fn local_name(&self) -> String {
        self.start.local_name().as_ref().to_ascii_lowercase()
    }

    pub(crate) fn attribute(&self, qualified: &str) -> Option<String> {
        self.start
            .attributes()
            .flatten()
            .find(|attribute| attribute.key.as_ref() == qualified)
            .and_then(|attribute| {
                attribute
                    .normalized_value(XmlVersion::Implicit1_0)
                    .ok()
                    .map(|value| value.into_owned())
            })
    }

    pub(crate) fn set_attribute(
        &mut self,
        qualified: &str,
        value: &str,
    ) -> Result<(), FormatError> {
        let name = self.start.name().as_ref().to_owned();
        let mut start = BytesStart::new(name);
        let mut replaced = false;
        for attribute in self.start.attributes() {
            let attribute = attribute?;
            if attribute.key.as_ref() == qualified {
                start.push_attribute((qualified, value));
                replaced = true;
            } else {
                start.push_attribute(attribute);
            }
        }
        if !replaced {
            start.push_attribute((qualified, value));
        }
        self.start = start;
        Ok(())
    }

    pub(crate) fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(Node::as_element)
    }

    pub(crate) fn child(&self, qualified: &str) -> Option<&Element> {
        self.elements().find(|element| element.is(qualified))
    }

    pub(crate) fn child_mut(&mut self, qualified: &str) -> Option<&mut Element> {
        self.children
            .iter_mut()
            .filter_map(Node::as_element_mut)
            .find(|element| element.is(qualified))
    }

    pub(crate) fn text(&self) -> String {
        let mut out = String::new();
        collect_text(&self.children, &mut out);
        out
    }

    pub(crate) fn replace_text(&mut self, value: &str) {
        self.children = vec![Node::text(value)];
        self.self_closing = false;
    }
}

fn collect_text(nodes: &[Node], out: &mut String) {
    for node in nodes {
        match node {
            Node::Element(element) => collect_text(&element.children, out),
            other => {
                if let Some(text) = other.character_data() {
                    out.push_str(&text);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn untouched_document_serializes_to_the_same_markup() {
        let source = "<?xml version=\"1.0\"?><a x=\"1\"><b/>t &amp; <![CDATA[c]]><!-- k --></a>";
        let document = XmlDocument::parse(source).expect("parse");
        assert_eq!(document.serialize().expect("serialize"), source);
    }

    #[test]
    fn text_resolves_entities_and_character_references() {
        let document = XmlDocument::parse("<a>x &amp; &#233;&nbsp;y</a>").expect("parse");
        let root = document.element(&[0]).expect("root");
        assert_eq!(root.text(), "x & é\u{a0}y");
    }

    #[test]
    fn unbalanced_markup_is_rejected() {
        assert!(XmlDocument::parse("<a><b></a>").is_err());
    }
}
