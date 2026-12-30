//! The study time dashboard: where his minutes went (lessons and answers),
//! the goal streak, how this span compares with the one before, a
//! calendar of goal days, the hours and weekdays he studies best, time per
//! course and unit, accuracy beside time, and warm feedback lines.
//!
//! The app builds a [`TimeStats`] from its own logs, writes every word
//! through `text` (and unit names through `title`) and opens what a tile
//! shows through `on_open`. Inside the dashboard, a day's bar or calendar
//! cell opens that day's details, and the streak and total tiles move to
//! the calendar and the day chart: nothing on it is dead.
//!
//! Charts are plain HTML and inline SVG drawn left to right with today on
//! the right, like the apps' other charts. Two series only (lesson time,
//! answer time), each with a legend; the goal is a dashed line; the
//! calendar is one hue from light to dark. Colours mix with the theme's
//! text colour, so light, dark, black and paper themes all carry them.

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use crate::time_stats::{
    Change, Day, DayTotal, Insight, Share, Span, Target, TimeStats, Window, minutes, weekday,
};

pub const TIME_DASHBOARD_CSS: &str = include_str!("time-dashboard.css");

/// Weeks in the goal calendar.
pub const CALENDAR_WEEKS: i32 = 18;

/// Every word on the dashboard, written by the app (Arabic count–noun
/// agreement and digits differ per app).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DashText {
    /// The span switch's accessible name.
    SpanName,
    Span(Span),
    /// A duration in minutes, long form ("45 دقيقة", "1 س 20 د").
    Minutes(u32),
    /// A duration, short for a chart axis or a tile ("45د").
    MinutesShort(u32),
    /// Tile: today's time.
    TodayTile,
    /// Under today's time: "of 60 min" or "goal met".
    TodayGoal {
        goal: u32,
        met: bool,
    },
    /// Tile: the goal streak.
    StreakTile,
    /// The streak's number of days.
    StreakDays(u32),
    /// Under the streak: best streak and the next milestone.
    StreakSub {
        best: u32,
        next: Option<u32>,
    },
    /// Tile: goal days of the span.
    HitTile,
    /// Under the hit rate: "4 of 7 days".
    HitSub {
        met: u32,
        of: u32,
    },
    /// Tile: total of the span.
    TotalTile(Span),
    /// Under the total: average per study day.
    PerDay(u32),
    /// Card: this span against the one before.
    CompareHead(Span),
    CompareTime,
    CompareDays,
    CompareGoalDays,
    CompareAccuracy,
    /// A count of days.
    Days(u32),
    /// The earlier window's value under this one ("كان 4 ساعات").
    Was(String),
    /// A change chip ("+20%", "نفس المستوى", "جديد").
    Change {
        change: Change,
        points: bool,
    },
    /// Card: minutes per day.
    DaysHead(Span),
    /// Card: minutes per hour of today.
    HoursToday,
    Lessons,
    Answers,
    /// The goal line's legend.
    GoalLine,
    /// Accuracy row under the day chart.
    AccuracyRow,
    /// A percentage of right answers.
    Accuracy(u32),
    /// A short date ("الأحد 7/12").
    Date(Day),
    /// A weekday's short name (Saturday-first).
    Weekday(usize),
    /// A day's bar or calendar cell, for screen readers and hover.
    DayTip {
        day: Day,
        minutes: u32,
        answers: u32,
        met: bool,
    },
    /// Card: the goal calendar.
    CalendarHead,
    /// Calendar legend ends.
    Less,
    More,
    /// Card: the hours he studies.
    HoursHead,
    /// An hour of the day on an axis ("12ص", "6م").
    Hour(u8),
    /// Card: weekdays.
    WeekdaysHead,
    /// Card: time per course.
    CoursesHead,
    /// Answers given, with their accuracy.
    Answered {
        answers: u32,
        accuracy: Option<u32>,
    },
    /// Card: feedback lines.
    InsightsHead,
    Insight(Insight),
    /// The day panel's button to close it.
    Close,
    /// Nothing studied in the span yet.
    Empty,
    /// The hint on a tappable row or tile.
    OpenHint,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// Scrolls a card into view: smoothly, unless the system asks for reduced
