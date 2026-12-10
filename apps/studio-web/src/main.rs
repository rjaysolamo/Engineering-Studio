#[cfg(feature = "web")]
use dioxus::prelude::*;

#[cfg(feature = "web")]
fn app() -> Element {
    let _theme = katang_style::Theme::dark();

    rsx! {
        main {
            h1 { "Engineering Studio" }
            p { "Precision drafting for Architecture, Civil, and Electrical Engineering." }
        }
    }
}

#[cfg(feature = "web")]
fn main() {
    dioxus::launch(app);
}

#[cfg(not(feature = "web"))]
fn main() {}
