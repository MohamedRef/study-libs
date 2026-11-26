use dioxus::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LessonCardItem {
    pub id: String,
    pub group: String,
    pub group_title: String,
    pub title: String,
    /// Minute count formatted with the learner's digits.
    pub minutes: String,
    /// Short unit label visible under the count.
    pub minute_unit: String,
    /// Localized duration read by assistive technology and shown on hover.
    pub duration: String,
    pub reference: String,
    pub note: String,
    pub done: bool,
    /// Position in the host's curriculum.
    pub order: usize,
}

fn by_group(mut items: Vec<LessonCardItem>) -> Vec<Vec<LessonCardItem>> {
    items.sort_by_key(|item| item.order);
    let mut positions = std::collections::HashMap::new();
    let mut groups = Vec::<Vec<LessonCardItem>>::new();
    for item in items {
        let index = *positions.entry(item.group.clone()).or_insert_with(|| {
            groups.push(Vec::new());
            groups.len() - 1
        });
        groups[index].push(item);
    }
    groups
}

/// The selected day's curriculum lessons, grouped by identity and linked independently.
#[component]
pub fn CalendarLessonGroups(
    items: Vec<LessonCardItem>,
    done_label: String,
    on_group: EventHandler<String>,
    on_open: EventHandler<String>,
) -> Element {
    rsx! {
        div { class: "study-calendar-subjects",
            for group in by_group(items) {
                {
                    let first = &group[0];
                    let id = first.group.clone();
                    rsx! { section { key: "{id}", class: "study-calendar-subject",
                        h4 {
                            button { r#type: "button", class: "study-calendar-subject-open", onclick: move |_| on_group.call(id.clone()),
                                bdi { "{first.group_title}" }
                                span { class: "study-calendar-chevron", aria_hidden: "true" }
                            }
                        }
                        ul { class: "study-calendar-lessons", aria_label: first.group_title.clone(),
                            for item in &group {
                                {
                                    let id = item.id.clone();
                                    let repeated = group.iter().any(|other| other.id != id && other.title == item.title);
                                    rsx! { crate::CalendarLesson {
                                        key: "{id}", title: item.title.clone(),
                                        group: if repeated { item.reference.clone() } else { String::new() },
                                        duration: format!("{} {}", item.minutes, item.minute_unit),
                                        completed_label: item.done.then(|| done_label.clone()),
                                        on_open: move |_| on_open.call(id.clone()),
                                    } }
                                }
                            }
                        }
                    } }
                }
            }
        }
    }
}

/// Show the next unfinished lesson in each group and disclose the rest in place.
#[component]
pub fn CompactLessonCards(
    items: Vec<LessonCardItem>,
    more_label: String,
    done_label: String,
    on_open: EventHandler<String>,
    #[props(default)] on_group: Option<EventHandler<String>>,
    #[props(default)] test_label: Option<String>,
    #[props(default)] on_test: Option<EventHandler<String>>,
) -> Element {
    rsx! {
        ul { class: "study-lesson-cards",
            for group in by_group(items) {
                {
                    let first = &group[0];
                    let next = group.iter().position(|item| !item.done).unwrap_or(0);
                    let extra = group.len() - 1;
                    let duplicate = |item: &LessonCardItem| group.iter().any(|other| other.id != item.id && other.title == item.title);
                    rsx! { li { key: "{first.group}", class: "study-lesson-card",
                        h4 {
                            if let Some(open) = on_group {
                                button { r#type: "button", class: "study-agenda-subject",
                                    onclick: { let id = first.group.clone(); move |event: MouseEvent| { event.stop_propagation(); open.call(id.clone()); } },
                                    bdi { "{first.group_title}" }
                                }
                            } else { bdi { "{first.group_title}" } }
                        }
                        LessonCardAction { item: group[next].clone(), show_reference: duplicate(&group[next]),
                            done_label: done_label.clone(), on_open, test_label: test_label.clone(), on_test }
                        if extra > 0 {
                            details {
                                summary {
                                    onclick: move |event: MouseEvent| event.stop_propagation(),
                                    span { "{more_label}" } " " bdi { "+{extra}" }
                                }
                                for (index, item) in group.iter().enumerate().filter(|(index, _)| *index != next) {
                                    LessonCardAction { key: "{index}-{item.id}", item: item.clone(), show_reference: duplicate(item),
                                        done_label: done_label.clone(), on_open, test_label: test_label.clone(), on_test }
                                }
                            }
                        }
                    } }
                }
            }
        }
    }
}

#[component]
fn LessonCardAction(
    item: LessonCardItem,
    show_reference: bool,
    done_label: String,
    on_open: EventHandler<String>,
    test_label: Option<String>,
    on_test: Option<EventHandler<String>>,
) -> Element {
    let id = item.id.clone();
    rsx! {
        div { class: "study-lesson-entry",
            button { r#type: "button", class: "study-lesson-open",
                onclick: move |event: MouseEvent| { event.stop_propagation(); on_open.call(id.clone()); },
                span { class: "study-lesson-copy",
                    bdi { class: "study-lesson-title", "{item.title}" }
                    if !item.note.is_empty() { small { "{item.note}" } }
                    if show_reference && !item.reference.is_empty() { small { bdi { "{item.reference}" } } }
                }
                span { class: "study-lesson-badge",
                    if item.done { span { aria_label: done_label, role: "img", "✓" } }
                    else {
                        span { role: "img", aria_label: "{item.duration}", title: "{item.duration}",
                            span { class: "study-lesson-badge-value", aria_hidden: "true",
                                bdi { "{item.minutes}" }
                                bdi { class: "study-lesson-badge-unit", "{item.minute_unit}" }
                            }
                        }
                    }
                }
            }
            if let (Some(label), Some(test)) = (test_label, on_test) {
                button { r#type: "button", class: "study-lesson-test",
                    onclick: move |event: MouseEvent| { event.stop_propagation(); test.call(item.id.clone()); },
                    "{label}"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
