//! Study time statistics: where the minutes went, how they compare, the
//! goal streak and the feedback lines of the time dashboard
//! ([`crate::TimeDashboard`]). Pure logic: no UI, no clock, no IO.
//!
//! Days are the app's own study-day numbers, counted from 1970-01-01 (a day
//! starts when the app's clock says, 4 am in the medical apps). Weekdays are
//! Saturday-first (0 = Saturday … 6 = Friday), the Egyptian week.
//!
//! The app turns everything it knows into [`Entry`] rows: active lesson-page
//! time from its [`DayLog`]s and answer time from its review or activity
//! log, each with the course and the unit (lecture, lesson) it belongs to.
//!
//! Streak rules, from habit research (Duolingo, Mobbin's study of 859 streak
//! designs, INSEAD's streak experiments): a day counts when the daily goal
//! is met; today never breaks the streak before it ends; one missed day a
//! week is a rest day that keeps it alive (it adds nothing); and a broken
//! streak is never shown, only the current and the best one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// A study day: days since 1970-01-01 in the app's local study calendar.
pub type Day = i32;

/// Saturday-first weekday of a day (0 = Saturday).
pub fn weekday(day: Day) -> usize {
    // 1970-01-01 was a Thursday, index 5 in a Saturday-first week.
    (day + 5).rem_euclid(7) as usize
}

/// Streak lengths worth a word of celebration.
pub const MILESTONES: [u32; 9] = [3, 7, 14, 30, 50, 100, 200, 365, 500];

/// The one rest day a streak may take is at least this far from the last.
const REST_EVERY: Day = 7;

/// One device's active lesson-page time on one study day, per lesson and
/// hour of the day. Apps keep one per device and day as a synced record
/// (its own key, so two devices never overwrite each other).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayLog {
    pub day: Day,
    /// Lesson id → local hour (0–23) → milliseconds.
    #[serde(default)]
    pub lessons: BTreeMap<String, BTreeMap<u8, u64>>,
}

impl DayLog {
    pub fn new(day: Day) -> DayLog {
        DayLog {
            day,
            lessons: BTreeMap::new(),
        }
    }

    /// Adds `delta_ms` to a lesson at an hour. A negative delta (idle time
    /// taken back, or an answer's time that the review log holds already)
    /// comes off that hour first, then the lesson's latest hours, never
    /// below zero.
    pub fn add(&mut self, lesson: &str, hour: u8, delta_ms: i64) {
        let hour = hour.min(23);
        if delta_ms >= 0 {
            let slot = self
                .lessons
                .entry(lesson.to_owned())
                .or_default()
                .entry(hour)
                .or_default();
            *slot = slot.saturating_add(delta_ms.unsigned_abs());
            return;
        }
        let Some(hours) = self.lessons.get_mut(lesson) else {
            return;
        };
        let mut back = delta_ms.unsigned_abs();
        let order: Vec<u8> = std::iter::once(hour)
            .chain(hours.keys().rev().copied().filter(|h| *h != hour))
            .collect();
        for h in order {
            if back == 0 {
                break;
            }
            if let Some(ms) = hours.get_mut(&h) {
                let take = back.min(*ms);
                *ms -= take;
                back -= take;
            }
        }
        hours.retain(|_, ms| *ms > 0);
        if hours.is_empty() {
            self.lessons.remove(lesson);
        }
    }

    pub fn total_ms(&self) -> u64 {
        self.lessons.values().flat_map(|h| h.values()).sum()
    }

    /// One [`Entry`] per lesson and hour, with the app's course and unit.
    pub fn entries(&self, place: impl Fn(&str) -> (String, String)) -> Vec<Entry> {
        let mut out = Vec::new();
        for (lesson, hours) in &self.lessons {
            let (course, unit) = place(lesson);
            for (hour, ms) in hours {
                out.push(Entry {
                    day: self.day,
                    hour: *hour,
                    course: course.clone(),
                    unit: unit.clone(),
                    kind: Kind::Lesson,
                    ms: *ms,
                    answers: 0,
                    right: 0,
                });
            }
        }
        out
    }
}

