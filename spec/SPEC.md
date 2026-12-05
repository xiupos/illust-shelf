# Illust Shelf: Shared Behaviour

What every Illust Shelf app does. The reference is [`gtk/src/library.rs`](../gtk/src/library.rs). **(cases)**: tested by [`cases.json`](cases.json). Anything not said here is up to the app.

## Library

One folder, chosen by the user, and the images under it at any depth.

- **Images**: extensions `png`, `jpg`, `jpeg`, `webp`, `gif`, in any case. More are allowed.
- **Skipped (cases)**: names starting with `.`, and names containing `.sync-conflict-`.
- An image that cannot be decoded may be left out.
- Where there are symlinks, they are followed, loops end, and a file reached twice counts once.
- The folder is not watched: the user reloads.
- **ID**: the path relative to the folder, joined with `/`. Never an absolute path.

## Sidecars

`foo.png.json` for `foo.png`, in [illust-sidecar](https://github.com/xiupos/illust-sidecar) v1. The app edits `title`, `tags`, `urls`, `note`, and sets `added`.

### Reading (cases)

| Sidecar | Image |
|---|---|
| missing | empty, editable |
| version 1 | its metadata, editable |
| unreadable, not JSON, a known key of the wrong type, or `v` not the integer 1 | read-only |

A read-only image shows what could be read; its sidecar is never written. The sidecar is read again each time the image is opened.

### Saving (cases)

Each edit is saved at once.

1. Trim `title` and `note`. Trim tags and URLs, drop empty ones, then repeats (keeping the first).
2. If the result equals what was read, write nothing: no sidecar for an image without metadata.
3. Otherwise write the whole sidecar: `v` 1; empty fields (`""`, `[]`) left out; unknown keys kept; indented JSON ending in a newline; written to a temporary file starting with `.`, then renamed.
   - `added`: the local time with offset (`2026-11-11T09:00:00+09:00`) when the write creates the sidecar; otherwise kept as it was, also if missing.

Changes made elsewhere since opening are overwritten.

## Galleries (cases)

All images, or those with one tag.

- **Order**: newest modification time first, then ID. For a `set:` tag: file name, then ID.
- **Search**: trimmed text, in the title, note, or a tag, ignoring case. Empty matches all.
- **Sets**: images with a `set:` tag (the first one, if several). In a gallery, a set's listed images are one entry, where its newest would be, in file name order then ID; the first is its cover, and the tile shows the count. Other images are entries of their own. In a `set:` tag's gallery, every image is an entry.
- Previous / next goes through the entries' images in order. Opening an entry opens its cover.
- Editing does not reorder or refilter an open gallery.

## Tags

A string. The part before the first `:` is its **namespace**.

- **In use (cases)**: each with its number of images (each once, a set's pages too) and a cover, the cover of its gallery's first entry. Ordered by number, then name.
- **Sections (cases)**: by namespace, ordered by each namespace's most used tag, tags without one last. Tags keep their order and show without the namespace. The heading is the namespace, capitalized. `set:` tags are left out.
- **Search (cases)**: trimmed text in the name, ignoring case. `set:` tags are left out. A section's heading searches `<namespace>:`.
- **Suggestions (cases)**: for a new tag on an image, the tags in use that contain the trimmed text, ignoring case, and are not on the image: at most 5, those starting with the text first, then most used. None for empty text.
- **Renaming (cases)**, from where tags are shown: the new name is trimmed; blank or unchanged does nothing. Each image gets it in the old one's place, once, where it came first: a name in use merges. Read-only images are skipped and counted for the user. Each sidecar is read again first.
- **Removing**, after confirming, takes the tag off every image; read-only images and reading again as for renaming.
- **Adding** a tag or URL trims it; empty or already there does nothing.
- Never change a field's text while the user types: it breaks input methods. Suggestions are chosen, not completed.

## Adding images

Copied into the folder as `<UUIDv7>.<extension>`, with a sidecar of only `v` and `added`. Image data without a file is saved as PNG. Other extensions are refused.

## Removing images

With the sidecar, after confirming; to the trash where there is one. A set's entry removes all its images, and the confirmation says how many.

## Screens

Each exists once: the top (all images and a search, which shows tags by section before anything is typed), a tag's gallery with a search, and an image (previous / next, and its fields to edit; a tag opens its gallery in place of this screen). Otherwise follow the platform.

Left to the app: thumbnails (the reference: 512 px center-cropped JPEG while loading; or as they come into view), EXIF orientation, folder access, settings, opening other apps, and input.

## Test cases

See `spec_cases` in [`library.rs`](../gtk/src/library.rs) and `specCases` in [`Library.swift`](../ios/IllustShelfApp.swiftpm/Sources/Library.swift).

- `now`: the time for `added`.
- `sidecars`: a folder with one image each.
  - `sidecar`: its text, or `null`. `editable`: `true` if left out.
  - `set`: fields to change, then save. `expect`: the sidecar after, as JSON; or `unchanged`: the same text, or still none.
  - A read-only image is changed anyway: saving fails and the text stays.
- `library`: one folder.
  - `files`: images with modification time (Unix seconds) and sidecar. `skipped`: valid images that must not show up.
  - `galleries`: for a tag (`null`: all) and a search, the `entries` (IDs of each) and the IDs in order (`expect`).
  - `tags`, `sections`, `tag_searches`: the tags in use, by namespace, and found.
- `renames`: an image's tags after renaming `old` to `new`, or `null` if unchanged.
- `suggestions`: with `known` in use, the tags offered for `text` on an image with `attached`.
