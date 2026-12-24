//! Linked duplicate items (`same_as`). An item may declare that it asks the
//! same question as another item, usually in another lecture. Both items stay
//! where they are, but they share one review schedule: an answer to either
//! counts for both, so the learner reviews the question once.
//!
//! The review log is never rewritten. Each event keeps the id of the item that
//! was answered; the app replays events under the group's key ([`Twins::key`])
//! and gives every member of the group the state of that key.
//!
//! Links are one step: an item points straight at the group's key, and the key
//! itself declares no `same_as`. [`check`] refuses anything else, so a group is
//! a star around one key and never a chain or a cycle.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

/// Items linked by `same_as`, grouped by their key (the item they point at).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Twins {
    /// Each linked item (key included) to its group's key.
    key: HashMap<String, String>,
    /// Each key to every member of its group, key included, sorted.
    members: BTreeMap<String, Vec<String>>,
}

impl Twins {
    /// Groups `(item, same_as)` links. Give it links [`check`] accepted; a
    /// chain is not followed (each item maps to the id it names).
    pub fn new<I, A, B>(links: I) -> Self
    where
        I: IntoIterator<Item = (A, B)>,
        A: Into<String>,
        B: Into<String>,
    {
        let mut twins = Self::default();
        for (item, target) in links {
            let (item, target) = (item.into(), target.into());
            if item == target {
                continue;
            }
            twins.key.insert(item.clone(), target.clone());
            twins
                .key
                .entry(target.clone())
                .or_insert_with(|| target.clone());
            let group = twins.members.entry(target.clone()).or_default();
            for id in [target, item] {
                if !group.contains(&id) {
                    group.push(id);
                }
            }
        }
        for group in twins.members.values_mut() {
            group.sort();
        }
        twins
    }

    /// True when no item is linked.
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }

    /// The id the item's schedule is kept under: its group's key, or the
    /// item itself when it is not linked.
    pub fn key<'a>(&'a self, id: &'a str) -> &'a str {
        self.key.get(id).map_or(id, String::as_str)
    }

    /// Every member of the item's group, key included, sorted. Empty when
    /// the item is not linked.
    pub fn members(&self, id: &str) -> &[String] {
        self.members.get(self.key(id)).map_or(&[], Vec::as_slice)
    }

    /// The groups, each key with its members.
    pub fn groups(&self) -> impl Iterator<Item = (&str, &[String])> {
        self.members.iter().map(|(k, m)| (k.as_str(), m.as_slice()))
    }

    /// Keeps the first entry of each group, in the order given; unlinked
    /// entries all stay.
    pub fn first_per_group<T>(
        &self,
        items: impl IntoIterator<Item = T>,
        id: impl Fn(&T) -> &str,
    ) -> Vec<T> {
        let mut seen = std::collections::HashSet::new();
        items
            .into_iter()
            .filter(|t| seen.insert(self.key(id(t)).to_owned()))
            .collect()
    }
}

/// One item as [`check`] sees it.
#[derive(Clone, Copy, Debug)]
pub struct Linked<'a> {
    pub id: &'a str,
    /// The item's kind (`card`, `mcq`, ...): only items of one kind may share
    /// a schedule, since each kind is reviewed in its own way.
    pub kind: &'a str,
    pub same_as: Option<&'a str>,
}

/// A `same_as` link that can't be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkProblem {
    /// The target is not an item.
    Unknown { id: String, target: String },
    /// The item names itself.
    SelfLink { id: String },
    /// The target is itself linked to `next`: links go straight to the key.
    /// `next == id` is a cycle.
    Chain {
        id: String,
        target: String,
        next: String,
    },
    /// The two items are of different kinds.
    KindMismatch {
        id: String,
        kind: String,
        target: String,
        target_kind: String,
    },
}

impl fmt::Display for LinkProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown { id, target } => write!(f, "{id}: same_as {target} is not an item"),
            Self::SelfLink { id } => write!(f, "{id}: same_as names the item itself"),
            Self::Chain { id, target, next } if next == id => {
                write!(
                    f,
                    "{id}: same_as {target}, which links back to {id} (a cycle); link one way only"
                )
            }
            Self::Chain { id, target, next } => write!(
                f,
                "{id}: same_as {target}, which is itself same_as {next}; link straight to {next} (no chains)"
            ),
            Self::KindMismatch {
                id,
                kind,
                target,
                target_kind,
            } => write!(
                f,
                "{id}: same_as {target}, but {id} is kind {kind} and {target} is kind {target_kind}; only items of one kind share a review"
            ),
        }
    }
}

