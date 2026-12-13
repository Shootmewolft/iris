use quick_xml::events::BytesStart;
use scraper::Html;

use crate::markup::{PAGE_PROFILE, markup_title, segment_markup};
use crate::plain::decode_text;
use crate::segment::Segment;
use crate::xml::{Element, Node, XmlDocument};

pub(crate) struct HtmlPage {
    pub(crate) title: Option<String>,
    pub(crate) segments: Vec<Segment>,
}

pub(crate) fn read_html(bytes: &[u8]) -> HtmlPage {
    let document = html_document(&decode_text(bytes));
    HtmlPage {
        title: markup_title(&document),
        segments: segment_markup(&document, &PAGE_PROFILE),
    }
}

pub(crate) fn html_document(source: &str) -> XmlDocument {
    let parsed = Html::parse_document(source);
    XmlDocument {
        nodes: parsed.tree.root().children().filter_map(convert).collect(),
    }
}

fn convert(node: ego_tree::NodeRef<'_, scraper::Node>) -> Option<Node> {
    match node.value() {
        scraper::Node::Element(element) => {
            let mut start = BytesStart::new(element.name().to_owned());
            for (name, value) in element.attrs() {
                start.push_attribute((name, value));
            }
            Some(Node::Element(Element {
                start,
                children: node.children().filter_map(convert).collect(),
                self_closing: false,
            }))
        }
        scraper::Node::Text(text) => Some(Node::text(text)),
        _ => None,
    }
}
