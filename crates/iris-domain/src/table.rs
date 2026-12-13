use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::document::{has_translatable_words, is_url};
use crate::engine::{EngineDescriptor, EngineKind, Tier};

const HEADER_ROWS_KEY: &str = "header_rows";
const ROWS_KEY: &str = "rows";
const TEXT_KEY: &str = "text";
const ROW_PREFIX: char = 'r';
const COLUMN_PREFIX: char = 'c';
const CELL_SEPARATOR: &str = "\t";
const ROW_SEPARATOR: &str = "\n";
const REQUEST_OPEN: &str = "{\n";
const REQUEST_CLOSE: &str = "\n}";
const REQUEST_ENTRY_SEPARATOR: &str = ",\n";
const REQUEST_KEY_SEPARATOR: &str = ": ";
const EMPTY_REQUEST: &str = "{}";
const CODE_FENCE: &str = "```";
const MAX_UNIT_LETTERS: usize = 3;
const MAX_FORMULA_WORD_LETTERS: usize = 3;
const CODE_MARKERS: [&str; 13] = [
    "::", "->", "=>", "_", "(", ")", "{", "}", "[", "]", "<", ";", "#",
];
const FORMULA_OPERATORS: [char; 16] = [
    '=', '+', '^', '<', '>', '≤', '≥', '≠', '±', '×', '÷', '∑', '∫', '√', '≈', '∈',
];
const DOT: char = '.';
const CONTROL_LIMIT: u32 = 0x20;
const SURROGATE_HIGH: std::ops::RangeInclusive<u32> = 0xD800..=0xDBFF;
const SURROGATE_LOW: std::ops::RangeInclusive<u32> = 0xDC00..=0xDFFF;
const SURROGATE_BASE: u32 = 0x10000;
const SURROGATE_SHIFT: u32 = 10;
const HEX_RADIX: u32 = 16;
const UNICODE_ESCAPE_DIGITS: usize = 4;
const DECIMAL_RADIX: u32 = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableCell {
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TableGrid {
    pub header_rows: usize,
    pub rows: Vec<Vec<TableCell>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellId {
    pub row: usize,
    pub column: usize,
}

impl CellId {
    pub fn label(&self) -> String {
        format!(
            "{ROW_PREFIX}{}{COLUMN_PREFIX}{}",
            self.row + 1,
            self.column + 1
        )
    }

    pub fn parse(label: &str) -> Option<CellId> {
        let lowered = label.trim().to_lowercase();
        let rest = lowered.strip_prefix(ROW_PREFIX)?;
        let (row, column) = rest.split_once(COLUMN_PREFIX)?;
        let row: usize = parse_label_number(row)?;
        let column: usize = parse_label_number(column)?;
        Some(CellId {
            row: row.checked_sub(1)?,
            column: column.checked_sub(1)?,
        })
    }
}

fn parse_label_number(text: &str) -> Option<usize> {
    if text.is_empty() || !text.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("table grid is not valid JSON")]
pub struct TableFormatError;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TableShapeError {
    #[error("table response is not a JSON object of cell texts")]
    Unparsable,
    #[error("table response misses cell {}", .0.label())]
    MissingCell(CellId),
    #[error("table response has unexpected cell {0}")]
    UnexpectedCell(String),
    #[error("table response repeats cell {}", .0.label())]
    DuplicateCell(CellId),
    #[error("table response leaves cell {} empty", .0.label())]
    EmptyCell(CellId),
}

impl TableGrid {
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        out.push('{');
        push_json_string(&mut out, HEADER_ROWS_KEY);
        let _ = write!(out, ":{},", self.header_rows);
        push_json_string(&mut out, ROWS_KEY);
        out.push_str(":[");
        for (row_index, row) in self.rows.iter().enumerate() {
            if row_index > 0 {
                out.push(',');
            }
            out.push('[');
            for (cell_index, cell) in row.iter().enumerate() {
                if cell_index > 0 {
                    out.push(',');
                }
                out.push('{');
                push_json_string(&mut out, TEXT_KEY);
                out.push(':');
                push_json_string(&mut out, &cell.text);
                out.push('}');
            }
            out.push(']');
        }
        out.push_str("]}");
        out
    }

    pub fn from_json(text: &str) -> Result<TableGrid, TableFormatError> {
        let value = parse_json(text).ok_or(TableFormatError)?;
        grid_from_value(value).ok_or(TableFormatError)
    }
}

fn grid_from_value(value: JsonValue) -> Option<TableGrid> {
    let JsonValue::Object(fields) = value else {
        return None;
    };
    let mut header_rows = None;
    let mut rows = None;
    for (key, field) in fields {
        match (key.as_str(), field) {
            (HEADER_ROWS_KEY, JsonValue::Number(count)) if header_rows.is_none() => {
                header_rows = Some(count);
            }
            (ROWS_KEY, JsonValue::Array(items)) if rows.is_none() => {
                rows = Some(
                    items
                        .into_iter()
                        .map(row_from_value)
                        .collect::<Option<Vec<_>>>()?,
                );
            }
            _ => return None,
        }
    }
    Some(TableGrid {
        header_rows: header_rows?,
        rows: rows?,
    })
}

fn row_from_value(value: JsonValue) -> Option<Vec<TableCell>> {
    let JsonValue::Array(items) = value else {
        return None;
    };
    items.into_iter().map(cell_from_value).collect()
}

fn cell_from_value(value: JsonValue) -> Option<TableCell> {
    let JsonValue::Object(fields) = value else {
        return None;
    };
    let mut fields = fields.into_iter();
    match (fields.next(), fields.next()) {
        (Some((key, JsonValue::String(text))), None) if key == TEXT_KEY => Some(TableCell { text }),
        _ => None,
    }
}

pub fn cell_is_copied(text: &str) -> bool {
    let trimmed = text.trim();
    trimmed.is_empty()
        || !trimmed.chars().any(char::is_alphabetic)
        || is_url(trimmed)
        || is_number_with_unit(trimmed)
        || is_code_like(trimmed)
        || is_formula_like(trimmed)
}

fn is_number_with_unit(text: &str) -> bool {
    let letters = text.chars().filter(|ch| ch.is_alphabetic()).count();
    let letter_runs = text
        .split(|ch: char| !ch.is_alphabetic())
        .filter(|run| !run.is_empty())
        .count();
    text.chars().any(|ch| ch.is_ascii_digit()) && letters <= MAX_UNIT_LETTERS && letter_runs <= 1
}

fn is_code_like(text: &str) -> bool {
    if text.chars().any(char::is_whitespace) {
        return false;
    }
    CODE_MARKERS.iter().any(|marker| text.contains(marker)) || has_inner_dot(text)
}

fn has_inner_dot(text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    chars.windows(3).any(|window| {
        window[1] == DOT && window[0].is_alphanumeric() && window[2].is_alphanumeric()
    })
}

fn is_formula_like(text: &str) -> bool {
    text.contains(FORMULA_OPERATORS)
        && text
            .split(|ch: char| !ch.is_alphabetic())
            .all(|word| word.chars().count() <= MAX_FORMULA_WORD_LETTERS)
}

fn cell_is_translatable(text: &str) -> bool {
    !cell_is_copied(text) && has_translatable_words(text)
}

pub fn translatable_cells(grid: &TableGrid) -> Vec<(CellId, String)> {
    grid.rows
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells
                .iter()
                .enumerate()
                .filter(|(_, cell)| cell_is_translatable(&cell.text))
                .map(move |(column, cell)| (CellId { row, column }, cell.text.clone()))
        })
        .collect()
}

