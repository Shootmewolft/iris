use std::collections::BTreeMap;

use iris_domain::document::BlockKind;
use iris_domain::language::LanguageCode;
use iris_domain::ports::{BlockTranslation, WriteError};

use crate::archive::Archive;
use crate::error::FormatError;
use crate::html::html_document;
use crate::markup::{BOOK_PROFILE, replace_markup_range, segment_markup, set_markup_language};
use crate::segment::{
    Segment, Target, locate_in_section, normalize_whitespace, plan_replacements, unknown,
};
use crate::xml::XmlDocument;

const CONTAINER_PART: &str = "META-INF/container.xml";
const ROOTFILE: &str = "rootfile";
const FULL_PATH: &str = "full-path";
const MANIFEST: &str = "manifest";
const SPINE: &str = "spine";
const ITEM: &str = "item";
const ITEM_REF: &str = "itemref";
const ID: &str = "id";
const HREF: &str = "href";
const ID_REF: &str = "idref";
const TITLE: &str = "title";
const LANGUAGE: &str = "language";
const PATH_SEPARATOR: char = '/';
const FRAGMENT: char = '#';
const PERCENT: u8 = b'%';
const PARENT_DIRECTORY: &str = "..";
const CURRENT_DIRECTORY: &str = ".";
const HEX_RADIX: u32 = 16;
const ESCAPE_LENGTH: usize = 3;

pub(crate) struct Book {
    archive: Archive,
    opf_path: String,
    pub(crate) title: Option<String>,
    pub(crate) chapters: Vec<String>,
}

pub(crate) fn open_book(bytes: Vec<u8>) -> Result<Book, FormatError> {
    let mut archive = Archive::open(bytes)?;
    let container = XmlDocument::parse(&archive.read_text(CONTAINER_PART)?)?;
    let opf_path = container
        .find(&|element| element.local_name() == ROOTFILE)
        .and_then(|element| element.attribute(FULL_PATH))
        .ok_or_else(|| FormatError::MissingPart(ROOTFILE.to_owned()))?;
    let opf = XmlDocument::parse(&archive.read_text(&opf_path)?)?;
    let title = opf
        .find(&|element| element.local_name() == TITLE)
        .map(|element| normalize_whitespace(&element.text()))
        .filter(|title| !title.is_empty());
    let manifest: BTreeMap<String, String> = opf
        .find(&|element| element.local_name() == MANIFEST)
        .map(|manifest| {
            manifest
                .elements()
                .filter(|item| item.local_name() == ITEM)
                .filter_map(|item| Some((item.attribute(ID)?, item.attribute(HREF)?)))
                .collect()
        })
        .unwrap_or_default();
    let base = opf_path
        .rsplit_once(PATH_SEPARATOR)
        .map(|(directory, _)| directory)
        .unwrap_or_default();
    let chapters: Vec<String> = opf
        .find(&|element| element.local_name() == SPINE)
        .map(|spine| {
            spine
                .elements()
                .filter(|item| item.local_name() == ITEM_REF)
                .filter_map(|item| manifest.get(&item.attribute(ID_REF)?))
                .map(|href| resolve(base, href))
                .filter(|path| archive.has(path))
                .collect()
        })
        .unwrap_or_default();
    if chapters.is_empty() {
        return Err(FormatError::MissingPart(SPINE.to_owned()));
    }
    Ok(Book {
        archive,
        opf_path,
        title,
        chapters,
    })
}

impl Book {
    pub(crate) fn chapter_image(
        &mut self,
        section: u32,
        figure: u32,
    ) -> Result<Option<Vec<u8>>, FormatError> {
        let chapter = usize::try_from(section)
            .ok()
            .and_then(|index| self.chapters.get(index))
            .ok_or(FormatError::SectionOutOfRange)?
            .clone();
        let target = self
            .chapter_segments(section)?
            .into_iter()
            .filter(|segment| segment.kind == BlockKind::Figure)
            .nth(usize::try_from(figure).map_err(|_| FormatError::SectionOutOfRange)?)
            .ok_or(FormatError::SectionOutOfRange)?
            .target;
        let Target::Image(source) = target else {
            return Ok(None);
        };
        let directory = chapter
            .rsplit_once(PATH_SEPARATOR)
            .map(|(directory, _)| directory)
            .unwrap_or_default();
        self.archive
            .read_bytes(&resolve(directory, &source))
            .map(Some)
    }

