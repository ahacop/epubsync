# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Toolchain

`cargo` and `go` come from the Nix dev shell. An `.envrc` in the repo root
that holds `use flake` loads that shell through direnv, so the tools are on
`PATH` and the commands below run as written. Without direnv, prefix each
command with `nix develop -c`, or enter `nix develop` first. The `just`
recipes do this on their own.

The first build compiles the Go shim in `kepub-shim/` with
`go build -buildmode=c-archive` and links it statically. The shim's
dependencies are vendored, so the build needs no network. Go is a build
dependency only: CI fails if the binary links a Go or kepubify shared
library.

## Commands

```sh
cargo test --locked                        # what CI runs
cargo test -p epubsync-core --test kobo_db # one test file
cargo test -p epubsync-epub splice::       # unit tests by module path
cargo test -p epubsync-cli syncs_to        # tests by name substring
cargo clippy --workspace
cargo fmt
just cli list                              # run the CLI from the tree
just app                                   # run the viewer
nix build && nix build .#app               # the release packages
just release 0.1.8                         # bump, tag, push, update the tap
```

Integration tests live in each crate's `tests/`. The `epubsync-epub` unit
tests live next to the code in `src/<module>/tests.rs`.

## Crates

The workspace has four crates in one dependency direction:

- `epubsync-epub` reads and writes EPUB files. `Epub` is the whole
  interface. Nothing above it sees the zip, the OPF, or the XML.
- `epubsync-core` holds the library, the device layer, the sync, the Kobo
  device, the config, and the kepubify FFI.
- `epubsync-cli` (binary `epubsync`) and `epubsync-app` (binary
  `epubsync-app`) sit on top of core. Both import, edit, and remove
  books, and both sync to the Kobo.

### epubsync-epub

`opf.rs` parses the OPF and records the byte range of each element the app
owns (title, creators, series, publisher, description, subjects, word
count, reading ease). `splice.rs` writes a record back by replacing only
those ranges. Tags are the `dc:subject` elements, and `splice.rs` matches
them by value: a tag that stays keeps its element, a tag that goes takes
its element and the metas that refine it, and a new tag is inserted after
the last subject. `metadata::normalize_tag` gives the one form a tag has:
lower case, a dash for each run of characters that are not letters or
digits, and no apostrophe. `metadata::clean_tags` puts a tag list in that
form and drops the empty and repeated ones. `opf.rs` puts a subject's
value in the same form, so the tag `optimism-fiction` matches the subject
"Optimism -- Fiction" and an edit keeps that element as written.
A meta belongs to one owned element: a subject does not list a meta that
a creator, the series, or an earlier subject with the same id holds.
`archive.rs` rebuilds the zip with the OPF entry replaced and copies every
other entry raw. Together they make an edit keep every byte the app does
not own. The crate's doc comment lists the publisher quirks the parser
absorbs. Add a new quirk there when you handle one.

The `fixtures` feature exposes `fixtures.rs`, which builds EPUBs in memory
from an OPF string. Other crates' tests import it as
`epubsync_epub::fixtures`. The CLI tests build their own zip because they
run the binary.

### epubsync-core

A library is one folder: `<id>.kepub.epub` per book, `library.sqlite`, and a
`lock` file. `Library::open` takes an exclusive file lock and holds it until
the `Library` drops, so a command and the viewer never run at once. It then
runs the migrations in `src/migrations/*.sql` through `rusqlite_migration`,
which tracks them with `PRAGMA user_version`. A schema change is a new
numbered file. Never edit an existing one.

Each book row has a `revision`. `edit` adds 1 to it and then writes the
record into the file. The `sent` table holds the revision last sent per
book per device. `device::plan` is pure: it takes the book revisions, the
ids on the device, and the `sent` rows, and returns the actions. `sync.rs`
runs plan, gate, apply, row update, and read back in that order, and
updates `sent` after each book so an interrupted sync resumes.

Progress read back from a device goes into `progress_history`, one row
per change a sync sees, and the `progress` view selects the newest row
per book per device. A history row's `finished_at` is the `last_read` of
the first row that reads as finished, copied to every later row and
replaced when the status turns finished again. `sync::next_row` is the
pure rule that decides whether a read adds a row and what its
`finished_at` is.

