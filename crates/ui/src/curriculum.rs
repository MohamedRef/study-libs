use dioxus::prelude::*;

pub const CURRICULUM_CSS: &str = include_str!("curriculum.css");

/// A compact outline whose branches and links are supplied by the product.
#[component]
pub fn CurriculumTree(children: Element) -> Element {
    rsx! { ul { class: "study-curriculum", {children} } }
}

/// A course or lecture. A missing expansion state makes the row a direct action.
#[component]
pub fn CurriculumBranch(
    label: Element,
    reference: Option<Element>,
    expanded: Option<bool>,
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
                span { class: "study-curriculum-label", {label} }
                if let Some(reference) = reference {
                    span { class: "study-curriculum-reference", {reference} }
                }
                span { class: "study-curriculum-chevron", aria_hidden: "true" }
            }
            if expanded == Some(true) {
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
