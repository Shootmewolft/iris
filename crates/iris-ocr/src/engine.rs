use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};

use iris_domain::language::LanguageCode;
use iris_domain::library::RenderedPage;
use iris_domain::ocr::{ImageSize, OcrLine, OcrPage, OcrWord, PixelRect};
use iris_domain::ports::{OcrEngine, OcrError};
use ocrs::{ImageSource, OcrEngineParams, TextItem, TextLine};
use rten::Model;
use rten_tensor::NdTensor;
use rten_tensor::prelude::*;

use crate::decode::decode_png;

pub const DETECTION_MODEL_FILE: &str = "text-detection.onnx";
pub const RECOGNITION_MODEL_FILE: &str = "text-recognition.onnx";

pub struct OcrsEngine {
    model_dir: PathBuf,
    loaded: Mutex<Option<Arc<ocrs::OcrEngine>>>,
}

impl OcrsEngine {
    pub fn new(model_dir: impl Into<PathBuf>) -> Self {
        Self {
            model_dir: model_dir.into(),
            loaded: Mutex::new(None),
        }
    }

    pub fn model_dir(&self) -> &Path {
        &self.model_dir
    }

    fn detection_path(&self) -> PathBuf {
        self.model_dir.join(DETECTION_MODEL_FILE)
    }

    fn recognition_path(&self) -> PathBuf {
        self.model_dir.join(RECOGNITION_MODEL_FILE)
    }

    fn engine(&self) -> Result<Arc<ocrs::OcrEngine>, OcrError> {
        let mut loaded = self.loaded.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(engine) = loaded.as_ref() {
            return Ok(Arc::clone(engine));
        }
        if !self.is_available() {
            return Err(OcrError::ModelsMissing);
        }
        let detection_model =
            Model::load_file(self.detection_path()).map_err(|_| OcrError::ModelsMissing)?;
        let recognition_model =
            Model::load_file(self.recognition_path()).map_err(|_| OcrError::ModelsMissing)?;
        let engine = ocrs::OcrEngine::new(OcrEngineParams {
            detection_model: Some(detection_model),
            recognition_model: Some(recognition_model),
            ..Default::default()
        })
        .map_err(|_| OcrError::ModelsMissing)?;
        let engine = Arc::new(engine);
        *loaded = Some(Arc::clone(&engine));
        Ok(engine)
    }
}

impl OcrEngine for OcrsEngine {
    fn kind(&self) -> iris_domain::ocr::OcrEngineKind {
        iris_domain::ocr::OcrEngineKind::Ocrs
    }

    fn is_available(&self) -> bool {
        self.detection_path().is_file() && self.recognition_path().is_file()
    }

    fn recognize(
        &self,
        page: &RenderedPage,
        _language: Option<&LanguageCode>,
    ) -> Result<OcrPage, OcrError> {
        let image = decode_png(&page.png)?;
        let engine = self.engine()?;
        let source = ImageSource::from_bytes(&image.pixels, (image.width, image.height))
            .map_err(|_| OcrError::InvalidImage)?;
        let input = engine
            .prepare_input(source)
            .map_err(|_| OcrError::Recognition)?;
        let text_probability = engine
            .detect_text_pixels(&input)
            .map_err(|_| OcrError::Recognition)?;
        let word_rects = engine
            .detect_words(&input)
            .map_err(|_| OcrError::Recognition)?;
        let line_rects = engine.find_text_lines(&input, &word_rects);
        let lines = engine
            .recognize_text(&input, &line_rects)
            .map_err(|_| OcrError::Recognition)?
            .into_iter()
            .flatten()
            .map(|line| to_line(&line, &text_probability))
            .filter(|line| !line.words.is_empty())
            .collect();
        Ok(OcrPage {
            image: ImageSize {
                width_px: image.width,
                height_px: image.height,
            },
            lines,
        })
    }
}

fn to_line(line: &TextLine, text_probability: &NdTensor<f32, 2>) -> OcrLine {
    OcrLine {
        words: line
            .words()
            .map(|word| {
                let rect = word.bounding_rect();
                let bounds = PixelRect {
                    x: rect.left() as f32,
                    y: rect.top() as f32,
                    width: rect.width() as f32,
                    height: rect.height() as f32,
                };
                OcrWord {
                    text: word.to_string(),
                    confidence: peak_probability(text_probability, &bounds),
                    bounds,
                }
            })
            .collect(),
    }
}

fn peak_probability(text_probability: &NdTensor<f32, 2>, bounds: &PixelRect) -> f32 {
    let [height, width] = text_probability.shape();
    let left = (bounds.x.max(0.0) as usize).min(width);
    let top = (bounds.y.max(0.0) as usize).min(height);
    let right = (bounds.right().max(0.0) as usize).min(width);
    let bottom = (bounds.bottom().max(0.0) as usize).min(height);
    (top..bottom)
        .flat_map(|y| (left..right).map(move |x| (y, x)))
        .map(|(y, x)| text_probability[[y, x]])
        .fold(0.0, f32::max)
}
