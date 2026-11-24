//! Source-level regression checks for tappable Dioxus controls.
//!
//! Apps supply their class names and exceptions. These checks are deliberately
//! heuristic and run alongside each app's browser and event tests.

use std::path::Path;

pub const PRESSABLE: &[&str] = &["button", "summary", "a"];

#[derive(Default)]
pub struct UiAuditPolicy<'a> {
    pub tappable: &'a [&'a str],
    pub allowed: &'a [(&'a str, &'a str)],
    pub exit_text: &'a [&'a str],
    pub side_action_cards: &'a [&'a str],
    pub skip_grouped: bool,
}

pub fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push((
                path.display().to_string(),
                std::fs::read_to_string(&path).unwrap(),
            ));
        }
    }
}

/// One rsx element with a class: its name, every class it can get, the
/// line it starts on, and the line its block ends on.
#[derive(Debug, PartialEq)]
pub struct SourceElement {
    pub element: String,
    pub shared: bool,
    pub classes: Vec<String>,
    pub line: usize,
    pub end: usize,
}

/// Every `element { class: …` in rsx, the element name taken from the text
/// just before the brace. The class may be a literal (`"card tap"`), a
/// conditional or `format!` (every literal on the line counts), and a
/// `{name}` in it is looked up in the file's `let name = …;`.
pub fn elements(src: &str) -> Vec<SourceElement> {
    const KEY: &str = "class: ";
    let mut found = Vec::new();
    let lines: Vec<&str> = src.lines().collect();
    // A shared card's `class:` prop on its own line belongs to that card.
    let mut prop_line = None;
    for (line_no, line) in lines.iter().enumerate() {
        if prop_line == Some(line_no) {
            continue;
        }
        // Shared Card/DivCard add the "card" class inside the component,
        // not at the call site. Continue auditing them as real native
        // section/div cards; otherwise the UX scanner silently misses
        // newly migrated surfaces (including calls with no class prop).
        let shared = match line.trim_start() {
            s if s.starts_with("crate::ui::CardButton {") => Some("button"),
            s if s.starts_with("crate::ui::Card {") => Some("section"),
            s if s.starts_with("crate::ui::DivCard {") => Some("div"),
            _ => None,
        };
        if let Some(mut element) = shared {
            let mut classes = vec!["card".to_owned()];
            let end = block_end(&lines, line_no);
            let mut depth = 0i32;
            for (offset, text) in lines[line_no..=end].iter().enumerate() {
                let code = strip_strings(text);
                if let Some(at) = text.find("class: ") {
                    let before = strip_strings(&text[..at]);
                    let own = depth + before.matches('{').count() as i32
                        - before.matches('}').count() as i32;
                    if own == 1 {
                        prop_line = Some(line_no + offset);
                        for lit in literals(&text[at + "class: ".len()..]) {
                            expand(src, &lit, &mut classes, 0);
                        }
                    }
                }
                if let Some(at) = code.find("element:") {
                    let before = &code[..at];
                    let own = depth + before.matches('{').count() as i32
                        - before.matches('}').count() as i32;
                    if own == 1
                        && let Some(kind) = code[at..].split("CardElement::").nth(1)
                    {
                        element = match kind
                            .split(|c: char| !c.is_alphanumeric())
                            .next()
                            .unwrap_or("")
                        {
                            "Div" => "div",
                            "Article" => "article",
                            "Aside" => "aside",
                            "Paragraph" => "p",
                            "List" => "ul",
                            "ListItem" => "li",
                            "Disclosure" => "details",
                            _ => "section",
                        };
                    }
                }
                depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
            }
            found.push(SourceElement {
                element: element.to_owned(),
                shared: true,
                classes,
                line: line_no + 1,
                end: end + 1,
            });
            continue;
        }
        let mut rest: &str = line;
        while let Some(at) = rest.find(KEY) {
            let before = strip_strings(&rest[..at]);
            let value = &rest[at + KEY.len()..];
            rest = value;
            // `class: x` inside a string or a comment, or a struct field.
            if before.matches('"').count() % 2 == 1 || before.contains("//") {
                continue;
            }
            let mut classes = Vec::new();
            for lit in literals(value) {
                expand(src, &lit, &mut classes, 0);
            }
            // `li { key: "x", class: "y"` on one line, or `button {` on a line above.
            let (element, open_line) = match before.rfind('{') {
                Some(b) => (ident_before(&before[..b]), line_no),
                None if before.trim().is_empty() || before.trim_end().ends_with(',') => lines
                    [..line_no]
                    .iter()
                    .enumerate()
                    .rev()
                    .map(|(i, l)| (i, l.trim()))
                    .find(|(_, l)| l.ends_with('{'))
                    .map_or((String::new(), line_no), |(i, l)| {
                        (ident_before(&strip_strings(&l[..l.len() - 1])), i)
                    }),
                None => (String::new(), line_no),
            };
            if !element.is_empty() && !classes.is_empty() {
                found.push(SourceElement {
                    element,
                    shared: false,
                    classes,
                    line: line_no + 1,
                    end: block_end(&lines, open_line) + 1,
                });
            }
        }
    }
    found
}

