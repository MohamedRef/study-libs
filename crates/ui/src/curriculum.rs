use dioxus::prelude::*;

pub const CURRICULUM_CSS: &str = include_str!("curriculum.css");

/// A compact outline whose branches and links are supplied by the product.
#[component]
pub fn CurriculumTree(children: Element) -> Element {
    rsx! { ul { class: "study-curriculum", {children} } }
}

/// A course or lecture. A missing expansion state makes the row a direct action.
/// `number` is the row's place in its course (shown before the label), and
/// `progress` (usually a [`CurriculumProgress`]) shows under an open row.
#[component]
pub fn CurriculumBranch(
    label: Element,
    reference: Option<Element>,
    number: Option<usize>,
    expanded: Option<bool>,
    progress: Option<Element>,
    onclick: EventHandler<MouseEvent>,
    children: Element,
) -> Element {
    rsx! {
        li { class: "study-curriculum-branch",
            button {
                class: "study-curriculum-heading",
                r#type: "button",
                aria_expanded: expanded.map(|open| open.to_string()),
                onclick,
                span { class: "study-curriculum-label",
                    if let Some(n) = number {
                        span { class: "study-curriculum-number", "{n}" }
                    }
                    {label}
                }
                if let Some(reference) = reference {
                    span { class: "study-curriculum-reference", {reference} }
                }
                span { class: "study-curriculum-chevron", aria_hidden: "true" }
            }
            if expanded == Some(true) {
                if let Some(progress) = progress {
                    {progress}
                }
                {children}
            }
        }
    }
}

/// A lesson and its page range share one hit target, including on a narrow pane.
#[component]
pub fn CurriculumLesson(
    label: Element,
    reference: Element,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            class: "study-curriculum-lesson",
            r#type: "button",
            onclick,
            span { class: "study-curriculum-reference", {reference} }
            span { class: "study-curriculum-label", {label} }
        }
    }
}

/// Whole percent done, rounded down so only a finished branch reads 100%.
pub fn curriculum_percent(done: usize, total: usize) -> usize {
    if total == 0 {
        0
    } else {
        done.min(total) * 100 / total
    }
}

/// "X of Y" in the product's words, the percentage, and a bar, under an
/// open course or lecture.
#[component]
pub fn CurriculumProgress(done: usize, total: usize, label: Element) -> Element {
    let pct = curriculum_percent(done, total);
    rsx! {
        div {
            class: "study-curriculum-progress",
            "data-complete": (total > 0 && done >= total).then_some("true"),
            span { class: "study-curriculum-progress-text", {label} }
            span { class: "study-curriculum-progress-pct", bdi { "{pct}%" } }
            span {
                class: "study-curriculum-progress-track",
                role: "progressbar",
                aria_valuemin: "0",
                aria_valuemax: "{total}",
                aria_valuenow: "{done.min(total)}",
                aria_valuetext: "{pct}%",
                span { class: "study-curriculum-progress-fill", style: "inline-size: {pct}%" }
            }
        }
    }
}
