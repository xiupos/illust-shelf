# Illust Shelf: Shared Behaviour

What every Illust Shelf app does. The reference is [`gtk/src/library.rs`](../gtk/src/library.rs). **(cases)** marks what [`cases.json`](cases.json) tests. Anything not said here is up to the app.

## Library

One folder, chosen by the user, and the images under it at any depth.

| | |
|---|---|
| **Images** | Extensions `png`, `jpg`, `jpeg`, `webp`, `gif`, in any case. More are allowed |
| **Skipped (cases)** | Names starting with `.` or containing `.sync-conflict-` |
| **Undecodable images** | May be left out |
| **Symlinks** | Followed where there are any. Loops end, and a file reached twice counts once |
| **ID** | The path relative to the folder, joined with `/`, never absolute |
| **Reloading** | By the user. The folder is not watched |

## Sidecars

`foo.png.json` for `foo.png`, in [illust-sidecar](https://github.com/xiupos/illust-sidecar) v1. The app edits `title`, `tags`, `urls`, `note`, and sets `added`.

### Reading (cases)

| Sidecar | Image |
|---|---|
| missing | empty, editable |
| version 1 | its metadata, editable |
| unreadable, not JSON, a known key of the wrong type, or `v` not the integer 1 | read-only |

A read-only image shows what could be read, and its sidecar is never written. Opening an image reads its sidecar again.

### Saving (cases)

Each edit is saved at once, over any change made elsewhere since opening.

1. Trim `title` and `note`. Trim tags and URLs, drop empty ones, then repeats (keeping the first).
2. If the result equals what was read, write nothing, so an image without metadata gets no sidecar.
3. Otherwise write the whole sidecar to a temporary file starting with `.`, then rename it.

| Written | |
|---|---|
| `v` | 1 |
| `added` | The local time with offset (`2026-11-11T09:00:00+09:00`) when the write creates the sidecar. Otherwise as it was, also if missing |
| Empty fields (`""`, `[]`) | Left out |
| Unknown keys | Kept |
| Layout | Indented JSON ending in a newline |

## Galleries (cases)

All images, or those with one tag. The text of a search or a suggestion, here and in Tags, is trimmed, and matches ignoring case.

| | |
|---|---|
| **Order** | Newest modification time first, then ID. For a `set:` tag, file name, then ID |
| **Search** | In the title, note, or a tag. Empty matches all |
| **Set** | Images with the same `set:` tag (the first one, if several) |
| **Entries** | A set's listed images are one, where its newest would be. Any other image is its own. In a `set:` tag's gallery, every image is one |
| **In a set's entry** | File name order, then ID. The first is the cover, and the tile shows the count |

- Opening an entry opens its cover. Previous / next goes through the entries' images in order.
- Editing does not reorder or refilter an open gallery.

## Tags

A string. The part before the first `:` is its **namespace**.

| | |
|---|---|
| **In use (cases)** | Each with its number of images (each once, a set's pages too) and the cover of its gallery's first entry. By number, then name |
| **Sections (cases)** | By namespace, in order of each one's most used tag, tags without one last. Tags keep their order and show without the namespace. The heading is the namespace, capitalized, and searches `<namespace>:`. No `set:` tags |
| **Search (cases)** | In the name. No `set:` tags |
| **Suggestions (cases)** | For a new tag on an image, the tags in use that contain the text and are not on the image. At most 5, those starting with the text first, then most used. None for empty text |

| Change | |
|---|---|
| **Adding** a tag or URL | Trimmed. Empty or already there does nothing |
| **Renaming (cases)** | From where tags are shown. The new name is trimmed, and blank or unchanged does nothing. Each image gets it in the old one's place, once, where it came first, so a name in use merges |
| **Removing** | After confirming, from every image |

- Renaming and removing read each sidecar again first. Read-only images are skipped and counted for the user.
- Never change a field's text while the user types. Suggestions are chosen, not completed.

## Adding images

Copied into the folder as `<UUIDv7>.<extension>`, with a sidecar of only `v` and `added`. Image data without a file is saved as PNG. Other extensions are refused.

## Removing images

With the sidecar, after confirming, to the trash where there is one. A set's entry removes all its images, and the confirmation says how many.

## Screens

Each exists once. Otherwise follow the platform.

| | |
|---|---|
| **Top** | All images, and a search, which shows tags by section before anything is typed |
| **Tag** | Its gallery, with a search |
| **Image** | Previous / next, and its fields to edit. A tag opens its gallery in place of this screen |

Left to the app are thumbnails, EXIF orientation, folder access, settings, opening other apps, and input.

## Test cases

Run by `spec_cases` in [`library.rs`](../gtk/src/library.rs) and `specCases` in [`Library.swift`](../ios/IllustShelfApp.swiftpm/Sources/Library.swift).

| | |
|---|---|
| `now` | The time for `added` |
| `sidecars` | A folder with one image each |
| `library` | One folder |
| `renames` | An image's tags after renaming `old` to `new`, or `null` if unchanged |
| `suggestions` | With `known` in use, the tags offered for `text` on an image with `attached` |

| In `sidecars` | |
|---|---|
| `sidecar` | Its text, or `null` |
| `editable` | `true` if left out. A read-only image is changed anyway, saving fails, and the text stays |
| `set` | Fields to change, then save |
| `expect` | The sidecar after, as JSON |
| `unchanged` | Instead of `expect`, the same text, or still none |

| In `library` | |
|---|---|
| `files` | Images with modification time (Unix seconds) and sidecar |
| `skipped` | Valid images that must not show up |
| `galleries` | For a tag (`null` for all) and a search, the `entries` (IDs of each) and the IDs in order (`expect`) |
| `tags`, `sections`, `tag_searches` | The tags in use, by namespace, and found |
