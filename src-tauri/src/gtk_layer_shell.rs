//! Bindings to the few functions of the system libgtk-layer-shell that the
//! overlay needs. The gtk-layer-shell crate is archived and tied to gtk 0.18.

use gtk::glib::translate::{from_glib, IntoGlib, ToGlibPtr};
use gtk::prelude::IsA;
use std::ffi::c_int;

// Values from gtk-layer-shell.h.
#[derive(Clone, Copy)]
pub enum Edge {
    Top = 2,
    Bottom = 3,
}

#[derive(Clone, Copy)]
pub enum Layer {
    Overlay = 3,
}

#[derive(Clone, Copy)]
pub enum KeyboardMode {
    None = 0,
}

mod ffi {
    use super::c_int;
    use gtk::ffi::GtkWindow;
    use gtk::glib::ffi::gboolean;

    #[link(name = "gtk-layer-shell")]
    extern "C" {
        pub fn gtk_layer_is_supported() -> gboolean;
        pub fn gtk_layer_init_for_window(window: *mut GtkWindow);
        pub fn gtk_layer_is_layer_window(window: *mut GtkWindow) -> gboolean;
        pub fn gtk_layer_set_layer(window: *mut GtkWindow, layer: c_int);
        pub fn gtk_layer_set_keyboard_mode(window: *mut GtkWindow, mode: c_int);
        pub fn gtk_layer_set_exclusive_zone(window: *mut GtkWindow, exclusive_zone: c_int);
        pub fn gtk_layer_set_anchor(window: *mut GtkWindow, edge: c_int, anchor_to_edge: gboolean);
        pub fn gtk_layer_set_margin(window: *mut GtkWindow, edge: c_int, margin_size: c_int);
    }
}

/// Must be called on the GTK main thread, after GTK is initialized.
pub fn is_supported() -> bool {
    assert!(gtk::is_initialized_main_thread());
    unsafe { from_glib(ffi::gtk_layer_is_supported()) }
}

// SAFETY for every call below: GTK objects are not `Send`, so holding one means
// we are on the main thread, and the pointer is valid while `self` is borrowed.
pub trait LayerShell: IsA<gtk::Window> {
    /// Must be called before the window is realized.
    fn init_layer_shell(&self) {
        unsafe { ffi::gtk_layer_init_for_window(self.as_ref().to_glib_none().0) }
    }

    fn is_layer_window(&self) -> bool {
        unsafe {
            from_glib(ffi::gtk_layer_is_layer_window(
                self.as_ref().to_glib_none().0,
            ))
        }
    }

    fn set_layer(&self, layer: Layer) {
        unsafe { ffi::gtk_layer_set_layer(self.as_ref().to_glib_none().0, layer as c_int) }
    }

    fn set_keyboard_mode(&self, mode: KeyboardMode) {
        unsafe { ffi::gtk_layer_set_keyboard_mode(self.as_ref().to_glib_none().0, mode as c_int) }
    }

    fn set_exclusive_zone(&self, exclusive_zone: i32) {
        unsafe { ffi::gtk_layer_set_exclusive_zone(self.as_ref().to_glib_none().0, exclusive_zone) }
    }

    fn set_anchor(&self, edge: Edge, anchor_to_edge: bool) {
        unsafe {
            ffi::gtk_layer_set_anchor(
                self.as_ref().to_glib_none().0,
                edge as c_int,
                anchor_to_edge.into_glib(),
            )
        }
    }

    fn set_layer_shell_margin(&self, edge: Edge, margin_size: i32) {
        unsafe {
            ffi::gtk_layer_set_margin(self.as_ref().to_glib_none().0, edge as c_int, margin_size)
        }
    }
}

impl<T: IsA<gtk::Window>> LayerShell for T {}
