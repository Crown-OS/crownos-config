//! The file manager: how folders are listed and what happens when a drive is
//! plugged in.
//!
//! The consumer is crownos-files, which follows this file while it runs.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SortKey {
    #[default]
    Name,
    Modified,
    Created,
    Size,
    Kind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ViewMode {
    #[default]
    Grid,
    List,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagColor {
    pub name: String,
    /// `0xRRGGBB`.
    pub rgb: u32,
}

fn default_tags() -> Vec<TagColor> {
    [
        ("Red", 0xe5484d),
        ("Orange", 0xd97706),
        ("Yellow", 0xfbbf24),
        ("Green", 0x4ade80),
        ("Blue", 0x3b82f6),
        ("Purple", 0x8f6dfb),
        ("Gray", 0xa1a1aa),
    ]
    .into_iter()
    .map(|(name, rgb)| TagColor {
        name: name.to_owned(),
        rgb,
    })
    .collect()
}

crate::section! {
    pub struct Files in "files", keys FilesKey {
        /// List dotfiles and other hidden entries.
        pub show_hidden as ShowHidden: bool = false,

        /// What folders are ordered by.
        pub sort_by as SortBy: SortKey = SortKey::Name,

        /// Reverse the order `sort_by` gives.
        pub sort_reverse as SortReverse: bool = false,

        /// Keep folders above files whatever the sort key.
        pub dirs_first as DirsFirst: bool = true,

        /// Icons or rows.
        pub view_mode as View: ViewMode = ViewMode::Grid,

        /// How large icons are drawn in the icon view, from 0.75 to 2.0. The file manager rounds
        /// it to its nearest zoom step.
        pub grid_zoom as GridZoom: f32 = 1.0,

        /// How large rows are drawn in the list view, from 0.75 to 2.0. The file manager rounds
        /// it to its nearest zoom step.
        pub list_zoom as ListZoom: f32 = 1.0,

        /// Show the Details inspector on the right of the window.
        pub details_visible as DetailsVisible: bool = true,

        /// Show only icons in the left sidebar, with the names as tooltips.
        pub sidebar_compact as SidebarCompact: bool = false,

        /// Mount removable drives as soon as they are plugged in.
        pub automount as Automount: bool = true,

        /// Open a window on a drive after mounting it automatically.
        pub automount_open as AutomountOpen: bool = false,

        /// Ask before deleting without the trash.
        pub confirm_permanent_delete as ConfirmPermanentDelete: bool = true,

        /// The tags offered in the tag menu and the color each is drawn in.
        pub tags as Tags: Vec<TagColor> = default_tags(),

        /// Folders pinned to the sidebar, in the order they are listed.
        pub pinned as Pinned: Vec<PathBuf> = Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_file_gives_the_defaults() {
        let files: Files = ron::from_str("()").unwrap_or_default();
        assert_eq!(files, Files::default());
        assert!(files.automount);
        assert_eq!(files.tags.len(), 7);
    }

    #[test]
    fn a_partial_file_keeps_the_other_defaults() {
        let files: Files =
            ron::from_str("(show_hidden: true, view_mode: List)").unwrap_or_default();
        assert!(files.show_hidden);
        assert_eq!(files.view_mode, ViewMode::List);
        assert!(files.dirs_first);
    }

    #[test]
    fn the_zoom_keys_default_to_full_size_and_read_back() {
        let files = Files::default();
        assert_eq!((files.grid_zoom, files.list_zoom), (1.0, 1.0));
        let files: Files = ron::from_str("(grid_zoom: 1.5, list_zoom: 0.75)").unwrap_or_default();
        assert_eq!((files.grid_zoom, files.list_zoom), (1.5, 0.75));
    }

    #[test]
    fn the_sidebar_keys_default_to_the_full_window_and_read_back() {
        let files = Files::default();
        assert!(files.details_visible && !files.sidebar_compact);
        let files: Files =
            ron::from_str("(details_visible: false, sidebar_compact: true)").unwrap_or_default();
        assert!(!files.details_visible && files.sidebar_compact);
    }
}
