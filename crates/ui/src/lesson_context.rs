use dioxus::prelude::*;

pub const LESSON_CONTEXT_CSS: &str = include_str!("lesson-context.css");

/// A small lesson-position label and a switchable completion meter.
#[component]
pub fn LessonContext(
    position: String,
    scope: String,
    counts: Option<(usize, usize)>,
    detail: String,
    label: String,
    today: bool,
    on_switch: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "study-lesson-context",
            r#type: "button",
            title: "{label}",
            aria_label: "{label}",
            aria_pressed: today.to_string(),
            onclick: on_switch,
            span { class: "study-lesson-position", "{position}" }
            span { class: "study-lesson-count",
                span { "{scope}" }
                if let Some((done, total)) = counts {
                    bdi { dir: "ltr", "{done}/{total}" }
                }
            }
            if let Some((done, total)) = counts {
                progress { max: "{total}", value: "{done}", aria_hidden: "true" }
            }
            span { class: "study-lesson-detail", "{detail}" }
        }
    }
}
