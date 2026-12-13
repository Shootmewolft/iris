use iris_app::study::{
    DocumentGlossary, GlossaryChange, GlossaryEntry, Retranslation, TermDraft, TermRef, TermScope,
};
use iris_domain::glossary::Rendering;
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TermScopeDto {
    Global,
    Document,
}

impl From<TermScope> for TermScopeDto {
    fn from(scope: TermScope) -> Self {
        match scope {
            TermScope::Global => Self::Global,
            TermScope::Document => Self::Document,
        }
    }
}

impl From<TermScopeDto> for TermScope {
    fn from(scope: TermScopeDto) -> Self {
        match scope {
            TermScopeDto::Global => Self::Global,
            TermScopeDto::Document => Self::Document,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RenderingDto {
    Translate { text: String },
    KeepOriginal,
}

impl From<&Rendering> for RenderingDto {
    fn from(rendering: &Rendering) -> Self {
        match rendering {
            Rendering::Translate(text) => Self::Translate { text: text.clone() },
            Rendering::KeepOriginal => Self::KeepOriginal,
        }
    }
}

impl From<RenderingDto> for Rendering {
    fn from(rendering: RenderingDto) -> Self {
        match rendering {
            RenderingDto::Translate { text } => Self::Translate(text),
            RenderingDto::KeepOriginal => Self::KeepOriginal,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryEntryDto {
    pub source: String,
    pub rendering: RenderingDto,
    pub scope: TermScopeDto,
    pub paragraphs: u32,
    pub overridden: bool,
}

impl From<&GlossaryEntry> for GlossaryEntryDto {
    fn from(entry: &GlossaryEntry) -> Self {
        Self {
            source: entry.term.source().to_owned(),
            rendering: entry.term.rendering().into(),
            scope: entry.scope.into(),
            paragraphs: entry.paragraphs,
            overridden: entry.overridden,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DocumentGlossaryDto {
    pub source_lang: String,
    pub target_lang: String,
    pub entries: Vec<GlossaryEntryDto>,
}

impl From<&DocumentGlossary> for DocumentGlossaryDto {
    fn from(glossary: &DocumentGlossary) -> Self {
        Self {
            source_lang: glossary.pair.source.as_str().to_owned(),
            target_lang: glossary.pair.target.as_str().to_owned(),
            entries: glossary.entries.iter().map(Into::into).collect(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TermRefDto {
    pub scope: TermScopeDto,
    pub source: String,
}

impl From<TermRefDto> for TermRef {
    fn from(reference: TermRefDto) -> Self {
        Self {
            scope: reference.scope.into(),
            source: reference.source,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct TermDraftDto {
    pub scope: TermScopeDto,
    pub source: String,
    pub rendering: RenderingDto,
    pub replacing: Option<TermRefDto>,
}

impl From<TermDraftDto> for TermDraft {
    fn from(draft: TermDraftDto) -> Self {
        Self {
            scope: draft.scope.into(),
            source: draft.source,
            rendering: draft.rendering.into(),
            replacing: draft.replacing.map(Into::into),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct GlossaryChangeDto {
    pub requeued: u32,
}

impl From<GlossaryChange> for GlossaryChangeDto {
    fn from(change: GlossaryChange) -> Self {
        Self {
            requeued: change.requeued,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RetranslationDto {
    pub text: String,
    pub engine: String,
}

impl From<Retranslation> for RetranslationDto {
    fn from(retranslation: Retranslation) -> Self {
        Self {
            text: retranslation.text,
            engine: retranslation.engine.as_str().to_owned(),
        }
    }
}