pub fn grid_is_translatable(grid: &TableGrid) -> bool {
    grid.rows
        .iter()
        .flatten()
        .any(|cell| cell_is_translatable(&cell.text))
}

pub fn table_request_text(grid: &TableGrid) -> String {
    let entries: Vec<String> = translatable_cells(grid)
        .into_iter()
        .map(|(id, text)| {
            let mut entry = String::new();
            push_json_string(&mut entry, &id.label());
            entry.push_str(REQUEST_KEY_SEPARATOR);
            push_json_string(&mut entry, &text);
            entry
        })
        .collect();
    if entries.is_empty() {
        return EMPTY_REQUEST.to_owned();
    }
    format!(
        "{REQUEST_OPEN}{}{REQUEST_CLOSE}",
        entries.join(REQUEST_ENTRY_SEPARATOR)
    )
}

pub fn apply_table_response(
    grid: &TableGrid,
    response: &str,
) -> Result<TableGrid, TableShapeError> {
    let Some(JsonValue::Object(fields)) = parse_json(strip_code_fence(response)) else {
        return Err(TableShapeError::Unparsable);
    };
    let mut translations = Vec::with_capacity(fields.len());
    for (key, value) in fields {
        let JsonValue::String(text) = value else {
            return Err(TableShapeError::Unparsable);
        };
        let id = CellId::parse(&key).ok_or(TableShapeError::UnexpectedCell(key))?;
        translations.push((id, text));
    }
    apply_cell_translations(grid, translations)
}

pub fn apply_cell_translations(
    grid: &TableGrid,
    translations: Vec<(CellId, String)>,
) -> Result<TableGrid, TableShapeError> {
    let expected: BTreeSet<CellId> = translatable_cells(grid)
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let mut seen = BTreeSet::new();
    let mut translated = grid.clone();
    for (id, text) in translations {
        if !expected.contains(&id) {
            return Err(TableShapeError::UnexpectedCell(id.label()));
        }
        if !seen.insert(id) {
            return Err(TableShapeError::DuplicateCell(id));
        }
        if text.trim().is_empty() {
            return Err(TableShapeError::EmptyCell(id));
        }
        if let Some(cell) = translated
            .rows
            .get_mut(id.row)
            .and_then(|row| row.get_mut(id.column))
        {
            cell.text = text;
        }
    }
    match expected.difference(&seen).next() {
        Some(missing) => Err(TableShapeError::MissingCell(*missing)),
        None => Ok(translated),
    }
}

