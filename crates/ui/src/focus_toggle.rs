use dioxus::prelude::*;

pub const FOCUS_CSS: &str = include_str!("focus.css");

/// The one-press focus button a lesson or study screen shows in its own bar.
/// On, the app's chrome steps aside while that screen is open, on every
/// width: the sidebar on the Mac and the web, the rail on a tablet, the top
/// bar everywhere, and (through the app's platform glue) Android's status
/// and navigation bars on a phone. Pressed again, everything comes back.
///
/// The app owns the choice (a per-device preference) and passes it as `on`;
/// `ontoggle` receives the new value. `enter` and `leave` are the translated
/// labels: the button shows only its icon on every width, so the label is
/// its accessible name and hover tooltip. The contract the stylesheet keys
/// on (`FOCUS_CSS`):
///
/// * the app's root carries `data-study-focus="on"` while the choice is on;
/// * every piece of chrome to hide carries `data-study-chrome`;
/// * the chrome hides only while a screen shows this button, so a list or
///   settings page never loses its navigation;
/// * on a phone (under 600dp) the screen's extras, marked
///   `data-study-extra`, hide too, so a study card shows only the way out,
///   the progress, the question and answer, and the rating.
#[component]
pub fn FocusToggle(
    on: bool,
    enter: String,
    leave: String,
    #[props(default)] shortcut: Option<String>,
    ontoggle: EventHandler<bool>,
) -> Element {
    let label = if on { leave } else { enter };
    let title = match &shortcut {
        Some(key) => format!("{label} ({key})"),
        None => label.clone(),
    };
    rsx! {
        button {
            r#type: "button",
            class: "study-focus-toggle",
            aria_pressed: if on { "true" } else { "false" },
            aria_label: "{label}",
            "aria-keyshortcuts": shortcut,
            title: "{title}",
            onclick: move |_| ontoggle.call(!on),
            svg {
                class: "study-focus-icon",
                view_box: "0 0 24 24",
                width: "20",
                height: "20",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "2",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                if on {
                    // Corners pointing in: bring the chrome back.
                    path { d: "M9 4v5H4M15 4v5h5M9 20v-5H4M15 20v-5h5" }
                } else {
                    // Corners pointing out: give the task the screen.
                    path { d: "M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5" }
                }
            }
        }
    }
}
