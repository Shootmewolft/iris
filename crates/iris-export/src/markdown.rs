use iris_domain::book::{BookBlock, BookIr, ExportLayout};
use iris_domain::document::BlockKind;
use iris_domain::ports::ExportError;
use iris_domain::table::TableGrid;

use crate::content::{
    Item, column_count, data_url, is_verbatim, items, original_of, padded_row, prose,
    shown_original, table, validate_images, verbatim,
};

const BOOK_HEADING: &str = "# ";
const CHAPTER_HEADING: &str = "## ";
const SECTION_HEADING: &str = "### ";
const LIST_MARKER: &str = "- ";
const LIST_CONTINUATION: &str = "\\\n  ";
const QUOTE_MARKER: &str = "> ";
const QUOTE_SEPARATOR: &str = ">";
const EMPHASIS: &str = "*";
const BLOCK_SEPARATOR: &str = "\n\n";
const LINE_BREAK: &str = "\n";
const BACKTICK: char = '`';
const MIN_FENCE_LENGTH: usize = 3;
const ESCAPE: char = '\\';
const ESCAPED_EVERYWHERE: [char; 13] = [
    '\\', '`', '*', '_', '[', ']', '<', '>', '|', '~', '&', '#', '$',
];
const ESCAPED_AT_START: [char; 3] = ['-', '+', '='];
const ORDERED_LIST_DELIMITERS: [char; 2] = ['.', ')'];
const CELL_OPEN: &str = "| ";
const CELL_SEPARATOR: &str = " | ";
const CELL_CLOSE: &str = " |";
const DELIMITER_CELL: &str = "---";
const IMAGE_OPEN: &str = "![";
const IMAGE_MIDDLE: &str = "](";
const IMAGE_CLOSE: &str = ")";

pub fn render(book: &BookIr, layout: ExportLayout) -> Result<String, ExportError> {
    validate_images(book)?;
    let mut parts = vec![format!("{BOOK_HEADING}{}", escape(&prose(&book.title)))];
    if let Some(author) = &book.author {
        parts.push(emphasized(author));
    }
    for chapter in &book.chapters {
        if let Some(title) = &chapter.title {
            parts.push(format!("{CHAPTER_HEADING}{}", escape(&prose(&title.text))));
            if let Some(original) = shown_original(title.distinct_original(), layout) {
                parts.push(emphasized(original));
            }
        }
        for item in items(&chapter.blocks) {
            match item {
                Item::List(list) => parts.push(list_markdown(&list, layout)),
                Item::Single(block) => parts.extend(block_markdown(block, layout)),
            }
        }
    }
    let mut document = parts.join(BLOCK_SEPARATOR);
    document.push_str(LINE_BREAK);
    Ok(document)
}

fn list_markdown(list: &[&BookBlock], layout: ExportLayout) -> String {
    list.iter()
        .map(|block| {
            let mut line = format!("{LIST_MARKER}{}", escape(&prose(&block.text)));
            if let Some(original) = original_of(block, layout) {
                line.push_str(LIST_CONTINUATION);
                line.push_str(&emphasized(original));
            }
            line
        })
        .collect::<Vec<_>>()
        .join(LINE_BREAK)
}

fn block_markdown(block: &BookBlock, layout: ExportLayout) -> Vec<String> {
    let original = original_of(block, layout);
    match block.kind {
        BlockKind::Quote => vec![quote_markdown(&block.text, original)],
        BlockKind::Table => table_block_markdown(block, original),
        kind if is_verbatim(kind) => {
            let mut parts = vec![fenced(&block.text)];
            parts.extend(original.map(fenced));
            parts
        }
        _ => {
            let mut parts = Vec::new();
            if let Some(image) = &block.image {
                parts.push(format!(
                    "{IMAGE_OPEN}{}{IMAGE_MIDDLE}{}{IMAGE_CLOSE}",
                    escape(&prose(&block.text)),
                    data_url(image)
                ));
            }
            let text = prose(&block.text);
            if !text.is_empty() {
                let prefix = if block.kind == BlockKind::Heading {
                    SECTION_HEADING
                } else {
                    ""
                };
                let shown = if block.untranslated && prefix.is_empty() {
                    emphasized(&text)
                } else {
                    escape(&text)
                };
                parts.push(format!("{prefix}{shown}"));
            }
            parts.extend(original.map(emphasized));
            parts
        }
    }
}

