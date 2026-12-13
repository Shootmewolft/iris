CREATE TABLE notes (
    id INTEGER PRIMARY KEY,
    document_id INTEGER NOT NULL REFERENCES documents (id) ON DELETE CASCADE,
    section_ordinal INTEGER NOT NULL,
    block_position INTEGER NOT NULL,
    target TEXT NOT NULL,
    side TEXT,
    span_start INTEGER,
    span_end INTEGER,
    quote TEXT,
    color TEXT,
    body TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);

CREATE INDEX notes_by_block ON notes (document_id, section_ordinal, block_position);

CREATE TABLE background_translations (
    document_id INTEGER PRIMARY KEY REFERENCES documents (id) ON DELETE CASCADE,
    status TEXT NOT NULL,
    requested_at INTEGER NOT NULL
);

CREATE TABLE block_search (
    block_id INTEGER PRIMARY KEY REFERENCES blocks (id) ON DELETE CASCADE,
    folded TEXT NOT NULL
);

CREATE TABLE translation_search (
    text_hash BLOB NOT NULL,
    source_lang TEXT NOT NULL,
    target_lang TEXT NOT NULL,
    engine_id TEXT NOT NULL,
    prompt_version INTEGER NOT NULL,
    glossary_hash BLOB NOT NULL,
    folded TEXT NOT NULL,
    PRIMARY KEY (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash),
    FOREIGN KEY (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash)
        REFERENCES translations (text_hash, source_lang, target_lang, engine_id, prompt_version, glossary_hash)
        ON DELETE CASCADE
) WITHOUT ROWID;

CREATE TABLE edit_search (
    document_id INTEGER NOT NULL,
    text_hash BLOB NOT NULL,
    target_lang TEXT NOT NULL,
    folded TEXT NOT NULL,
    PRIMARY KEY (document_id, text_hash, target_lang),
    FOREIGN KEY (document_id, text_hash, target_lang)
        REFERENCES user_edits (document_id, text_hash, target_lang) ON DELETE CASCADE
) WITHOUT ROWID;

CREATE TABLE search_state (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    backfilled INTEGER NOT NULL
);

INSERT INTO search_state (id, backfilled) VALUES (1, 0);
