# EpubSync

EpubSync manages a library of KEPUB files, edits their metadata, and syncs
them to a Kobo. Import converts every EPUB to KEPUB with kepubify, which is
compiled into the binary. The app does not read books and does not fetch
metadata from the internet.

## Install

With Nix:

```sh
nix run github:ahacop/epubsync -- --help
```

With Homebrew:

```sh
brew install --cask ahacop/tap/epubsync
```

Nix builds the binaries from source with Rust and Go. Homebrew downloads
a signed and notarized `EpubSync.app` for Apple Silicon from the GitHub
Release for the tag. It puts the app in `/Applications` and links the
`epubsync` command from inside the app onto `PATH`. The app updates
itself, and the command with it, through Sparkle: it checks once a day,
and EpubSync › Check for Updates… checks at once.

Before 0.1.12 Homebrew installed a formula. To move to the cask, run
`brew uninstall epubsync` and then the command above.

## Commands

```sh
epubsync init ~/Books/epubsync      # create the library folder and point the config at it
epubsync import book.epub           # convert to KEPUB and add it; a folder imports every EPUB in it
epubsync list                       # every book: id, title, authors, series, progress per device
epubsync list --reading --sort title # the books being read, in title order
epubsync show 3                     # one book's whole record, stats, file path, and progress
epubsync open 3                     # open the book in the system reader
epubsync edit 3                     # open the metadata as TOML in $EDITOR
epubsync edit 3 --title "New Title" # set one field without the editor
epubsync remove 3                   # delete the file and its rows
epubsync sync                       # make the Kobo's EpubSync folder match the library
epubsync sync --dry-run             # print the plan and change nothing
epubsync eject                      # unmount the Kobo and end the USB session
epubsync words                      # words looked up on the Kobo, newest first
epubsync list --json                # the same data as JSON, for a script
```

The library is one folder. It holds every book as `<id>.kepub.epub` and the
database `library.sqlite`. Copy the folder to back it up. The config file
holds the folder path and, if you set them, the word count ranges that
sync makes collections from. It lives in the XDG config directory.

`list` prints the books in id order. A word after `list` keeps only the books
with that text in the title, an author name, the series name, or a tag, as
the viewer's filter field does. `--title`, `--author`, and `--series` match
one field each. `--tag` keeps the books that carry that tag: the whole tag
has to match, and a book has to carry every `--tag` given. `--tag "Short
Stories"` matches the tag `short-stories`.
`--reading`, `--finished`, and `--unread` keep the books in that
state on the device they were read on last. `--sort` takes `id`, `title`,
`author`, `series`, `words`, `ease`, `progress`, `last-read`, or
`finished`. Several keys, as `--sort author,title`, break ties in turn, and
`--reverse` turns the whole order around. A title sorts without a leading
"The", "A", or "An", and a book with no value for a key comes last. These
are the rules the viewer's columns use.

Each sync that finds a book's progress changed adds a row to the book's
history, so `show` lists every read a sync saw, oldest first, with the day
it was seen. A book's finished date is the last read time of the sync that
first saw it finished. The date stays while the book is opened again and
moves when it is finished a second time.

`edit` flags: `--title`, `--publisher`, `--description`, `--author "Name|Sort"`
(repeat for several authors), `--tag` (repeat for several tags), `--series`,
and `--series-number`. The `--tag` flags replace the book's tags, and
`--tag ""` clears them.

A tag is one `dc:subject` element in the book's file, which is where
Calibre writes its tags and Standard Ebooks writes its subject headings.
The library holds every tag in lower case with a dash between words, so
the subject "Optimism -- Fiction" is the tag `optimism-fiction` and a tag
typed as "Space Opera" is stored as `space-opera`. An apostrophe is
dropped: "Children's stories" is `childrens-stories`. Import reads the
subjects, and an edit keeps the element of every tag that stays as the
file spells it. A new tag is written in the lower case form. `show`
prints one `Tag` line per tag and the viewer's edit form takes one tag
per line. The Kobo shows no subject for a book copied to it, so sync
makes one Kobo collection per tag instead.

