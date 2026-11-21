//! Widgets and helpers shared by the components.

use crate::library::Library;
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Shared by the components. The app replaces its content on reload
pub type Lib = Rc<RefCell<Library>>;

/// The local time in ISO 8601 with an offset, for `added`
pub fn now() -> String {
    glib::DateTime::now_local().and_then(|d| d.format("%FT%T%:z")).map(|s| s.to_string()).unwrap_or_default()
}

/// The last part of a path, to show; "" if there is none
pub fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// A decoded image, to show
pub fn texture(image: image::RgbaImage) -> gdk::MemoryTexture {
    let (width, height) = (image.width() as i32, image.height() as i32);
    let bytes = glib::Bytes::from_owned(image.into_raw());
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, width as usize * 4)
}

// MARK: - Actions

/// Calls `f` on a key press that no focused widget used
pub fn shortcut(widget: &impl IsA<gtk::Widget>, trigger: &str, f: impl Fn() -> glib::Propagation + 'static) {
    let action = gtk::CallbackAction::new(move |_, _| f());
    let controller = gtk::ShortcutController::new();
    controller.add_shortcut(gtk::Shortcut::new(gtk::ShortcutTrigger::parse_string(trigger), Some(action)));
    widget.add_controller(controller);
}

/// Adds an action without a parameter to a window or a group
pub fn action(map: &impl IsA<gio::ActionMap>, name: &str, f: impl Fn() + 'static) -> gio::SimpleAction {
    let action = gio::SimpleAction::new(name, None);
    action.connect_activate(move |_, _| f());
    map.add_action(&action);
    action
}

/// Opens a menu made by `model` on a right click or a long press, where it was
pub fn context_menu(widget: &impl IsA<gtk::Widget>, model: impl Fn() -> gio::Menu + 'static) {
    let model = Rc::new(model);
    let popup = move |widget: &gtk::Widget, x: f64, y: f64| {
        let popover = gtk::PopoverMenu::from_model(Some(&model()));
        popover.set_parent(widget);
        popover.set_has_arrow(false);
        popover.set_halign(gtk::Align::Start);
        popover.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
        popover.connect_closed(|p| {
            // After the chosen item's action, which needs the popover in the tree
            let p = p.clone();
            glib::idle_add_local_once(move || p.unparent());
        });
        popover.popup();
    };
    let click = gtk::GestureClick::builder().button(gdk::BUTTON_SECONDARY).build();
    let p = popup.clone();
    click.connect_pressed(move |g, _, x, y| g.widget().iter().for_each(|w| p(w, x, y)));
    widget.add_controller(click);
    let press = gtk::GestureLongPress::builder().touch_only(true).build();
    press.connect_pressed(move |g, x, y| g.widget().iter().for_each(|w| popup(w, x, y)));
    widget.add_controller(press);
}

/// A menu of items (labels and actions) whose actions all get `target`
pub fn menu_of(items: &[(&str, &str)], target: &glib::Variant) -> gio::Menu {
    let menu = gio::Menu::new();
    for (label, action) in items {
        let item = gio::MenuItem::new(Some(label), None);
        item.set_action_and_target_value(Some(action), Some(target));
        menu.append_item(&item);
    }
    menu
}

/// Adds an action whose parameter is a `T`, such as the item a menu was opened on
pub fn action_with<T: glib::variant::FromVariant + glib::variant::StaticVariantType>(
    map: &impl IsA<gio::ActionMap>,
    name: &str,
    f: impl Fn(T) + 'static,
) {
    let action = gio::SimpleAction::new(name, Some(&T::static_variant_type()));
    action.connect_activate(move |_, value| {
        if let Some(value) = value.and_then(|v| v.get::<T>()) {
            f(value);
        }
    });
    map.add_action(&action);
}

/// A tag's menu: renaming and removing it, which the window does
pub fn tag_menu(tag: &str) -> gio::Menu {
    menu_of(&[("Rename Tag…", "win.rename-tag"), ("Remove Tag…", "win.remove-tag")], &tag.to_variant())
}

pub fn menu_button(menu: &gio::Menu) -> gtk::MenuButton {
    gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(menu)
        .primary(true)
        .tooltip_text("Main Menu")
        .build()
}

// MARK: - Layout

/// A page's content, which may shrink to the window's minimum size, and holds the page's
/// breakpoints
pub fn bin(content: &impl IsA<gtk::Widget>) -> adw::BreakpointBin {
    adw::BreakpointBin::builder().width_request(360).height_request(300).child(content).build()
}

