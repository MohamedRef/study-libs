use dioxus::prelude::*;

/// The unfinished lesson count and its estimated study time. The app
/// calculates both values and supplies labels in the current language.
#[component]
pub fn AgendaOverview(
    lessons_label: String,
    lessons_value: String,
    time_label: String,
    time_value: String,
) -> Element {
    rsx! {
        dl { class: "study-agenda-overview",
            div {
                dt { {lessons_label} }
                dd { bdi { {lessons_value} } }
            }
            div {
                dt { {time_label} }
                dd { bdi { {time_value} } }
            }
        }
    }
}

/// Responsive layout for the agenda overview and day/time editors.
pub const AGENDA_CSS: &str = include_str!("agenda.css");