`tags` prints every tag with the number of books that carry it, in name
order. `tags --json` prints the same list as an array of objects with
`tag` and `count`. `tags rename <old> <new>` renames a tag on every book
that carries it. A book that carries both tags keeps one. Each book it changes gets a new revision, so the next
sync sends it again.

`--json` on `list`, `show`, `words`, and `sync --dry-run` prints the same
data as JSON, so a script can read it without splitting the text lines.
`list` prints an array of books and `show` prints one book. A book is one
flat object: `id`, `revision`, `title`, `authors` with a name and a sort
name each, `tags` as a list of strings, `series` with a name and a number,
`publisher`, `description`,
`word_count`, `reading_ease`, `file`, and `progress` with one entry per
device: the serial, the percent, the status, the last read time, the
reading time in seconds as `time_spent`, and `finished_at`. `show` adds
`history`, the book's rows oldest first, each with `seen_at`, the time of
the sync that read it. A field the book does not have is left out. `words`
prints an array of words, newest first, each with the word, the device
serial, the book id and title, and the time it was looked up.
`sync --dry-run --json` prints the device, the write gate, the actions,
each with its book title, and the collection changes: per collection its
`name`, whether sync makes it, the book ids it adds and removes, and
whether sync deletes it.

## Viewer

The viewer is a window that shows the library as a table with sortable
columns and a filter. A click on a column header sorts by that column, and
the filter field narrows the table by title, author, series, or tag. A
pane on the left of the table lists every tag with its count. A click on
a tag keeps only the books that carry it, and a click on the same tag
shows every book again. While a tag is selected, the Rename… button at
the top of the pane opens a dialog that renames the tag on every book
that carries it. The pane is not shown while the library has no tag. A
click on a row opens the book's details in a sidebar: its title, authors,
series, tags, publisher, description, reading progress per device with the finished date
and the reading time, the words looked up in it, and file path. The table's
Finished column holds the day a book was finished, and the status bar
counts the books finished this year. The Words tab in the toolbar swaps the
table for every word looked up on a device, newest first, with the book,
the device, and the day, and the filter field narrows it by word or book.
A click on a word's row opens its entry from Webster's 1913 dictionary
under the row, and the word itself can be selected and copied.
The Open button in the sidebar opens the book in the system reader, and a
link in a description opens in the browser. The Import button
and a drop of files onto the window add books. The Edit button in the
sidebar turns the details into a form with one input per field, and Save
writes the fields to the library and to the book file. The Remove… button
in the sidebar removes the selected book after a dialog that says what the
removal does. The Sync tab looks for the Kobo and shows the plan, one row
per book to send, replace, or delete. The Sync button there runs the rows
one at a time and then reads progress and words back, and the Eject
button there ejects the Kobo.

```sh
nix run github:ahacop/epubsync#app   # or, after brew install: open -a EpubSync
```

The viewer holds the library while its window is open, so a CLI command
fails with "another EpubSync is running" until the window closes.

## Sync

`sync` finds the Kobo under `/run/media/$USER`, `/media`, `/media/$USER`, or
`/Volumes`, or takes `--device <path>`. It copies books the device lacks,
replaces books edited since the last send, and deletes device files whose
book left the library, after you confirm. Then it reads reading progress and
looked-up words back from the Kobo database.

A book deleted on the Kobo is sent again on the next sync. To take a book
off the device, remove it from the library.

Series and the author string show on the Kobo on the sync after the one that
sent the book, because the firmware creates the book's row when it imports
the file.

Sync makes one Kobo collection per tag, named as the tag, and puts in it
every book on the device that carries the tag. If a collection already
has the tag's name, EpubSync manages it too. A library book without the
matching tag leaves the collection. When no book carries the tag any
more, sync removes the remaining library books and deletes the collection
if it is empty. Collections that never matched a tag stay as they are.
Store books in a collection stay there. If you remove a library book
from its tag's collection on the Kobo, the next sync puts it back. The plan prints one `collection` line per collection that
changes. `--no-collections` leaves the collections as they are.