pub fn boxed_list() -> gtk::ListBox {
    gtk::ListBox::builder().selection_mode(gtk::SelectionMode::None).css_classes(["boxed-list"]).build()
}

pub fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(child).build()
}

// MARK: - Search

/// A search entry in a search bar under the header, above the content. The bar opens from a
/// header button, Ctrl+F, or typing
pub struct SearchView {
    pub view: adw::ToolbarView,
    pub bar: gtk::SearchBar,
}

/// `search` gets the text as it changes
pub fn search_view(
    header: &adw::HeaderBar,
    content: &impl IsA<gtk::Widget>,
    search: impl Fn(String) + 'static,
) -> SearchView {
    let entry = gtk::SearchEntry::builder().placeholder_text("Search").build();
    entry.connect_search_changed(move |entry| search(entry.text().into()));
    let clamp = adw::Clamp::builder().maximum_size(400).child(&entry).build();
    let bar = gtk::SearchBar::builder().child(&clamp).build();
    bar.connect_entry(&entry);
    let toggle =
        gtk::ToggleButton::builder().icon_name("system-search-symbolic").tooltip_text("Search").build();
    toggle.bind_property("active", &bar, "search-mode-enabled").bidirectional().build();
    header.pack_end(&toggle);
    // Only while shown: otherwise typing on another page would open this page's search
    bar.connect_map(|bar| bar.set_key_capture_widget(bar.root().as_ref()));
    bar.connect_unmap(|bar| bar.set_key_capture_widget(gtk::Widget::NONE));

    let view = adw::ToolbarView::builder().content(content).build();
    view.add_top_bar(header);
    view.add_top_bar(&bar);
    let b = bar.downgrade();
    shortcut(&view, "<Control>f", move || {
        b.upgrade().iter().for_each(|b| b.set_search_mode(!b.is_search_mode()));
        glib::Propagation::Stop
    });
    SearchView { view, bar }
}

/// Fills `stack` with `content` and a "No Results" page; `show_results` picks one
pub fn add_results(stack: &gtk::Stack, content: &impl IsA<gtk::Widget>) {
    stack.add_named(content, Some("content"));
    let status = adw::StatusPage::builder().icon_name("edit-find-symbolic").title("No Results").build();
    stack.add_named(&status, Some("empty"));
}

pub fn show_results(stack: &gtk::Stack, any: bool) {
    stack.set_visible_child_name(if any { "content" } else { "empty" });
}

// MARK: - Trash

