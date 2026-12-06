// SPDX-License-Identifier: GPL-3.0-or-later
//! Wakes the window when background work has something new.
//!
//! On Windows the window is still egui, so this is egui's own context. On
//! Linux it's a small handle that tells the Qt window to read the new state.

#[cfg(windows)]
pub type Waker = eframe::egui::Context;

#[cfg(not(windows))]
#[derive(Clone, Default)]
pub struct Waker(Option<std::sync::Arc<dyn Fn() + Send + Sync>>);

#[cfg(not(windows))]
impl Waker {
    pub fn new(f: impl Fn() + Send + Sync + 'static) -> Self {
        Self(Some(std::sync::Arc::new(f)))
    }

    /// Something changed: the window reads the state again soon.
    pub fn request_repaint(&self) {
        if let Some(f) = &self.0 {
            f();
        }
    }
}