Sync also makes one collection per word count range, by the same rules,
so the Kobo can list the books by length. A book is in a range when its
word count is at least `from` and less than `below`. The ranges are
worked out at sync from the word counts and are not tags: no book file
changes. With nothing in the config, the ranges are these eight:

| Collection | Words |
|---|---|
| `length-1-short-story` | under 7,500 |
| `length-2-novelette` | 7,500 to 17,500 |
| `length-3-novella` | 17,500 to 40,000 |
| `length-4-short-novel` | 40,000 to 70,000 |
| `length-5-novel` | 70,000 to 100,000 |
| `length-6-long-novel` | 100,000 to 150,000 |
| `length-7-very-long-novel` | 150,000 to 250,000 |
| `length-8-epic` | 250,000 and over |

To set your own, put one `[[length]]` table per range at the end of the
config file. Ranges can overlap and can leave gaps. A range with the name
of a tag gives one collection that holds both sets of books. The line
`length = []` in place of the tables turns the ranges off.

```toml
[[length]]
name = "one-sitting"
below = 20000

[[length]]
name = "doorstop"
from = 200000
```

Every write to the Kobo database is gated on its `dbversion`. On a version
the app has not been run against, sync skips replacements, row updates,
and collection changes and says so. `--allow-newer-firmware` runs them
anyway.

## Eject

`sync` leaves the Kobo mounted, so you can run more commands. When you are
done, `epubsync eject` unmounts it and sends the SCSI eject that ends the
USB session; after a plain unmount the Kobo keeps showing "connected".
Pull the cable only after the eject, or the Kobo database can be left
corrupt. After an eject the Kobo drops off the USB bus, and only a new
plug-in brings it back.

On Linux the eject goes through udisks2 over D-Bus, so udisks2 must be
running, and polkit decides whether your session may unmount and eject. A
logged-in local user may by default. On macOS it runs `diskutil eject`.

## Build

The dev shell has rustc, cargo, Go, and SQLite. With direnv, an `.envrc`
that holds `use flake` loads it whenever you enter the folder:

```sh
nix develop
cargo test
```

Go is a build-time dependency only. `crates/epubsync-core/build.rs` compiles
the shim in `kepub-shim/` with `go build -buildmode=c-archive` and links it
statically. The shim's dependencies are vendored, so no build needs the
network.

## Release

`just release 0.1.2` bumps the version, commits, tags, and pushes. The
release workflow builds `EpubSync.app` for Apple Silicon with the CLI
inside, signs it with Developer ID, notarizes it, and signs the zip for
Sparkle. It attaches the zip, `appcast.xml`, and the cask `epubsync.rb`
to a GitHub Release. The recipe then waits for the cask, copies it into
the tap, and pushes the tap. It expects the tap checkout at
`../homebrew-tap`, or pass `TAP=<path>`.

The app reads its update feed from
`https://github.com/ahacop/epubsync/releases/latest/download/appcast.xml`,
so the release is what ships the update. `macos/Info.plist` holds the
Sparkle public key. The workflow reads five secrets:

- `MACOS_CERTIFICATE`: the Developer ID Application certificate and its
  private key, as a `.p12` file in base64.
- `MACOS_CERTIFICATE_PASSWORD`: the password of that `.p12` file.
- `NOTARY_KEY`: the text of the App Store Connect API key, `AuthKey_<id>.p8`.
- `NOTARY_KEY_ID` and `NOTARY_ISSUER`: the key ID and the issuer ID of that key.
- `SPARKLE_PRIVATE_KEY`: the Sparkle private key, the 32-byte Ed25519
  seed in base64. `generate_keys -f <file> --account com.ahacop.epubsync`
  imports that file into a Mac keychain.

If the Sparkle private key is lost, the installed apps cannot update
again. Keep a copy of it in a password manager.

`just bundle` builds the app on a Mac with an ad-hoc signature and
without Sparkle, and opens it. Nix and `just app` build no bundle.
