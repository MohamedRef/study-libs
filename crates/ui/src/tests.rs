//! Regression coverage of the production card contract.
use super::*;

#[test]
fn native_root_and_accessibility_attributes_are_preserved() {
    for (element, tag) in [
        (CardElement::Section, "section"),
        (CardElement::Div, "div"),
        (CardElement::Article, "article"),
        (CardElement::Aside, "aside"),
        (CardElement::Disclosure, "details"),
        (CardElement::List, "ul"),
        (CardElement::ListItem, "li"),
        (CardElement::Paragraph, "p"),
    ] {
        let html = dioxus::ssr::render_element(rsx! {
            Card { element, class: "reading", id: "item", role: "region",
                aria_label: "A < B", "data-kind": "practice", dir: "rtl", "" }
        });
        assert!(
            html.starts_with(&format!("<{tag} ")) && html.ends_with(&format!("</{tag}>")),
            "{html}"
        );
        for value in [
            "card reading",
            "id=\"item\"",
            "role=\"region\"",
            "data-kind=\"practice\"",
            "dir=\"rtl\"",
        ] {
            assert!(html.contains(value), "missing {value}: {html}");
        }
        assert!(
            !html.contains("A < B") && (html.contains("A &#60; B") || html.contains("A &lt; B")),
            "{html}"
        );
    }
}

