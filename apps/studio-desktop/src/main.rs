#[cfg(feature = "desktop")]
use dioxus::prelude::*;

#[cfg(feature = "desktop")]
mod workspace;

#[cfg(feature = "desktop")]
fn app() -> Element {
    let _theme = katang_style::Theme::dark();
    workspace::render()
}

#[cfg(feature = "desktop")]
fn main() {
    dioxus::launch(app);
}

#[cfg(not(feature = "desktop"))]
fn main() {}