`book_tags` holds a book's tags in record order. A book imported before
that table existed is listed in `tags_pending`, and `Library::fill_tags`,
which `Library::open` calls, reads the subjects of each listed book's
file into `book_tags` and takes it off the list. Without that, the first
edit of such a book would write an empty tag list over the file's
subjects. Migration 7 deletes the `book_tags` rows and lists every book
again, because rows from before it hold tags as the files spell them. A
book whose file does not open stays listed. `Library::edit`
of a listed book reads the file's subjects, puts them before the
record's tags, and takes the book off the list.

`cover.rs` holds the `Cover` enum and `thumbnail`, which decodes a cover
and re-encodes it as a JPEG that fits in 480 by 480 pixels. The `covers`
table holds one row per book: `state` names the variant, `image` holds
the thumbnail bytes, and `detail` holds the text of a fault. `CHECK`
lines make every other shape an error. A book with no row is
`Cover::Unknown`, and `Library::fill_covers`, which `Library::open`
calls, reads the file of each active book that has none. `Library::cover`
reads one row and opens no zip, so the viewer calls it while it draws.

Sync makes one Kobo collection per tag. `device::plan_collections` is
pure: it takes the book ids per tag, the shelves on the device, and the
names in `device_collections`, and returns one `Collection` per shelf
that changes. `sync::plan_collections` builds those inputs, with every
library book for a dry run (`Books::Library`) or the books in `sent`
(`Books::Sent`). `sync::update_collections` runs after `update_rows`,
writes the changes in one transaction, and then sets the device's rows in
`device_collections` to the tags it wrote. A shelf with no row there is
one the reader made, and sync does not delete it. Both functions return
nothing while the write gate is closed or the volume has no database.
`kobo/db.rs` `update_collection` holds the SQL, which follows Calibre's
`check_for_bookshelf`, `set_bookshelf`, and `delete_empty_bookshelves`:
the booleans are the strings 'true' and 'false', a new `Shelf` row has
the name as `Id` and `UserTag` as `Type`, a book leaves a shelf by a
`DELETE` of its `ShelfContent` row, and an empty shelf is deleted when
`_IsSynced` is false and marked `_IsDeleted` when it is true. Sync reads
and writes only the `ShelfContent` rows whose `ContentId` is a book in
the `EpubSync` folder.

`Device` is the trait. `Kobo` is the only implementation: a mounted volume
with `.kobo/version`, books under `EpubSync/`, and the database at
`.kobo/KoboReader.sqlite` opened in place. The column names and the file
size rule come from Calibre's Kobo driver. Every write is gated on
`dbversion`. A version not in `TESTED_VERSIONS` makes sync skip
replacements, row updates, and collection changes.

`query.rs` holds the filter and sort rules. The filter text matches a
part of a tag, as typed or in the `normalize_tag` form, and a
`Filter.tags` entry matches a whole tag in that form. `Query::select` takes the
books and the progress rows and returns the books to show, in order. The
`list` flags and the viewer's filter field and column clicks both build a
`Query`, so a change to a rule lands in both. `query::tag_counts` takes
the books and returns each tag with the number of books that carry it, in
name order. The `tags` command and the viewer's tag pane both print it.

`Library::rename_tag` calls `Library::edit` once per book that carries the
old tag, so each book gets a new revision and a rewritten file. It stops at
the first edit that fails, and a second run renames the rest.

`kepub.rs` calls `KepubConvert` from the Go archive. `build.rs` compiles
that archive, and the crate declares `links = "kepubshim"`.

`config.rs` reads the library path and the `[[length]]` tables from the
XDG config file or from the path in `EPUBSYNC_CONFIG`. Tests set that
variable to a temp file. A `Length` is a collection name with a `from`, a
`below`, or both, and `Length::holds` says whether a word count is in it.
`Config::lengths` gives the tables, or the eight ranges of
`default_lengths` when the file has none. `Library::open` copies them
into `Library.lengths`, and `sync::wanted_collections` adds each range
that holds a sent book to the collections sync makes, next to the tags.
A book with no word count is in no range.

