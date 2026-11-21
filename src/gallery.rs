//! A gallery: a grid of thumbnails, of all images or of one tag's, which a search narrows. The
//! images of a set are one tile, which shows how many they are.

use crate::ui::{self, Lib};
use adw::prelude::*;
use gtk::gio;
use relm4::prelude::*;
use relm4::typed_view::grid::{RelmGridItem, TypedGridView};
use std::cell::RefCell;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::rc::Rc;

pub struct Gallery {
    lib: Lib,
    tag: Option<String>,
    query: String,
    /// The tiles shown, in order
    /// Each the images of one: an image, or a set's
    entries: Vec<Vec<PathBuf>>,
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
    /// Asks, then moves the tile's images to the trash: the tile's cover, or any of its images
    Trash(PathBuf),
    /// Leaves out images that are gone, keeping the scroll position
    Removed(Vec<PathBuf>),
}

#[derive(Debug)]
pub enum GalleryOutput {
    Open(Open),
    /// The images were moved to the trash, or an error
    Trashed(Vec<PathBuf>, Result<(), String>),
}

/// An image was chosen: the gallery's images, the pages of its sets too, and the position of the
/// chosen one
#[derive(Debug, Clone)]
pub struct Open {
    pub paths: Vec<PathBuf>,
    pub index: usize,
}

/// A tile: an image, or a set's images, with its cover's thumbnail
struct Thumb {
    cover: PathBuf,
    thumb: PathBuf,
    count: usize,
}

impl Thumb {
    fn new(lib: &crate::library::Library, paths: &[PathBuf]) -> Self {
        Thumb { thumb: lib.thumb(&paths[0]), cover: paths[0].clone(), count: paths.len() }
    }
}

struct ThumbWidgets {
    picture: gtk::Picture,
    /// The number of images, on a set's tile
    badge: gtk::Label,
    /// The cover, for the menu
    cover: Rc<RefCell<PathBuf>>,
}

impl RelmGridItem for Thumb {
    type Root = gtk::Overlay;
    type Widgets = ThumbWidgets;

    fn setup(_: &gtk::ListItem) -> (gtk::Overlay, ThumbWidgets) {
        let picture = ui::thumbnail();
        let badge = gtk::Label::builder()
            .halign(gtk::Align::End)
            .valign(gtk::Align::Start)
            .css_classes(["set-badge"])
            .build();
        let tile = gtk::Overlay::builder().child(&picture).build();
        tile.add_overlay(&badge);
        let cover = Rc::<RefCell<PathBuf>>::default();
        let c = cover.clone();
        ui::context_menu(&tile, move || {
            let bytes = c.borrow().as_os_str().as_bytes().to_vec();
            ui::menu_of(&[("Move to Trash", "gallery.trash")], &bytes.to_variant())
        });
        (tile, ThumbWidgets { picture, badge, cover })
    }

    fn bind(&mut self, w: &mut ThumbWidgets, _: &mut gtk::Overlay) {
        w.picture.set_filename(Some(&self.thumb));
        w.badge.set_visible(self.count > 1);
        w.badge.set_label(&self.count.to_string());
        *w.cover.borrow_mut() = self.cover.clone();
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
        ui::action_with(&actions, "trash", move |bytes: Vec<u8>| {
            sender.input(GalleryMsg::Trash(std::ffi::OsString::from_vec(bytes).into()));
        });
        root.insert_action_group("gallery", Some(&actions));
        ui::add_results(&root, &ui::scrolled(&grid.view));
        let model = Gallery { lib, tag: None, query: String::new(), entries: Vec::new() };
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
            // The tile's cover, among all the images, so that previous / next goes through the
            // pages of sets too
            GalleryMsg::Activated(position) => {
                let index = self.entries.iter().take(position as usize).map(Vec::len).sum();
                let paths = self.entries.iter().flatten().cloned().collect();
                let _ = sender.output(GalleryOutput::Open(Open { paths, index }));
            }
            // Then the app has the galleries leave them out
            GalleryMsg::Trash(path) => {
                let Some(entry) = self.entries.iter().find(|e| e.contains(&path)) else { return };
                ui::ask_trash(root, &self.lib, entry.clone(), move |paths, result| {
                    let _ = sender.output(GalleryOutput::Trashed(paths, result));
                });
            }
            GalleryMsg::Removed(gone) => {
                let lib = self.lib.borrow();
                let mut focus = None;
                // From the end, so that the positions before stay as they are
                for i in (0..self.entries.len()).rev() {
                    let entry = &mut self.entries[i];
                    let before = entry.len();
                    entry.retain(|p| !gone.contains(p));
                    if entry.len() == before {
                        continue;
                    }
                    w.grid.remove(i as u32);
                    if entry.is_empty() {
                        self.entries.remove(i);
                    } else {
                        w.grid.insert(i as u32, Thumb::new(&lib, entry));
                    }
                    focus = Some(i);
                }
                // The focus goes to the next tile, not the first, which would scroll to the top
                let len = self.entries.len();
                if let Some(next) = focus.and_then(|i| if i < len { Some(i) } else { len.checked_sub(1) }) {
                    w.grid.view.scroll_to(next as u32, gtk::ListScrollFlags::FOCUS, None);
                }
                ui::show_results(&w.stack, !self.entries.is_empty());
            }
        }
    }
}

impl Gallery {
    /// Shows the images of the tag that match the search
    fn refresh(&mut self, w: &mut GalleryWidgets) {
        let lib = self.lib.borrow();
        self.entries = lib.entries(self.tag.as_deref(), &self.query);
        w.grid.clear();
        w.grid.extend_from_iter(self.entries.iter().map(|entry| Thumb::new(&lib, entry)));
        ui::show_results(&w.stack, !self.entries.is_empty());
    }
}