pub fn translates_tables_cell_by_cell(engine: &EngineDescriptor) -> bool {
    engine.kind == EngineKind::Basic || engine.tier == Some(Tier::Basic)
}

pub fn table_plain_text(grid: &TableGrid) -> String {
    grid.rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|cell| cell.text.as_str())
                .collect::<Vec<_>>()
                .join(CELL_SEPARATOR)
        })
        .collect::<Vec<_>>()
        .join(ROW_SEPARATOR)
}

fn strip_code_fence(response: &str) -> &str {
    let trimmed = response.trim();
    let Some(opened) = trimmed.strip_prefix(CODE_FENCE) else {
        return trimmed;
    };
    let body = opened
        .split_once(ROW_SEPARATOR)
        .map_or(opened, |(_, body)| body);
    body.trim_end().strip_suffix(CODE_FENCE).unwrap_or(body)
}

fn push_json_string(out: &mut String, text: &str) {
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            control if u32::from(control) < CONTROL_LIMIT => {
                let _ = write!(out, "\\u{:04x}", u32::from(control));
            }
            other => out.push(other),
        }
    }
    out.push('"');
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum JsonValue {
    Object(Vec<(String, JsonValue)>),
    Array(Vec<JsonValue>),
    String(String),
    Number(usize),
}

fn parse_json(text: &str) -> Option<JsonValue> {
    let mut reader = JsonReader {
        chars: text.chars().collect(),
        position: 0,
    };
    let value = reader.value()?;
    reader.skip_whitespace();
    (reader.position == reader.chars.len()).then_some(value)
}

struct JsonReader {
    chars: Vec<char>,
    position: usize,
}

impl JsonReader {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.position).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.position += 1;
        Some(ch)
    }

    fn skip_whitespace(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.position += 1;
        }
    }

    fn expect(&mut self, expected: char) -> Option<()> {
        self.skip_whitespace();
        (self.next()? == expected).then_some(())
    }

    fn value(&mut self) -> Option<JsonValue> {
        self.skip_whitespace();
        match self.peek()? {
            '{' => self.object(),
            '[' => self.array(),
            '"' => self.string().map(JsonValue::String),
            digit if digit.is_ascii_digit() => self.number(),
            _ => None,
        }
    }

    fn object(&mut self) -> Option<JsonValue> {
        self.expect('{')?;
        let mut fields = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some('}') {
            self.position += 1;
            return Some(JsonValue::Object(fields));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.expect(':')?;
            fields.push((key, self.value()?));
            self.skip_whitespace();
            match self.next()? {
                ',' => continue,
                '}' => return Some(JsonValue::Object(fields)),
                _ => return None,
            }
        }
    }

    fn array(&mut self) -> Option<JsonValue> {
        self.expect('[')?;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(']') {
            self.position += 1;
            return Some(JsonValue::Array(items));
        }
        loop {
            items.push(self.value()?);
            self.skip_whitespace();
            match self.next()? {
                ',' => continue,
                ']' => return Some(JsonValue::Array(items)),
                _ => return None,
            }
        }
    }

    fn number(&mut self) -> Option<JsonValue> {
        let mut value: usize = 0;
        while let Some(digit) = self.peek().and_then(|ch| ch.to_digit(DECIMAL_RADIX)) {
            self.position += 1;
            value = value
                .checked_mul(usize::try_from(DECIMAL_RADIX).ok()?)?
                .checked_add(usize::try_from(digit).ok()?)?;
        }
        Some(JsonValue::Number(value))
    }

    fn string(&mut self) -> Option<String> {
        if self.next()? != '"' {
            return None;
        }
        let mut text = String::new();
        loop {
            match self.next()? {
                '"' => return Some(text),
                '\\' => text.push(self.escape()?),
                control if u32::from(control) < CONTROL_LIMIT => return None,
                other => text.push(other),
            }
        }
    }

    fn escape(&mut self) -> Option<char> {
        match self.next()? {
            '"' => Some('"'),
            '\\' => Some('\\'),
            '/' => Some('/'),
            'b' => Some('\u{8}'),
            'f' => Some('\u{c}'),
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            'u' => self.unicode_escape(),
            _ => None,
        }
    }

    fn unicode_escape(&mut self) -> Option<char> {
        let first = self.hex_code()?;
        if !SURROGATE_HIGH.contains(&first) {
            return char::from_u32(first);
        }
        if self.next()? != '\\' || self.next()? != 'u' {
            return None;
        }
        let second = self.hex_code()?;
        if !SURROGATE_LOW.contains(&second) {
            return None;
        }
        char::from_u32(
            SURROGATE_BASE
                + ((first - SURROGATE_HIGH.start()) << SURROGATE_SHIFT)
                + (second - SURROGATE_LOW.start()),
        )
    }

    fn hex_code(&mut self) -> Option<u32> {
        let mut code = 0;
        for _ in 0..UNICODE_ESCAPE_DIGITS {
            code = code * HEX_RADIX + self.next()?.to_digit(HEX_RADIX)?;
        }
        Some(code)
    }
}
