//! A gallery: a grid of thumbnails, of all images or of one tag's, which a search narrows.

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
        ui::action_with(&actions, "trash", move |bytes: Vec<u8>| {
            sender.input(GalleryMsg::Trash(std::ffi::OsString::from_vec(bytes).into()));
        });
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
