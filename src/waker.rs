// SPDX-License-Identifier: GPL-3.0-or-later
//! Wakes the window when background work has something new.
//!
//! A small handle that tells the Qt window to read the new state.

#[derive(Clone, Default)]
pub struct Waker(Option<std::sync::Arc<dyn Fn() + Send + Sync>>);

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
