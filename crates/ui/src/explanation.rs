use dioxus::prelude::*;

pub const EXPLANATION_CSS: &str = include_str!("explanation.css");

/// What one option's line in an answered question's explanation says about
/// it: the right answer, the learner's wrong pick, or another option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WhyMark {
    /// The right answer, whether he picked it or not.
    Right,
    /// His pick, when it was wrong.
    Picked,
    /// Any other option.
    Other,
}

impl WhyMark {
    /// The mark of an option that is (or is not) the right answer and that
    /// he did (or did not) pick.
    pub fn of(right: bool, picked: bool) -> Self {
        match (right, picked) {
            (true, _) => Self::Right,
            (false, true) => Self::Picked,
            (false, false) => Self::Other,
        }
    }

    /// The `data-state` the stylesheet keys on.
    pub fn state(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Picked => "wrong",
            Self::Other => "",
        }
    }
}

/// One option's line: the letter it was shown under, its mark and why it is
/// right or wrong (English, as the content wrote it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhyLine {
    pub key: String,
    pub mark: WhyMark,
    pub text: String,
}

/// UWorld-style reasons for an answered multiple-choice question: one line
/// per option in the order shown, the right answer marked ✓ with `right`,
/// his wrong pick marked ✗ with `wrong`, every other option plain. The marks
/// are words, so the state never rests on colour alone.
///
/// The app passes translated marks and may add classes (`class`) and any
/// global attribute; the list itself is English and left to right. Lines
/// with no text are left out, and nothing renders when none has text.
#[component]
pub fn WhyList(
    lines: Vec<WhyLine>,
    right: String,
    wrong: String,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let lines: Vec<WhyLine> = lines
        .into_iter()
        .filter(|l| !l.text.trim().is_empty())
        .collect();
    if lines.is_empty() {
        return rsx! {};
    }
    let class = if class.is_empty() {
        "study-why".to_string()
    } else {
        format!("study-why {class}")
    };
    rsx! {
        ol { class, lang: "en", dir: "ltr", ..attributes,
            for line in lines {
                li { key: "{line.key}", "data-state": line.mark.state(),
                    span { class: "study-why-key", "{line.key}" }
                    match line.mark {
                        WhyMark::Right => rsx! {
                            span { class: "study-why-mark", lang: "ar", dir: "rtl", "✓ {right}" }
                        },
                        WhyMark::Picked => rsx! {
                            span { class: "study-why-mark", lang: "ar", dir: "rtl", "✗ {wrong}" }
                        },
                        WhyMark::Other => rsx! {},
                    }
                    span { class: "study-why-text", "{line.text}" }
                }
            }
        }
    }
}

/// The educational objective of an answered question: the one point it
/// teaches, after its why lines. `heading` is the app's own words for it;
/// `text` is English and isolated, so an Arabic page reads it left to right.
/// Nothing renders for an empty objective.
#[component]
pub fn Objective(
    heading: String,
    text: String,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    if text.trim().is_empty() {
        return rsx! {};
    }
    let class = if class.is_empty() {
        "note study-objective".to_string()
    } else {
        format!("note study-objective {class}")
    };
    rsx! {
        aside { class, ..attributes,
            h3 { class: "study-objective-head", bdi { "{heading}" } }
            p { class: "study-objective-text", lang: "en", dir: "ltr", bdi { "{text}" } }
        }
    }
}
