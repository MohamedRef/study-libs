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

/// One block of a question's teaching explanation: a paragraph or a small
/// table. Text is English; `**bold**` marks the deciding words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExplainBlock {
    Para(String),
    Table {
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
    },
}

/// Splits `**bold**` runs out of a line: `(text, bold)` pieces in order. An
/// unclosed `**` is kept as plain text.
pub fn bold_runs(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("**") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("**") else { break };
        if start > 0 {
            out.push((rest[..start].to_string(), false));
        }
        if end > 0 {
            out.push((after[..end].to_string(), true));
        }
        rest = &after[end + 2..];
    }
    if !rest.is_empty() {
        out.push((rest.to_string(), false));
    }
    out
}

#[component]
fn Rich(text: String) -> Element {
    rsx! {
        for (i, (run, bold)) in bold_runs(&text).into_iter().enumerate() {
            if bold {
                strong { key: "{i}", "{run}" }
            } else {
                span { key: "{i}", "{run}" }
            }
        }
    }
}

/// UWorld-style teaching explanation of an answered question, shown before
/// the per-option why lines: the mechanism, why the stem's clue points to the
/// answer, and the book page, with a small table where one helps. English,
/// left to right; a wide table scrolls inside its own box. Nothing renders
/// when there are no blocks.
#[component]
pub fn Explanation(
    blocks: Vec<ExplainBlock>,
    #[props(default)] class: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    if blocks.is_empty() {
        return rsx! {};
    }
    let class = if class.is_empty() {
        "study-explain".to_string()
    } else {
        format!("study-explain {class}")
    };
    rsx! {
        div { class, lang: "en", dir: "ltr", ..attributes,
            for (i, block) in blocks.into_iter().enumerate() {
                match block {
                    ExplainBlock::Para(text) => rsx! {
                        p { key: "{i}", class: "study-explain-p", Rich { text } }
                    },
                    ExplainBlock::Table { columns, rows } => rsx! {
                        div { key: "{i}", class: "study-explain-table", tabindex: "0",
                            table {
                                thead {
                                    tr {
                                        for (c, col) in columns.into_iter().enumerate() {
                                            th { key: "{c}", scope: "col", Rich { text: col } }
                                        }
                                    }
                                }
                                tbody {
                                    for (r, row) in rows.into_iter().enumerate() {
                                        tr { key: "{r}",
                                            for (c, cell) in row.into_iter().enumerate() {
                                                td { key: "{c}", Rich { text: cell } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    },
                }
            }
        }
    }
}
