-- Migration 6: the library holds each book's tags.
--
-- A tag is one `dc:subject` in the book's file. `position` keeps the
-- order of the record.
--
-- A book imported before this migration has subjects in its file that
-- the library never read, and an edit writes the record's tags over
-- them. `tags_pending` lists those books. `Library::open` reads the
-- subjects of each one into `book_tags` and deletes its row here, so a
-- book stays listed until its file has been read.

CREATE TABLE book_tags (
    book_id INTEGER NOT NULL REFERENCES books(id),
    position INTEGER NOT NULL,
    tag TEXT NOT NULL,
    PRIMARY KEY (book_id, position),
    UNIQUE (book_id, tag)
);

CREATE TABLE tags_pending (
    book_id INTEGER PRIMARY KEY REFERENCES books(id)
);

INSERT INTO tags_pending (book_id) SELECT id FROM books WHERE deleted_at IS NULL;