/// The string literals in `value`, up to the end of the line: one for
/// `"card"`, both for `if x { "a" } else { "b" }`.
fn literals(value: &str) -> Vec<String> {
    let value = value.trim_start();
    // A plain literal is the class on its own; anything after it is another field.
    if let Some(body) = value.strip_prefix('"') {
        return vec![body[..body.find('"').unwrap_or(body.len())].to_string()];
    }
    let starts = ["if ", "match ", "format!(", "&format!("];
    if !starts.iter().any(|s| value.starts_with(s))
        && !value.starts_with(|c: char| c.is_ascii_lowercase())
    {
        return Vec::new();
    }
    // A bare `class: name,` is a variable: expand it like `"{name}"`.
    let ident: String = value
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if !starts.iter().any(|s| value.starts_with(s)) {
        return vec![format!("{{{ident}}}")];
    }
    value
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

/// Adds the classes in `lit`; a `{name}` adds the literals of the file's
/// `let name = …;` (a match or a conditional), so a class built in a
/// variable is still checked.
fn expand(src: &str, lit: &str, out: &mut Vec<String>, depth: u8) {
    for word in lit.split_whitespace() {
        let Some(name) = word.strip_prefix('{').and_then(|w| w.strip_suffix('}')) else {
            out.push(word.to_string());
            continue;
        };
        if depth > 2 {
            continue;
        }
        let Some(at) = src
            .find(&format!("let {name} ="))
            .or_else(|| src.find(&format!("let mut {name} =")))
        else {
            continue;
        };
        let body = &src[at..];
        let body = &body[..body.find(";\n").unwrap_or(body.len())];
        for lit in body.split('"').skip(1).step_by(2) {
            expand(src, lit, out, depth + 1);
        }
    }
}

/// The line that closes the block opened on `open`: the first later line
/// indented no deeper than it.
fn block_end(lines: &[&str], open: usize) -> usize {
    let indent = |l: &str| l.len() - l.trim_start().len();
    let base = indent(lines[open]);
    lines
        .iter()
        .enumerate()
        .skip(open + 1)
        .find(|(_, l)| !l.trim().is_empty() && indent(l) <= base)
        .map_or(lines.len() - 1, |(i, _)| i)
}

/// The text with string literals emptied, so braces inside them don't count.
fn strip_strings(s: &str) -> String {
    let mut out = String::new();
    let mut in_str = false;
    for c in s.chars() {
        if c == '"' {
            in_str = !in_str;
            out.push(c);
        } else if !in_str {
            out.push(c);
        }
    }
    out
}

/// The identifier just before a `{`: `section { class` → `section`, and
/// `crate::art::Picture { class` → `Picture`.
fn ident_before(s: &str) -> String {
    let s = s.trim_end();
    let start = s
        .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
        .map_or(0, |i| i + 1);
    s[start..].to_string()
}

pub fn tappable_problems(root: &Path, policy: &UiAuditPolicy<'_>) -> Vec<String> {
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    let mut dead = Vec::new();
    for (path, src) in &files {
        if path.ends_with("dead_ends.rs") {
            continue;
        }
        for f in elements(src) {
            if PRESSABLE.contains(&f.element.as_str())
                || !f
                    .element
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_lowercase())
            {
                continue;
            }
            for class in &f.classes {
                if policy.tappable.contains(&class.as_str())
                    && !policy
                        .allowed
                        .contains(&(f.element.as_str(), class.as_str()))
                {
                    dead.push(format!(
                        "{path}:{}: `{}` has class `{class}` but can't be pressed",
                        f.line, f.element
                    ));
                }
            }
        }
    }
    dead.sort();
    dead.dedup();
    dead
}