### Tests that fake a Kobo

Core tests make a Kobo from a temp folder with a `.kobo/version` file. The
`kobo_db` tests also build the Kobo database from
`tests/fixtures/kobo-schema.sql` and insert a `dbversion` row. The CLI tests
use `assert_cmd` against the built binary with a temp library.

### epubsync-app

An Iced 0.14 window. The state is the `Viewer` enum in `main.rs`. It
holds the open `Library`, what the panes draw, and the import and the
sync under way.
The window follows the system light or dark mode: `theme.rs` style
functions read `is_dark` from the theme at draw time, so no view function
knows the mode. The fonts are embedded from `fonts/`.

`Open.covers` holds a `Handle` per book the sidebar has shown, so a
second click on a book reads no row. `select` fills the entry through
`Library::cover`. A book the library has no cover for gets `None` and the
words "No cover"; a book core has not read yet gets no entry, and the
next click asks again.

`handoff.rs` holds `Handoff<T>`, the handle a background task gives a
value back in. An Iced message must be `Clone` and `Debug`, and a
`Library` is neither, so the task takes the value, puts it in the handle,
and the update takes it out.

`import.rs` runs `Library::import` per file on a background task. The task
takes the `Library` value and hands it back in a `Handoff`, and the state
holds `None` in between. Reload is off while the library is away. A write
from the viewer ends with a reload. While the import strip is shown, the
books pane draws the rows of the strip's tab (Added, Skipped, Failed)
through the same query, and `Open` keeps the query and the scroll offset
from before the import in `before` until the × puts them back.

`sync.rs` holds the sync pane, which is `Pane::Sync`. `Open.sync` is
always there, and `Sync.phase` says which head and which buttons the
pane draws. `sync::plan` turns `core::sync::plan` and `gate` into one row
per action. Every row runs, except a replacement the write gate holds
back: the viewer has no partial sync. `Sync::step` runs one action per
background task. Each task carries the `Library` and the `Kobo` and
hands both back in a `Handoff`, so the state holds neither while one
runs. The module doc says what the pane does.

`Open.sidebar` is an `Option<Sidebar>`. `Sidebar::Read` holds the book
id and its parsed description; `Sidebar::Edit` holds the `edit::Form`.
`Sidebar::id` gives the book id in either view, and the table, the Open
button, the cover, and the remove dialog all read it. `Open::select`
puts the read view back, so it is also what Cancel and a saved edit
call. `Open::reload` keeps a form as it is, so an import during an edit
throws away no typed text.

`tags.rs` draws the tag pane on the left of the books pane. `Open.tags`
holds the counts from the last read. A click sends `Message::Tag`, and
`Open::pick_tag` puts that one tag in `query.filter.tags` or clears it
when it is the tag already there. `Open::drop_gone_tags` runs after a
reload and takes a tag no book carries out of the filter, because the
pane would have no row to click to clear it. The pane is out of the
window while the import strip is shown and while the library has no tag.

`tags.rs` also draws the rename dialog, over the window with `stack` and
`opaque` as `remove.rs` does. The Rename… button in the pane header is
there while a tag is selected. `Open.renaming` holds a `tags::Rename`
with the tag and the input text while the dialog is shown.
`Rename::new_tag` gives the input in the `normalize_tag` form, or `None`
when it is empty or equal to the old tag, and the Rename button and
Enter are off for `None`. `Open::rename_tag` calls `Library::rename_tag`
on the window's thread, reloads, and puts the new tag in the filter. A
failure stays in the dialog's error line. `Message::Close` (Escape)
cancels the dialog.

`edit.rs` holds the form. `Form::new` fills one input per field from a
book, and `Form::record` reads the inputs back as a `Metadata` record or
gives one sentence for the form's error line. `Form::record` is where
the field rules live: what an empty input clears, when an author gets a
made-up sort name, that the tags input holds one tag per line, and that
the description goes in as typed, HTML and all. It is pure, so its tests build a form and read the record. The
module doc lists the rules.

