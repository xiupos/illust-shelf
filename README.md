# Illust Shelf

A file-based illustration library. Images stay in an ordinary folder; their titles, tags, URLs, and notes are in a JSON file beside each (`foo.png.json`), in the [illust-sidecar](https://github.com/xiupos/illust-sidecar) format. No database: any sync can carry the folder, and every app opens the same one.

| Folder | |
|---|---|
| [gtk](gtk) | For GNOME (Rust, GTK 4, libadwaita) |
| [ios](ios/IllustShelfApp.swiftpm) | For iPhone and iPad (SwiftUI, Swift Playgrounds) |
| [spec](spec) | The shared behaviour ([SPEC.md](spec/SPEC.md)) and its test cases |

`just test` checks both apps against the spec.

## License

[MIT](LICENSE)
