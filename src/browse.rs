//! The lists of the top page: a gallery of thumbnails (also used for one tag's images), and the
//! search, which shows the tags by namespace until something is typed, then the tags and the
//! images that match.

use crate::library::{self, Tag};
use crate::ui::{self, Lib};
use adw::prelude::*;
use gtk::{gio, glib};
use relm4::prelude::*;
use relm4::typed_view::grid::{RelmGridItem, TypedGridView};
use std::cell::RefCell;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::rc::Rc;

// MARK: - Gallery

pub struct Gallery {
    lib: Lib,
    tag: Option<String>,
    query: String,
    /// The images shown, in order
    paths: Vec<PathBuf>,
}

pub struct GalleryWidgets {
    /// The grid, or "No Results"
    stack: gtk::Stack,
    grid: TypedGridView<Thumb, gtk::NoSelection>,
}

#[derive(Debug)]
pub enum GalleryMsg {
    /// Shows the images of the tag, or all of them, with no search
    Show(Option<String>),
    Search(String),
    Activated(u32),
    /// Asks, then moves the image to the trash
    Trash(PathBuf),
    /// Leaves out an image that is gone, keeping the scroll position
    Removed(PathBuf),
}

#[derive(Debug)]
pub enum GalleryOutput {
    Open(Open),
    /// The image was moved to the trash, or an error
    Trashed(PathBuf, Result<(), String>),
}

/// An image was chosen: the gallery's images, and the position of the chosen one
#[derive(Debug, Clone)]
pub struct Open {
    pub paths: Vec<PathBuf>,
    pub index: usize,
}

/// An image, and its thumbnail
struct Thumb {
    path: PathBuf,
    thumb: PathBuf,
}

impl RelmGridItem for Thumb {
    type Root = gtk::Picture;
    /// The image shown, for the menu
    type Widgets = Rc<RefCell<PathBuf>>;

    fn setup(_: &gtk::ListItem) -> (gtk::Picture, Self::Widgets) {
        let picture = ui::thumbnail();
        let path = Rc::<RefCell<PathBuf>>::default();
        let p = path.clone();
        ui::context_menu(&picture, move || {
            let bytes = p.borrow().as_os_str().as_bytes().to_vec();
            ui::menu_of(&[("Move to Trash", "gallery.trash")], &bytes.to_variant())
        });
        (picture, path)
    }

    fn bind(&mut self, path: &mut Self::Widgets, picture: &mut gtk::Picture) {
        picture.set_filename(Some(&self.thumb));
        *path.borrow_mut() = self.path.clone();
    }
}

impl Component for Gallery {
    type Init = Lib;
    type Input = GalleryMsg;
    type Output = GalleryOutput;
    type CommandOutput = ();
    type Root = gtk::Stack;
    type Widgets = GalleryWidgets;

    fn init_root() -> gtk::Stack {
        gtk::Stack::new()
    }

    fn init(lib: Lib, root: gtk::Stack, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let grid = TypedGridView::new();
        ui::tile_grid(&grid.view);
        let s = sender.clone();
        grid.view.connect_activate(move |_, position| s.input(GalleryMsg::Activated(position)));
        // The tiles' menus
        let actions = gio::SimpleActionGroup::new();
        let trash = gio::SimpleAction::new("trash", Some(glib::VariantTy::BYTE_STRING));
        trash.connect_activate(move |_, bytes| {
            if let Some(bytes) = bytes.and_then(|b| b.get::<Vec<u8>>()) {
                sender.input(GalleryMsg::Trash(std::ffi::OsString::from_vec(bytes).into()));
            }
        });
        actions.add_action(&trash);
        root.insert_action_group("gallery", Some(&actions));
        ui::add_results(&root, &ui::scrolled(&grid.view));
        let model = Gallery { lib, tag: None, query: String::new(), paths: Vec::new() };
        ComponentParts { model, widgets: GalleryWidgets { stack: root, grid } }
    }

    fn update_with_view(
        &mut self,
        w: &mut GalleryWidgets,
        msg: GalleryMsg,
        sender: ComponentSender<Self>,
        root: &gtk::Stack,
    ) {
        match msg {
            GalleryMsg::Show(tag) => {
                (self.tag, self.query) = (tag, String::new());
                self.refresh(w);
            }
            GalleryMsg::Search(query) => {
                self.query = query;
                self.refresh(w);
            }
            GalleryMsg::Activated(position) => {
                let open = Open { paths: self.paths.clone(), index: position as usize };
                let _ = sender.output(GalleryOutput::Open(open));
            }
            // Then the app has the galleries leave it out
            GalleryMsg::Trash(path) => ui::ask_trash(root, &self.lib, path, move |path, result| {
                let _ = sender.output(GalleryOutput::Trashed(path, result));
            }),
            GalleryMsg::Removed(path) => {
                if let Some(i) = self.paths.iter().position(|p| *p == path) {
                    self.paths.remove(i);
                    w.grid.remove(i as u32);
                    // The focus goes to the next tile, not the first, which would scroll to the top
                    if let Some(next) = i.checked_sub((i == self.paths.len()) as usize) {
                        w.grid.view.scroll_to(next as u32, gtk::ListScrollFlags::FOCUS, None);
                    }
                }
                ui::show_results(&w.stack, !self.paths.is_empty());
            }
        }
    }
}

