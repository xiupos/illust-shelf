# Illust Shelf

A file-based illustration library. It is a folder of images, each with its title, tags, URLs, and notes in a JSON file beside it (`foo.png.json`, [illust-sidecar](https://github.com/xiupos/illust-sidecar)). No database, so any sync can carry it.

| | |
|---|---|
| [spec](spec/SPEC.md) | The shared behaviour |
| [gtk](gtk) | The GNOME app (Rust, GTK 4, libadwaita) |
| [ios](ios/IllustShelfApp.swiftpm) | The iPhone and iPad app (SwiftUI) |

`just test` checks both apps against the spec.

## Installing

[Releases](https://github.com/xiupos/illust-shelf/releases) have a Flatpak bundle, a `.deb` for Debian 13, Ubuntu 26.04, or newer, and an unsigned `.ipa` to sideload.

## License

[MIT](LICENSE)
