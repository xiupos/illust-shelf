# illust-shelf-gtk

A file-based illustration library for GNOME. Your images stay in an ordinary folder, and their titles, tags, source URLs, and notes in a JSON file next to each one (`foo.png.json` for `foo.png`), in the [illust-sidecar](https://github.com/xiupos/illust-sidecar) format. There is no database: any program can read the folder, any sync can carry it, and [illust-shelf-ios](https://github.com/xiupos/illust-shelf-ios) opens the same one.

## Usage

Choose a folder (Ctrl+O). Its subfolders and symlinks are included; png, jpg, webp, and gif are shown. The folder is not watched, so press Ctrl+R after changing it.

- **Add images** with the + button, by dropping files, or with Ctrl+V. They are copied into the folder.
- **Tags** with a namespace, like `creator:Name` or `set:Work`, are grouped by namespace in the Search tab, before anything is typed. A namespace's heading shows all its tags.
- **Rename or remove a tag** by right-clicking it in the Search tab, or from the menu of its page. Every image with it changes.
- **Click an image** to edit its title, tags, source URLs, and note. Changes are saved at once.
- **Sets.** Images with a `set:` tag, such as the pages of one work, are one tile, with their number on it. It opens the first page, and the arrows go through the others. The set's tag, on the image, shows them all in file name order.
- **Move an image to the trash** with Delete, or by right-clicking its thumbnail; a set's tile moves all its images. Their sidecars go with them.

| Key | Action |
|---|---|
| Ctrl+F | Search (on a tag's page, also start typing) |
| Ctrl+R | Reload |
| Ctrl+Plus / Ctrl+Minus / Ctrl+0 | Thumbnail size |
| Ctrl+O | Choose folder |
| Ctrl+V | Add images from the clipboard |
| Left / Right | Previous / next image |
| Delete | Move the image to the trash |
| F9 | Show or hide the details pane |
| F11 | Fullscreen |
| Ctrl+Q | Quit |

Settings are in `~/.config/net.xiupos.IllustShelf.Gtk/`, thumbnails in `~/.cache/net.xiupos.IllustShelf.Gtk/` (safe to delete).

## Building

Needs Rust (edition 2024), GTK 4.12+, and libadwaita 1.6+.

```bash
# Arch
sudo pacman -S --needed rust gtk4 libadwaita

# Fedora
sudo dnf install cargo gtk4-devel libadwaita-devel

# Debian / Ubuntu
sudo apt install cargo libgtk-4-dev libadwaita-1-dev
```

```bash
cargo run --release
```

To install it with its icon and desktop entry, use [Meson](https://mesonbuild.com):

```bash
meson setup build --prefix ~/.local && meson install -C build
```

`ninja -C build uninstall` removes it again, as long as the `build` folder is kept.

## See also

- [illust-shelf-ios](https://github.com/xiupos/illust-shelf-ios): Illust Shelf for iPhone and iPad
- [illust-sidecar](https://github.com/xiupos/illust-sidecar): the metadata format

[spec/SPEC.md](spec/SPEC.md) describes the behaviour these apps share, with test cases in [spec/cases.json](spec/cases.json).

## License

[MIT](LICENSE)