impl Gallery {
    /// Shows the images of the tag that match the search
    fn refresh(&mut self, w: &mut GalleryWidgets) {
        let lib = self.lib.borrow();
        self.paths = lib.paths(self.tag.as_deref(), &self.query);
        w.grid.clear();
        w.grid.extend_from_iter(
            self.paths.iter().map(|path| Thumb { path: path.clone(), thumb: lib.thumb(path) }),
        );
        ui::show_results(&w.stack, !self.paths.is_empty());
    }
}

// MARK: - Search

type Grid = TypedGridView<Tile, gtk::NoSelection>;

/// The top page's search. Until something is typed, the tags by namespace, to browse; then the
/// tags and the images that match
pub struct Search {
    lib: Lib,
    tags: Vec<Tag>,
    query: String,
    /// The tags of each namespace
    sections: Vec<(String, Vec<Tag>)>,
    /// The tags that match the search
    found: Vec<Tag>,
    gallery: Controller<Gallery>,
}

pub struct SearchWidgets {
    /// "tags", "none" when there are no tags, or "results"
    stack: gtk::Stack,
    sections: gtk::Box,
    /// A row of tiles per section
    rows: Vec<Grid>,
    /// The tags that match, in a row above the images
    found: Grid,
    found_row: gtk::ScrolledWindow,
}

#[derive(Debug)]
pub enum SearchMsg {
    /// Reads the tags again
    Refresh,
    Search(String),
    /// Leaves out an image that is gone
    Removed(PathBuf),
    /// A tile of a section, or of the tags found
    Activated(Option<usize>, u32),
    /// Asks for a new name for the tag
    Rename(String),
    /// Renames the tag in every image that has it
    Renamed(String, String),
    /// Asks whether to remove the tag
    Remove(String),
    /// Takes the tag off every image that has it
    Untag(String),
}

#[derive(Debug)]
pub enum SearchOutput {
    /// Opens the tag's gallery
    ShowTag(String),
    /// Searches for the text
    Search(String),
    Toast(String),
    Gallery(GalleryOutput),
}

/// A tag's cover image under a dark gradient, with its name and count
struct Tile {
    name: String,
    /// Without the namespace, where a heading names it
    label: String,
    count: usize,
    thumb: PathBuf,
}

struct TileWidgets {
    /// The tag shown, for the menu
    name: Rc<RefCell<String>>,
    picture: gtk::Picture,
    label: gtk::Label,
    count: gtk::Label,
}

impl Tile {
    fn new(lib: &Lib, tag: &Tag, short: bool) -> Self {
        let label = if short { tag.short() } else { &tag.name };
        Tile {
            name: tag.name.clone(),
            label: format!("#{label}"),
            count: tag.count,
            thumb: lib.borrow().thumb(&tag.cover),
        }
    }
}

impl RelmGridItem for Tile {
    type Root = gtk::Overlay;
    type Widgets = TileWidgets;

    fn setup(_: &gtk::ListItem) -> (gtk::Overlay, TileWidgets) {
        let label = |class: &str| {
            gtk::Label::builder()
                .wrap(true)
                .wrap_mode(gtk::pango::WrapMode::WordChar)
                .lines(2)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .justify(gtk::Justification::Center)
                .css_classes([class])
                .build()
        };
        let widgets = TileWidgets {
            name: Rc::default(),
            picture: ui::thumbnail(),
            label: label("tag"),
            count: label("count"),
        };
        let text = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .valign(gtk::Align::End)
            .margin_start(8)
            .margin_end(8)
            .margin_bottom(10)
            .build();
        text.append(&widgets.label);
        text.append(&widgets.count);
        let tile = gtk::Overlay::builder().child(&widgets.picture).css_classes(["tag-tile"]).build();
        tile.add_overlay(&gtk::Box::builder().css_classes(["shade"]).build());
        tile.add_overlay(&text);
        let name = widgets.name.clone();
        ui::context_menu(&tile, move || {
            let items = [("Rename Tag…", "search.rename"), ("Remove Tag…", "search.remove")];
            ui::menu_of(&items, &name.borrow().to_variant())
        });
        (tile, widgets)
    }