/// What a stretch of time was spent on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    /// Reading a lesson page.
    Lesson,
    /// Answering cards, questions and cases.
    Answers,
}

/// A stretch of study time on one day and hour, in one unit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub day: Day,
    pub hour: u8,
    /// The course (or level) id; empty when unknown.
    pub course: String,
    /// The unit (lecture, lesson) id; empty when unknown.
    pub unit: String,
    pub kind: Kind,
    pub ms: u64,
    /// Answers given (for `Kind::Answers`).
    pub answers: u32,
    /// How many of them were right.
    pub right: u32,
}

/// The most one answer counts as study time. An answer's time is the wall
/// clock from the card coming up to the answer, so a card left open over
/// lunch or overnight (the app in the background) would otherwise count
/// hours. Long enough for a whole case.
pub const ANSWER_CAP_MS: u64 = 20 * 60_000;

/// The study time an answer that took `took_ms` counts, at most
/// [`ANSWER_CAP_MS`]. The lesson timer and the dashboard both use it, so
/// they agree.
pub fn answer_ms(took_ms: u64) -> u64 {
    took_ms.min(ANSWER_CAP_MS)
}

impl Entry {
    /// One answer from a review or activity log; its time is capped
    /// ([`answer_ms`]).
    pub fn answer(day: Day, hour: u8, course: &str, unit: &str, ms: u64, right: bool) -> Entry {
        Entry {
            day,
            hour,
            course: course.to_owned(),
            unit: unit.to_owned(),
            kind: Kind::Answers,
            ms: answer_ms(ms),
            answers: 1,
            right: u32::from(right),
        }
    }
}

/// One day's totals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DayTotal {
    pub lesson_ms: u64,
    pub answer_ms: u64,
    pub answers: u32,
    pub right: u32,
}

impl DayTotal {
    pub fn ms(&self) -> u64 {
        self.lesson_ms + self.answer_ms
    }

    pub fn minutes(&self) -> u32 {
        minutes(self.ms())
    }

    pub fn studied(&self) -> bool {
        self.ms() >= 60_000 || self.answers > 0
    }

    fn add(&mut self, e: &Entry) {
        match e.kind {
            Kind::Lesson => self.lesson_ms += e.ms,
            Kind::Answers => self.answer_ms += e.ms,
        }
        self.answers += e.answers;
        self.right += e.right;
    }

    fn merge(&mut self, o: &DayTotal) {
        self.lesson_ms += o.lesson_ms;
        self.answer_ms += o.answer_ms;
        self.answers += o.answers;
        self.right += o.right;
    }

    /// Share of right answers in percent, `None` without answers.
    pub fn accuracy(&self) -> Option<u32> {
        percent(self.right, self.answers)
    }
}

/// Whole minutes in `ms` (a started minute does not count yet), as the
/// lesson timer shows them ([`crate::whole_minutes`]): 59:40 reads 59, never
/// 60 on a day that is still short of a 60-minute goal.
pub fn minutes(ms: u64) -> u32 {
    crate::whole_minutes(ms)
}

fn percent(part: u32, whole: u32) -> Option<u32> {
    (whole > 0).then(|| ((u64::from(part) * 100 + u64::from(whole) / 2) / u64::from(whole)) as u32)
}

/// The dashboard's span: today, the last 7 days or the last 30 days.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Span {
    Day,
    #[default]
    Week,
    Month,
}

impl Span {
    pub fn days(self) -> u32 {
        match self {
            Span::Day => 1,
            Span::Week => 7,
            Span::Month => 30,
        }
    }
}

/// Totals over a run of days, `from..=to`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub from: Day,
    pub to: Day,
    pub total: DayTotal,
    /// Days with at least a minute of study or an answer.
    pub days_studied: u32,
    /// Days the goal was met.
    pub days_met: u32,
    /// Every day of the window, oldest first.
    pub days: Vec<(Day, DayTotal)>,
}

impl Window {
    pub fn minutes(&self) -> u32 {
        self.total.minutes()
    }

