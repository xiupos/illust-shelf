# GNOME app

Rust, [Relm4](https://relm4.org), GTK 4, libadwaita. Shared behaviour: `../CLAUDE.md`, `../spec/`. Commands run from this folder.

- Check: `cargo test`, `cargo clippy --all-targets`, `cargo fmt`.
- `gtk` is gtk4 and `adw` libadwaita, at the versions relm4 uses.
- `src/library.rs` has the shared behaviour and its tests, and no GTK: the components only show state and pass on what the user does. `added`'s time comes from the caller, to keep glib out.

## Components

- The model holds state; widgets live in `Widgets`, built in `init` without `view!`. `update_with_view` changes the state, then the widgets. Lists are rebuilt from the state, not edited in place.
- One `Rc<RefCell<Library>>` for all components. A reload replaces its content, so handles stay valid; `generation` drops a load that a newer one overtook.
- Only `App` moves between pages; the others ask through their outputs. Renaming and removing a tag are window actions, done in `App` (`Msg::Retag`).

## Pitfalls

- **Input methods.** Never change a field's text while the user types: it commits a half-typed preedit. Suggestions are rows to click; add rows clear only after `Enter`. Test with fcitx5 (below).
- Filling fields from code emits `changed`: `loading` tells it from an edit.
- A `GridView` must be the only child of its `ScrolledWindow`, or past about 30 rows it lays them out too tall. Hence the row of matching tags is outside it.
- `ui::tile_grid` caps columns at 16: a `GridView` keeps about 30 rows decoded, and at 64 columns 4400 images took 5 s and 1.8 GB. `ui::show_thumb` keeps the last 600 textures, since scrolling rebinds each tile 3–7 times.
- Galleries refresh only on a search, a reload, or another tag, so they keep their scroll position. After trashing, focus the next tile: GTK would focus the first and scroll to the top.
- Typing on the Library tab does not search: its hidden entry would have to take the focus.
- Page keys are on the window (`page_shortcut`): with nothing focused, keys do not reach the page. `Escape` is on the page, or the navigation view takes it first.
- The rename dialog focuses its field when shown: the closing menu gives the focus back.
- Images are decoded with the `image` crate, off the main thread: gdk-pixbuf often lacks WebP.
- Other apps' clipboards list only MIME types: `union_deserialize_types()`.

## Testing the UI

On Xvfb, never the real screen. Needs `xorg-server-xvfb`, `xdotool`, ImageMagick.

```sh
Xvfb :99 -screen 0 1280x800x24 -nolisten tcp &
mkdir -p /tmp/iv/config/net.xiupos.IllustShelf.Gtk /tmp/iv/cache /tmp/iv/pics
echo '{"folder":"/tmp/iv/pics","zoom":192}' > /tmp/iv/config/net.xiupos.IllustShelf.Gtk/config.json
dbus-run-session -- env GTK_A11Y=none DISPLAY=:99 WAYLAND_DISPLAY= GDK_BACKEND=x11 GSK_RENDERER=cairo GDK_DEBUG=no-portals XDG_CONFIG_HOME=/tmp/iv/config XDG_CACHE_HOME=/tmp/iv/cache ./target/debug/illust-shelf-gtk
```

Click with `DISPLAY=:99 xdotool mousemove X Y click 1`; look with `DISPLAY=:99 import -window root /tmp/iv/shot.png`.

- `dbus-run-session`, or it hands off to the user's instance; `GDK_DEBUG=no-portals`, or file dialogs open on the real display.
- Stop it by PID, after checking `/proc/<pid>/exe` is under `target/`: `pkill` kills the user's instance or the shell.
- Take a screenshot before clicking by coordinates. Don't click what launches another app.
- No window manager: the window is at (0, 0), 1100×760, and cannot go fullscreen.
- `Escape` on the detail page goes back. `xdotool type` sends no newlines to a `TextView`: `key Return`.
- GIO does not trash on `/tmp`: use a folder under home, with `XDG_DATA_HOME` beside it.
- Input methods: a separate `fcitx5 --disable=wayland,notificationitem -r` on `:99` with a copy of the user's config, the app with `GTK_IM_MODULE=fcitx`, in one `dbus-run-session`.

Not testable on Xvfb: scrolling smoothness, fullscreen, drag and drop, file dialogs, launching other apps.
