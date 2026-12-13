mod decode;
mod engine;
mod tesseract;

pub use engine::{DETECTION_MODEL_FILE, OcrsEngine, RECOGNITION_MODEL_FILE};
pub use tesseract::{
    TESSERACT_FALLBACK_LANGUAGE, TESSERACT_PROGRAM, TesseractEngine, parse_language_list,
    parse_tsv, tesseract_language,
};
