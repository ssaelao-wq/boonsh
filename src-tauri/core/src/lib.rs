//! boonsh's file manager logic without any UI toolkit: the Tauri app wraps it in commands, the native app calls it
//! directly. Nothing in here may depend on `tauri`; a module that has to report progress takes a callback or an
//! [`events::Events`] sink instead of an `AppHandle`.

pub mod dir_watch;
pub mod drives;
pub mod folder_size;
pub mod frequent;
pub mod listing;
pub mod localtime;
pub mod paste;
pub mod search;
pub mod search_run;
pub mod shell_image;
pub mod tree_newest;
pub mod zip_ops;
