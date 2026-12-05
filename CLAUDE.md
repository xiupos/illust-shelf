# Illust Shelf

Two apps, `gtk/` (GNOME) and `ios/` (iPhone, iPad), for illustrations in a folder with [illust-sidecar](https://github.com/xiupos/illust-sidecar) metadata. They share behaviour, not code or design. Each has its own `CLAUDE.md`.

- `spec/SPEC.md` is the shared behaviour; `spec/cases.json` its tests, run by both apps.
- `gtk/src/library.rs` is the reference. A change of shared behaviour goes into `library.rs` with a test, then `SPEC.md` (and `cases.json`), then `ios/IllustShelfApp.swiftpm/Sources/Library.swift`. Say which app has not caught up.
- `just test` runs both apps' tests. Run it after any change to `spec/`.
- History from illust-shelf-gtk and illust-shelf-ios is merged: `git log --follow` works.
- A release: the version in `gtk/Cargo.toml`, `gtk/meson.build`, and the metainfo's `<releases>`, then a tag `vX.Y.Z`. `.github/workflows/release.yml` makes the release from `just gtk-flatpak`, `gtk-deb`, and `ios-ipa`.