    /// Average minutes on the days he studied.
    pub fn minutes_per_study_day(&self) -> u32 {
        if self.days_studied == 0 {
            0
        } else {
            self.minutes() / self.days_studied
        }
    }

    pub fn has_data(&self) -> bool {
        self.total.ms() > 0 || self.total.answers > 0
    }
}

/// How one number moved against the window before.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// Nothing to compare (the window before was empty).
    New,
    Same,
    Up(u32),
    Down(u32),
}

impl Change {
    /// Change of a count, in percent of the earlier count.
    pub fn of(now: u64, before: u64) -> Change {
        if before == 0 {
            return if now == 0 { Change::Same } else { Change::New };
        }
        let pct = ((now as f64 / before as f64 - 1.0) * 100.0).round();
        match pct as i64 {
            -4..=4 => Change::Same,
            p if p > 0 => Change::Up(p.min(999) as u32),
            p => Change::Down(p.unsigned_abs().min(100) as u32),
        }
    }

    /// Change of a percentage, in points.
    pub fn points(now: Option<u32>, before: Option<u32>) -> Change {
        match (now, before) {
            (Some(a), Some(b)) if a.abs_diff(b) <= 1 => Change::Same,
            (Some(a), Some(b)) if a > b => Change::Up(a - b),
            (Some(a), Some(b)) => Change::Down(b - a),
            (Some(_), None) => Change::New,
            _ => Change::Same,
        }
    }
}

/// The goal streak.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Streak {
    /// Goal days in a row up to today (today counts once it is met).
    pub current: u32,
    pub best: u32,
    pub today_met: bool,
    /// Rest days the current streak took.
    pub rests: u32,
    /// The current streak has a rest day in its last week, so a miss
    /// today would end it.
    pub rest_used: bool,
}

impl Streak {
    /// The next milestone ahead of the current streak.
    pub fn next_milestone(&self) -> Option<u32> {
        MILESTONES.iter().copied().find(|m| *m > self.current)
    }

    /// The milestone the streak reached today, if it just did.
    pub fn milestone_today(&self) -> Option<u32> {
        (self.today_met && MILESTONES.contains(&self.current)).then_some(self.current)
    }
}

/// Minutes per unit or course over a window.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Share {
    pub course: String,
    /// Empty for a whole course.
    pub unit: String,
    pub total: DayTotal,
}

/// A feedback line: specific, warm and never about a broken streak. The
/// app writes the words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Insight {
    /// Today's goal is met.
    GoalMet { minutes: u32 },
    /// Minutes still to go today (shown once he started).
    GoalLeft { minutes: u32 },
    /// The streak reached a milestone today.
    Milestone { days: u32 },
    /// Today is the longest study day so far.
    Record { minutes: u32 },
    /// Studied again today after days away: a welcome, no count of them.
    Welcome,
    /// More time than the window before, in percent.
    More { span: Span, pct: u32 },
    /// Less time than the window before (a gentle line).
    Less { span: Span, pct: u32 },
    /// The goal was met on this share of the window's days.
    HitRate { span: Span, pct: u32 },
    /// The hour of the day he studies most (start hour of a 2-hour stretch).
    BestHour { hour: u8 },
    /// The weekday he studies most (Saturday-first).
    BestWeekday { weekday: usize },
    /// Accuracy on goal days against shorter days.
    LongerDaysSharper { long: u32, short: u32 },
    /// One unit took this share of the window's time.
    Focus {
        course: String,
        unit: String,
        pct: u32,
    },
    /// A rest day kept the streak: a miss today would end it.
    RestUsed,
}

/// Where a part of the dashboard leads in the app.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Today's study (the agenda, the next lesson).
    Today,
    /// The daily goal's setting.
    Goal,
    Course(String),
    Unit {
        course: String,
        unit: String,
    },
}