    pub(crate) fn chapter_segments(&mut self, section: u32) -> Result<Vec<Segment>, FormatError> {
        let path = usize::try_from(section)
            .ok()
            .and_then(|index| self.chapters.get(index))
            .ok_or(FormatError::SectionOutOfRange)?
            .clone();
        let source = self.archive.read_text(&path)?;
        let document = XmlDocument::parse(&source).unwrap_or_else(|_| html_document(&source));
        Ok(segment_markup(&document, &BOOK_PROFILE))
    }
}

pub(crate) fn write_epub(
    bytes: Vec<u8>,
    target: &LanguageCode,
    translations: &[BlockTranslation],
) -> Result<Vec<u8>, WriteError> {
    let mut book = open_book(bytes)?;
    let mut by_section: BTreeMap<u32, Vec<&BlockTranslation>> = BTreeMap::new();
    for translation in translations {
        by_section
            .entry(translation.section)
            .or_default()
            .push(translation);
    }
    let mut replacements = BTreeMap::new();
    for (section, entries) in by_section {
        let path = usize::try_from(section)
            .ok()
            .and_then(|index| book.chapters.get(index))
            .cloned();
        let Some(path) = path else {
            return Err(entries
                .first()
                .map_or(WriteError::Unsupported, |entry| unknown(entry)));
        };
        let mut document =
            XmlDocument::parse(&book.archive.read_text(&path)?).map_err(WriteError::from)?;
        let segments = segment_markup(&document, &BOOK_PROFILE);
        let located = locate_in_section(&segments, &entries)?;
        let plan = plan_replacements(&segments, &located)?;
        if plan.is_empty() {
            continue;
        }
        for (slot, text) in plan.iter().rev() {
            replace_markup_range(&mut document, slot, text, &BOOK_PROFILE);
        }
        set_markup_language(&mut document, target.as_str())?;
        replacements.insert(path, document.serialize()?);
    }
    let mut opf = XmlDocument::parse(&book.archive.read_text(&book.opf_path)?)?;
    if let Some(path) = opf.find_path(&|element| element.local_name() == LANGUAGE) {
        if let Some(language) = opf.element_mut(&path) {
            language.replace_text(target.as_str());
        }
        replacements.insert(book.opf_path.clone(), opf.serialize()?);
    }
    Ok(book.archive.rewrite(&replacements)?)
}

fn resolve(base: &str, href: &str) -> String {
    let href = href.split(FRAGMENT).next().unwrap_or_default();
    let decoded = percent_decode(href);
    let mut parts: Vec<&str> = base
        .split(PATH_SEPARATOR)
        .filter(|part| !part.is_empty())
        .collect();
    for part in decoded.split(PATH_SEPARATOR) {
        match part {
            "" | CURRENT_DIRECTORY => {}
            PARENT_DIRECTORY => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join(&PATH_SEPARATOR.to_string())
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let escaped = (bytes[index] == PERCENT)
            .then(|| bytes.get(index + 1..index + ESCAPE_LENGTH))
            .flatten()
            .and_then(|digits| std::str::from_utf8(digits).ok())
            .and_then(|digits| u8::from_str_radix(digits, HEX_RADIX).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                index += ESCAPE_LENGTH;
            }
            None => {
                out.push(bytes[index]);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spine_paths_resolve_against_the_package_directory() {
        assert_eq!(
            resolve("OEBPS", "text/ch%201.xhtml#top"),
            "OEBPS/text/ch 1.xhtml"
        );
        assert_eq!(resolve("OEBPS/content", "../ch1.xhtml"), "OEBPS/ch1.xhtml");
        assert_eq!(resolve("", "ch1.xhtml"), "ch1.xhtml");
    }
}