`remove.rs` draws the remove dialog over the window with `stack` and
`opaque`, the Iced modal pattern. `Open.removing` holds the book id while
the dialog is shown, and `Message::Close` (Escape) cancels the dialog
before it closes the sidebar. The doc comment in `remove.rs` lists the
dialog conventions: the title names the action and the book, the body
says what happens, the buttons are verbs, Cancel sits left of the red
Remove, and Enter does nothing.

`full_cover.rs` draws the full-size cover over the window with the same
`stack` and `opaque` pattern. A click on the sidebar thumbnail sends
`Message::ShowCover`, which calls `Library::full_cover` to read the image
out of the book file. `Open.full_cover` holds the handle while the cover
is shown, and `Message::Close` (Escape) closes it before it closes the
sidebar.

`dictionary.rs` looks words up in Webster's 1913. The StarDict files in
`dictionary/` are embedded with `include_bytes!`, so they add about 30 MB
to the binary, and the macOS release builds without a fetch. The first
lookup parses `web1913.idx` into a map keyed by the lower-case word, which
takes about 30 ms in a release build. `Dictzip` reads the `RA` field of
the `.dict.dz` header and unpacks only the chunks that hold an entry.
`plain` removes the dictd headword, the backslashes, and the braces, and
keeps the pronunciation codes.

A click on a row of the words pane sends `Message::Define` with the word
id, which is `WordRow.id`. `Open.definition` holds the open row's id and
its entries, so the view unpacks nothing while it draws. The open row is
280 px taller than the others, and `table::rows` takes its index and the
extra height so that `span` builds the right rows. `span` is pure and has
its own tests. The Word cell is a `text_input` with no `on_input`, so the
word can be selected and copied. The input captures clicks, so
`words::word` measures the text and gives the input only that width. A
word whose `dict_suffix` is not `-en` gets no lookup.

`updates.rs` starts Sparkle on macOS when the window opens. It loads
`Sparkle.framework` from the bundle's `Contents/Frameworks` while the app
runs, so nothing links against Sparkle, and a build without the framework
(`cargo run`, Nix, `just bundle`) gets no updater and no menu item. With
the framework, it makes one `SPUStandardUpdaterController`, keeps it for
the life of the process, and puts "Check for Updates…" under About in
the app menu that winit builds. On other systems `start` does nothing.

The Open button and the description links go through the `opener` crate
on a background task, because on macOS `open` waits for the command to
exit. A failure lands in `Open.error`, which the status bar shows.

## Versions and releases

The CLI's `build.rs` sets the printed version from `git describe`, so a
working tree build reads like `0.1.7-3-gabc1234-dirty`. A build without
`.git` prints the Cargo version. The release recipe bumps `Cargo.toml` and
`flake.nix`, tags, pushes, waits for the macOS release workflow, and then
copies the cask the workflow attached into `../homebrew-tap/Casks`.

`macos/` holds the bundle: `Info.plist`, `EpubSync.icon`, `bundle.sh`,
`appcast.py`, and the cask template. `EpubSync.icon` is an Icon Composer
package: the layer SVGs in `Assets/` and the glass, fill, and Dark
settings in `icon.json`. Edit it in Icon Composer, not by hand.
`bundle.sh` compiles it with `actool` into `Assets.car`, which
`CFBundleIconName` names, and `EpubSync.icns` for systems before
macOS 26. That needs Xcode 26 or later, so `just bundle` and the
release workflow do too.
`bundle.sh` puts both binaries in `target/macos/EpubSync.app` and signs
it with `IDENTITY` (ad-hoc by default). With `SPARKLE` set to a
`Sparkle.framework` it copies the framework in and keeps the feed URL;
without it, it removes the feed URL and the public key. The release
workflow pins the Sparkle 2 release by version and SHA-256, signs with
Developer ID and the hardened runtime, notarizes, staples, signs the zip
with the Sparkle key, and writes `appcast.xml` and `epubsync.rb`. The
README's Release section lists the secrets it reads.
`CFBundleVersion` is the release version, which Sparkle compares.

`CHANGELOG.md` gets a prose entry per release before the release commit.
