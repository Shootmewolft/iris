use iris_domain::document::BlockKind;
use iris_domain::table::{TableCell, TableGrid};
use pulldown_cmark::{Event, MetadataBlockKind, Options, Parser, Tag, TagEnd};

use crate::plain::decode_text;
use crate::segment::{Segment, Target, empty_cell, pad_rows};

const TITLE_KEY: &str = "title:";
const QUOTES: [char; 2] = ['"', '\''];
const LINE_BREAK: char = '\n';
const SPACE: char = ' ';

pub(crate) struct MarkdownDocument {
    pub(crate) title: Option<String>,
    pub(crate) segments: Vec<Segment>,
}

#[derive(Default)]
struct Builder {
    segments: Vec<Segment>,
    containers: Vec<BlockKind>,
    buffer: String,
    buffer_kind: Option<BlockKind>,
    code: Option<String>,
    metadata: Option<String>,
    title: Option<String>,
    table: Option<TableBuilder>,
    skipped_depth: usize,
}

#[derive(Default)]
struct TableBuilder {
    header_rows: usize,
    rows: Vec<Vec<TableCell>>,
    cell: String,
}

pub(crate) fn read_markdown(bytes: &[u8]) -> MarkdownDocument {
    let text = decode_text(bytes);
    let options = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_MATH
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut builder = Builder::default();
    for event in Parser::new_ext(&text, options) {
        builder.event(event);
    }
    builder.flush();
    MarkdownDocument {
        title: builder.title,
        segments: builder.segments,
    }
}

impl Builder {
    fn context(&self) -> BlockKind {
        self.containers
            .last()
            .copied()
            .unwrap_or(BlockKind::Paragraph)
    }

    fn event(&mut self, event: Event<'_>) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(text) | Event::Code(text) | Event::InlineMath(text) => self.text(&text),
            Event::SoftBreak => self.text(&SPACE.to_string()),
            Event::HardBreak => self.text(&LINE_BREAK.to_string()),
            Event::DisplayMath(text) => {
                self.flush();
                self.push_fixed(BlockKind::Formula, text.trim().to_owned());
            }
            Event::Rule => self.flush(),
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>) {
        match tag {
            Tag::Heading { .. } => self.open(BlockKind::Heading),
            Tag::Paragraph => {
                let kind = self.context();
                self.open(kind);
            }
            Tag::BlockQuote(_) => {
                self.flush();
                self.containers.push(BlockKind::Quote);
            }
            Tag::Item => {
                self.flush();
                self.containers.push(BlockKind::ListItem);
                self.buffer_kind = Some(BlockKind::ListItem);
            }
            Tag::FootnoteDefinition(_) => {
                self.flush();
                self.containers.push(BlockKind::Footnote);
            }
            Tag::List(_) => self.flush(),
            Tag::CodeBlock(_) => {
                self.flush();
                self.code = Some(String::new());
            }
            Tag::MetadataBlock(MetadataBlockKind::YamlStyle) => {
                self.metadata = Some(String::new());
            }
            Tag::Table(_) => {
                self.flush();
                self.table = Some(TableBuilder::default());
            }
            Tag::TableRow | Tag::TableHead => {
                if let Some(table) = &mut self.table {
                    table.rows.push(Vec::new());
                }
            }
            Tag::TableCell => {
                if let Some(table) = &mut self.table {
                    table.cell.clear();
                }
            }
            Tag::Image { .. } | Tag::HtmlBlock | Tag::MetadataBlock(_) => self.skipped_depth += 1,
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Heading(_) | TagEnd::Paragraph => self.flush(),
            TagEnd::BlockQuote(_) | TagEnd::Item | TagEnd::FootnoteDefinition => {
                self.flush();
                self.containers.pop();
                self.buffer_kind = self
                    .containers
                    .last()
                    .copied()
                    .filter(|kind| *kind == BlockKind::ListItem);
            }
            TagEnd::CodeBlock => {
                if let Some(code) = self.code.take() {
                    self.push_fixed(BlockKind::Code, code.trim_end().to_owned());
                }
            }
            TagEnd::MetadataBlock(MetadataBlockKind::YamlStyle) => {
                if let Some(metadata) = self.metadata.take() {
                    self.title = yaml_title(&metadata);
                }
            }
            TagEnd::TableHead => {
                if let Some(table) = &mut self.table {
                    table.header_rows += 1;
                }
            }
            TagEnd::TableCell => {
                if let Some(table) = &mut self.table {
                    let text = table.cell.trim().to_owned();
                    if let Some(row) = table.rows.last_mut() {
                        row.push(TableCell { text });
                    }
                }
            }
            TagEnd::Table => {
                if let Some(mut table) = self.table.take() {
                    pad_rows(&mut table.rows, &empty_cell());
                    let grid = TableGrid {
                        header_rows: table.header_rows,
                        rows: table.rows,
                    };
                    self.push_fixed(BlockKind::Table, grid.to_json());
                }
            }
            TagEnd::Image | TagEnd::HtmlBlock | TagEnd::MetadataBlock(_) => {
                self.skipped_depth = self.skipped_depth.saturating_sub(1);
            }
            _ => {}
        }
    }

    fn open(&mut self, kind: BlockKind) {
        self.flush();
        self.buffer_kind = Some(kind);
    }

    fn text(&mut self, text: &str) {
        if let Some(metadata) = &mut self.metadata {
            metadata.push_str(text);
        } else if let Some(code) = &mut self.code {
            code.push_str(text);
        } else if self.skipped_depth == 0 {
            self.push_inline(text);
        }
    }

    fn push_inline(&mut self, text: &str) {
        if let Some(table) = &mut self.table {
            table.cell.push_str(text);
        } else {
            if self.buffer_kind.is_none() {
                self.buffer_kind = Some(self.context());
            }
            self.buffer.push_str(text);
        }
    }

    fn flush(&mut self) {
        let text = self.buffer.trim().to_owned();
        self.buffer.clear();
        let kind = self.buffer_kind.take().unwrap_or_else(|| self.context());
        if !text.is_empty() {
            self.push_fixed(kind, text);
        }
    }

    fn push_fixed(&mut self, kind: BlockKind, text: String) {
        if !text.trim().is_empty() {
            self.segments.push(Segment {
                kind,
                text,
                target: Target::Fixed,
            });
        }
    }
}

fn yaml_title(metadata: &str) -> Option<String> {
    metadata.lines().find_map(|line| {
        let value = line.trim().strip_prefix(TITLE_KEY)?;
        let value = value.trim().trim_matches(QUOTES).trim();
        (!value.is_empty()).then(|| value.to_owned())
    })
}