#[test]
fn disabled_buttons_keep_native_button_semantics() {
    fn app() -> Element {
        rsx! { CardButton { class: "tap", disabled: true, onclick: move |_| {}, aria_label: "Open", "Continue" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    for value in [
        "<button ",
        "type=\"button\"",
        "disabled",
        "aria-label=\"Open\"",
        "card tap",
        "Continue",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
}

#[test]
fn dynamic_classes_and_status_attributes_are_forwarded() {
    let class = format!("reading-{}", "expanded");
    let html = dioxus::ssr::render_element(rsx! {
        Card { class, role: "status", aria_live: "polite", tabindex: "-1", "Saved" }
    });
    for value in [
        "card reading-expanded",
        "role=\"status\"",
        "aria-live=\"polite\"",
        "tabindex=\"-1\"",
        "Saved",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
}

#[test]
fn static_surfaces_stay_passive_and_actions_keep_their_listeners() {
    fn app() -> Element {
        rsx! {
            Card { id: "content", "Read" }
            DivCard { id: "compatible", "Original div" }
            Card { id: "action", onclick: move |_| {}, "Open" }
            Card { ondragover: move |_| {}, ondragleave: move |_| {}, ondrop: move |_| {}, "Drop here" }
            CardButton { onclick: move |_| {}, "Continue" }
        }
    }
    let mut dom = VirtualDom::new(app);
    let edits = dom.rebuild_to_vec().edits;
    let events: Vec<&str> = edits
        .iter()
        .filter_map(|edit| match edit {
            dioxus::core::Mutation::NewEventListener { name, .. } => Some(name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(events.iter().filter(|name| **name == "click").count(), 2);
    for name in ["dragover", "dragleave", "drop"] {
        assert!(events.contains(&name));
    }
    assert_eq!(events.len(), 5);
}

#[test]
fn keyed_card_reordering_keeps_mounted_children() {
    use std::cell::{Cell, RefCell};
    thread_local! {
        static ORDER: RefCell<Option<Signal<Vec<usize>>>> = const { RefCell::new(None) };
        static MOUNTS: Cell<usize> = const { Cell::new(0) };
    }
    #[component]
    fn Item(id: usize) -> Element {
        use_hook(|| MOUNTS.set(MOUNTS.get() + 1));
        rsx! { Card { id: "item-{id}", input { r#type: "text", value: "draft-{id}" } } }
    }
    fn app() -> Element {
        let order = use_hook(|| Signal::new(vec![1usize, 2]));
        ORDER.with(|slot| *slot.borrow_mut() = Some(order));
        rsx! { for id in order() { Item { key: "{id}", id } } }
    }
    MOUNTS.set(0);
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(MOUNTS.get(), 2);
    dom.in_scope(ScopeId::APP, || {
        ORDER.with(|slot| slot.borrow_mut().as_mut().unwrap().set(vec![2, 1]));
    });
    let edits = dom.render_immediate_to_vec().edits;
    assert_eq!(
        MOUNTS.get(),
        2,
        "reordering a keyed card must retain component state"
    );
    assert!(
        !edits.iter().any(|edit| matches!(
            edit,
            dioxus::core::Mutation::Remove { .. } | dioxus::core::Mutation::LoadTemplate { .. }
        )),
        "reordering must move existing DOM rather than recreate input nodes"
    );
}

#[test]
fn explicit_form_button_type_is_not_duplicated_or_overridden() {
    fn app() -> Element {
        rsx! { CardButton { r#type: "submit", onclick: move |_| {}, "Save" } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(html.contains("type=\"submit\""), "{html}");
    assert_eq!(html.matches("type=").count(), 1, "{html}");
}

#[test]
fn action_rows_isolate_mixed_direction_titles_and_mark_the_current_page() {
    fn app() -> Element {
        rsx! {
            ActionRow {
                title: "مراجعة Review",
                detail: "١٢ بطاقة",
                icon: rsx! { "→" },
                selected: true,
                onclick: move |_| {},
            }
            ActionRow {
                title: "Home",
                detail: "",
                icon: rsx! {},
                onclick: move |_| {},
            }
        }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    for value in [
        "aria-current=\"page\"",
        "aria-current=\"false\"",
        "<bdi class=\"row-title\">مراجعة Review</bdi>",
        "<small>١٢ بطاقة</small>",
        "aria-hidden=\"true\"",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
    assert_eq!(html.matches("<small>").count(), 1, "{html}");
}

#[test]
fn agenda_pairs_each_localized_label_with_an_isolated_value() {
    let html = dioxus::ssr::render_element(rsx! {
        AgendaOverview {
            lessons_label: "الدروس المتبقية",
            lessons_value: "٣",
            time_label: "وقت الدروس",
            time_value: "٢٥ دقيقة",
        }
    });
    for node in [
        "<dl ",
        "<dt>الدروس المتبقية</dt>",
        "<dt>وقت الدروس</dt>",
        "<bdi>٣</bdi>",
        "<bdi>٢٥ دقيقة</bdi>",
    ] {
        assert!(html.contains(node), "missing {node}: {html}");
    }
}

#[test]
fn study_progress_exposes_bounded_values_in_both_shapes() {
    let html = dioxus::ssr::render_element(rsx! {
        StudyProgress { done: 8, total: 5, label: "Today" }
        StudyProgress { done: 30, total: 100, ring: true }
    });
    for value in [
        "aria-valuenow=\"5\"",
        "aria-label=\"Today\"",
        "inline-size: 100%",
        "aria-valuenow=\"30\"",
        "--p: 30%",
    ] {
        assert!(html.contains(value), "missing {value}: {html}");
    }
}

#[test]
fn agenda_picker_shows_the_current_value_without_rendering_future_options() {
    fn app() -> Element {
        rsx! {
            AgendaSelect {
                label: "يوم الخطة",
                value: 0,
                options: vec![
                    AgendaOption { value: 0, label: "النهارده".into() },
                    AgendaOption { value: 1, label: "بكره".into() },
                ],
                on_select: move |_| {},
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(html.contains("aria-expanded=\"false\""), "{html}");
    assert!(html.contains("<bdi>النهارده</bdi>"), "{html}");
    assert!(!html.contains("بكره"), "{html}");
}

#[test]
fn agenda_duration_options_keep_a_saved_custom_value() {
    let options = agenda_duration_options(50, |minutes| format!("{minutes} د"));
    let index = options
        .iter()
        .position(|option| option.value == 50)
        .unwrap();
    assert_eq!(options[index].label, "50 د");
    assert_eq!(
        (options[index - 1].value, options[index + 1].value),
        (45, 60)
    );
}

#[test]
fn curriculum_rows_show_their_number_and_progress_only_when_open() {
    fn app() -> Element {
        rsx! {
            CurriculumTree {
                CurriculumBranch {
                    label: rsx! { "Liver" },
                    number: 3,
                    expanded: true,
                    progress: rsx! { CurriculumProgress { done: 2, total: 3, label: rsx! { "2 of 3" } } },
                    onclick: |_| {},
                    "lessons"
                }
                CurriculumBranch {
                    label: rsx! { "Blood" },
                    expanded: false,
                    progress: rsx! { CurriculumProgress { done: 1, total: 1, label: rsx! { "done" } } },
                    onclick: |_| {},
                    "closed child"
                }
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(
        html.contains(r#"<span class="study-curriculum-number">3</span>"#),
        "{html}"
    );
    assert!(
        html.contains("66%") && html.contains("inline-size: 66%"),
        "{html}"
    );
    assert!(
        html.contains(r#"aria-valuenow="2""#) && html.contains(r#"aria-valuemax="3""#),
        "{html}"
    );
    assert!(
        !html.contains("closed child") && !html.contains("100%"),
        "{html}"
    );
    assert_eq!(html.matches("study-curriculum-number").count(), 1, "{html}");
}

#[test]
fn curriculum_percent_rounds_down_and_handles_empty_branches() {
    assert_eq!(curriculum_percent(0, 0), 0);
    assert_eq!(curriculum_percent(1, 3), 33);
    assert_eq!(curriculum_percent(199, 200), 99);
    assert_eq!(curriculum_percent(5, 4), 100);
}

#[test]
fn the_return_bar_names_its_spot_and_both_actions() {
    fn app() -> Element {
        rsx! {
            ReturnBar {
                label: "ارجع للي كنت فيه",
                place: "Liver Cirrhosis · خطوة 5",
                dismiss: "اقفل",
                on_return: |_| {},
                on_dismiss: |_| {},
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(html.contains(r#"class="study-return""#), "{html}");
    assert!(html.contains(r#"role="navigation""#), "{html}");
    assert!(
        html.contains("<bdi>Liver Cirrhosis · خطوة 5</bdi>"),
        "{html}"
    );
    assert!(html.contains(r#"aria-label="اقفل""#), "{html}");
    assert_eq!(html.matches(r#"type="button""#).count(), 2, "{html}");
    assert!(RETURN_BAR_CSS.contains("position: sticky"));
    assert!(
        !RETURN_BAR_CSS.contains("left") && !RETURN_BAR_CSS.contains("right"),
        "logical properties only"
    );
}

#[test]
fn the_focus_toggle_names_its_action_and_state() {
    fn off_app() -> Element {
        rsx! { FocusToggle { on: false, enter: "Focus", leave: "Leave focus", shortcut: "F", ontoggle: |_| {} } }
    }
    fn on_app() -> Element {
        rsx! { FocusToggle { on: true, enter: "Focus", leave: "Leave focus", ontoggle: |_| {} } }
    }
    let render = |app: fn() -> Element| {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus::ssr::render(&dom)
    };
    let off = render(off_app);
    for value in [
        r#"class="study-focus-toggle""#,
        r#"aria-pressed="false""#,
        r#"aria-label="Focus""#,
        r#"aria-keyshortcuts="F""#,
        r#"title="Focus (F)""#,
        r#"type="button""#,
    ] {
        assert!(off.contains(value), "missing {value}: {off}");
    }
    let on = render(on_app);
    assert!(
        on.contains(r#"aria-pressed="true""#) && on.contains(r#"aria-label="Leave focus""#),
        "{on}"
    );
    assert!(
        !on.contains("aria-keyshortcuts") && on.contains(r#"title="Leave focus""#),
        "{on}"
    );
    assert!(
        !off.contains("study-focus-label") && !off.contains(">Focus<"),
        "the button shows only its icon: {off}"
    );
    assert_ne!(
        off.split("<path").nth(1),
        on.split("<path").nth(1),
        "the icon shows the state"
    );
}

#[test]
fn focus_hides_marked_chrome_only_beside_the_toggle_on_every_width() {
    let css = FOCUS_CSS;
    let rule = r#"[data-study-focus="on"]:has(.study-focus-toggle) [data-study-chrome]"#;
    let at = css
        .find(rule)
        .expect("the chrome rule keys on the root, the toggle and the marker");
    assert!(
        !css[..at].contains("@media"),
        "the chrome hides on phones, tablets and desktops alike"
    );
    assert!(
        css.contains("min-block-size: var(--target, var(--tap, 44px))")
            && css.contains("min-inline-size: var(--target, var(--tap, 44px))"),
        "the button takes the app's own touch target"
    );
    assert!(
        !css.contains('#') || !css.contains("#0"),
        "colour comes from role tokens"
    );
    for side in ["left", "right"] {
        assert!(
            !css.contains(&format!("-{side}")),
            "logical properties only"
        );
    }
}

#[test]
fn a_step_with_extras_splits_and_a_plain_step_stacks() {
    assert_eq!(crate::lesson_split(true), "columns");
    assert_eq!(crate::lesson_split(false), "stack");
    assert!(crate::LESSON_LAYOUT_CSS.contains(r#"[data-study-split-part="aside"]"#));
}

#[test]
fn why_marks_follow_the_answer_and_the_pick() {
    assert_eq!(WhyMark::of(true, true), WhyMark::Right);
    assert_eq!(WhyMark::of(true, false), WhyMark::Right);
    assert_eq!(WhyMark::of(false, true), WhyMark::Picked);
    assert_eq!(WhyMark::of(false, false), WhyMark::Other);
    assert_eq!(WhyMark::Right.state(), "right");
    assert_eq!(WhyMark::Picked.state(), "wrong");
    assert_eq!(WhyMark::Other.state(), "");
}

#[test]
fn the_why_list_marks_the_right_answer_and_the_wrong_pick_in_words() {
    let line = |key: &str, mark, text: &str| WhyLine {
        key: key.into(),
        mark,
        text: text.into(),
    };
    let lines = vec![
        line(
            "A",
            WhyMark::Other,
            "Aortic stenosis gives a crescendo-decrescendo murmur.",
        ),
        line(
            "B",
            WhyMark::Picked,
            "Tricuspid regurgitation is heard at the left sternal border.",
        ),
        line(
            "C",
            WhyMark::Right,
            "Mitral regurgitation is apical and holosystolic.",
        ),
        line("D", WhyMark::Other, " "),
    ];
    let html = dioxus::ssr::render_element(rsx! {
        WhyList { lines, right: "صح", wrong: "إجابتك", class: "q-why-list" }
    });
    assert!(
        html.starts_with(r#"<ol class="study-why q-why-list" lang="en" dir="ltr""#),
        "{html}"
    );
    assert!(
        html.contains(r#"data-state="right""#) && html.contains(r#"data-state="wrong""#),
        "{html}"
    );
    assert!(html.contains("✓ صح") && html.contains("✗ إجابتك"), "{html}");
    assert_eq!(
        html.matches("<li").count(),
        3,
        "a line with no reason is left out: {html}"
    );
    let right = html.find("Mitral").unwrap();
    assert!(
        html[..right]
            .rfind("✓")
            .is_some_and(|m| m > html.find("Tricuspid").unwrap())
    );
    let empty = dioxus::ssr::render_element(rsx! {
        WhyList { lines: vec![line("A", WhyMark::Right, "")], right: "صح", wrong: "إجابتك" }
    });
    assert!(empty.is_empty(), "{empty}");
}

#[test]
fn the_objective_isolates_its_english_text_and_hides_when_empty() {
    let html = dioxus::ssr::render_element(rsx! {
        Objective { heading: "الهدف التعليمي", text: "Apical holosystolic murmur means mitral regurgitation.", class: "q-objective" }
    });
    assert!(
        html.starts_with(r#"<aside class="note study-objective q-objective""#),
        "{html}"
    );
    assert!(html.contains("<bdi>الهدف التعليمي</bdi>"), "{html}");
    assert!(
        html.contains(r#"<p class="study-objective-text" lang="en" dir="ltr"><bdi>Apical"#),
        "{html}"
    );
    let empty = dioxus::ssr::render_element(rsx! { Objective { heading: "x", text: "  " } });
    assert!(empty.is_empty(), "{empty}");
}

#[test]
fn the_explanation_styles_use_roles_and_logical_properties() {
    let css = crate::EXPLANATION_CSS;
    assert!(css.contains("var(--ui-ok, var(--good))") && css.contains("var(--ui-bad, var(--bad))"));
    assert!(
        !css.contains("#0") && !css.contains("rgb("),
        "colour comes from role tokens"
    );
    for side in ["left", "right"] {
        assert!(
            !css.contains(&format!("-{side}")),
            "logical properties only"
        );
    }
}

#[test]
fn bold_runs_split_marked_words_and_keep_an_unclosed_mark() {
    assert_eq!(
        bold_runs("He is **hypervolaemic** (p129)."),
        vec![
            ("He is ".to_string(), false),
            ("hypervolaemic".to_string(), true),
            (" (p129).".to_string(), false),
        ]
    );
    assert_eq!(bold_runs("**all**"), vec![("all".to_string(), true)]);
    assert_eq!(bold_runs("a ** b"), vec![("a ** b".to_string(), false)]);
    assert!(bold_runs("").is_empty());
}

#[test]
fn the_explanation_renders_paragraphs_and_a_scrolling_table() {
    let blocks = vec![
        ExplainBlock::Para("Classify by **volume** first (p129).".into()),
        ExplainBlock::Table {
            columns: vec!["Volume".into(), "Urine Na < 20".into()],
            rows: vec![vec!["Hypervolaemic".into(), "**Cirrhosis**".into()]],
        },
    ];
    let html =
        dioxus::ssr::render_element(rsx! { Explanation { blocks, class: "q-explain-text" } });
    assert!(
        html.starts_with(r#"<div class="study-explain q-explain-text" lang="en" dir="ltr""#),
        "{html}"
    );
    assert!(html.contains("<strong>volume</strong>"), "{html}");
    assert!(html.contains(r#"<th scope="col">"#), "{html}");
    assert!(html.contains("<strong>Cirrhosis</strong>"), "{html}");
    assert!(html.contains("Urine Na &#60; 20"), "{html}");
    let empty = dioxus::ssr::render_element(rsx! { Explanation { blocks: vec![] } });
    assert!(empty.is_empty(), "{empty}");
}

#[test]
fn time_dashboard_draws_every_part_as_something_to_open() {
    fn app() -> Element {
        rsx! {
            TimeDashboard {
                stats: sample(),
                text: |d: DashText| format!("{d:?}"),
                title: |(c, u): (String, String)| format!("{c}/{u}"),
                on_open: |_| {},
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert_eq!(html.matches("<button class=\"td-tile").count(), 4, "{html}");
    assert!(html.matches("<button").count() >= 4 + 7 + 3 + CALENDAR_WEEKS as usize * 7 - 6);
    for part in [
        "td-insights",
        "td-compare",
        "td-courses",
        "td-cal-grid",
        "td-weekdays",
        "td-acc",
    ] {
        assert!(html.contains(part), "missing {part}");
    }
    assert!(!html.contains("<a "), "no links that go nowhere");
}

#[test]
fn time_with_no_course_is_a_plain_row_with_nothing_to_open() {
    fn app() -> Element {
        let mut stats = sample();
        stats = crate::time_stats::TimeStats::new(
            stats
                .entries
                .into_iter()
                .chain([crate::time_stats::Entry::answer(
                    20_419, 22, "", "", 600_000, true,
                )])
                .collect(),
            20_419,
            30,
        );
        rsx! {
            TimeDashboard {
                stats,
                text: |d: DashText| format!("{d:?}"),
                title: |(c, u): (String, String)| format!("{c}/{u}"),
                on_open: |_| {},
            }
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert!(html.contains("<div class=\"td-row\""), "{html}");
    assert!(html.contains("<bdi>/</bdi>"), "the row still shows: {html}");
    assert!(
        crate::time_stats::Insight::Focus {
            pct: 50,
            course: String::new(),
            unit: String::new()
        }
        .target()
        .is_none()
    );
}

fn sample() -> crate::time_stats::TimeStats {
    use crate::time_stats::{Entry, Kind, TimeStats};
    let lesson = |day, hour, unit: &str, min: u64| Entry {
        day,
        hour,
        course: "cvs".into(),
        unit: unit.into(),
        kind: Kind::Lesson,
        ms: min * 60_000,
        answers: 0,
        right: 0,
    };
    let mut entries: Vec<Entry> = (0..20)
        .map(|d| lesson(20_400 + d, 20, "cvs.L01", 25 + d as u64))
        .collect();
    entries.push(Entry::answer(20_419, 21, "cvs", "cvs.L02", 30_000, true));
    TimeStats::new(entries, 20_419, 30)
}

fn sheet_parts() -> Vec<SheetPart> {
    vec![
        SheetPart {
            key: "weak".into(),
            heading: "ضعيف عندك".into(),
            groups: vec![SheetGroup {
                key: "res.L05".into(),
                heading: "Analytic studies".into(),
                entries: vec![
                    SheetEntry::Fact {
                        text: "Odds ratio is the measure of a **case-control** study".into(),
                        answer: Some("OR = ad / bc".into()),
                        cite: "slide 40".into(),
                    },
                    SheetEntry::Mine {
                        text: "راجع الـ OR".into(),
                        on: "Odds ratio".into(),
                        tone: "yellow".into(),
                        cite: String::new(),
                    },
                ],
            }],
        },
        SheetPart {
            key: "tables".into(),
            heading: "الجداول".into(),
            groups: vec![SheetGroup {
                key: "res.L05".into(),
                heading: "Analytic studies".into(),
                entries: vec![SheetEntry::Table {
                    title: "Case-control versus cohort".into(),
                    columns: vec!["".into(), "Case-control".into(), "Cohort".into()],
                    rows: vec![vec![
                        "Direction".into(),
                        "Backwards".into(),
                        "Forwards".into(),
                    ]],
                    cite: "slide 60".into(),
                }],
            }],
        },
        SheetPart {
            key: "hooks".into(),
            heading: "التحشيشات".into(),
            groups: vec![SheetGroup {
                key: "res.L05".into(),
                heading: "Analytic studies".into(),
                entries: vec![],
            }],
        },
    ]
}

#[test]
fn exam_sheet_shows_only_parts_with_entries_in_order() {
    let parts = sheet_parts();
    assert_eq!(parts[0].len(), 2);
    assert!(parts[2].is_empty());
    let html = dioxus::ssr::render_element(rsx! {
        ExamSheet { title: "Research", sub: "4 يناير".to_string(), parts, empty: "مفيش".to_string() }
    });
    assert!(html.contains(&format!("id=\"{SHEET_ID}\"")), "{html}");
    let weak = html.find("data-part=\"weak\"").expect("weak part");
    let tables = html.find("data-part=\"tables\"").expect("tables part");
    assert!(weak < tables, "{html}");
    assert!(
        !html.contains("data-part=\"hooks\""),
        "an empty part is left out: {html}"
    );
    assert!(!html.contains("مفيش"), "{html}");
    // Bold runs, the answer, a row header and the highlight's colour.
    assert!(html.contains("<strong>case-control</strong>"), "{html}");
    assert!(html.contains("OR = ad / bc"), "{html}");
    assert!(html.contains("<th scope=\"row\">Direction</th>"), "{html}");
    assert!(html.contains("data-tone=\"yellow\""), "{html}");
    // English runs left to right inside the Arabic page.
    assert!(html.contains("lang=\"en\" dir=\"ltr\""), "{html}");
}

#[test]
fn exam_sheet_says_so_when_empty() {
    let html = dioxus::ssr::render_element(rsx! {
        ExamSheet { title: "Research", sub: String::new(), parts: vec![], empty: "مفيش حاجة لسه".to_string() }
    });
    assert!(html.contains("مفيش حاجة لسه"), "{html}");
    assert!(!html.contains("xs-sub"), "{html}");
}

#[test]
fn print_script_copies_the_sheet_and_prints_only_on_request() {
    let web = print_js(true);
    let native = print_js(false);
    assert!(
        web.starts_with("return (function"),
        "eval hands back the answer: {web}"
    );
    assert!(web.contains(SHEET_ID) && web.contains("study-print"));
    assert!(web.contains("window.print()"));
    assert!(!native.contains("window.print()"));
    // The stylesheet prints only the copy and hides it on screen.
    assert!(EXAM_SHEET_CSS.contains("#study-print { display: none; }"));
    assert!(EXAM_SHEET_CSS.contains("body > *:not(#study-print)"));
}

#[test]
fn the_web_print_takes_its_copy_away_once_the_dialog_closes() {
    // Left behind, the copy and the printing mark would make the browser's
    // own Print on any later page print this sheet instead.
    let web = print_js(true);
    let listen = web.find(r#"addEventListener("afterprint""#).expect(&web);
    let print = web.find("window.print()").unwrap();
    assert!(listen < print, "listening before a blocking print: {web}");
    let after = &web[listen..print];
    assert!(after.contains(r#"getElementById("study-print")"#) && after.contains(".remove()"));
    assert!(after.contains(r#"classList.remove("study-printing")"#));
    assert!(after.contains("once: true"), "one cleanup per print");
    // A native dialog renders the page after the script: the copy stays.
    assert!(!print_js(false).contains("afterprint"));
}

#[test]
fn phone_focus_hides_marked_extras_only_on_compact_beside_the_toggle() {
    let css = FOCUS_CSS;
    let rule = r#"[data-study-focus="on"]:has(.study-focus-toggle) [data-study-extra]"#;
    let at = css
        .find(rule)
        .expect("the extras rule keys on the root, the toggle and the marker");
    let media = css[..at]
        .rfind("@media")
        .expect("extras hide in a media query");
    assert_eq!(
        &css[media..css[media..].find('{').map(|i| media + i).unwrap()],
        "@media (max-width: 599.98px) ",
        "only on compact widths"
    );
    assert!(css[at..].contains("display: none !important"));
}

#[test]
fn study_progress_reads_its_percent_and_an_empty_goal_reads_complete() {
    let html = dioxus::ssr::render_element(rsx! {
        StudyProgress { done: 3, total: 4, label: "Lecture" }
        StudyProgress { done: 0, total: 0, ring: true, empty_is_complete: true }
    });
    assert!(html.contains("aria-valuetext=\"75%\""), "{html}");
    assert!(html.contains("aria-valuetext=\"100%\""), "{html}");
}

/// Every shared control a finger presses is at least the app's touch
/// target: Batna and Steps set `--target: 48px`; Kabar, which has no
/// `--target`, keeps the size it had.
#[test]
fn shared_controls_reach_the_apps_touch_target() {
    let sheets = [
        ("agenda", AGENDA_CSS),
        ("calendar", crate::calendar::CALENDAR_CSS),
        ("curriculum", CURRICULUM_CSS),
        ("lesson-context", LESSON_CONTEXT_CSS),
        ("return-bar", RETURN_BAR_CSS),
        ("time-dashboard", TIME_DASHBOARD_CSS),
        ("focus", FOCUS_CSS),
        ("study-timer", STUDY_TIMER_CSS),
    ];
    for (name, css) in sheets {
        for line in css.lines() {
            let line = line.trim();
            for prop in ["min-block-size:", "min-inline-size:"] {
                let Some(at) = line.find(prop) else { continue };
                let value = line[at + prop.len()..].trim_start();
                // A fixed 44px or 2.75rem is a touch control that skips the token.
                for fixed in ["44px", "2.75rem"] {
                    assert!(
                        !value.starts_with(fixed),
                        "{name}: `{line}` should use var(--target, …)"
                    );
                }
            }
        }
    }
    assert!(RETURN_BAR_CSS.contains("inline-size: var(--target, 44px)"));
    assert!(AGENDA_CSS.contains("summary { min-block-size: var(--target"));
}

/// Kabar's --accent is a pale container, so shared text takes --ui-brand
/// first wherever it is brand-coloured.
#[test]
fn brand_coloured_text_prefers_the_ink_role_token() {
    for (name, css) in [
        ("curriculum", CURRICULUM_CSS),
        ("lesson-context", LESSON_CONTEXT_CSS),
        ("return-bar", RETURN_BAR_CSS),
        ("study-timer", STUDY_TIMER_CSS),
        ("time-dashboard", TIME_DASHBOARD_CSS),
        ("focus", FOCUS_CSS),
    ] {
        for line in css.lines() {
            let line = line.trim();
            if line.starts_with("color:") || line.contains(" color:") || line.contains("{ color:") {
                assert!(
                    !line.contains("color: var(--accent,")
                        && !line.contains("color: var(--accent)"),
                    "{name}: `{line}` uses --accent as ink"
                );
            }
        }
    }
}

#[test]
fn dashboard_jumps_respect_reduced_motion() {
    let js = crate::time_dashboard::scroll_js("td-days-1");
    assert!(js.contains("prefers-reduced-motion: reduce"), "{js}");
    assert!(
        js.contains("'auto'") && js.contains("getElementById('td-days-1')"),
        "{js}"
    );
}
