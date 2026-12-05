# Illust Shelf

The Illust Shelf apps, one for each platform: `gtk/` for GNOME, `ios/` for iPhone and iPad. They browse and organize the illustrations in a folder, with metadata in a JSON file next to each image ([illust-sidecar](https://github.com/xiupos/illust-sidecar)). They share behaviour, not code or design. Each folder has its own `CLAUDE.md`, with the notes for that app; this one has what they share.

## The spec

- `spec/SPEC.md` is the behaviour every app has, and `spec/cases.json` its test cases, in no particular language. Both apps run the same file: there is no copy to keep current.
- The GNOME app's `gtk/src/library.rs` is the reference implementation. A change of shared behaviour goes into `library.rs` with a test, into `SPEC.md` (and `cases.json` where it has them), and then into `ios/IllustShelfApp.swiftpm/Sources/Library.swift`. The other apps have nothing else to go by. Say which app has not caught up yet.
- `just test` runs both apps' tests against the spec. Run it after any change to `spec/`.

## The repository

- The two apps came from their own repositories, illust-shelf-gtk and illust-shelf-ios, whose histories are merged here: `git log --follow` goes back through the move into `gtk/` and `ios/`.
- Tags are per app: `gtk-v0.1.0`, `ios-0.1-14` (version and bundle version).
