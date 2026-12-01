//! Assign named lessons across a finite calendar. The caller supplies the time
//! left after review, and zero minutes on rest and exam days.
use std::collections::{BTreeMap, VecDeque};

mod resume;
pub use resume::{Continue, LastPlace, continue_lesson};

#[derive(Clone, Debug)]
pub struct LessonWork {
    pub group: String,
    pub minutes: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Portion {
    pub lesson: usize,
    pub minutes: u32,
}

pub struct Schedule {
    pub days: Vec<Vec<Portion>>,
    pub unassigned_minutes: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct DayBudget {
    pub minutes: u32,
    pub new_lessons: bool,
    pub practice: bool,
}

pub struct Agenda {
    pub index: usize,
    pub portions: Vec<Portion>,
    pub lessons_left: u32,
    pub minutes_left: u32,
    pub next_lesson: Option<usize>,
    pub practice_minutes: u32,
    pub unassigned_minutes: u32,
}

impl Agenda {
    /// Total planned time, including lesson portions completed earlier today.
    pub fn scheduled_minutes(&self) -> u32 {
        self.practice_minutes
            + self
                .portions
                .iter()
                .map(|portion| portion.minutes)
                .sum::<u32>()
    }
}

/// Allocate named work through the deadline. The current day's lineup
/// stays intact when a lesson is finished. Future days redistribute only
/// outstanding work and never allocate lessons on protected practice days.
pub fn agendas(
    work: &[LessonWork],
    days: &[DayBudget],
    is_done: impl Fn(usize) -> bool,
) -> Vec<Agenda> {
    let capacity: Vec<_> = days
        .iter()
        .map(|day| {
            if day.new_lessons {
                (u64::from(day.minutes) * 2 / 3) as u32
            } else {
                0
            }
        })
        .collect();
    let Some((_, future)) = capacity.split_first() else {
        return Vec::new();
    };
    let initial = schedule(work, &capacity);
    let mut initial_days = initial.days.into_iter();
    let portions = initial_days.next().unwrap_or_default();
    let completed: Vec<_> = (0..work.len()).map(is_done).collect();
    let (later, unassigned_minutes) = if completed.contains(&true) {
        let mut outstanding = work.to_vec();
        for (lesson, done) in outstanding.iter_mut().zip(&completed) {
            if *done {
                lesson.minutes = 0;
            }
        }
        for portion in &portions {
            let minutes = &mut outstanding[portion.lesson].minutes;
            *minutes = minutes.saturating_sub(portion.minutes);
        }
        let future = schedule(&outstanding, future);
        (future.days, future.unassigned_minutes)
    } else {
        (initial_days.collect(), initial.unassigned_minutes)
    };
    let calendar = std::iter::once(portions).chain(later);
    days.iter()
        .zip(calendar)
        .enumerate()
        .map(|(index, (budget, portions))| {
            let mut lessons_left = 0;
            let mut minutes_left = 0;
            let mut next_lesson = None;
            let mut assigned_minutes = 0;
            for portion in &portions {
                assigned_minutes += portion.minutes;
                if !completed[portion.lesson] {
                    lessons_left += 1;
                    minutes_left += portion.minutes;
                    next_lesson.get_or_insert(portion.lesson);
                }
            }
            Agenda {
                index,
                portions,
                lessons_left,
                minutes_left,
                next_lesson,
                practice_minutes: if budget.practice {
                    budget.minutes.saturating_sub(assigned_minutes)
                } else {
                    0
                },
                unassigned_minutes,
            }
        })
        .collect()
}

/// Schedule the calendar and summarize the selected day.
pub fn agenda(
    work: &[LessonWork],
    days: &[DayBudget],
    selected: usize,
    is_done: impl Fn(usize) -> bool,
) -> Option<Agenda> {
    let index = selected.min(days.len().checked_sub(1)?);
    agendas(work, days, is_done).into_iter().nth(index)
}

pub fn unfinished_lesson_minutes(minutes: u32, steps: usize, completed_steps: usize) -> u32 {
    let steps = steps.max(1);
    let left = steps - completed_steps.min(steps - 1);
    (u64::from(minutes.max(1)) * left as u64).div_ceil(steps as u64) as u32
}

pub struct ReviewProgress {
    pub target: u32,
    pub done: u32,
    pub percent: Option<u32>,
    pub minutes_left: u32,
}

pub fn review_progress(
    new_goal: u32,
    new_done: u32,
    reviews_done: u32,
    reviews_due: u32,
    review_minutes: u32,
    seconds_per_new_item: u32,
) -> ReviewProgress {
    let target = new_goal + reviews_done + reviews_due;
    let done = new_goal.min(new_done) + reviews_done;
    ReviewProgress {
        target,
        done,
        percent: (u64::from(done) * 100)
            .checked_div(u64::from(target))
            .map(|p| p as u32),
        minutes_left: review_minutes
            + (new_goal.saturating_sub(new_done) * seconds_per_new_item).div_ceil(60),
    }
}

pub fn schedule(lessons: &[LessonWork], capacities: &[u32]) -> Schedule {
    let mut groups = BTreeMap::<&str, VecDeque<usize>>::new();
    for (i, lesson) in lessons.iter().enumerate().filter(|(_, l)| l.minutes > 0) {
        groups.entry(&lesson.group).or_default().push_back(i);
    }
    let mut groups = VecDeque::from_iter(groups.into_values());
    let mut order = VecDeque::new();
    while let Some(mut group) = groups.pop_front() {
        if let Some(i) = group.pop_front() {
            order.push_back((i, lessons[i].minutes));
        }
        if !group.is_empty() {
            groups.push_back(group);
        }
    }
    let mut remaining: u32 = lessons.iter().map(|l| l.minutes).sum();
    let mut capacity_left: u64 = capacities.iter().map(|&c| u64::from(c)).sum();
    let mut days = Vec::with_capacity(capacities.len());
    for &capacity in capacities {
        let mut day = Vec::new();
        if capacity > 0 && remaining > 0 {
            let fair = (u64::from(remaining) * u64::from(capacity)).div_ceil(capacity_left);
            let target = fair.min(u64::from(capacity)) as u32;
            let mut used = 0;
            while used < target {
                let Some((index, left)) = order.front_mut() else {
                    break;
                };
                // Keep a whole lesson together if tomorrow has room to absorb it.
                let room = capacity - used;
                if used > 0
                    && *left > room
                    && u64::from(remaining) <= capacity_left - u64::from(capacity)
                {
                    break;
                }
                let take = (*left).min(room);
                day.push(Portion {
                    lesson: *index,
                    minutes: take,
                });
                remaining -= take;
                used += take;
                *left -= take;
                if *left == 0 {
                    order.pop_front();
                }
            }
        }
        capacity_left -= u64::from(capacity);
        days.push(day);
    }
    Schedule {
        days,
        unassigned_minutes: remaining,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn work(group: &str, minutes: u32) -> LessonWork {
        LessonWork {
            group: group.into(),
            minutes,
        }
    }
    #[test]
    fn rotates_subjects_and_preserves_exam_days_and_capacity() {
        let lessons = [work("a", 4), work("a", 4), work("b", 4), work("c", 4)];
        let s = schedule(&lessons, &[8, 0, 8, 0]);
        assert_eq!(
            s.days
                .iter()
                .flatten()
                .map(|p| p.lesson)
                .collect::<Vec<_>>(),
            [0, 2, 3, 1]
        );
        assert!(s.days[1].is_empty() && s.days[3].is_empty());
        assert_eq!(s.unassigned_minutes, 0);
    }
    #[test]
    fn missed_work_redistributes_within_the_remaining_time() {
        let lessons = [work("a", 20), work("b", 5)];
        let s = schedule(&lessons, &[10, 0, 8]);
        assert_eq!(s.days[0][0].minutes, 10);
        assert_eq!(s.days[2][0].minutes, 8);
        assert_eq!(s.unassigned_minutes, 7);
        assert_eq!(schedule(&[], &[0, 10]).unassigned_minutes, 0);
    }

    #[test]
    fn completed_work_keeps_its_place_without_counting_as_remaining() {
        let work = [work("a", 4), work("b", 3)];
        let days = [DayBudget {
            minutes: 12,
            new_lessons: true,
            practice: true,
        }];
        let today = agenda(&work, &days, 99, |lesson| lesson == 0).unwrap();
        assert_eq!(today.index, 0);
        assert_eq!(today.portions.len(), 2);
        assert_eq!(today.lessons_left, 1);
        assert_eq!(today.minutes_left, 3);
        assert_eq!(today.next_lesson, Some(1));
        assert_eq!(today.practice_minutes, 5);
        assert_eq!(today.scheduled_minutes(), 12);
        assert!(agenda(&work, &[], 0, |_| false).is_none());
    }

    #[test]
    fn calendar_keeps_todays_lineup_and_excludes_completed_lessons_from_future_days() {
        let work = [work("a", 12), work("b", 4)];
        let learn = DayBudget {
            minutes: 9,
            new_lessons: true,
            practice: true,
        };
        let practice = DayBudget {
            minutes: 9,
            new_lessons: false,
            practice: true,
        };
        let calendar = agendas(&work, &[learn, practice, learn], |lesson| lesson == 0);
        assert_eq!(
            calendar[0].portions,
            vec![Portion {
                lesson: 0,
                minutes: 6
            }]
        );
        assert_eq!(calendar[0].lessons_left, 0);
        assert_eq!(calendar[1].practice_minutes, 9);
        assert_eq!(
            calendar[2].portions,
            vec![Portion {
                lesson: 1,
                minutes: 4
            }]
        );
        assert_eq!(calendar[2].unassigned_minutes, 0);
    }

    #[test]
    fn review_summary_uses_the_remaining_target_and_handles_an_empty_plan() {
        let stats = review_progress(6, 3, 2, 2, 2, 40);
        assert_eq!(
            (stats.done, stats.target, stats.percent, stats.minutes_left),
            (5, 10, Some(50), 4)
        );
        assert_eq!(review_progress(0, 1, 0, 0, 0, 40).percent, None);
        assert_eq!(unfinished_lesson_minutes(10, 3, 2), 4);
    }
}
