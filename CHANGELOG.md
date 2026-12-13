# Changelog

## 0.1.13 (2026-12-13)

Books have tags. A tag is one `dc:subject` element in the book file,
which is where Calibre writes its tags and Standard Ebooks writes its
subject headings. Import reads them, `edit --tag` and the viewer's edit
form set them, `show` and the sidebar list them, and `list --tag` and the
filter field match them. The library holds every tag in lower case with
a dash between words, so the subject "Optimism -- Fiction" is the tag
`optimism-fiction`. The book file keeps each subject as the publisher
spelled it, and only a new tag is written in the dashed form. The first
run after the update reads the subjects of every book in the library,
which opens each file once.

`tags` prints every tag with the number of books that carry it, and
`tags rename <old> <new>` renames a tag on every book that carries it.
The viewer has a pane on the left of the table with each tag and its
count. A click on a tag filters the table, and the Rename… button there
renames the selected tag.

Sync makes Kobo collections. There is one collection per tag, with every
book on the device that carries the tag. There is also one collection
per word count range, from `length-1-short-story` for under 7,500 words
to `length-8-epic` for 250,000 and over, so the Kobo can list the books
by length. The config file can set other ranges with `[[length]]`
tables, and `length = []` turns them off. Sync changes only the
collections it made and only the entries of library books. `sync
--dry-run` prints one line per collection that changes, and
`--no-collections` leaves the collections as they are. The collection
writes follow Calibre's Kobo driver and run only on a Kobo database
version the app has been tested with.

## 0.1.12 (2026-12-06)

The macOS release is an app. It was a tarball with two bare binaries and
a Homebrew formula, so the viewer had no icon and no place in Finder,
Spotlight, or the Dock. The release is now `EpubSync.app` for Apple
Silicon, with the `epubsync` command inside, signed with Developer ID
and notarized. Homebrew installs it as a cask, which puts the app in
`/Applications` and links the command onto `PATH`. To move from the
formula, run `brew uninstall epubsync` and then
`brew install --cask ahacop/tap/epubsync`.

The app updates itself, and the command with it, through Sparkle. It
checks once a day, and EpubSync › Check for Updates… checks at once. A
build from source has no updater.

The app has an icon: an amber book behind a Kobo-style reader on teal.
On macOS 26 it is drawn in Liquid Glass, and in dark mode the reader's
screen turns dark with cream lines. Earlier versions of macOS get a flat
copy of it.

## 0.1.11 (2026-10-01)

The viewer syncs to the Kobo. The toolbar gets a Sync tab after Words.
The first click on it looks for the device on a background task, with a
bar that moves while it looks, and fills the pane with the plan: the
device and its database version, then one row per action with the book
id, the title, and a state. On a firmware version the app has not been
run against, the replacements read "held back", as `epubsync sync`
without `--allow-newer-firmware` skips them. The Sync button runs the
rows that are not held back, one at a time on a background task, so the
window stays live and each row turns to "sent", "replaced", or "deleted"
as it lands, with a progress bar under the head. A row that fails keeps
the sync going and puts its error under the head. Cancel stops after the
book being copied, and the next sync picks up the rest. Then the same
task deletes the macOS `._` files, writes the Kobo rows, and reads
progress and words back, and the pane reads "Synced in 1 min 14 s" with
a line of counts. The Plan button looks for the device again. The Eject
button closes the Kobo database, unmounts the volume, and sends the SCSI
eject, the same as `epubsync eject`. An import is refused while a sync
runs.

`epubsync open <id>` opens a book in the system reader, as the viewer's
Open button does.

A book deleted on the Kobo and then sent again by a sync could stay
hidden, because the Kobo can keep the book's old database row after the
delete. Sync now deletes that row before it copies the book, as
Calibre does.

## 0.1.10 (2026-09-30)

