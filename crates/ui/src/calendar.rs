use dioxus::prelude::*;

pub const CALENDAR_CSS: &str = include_str!("calendar.css");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarDay {
    pub date: i32,
    pub number: String,
    pub label: String,
    /// Localized total scheduled time, including practice, on days with work.
    pub workload: Option<String>,
    pub planned: u8,
    pub completed: u8,
    pub deadline: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CalendarMonth {
    pub label: String,
    pub leading: usize,
    pub days: Vec<CalendarDay>,
}

/// Groups a contiguous calendar by civil month. The app supplies its local
/// date conversion and labels, so changing the view cannot change study days.
pub fn calendar_months(
    start: i32,
    end: i32,
    month_start: impl Fn(i32) -> (bool, usize, String),
    day: impl Fn(i32) -> CalendarDay,
) -> Vec<CalendarMonth> {
    let mut months: Vec<CalendarMonth> = Vec::new();
    for date in start..=end {
        let (first, leading, label) = month_start(date);
        if first || months.is_empty() {
            months.push(CalendarMonth {
                label,
                leading,
                days: Vec::new(),
            });
        }
        months.last_mut().unwrap().days.push(day(date));
    }
    months
}

#[component]
pub fn StudyCalendar(
    title: String,
    months: Vec<CalendarMonth>,
    weekdays: [String; 7],
    today: i32,
    mut selected: Signal<i32>,
    previous: String,
    next: String,
    today_label: String,
    week_navigation: Option<[String; 2]>,
    planned_label: String,
    completed_label: String,
    deadline_label: String,
    children: Element,
) -> Element {
    let mut expanded = use_hook(|| Signal::new(false));
    let picked = selected();
    let index = months
        .iter()
        .position(|m| m.days.iter().any(|d| d.date == picked))
        .or_else(|| {
            months
                .iter()
                .position(|m| m.days.iter().any(|d| d.date == today))
        })
        .unwrap_or_default();
    let Some(month) = months.get(index) else {
        return rsx! {};
    };
    let picked = if month.days.iter().any(|day| day.date == picked) {
        picked
    } else {
        today
    };
    let prev_day = index.checked_sub(1).map(|i| months[i].days[0].date);
    let next_day = months.get(index + 1).map(|m| m.days[0].date);
    let compact = week_navigation.is_some() && !expanded();
    let picked_index = month
        .days
        .iter()
        .position(|d| d.date == picked)
        .unwrap_or_default();
    let week = (month.leading + picked_index) / 7;
    let first = months
        .iter()
        .find_map(|m| m.days.first())
        .map_or(picked, |d| d.date);
    let last = months
        .iter()
        .rev()
        .find_map(|m| m.days.last())
        .map_or(picked, |d| d.date);
    let month_first = month.days.first().map_or(picked, |d| d.date);
    let month_last = month.days.last().map_or(picked, |d| d.date);
    let grid_start = month_first - month.leading as i32;
    let cells = (month.leading + month.days.len()).div_ceil(7) * 7;
    let grid_end = grid_start + cells as i32;
    let days = months
        .iter()
        .flat_map(|m| &m.days)
        .filter(|d| (grid_start..grid_end).contains(&d.date));
    let blanks = (first - grid_start).max(0) as usize;
    rsx! {
        crate::Card { class: "study-calendar",
            style { {CALENDAR_CSS} }
            h2 { {title} }
            div { class: "study-calendar-body",
                div { class: "study-calendar-month",
                    "data-week": compact, "data-switchable": week_navigation.is_some(),
                    div { class: "study-calendar-nav",
                        button { r#type: "button", disabled: prev_day.is_none(),
                            aria_label: previous.clone(), title: previous, class: "study-calendar-prev",
                            onclick: move |_| { if let Some(date) = prev_day { selected.set(date); } },
                            span { aria_hidden: "true", "‹" }
                        }
                        if let Some(labels) = week_navigation.as_ref() {
                            button { r#type: "button", class: "study-calendar-week-nav study-calendar-prev",
                                disabled: picked <= first, aria_label: labels[0].clone(), title: labels[0].clone(),
                                onclick: move |_| selected.set(picked.saturating_sub(7).max(first)),
                                span { aria_hidden: "true", "‹" }
                            }
                            button { r#type: "button", class: "study-calendar-month-toggle",
                                aria_expanded: expanded(), onclick: move |_| expanded.toggle(),
                                bdi { {month.label.clone()} }
                                i { aria_hidden: "true" }
                            }
                            button { r#type: "button", class: "study-calendar-week-nav study-calendar-next",
                                disabled: picked >= last, aria_label: labels[1].clone(), title: labels[1].clone(),
                                onclick: move |_| selected.set(picked.saturating_add(7).min(last)),
                                span { aria_hidden: "true", "›" }
                            }
                        }
                        strong { aria_live: "polite", {month.label.clone()} }
                        button { r#type: "button", disabled: next_day.is_none(),
                            aria_label: next.clone(), title: next, class: "study-calendar-next",
                            onclick: move |_| { if let Some(date) = next_day { selected.set(date); } },
                            span { aria_hidden: "true", "›" }
                        }
                        button { r#type: "button", class: "study-calendar-today",
                            onclick: move |_| selected.set(today), {today_label}
                        }
                    }
                    div { class: "study-calendar-grid",
                        for (i, weekday) in weekdays.iter().enumerate() {
                            span { key: "weekday-{i}", class: "study-calendar-weekday", {weekday.clone()} }
                        }
                        for i in 0..blanks {
                            span { key: "blank-{i}", aria_hidden: "true", "data-other-week": week != 0 }
                        }
                        for day in days {
                            {
                                let date = day.date;
                                rsx! { button { key: "{date}", r#type: "button",
                                    class: "study-calendar-day",
                                    aria_label: match &day.workload { Some(time) => format!("{} · {time}", day.label), None => day.label.clone() }, title: day.label.clone(),
                                    aria_pressed: picked == date, aria_current: if today == date { "date" } else { "false" },
                                    "data-planned": day.planned.min(4), "data-completed": day.completed.min(4),
                                    "data-deadline": day.deadline, "data-other-week": (date - grid_start) / 7 != week as i32,
                                    "data-adjacent": date < month_first || date > month_last,
                                    onclick: move |_| selected.set(date),
                                    bdi { {day.number.clone()} }
                                    if let Some(time) = &day.workload { small { bdi { "{time}" } } }
                                } }
                            }
                        }
                    }
                    div { class: "study-calendar-legend",
                        span { i { class: "study-calendar-planned", aria_hidden: "true" } {planned_label} }
                        span { i { class: "study-calendar-completed", aria_hidden: "true" } {completed_label} }
                        span { i { class: "study-calendar-deadline", aria_hidden: "true" } {deadline_label} }
                    }
                }
                div { class: "study-calendar-detail", {children} }
            }
        }
    }
}

/// A whole-row lesson action for the selected day's agenda.
#[component]
pub fn CalendarLesson(
    title: String,
    group: String,
    duration: String,
    completed_label: Option<String>,
    on_open: EventHandler<()>,
) -> Element {
    rsx! {
        li {
            button { r#type: "button", class: "study-calendar-lesson",
                onclick: move |_| on_open.call(()),
                span { class: "study-calendar-copy",
                    bdi { class: "study-calendar-title", "{title}" }
                    small { bdi { "{group}" }
                        if let Some(label) = completed_label { " · ✓ {label}" }
                    }
                }
                bdi { class: "study-calendar-duration", "{duration}" }
                span { class: "study-calendar-chevron", aria_hidden: "true" }
            }
        }
    }
}
