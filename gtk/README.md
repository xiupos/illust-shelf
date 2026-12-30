# Illust Shelf for GNOME

The GNOME app of [Illust Shelf](..).

- Choose a folder to see the images under it
- Edits save at once
- Search groups tags by namespace (`creator:Name`)
- Images with a `set:` tag are one tile
- Right-click a tag or an image for more

| Key | Action |
|---|---|
| `Ctrl+F` | Search |
| `Ctrl+R` | Reload |
| `Ctrl+Plus` / `Ctrl+Minus` / `Ctrl+0` | Thumbnail size |
| `Ctrl+O` | Choose folder |
| `Ctrl+V` | Add images |
| `Left` / `Right` | Previous / next image |
| `Delete` | Move to the trash |
| `F9` | Details pane |
| `F11` | Fullscreen |

| Folder | |
|---|---|
| `~/.config/net.xiupos.IllustShelf.Gtk/` | Settings |
| `~/.cache/net.xiupos.IllustShelf.Gtk/` | Thumbnails, safe to delete |

## Building

Rust 1.93+, GTK 4.12+, libadwaita 1.6+.

```sh
cargo run --release
meson setup build --prefix ~/.local && meson install -C build   # with icon and desktop entry
```
