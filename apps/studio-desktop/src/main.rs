#[cfg(feature = "desktop")]
use dioxus::prelude::*;

#[cfg(feature = "desktop")]
fn app() -> Element {
    let _theme = katang_style::Theme::dark();

    rsx! {
        main {
            h1 { "Engineering Studio" }
            p { "Precision drafting for Architecture, Civil, and Electrical Engineering." }
        }
    }
}

#[cfg(feature = "desktop")]
fn main() {
    dioxus::launch(app);
}

#[cfg(not(feature = "desktop"))]
fn main() {}
