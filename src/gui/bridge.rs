// SPDX-License-Identifier: GPL-3.0-or-later
//! The one object QML talks to. `tick()` runs the logic and refreshes the
//! snapshot; `act()` passes a click on. Everything else is in appcore.
//!
//! The snapshot goes to QML in three parts (the top of the window, the page,
//! the pop-ups), and each part only when it changed: during a test the page
//! changes every second, but the rest of the window doesn't redraw.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    #[auto_cxx_name]
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, shell)]
        #[qproperty(QString, view)]
        #[qproperty(QString, dialogs)]
        #[qproperty(QString, palette)]
        type Backend = super::BackendRust;

        /// Runs the logic once; returns what the window should do, as JSON
        /// (for example ["show","raise"]).
        #[qinvokable]
        fn tick(self: Pin<&mut Backend>) -> QString;

        /// One click or change from the window.
        #[qinvokable]
        fn act(self: Pin<&mut Backend>, name: &QString, arg: &QString);

        /// Whether the desktop is in dark mode (for the System theme).
        #[qinvokable]
        fn set_system_dark(self: Pin<&mut Backend>, dark: bool);

        /// The text "Copy as text" puts on the clipboard.
        #[qinvokable]
        fn setup_text(self: &Backend) -> QString;
    }
}

use crate::appcore::{App, Ctx, WinCmd};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Default)]
pub struct BackendRust {
    shell: QString,
    view: QString,
    dialogs: QString,
    palette: QString,
    app: Option<Box<App>>,
    ctx: Option<Ctx>,
    /// What each part was last time: shell, view, dialogs, palette.
    last: [String; 4],
    /// Background work has something new.
    woken: Arc<AtomicBool>,
    system_dark: bool,
}

impl qobject::Backend {
    fn ensure(mut self: Pin<&mut Self>) {
        if self.app.is_some() {
            return;
        }
        let woken = self.woken.clone();
        let ctx = Ctx::new(crate::waker::Waker::new(move || {
            woken.store(true, Ordering::Relaxed);
        }));
        let app = App::new(&ctx, super::MENU_ADDED.load(Ordering::Relaxed));
        let mut r = self.as_mut().rust_mut();
        r.ctx = Some(ctx);
        r.app = Some(Box::new(app));
    }

    pub fn tick(mut self: Pin<&mut Self>) -> QString {
        self.as_mut().ensure();
        let (parts, cmds) = {
            let mut r = self.as_mut().rust_mut();
            let r = &mut *r;
            r.woken.store(false, Ordering::Relaxed);
            let (Some(app), Some(ctx)) = (r.app.as_mut(), r.ctx.as_ref()) else {
                return QString::default();
            };
            let t = std::time::Instant::now();
            app.logic(ctx);
            let mut snap = app.snapshot(ctx);
            app.note_pass(t.elapsed());
            let check = super::CHECKING.load(Ordering::Relaxed);
            let wrong = app.check_snapshot(&snap, check);
            if check {
                super::WRONG.fetch_add(wrong as u32, Ordering::Relaxed);
            }
            let dark = match snap["shell"]["theme"].as_str() {
                Some("light") => false,
                Some("dark") => true,
                _ => r.system_dark,
            };
            let pal = if dark {
                crate::palette::DARK
            } else {
                crate::palette::LIGHT
            };
            let cmds: Vec<&str> = ctx
                .take_cmds()
                .into_iter()
                .map(|c| match c {
                    WinCmd::Show => "show",
                    WinCmd::Hide => "hide",
                    WinCmd::Minimize => "minimize",
                    WinCmd::Raise => "raise",
                    WinCmd::Attention => "attention",
                    WinCmd::Close => "quit",
                })
                .collect();
            // The page travels with its screen name, so a page never sees
            // another page's data.
            let view = serde_json::json!({
                "screen": snap["screen"].take(),
                "page": snap["page"].take(),
                "readings": snap["readings"].take(),
            });
            (
                [
                    snap["shell"].to_string(),
                    view.to_string(),
                    snap["dialogs"].to_string(),
                    pal.json().to_string(),
                ],
                serde_json::to_string(&cmds).unwrap_or_default(),
            )
        };
        for (i, part) in parts.into_iter().enumerate() {
            if part == self.last[i] {
                continue;
            }
            let q = QString::from(&part);
            self.as_mut().rust_mut().last[i] = part;
            match i {
                0 => self.as_mut().set_shell(q),
                1 => self.as_mut().set_view(q),
                2 => self.as_mut().set_dialogs(q),
                _ => self.as_mut().set_palette(q),
            }
        }
        QString::from(&cmds)
    }

    /// QML calls tick() straight after, so the result shows at once.
    pub fn act(mut self: Pin<&mut Self>, name: &QString, arg: &QString) {
        self.as_mut().ensure();
        let (name, arg) = (name.to_string(), arg.to_string());
        {
            let mut r = self.as_mut().rust_mut();
            let r = &mut *r;
            if let (Some(app), Some(ctx)) = (r.app.as_mut(), r.ctx.as_ref()) {
                app.act(ctx, &name, &arg);
            }
        }
    }

    pub fn set_system_dark(mut self: Pin<&mut Self>, dark: bool) {
        self.as_mut().rust_mut().system_dark = dark;
    }

    pub fn setup_text(&self) -> QString {
        self.app
            .as_ref()
            .map(|a| QString::from(&a.setup_text()))
            .unwrap_or_default()
    }
}

impl Drop for BackendRust {
    fn drop(&mut self) {
        if let Some(app) = self.app.as_mut() {
            app.on_exit();
        }
    }
}
