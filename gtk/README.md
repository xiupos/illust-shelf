# Illust Shelf for GNOME

The GNOME app of [Illust Shelf](..).

Choose a folder; images under it are shown, and edits save at once. Tags with a namespace (`creator:Name`) are grouped in the Search tab. Images with a `set:` tag are one tile. Right-click a tag or an image for more.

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

Settings: `~/.config/net.xiupos.IllustShelf.Gtk/`. Thumbnails: `~/.cache/net.xiupos.IllustShelf.Gtk/` (safe to delete).

## Building

Rust (edition 2024), GTK 4.12+, libadwaita 1.6+.

```sh
cargo run --release
meson setup build --prefix ~/.local && meson install -C build   # with icon and desktop entry
```
