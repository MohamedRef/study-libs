use super::*;

fn item(order: usize, group: &str, reference: &str, done: bool) -> LessonCardItem {
    LessonCardItem {
        id: order.to_string(),
        group: group.into(),
        group_title: group.into(),
        title: "Same title".into(),
        minutes: "7".into(),
        minute_unit: "min".into(),
        duration: "7 min".into(),
        reference: reference.into(),
        note: String::new(),
        done,
        order,
    }
}

#[test]
fn next_lesson_stays_visible_and_duplicate_titles_keep_their_references() {
    fn app() -> Element {
        rsx! { CompactLessonCards {
            items: vec![item(6, "Research", "Review slides", false),
                item(2, "Liver", "Single reference", false),
                item(4, "Research", "Intro slides", true)],
            more_label: "More lessons", done_label: "Finished", on_open: move |_| {},
        } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(html.find("Liver").unwrap() < html.find("Research").unwrap());
    assert!(html.find("Review slides").unwrap() < html.find("<details").unwrap());
    assert!(html.find("<details").unwrap() < html.find("Intro slides").unwrap());
    assert!(!html.contains("Single reference"));
    assert!(html.contains("aria-label=\"7 min\""));
    assert!(html.contains("<bdi>7</bdi>"));
    assert!(html.contains("class=\"study-lesson-badge-unit\">min</bdi>"));
    assert!(html.contains("aria-label=\"Finished\""));
}

#[test]
fn calendar_groups_keep_distinct_subject_ids_and_their_lesson_order() {
    fn app() -> Element {
        let mut items = vec![
            item(3, "a", "III", false),
            item(2, "b", "II", false),
            item(1, "a", "I", true),
        ];
        for i in &mut items {
            i.group_title = "Same subject".into();
        }
        rsx! { CalendarLessonGroups { items, done_label: "Done", on_group: move |_| {}, on_open: move |_| {} } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert_eq!(
        html.matches("class=\"study-calendar-subject-open\"")
            .count(),
        2
    );
    assert_eq!(html.matches("class=\"study-calendar-lesson\"").count(), 3);
    assert!(html.find(">I<").unwrap() < html.find(">III<").unwrap());
    assert!(html.contains("7 min") && html.contains("✓ Done"));
}
