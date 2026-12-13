CREATE TABLE retired_ids (
    name TEXT PRIMARY KEY,
    max_id INTEGER NOT NULL
);

INSERT INTO retired_ids (name, max_id) SELECT 'documents', COALESCE(MAX(id), 0) FROM documents;
INSERT INTO retired_ids (name, max_id) SELECT 'blocks', COALESCE(MAX(id), 0) FROM blocks;

CREATE TRIGGER retire_document_id AFTER DELETE ON documents
BEGIN
    UPDATE retired_ids SET max_id = MAX(max_id, OLD.id) WHERE name = 'documents';
END;

CREATE TRIGGER retire_block_id AFTER DELETE ON blocks
BEGIN
    UPDATE retired_ids SET max_id = MAX(max_id, OLD.id) WHERE name = 'blocks';
END;
