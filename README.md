# Illust Shelf

A file-based illustration library. Your images stay in an ordinary folder, and their titles, tags, source URLs, and notes in a JSON file next to each one (`foo.png.json` for `foo.png`), in the [illust-sidecar](https://github.com/xiupos/illust-sidecar) format. There is no database: any program can read the folder, any sync can carry it, and every Illust Shelf app opens the same one.

| Folder | |
|---|---|
| [gtk](gtk) | Illust Shelf for GNOME (Rust, GTK 4, libadwaita) |
| [ios](ios) | Illust Shelf for iPhone and iPad (SwiftUI, Swift Playgrounds) |
| [spec](spec) | The behaviour the apps share ([SPEC.md](spec/SPEC.md)), with test cases that every app runs ([cases.json](spec/cases.json)) |

The apps share behaviour, not code or design. Each app's README says how to use and build it.

With [just](https://just.systems), `just test` checks both apps against the spec; `just --list` shows the rest. Without it, run the commands in the [Justfile](Justfile) from their folders.

## See also

- [illust-sidecar](https://github.com/xiupos/illust-sidecar): the metadata format

## License

[MIT](LICENSE)
