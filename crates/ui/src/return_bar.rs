use dioxus::prelude::*;

pub const RETURN_BAR_CSS: &str = include_str!("return-bar.css");

/// The "back to where I was" control shown after a jump across the
/// curriculum (`study_shell::ReturnTrail`). It stays at the top of the
/// scrolling page, over whatever the jump opened, until the learner goes
/// back, dismisses it, or reaches the spot by himself.
///
/// The app passes translated text: `label` is the action ("Back to where
/// you were"), `place` names the spot (a lesson title and its step), and
/// `dismiss` is the close button's accessible name.
#[component]
pub fn ReturnBar(
    label: String,
    place: String,
    dismiss: String,
    on_return: EventHandler<MouseEvent>,
    on_dismiss: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        div { class: "study-return", role: "navigation", aria_label: "{label}",
            button {
                class: "study-return-go",
                r#type: "button",
                title: "{label}: {place}",
                onclick: move |event| on_return.call(event),
                svg {
                    class: "study-return-icon",
                    view_box: "0 0 24 24",
                    width: "20",
                    height: "20",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    "aria-hidden": "true",
                    path { d: "M9 14 4 9l5-5" }
                    path { d: "M4 9h10.5a5.5 5.5 0 0 1 0 11H11" }
                }
                span { class: "study-return-text",
                    strong { class: "study-return-label", "{label}" }
                    if !place.is_empty() {
                        span { class: "study-return-place", bdi { "{place}" } }
                    }
                }
            }
            button {
                class: "study-return-close",
                r#type: "button",
                aria_label: "{dismiss}",
                title: "{dismiss}",
                onclick: move |event| on_dismiss.call(event),
                svg {
                    view_box: "0 0 24 24",
                    width: "16",
                    height: "16",
                    fill: "none",
                    stroke: "currentColor",
                    stroke_width: "2",
                    stroke_linecap: "round",
                    "aria-hidden": "true",
                    path { d: "M6 6l12 12M18 6 6 18" }
                }
            }
        }
    }
}