The viewer shows definitions from Webster's Revised Unabridged Dictionary
(1913). A click on a row in the Words tab opens a panel under the row with
the dictionary's entries for the word, and a second click closes it. The
lookup ignores case and finds inflected forms, so "vexed" shows the entry
for "vex". The dictionary is embedded in the viewer, which makes the binary
about 30 MB larger, and a lookup needs no network. A word from a Kobo
dictionary other than English shows "No entry in Webster's 1913." The word
in a row is now text that can be selected and copied.

## 0.1.9 (2026-09-25)

The library keeps a reading history. Sync adds a row to a new
`progress_history` table each time a book's percent, status, last read
time, or reading time differs from what the last sync read, and a
`progress` view over the table holds the current state, so every command
that read `progress` still works. Migration 4 copies the old rows into the
history. A row records the Kobo's reading time in seconds and the date the
book was finished, which is the last read time of the sync that first sees
the status as finished. The date stays with the book while it is opened
again and moves when it is finished a second time. `remove` keeps the
history rows.

The viewer's table gets a Finished column after Last read. The sidebar's
device block says "finished 12 May" in place of "read 12 May" for a
finished book and adds the reading time as "3 h 20 min of reading". The
status bar counts the books finished this year. `list --sort finished`
orders by the finished date. `list` and `show` print the finished date
and the reading time per device, `show` prints a History line per row,
and `show --json` adds a `history` array. The progress objects in `--json`
output gain `time_spent` and `finished_at`. The sync report says how many
books' progress changed.

The viewer gets a Reload button at the right of the toolbar. It reads the
books, the progress, and the words again and keeps the sort, the filter,
and the sidebar. The `Library` value now lives in the viewer state, which
is what the writes from the viewer will need.

The viewer imports books. An Import button opens the system file picker
on EPUB files, and files dropped onto the window import too, as does a
folder, one level deep as with `epubsync import`. Each file goes through
the same import as the CLI on a background task, so the window stays
live while kepubify runs. A strip under the toolbar shows the file in
flight, a progress bar, and a Cancel button, which drops the queued
files once the file in flight finishes. Under that line the strip has
three tabs, Added, Skipped, and Failed, with their counts, and the table
shows the rows of the tab in view in place of the library: the added
books as they land, the library book each skipped file matched, or the
failed files with their errors. A skipped file is one whose title and
first author are already in the library. When the import ends, the
strip reads "Imported 12 files in 1 min 14 s", and the × on it puts the
table back to the sort, the filter, and the scroll from before the
import.

The viewer removes books. The sidebar gets a red Remove… button, and
a dialog over the window asks "Remove “The Left Hand of Darkness”?" and
says what happens: the file is deleted from the library folder, the next
sync takes the book off any device it was sent to, and the reading
history and the looked-up words stay. Cancel sits left of a red Remove
button, and Escape or a click outside the dialog cancels. The removal is
the same as `epubsync remove`, and the table reads the library again
after it.

The viewer opens books. An Open button under the title in the sidebar
opens the book in the system reader. A link
in a description opens in the browser; before, a link click did nothing.
Should the reader or the browser fail to start, the status bar says why.

An import that fails after the conversion, and an edit whose zip rewrite
fails partway, no longer leave a temp file in the library folder. Both
now build in a temp file that is removed when the step returns an
error. The import temp file is named `import-<random>.tmp` in place of
`import.tmp`.

The viewer shows each book's cover above the title in the sidebar. The
library stores a thumbnail of each cover, at most 480 by 480 pixels, in
a new `covers` table, and fills it for the books already in the library
the first time it opens. A book whose file names no cover, names one the
zip does not hold, or holds bytes that are not an image shows the words
"No cover". A click on the thumbnail shows the full-size cover from the
book file over the window. A click anywhere or Escape closes it.

The viewer edits books. An Edit button between Open and Remove… turns
the sidebar into a form with one input per field. Save makes the same
edit as `epubsync edit`, and Cancel or Escape puts the details back. An
empty input clears its field, an empty title is an error, an author with
no sort name gets one made from the name, and the description goes in
as typed, HTML and all.

