use dioxus::prelude::*;

/// The unfinished lesson count and its estimated study time. The app
/// supplies labels and formats the shared agenda metrics for its locale.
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

#[component]
pub fn LessonAgendaCard(
    class: String,
    title: String,
    controls: Element,
    #[props(default)] overview: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        crate::Card { class,
            h2 { {title} }
            if let Some(overview) = overview { {overview} }
            div { class: "study-agenda-controls", {controls} }
            {children}
        }
    }
}

#[component]
pub fn AgendaLessonRow(
    title: String,
    detail: Element,
    test_label: String,
    title_class: String,
    test_class: String,
    on_open: EventHandler<MouseEvent>,
    on_test: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        li { class: "agenda-row",
            button { class: title_class, onclick: move |event| on_open.call(event),
                strong { bdi { {title} } }
            }
            {detail}
            button { class: test_class, onclick: move |event| on_test.call(event), {test_label} }
        }
    }
}

/// Responsive layout for the agenda overview and day/time editors.
pub const AGENDA_CSS: &str = include_str!("agenda.css");
