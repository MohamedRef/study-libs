//! Shared UI primitives. Features compose these and own their state;
//! surface, spacing and shape come from the shared CSS tokens.

use dioxus::prelude::*;

mod agenda;
pub use agenda::{
    AGENDA_CSS, AgendaLessonRow, AgendaOption, AgendaOverview, AgendaSelect, CalendarLessonGroups,
    CompactLessonCards, LessonAgendaCard, LessonCardItem, StudyProgress, agenda_duration_options,
};

mod study_start;
pub use study_start::{StudyStartAction, StudyStartActions};

mod calendar;
pub use calendar::{CalendarDay, CalendarLesson, CalendarMonth, StudyCalendar, calendar_months};

mod curriculum;
pub use curriculum::{
    CURRICULUM_CSS, CurriculumBranch, CurriculumLesson, CurriculumProgress, CurriculumTree,
    curriculum_percent,
};

mod lesson_context;
pub use lesson_context::{LESSON_CONTEXT_CSS, LessonContext};

mod focus_toggle;
pub use focus_toggle::{FOCUS_CSS, FocusToggle};

mod study_timer;
pub use study_timer::{
    DayTime, STUDY_TIMER_CSS, STUDY_TIMER_JS, StudyTimer, TimerText, goal_share, minutes_left,
    today_ms, whole_minutes,
};

pub mod time_stats;

mod time_dashboard;
pub use time_dashboard::{CALENDAR_WEEKS, DashText, TIME_DASHBOARD_CSS, TimeDashboard};

mod return_bar;
pub use return_bar::{RETURN_BAR_CSS, ReturnBar};

mod explanation;
pub use explanation::{
    EXPLANATION_CSS, ExplainBlock, Explanation, Objective, WhyLine, WhyList, WhyMark, bold_runs,
};

pub mod settings_search;

mod exam_sheet;
pub use exam_sheet::{
    EXAM_SHEET_CSS, ExamSheet, SHEET_ID, SheetEntry, SheetGroup, SheetPart, print_js,
};

/// Native root semantics of a shared card, including lists and reading items.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum CardElement {
    #[default]
    Section,
    Div,
    Article,
    Aside,
    Disclosure,
    List,
    ListItem,
    Paragraph,
}

/// One surface contract for all base cards. Feature classes describe layout;
/// shape comes from shared CSS tokens. Owned classes support dynamic choices.
/// Native global attributes, ARIA and explicitly typed events are forwarded.
#[component]
pub fn Card(
    #[props(default)] class: String,
    #[props(default)] element: CardElement,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] ondragover: Option<EventHandler<DragEvent>>,
    #[props(default)] ondragleave: Option<EventHandler<DragEvent>>,
    #[props(default)] ondrop: Option<EventHandler<DragEvent>>,
    #[props(extends = GlobalAttributes)] mut attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    if let Some(handler) = onclick {
        attributes.push(dioxus::events::onclick(move |event: MouseEvent| {
            handler.call(event)
        }));
    }
    if let Some(handler) = ondragover {
        attributes.push(dioxus::events::ondragover(move |event: DragEvent| {
            handler.call(event)
        }));
    }
    if let Some(handler) = ondragleave {
        attributes.push(dioxus::events::ondragleave(move |event: DragEvent| {
            handler.call(event)
        }));
    }
    if let Some(handler) = ondrop {
        attributes.push(dioxus::events::ondrop(move |event: DragEvent| {
            handler.call(event)
        }));
    }
    match element {
        CardElement::Section => {
            rsx! { section { class: "card {class}", ..attributes, {children} } }
        }
        CardElement::Div => rsx! { div { class: "card {class}", ..attributes, {children} } },
        CardElement::Article => {
            rsx! { article { class: "card {class}", ..attributes, {children} } }
        }
        CardElement::Aside => rsx! { aside { class: "card {class}", ..attributes, {children} } },
        CardElement::Disclosure => {
            rsx! { details { class: "card {class}", ..attributes, {children} } }
        }
        CardElement::List => rsx! { ul { class: "card {class}", ..attributes, {children} } },
        CardElement::ListItem => rsx! { li { class: "card {class}", ..attributes, {children} } },
        CardElement::Paragraph => rsx! { p { class: "card {class}", ..attributes, {children} } },
    }
}