/// motion, when it jumps.
fn scroll_to(id: &str) {
    let _ = document::eval(&scroll_js(id));
}

pub(crate) fn scroll_js(id: &str) -> String {
    format!(
        "{{const b=matchMedia('(prefers-reduced-motion: reduce)').matches?'auto':'smooth';\
         document.getElementById('{id}')?.scrollIntoView({{behavior:b,block:'start'}})}}"
    )
}

/// The dashboard. `title` names a (course, unit) pair; an empty unit asks
/// for the course's name.
#[component]
pub fn TimeDashboard(
    stats: TimeStats,
    text: Callback<DashText, String>,
    title: Callback<(String, String), String>,
    on_open: EventHandler<Target>,
    #[props(default)] span: Option<Span>,
    #[props(default)] hide_calendar: bool,
) -> Element {
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let mut chosen = use_signal(|| span.unwrap_or_default());
    let mut picked: Signal<Option<Day>> = use_signal(|| None);
    let span = chosen();
    let t = |d: DashText| text.call(d);
    let (now, before) = stats.span(span);
    let streak = stats.streak();
    let today = stats.day(stats.today);
    let hit = stats.hit_rate(&now);
    let counted = (now.from.max(stats.first_day().unwrap_or(stats.today))..=now.to)
        .filter(|d| *d < stats.today || stats.met(*d))
        .count() as u32;
    let days_id = format!("td-days-{id}");
    let cal_id = format!("td-cal-{id}");
    let insights = stats.insights(span);
    let goal_pct = stats.goal_pct(stats.today).min(100);
    rsx! {
        div { class: "td",
            div { class: "td-span segmented", role: "radiogroup", aria_label: t(DashText::SpanName),
                for s in [Span::Day, Span::Week, Span::Month] {
                    button {
                        key: "{s:?}",
                        role: "radio",
                        "aria-checked": span == s,
                        onclick: move |_| {
                            chosen.set(s);
                            picked.set(None);
                        },
                        {t(DashText::Span(s))}
                    }
                }
            }
            div { class: "td-tiles",
                button {
                    class: "td-tile td-today",
                    title: t(DashText::OpenHint),
                    onclick: move |_| on_open.call(Target::Today),
                    span { class: "td-ring", style: "--p: {goal_pct}%", aria_hidden: "true" }
                    span { class: "td-tile-text",
                        span { class: "td-tile-label", {t(DashText::TodayTile)} }
                        strong { class: "td-tile-num", {t(DashText::MinutesShort(today.minutes()))} }
                        span { class: "td-tile-sub",
                            {t(DashText::TodayGoal { goal: stats.goal_min, met: streak.today_met })}
                        }
                    }
                }
                button {
                    class: "td-tile td-streak",
                    "data-lit": streak.today_met,
                    title: t(DashText::OpenHint),
                    onclick: {
                        let cal_id = cal_id.clone();
                        let days_id = days_id.clone();
                        move |_| scroll_to(if hide_calendar { &days_id } else { &cal_id })
                    },
                    span { class: "td-flame", aria_hidden: "true", {flame()} }
                    span { class: "td-tile-text",
                        span { class: "td-tile-label", {t(DashText::StreakTile)} }
                        strong { class: "td-tile-num", {t(DashText::StreakDays(streak.current))} }
                        span { class: "td-tile-sub",
                            {t(DashText::StreakSub { best: streak.best, next: streak.next_milestone() })}
                        }
                    }
                }
                button {
                    class: "td-tile",
                    title: t(DashText::OpenHint),
                    onclick: move |_| on_open.call(Target::Goal),
                    span { class: "td-tile-text",
                        span { class: "td-tile-label", {t(DashText::HitTile)} }
                        strong { class: "td-tile-num",
                            bdi { dir: "ltr", {hit.map_or_else(|| "—".to_string(), |p| format!("{p}%"))} }
                        }
                        span { class: "td-tile-sub", {t(DashText::HitSub { met: now.days_met, of: counted })} }
                    }
                }
                button {
                    class: "td-tile",
                    title: t(DashText::OpenHint),
                    onclick: {
                        let days_id = days_id.clone();
                        move |_| scroll_to(&days_id)
                    },
                    span { class: "td-tile-text",
                        span { class: "td-tile-label", {t(DashText::TotalTile(span))} }
                        strong { class: "td-tile-num", {t(DashText::MinutesShort(now.minutes()))} }
                        span { class: "td-tile-sub", {t(DashText::PerDay(now.minutes_per_study_day()))} }
                    }
                }
            }
            if !insights.is_empty() {
                section { class: "td-card td-insights",
                    h3 { {t(DashText::InsightsHead)} }
                    ul {
                        for (i , line) in insights.into_iter().enumerate() {
                            li { key: "{i}", "data-kind": insight_kind(&line),
                                match line.target() {
                                    Some(target) => rsx! {
                                        button {
                                            class: "td-insight",
                                            onclick: move |_| on_open.call(target.clone()),
                                            span { class: "td-dot", aria_hidden: "true" }
                                            span { {t(DashText::Insight(line.clone()))} }
                                            span { class: "td-chev", aria_hidden: "true" }
                                        }
                                    },
                                    None => rsx! {
                                        div { class: "td-insight",
                                            span { class: "td-dot", aria_hidden: "true" }
                                            span { {t(DashText::Insight(line.clone()))} }
                                        }
                                    },
                                }
                            }
                        }
                    }
                }
            }
            div { class: "td-grid",
                section { class: "td-card td-wide", id: "{days_id}",
                    if span == Span::Day {
                        HourBars { stats: stats.clone(), window: now.clone(), head: t(DashText::HoursToday), text }
                    } else {
                        DayBars { stats: stats.clone(), window: now.clone(), span, text, picked }
                    }
                    if let Some(day) = picked() {
                        DayPanel { stats: stats.clone(), day, text, title, on_open, picked }
                    }
                }
                Compare { now: now.clone(), before: before.clone(), span, stats: stats.clone(), text }
                Courses { stats: stats.clone(), window: now.clone(), text, title, on_open }
                if !hide_calendar {
                    section { class: "td-card td-wide", id: "{cal_id}",
                        Calendar { stats: stats.clone(), text, picked }
                    }
                }
                if span != Span::Day {
                    section { class: "td-card",
                        HourBars { stats: stats.clone(), window: now.clone(), head: t(DashText::HoursHead), text }
                    }
                    Weekdays { stats: stats.clone(), window: now.clone(), text }
                }
            }
            if !now.has_data() && span != Span::Day {
                p { class: "td-empty", {t(DashText::Empty)} }
            }
        }
    }
}