/// The rsx block that opens on `line` (1-based): its text up to the
/// matching brace, string literals emptied.
fn block_from(lines: &[&str], line: usize) -> String {
    let mut depth = 0i32;
    let mut out = String::new();
    for l in &lines[line - 1..] {
        let l = strip_strings(l);
        for c in l.chars() {
            match c {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }
        out.push_str(&l);
        out.push('\n');
        if depth <= 0 {
            break;
        }
    }
    out.replace("crate::ui::CardButton {", "button {")
        .replace("CardButton {", "button {")
}

/// A card whose one job is one button (a lecture's "study", an invite) opens on a tap anywhere on it, not only on the
/// button: such a card carries `card-action` and an `onclick` of its own.
/// Cards with a choice (two buttons, a field, a link) are left alone.
/// Returns the lines of the cards in `src` that break this.
pub fn one_button_cards(src: &str, policy: &UiAuditPolicy<'_>) -> Vec<usize> {
    let lines: Vec<&str> = src.lines().collect();
    let mut dead = Vec::new();
    for SourceElement {
        element,
        classes,
        line,
        ..
    } in elements(src)
    {
        let classes: Vec<&str> = classes.iter().map(String::as_str).collect();
        if PRESSABLE.contains(&element.as_str())
            || !classes.contains(&"card")
            || (policy.skip_grouped && classes.contains(&"grouped"))
        {
            continue;
        }
        let block = block_from(&lines, line);
        let controls = [
            "button {",
            "input {",
            "textarea {",
            "select {",
            "a {",
            "summary {",
            "for ",
            "Link {",
        ]
        .iter()
        .map(|c| block.matches(c).count())
        .sum::<usize>();
        let buttons = block.matches("button {").count();
        // Components inside may hold their own controls: only a plain card counts.
        let nested = block.lines().skip(1).any(|l| {
            let t = l.trim_start();
            t.chars().next().is_some_and(|c| c.is_ascii_uppercase()) && t.contains(" {")
        });
        // A card whose button only leaves (Back, Play again, Review home) shows a result, not a thing.
        let raw: String = lines[line - 1..line - 1 + block.lines().count()].join("\n");
        let side = policy.exit_text.iter().any(|e| raw.contains(e))
            || classes.iter().any(|c| policy.side_action_cards.contains(c));
        if buttons == 1 && controls == 1 && !nested && !side {
            let head: String = block
                .lines()
                .take_while(|l| !l.contains("button {"))
                .collect();
            if !classes.contains(&"card-action") || !head.contains("onclick") {
                dead.push(line);
            }
        }
    }
    dead
}

pub fn single_action_problems(root: &Path, policy: &UiAuditPolicy<'_>) -> Vec<String> {
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    files
        .iter()
        .filter(|(path, _)| !path.ends_with("dead_ends.rs"))
        .flat_map(|(path, src)| {
            one_button_cards(src, policy).into_iter().map(move |line| {
                format!(
                    "{path}:{line}: a one-button card should open on a tap anywhere (`card-action` + onclick)"
                )
            })
        })
        .collect()
}

/// Elements a pointer or an underline may sit on: real controls, and a
/// `label` (it toggles its checkbox).
const LINKISH_OK: &[&str] = &[
    "button", "summary", "a", "label", "input", "select", "textarea",
];

/// Class sets the CSS draws as a link or a control: a rule with
/// `cursor: pointer` or an underline whose selector is just those classes
/// (`.chip.toggle` → both), on no element or on one that can't be pressed.
pub fn linkish_classes(css: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    let css = strip_comments(css);
    for rule in css.split('}') {
        let Some((selectors, decls)) = rule.rsplit_once('{') else {
            continue;
        };
        let decls = decls.replace(' ', "");
        if !(decls.contains("cursor:pointer") || decls.contains("text-decoration:underline")) {
            continue;
        }
        for sel in selectors.split(',') {
            // Only a rule on the element itself: `.row .name { cursor }` is
            // about a name inside a row, which the row's own check covers.
            let sel = sel.trim();
            if sel.contains([' ', '>', '+', '~']) {
                continue;
            }
            // The subject, before any pseudo-class.
            let subject = sel;
            let subject = subject.split(':').next().unwrap_or("");
            let element: String = subject
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric())
                .collect();
            if LINKISH_OK.contains(&element.as_str()) {
                continue;
            }
            let set: Vec<String> = subject
                .split('.')
                .skip(1)
                .map(|c| {
                    c.chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
                        .collect::<String>()
                })
                .filter(|c| !c.is_empty())
                .collect();
            // `mark.target` is about a mark only; `.row` about any element.
            let entry = (element, set);
            if !entry.1.is_empty() && !out.contains(&entry) {
                out.push(entry);
            }
        }
    }
    out
}