/// Every problem with the `same_as` links among `items`, in item order.
pub fn check<'a>(items: impl IntoIterator<Item = Linked<'a>>) -> Vec<LinkProblem> {
    let items: Vec<Linked<'a>> = items.into_iter().collect();
    let by_id: HashMap<&str, &Linked<'a>> = items.iter().map(|i| (i.id, i)).collect();
    let mut problems = Vec::new();
    for item in &items {
        let Some(target) = item.same_as else { continue };
        let (id, target_s) = (item.id.to_owned(), target.to_owned());
        if target == item.id {
            problems.push(LinkProblem::SelfLink { id });
            continue;
        }
        let Some(other) = by_id.get(target) else {
            problems.push(LinkProblem::Unknown {
                id,
                target: target_s,
            });
            continue;
        };
        if let Some(next) = other.same_as {
            problems.push(LinkProblem::Chain {
                id,
                target: target_s,
                next: next.to_owned(),
            });
            continue;
        }
        if other.kind != item.kind {
            problems.push(LinkProblem::KindMismatch {
                id,
                kind: item.kind.to_owned(),
                target: target_s,
                target_kind: other.kind.to_owned(),
            });
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked<'a>(id: &'a str, kind: &'a str, same_as: Option<&'a str>) -> Linked<'a> {
        Linked { id, kind, same_as }
    }

    #[test]
    fn twins_share_the_key_and_list_every_member() {
        let twins = Twins::new([("b.L02.001", "a.L01.001"), ("c.L03.001", "a.L01.001")]);
        assert_eq!(twins.key("b.L02.001"), "a.L01.001");
        assert_eq!(twins.key("a.L01.001"), "a.L01.001");
        assert_eq!(twins.key("lonely"), "lonely");
        assert_eq!(
            twins.members("c.L03.001"),
            ["a.L01.001", "b.L02.001", "c.L03.001"]
        );
        assert_eq!(twins.members("a.L01.001"), twins.members("b.L02.001"));
        assert!(twins.members("lonely").is_empty());
        assert_eq!(twins.groups().count(), 1);
        assert!(!twins.is_empty());
        assert!(Twins::new(Vec::<(String, String)>::new()).is_empty());
        assert!(
            Twins::new([("x", "x")]).is_empty(),
            "a self-link groups nothing"
        );
    }

    #[test]
    fn first_per_group_keeps_order_and_unlinked_items() {
        let twins = Twins::new([("b", "a")]);
        let kept = twins.first_per_group(["x", "b", "y", "a", "z"], |s| s);
        assert_eq!(kept, ["x", "b", "y", "z"]);
    }

    #[test]
    fn check_accepts_a_star_of_the_same_kind() {
        let items = [
            linked("a", "mcq", None),
            linked("b", "mcq", Some("a")),
            linked("c", "mcq", Some("a")),
        ];
        assert!(check(items).is_empty());
    }

    #[test]
    fn check_refuses_unknown_self_chain_cycle_and_kind_mismatch() {
        let items = [
            linked("a", "card", None),
            linked("u", "card", Some("nope")),
            linked("s", "card", Some("s")),
            linked("b", "card", Some("a")),
            linked("c", "card", Some("b")),
            linked("x", "mcq", Some("y")),
            linked("y", "mcq", Some("x")),
            linked("k", "cloze", Some("a")),
        ];
        let problems = check(items);
        assert_eq!(
            problems,
            [
                LinkProblem::Unknown {
                    id: "u".into(),
                    target: "nope".into()
                },
                LinkProblem::SelfLink { id: "s".into() },
                LinkProblem::Chain {
                    id: "c".into(),
                    target: "b".into(),
                    next: "a".into()
                },
                LinkProblem::Chain {
                    id: "x".into(),
                    target: "y".into(),
                    next: "x".into()
                },
                LinkProblem::Chain {
                    id: "y".into(),
                    target: "x".into(),
                    next: "y".into()
                },
                LinkProblem::KindMismatch {
                    id: "k".into(),
                    kind: "cloze".into(),
                    target: "a".into(),
                    target_kind: "card".into(),
                },
            ]
        );
        let text: Vec<String> = problems.iter().map(ToString::to_string).collect();
        assert!(text[0].contains("not an item"));
        assert!(text[2].contains("no chains"));
        assert!(text[3].contains("cycle"));
        assert!(text[5].contains("one kind"));
    }
}
