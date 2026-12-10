//! Chronicle — a Native Shell (nsh) application.

pub mod export;
pub mod fs;
pub mod markdown;
pub mod model;

pub mod state;
mod ui;

use nsh_core::{element::desktop::window as app_window, prelude::*};

/// The app's UI set (`nsh.json` `"rust"`).
#[native_module("chronicle/native")]
fn native(registry: &mut Registry) {
    registry.register::<App>();
}

/// The app's root: one window declaration everywhere.
#[component]
pub fn App() -> impl IntoElement {
    state::initialize();
    let content = || view().flex_1().child(ui::shell());
    app_window().id("main").content(content)
}