fn insight_kind(line: &Insight) -> &'static str {
    match line {
        Insight::GoalMet { .. } | Insight::Milestone { .. } | Insight::Record { .. } => "win",
        Insight::More { .. } | Insight::LongerDaysSharper { .. } | Insight::Welcome => "up",
        Insight::Less { .. } | Insight::GoalLeft { .. } | Insight::RestUsed => "nudge",
        _ => "note",
    }
}

fn flame() -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", width: "28", height: "28",
            path {
                d: "M12 2c1 3.5 4.5 5.5 4.5 10a4.5 4.5 0 0 1-9 0c0-2 1-3.4 2-4.5.3 1.6 1.2 2.6 2.2 3 0-3 .3-5.6.3-8.5z",
                fill: "currentColor",
            }
        }
    }
}

fn bar_pct(ms: u64, peak: u64) -> f64 {
    if peak == 0 {
        0.0
    } else {
        (ms as f64 / peak as f64 * 100.0).min(100.0)
    }
}

fn legend(text: Callback<DashText, String>, goal: bool) -> Element {
    rsx! {
        div { class: "td-legend",
            span { class: "td-key", "data-s": "lesson", {text.call(DashText::Lessons)} }
            span { class: "td-key", "data-s": "answer", {text.call(DashText::Answers)} }
            if goal {
                span { class: "td-key", "data-s": "goal", {text.call(DashText::GoalLine)} }
            }
        }
    }
}