/// Compatibility entry point for existing div surfaces; delegates to the same
/// contract as Card rather than maintaining another copy of card markup.
#[component]
pub fn DivCard(
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { Card { element: CardElement::Div, class, attributes, children } }
}

/// A whole-card action stays a native button with keyboard, focus, disabled
/// and form semantics. Other interactive controls belong outside this button.
#[component]
pub fn CardButton(
    #[props(default)] class: String,
    #[props(default = "button".to_owned())] r#type: String,
    onclick: EventHandler<MouseEvent>,
    #[props(extends = button, extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! { button { r#type, class: "card {class}", onclick: move |event| onclick.call(event), ..attributes, {children} } }
}

/// A navigation row: one button owns the whole hit area and accessible
/// name. Settings and other grouped lists share its markup and CSS.
#[component]
pub fn ActionRow(
    title: String,
    detail: String,
    icon: Element,
    #[props(default)] selected: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "activity-row",
            aria_current: if selected { "page" } else { "false" },
            onclick: move |event| onclick.call(event),
            span { class: "row-icon", aria_hidden: "true", {icon} }
            span { class: "row-copy",
                strong { bdi { class: "row-title", "{title}" } }
                if !detail.is_empty() { small { "{detail}" } }
            }
            span { class: "row-end", span { class: "chev", aria_hidden: "true" } }
        }
    }
}

#[cfg(test)]
mod tests;

/// Responsive lesson split. The consuming app supplies a `lesson-room`
/// inline-size container and marks the two independent sections with
/// `data-study-split="columns"` on their parent (see [`lesson_split`]).
/// Full-width actions can use `data-study-split-part="full"`; the column of
/// extras beside the step (reminders, notes) uses
/// `data-study-split-part="aside"`.
pub const LESSON_LAYOUT_CSS: &str = include_str!("lesson-layout.css");

/// The `data-study-split` value for a lesson step: `"columns"` when it has
/// extras to set beside it on a wide screen, `"stack"` otherwise.
pub fn lesson_split(has_aside: bool) -> &'static str {
    if has_aside { "columns" } else { "stack" }
}

/// Focus the active medical lesson step and bring its explanation into the
/// readable area between the sticky lesson controls.
pub const MEDICAL_STEP_FOCUS_JS: &str = include_str!("../assets/medical-step-focus.js");

/// Settings navigation chrome shared by the three settings surfaces. The
/// owning app filters entries, chooses their labels, and handles selection.
#[component]
pub fn SettingsIndex(
    mut query: Signal<String>,
    search_label: String,
    sections_label: String,
    empty_label: String,
    clear_label: String,
    is_empty: bool,
    #[props(default)] clear_class: Option<String>,
    #[props(default)] profile: Option<Element>,
    children: Element,
) -> Element {
    rsx! {
        aside { class: "settings-index",
            div { class: "settings-tools",
                input {
                    class: "settings-search", r#type: "search",
                    aria_label: search_label.clone(), placeholder: search_label,
                    value: "{query}", oninput: move |event| query.set(event.value()),
                }
            }
            nav { class: "settings-sections", aria_label: sections_label,
                {profile}
                {children}
                if is_empty {
                    div { class: "settings-empty", role: "status",
                        p { {empty_label} }
                        button {
                            r#type: "button",
                            class: clear_class,
                            onclick: move |_| query.set(String::new()),
                            {clear_label}
                        }
                    }
                }
            }
        }
    }
}

/// A named group of settings rows. Hide an empty group in the host's filter
/// so it does not create a heading without any available destinations.
#[component]
pub fn SettingsGroup(title: String, children: Element) -> Element {
    rsx! {
        div { class: "section-head", h2 { {title} } }
        Card { class: "grouped", {children} }
    }
}
