mod cards;
pub use cards::{CalendarLessonGroups, CompactLessonCards, LessonCardItem};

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgendaOption {
    pub value: usize,
    pub label: String,
}

pub fn agenda_duration_options(
    current: usize,
    format: impl Fn(usize) -> String,
) -> Vec<AgendaOption> {
    let mut minutes = vec![5, 10, 15, 20, 30, 45, 60, 90, 120, 180, 240, 360, 480, 720];
    if let Err(index) = minutes.binary_search(&current) {
        minutes.insert(index, current);
    }
    minutes
        .into_iter()
        .map(|value| AgendaOption {
            value,
            label: format(value),
        })
        .collect()
}

/// Compact single-choice disclosure that inherits the host app's theme.
#[component]
pub fn AgendaSelect(
    label: String,
    value: usize,
    options: Vec<AgendaOption>,
    on_select: EventHandler<usize>,
    #[props(default)] compact: bool,
) -> Element {
    let mut open = use_hook(|| Signal::new(false));
    let mut trigger = use_hook(|| Signal::new(None::<std::rc::Rc<MountedData>>));
    let close = move || {
        let mut open = open;
        open.set(false);
        if let Some(button) = trigger.peek().clone() {
            spawn(async move {
                let _ = button.set_focus(true).await;
            });
        }
    };
    let current = options
        .iter()
        .find(|option| option.value == value)
        .map(|option| option.label.clone());
    rsx! {
        div { class: "study-agenda-picker",
            onkeydown: move |event: KeyboardEvent| {
                if event.key() == Key::Escape && open() {
                    event.prevent_default();
                    event.stop_propagation();
                    close();
                }
            },
            button { class: "study-agenda-trigger", r#type: "button", aria_expanded: "{open()}",
                onmounted: move |event: MountedEvent| trigger.set(Some(event.data())),
                onclick: move |_| { open.toggle(); },
                span { class: "study-agenda-trigger-copy",
                    span { class: "study-agenda-caption", {label.as_str()} }
                    if let Some(current) = current { strong { bdi { {current} } } }
                }
                span { class: "study-agenda-chevron", aria_hidden: "true" }
            }
            if open() {
                div { class: if compact { "study-agenda-options compact" } else { "study-agenda-options" },
                    role: "group", aria_label: label,
                    for option in options {
                        button { key: "{option.value}", class: "study-agenda-option", r#type: "button",
                            aria_pressed: "{option.value == value}",
                            onclick: move |_| {
                                close();
                                on_select.call(option.value);
                            },
                            bdi { "{option.label}" }
                            if option.value == value {
                                span { aria_hidden: "true", "✓" }
                            }
                        }
                    }
                }
            }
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
                aria_valuetext: "{percent}%",
                style: "--p: {percent}%",
                span { class: "ring-hole", bdi { "{percent}%" } }
            }
        }
    } else {
        rsx! {
            span { class: "progress study-progress-track", role: "progressbar", aria_label: label,
                aria_valuemin: "0", aria_valuemax: "{total}", aria_valuenow: "{done}",
                aria_valuetext: "{percent}%",
                span { class: "progress-fill", style: "inline-size: {percent}%" }
            }
        }
    }
}

/// Responsive layout for the agenda overview and day/time editors.
pub const AGENDA_CSS: &str = include_str!("agenda.css");