The viewer shows looked-up words. The sidebar ends with a Words block
for the selected book, and a Words tab next to Library shows every word,
newest first, with the book, the device, and the day. The filter field
narrows that list by word or book title.

`epubsync show <id>` prints one book: the authors with their sort names,
the publisher, the series, the word count, the reading ease, the
revision, the file path, the progress per device, and the description
as Markdown.

`list` takes a word to match against the title, an author, or the
series, as the viewer's filter field does, and `--title`, `--author`,
and `--series` to match one field. `--reading`, `--finished`, and
`--unread` keep the books in that state. `--sort` takes one key or a
comma list such as `author,title`, and `--reverse` turns the order
around. The default is still id order.

`list`, `show`, `words`, and `sync --dry-run` take `--json` and print
the same data as JSON.

`remove` keeps the book row and marks it removed, so a word looked up in
a removed book keeps its title. Migration 3 drops the `book_title` and
`volume_id` columns from `words`, and sync no longer stores a word from
a Kobo book that is not in the library, such as a store book. Migration
2 stops the library from giving a new book the id of a removed one,
which showed the old book's words under the new book.

CI builds aarch64 Linux and pushes the Linux builds to the public
`ahacop` Cachix cache, so a NixOS install no longer compiles from
source. The flake drops the Intel Mac target.

## 0.1.8 (2026-09-17)

A sync from macOS no longer leaves a `._` file next to each book it sends.
The copy to the Kobo now writes only the book's bytes, so macOS has no
extended attributes to store on the FAT volume. Sync also deletes the `._`
files that earlier syncs left in the `EpubSync` folder.

## 0.1.7 (2026-09-14)

A library made by 0.1.6 does not open with this release. The schema is now
one migration, and a database from 0.1.6 has the tables but no version
stamp, so the migration fails on the first table. Run `epubsync init` on a
new folder and import the books again.

The viewer shows each book's word count and Flesch reading ease. The table
has a Words column and an Ease column between Series and Progress, both
sortable, and the sidebar shows a Length line and an Ease line with the
Flesch band name. Import reads both numbers from a file that carries them,
as Standard Ebooks files do, and measures them from the text of a file that
does not. The measured numbers are written into the library file as the
same `schema:wordCount` and `schema:educationalLevel` elements. A book in a
language the scorer has no coefficients for gets a word count and no
reading ease.

The command and the viewer now open a book whose OPF puts a prefix such as
`ns0:` on a creator's attributes without declaring it. A write of such a
file declares the prefix, so the file becomes well-formed XML. A chapter
file whose name holds a space or another percent-escaped character is found
in the zip, so the spine walk and the cover lookup no longer stop at it. A
chapter that starts with an XML declaration parses.

A build from the working tree prints the git description as its version,
such as `0.1.6-16-g7a09b62-dirty`, so a dev build is told apart from the
release.

`just cli <args>` runs the command from the working tree, and a bare `just`
lists the recipes.

Full changelog: https://github.com/ahacop/epubsync/compare/v0.1.6...v0.1.7

## 0.1.6 (2026-09-14)

The Homebrew package now includes the viewer. `brew install ahacop/tap/epubsync`
installs two programs: the `epubsync` command and the `epubsync-app` viewer.
Before this release the package held only the command, and a Mac user had to
build the viewer from source with Rust and Go.

The viewer is a window that shows the library as a sortable table with a
filter. A click on a row opens the book's details in a sidebar. It is
read-only. Start it from a terminal with `epubsync-app`. It ships as a plain
binary, not an app bundle, so it does not appear in Launchpad or Spotlight.

The release tarball for Apple Silicon now contains both binaries. Each one
needs no other program on `PATH`.

Full changelog: https://github.com/ahacop/epubsync/compare/v0.1.5...v0.1.6
