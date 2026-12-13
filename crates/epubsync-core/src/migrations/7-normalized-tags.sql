-- Migration 7: every tag is in lower case with dashes.
--
-- The rows in `book_tags` from before this migration hold the subjects as
-- the files spell them. The rule that makes a tag lives in the app and
-- not in SQL, so this migration deletes the rows and lists every book in
-- `tags_pending`. `Library::open` then reads each file's subjects again
-- and stores them in the new form.

DELETE FROM book_tags;

INSERT OR IGNORE INTO tags_pending (book_id) SELECT id FROM books WHERE deleted_at IS NULL;
