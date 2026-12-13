use iris_app::background::BackgroundProgress;
use iris_app::notes::{DraftTarget, NoteDraft, NoteView, Placement};
use iris_app::search::{SearchHit, SearchResults};
use iris_domain::library::{BlockId, DocumentId};
use iris_domain::notes::{HighlightColor, NoteTarget, Span, TextSide};
use iris_domain::ports::BackgroundStatus;
use iris_domain::search::{MatchSide, SearchScope, Snippet};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::dto::DocumentDto;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum HighlightColorDto {
    Violet,
    Amber,
    Gray,
}

impl From<HighlightColor> for HighlightColorDto {
    fn from(color: HighlightColor) -> Self {
        match color {
            HighlightColor::Violet => Self::Violet,
            HighlightColor::Amber => Self::Amber,
            HighlightColor::Gray => Self::Gray,
        }
    }
}

impl From<HighlightColorDto> for HighlightColor {
    fn from(color: HighlightColorDto) -> Self {
        match color {
            HighlightColorDto::Violet => Self::Violet,
            HighlightColorDto::Amber => Self::Amber,
            HighlightColorDto::Gray => Self::Gray,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum TextSideDto {
    Translation,
    Original,
}

impl From<TextSide> for TextSideDto {
    fn from(side: TextSide) -> Self {
        match side {
            TextSide::Translation => Self::Translation,
            TextSide::Original => Self::Original,
        }
    }
}

impl From<TextSideDto> for TextSide {
    fn from(side: TextSideDto) -> Self {
        match side {
            TextSideDto::Translation => Self::Translation,
            TextSideDto::Original => Self::Original,
        }
    }
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum DraftTargetDto {
    Paragraph,
    Passage {
        side: TextSideDto,
        start: u32,
        end: u32,
        quote: String,
        color: HighlightColorDto,
    },
}

#[derive(Debug, Clone, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NoteDraftDto {
    pub section: u32,
    pub block_id: i64,
    pub target: DraftTargetDto,
    pub text: String,
}

impl From<NoteDraftDto> for NoteDraft {
    fn from(draft: NoteDraftDto) -> Self {
        Self {
            section: draft.section,
            block_id: BlockId(draft.block_id),
            target: match draft.target {
                DraftTargetDto::Paragraph => DraftTarget::Paragraph,
                DraftTargetDto::Passage {
                    side,
                    start,
                    end,
                    quote,
                    color,
                } => DraftTarget::Passage {
                    side: side.into(),
                    span: Span { start, end },
                    quote,
                    color: color.into(),
                },
            },
            text: draft.text,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum NoteTargetDto {
    Paragraph,
    Passage {
        side: TextSideDto,
        start: u32,
        end: u32,
        quote: String,
        color: HighlightColorDto,
    },
}

impl From<&NoteTarget> for NoteTargetDto {
    fn from(target: &NoteTarget) -> Self {
        match target {
            NoteTarget::Paragraph => Self::Paragraph,
            NoteTarget::Passage { anchor, color } => Self::Passage {
                side: anchor.side.into(),
                start: anchor.span.start,
                end: anchor.span.end,
                quote: anchor.quote.clone(),
                color: (*color).into(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum PlacementDto {
    Paragraph,
    Anchored {
        side: TextSideDto,
        start: u32,
        end: u32,
        moved: bool,
    },
    Orphaned,
}

impl From<Placement> for PlacementDto {
    fn from(placement: Placement) -> Self {
        match placement {
            Placement::Paragraph => Self::Paragraph,
            Placement::Anchored { side, span, moved } => Self::Anchored {
                side: side.into(),
                start: span.start,
                end: span.end,
                moved,
            },
            Placement::Orphaned => Self::Orphaned,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    pub id: i64,
    pub section: u32,
    pub block_order: u32,
    pub block_id: Option<i64>,
    pub target: NoteTargetDto,
    pub text: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub placement: PlacementDto,
    pub excerpt: Option<String>,
}

impl From<&NoteView> for NoteDto {
    fn from(view: &NoteView) -> Self {
        Self {
            id: view.note.id.0,
            section: view.note.block.section,
            block_order: view.note.block.order,
            block_id: view.block_id.map(|id| id.0),
            target: (&view.note.target).into(),
            text: view.note.text.clone(),
            created_at: view.note.created_at.0,
            updated_at: view.note.updated_at.0,
            placement: view.placement.into(),
            excerpt: view.excerpt.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Type)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum SearchScopeDto {
    Document { document_id: i64 },
    Library,
}

impl From<SearchScopeDto> for SearchScope {
    fn from(scope: SearchScopeDto) -> Self {
        match scope {
            SearchScopeDto::Document { document_id } => Self::Document(DocumentId(document_id)),
            SearchScopeDto::Library => Self::Library,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum MatchSideDto {
    Original,
    Translation,
}

impl From<MatchSide> for MatchSideDto {
    fn from(side: MatchSide) -> Self {
        match side {
            MatchSide::Original => Self::Original,
            MatchSide::Translation => Self::Translation,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SnippetDto {
    pub before: String,
    pub matched: String,
    pub after: String,
    pub clipped_start: bool,
    pub clipped_end: bool,
}

impl From<&Snippet> for SnippetDto {
    fn from(snippet: &Snippet) -> Self {
        Self {
            before: snippet.before.clone(),
            matched: snippet.matched.clone(),
            after: snippet.after.clone(),
            clipped_start: snippet.clipped_start,
            clipped_end: snippet.clipped_end,
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchHitDto {
    pub document: DocumentDto,
    pub section: u32,
    pub block_id: i64,
    pub side: MatchSideDto,
    pub snippet: SnippetDto,
}

impl From<&SearchHit> for SearchHitDto {
    fn from(hit: &SearchHit) -> Self {
        Self {
            document: (&hit.document).into(),
            section: hit.section,
            block_id: hit.block_id.0,
            side: hit.side.into(),
            snippet: (&hit.snippet).into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchResultsDto {
    pub hits: Vec<SearchHitDto>,
    pub indexed_sections: u32,
    pub total_sections: u32,
}

impl From<&SearchResults> for SearchResultsDto {
    fn from(results: &SearchResults) -> Self {
        Self {
            hits: results.hits.iter().map(Into::into).collect(),
            indexed_sections: results.coverage.indexed_sections,
            total_sections: results.coverage.total_sections,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum BackgroundStatusDto {
    Running,
    Paused,
    Completed,
}

impl From<BackgroundStatus> for BackgroundStatusDto {
    fn from(status: BackgroundStatus) -> Self {
        match status {
            BackgroundStatus::Running => Self::Running,
            BackgroundStatus::Paused => Self::Paused,
            BackgroundStatus::Completed => Self::Completed,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundProgressDto {
    pub document_id: i64,
    pub status: BackgroundStatusDto,
    pub translated: u32,
    pub total: u32,
}

impl From<BackgroundProgress> for BackgroundProgressDto {
    fn from(progress: BackgroundProgress) -> Self {
        Self {
            document_id: progress.document_id.0,
            status: progress.status.into(),
            translated: progress.translated,
            total: progress.total,
        }
    }
}