    fn bind(&mut self, widgets: &mut TileWidgets, tile: &mut gtk::Overlay) {
        *widgets.name.borrow_mut() = self.name.clone();
        widgets.picture.set_filename(Some(&self.thumb));
        widgets.label.set_label(&self.label);
        widgets.count.set_label(&self.count.to_string());
        tile.set_tooltip_text(Some(&self.name));
    }
}

/// Tag tiles in one scrolling row. `section` is its position among the sections, or `None` for
/// the tags found
fn shelf(section: Option<usize>, sender: &ComponentSender<Search>) -> (Grid, gtk::ScrolledWindow) {
    let grid = Grid::new();
    grid.view.set_single_click_activate(true);
    grid.view.add_css_class("gallery");
    grid.view.set_orientation(gtk::Orientation::Horizontal);
    grid.view.set_max_columns(1);
    let s = sender.clone();
    grid.view.connect_activate(move |_, position| s.input(SearchMsg::Activated(section, position)));
    let row = gtk::ScrolledWindow::builder()
        .vscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(false)
        .child(&grid.view)
        .build();
    (grid, row)
}

/// A namespace ("" for the tags without one): a heading that searches for its tags, and its row
fn section(space: &str, row: &gtk::ScrolledWindow, sender: &ComponentSender<Search>) -> gtk::Box {
    // "Creator" for `creator`
    let mut chars = space.chars();
    let title: String = match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => "Other Tags".into(),
    };
    let content = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    content.append(&gtk::Label::builder().label(title).css_classes(["title-4"]).build());
    let heading = gtk::Button::builder()
        .child(&content)
        .halign(gtk::Align::Start)
        .margin_start(6)
        .margin_top(12)
        .css_classes(["flat"])
        .build();
    // Tags without a namespace have no prefix to search for
    if space.is_empty() {
        heading.set_can_target(false);
    } else {
        content.append(&gtk::Image::from_icon_name("go-next-symbolic"));
        let (s, prefix) = (sender.clone(), format!("{space}:"));
        heading.connect_clicked(move |_| s.output(SearchOutput::Search(prefix.clone())).unwrap());
    }
    let section = gtk::Box::new(gtk::Orientation::Vertical, 0);
    section.append(&heading);
    section.append(row);
    section
}

impl Component for Search {
    type Init = Lib;
    type Input = SearchMsg;
    type Output = SearchOutput;
    type CommandOutput = ();
    type Root = gtk::Stack;
    type Widgets = SearchWidgets;

    fn init_root() -> gtk::Stack {
        gtk::Stack::new()
    }

    fn init(lib: Lib, stack: gtk::Stack, sender: ComponentSender<Self>) -> ComponentParts<Self> {
        let sections = gtk::Box::builder().orientation(gtk::Orientation::Vertical).margin_bottom(12).build();
        stack.add_named(&ui::scrolled(&sections), Some("tags"));
        let none = adw::StatusPage::builder()
            .icon_name("user-bookmarks-symbolic")
            .title("No Tags")
            .description("Tags you add to illustrations appear here.")
            .build();
        stack.add_named(&none, Some("none"));
        let gallery =
            Gallery::builder().launch(lib.clone()).forward(sender.output_sender(), SearchOutput::Gallery);
        let (found, found_row) = shelf(None, &sender);
        let results = gtk::Box::new(gtk::Orientation::Vertical, 0);
        results.append(&found_row);
        gallery.widget().set_vexpand(true);
        results.append(gallery.widget());
        stack.add_named(&results, Some("results"));
        // The tiles' menus
        let actions = gio::SimpleActionGroup::new();
        for (name, msg) in
            [("rename", SearchMsg::Rename as fn(String) -> SearchMsg), ("remove", SearchMsg::Remove)]
        {
            let action = gio::SimpleAction::new(name, Some(glib::VariantTy::STRING));
            let s = sender.clone();
            action.connect_activate(move |_, tag| {
                if let Some(tag) = tag.and_then(|t| t.get::<String>()) {
                    s.input(msg(tag));
                }
            });
            actions.add_action(&action);
        }
        stack.insert_action_group("search", Some(&actions));
        let model = Search {
            lib,
            tags: Vec::new(),
            query: String::new(),
            sections: Vec::new(),
            found: Vec::new(),
            gallery,
        };
        ComponentParts {
            model,
            widgets: SearchWidgets { stack, sections, rows: Vec::new(), found, found_row },
        }
    }