impl Insight {
    /// Where the line leads, if anywhere outside the dashboard.
    pub fn target(&self) -> Option<Target> {
        match self {
            Insight::GoalLeft { .. } | Insight::Welcome | Insight::RestUsed => Some(Target::Today),
            Insight::HitRate { .. } => Some(Target::Goal),
            // Time with no course has nothing to open.
            Insight::Focus { course, .. } if course.is_empty() => None,
            Insight::Focus { course, unit, .. } if !unit.is_empty() => Some(Target::Unit {
                course: course.clone(),
                unit: unit.clone(),
            }),
            Insight::Focus { course, .. } => Some(Target::Course(course.clone())),
            _ => None,
        }
    }
}

/// Everything the time dashboard reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TimeStats {
    pub today: Day,
    /// The daily goal in minutes (0: any study day counts as met).
    pub goal_min: u32,
    pub entries: Vec<Entry>,
    days: BTreeMap<Day, DayTotal>,
    /// The app's own streak, when it already has one (Kabar's Pelita), so
    /// the dashboard never shows two different streaks.
    own_streak: Option<Streak>,
}

impl TimeStats {
    pub fn new(entries: Vec<Entry>, today: Day, goal_min: u32) -> TimeStats {
        let mut days: BTreeMap<Day, DayTotal> = BTreeMap::new();
        for e in entries.iter().filter(|e| e.day <= today) {
            days.entry(e.day).or_default().add(e);
        }
        TimeStats {
            today,
            goal_min,
            entries,
            days,
            own_streak: None,
        }
    }

    /// Uses the app's own streak instead of the goal streak.
    pub fn with_streak(mut self, streak: Streak) -> TimeStats {
        self.own_streak = Some(streak);
        self
    }

    pub fn day(&self, day: Day) -> DayTotal {
        self.days.get(&day).copied().unwrap_or_default()
    }

    pub fn first_day(&self) -> Option<Day> {
        self.days.iter().find(|(_, t)| t.studied()).map(|(d, _)| *d)
    }

    fn goal_ms(&self) -> u64 {
        u64::from(self.goal_min) * 60_000
    }

    /// Whether a day met the goal (any study day, without a goal).
    pub fn met(&self, day: Day) -> bool {
        let t = self.day(day);
        if self.goal_min == 0 {
            t.studied()
        } else {
            t.ms() >= self.goal_ms()
        }
    }

    /// Share of the goal a day reached, 0–255 percent.
    pub fn goal_pct(&self, day: Day) -> u32 {
        let t = self.day(day);
        if self.goal_min == 0 {
            return if t.studied() { 100 } else { 0 };
        }
        ((t.ms() * 100 / self.goal_ms().max(1)) as u32).min(255)
    }

    /// The window of `days` days ending `back` windows before today
    /// (0 = the one ending today).
    pub fn window(&self, days: u32, back: u32) -> Window {
        let len = days.max(1) as Day;
        let to = self.today - len * back as Day;
        let from = to - len + 1;
        let mut w = Window {
            from,
            to,
            ..Window::default()
        };
        for d in from..=to {
            let t = self.day(d);
            w.total.merge(&t);
            w.days_studied += u32::from(t.studied());
            w.days_met += u32::from(self.met(d));
            w.days.push((d, t));
        }
        w
    }

    /// The same span the window before, cut to the same length so far:
    /// "these 7 days against the 7 before".
    pub fn span(&self, span: Span) -> (Window, Window) {
        (self.window(span.days(), 0), self.window(span.days(), 1))
    }

    /// Goal days over the days of a window that are over (today counts
    /// once met), in percent; `None` before the first study day.
    pub fn hit_rate(&self, w: &Window) -> Option<u32> {
        let first = self.first_day()?;
        let from = w.from.max(first);
        let counted = (from..=w.to)
            .filter(|d| *d < self.today || self.met(*d))
            .count() as u32;
        let met = (from..=w.to).filter(|d| self.met(*d)).count() as u32;
        percent(met, counted)
    }

