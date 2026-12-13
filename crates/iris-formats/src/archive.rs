use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

use crate::error::FormatError;

const MAX_PART_BYTES: u64 = 64 * 1024 * 1024;
const BYTE_ORDER_MARK: char = '\u{feff}';

pub(crate) struct Archive {
    zip: ZipArchive<Cursor<Vec<u8>>>,
}

impl Archive {
    pub(crate) fn open(bytes: Vec<u8>) -> Result<Self, FormatError> {
        Ok(Self {
            zip: ZipArchive::new(Cursor::new(bytes))?,
        })
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.zip.index_for_name(name).is_some()
    }

    pub(crate) fn read_bytes(&mut self, name: &str) -> Result<Vec<u8>, FormatError> {
        if !self.has(name) {
            return Err(FormatError::MissingPart(name.to_owned()));
        }
        let file = self.zip.by_name(name)?;
        let mut bytes = Vec::new();
        file.take(MAX_PART_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PART_BYTES {
            return Err(FormatError::PartTooLarge(name.to_owned()));
        }
        Ok(bytes)
    }

    pub(crate) fn read_text(&mut self, name: &str) -> Result<String, FormatError> {
        self.read_optional_text(name)?
            .ok_or_else(|| FormatError::MissingPart(name.to_owned()))
    }

    pub(crate) fn read_optional_text(&mut self, name: &str) -> Result<Option<String>, FormatError> {
        if !self.has(name) {
            return Ok(None);
        }
        let file = self.zip.by_name(name)?;
        let mut bytes = Vec::new();
        file.take(MAX_PART_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_PART_BYTES {
            return Err(FormatError::PartTooLarge(name.to_owned()));
        }
        let text = String::from_utf8(bytes).map_err(|_| FormatError::Encoding)?;
        Ok(Some(
            text.strip_prefix(BYTE_ORDER_MARK)
                .map(str::to_owned)
                .unwrap_or(text),
        ))
    }

    pub(crate) fn rewrite(
        &mut self,
        replacements: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, FormatError> {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for index in 0..self.zip.len() {
            let file = self.zip.by_index_raw(index)?;
            let name = file.name()?.into_owned();
            match replacements.get(&name) {
                Some(content) => {
                    let mut options =
                        SimpleFileOptions::default().compression_method(file.compression());
                    if let Some(modified) = file.last_modified() {
                        options = options.last_modified_time(modified);
                    }
                    drop(file);
                    writer.start_file(name, options)?;
                    writer.write_all(content.as_bytes())?;
                }
                None => writer.raw_copy_file(file)?,
            }
        }
        Ok(writer.finish()?.into_inner())
    }
}