pub fn strip_comments(css: &str) -> String {
    let mut out = String::new();
    let mut rest = css;
    while let Some(at) = rest.find("/*") {
        out.push_str(&rest[..at]);
        rest = rest[at..].find("*/").map_or("", |e| &rest[at + e + 2..]);
    }
    out.push_str(rest);
    out
}

pub fn link_problems(root: &Path, policy: &UiAuditPolicy<'_>) -> Vec<String> {
    let mut css = String::new();
    for dir in ["assets", "src"] {
        let mut files = Vec::new();
        css_files(&root.join(dir), &mut files);
        for f in files {
            css.push_str(&std::fs::read_to_string(f).unwrap());
            css.push('\n');
        }
    }
    let linkish = linkish_classes(&css);
    let mut files = Vec::new();
    sources(&root.join("src"), &mut files);
    let mut dead = Vec::new();
    for (path, src) in &files {
        if path.ends_with("dead_ends.rs") {
            continue;
        }
        let lines: Vec<&str> = src.lines().collect();
        for f in elements(src) {
            if LINKISH_OK.contains(&f.element.as_str())
                || !f
                    .element
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_lowercase())
                || has_onclick(&lines, f.line)
            {
                continue;
            }
            for (element, set) in &linkish {
                let on = element.is_empty() || *element == f.element;
                let allowed = set
                    .iter()
                    .any(|c| policy.allowed.contains(&(f.element.as_str(), c.as_str())));
                if on && !allowed && set.iter().all(|c| f.classes.contains(c)) {
                    dead.push(format!(
                        "{path}:{}: `{}.{}` looks like a link or control (CSS: pointer or underline) but can't be pressed",
                        f.line,
                        f.element,
                        set.join(".")
                    ));
                }
            }
        }
    }
    dead.sort();
    dead.dedup();
    dead
}

/// Whether the element starting on `line` has its own `onclick` (before
/// its first child element).
pub fn has_onclick(lines: &[&str], line: usize) -> bool {
    lines[line - 1..]
        .iter()
        .take(12)
        .enumerate()
        .take_while(|(i, l)| *i == 0 || !l.trim_end().ends_with('{') || l.contains("onclick"))
        .any(|(_, l)| l.contains("onclick"))
}

pub fn css_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            css_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "css") {
            out.push(path);
        }
    }
}