/// Asks whether to move the images and their sidecars to the trash: one image, or a set's. Then
/// does, and calls `done` with the images and the result, which is the first error, if any
pub fn ask_trash(
    parent: &impl IsA<gtk::Widget>,
    lib: &Lib,
    paths: Vec<PathBuf>,
    done: impl Fn(Vec<PathBuf>, Result<(), String>) + 'static,
) {
    let body = match &paths[..] {
        [path] => format!("“{}” and its sidecar will be moved to the trash.", file_name(path)),
        _ => format!("These {} and their sidecars will be moved to the trash.", images(paths.len())),
    };
    let dialog = adw::AlertDialog::new(Some("Move to Trash?"), Some(&body));
    dialog.add_responses(&[("cancel", "_Cancel"), ("trash", "_Move to Trash")]);
    dialog.set_response_appearance("trash", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    let lib = lib.clone();
    dialog.connect_response(Some("trash"), move |_, _| {
        let mut lib = lib.borrow_mut();
        let errors: Vec<String> = paths.iter().filter_map(|path| trash(&mut lib, path).err()).collect();
        drop(lib);
        done(paths.clone(), errors.into_iter().next().map_or(Ok(()), Err));
    });
    dialog.present(Some(parent));
}

/// Moves the image and its sidecar to the trash, not deleting them, so that it can be undone in
/// Files, and leaves the image out of the library. Returns what to tell the user
fn trash(lib: &mut Library, path: &Path) -> Result<(), String> {
    // Not the folder itself, which is the file of the empty ID
    if lib.get(path).is_none() {
        return Err("The image is gone".into());
    }
    let trash = |p: &Path| match p.exists() {
        true => gio::File::for_path(p).trash(gio::Cancellable::NONE),
        false => Ok(()),
    };
    let result = trash(&lib.file(path)).and_then(|_| trash(&lib.sidecar(path)));
    // Gone, if only the sidecar is left
    if !lib.file(path).exists() {
        lib.forget(path);
    }
    result.map_err(|e| format!("Could not move to the trash: {}", e.message()))
}

// MARK: - Tags

/// Asks for a new name for the tag, then calls `done` with it. The name can be chosen only when
/// it is new
pub fn ask_rename(parent: &impl IsA<gtk::Widget>, tag: &str, done: impl Fn(String) + 'static) {
    let field = gtk::Entry::builder().text(tag).activates_default(true).build();
    // Focused when shown: opened from a menu, which gives the focus back as it closes
    field.connect_map(|f| {
        f.grab_focus();
    });
    let dialog = adw::AlertDialog::builder()
        .heading("Rename Tag")
        .body("Every image with it is changed. A name in use already merges the two.")
        .extra_child(&field)
        .build();
    dialog.add_responses(&[("cancel", "_Cancel"), ("rename", "_Rename")]);
    dialog.set_response_appearance("rename", adw::ResponseAppearance::Suggested);
    dialog.set_default_response(Some("rename"));
    dialog.set_close_response("cancel");
    dialog.set_response_enabled("rename", false);
    let (d, old) = (dialog.downgrade(), tag.to_owned());
    field.connect_changed(move |f| {
        let new = f.text();
        let new = new.trim();
        d.upgrade().iter().for_each(|d| d.set_response_enabled("rename", !new.is_empty() && new != old));
    });
    let f = field.clone();
    dialog.connect_response(Some("rename"), move |_, _| done(f.text().into()));
    dialog.present(Some(parent));
}

/// Asks whether to take the tag off the `count` images that have it, then calls `done`
pub fn ask_remove(parent: &impl IsA<gtk::Widget>, tag: &str, count: usize, done: impl Fn() + 'static) {
    let dialog = adw::AlertDialog::new(
        Some(&format!("Remove “{tag}”?")),
        Some(&format!("It is taken off {}, which stay.", images(count))),
    );
    dialog.add_responses(&[("cancel", "_Cancel"), ("remove", "_Remove")]);
    dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    dialog.connect_response(Some("remove"), move |_, _| done());
    dialog.present(Some(parent));
}

/// "1 image", "2 images"
pub fn images(n: usize) -> String {
    format!("{n} image{}", if n == 1 { "" } else { "s" })
}

// MARK: - Thumbnails

/// The textures of the thumbnails decoded last. Scrolling binds an item to a tile again and again
/// as GTK reuses tiles; each would decode the file anew otherwise
#[derive(Default)]
struct Textures {
    textures: HashMap<PathBuf, (gdk::Texture, u64)>,
    /// Counts the uses, to tell the textures used last
    clock: u64,
}

thread_local! {
    static TEXTURES: RefCell<Textures> = RefCell::default();
}

/// How many textures are kept. The galleries' tiles hold about 500 of them anyway
const TEXTURES_KEPT: usize = 600;

/// Shows the thumbnail in `picture`
pub fn show_thumb(picture: &gtk::Picture, thumb: &Path) {
    picture.set_paintable(thumb_texture(thumb).as_ref());
}

fn thumb_texture(thumb: &Path) -> Option<gdk::Texture> {
    TEXTURES.with_borrow_mut(|t| {
        t.clock += 1;
        if let Some((texture, used)) = t.textures.get_mut(thumb) {
            *used = t.clock;
            return Some(texture.clone());
        }
        let texture = gdk::Texture::from_filename(thumb).ok()?;
        // The half used longest ago goes
        if t.textures.len() >= TEXTURES_KEPT {
            let mut used: Vec<u64> = t.textures.values().map(|(_, used)| *used).collect();
            used.sort_unstable();
            let since = used[used.len() / 2];
            t.textures.retain(|_, (_, used)| *used >= since);
        }
        t.textures.insert(thumb.to_owned(), (texture.clone(), t.clock));
        Some(texture)
    })
}

/// Drops the textures kept, after a load that may have remade the thumbnails
pub fn forget_textures() {
    TEXTURES.with_borrow_mut(|t| t.textures.clear());
}

/// A square thumbnail that fills its tile
pub fn thumbnail() -> gtk::Picture {
    gtk::Picture::builder()
        .content_fit(gtk::ContentFit::Cover)
        .can_shrink(true)
        .overflow(gtk::Overflow::Hidden)
        .build()
}

/// Makes `grid` a gallery of square tiles: at least as wide as the zoom (in CSS), stretched to
/// fill the row
pub fn tile_grid(grid: &gtk::GridView) {
    grid.set_single_click_activate(true);
    // GTK keeps about 30 rows of this many tiles, each with its thumbnail, whatever is shown
    grid.set_max_columns(16);
    // Rows as tall as a square thumbnail at the stretched width, not at the minimum
    grid.set_vscroll_policy(gtk::ScrollablePolicy::Natural);
    grid.add_css_class("gallery");
}
