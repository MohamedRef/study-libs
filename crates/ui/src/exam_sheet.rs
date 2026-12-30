//! The exam-night sheet: one page per course that gathers what to read the
//! night before the exam (the learner's weak facts, notes and highlights,
//! then the book's mnemonics, key facts and tables), on screen and on paper.
//!
//! The app builds the sheet from its own content and store ([`SheetPart`]s
//! in the order to show them, already filtered to the parts and lectures the
//! learner picked) and owns the page around it: course chips, part toggles
//! and the print button. This module renders the sheet and prepares it for
//! printing.
//!
//! Printing: [`print_js`] copies the rendered sheet into a plain `#study-print`
//! box directly under `body`, and [`EXAM_SHEET_CSS`] prints only that box, as
//! black text on white, with every scroll container out of the way. The app
//! then opens the platform's print dialog (the WebView's own print on the
//! Mac, Android's PrintManager over the WebView, `window.print()` on the
//! web), where "Save as PDF" makes the PDF.

use dioxus::prelude::*;

pub const EXAM_SHEET_CSS: &str = include_str!("exam-sheet.css");

/// One thing on the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SheetEntry {
    /// A fact: a card's question and answer, or a filled-in cloze (`answer`
    /// `None`). English; `**bold**` marks the words that matter.
    Fact {
        text: String,
        answer: Option<String>,
        cite: String,
    },
    /// A list to recall, with its memory hook (a mnemonic, a story) when it
    /// has one. The hook is in the learner's language.
    List {
        prompt: String,
        points: Vec<String>,
        hook: Option<String>,
        cite: String,
    },
    /// A comparison table, every cell shown.
    Table {
        title: String,
        columns: Vec<String>,
        rows: Vec<Vec<String>>,
        cite: String,
    },
    /// The learner's own words or marks: a note, or highlighted text. `on`
    /// says what it is on (a question, a lesson); `tone` is a highlight's
    /// colour name, empty for a note.
    Mine {
        text: String,
        on: String,
        tone: String,
        cite: String,
    },
}

/// One lecture's entries within a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetGroup {
    pub key: String,
    pub heading: String,
    pub entries: Vec<SheetEntry>,
}

/// One part of the sheet (weak facts, notes, mnemonics…), by lecture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetPart {
    pub key: String,
    pub heading: String,
    pub groups: Vec<SheetGroup>,
}

impl SheetPart {
    /// How many entries the part holds.
    pub fn len(&self) -> usize {
        self.groups.iter().map(|g| g.entries.len()).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|g| g.entries.is_empty())
    }
}

/// The id the rendered sheet carries, for [`print_js`].
pub const SHEET_ID: &str = "study-exam-sheet";

/// Script for `document::eval` that copies the sheet into the print box
/// under `body`, replacing an earlier copy, and marks the page as printing.
/// With `then_print`, it opens the browser's print dialog too (the web), and
/// takes the copy and the printing mark away once the dialog closes
/// (`afterprint`), so the browser's own Print on another page later
/// prints that page, not this sheet. A native print dialog (Android, the
/// Mac) renders the page after the script returns, so there the copy stays
/// until the next print replaces it. It returns `true` when the sheet was
/// found, so a native print waits for it.
pub fn print_js(then_print: bool) -> String {
    let print = if then_print {
        r#"window.addEventListener("afterprint", function () {
    var done = document.getElementById("study-print");
    if (done) done.remove();
    document.documentElement.classList.remove("study-printing");
  }, { once: true });
  window.print();"#
    } else {
        ""
    };
    format!(
        r#"return (function () {{
  var src = document.getElementById("{SHEET_ID}");
  if (!src) return false;
  var old = document.getElementById("study-print");
  if (old) old.remove();
  var box = document.createElement("div");
  box.id = "study-print";
  box.setAttribute("dir", "rtl");
  box.setAttribute("lang", "ar");
  box.innerHTML = src.outerHTML;
  var copy = box.firstElementChild;
  if (copy) copy.removeAttribute("id");
  document.body.appendChild(box);
  document.documentElement.classList.add("study-printing");
  {print}
  return true;
}})()"#
    )
}

