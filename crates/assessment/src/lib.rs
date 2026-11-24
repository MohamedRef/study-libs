//! Reproducible ordering for medical question options and exam selections.

/// The order to show `options` in: `order[shown] = original index`.
/// Numeric options go smallest first, options that point at other options
/// keep the book's order, and the rest are shuffled. The Anki export uses it
/// too, seeded per note.
pub fn option_order(options: &[String], rng: &mut Rng) -> Vec<usize> {
    let mut order: Vec<usize> = (0..options.len()).collect();
    if let Some(sorted) = numeric_order(options) {
        order = sorted;
    } else if shufflable(options) {
        rng.shuffle(&mut order);
    }
    order
}

/// Options that all start with a number ("250/mm³", "< 1.1 g/dL") read best
/// smallest first, as exam papers print them.
fn numeric_order(options: &[String]) -> Option<Vec<usize>> {
    let values: Vec<f64> = options
        .iter()
        .map(|o| leading_number(o))
        .collect::<Option<_>>()?;
    let mut order: Vec<usize> = (0..options.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    Some(order)
}

fn leading_number(o: &str) -> Option<f64> {
    let o = o.trim_start();
    // "Above 10 ng/ml", "Less than 2": the comparison word goes like `>`.
    let o = [
        "above ",
        "below ",
        "over ",
        "under ",
        "more than ",
        "less than ",
    ]
    .iter()
    .find_map(|w| {
        o.get(..w.len())
            .filter(|p| p.eq_ignore_ascii_case(w))
            .map(|_| &o[w.len()..])
    })
    .unwrap_or(o);
    let o = o.trim_start_matches(|c: char| c.is_whitespace() || "<>≤≥=~".contains(c));
    let end = o
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == ','))
        .unwrap_or(o.len());
    o[..end].replace(',', "").parse().ok()
}

/// Options that point at other options ("All of the above", "Both A and B")
/// only make sense in the book's order.
pub fn shufflable(options: &[String]) -> bool {
    !options.iter().any(|o| {
        let o = o.trim().to_ascii_lowercase();
        o.contains("of the above")
            || o.contains("of these")
            || matches!(o.as_str(), "both" | "neither" | "none")
            || o.starts_with("both ")
            || o.starts_with("neither ")
            || refers_by_letter(&o)
    })
}

/// "A and C", "A, B or D": an option made only of option letters.
fn refers_by_letter(o: &str) -> bool {
    let words: Vec<&str> = o
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words.len() >= 2
        && words.iter().any(|w| matches!(*w, "and" | "or"))
        && words
            .iter()
            .all(|w| matches!(*w, "a" | "b" | "c" | "d" | "e" | "and" | "or" | "only"))
}

/// A small seeded generator (SplitMix64), so papers are reproducible in
/// tests and core stays free of platform randomness.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next_u64() % n as u64) as usize
    }

    pub fn shuffle<T>(&mut self, xs: &mut [T]) {
        for i in (1..xs.len()).rev() {
            xs.swap(i, self.below(i + 1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_that_name_others_stay_in_order() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert!(shufflable(&s(&[
            "Propranolol",
            "Carvedilol",
            "Band ligation",
            "TIPS"
        ])));
        assert!(!shufflable(&s(&["a", "b", "c", "All of the above"])));
        assert!(!shufflable(&s(&["a", "b", "Both a and b", "d"])));
        assert!(!shufflable(&s(&["x", "y", "z", "A and C"])));
        assert!(!shufflable(&s(&["x", "y", "z", "All of these"])));
        assert!(!shufflable(&s(&[
            "Hepatitis B",
            "Hepatitis C",
            "Both",
            "Neither"
        ])));
        assert!(!shufflable(&s(&["x", "y", "None"])));
        assert!(shufflable(&s(&["None while compensated", "x", "y"])));
        assert!(shufflable(&s(&[
            "Vitamin A and D deficiency",
            "x",
            "y",
            "z"
        ])));
    }

    #[test]
    fn seeded_order_stays_compatible_with_existing_papers_and_exports() {
        let options = ["Alpha", "Beta", "Gamma", "Delta", "Epsilon"].map(str::to_owned);
        assert_eq!(option_order(&options, &mut Rng::new(1)), [2, 1, 4, 3, 0]);
    }

    #[test]
    fn numeric_options_go_smallest_first() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(
            numeric_order(&s(&["500/mm³", "100/mm³", "≥ 250/mm³", "1,000/mm³"])),
            Some(vec![1, 2, 0, 3])
        );
        assert_eq!(
            numeric_order(&s(&["1.1 g/dL", "0.5 g/dL"])),
            Some(vec![1, 0])
        );
        assert_eq!(numeric_order(&s(&["Class A", "5"])), None);
        assert_eq!(
            numeric_order(&s(&["Above 20 ng/ml", "above 10 ng/ml", "Less than 5"])),
            Some(vec![2, 1, 0])
        );
    }
}
