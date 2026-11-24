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

#[component]
pub fn AgendaSelect(
    label: String,
    #[props(default)] aria_label: Option<String>,
    value: usize,
    on_select: EventHandler<usize>,
    children: Element,
) -> Element {
    rsx! {
        label { {label}
            select {
                aria_label,
                value: "{value}",
                onchange: move |event| {
                    if let Ok(value) = event.value().parse() {
                        on_select.call(value);
                    }
                },
                {children}
            }
        }
    }
}

/// Keep the Today screen focused on the current date. The planner can expose
/// the same day selector directly.
#[component]
pub fn AgendaDays(
    label: String,
    #[props(default)] always_visible: bool,
    children: Element,
) -> Element {
    if always_visible {
        return children;
    }
    rsx! {
        details { class: "study-agenda-days",
            summary { bdi { {label} } }
            {children}
        }
    }
}

/// Show study progress in each app's chosen shape while sharing the same
/// accessibility semantics and applying the same bounds.
#[component]
pub fn StudyProgress(
    done: u64,
    total: u64,
    #[props(default)] label: Option<String>,
    #[props(default)] ring: bool,
    #[props(default)] empty_is_complete: bool,
) -> Element {
    let done = done.min(total);
    let percent = (u128::from(done) * 100)
        .checked_div(u128::from(total))
        .unwrap_or(if empty_is_complete { 100 } else { 0 });
    if ring {
        rsx! {
            div { class: "ring", role: "progressbar", aria_label: label,
                aria_valuemin: "0", aria_valuemax: "{total}", aria_valuenow: "{done}",
                style: "--p: {percent}%",
                span { class: "ring-hole", bdi { "{percent}%" } }
            }
        }
    } else {
        rsx! {
            span { class: "progress study-progress-track", role: "progressbar", aria_label: label,
                aria_valuemin: "0", aria_valuemax: "{total}", aria_valuenow: "{done}",
                span { class: "progress-fill", style: "inline-size: {percent}%" }
            }
        }
    }
}

/// Responsive layout for the agenda overview and day/time editors.
pub const AGENDA_CSS: &str = include_str!("agenda.css");
