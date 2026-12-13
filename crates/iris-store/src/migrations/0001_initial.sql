CREATE TABLE documents (
    id INTEGER PRIMARY KEY,
    content_hash BLOB NOT NULL UNIQUE,
    format TEXT NOT NULL,
    title TEXT,
    path TEXT NOT NULL,
    section_kind TEXT NOT NULL,
    section_count INTEGER NOT NULL,
    source_lang TEXT,
    target_lang TEXT NOT NULL,
    opened_at INTEGER NOT NULL
);

CREATE INDEX documents_by_opened_at ON documents (opened_at DESC);

CREATE TABLE document_state (
    document_id INTEGER PRIMARY KEY REFERENCES documents (id) ON DELETE CASCADE,
    last_section INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE TABLE sections (
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    ordinal INTEGER NOT NULL,
    extractor_version INTEGER NOT NULL,
    PRIMARY KEY (document_id, ordinal)
) WITHOUT ROWID;

CREATE TABLE blocks (
    id INTEGER PRIMARY KEY,
    document_id INTEGER NOT NULL,
    section_ordinal INTEGER NOT NULL,
    position INTEGER NOT NULL,
    kind TEXT NOT NULL,
    source_text TEXT NOT NULL,
    text_hash BLOB NOT NULL,
    rect_x REAL,
    rect_y REAL,
    rect_width REAL,
    rect_height REAL,
    table_grid TEXT,
    UNIQUE (document_id, section_ordinal, position),
    FOREIGN KEY (document_id, section_ordinal)
        REFERENCES sections (document_id, ordinal) ON DELETE CASCADE
);

CREATE INDEX blocks_by_text_hash ON blocks (text_hash);

CREATE TABLE translations (
    text_hash BLOB NOT NULL,
    source_lang TEXT NOT NULL,
    target_lang TEXT NOT NULL,
    engine_id TEXT NOT NULL,
    prompt_version INTEGER NOT NULL,
    glossary_hash BLOB NOT NULL,
    text TEXT NOT NULL,
    tier TEXT,
    created_at INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    PRIMARY KEY (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash)
) WITHOUT ROWID;

CREATE TABLE user_edits (
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    text_hash BLOB NOT NULL,
    target_lang TEXT NOT NULL,
    text TEXT NOT NULL,
    edited_at INTEGER NOT NULL,
    PRIMARY KEY (document_id, text_hash, target_lang)
) WITHOUT ROWID;

CREATE TABLE glossary_terms (
    scope TEXT NOT NULL,
    source_lang TEXT NOT NULL,
    target_lang TEXT NOT NULL,
    term TEXT NOT NULL,
    rendering TEXT NOT NULL,
    translation TEXT,
    PRIMARY KEY (scope, source_lang, target_lang, term)
) WITHOUT ROWID;
