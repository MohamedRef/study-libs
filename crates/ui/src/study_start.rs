use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
pub struct StudyStartAction {
    pub label: String,
    pub detail: String,
    pub on_open: EventHandler<()>,
}

/// Two independent starts from the same plan. The host supplies the next
/// lesson and the review action appropriate to its current study state.
#[component]
pub fn StudyStartActions(
    #[props(default)] lesson: Option<StudyStartAction>,
    #[props(default)] review: Option<StudyStartAction>,
) -> Element {
    if lesson.is_none() && review.is_none() {
        return rsx! {};
    }
    rsx! {
        style { {include_str!("study-start.css")} }
        div { class: "study-starts",
            if let Some(action) = lesson {
                StartCard { action, lesson: true }
            }
            if let Some(action) = review {
                StartCard { action, lesson: false }
            }
        }
    }
}

#[component]
fn StartCard(action: StudyStartAction, lesson: bool) -> Element {
    rsx! {
        button {
            r#type: "button",
            class: "study-start",
            "data-study-start": if lesson { "lesson" } else { "review" },
            onclick: move |event: MouseEvent| {
                event.stop_propagation();
                action.on_open.call(());
            },
            span { class: "study-start-icon", aria_hidden: "true",
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                    stroke_width: "1.7", stroke_linecap: "round", stroke_linejoin: "round",
                    if lesson {
                        path { d: "M12 6c-2.6-2-5.6-2-9-1v14c3.4-1 6.4-1 9 1 2.6-2 5.6-2 9-1V5c-3.4-1-6.4-1-9 1v14" }
                    } else {
                        path { d: "m12 3 9 5-9 5-9-5 9-5Zm-9 9 9 5 9-5M3 16l9 5 9-5" }
                    }
                }
            }
            span { class: "study-start-arrow", aria_hidden: "true",
                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor",
                    stroke_width: "1.8", stroke_linecap: "round", stroke_linejoin: "round",
                    path { d: "M5 12h14m-6-6 6 6-6 6" }
                }
            }
            span { class: "study-start-copy",
                strong { "{action.label}" }
                if !action.detail.is_empty() {
                    bdi { class: "study-start-detail", title: "{action.detail}", "{action.detail}" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_are_separate_buttons_with_isolated_details() {
        fn app() -> Element {
            let lesson = StudyStartAction {
                label: "ابدأ مذاكرة الدروس".into(),
                detail: "مقدمة في FIB-4".into(),
                on_open: EventHandler::new(|()| {}),
            };
            let review = StudyStartAction {
                label: "ابدأ الجلسة".into(),
                detail: "15 دقيقة · كروت ومراجعة".into(),
                on_open: EventHandler::new(|()| {}),
            };
            rsx! { StudyStartActions { lesson, review } }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus::ssr::render(&dom);
        assert_eq!(html.matches("type=\"button\"").count(), 2);
        assert!(
            html.find("data-study-start=\"lesson\"") < html.find("data-study-start=\"review\"")
        );
        assert!(html.contains("<bdi class=\"study-start-detail\""));
        assert!(html.contains("مقدمة في FIB-4") && html.contains("15 دقيقة · كروت ومراجعة"));
    }
}