    /// The goal streak (see the module notes for the rules).
    pub fn streak(&self) -> Streak {
        if let Some(own) = self.own_streak {
            return own;
        }
        let Some(first) = self.first_day() else {
            return Streak::default();
        };
        let (mut run, mut best, mut rests) = (0u32, 0u32, 0u32);
        let mut last_rest: Option<Day> = None;
        for d in first..=self.today {
            if self.met(d) {
                run += 1;
            } else if d == self.today {
                // Today is not over: it never breaks the streak.
            } else if run > 0
                && (self.met(d + 1) || d + 1 == self.today)
                && last_rest.is_none_or(|r| d - r >= REST_EVERY)
            {
                rests += 1;
                last_rest = Some(d);
            } else {
                run = 0;
                rests = 0;
                last_rest = None;
            }
            best = best.max(run);
        }
        Streak {
            current: run,
            best,
            today_met: self.met(self.today),
            rests,
            rest_used: last_rest.is_some_and(|r| self.today - r < REST_EVERY),
        }
    }

    fn in_window<'a>(&'a self, w: &Window) -> impl Iterator<Item = &'a Entry> {
        let (from, to) = (w.from, w.to);
        self.entries
            .iter()
            .filter(move |e| e.day >= from && e.day <= to)
    }

    /// Time per course over a window, most first.
    pub fn by_course(&self, w: &Window) -> Vec<Share> {
        let mut map: BTreeMap<&str, DayTotal> = BTreeMap::new();
        for e in self.in_window(w) {
            map.entry(e.course.as_str()).or_default().add(e);
        }
        sorted(map.into_iter().map(|(c, total)| Share {
            course: c.to_owned(),
            unit: String::new(),
            total,
        }))
    }

    /// Time per unit over a window (of one course, or all), most first.
    pub fn by_unit(&self, w: &Window, course: Option<&str>) -> Vec<Share> {
        let mut map: BTreeMap<(&str, &str), DayTotal> = BTreeMap::new();
        for e in self
            .in_window(w)
            .filter(|e| course.is_none_or(|c| c == e.course))
        {
            map.entry((e.course.as_str(), e.unit.as_str()))
                .or_default()
                .add(e);
        }
        sorted(map.into_iter().map(|((c, u), total)| Share {
            course: c.to_owned(),
            unit: u.to_owned(),
            total,
        }))
    }

    /// Milliseconds per local hour over a window.
    pub fn by_hour(&self, w: &Window) -> [u64; 24] {
        let mut hours = [0u64; 24];
        for e in self.in_window(w) {
            hours[usize::from(e.hour.min(23))] += e.ms;
        }
        hours
    }

    /// Average minutes per weekday (Saturday-first) over a window.
    pub fn by_weekday(&self, w: &Window) -> [u32; 7] {
        let (mut ms, mut n) = ([0u64; 7], [0u64; 7]);
        for (d, t) in &w.days {
            if *d < self.first_day().unwrap_or(self.today) {
                continue;
            }
            ms[weekday(*d)] += t.ms();
            n[weekday(*d)] += 1;
        }
        std::array::from_fn(|i| if n[i] == 0 { 0 } else { minutes(ms[i] / n[i]) })
    }

    /// The feedback lines for a span, most useful first.
    pub fn insights(&self, span: Span) -> Vec<Insight> {
        let mut out = Vec::new();
        let today = self.day(self.today);
        let streak = self.streak();
        if let Some(days) = streak.milestone_today() {
            out.push(Insight::Milestone { days });
        }
        if self.goal_min > 0 && streak.today_met {
            out.push(Insight::GoalMet {
                minutes: today.minutes(),
            });
        } else if self.goal_min > 0 && today.studied() {
            let left = self.goal_min.saturating_sub(today.minutes()).max(1);
            out.push(Insight::GoalLeft { minutes: left });
        }
        if today.studied() {
            let away = (1..=3).all(|i| !self.day(self.today - i).studied());
            let earlier = self.days.range(..self.today - 3).any(|(_, t)| t.studied());
            if away && earlier {
                out.push(Insight::Welcome);
            }
        }
        let past = self
            .days
            .range(..self.today)
            .filter(|(_, t)| t.studied())
            .count();
        let peak = self
            .days
            .range(..self.today)
            .map(|(_, t)| t.ms())
            .max()
            .unwrap_or(0);
        if past >= 7 && today.ms() > peak && today.minutes() >= 10 {
            out.push(Insight::Record {
                minutes: today.minutes(),
            });
        }
        if streak.rest_used && !streak.today_met && streak.current > 0 {
            out.push(Insight::RestUsed);
        }
        let (now, before) = self.span(span);
        if span != Span::Day && before.has_data() && now.has_data() {
            match Change::of(now.total.ms(), before.total.ms()) {
                Change::Up(pct) => out.push(Insight::More { span, pct }),
                Change::Down(pct) if pct >= 15 => out.push(Insight::Less { span, pct }),
                _ => {}
            }
        }
        if span != Span::Day
            && let Some(pct) = self.hit_rate(&now)
            && now.days_studied > 0
        {
            out.push(Insight::HitRate { span, pct });
        }
        let month = self.window(30, 0);
        if month.days_studied >= 5 {
            let hours = self.by_hour(&month);
            let best = (0..24)
                .max_by_key(|h| hours[*h] + hours[(*h + 1) % 24])
                .unwrap_or(0);
            if hours[best] + hours[(best + 1) % 24] > 0 {
                out.push(Insight::BestHour { hour: best as u8 });
            }
            let week = self.by_weekday(&month);
            if let Some((wd, m)) = week.iter().enumerate().max_by_key(|(_, m)| **m)
                && *m > 0
                && month.days_studied >= 10
            {
                out.push(Insight::BestWeekday { weekday: wd });
            }
        }
        if let Some((long, short)) = self.accuracy_by_length(&month)
            && long > short + 2
        {
            out.push(Insight::LongerDaysSharper { long, short });
        }
        if span != Span::Day
            && let Some(top) = self.by_unit(&now, None).into_iter().next()
            && now.total.ms() >= 30 * 60_000
        {
            let pct = (top.total.ms() * 100 / now.total.ms().max(1)) as u32;
            if pct >= 40 && !top.unit.is_empty() {
                out.push(Insight::Focus {
                    course: top.course,
                    unit: top.unit,
                    pct,
                });
            }
        }
        out
    }

    /// Accuracy on goal days against days under the goal, when each side
    /// has at least 20 answers.
    pub fn accuracy_by_length(&self, w: &Window) -> Option<(u32, u32)> {
        if self.goal_min == 0 {
            return None;
        }
        let (mut long, mut short) = (DayTotal::default(), DayTotal::default());
        for (d, t) in &w.days {
            if self.met(*d) {
                long.merge(t)
            } else {
                short.merge(t)
            }
        }
        (long.answers >= 20 && short.answers >= 20)
            .then(|| (long.accuracy().unwrap_or(0), short.accuracy().unwrap_or(0)))
    }
}