#[component]
fn Rich(text: String) -> Element {
    rsx! {
        for (i, (run, bold)) in crate::bold_runs(&text).into_iter().enumerate() {
            if bold {
                strong { key: "{i}", "{run}" }
            } else {
                "{run}"
            }
        }
    }
}

#[component]
fn Cite(cite: String) -> Element {
    if cite.is_empty() {
        return rsx! {};
    }
    rsx! {
        span { class: "xs-cite", bdi { "{cite}" } }
    }
}

#[component]
fn Entry(entry: SheetEntry) -> Element {
    match entry {
        SheetEntry::Fact { text, answer, cite } => rsx! {
            li { class: "xs-fact",
                span { class: "xs-en", lang: "en", dir: "ltr",
                    Rich { text }
                    if let Some(answer) = answer {
                        span { class: "xs-arrow", " → " }
                        strong { Rich { text: answer } }
                    }
                }
                Cite { cite }
            }
        },
        SheetEntry::List {
            prompt,
            points,
            hook,
            cite,
        } => rsx! {
            li { class: "xs-list",
                div { class: "xs-en", lang: "en", dir: "ltr",
                    p { class: "xs-prompt", Rich { text: prompt } }
                    ol { class: "xs-points",
                        for (i, p) in points.into_iter().enumerate() {
                            li { key: "{i}", Rich { text: p } }
                        }
                    }
                }
                if let Some(hook) = hook {
                    p { class: "xs-hook", dir: "auto", Rich { text: hook } }
                }
                Cite { cite }
            }
        },
        SheetEntry::Table {
            title,
            columns,
            rows,
            cite,
        } => rsx! {
            li { class: "xs-table",
                p { class: "xs-prompt xs-en", lang: "en", dir: "ltr", Rich { text: title } }
                div { class: "xs-scroll", tabindex: "0",
                    table { lang: "en", dir: "ltr",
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
                                        if c == 0 {
                                            th { key: "{c}", scope: "row", Rich { text: cell } }
                                        } else {
                                            td { key: "{c}", Rich { text: cell } }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                Cite { cite }
            }
        },
        SheetEntry::Mine {
            text,
            on,
            tone,
            cite,
        } => rsx! {
            li { class: "xs-mine", "data-tone": "{tone}",
                p { class: "xs-mine-text", dir: "auto", "{text}" }
                if !on.is_empty() {
                    p { class: "xs-on", dir: "auto", "{on}" }
                }
                Cite { cite }
            }
        },
    }
}

/// The sheet: a title, a line under it, then each non-empty part with its
/// lectures. `empty` shows when no part has anything.
#[component]
pub fn ExamSheet(
    title: String,
    sub: String,
    parts: Vec<SheetPart>,
    empty: String,
    #[props(default)] class: String,
) -> Element {
    let parts: Vec<SheetPart> = parts.into_iter().filter(|p| !p.is_empty()).collect();
    let class = if class.is_empty() {
        "study-xs".to_string()
    } else {
        format!("study-xs {class}")
    };
    rsx! {
        article { id: SHEET_ID, class,
            header { class: "xs-head",
                h2 { class: "xs-title", dir: "auto", "{title}" }
                if !sub.is_empty() {
                    p { class: "xs-sub", dir: "auto", "{sub}" }
                }
            }
            if parts.is_empty() {
                p { class: "xs-empty", "{empty}" }
            }
            for part in parts {
                section { key: "{part.key}", class: "xs-part", "data-part": "{part.key}",
                    h3 { class: "xs-part-head", "{part.heading}" }
                    for group in part.groups.into_iter().filter(|g| !g.entries.is_empty()) {
                        div { key: "{group.key}", class: "xs-group",
                            h4 { class: "xs-group-head", dir: "auto", "{group.heading}" }
                            ul { class: "xs-entries",
                                for (i, entry) in group.entries.into_iter().enumerate() {
                                    Entry { key: "{i}", entry }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