    fn update_with_view(
        &mut self,
        w: &mut SearchWidgets,
        msg: SearchMsg,
        sender: ComponentSender<Self>,
        root: &gtk::Stack,
    ) {
        match msg {
            SearchMsg::Refresh => {
                self.tags = self.lib.borrow().tags();
                self.sections = library::sections(&self.tags);
                while let Some(child) = w.sections.first_child() {
                    w.sections.remove(&child);
                }
                w.rows.clear();
                for (i, (space, tags)) in self.sections.iter().enumerate() {
                    let (mut grid, row) = shelf(Some(i), &sender);
                    grid.extend_from_iter(tags.iter().map(|tag| Tile::new(&self.lib, tag, true)));
                    w.sections.append(&section(space, &row, &sender));
                    w.rows.push(grid);
                }
                self.show_found(w);
            }
            SearchMsg::Search(query) => {
                self.query = query.trim().to_owned();
                // The images of the tags found match too, so the gallery says when nothing does
                if !self.query.is_empty() {
                    self.gallery.emit(GalleryMsg::Search(query));
                }
                self.show_found(w);
            }
            SearchMsg::Removed(path) => self.gallery.emit(GalleryMsg::Removed(path)),
            SearchMsg::Activated(section, position) => {
                let tags = section.map_or(Some(&self.found), |i| self.sections.get(i).map(|(_, tags)| tags));
                if let Some(tag) = tags.and_then(|tags| tags.get(position as usize)) {
                    sender.output(SearchOutput::ShowTag(tag.name.clone())).unwrap();
                }
            }
            SearchMsg::Rename(tag) => ask_rename(root, tag, &sender),
            SearchMsg::Renamed(old, new) => {
                let result = self.lib.borrow_mut().rename_tag(&old, &new, &ui::now());
                self.retagged("Renamed in", result, &sender);
            }
            SearchMsg::Remove(tag) => {
                let count = self.tags.iter().find(|t| t.name == tag).map_or(0, |t| t.count);
                ask_remove(root, tag, count, &sender);
            }
            SearchMsg::Untag(tag) => {
                let result = self.lib.borrow_mut().remove_tag(&tag, &ui::now());
                self.retagged("Removed from", result, &sender);
            }
        }
    }
}

/// Asks for a new name for the tag, then renames it. The name can be chosen only when it is new
fn ask_rename(parent: &gtk::Stack, tag: String, sender: &ComponentSender<Search>) {
    let field = gtk::Entry::builder().text(&tag).activates_default(true).build();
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
    let (d, old) = (dialog.downgrade(), tag.clone());
    field.connect_changed(move |f| {
        let new = f.text();
        let new = new.trim();
        d.upgrade().iter().for_each(|d| d.set_response_enabled("rename", !new.is_empty() && new != old));
    });
    let (f, s) = (field.clone(), sender.clone());
    dialog.connect_response(Some("rename"), move |_, _| {
        s.input(SearchMsg::Renamed(tag.clone(), f.text().into()))
    });
    dialog.present(Some(parent));
}

/// Asks whether to take the tag off the `count` images that have it, then does
fn ask_remove(parent: &gtk::Stack, tag: String, count: usize, sender: &ComponentSender<Search>) {
    let dialog = adw::AlertDialog::new(
        Some(&format!("Remove “{tag}”?")),
        Some(&format!("It is taken off {}, which stay.", images(count))),
    );
    dialog.add_responses(&[("cancel", "_Cancel"), ("remove", "_Remove")]);
    dialog.set_response_appearance("remove", adw::ResponseAppearance::Destructive);
    dialog.set_default_response(Some("cancel"));
    dialog.set_close_response("cancel");
    let s = sender.clone();
    dialog.connect_response(Some("remove"), move |_, _| s.input(SearchMsg::Untag(tag.clone())));
    dialog.present(Some(parent));
}

/// "1 image", "2 images"
fn images(n: usize) -> String {
    format!("{n} image{}", if n == 1 { "" } else { "s" })
}

impl Search {
    /// Tells how renaming or removing a tag went, and shows the tags again
    fn retagged(&self, done: &str, (changed, failed): (usize, usize), sender: &ComponentSender<Search>) {
        let text = match failed {
            0 => format!("{done} {}", images(changed)),
            n => format!("{done} {}; {} could not be changed", images(changed), images(n)),
        };
        sender.output(SearchOutput::Toast(text)).unwrap();
        sender.input(SearchMsg::Refresh);
    }

    /// Shows the tags that match the search, and the page for it
    fn show_found(&mut self, w: &mut SearchWidgets) {
        self.found = library::search_tags(&self.tags, &self.query);
        w.found.clear();
        w.found.extend_from_iter(self.found.iter().map(|tag| Tile::new(&self.lib, tag, false)));
        w.found_row.set_visible(!self.found.is_empty());
        let page = match (self.query.is_empty(), self.tags.is_empty()) {
            (false, _) => "results",
            (true, false) => "tags",
            (true, true) => "none",
        };
        w.stack.set_visible_child_name(page);
    }
}