fn sorted(it: impl Iterator<Item = Share>) -> Vec<Share> {
    let mut v: Vec<Share> = it
        .filter(|s| s.total.ms() > 0 || s.total.answers > 0)
        .collect();
    v.sort_by(|a, b| {
        b.total
            .ms()
            .cmp(&a.total.ms())
            .then_with(|| a.unit.cmp(&b.unit))
    });
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: u64 = 60_000;

    fn lesson(day: Day, hour: u8, unit: &str, min: u64) -> Entry {
        Entry {
            day,
            hour,
            course: "c".into(),
            unit: unit.into(),
            kind: Kind::Lesson,
            ms: min * MIN,
            answers: 0,
            right: 0,
        }
    }

    fn stats(days: &[(Day, u64)], today: Day, goal: u32) -> TimeStats {
        TimeStats::new(
            days.iter().map(|(d, m)| lesson(*d, 20, "u", *m)).collect(),
            today,
            goal,
        )
    }

    #[test]
    fn weekdays_start_on_saturday() {
        // 2026-10-31 (day 20757) was a Saturday.
        assert_eq!(weekday(20_757), 0);
        assert_eq!(weekday(20_756), 6);
        assert_eq!(weekday(0), 5, "1970-01-01 was a Thursday");
    }

    #[test]
    fn a_day_log_adds_and_takes_back_without_going_below_zero() {
        let mut log = DayLog::new(10);
        log.add("a", 9, 5 * MIN as i64);
        log.add("a", 10, 2 * MIN as i64);
        log.add("b", 10, MIN as i64);
        log.add("a", 10, -3 * MIN as i64);
        assert_eq!(log.lessons["a"], BTreeMap::from([(9, 4 * MIN)]));
        log.add("a", 9, -99 * MIN as i64);
        assert!(!log.lessons.contains_key("a"));
        log.add("missing", 1, -5);
        assert_eq!(log.total_ms(), MIN);
        let json = serde_json::to_string(&log).unwrap();
        assert_eq!(serde_json::from_str::<DayLog>(&json).unwrap(), log);
        let e = log.entries(|l| ("course".into(), format!("unit-{l}")));
        assert_eq!(e.len(), 1);
        assert_eq!(
            (e[0].unit.as_str(), e[0].hour, e[0].ms),
            ("unit-b", 10, MIN)
        );
    }

    #[test]
    fn streak_counts_goal_days_and_today_never_breaks_it() {
        let s = stats(&[(1, 30), (2, 31), (3, 45), (4, 10)], 4, 30);
        let k = s.streak();
        assert_eq!((k.current, k.best, k.today_met), (3, 3, false));
        let s = stats(&[(1, 30), (2, 31), (3, 45), (4, 30)], 4, 30);
        assert_eq!(s.streak().current, 4);
        assert_eq!(s.streak().milestone_today(), None);
        let s = stats(&[(1, 30), (2, 31), (3, 45)], 3, 30);
        assert_eq!(s.streak().milestone_today(), Some(3));
        assert_eq!(s.streak().next_milestone(), Some(7));
    }

    #[test]
    fn one_rest_day_a_week_keeps_the_streak() {
        // Met 1–3, missed 4, met 5–6: the rest keeps it (5 days, rest adds nothing).
        let s = stats(&[(1, 30), (2, 30), (3, 30), (5, 30), (6, 30)], 6, 30);
        assert_eq!((s.streak().current, s.streak().rests), (5, 1));
        assert!(s.streak().rest_used);
        // A second miss within the week ends it.
        let s = stats(&[(1, 30), (2, 30), (3, 30), (5, 30), (7, 30)], 7, 30);
        assert_eq!((s.streak().current, s.streak().best), (1, 4));
        // Two days in a row are not a rest.
        let s = stats(&[(1, 30), (2, 30), (5, 30)], 5, 30);
        assert_eq!(s.streak().current, 1);
        // Yesterday missed, today not over yet: still alive.
        let s = stats(&[(1, 30), (2, 30), (4, 5)], 4, 30);
        assert_eq!(s.streak().current, 2);
    }

    #[test]
    fn without_a_goal_any_study_day_counts() {
        let s = stats(&[(1, 2), (2, 1)], 2, 0);
        assert_eq!(s.streak().current, 2);
        assert_eq!(s.goal_pct(1), 100);
        let own = Streak {
            current: 9,
            best: 12,
            today_met: true,
            ..Streak::default()
        };
        assert_eq!(s.with_streak(own).streak(), own);
    }

    #[test]
    fn windows_compare_like_with_like() {
        let s = stats(&[(1, 10), (2, 20), (8, 30), (9, 30)], 14, 25);
        let (now, before) = s.span(Span::Week);
        assert_eq!(
            (
                now.from,
                now.to,
                now.minutes(),
                now.days_studied,
                now.days_met
            ),
            (8, 14, 60, 2, 2)
        );
        assert_eq!((before.from, before.to, before.minutes()), (1, 7, 30));
        assert_eq!(
            Change::of(now.total.ms(), before.total.ms()),
            Change::Up(100)
        );
        assert_eq!(Change::of(97, 100), Change::Same);
        assert_eq!(Change::of(50, 100), Change::Down(50));
        assert_eq!(Change::of(5, 0), Change::New);
        assert_eq!(Change::points(Some(80), Some(70)), Change::Up(10));
        // Of 7 days in the week, from the first study day (1): 8 and 9 met,
        // 10–13 missed, today (14) not over and not met.
        assert_eq!(s.hit_rate(&now), Some(33));
    }

    #[test]
    fn hours_units_and_weekdays_add_up() {
        let mut e = vec![
            lesson(5, 8, "a", 10),
            lesson(5, 21, "b", 30),
            lesson(6, 21, "b", 20),
        ];
        e.push(Entry::answer(6, 22, "c", "a", 2 * MIN, true));
        e.push(Entry::answer(6, 22, "c", "a", MIN, false));
        let s = TimeStats::new(e, 6, 30);
        let w = s.window(7, 0);
        assert_eq!(s.by_hour(&w)[21], 50 * MIN);
        let units = s.by_unit(&w, Some("c"));
        assert_eq!(units[0].unit, "b");
        assert_eq!(
            (units[1].total.minutes(), units[1].total.accuracy()),
            (13, Some(50))
        );
        assert_eq!(s.by_course(&w).len(), 1);
        let wd = s.by_weekday(&w);
        assert_eq!(wd[weekday(5)], 40);
    }

    #[test]
    fn insights_are_kind_and_specific() {
        let mut days: Vec<(Day, u64)> = (1..=13).map(|d| (d, 20)).collect();
        days.push((14, 90));
        let s = stats(&days, 14, 30);
        let lines = s.insights(Span::Week);
        assert!(lines.contains(&Insight::GoalMet { minutes: 90 }));
        assert!(lines.contains(&Insight::Record { minutes: 90 }));
        assert!(lines.iter().any(|l| matches!(
            l,
            Insight::More {
                span: Span::Week,
                ..
            }
        )));
        assert!(
            lines
                .iter()
                .any(|l| matches!(l, Insight::BestHour { hour: 19 | 20 }))
        );
        // Back after four days away: a welcome, never "you broke it".
        let s = stats(&[(1, 30), (2, 30), (7, 5)], 7, 30);
        let lines = s.insights(Span::Week);
        assert!(lines.contains(&Insight::Welcome));
        assert!(lines.contains(&Insight::GoalLeft { minutes: 25 }));
        assert_eq!(Insight::Welcome.target(), Some(Target::Today));
    }

    #[test]
    fn minutes_read_like_the_timer_and_never_meet_the_goal_early() {
        // 59 min 40 s against a 60-minute goal: the timer shows 59, 1 left.
        let s = TimeStats::new(
            vec![Entry {
                ms: 59 * MIN + 40_000,
                ..lesson(5, 20, "u", 0)
            }],
            5,
            60,
        );
        let today = s.day(5);
        assert!(!s.met(5));
        assert_eq!(today.minutes(), crate::whole_minutes(today.ms()));
        assert_eq!(today.minutes(), 59);
        assert!(
            s.insights(Span::Day)
                .contains(&Insight::GoalLeft { minutes: 1 })
        );
    }

    #[test]
    fn an_answer_left_open_counts_at_most_the_cap() {
        // A card left open overnight, answered in the morning.
        let e = Entry::answer(5, 7, "c", "u", 8 * 60 * MIN, true);
        assert_eq!(e.ms, ANSWER_CAP_MS);
        assert_eq!(Entry::answer(5, 7, "c", "u", 40_000, true).ms, 40_000);
        assert_eq!(answer_ms(u64::from(u32::MAX)), ANSWER_CAP_MS);
    }

    #[test]
    fn longer_days_are_compared_by_accuracy() {
        let mut e = Vec::new();
        for d in 1..=4 {
            let long = d % 2 == 0;
            e.push(lesson(d, 9, "u", if long { 40 } else { 5 }));
            for i in 0..12 {
                e.push(Entry::answer(
                    d,
                    9,
                    "c",
                    "u",
                    1_000,
                    i < if long { 11 } else { 7 },
                ));
            }
        }
        let s = TimeStats::new(e, 4, 30);
        assert_eq!(s.accuracy_by_length(&s.window(7, 0)), Some((92, 58)));
    }
}