fn quote_markdown(text: &str, original: Option<&str>) -> String {
    let mut quote = format!("{QUOTE_MARKER}{}", escape(&prose(text)));
    if let Some(original) = original {
        quote.push_str(LINE_BREAK);
        quote.push_str(QUOTE_SEPARATOR);
        quote.push_str(LINE_BREAK);
        quote.push_str(QUOTE_MARKER);
        quote.push_str(&emphasized(original));
    }
    quote
}

fn table_block_markdown(block: &BookBlock, original: Option<&str>) -> Vec<String> {
    let Some(grid) = table(&block.text) else {
        let mut parts = vec![escape(&prose(&block.text))];
        parts.extend(original.map(emphasized));
        return parts;
    };
    let mut parts = vec![pipe_table(&grid, |cell| escape(&prose(cell)))];
    if let Some(original) = original {
        match table(original) {
            Some(original_grid) => parts.push(pipe_table(&original_grid, emphasized_cell)),
            None => parts.push(emphasized(original)),
        }
    }
    parts
}

fn pipe_table(grid: &TableGrid, cell: impl Fn(&str) -> String) -> String {
    let columns = column_count(grid);
    let header_rows = grid.header_rows.min(grid.rows.len());
    let header = match grid.rows.first() {
        Some(first) if header_rows > 0 => pipe_row(padded_row(first, columns), &cell),
        _ => pipe_row(vec![""; columns], &cell),
    };
    let delimiter = pipe_row(vec![DELIMITER_CELL; columns], |text| text.to_owned());
    let body_start = usize::from(header_rows > 0);
    let mut lines = vec![header, delimiter];
    lines.extend(
        grid.rows
            .iter()
            .skip(body_start)
            .map(|row| pipe_row(padded_row(row, columns), &cell)),
    );
    lines.join(LINE_BREAK)
}

fn pipe_row(cells: Vec<&str>, cell: impl Fn(&str) -> String) -> String {
    let rendered: Vec<String> = cells.into_iter().map(cell).collect();
    format!("{CELL_OPEN}{}{CELL_CLOSE}", rendered.join(CELL_SEPARATOR))
}

fn emphasized_cell(text: &str) -> String {
    let text = prose(text);
    if text.is_empty() {
        text
    } else {
        emphasized(&text)
    }
}

fn emphasized(text: &str) -> String {
    format!("{EMPHASIS}{}{EMPHASIS}", escape(&prose(text)))
}

fn fenced(text: &str) -> String {
    let content = verbatim(text);
    let longest_run = content
        .split(|ch| ch != BACKTICK)
        .map(str::len)
        .max()
        .unwrap_or_default();
    let fence = BACKTICK
        .to_string()
        .repeat((longest_run + 1).max(MIN_FENCE_LENGTH));
    format!("{fence}{LINE_BREAK}{content}{LINE_BREAK}{fence}")
}

fn escape(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    let ordered_marker = ordered_list_marker_end(text);
    for (index, ch) in text.char_indices() {
        let at_start = index == 0 && ESCAPED_AT_START.contains(&ch);
        if ESCAPED_EVERYWHERE.contains(&ch) || at_start || Some(index) == ordered_marker {
            escaped.push(ESCAPE);
        }
        escaped.push(ch);
    }
    escaped
}

fn ordered_list_marker_end(text: &str) -> Option<usize> {
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let next = text[digits..].chars().next()?;
    (digits > 0 && ORDERED_LIST_DELIMITERS.contains(&next)).then_some(digits)
}
