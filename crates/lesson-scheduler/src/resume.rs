//! Where the learner was last, on any device, and the lesson Today's
//! "continue" opens from there. The apps keep the record in a synced
//! last-writer-wins setting, so every device reads the same place.

use crate::Agenda;

/// The last lesson the learner opened, moved through or finished.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LastPlace {
    /// The app's lesson id.
    pub lesson: String,
    /// The step on show (0-based).
    pub step: usize,
    /// The learner finished this lesson there.
    pub finished: bool,
    /// When this place was written (Unix milliseconds).
    pub at_ms: i64,
}

const VERSION: &str = "1";

impl LastPlace {
    /// A compact text form for the synced setting: the three apps read
    /// each other's format, and an unknown future version reads as nothing.
    pub fn encode(&self) -> String {
        let finished = u8::from(self.finished);
        format!(
            "{VERSION}|{}|{}|{finished}|{}",
            self.at_ms, self.step, self.lesson
        )
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.splitn(5, '|');
        if parts.next()? != VERSION {
            return None;
        }
        let at_ms = parts.next()?.parse().ok()?;
        let step = parts.next()?.parse().ok()?;
        let finished = match parts.next()? {
            "0" => false,
            "1" => true,
            _ => return None,
        };
        let lesson = parts.next()?;
        (!lesson.is_empty()).then(|| Self {
            lesson: lesson.to_owned(),
            step,
            finished,
            at_ms,
        })
    }

    /// Whether `self` should replace `old` as the place on show: the newer
    /// write wins, and a tie keeps the old one so repeated saves don't churn.
    pub fn is_newer_than(&self, old: Option<&Self>) -> bool {
        old.is_none_or(|old| self.at_ms > old.at_ms && self != old)
    }
}

/// What Today's lesson button opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Continue {
    /// The lesson the learner left part-way: reopen it at its saved step.
    Resume,
    /// Index into the day's lesson work: the lesson to start.
    Start(usize),
}

/// The lesson Today's "continue" opens. The lesson the learner left
/// part-way, on any device, wins: it reopens at its saved step. Once it is
/// finished (or there is none), the day's own rotation picks the next one.
/// `unfinished` says whether a lesson still stands part-way (not finished
/// since, not reset).
pub fn continue_lesson(
    today: Option<&Agenda>,
    last: Option<&LastPlace>,
    unfinished: impl Fn(&str) -> bool,
) -> Option<Continue> {
    if last.is_some_and(|place| !place.finished && unfinished(&place.lesson)) {
        return Some(Continue::Resume);
    }
    today?.next_lesson.map(Continue::Start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DayBudget, LessonWork, agendas};

    fn place(lesson: &str, step: usize, finished: bool, at_ms: i64) -> LastPlace {
        LastPlace {
            lesson: lesson.into(),
            step,
            finished,
            at_ms,
        }
    }

    #[test]
    fn the_text_form_round_trips_and_refuses_what_it_cannot_read() {
        let p = place("hem.L01.lesson1", 4, true, 1_764_000_000_000);
        assert_eq!(p.encode(), "1|1764000000000|4|1|hem.L01.lesson1");
        assert_eq!(LastPlace::decode(&p.encode()), Some(p));
        // A lesson id may itself hold the separator.
        let odd = place("a|b", 0, false, 1);
        assert_eq!(LastPlace::decode(&odd.encode()), Some(odd));
        for bad in [
            "",
            "2|1|0|0|x",
            "1|x|0|0|a",
            "1|1|x|0|a",
            "1|1|0|2|a",
            "1|1|0|0|",
            "1|1|0",
        ] {
            assert_eq!(LastPlace::decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn newer_places_replace_older_ones() {
        let old = place("a", 1, false, 10);
        assert!(old.is_newer_than(None));
        assert!(place("a", 2, false, 11).is_newer_than(Some(&old)));
        assert!(!place("b", 0, false, 10).is_newer_than(Some(&old)));
        assert!(!place("b", 0, false, 9).is_newer_than(Some(&old)));
    }

    fn day(work: &[LessonWork], done: &[usize]) -> Agenda {
        let budget = [DayBudget {
            minutes: 300,
            new_lessons: true,
            practice: true,
        }];
        agendas(work, &budget, |i| done.contains(&i)).remove(0)
    }

    fn work(group: &str) -> LessonWork {
        LessonWork {
            group: group.into(),
            minutes: 10,
        }
    }

    #[test]
    fn a_lesson_left_part_way_is_reopened_wherever_the_rotation_is() {
        let lessons = [work("blood"), work("research"), work("blood")];
        let today = day(&lessons, &[]);
        let last = place("blood.2", 3, false, 5);
        assert_eq!(
            continue_lesson(Some(&today), Some(&last), |_| true),
            Some(Continue::Resume)
        );
        // Even on a day with no lessons planned.
        assert_eq!(
            continue_lesson(None, Some(&last), |_| true),
            Some(Continue::Resume)
        );
        // Finished elsewhere since, or reset: the day's next lesson instead.
        assert_eq!(
            continue_lesson(Some(&today), Some(&last), |_| false),
            Some(Continue::Start(0))
        );
    }

    #[test]
    fn after_finishing_a_lesson_the_days_rotation_picks_the_next() {
        // Rotation: blood 0, research 1, blood 2.
        let lessons = [work("blood"), work("research"), work("blood")];
        let today = day(&lessons, &[0]);
        let last = place("blood.1", 9, true, 5);
        assert_eq!(
            continue_lesson(Some(&today), Some(&last), |_| true),
            Some(Continue::Start(1))
        );
    }

    #[test]
    fn with_no_place_the_days_order_stands() {
        let lessons = [work("blood"), work("research")];
        let today = day(&lessons, &[]);
        assert_eq!(
            continue_lesson(Some(&today), None, |_| true),
            Some(Continue::Start(0))
        );
        let all = day(&lessons, &[0, 1]);
        assert_eq!(continue_lesson(Some(&all), None, |_| true), None);
        assert_eq!(continue_lesson(None, None, |_| true), None);
    }
}