/// Minutes per day of the span: stacked lesson and answer time, the goal as
/// a dashed line, and accuracy as a second small chart on the same days.
#[component]
fn DayBars(
    stats: TimeStats,
    window: Window,
    span: Span,
    text: Callback<DashText, String>,
    picked: Signal<Option<Day>>,
) -> Element {
    let t = |d: DashText| text.call(d);
    let goal_ms = u64::from(stats.goal_min) * 60_000;
    let peak = window
        .days
        .iter()
        .map(|(_, d)| d.ms())
        .max()
        .unwrap_or(0)
        .max(goal_ms)
        .max(60_000);
    let goal_at = bar_pct(goal_ms, peak);
    let acc: Vec<(usize, u32)> = window
        .days
        .iter()
        .enumerate()
        .filter_map(|(i, (_, d))| Some((i, d.accuracy()?)))
        .collect();
    let n = window.days.len().max(1);
    let points: String = acc
        .iter()
        .map(|(i, a)| {
            format!(
                "{:.1},{:.1}",
                (*i as f64 + 0.5) / n as f64 * 100.0,
                100.0 - f64::from(*a)
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let chosen = picked();
    rsx! {
        div { class: "td-head",
            h3 { {t(DashText::DaysHead(span))} }
            {legend(text, stats.goal_min > 0)}
        }
        div { class: "td-plot", "data-span": if span == Span::Month { "month" } else { "week" }, dir: "ltr",
            span { class: "td-axis-top", {t(DashText::MinutesShort(minutes(peak)))} }
            if stats.goal_min > 0 {
                span { class: "td-goal", style: "inset-block-end: {goal_at:.1}%", aria_hidden: "true" }
            }
            div { class: "td-bars",
                for (day , d) in window.days.iter().copied() {
                    button {
                        key: "{day}",
                        class: "td-bar",
                        "data-today": day == stats.today,
                        "aria-pressed": chosen == Some(day),
                        title: t(DashText::DayTip { day, minutes: d.minutes(), answers: d.answers, met: stats.met(day) }),
                        aria_label: t(DashText::DayTip { day, minutes: d.minutes(), answers: d.answers, met: stats.met(day) }),
                        onclick: move |_| picked.set(if chosen == Some(day) { None } else { Some(day) }),
                        span { class: "td-stack", style: "block-size: {bar_pct(d.ms(), peak):.1}%",
                            if d.answer_ms > 0 {
                                span { class: "td-seg", "data-s": "answer", style: "flex-grow: {d.answer_ms}" }
                            }
                            if d.lesson_ms > 0 {
                                span { class: "td-seg", "data-s": "lesson", style: "flex-grow: {d.lesson_ms}" }
                            }
                        }
                    }
                }
            }
        }
        div { class: "td-xlabels", dir: "ltr", "data-span": if span == Span::Month { "month" } else { "week" },
            for (i , (day , _)) in window.days.iter().enumerate() {
                span { key: "{day}",
                    if span == Span::Week || i == 0 || i + 1 == window.days.len() || weekday(*day) == 0 {
                        if span == Span::Week { {t(DashText::Weekday(weekday(*day)))} } else { {t(DashText::Date(*day))} }
                    }
                }
            }
        }
        if !acc.is_empty() {
            div { class: "td-acc",
                span { class: "td-acc-label", {t(DashText::AccuracyRow)} }
                div { class: "td-acc-plot", dir: "ltr",
                    svg {
                        class: "td-acc-line",
                        view_box: "0 0 100 100",
                        preserve_aspect_ratio: "none",
                        "aria-hidden": "true",
                        polyline { points: "{points}" }
                    }
                    for (i , a) in acc.iter().copied() {
                        span {
                            key: "{i}",
                            class: "td-acc-dot",
                            title: t(DashText::Accuracy(a)),
                            style: "inset-inline-start: {(i as f64 + 0.5) / n as f64 * 100.0:.2}%; inset-block-start: {100 - a}%",
                        }
                    }
                }
            }
        }
    }
}

/// Minutes per hour of the day over a window.
#[component]
fn HourBars(
    stats: TimeStats,
    window: Window,
    head: String,
    text: Callback<DashText, String>,
) -> Element {
    let t = |d: DashText| text.call(d);
    let hours = stats.by_hour(&window);
    let peak = hours.iter().copied().max().unwrap_or(0).max(60_000);
    rsx! {
        div { class: "td-head", h3 { {head} } }
        div { class: "td-plot td-hours", dir: "ltr",
            span { class: "td-axis-top", {t(DashText::MinutesShort(minutes(peak)))} }
            div { class: "td-bars",
                for (h , ms) in hours.iter().copied().enumerate() {
                    span {
                        key: "{h}",
                        class: "td-bar",
                        title: format!("{} · {}", t(DashText::Hour(h as u8)), t(DashText::Minutes(minutes(ms)))),
                        span { class: "td-stack", style: "block-size: {bar_pct(ms, peak):.1}%",
                            span { class: "td-seg", "data-s": "hour", style: "flex-grow: 1" }
                        }
                    }
                }
            }
        }
        div { class: "td-xlabels td-hour-labels", dir: "ltr",
            for h in [0u8, 6, 12, 18] {
                span { key: "{h}", style: "inset-inline-start: {f64::from(h) / 24.0 * 100.0:.2}%", {t(DashText::Hour(h))} }
            }
        }
    }
}

/// Average minutes per weekday.
#[component]
fn Weekdays(stats: TimeStats, window: Window, text: Callback<DashText, String>) -> Element {
    let t = |d: DashText| text.call(d);
    let days = stats.by_weekday(&window);
    let peak = days.iter().copied().max().unwrap_or(0).max(1);
    rsx! {
        section { class: "td-card",
            div { class: "td-head", h3 { {t(DashText::WeekdaysHead)} } }
            ol { class: "td-weekdays",
                for (i , m) in days.iter().copied().enumerate() {
                    li { key: "{i}", title: t(DashText::Minutes(m)),
                        span { class: "td-wd-name", {t(DashText::Weekday(i))} }
                        span { class: "td-track",
                            span { class: "td-fill", style: "inline-size: {f64::from(m) / f64::from(peak) * 100.0:.1}%" }
                        }
                        span { class: "td-wd-num", {t(DashText::MinutesShort(m))} }
                    }
                }
            }
        }
    }
}

/// This span against the one before.
#[component]
fn Compare(
    now: Window,
    before: Window,
    span: Span,
    stats: TimeStats,
    text: Callback<DashText, String>,
) -> Element {
    let t = |d: DashText| text.call(d);
    let rows = [
        (
            DashText::CompareTime,
            t(DashText::Minutes(now.minutes())),
            t(DashText::Minutes(before.minutes())),
            Change::of(now.total.ms(), before.total.ms()),
            false,
        ),
        (
            DashText::CompareDays,
            t(DashText::Days(now.days_studied)),
            t(DashText::Days(before.days_studied)),
            Change::of(u64::from(now.days_studied), u64::from(before.days_studied)),
            false,
        ),
        (
            DashText::CompareGoalDays,
            t(DashText::Days(now.days_met)),
            t(DashText::Days(before.days_met)),
            Change::of(u64::from(now.days_met), u64::from(before.days_met)),
            false,
        ),
        (
            DashText::CompareAccuracy,
            now.total
                .accuracy()
                .map_or_else(|| "—".into(), |a| t(DashText::Accuracy(a))),
            before
                .total
                .accuracy()
                .map_or_else(|| "—".into(), |a| t(DashText::Accuracy(a))),
            Change::points(now.total.accuracy(), before.total.accuracy()),
            true,
        ),
    ];
    let _ = &stats;
    rsx! {
        section { class: "td-card td-compare",
            div { class: "td-head", h3 { {t(DashText::CompareHead(span))} } }
            dl {
                for (i , (label , a , b , change , points)) in rows.into_iter().enumerate() {
                    div { key: "{i}", class: "td-cmp-row",
                        dt { {t(label)} }
                        dd {
                            strong { {a} }
                            span { class: "td-was", {t(DashText::Was(b))} }
                            span {
                                class: "td-chip",
                                "data-tone": match change {
                                    Change::Up(_) | Change::New => "up",
                                    Change::Down(_) => "down",
                                    Change::Same => "same",
                                },
                                {t(DashText::Change { change, points })}
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Time per course, each opening to its units.
#[component]
fn Courses(
    stats: TimeStats,
    window: Window,
    text: Callback<DashText, String>,
    title: Callback<(String, String), String>,
    on_open: EventHandler<Target>,
) -> Element {
    let t = |d: DashText| text.call(d);
    let courses = stats.by_course(&window);
    let mut open: Signal<Option<String>> = use_signal(|| None);
    let peak = courses.first().map_or(1, |c| c.total.ms().max(1));
    if courses.is_empty() {
        return rsx! {};
    }
    let single = courses.len() == 1;
    rsx! {
        section { class: "td-card td-courses",
            div { class: "td-head",
                h3 { {t(DashText::CoursesHead)} }
                {legend(text, false)}
            }
            ul { class: "td-rows",
                for c in courses.into_iter() {
                    li { key: "{c.course}",
                        {
                            let expanded = single || open().as_deref() == Some(c.course.as_str());
                            let course = c.course.clone();
                            if course.is_empty() {
                                // Time with no lesson: shown, but nothing to open.
                                return rsx! {
                                    div { class: "td-row",
                                        ShareRow { share: c.clone(), peak, text, name: title.call((c.course.clone(), String::new())) }
                                    }
                                };
                            }
                            rsx! {
                                button {
                                    class: "td-row",
                                    "aria-expanded": expanded,
                                    onclick: move |_| {
                                        let now = open.peek().clone();
                                        if single {
                                            on_open.call(Target::Course(course.clone()));
                                        } else {
                                            open.set(if now.as_deref() == Some(course.as_str()) { None } else { Some(course.clone()) });
                                        }
                                    },
                                    ShareRow { share: c.clone(), peak, text, name: title.call((c.course.clone(), String::new())) }
                                }
                                if expanded {
                                    ul { class: "td-units",
                                        for u in stats.by_unit(&window, Some(&c.course)).into_iter().take(12) {
                                            li { key: "{u.unit}",
                                                button {
                                                    class: "td-row td-unit",
                                                    title: t(DashText::OpenHint),
                                                    onclick: {
                                                        let target = Target::Unit { course: u.course.clone(), unit: u.unit.clone() };
                                                        move |_| on_open.call(target.clone())
                                                    },
                                                    ShareRow {
                                                        share: u.clone(),
                                                        peak: c.total.ms().max(1),
                                                        text,
                                                        name: title.call((u.course.clone(), u.unit.clone())),
                                                    }
                                                    span { class: "td-chev", aria_hidden: "true" }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ShareRow(share: Share, peak: u64, text: Callback<DashText, String>, name: String) -> Element {
    let d: DayTotal = share.total;
    let width = bar_pct(d.ms(), peak);
    rsx! {
        span { class: "td-row-main",
            span { class: "td-row-top",
                span { class: "td-row-name", bdi { {name} } }
                span { class: "td-row-num", {text.call(DashText::Minutes(d.minutes()))} }
            }
            span { class: "td-hbar", style: "inline-size: {width.max(2.0):.1}%",
                if d.lesson_ms > 0 {
                    span { class: "td-seg", "data-s": "lesson", style: "flex-grow: {d.lesson_ms}" }
                }
                if d.answer_ms > 0 {
                    span { class: "td-seg", "data-s": "answer", style: "flex-grow: {d.answer_ms}" }
                }
            }
            if d.answers > 0 {
                span { class: "td-row-sub", {text.call(DashText::Answered { answers: d.answers, accuracy: d.accuracy() })} }
            }
        }
    }
}

/// The goal calendar: one cell per day for the last weeks, darker the
/// nearer the goal, a ring on goal days.
#[component]
fn Calendar(
    stats: TimeStats,
    text: Callback<DashText, String>,
    picked: Signal<Option<Day>>,
) -> Element {
    let t = |d: DashText| text.call(d);
    // Columns are Saturday-first weeks; the last column holds today.
    let last_week_start = stats.today - weekday(stats.today) as Day;
    let start = last_week_start - (CALENDAR_WEEKS - 1) * 7;
    let chosen = picked();
    rsx! {
        div { class: "td-head",
            h3 { {t(DashText::CalendarHead)} }
            div { class: "td-legend td-scale",
                span { {t(DashText::Less)} }
                for l in 0..5 {
                    span { key: "{l}", class: "td-cell", "data-l": "{l}", aria_hidden: "true" }
                }
                span { {t(DashText::More)} }
            }
        }
        div { class: "td-cal", dir: "ltr",
            div { class: "td-cal-days",
                for wd in [0usize, 2, 4, 6] {
                    span { key: "{wd}", style: "grid-row: {wd + 1}", {t(DashText::Weekday(wd))} }
                }
            }
            div { class: "td-cal-grid", style: "--weeks: {CALENDAR_WEEKS}",
                for day in start..=stats.today {
                    {
                        let d = stats.day(day);
                        let pct = stats.goal_pct(day);
                        let level = match pct {
                            0 => 0,
                            1..=49 => 1,
                            50..=99 => 2,
                            100..=149 => 3,
                            _ => 4,
                        };
                        let level = if pct == 0 && d.studied() { 1 } else { level };
                        let tip = t(DashText::DayTip { day, minutes: d.minutes(), answers: d.answers, met: stats.met(day) });
                        rsx! {
                            button {
                                key: "{day}",
                                class: "td-cell",
                                "data-l": "{level}",
                                "data-met": stats.met(day),
                                "data-today": day == stats.today,
                                "aria-pressed": chosen == Some(day),
                                style: "grid-row: {weekday(day) + 1}; grid-column: {(day - start) / 7 + 1}",
                                title: "{tip}",
                                aria_label: "{tip}",
                                onclick: move |_| picked.set(if chosen == Some(day) { None } else { Some(day) }),
                            }
                        }
                    }
                }
            }
        }
    }
}

/// One day's details: time, lessons and answers, accuracy, and the units
/// it went to (each opens).
#[component]
fn DayPanel(
    stats: TimeStats,
    day: Day,
    text: Callback<DashText, String>,
    title: Callback<(String, String), String>,
    on_open: EventHandler<Target>,
    picked: Signal<Option<Day>>,
) -> Element {
    let t = |d: DashText| text.call(d);
    let total = stats.day(day);
    let w = Window {
        from: day,
        to: day,
        ..Window::default()
    };
    let units = stats.by_unit(&w, None);
    let peak = units.first().map_or(1, |u| u.total.ms().max(1));
    rsx! {
        div { class: "td-daypanel", role: "region", aria_label: t(DashText::Date(day)),
            div { class: "td-head",
                h4 { {t(DashText::Date(day))} }
                button { class: "td-close", aria_label: t(DashText::Close), onclick: move |_| picked.set(None), "×" }
            }
            p { class: "td-day-sum",
                strong { {t(DashText::Minutes(total.minutes()))} }
                span { class: "td-key", "data-s": "lesson", {t(DashText::Lessons)} " " {t(DashText::MinutesShort(minutes(total.lesson_ms)))} }
                span { class: "td-key", "data-s": "answer", {t(DashText::Answers)} " " {t(DashText::MinutesShort(minutes(total.answer_ms)))} }
                if total.answers > 0 {
                    span { {t(DashText::Answered { answers: total.answers, accuracy: total.accuracy() })} }
                }
            }
            if !units.is_empty() {
                ul { class: "td-units",
                    for u in units.into_iter().take(8) {
                        li { key: "{u.course}/{u.unit}",
                            if u.course.is_empty() {
                                // Time with no lesson: shown, but nothing to open.
                                div { class: "td-row td-unit",
                                    ShareRow { share: u.clone(), peak, text, name: title.call((u.course.clone(), u.unit.clone())) }
                                }
                            } else {
                                button {
                                    class: "td-row td-unit",
                                    title: t(DashText::OpenHint),
                                    onclick: {
                                        let target = if u.unit.is_empty() {
                                            Target::Course(u.course.clone())
                                        } else {
                                            Target::Unit { course: u.course.clone(), unit: u.unit.clone() }
                                        };
                                        move |_| on_open.call(target.clone())
                                    },
                                    ShareRow { share: u.clone(), peak, text, name: title.call((u.course.clone(), u.unit.clone())) }
                                    span { class: "td-chev", aria_hidden: "true" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
