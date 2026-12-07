use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

pub const STUDY_TIMER_CSS: &str = include_str!("study-timer.css");

/// The activity clock the timer runs in the page (see the script's header).
pub const STUDY_TIMER_JS: &str = include_str!("../assets/study-timer.js");

/// One device's study time on one study day. Apps keep one per device as a
/// synced setting (a key per device, so two devices never overwrite each
/// other) and sum today's with [`today_ms`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DayTime {
    /// The app's own study-day number (its clock decides when a day starts).
    pub day: i32,
    pub ms: u64,
}

impl DayTime {
    /// Adds `delta_ms` (negative when the clock takes back idle time) on
    /// `today`; a record from an earlier day starts again from zero.
    pub fn add(self, today: i32, delta_ms: i64) -> DayTime {
        let base = if self.day == today { self.ms } else { 0 };
        DayTime {
            day: today,
            ms: base.saturating_add_signed(delta_ms),
        }
    }

    /// This record's time on `today`, zero if it is from another day.
    pub fn on(self, today: i32) -> u64 {
        if self.day == today { self.ms } else { 0 }
    }
}

/// Every device's time on `today`.
pub fn today_ms(records: impl IntoIterator<Item = DayTime>, today: i32) -> u64 {
    records.into_iter().map(|r| r.on(today)).sum()
}

/// Whole minutes in `ms` (a started minute does not count yet).
pub fn whole_minutes(ms: u64) -> u32 {
    u32::try_from(ms / 60_000).unwrap_or(u32::MAX)
}

/// Minutes still to go to a daily goal, `None` when there is no goal.
pub fn minutes_left(spent_ms: u64, goal_min: u32) -> Option<u32> {
    (goal_min > 0).then(|| goal_min.saturating_sub(whole_minutes(spent_ms)))
}

/// A stopwatch reading that grows a field as it needs one: seconds alone
/// ("07"), then minutes ("12:07"), then hours ("1:12:07").
pub fn clock_text(ms: u64) -> String {
    let s = ms / 1000;
    let (h, m, sec) = (s / 3600, s / 60 % 60, s % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else if m > 0 {
        format!("{m:02}:{sec:02}")
    } else {
        format!("{sec:02}")
    }
}

/// How far today is toward the goal, from 0 to 1 (0 without a goal).
pub fn goal_share(spent_ms: u64, goal_min: u32) -> f64 {
    if goal_min == 0 {
        return 0.0;
    }
    (spent_ms as f64 / (f64::from(goal_min) * 60_000.0)).clamp(0.0, 1.0)
}

/// The words the timer shows, translated by the app (Arabic count–noun
/// agreement differs per app, so the app writes every line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimerText {
    /// The pill's number: minutes studied today, short ("25 د").
    Spent(u32),
    /// The pill's quiet second part: minutes left ("فاضل 35").
    Left(u32),
    /// The pill once the goal is met.
    Done,
    /// Card capsule: minutes in this lesson since it opened.
    Sitting(u32),
    /// Minutes studied today (the timer's accessible summary).
    Today(u32),
    /// Card: the caption under the live clock of today's time.
    Clock,
    /// Card capsule: the daily goal.
    Goal(u32),
    /// Card capsule: minutes left to the goal.
    LeftLong(u32),
    /// Card capsule: the goal is met.
    DoneLong,
    /// Card note: the timer pauses by itself.
    Paused,
    /// Button: hide the numbers.
    Hide,
    /// Button: show the numbers again.
    Show,
    /// The timer's accessible name.
    Name,
}

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

/// A quiet study timer for a lesson's bar: a thin ring filling toward the
/// daily goal, the minutes studied today and, on wider screens, the minutes
/// left. Minutes only, so nothing ticks while he reads. A press opens a
/// small card: today's time as a live stopwatch (seconds, growing to
/// minutes and hours), coloured capsules for this lesson, the goal and what
/// is left, and a button that hides the numbers; hidden, only a small clock stays to bring them back. The card is
/// a native popover (top layer: outside press and Escape close it, and no
/// bar clips it). In a narrow bar the minutes sit inside the ring and the
/// words move to the card; in focus mode (`FOCUS_CSS`) the ring is alone.
///
/// The app marks its lesson bar `container: study-bar / inline-size`, so
/// the pill picks its shape from the room the bar really has (a sidebar or
/// a larger text size included).
///
/// The app owns the numbers and the choice: `today_ms` is everything
/// already counted today (its own study time plus what this timer reported
/// through `on_active`), `goal_min` its existing daily goal (0 for none),
/// `hidden` its synced choice. The page script counts only active,
/// visible, focused time and pauses when the app is in the background or
/// idle; each report goes to `on_active` (negative when idle time is taken
/// back).
#[component]
pub fn StudyTimer(
    today_ms: u64,
    goal_min: u32,
    hidden: bool,
    text: Callback<TimerText, String>,
    on_hidden: EventHandler<bool>,
    on_active: EventHandler<i64>,
) -> Element {
    let id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let mut sitting = use_signal(|| 0u64);
    use_future(move || async move {
        let mut eval = document::eval(&STUDY_TIMER_JS.replace("__ID__", &id.to_string()));
        while let Ok(delta) = eval.recv::<f64>().await {
            let delta = delta as i64;
            let now = *sitting.peek();
            sitting.set(now.saturating_add_signed(delta));
            on_active.call(delta);
        }
    });

    let spent = whole_minutes(today_ms);
    let left = minutes_left(today_ms, goal_min);
    let done = left == Some(0);
    let share = goal_share(today_ms, goal_min);
    // The ring: r = 9, so its length is 2πr.
    let length = 2.0 * std::f64::consts::PI * 9.0;
    let dash = format!("{:.2} {:.2}", length * share, length);
    let name = text.call(TimerText::Name);
    let summary = match left {
        Some(0) => format!(
            "{} · {}",
            text.call(TimerText::Today(spent)),
            text.call(TimerText::DoneLong)
        ),
        Some(l) => format!(
            "{} · {}",
            text.call(TimerText::Today(spent)),
            text.call(TimerText::LeftLong(l))
        ),
        None => text.call(TimerText::Today(spent)),
    };
    let label = if hidden {
        name.clone()
    } else {
        format!("{name}: {summary}")
    };

    rsx! {
        div {
            class: "study-timer",
            "data-study-timer": "{id}",
            "data-hidden": if hidden { "true" },
            "data-done": if done { "true" },
            button {
                class: "study-timer-pill",
                r#type: "button",
                aria_label: "{label}",
                title: "{label}",
                "popovertarget": "study-timer-card-{id}",
                if hidden {
                    svg {
                        class: "study-timer-clock",
                        view_box: "0 0 24 24",
                        width: "18",
                        height: "18",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "1.8",
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        "aria-hidden": "true",
                        circle { cx: "12", cy: "12", r: "8.5" }
                        path { d: "M12 7.5V12l3 2" }
                    }
                } else {
                    span { class: "study-timer-dial",
                        svg {
                            class: "study-timer-ring",
                            view_box: "0 0 24 24",
                            width: "22",
                            height: "22",
                            "aria-hidden": "true",
                            circle { class: "study-timer-track", cx: "12", cy: "12", r: "9" }
                            if goal_min > 0 {
                                circle {
                                    class: "study-timer-fill",
                                    cx: "12",
                                    cy: "12",
                                    r: "9",
                                    stroke_dasharray: "{dash}",
                                }
                            }
                            if done {
                                path { class: "study-timer-check", d: "m8.5 12.2 2.3 2.3 4.7-4.9" }
                            } else {
                                path { class: "study-timer-hand", d: "M12 8v4l2.4 1.6" }
                            }
                        }
                        if !done {
                            span { class: "study-timer-num", "aria-hidden": "true", "{spent}" }
                        }
                    }
                    span { class: "study-timer-text",
                        span { class: "study-timer-spent", {text.call(TimerText::Spent(spent))} }
                        match left {
                            Some(0) => rsx! {
                                span { class: "study-timer-left", {text.call(TimerText::Done)} }
                            },
                            Some(l) => rsx! {
                                span { class: "study-timer-left", {text.call(TimerText::Left(l))} }
                            },
                            None => rsx! {},
                        }
                    }
                }
            }
            div {
                id: "study-timer-card-{id}",
                class: "study-timer-card",
                "popover": "auto",
                role: "dialog",
                aria_label: "{name}",
                div { class: "study-timer-watch",
                    // The page script keeps this reading live while the card
                    // is open (today_ms plus what it has not reported yet).
                    span {
                        class: "study-timer-watch-num",
                        dir: "ltr",
                        "data-base-ms": "{today_ms}",
                        {clock_text(today_ms)}
                    }
                    span { class: "study-timer-watch-label", {text.call(TimerText::Clock)} }
                }
                ul { class: "study-timer-rows",
                    li { class: "study-timer-chip", "data-tone": "lesson",
                        {text.call(TimerText::Sitting(whole_minutes(sitting())))}
                    }
                    if goal_min > 0 {
                        li { class: "study-timer-chip", "data-tone": "goal",
                            {text.call(TimerText::Goal(goal_min))}
                        }
                        li {
                            class: "study-timer-chip",
                            "data-tone": if done { "done" } else { "left" },
                            if done {
                                {text.call(TimerText::DoneLong)}
                            } else {
                                {text.call(TimerText::LeftLong(left.unwrap_or(0)))}
                            }
                        }
                    }
                }
                if goal_min > 0 {
                    div { class: "study-timer-bar", "aria-hidden": "true",
                        span { style: "inline-size: {share * 100.0:.1}%" }
                    }
                }
                p { class: "study-timer-note", {text.call(TimerText::Paused)} }
                button {
                    class: "study-timer-hide",
                    r#type: "button",
                    "popovertarget": "study-timer-card-{id}",
                    "popovertargetaction": "hide",
                    onclick: move |_| on_hidden.call(!hidden),
                    {text.call(if hidden { TimerText::Show } else { TimerText::Hide })}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_record_adds_on_its_day_and_restarts_on_the_next() {
        let r = DayTime::default().add(10, 90_000);
        assert_eq!(
            r,
            DayTime {
                day: 10,
                ms: 90_000
            }
        );
        assert_eq!(r.add(10, -30_000).ms, 60_000, "idle time taken back");
        assert_eq!(r.add(10, -1_000_000).ms, 0, "never below zero");
        assert_eq!(
            r.add(11, 5_000),
            DayTime { day: 11, ms: 5_000 },
            "a new day starts at zero"
        );
        assert_eq!(r.on(11), 0);
    }

    #[test]
    fn today_sums_every_device_on_today_only() {
        let records = [
            DayTime {
                day: 10,
                ms: 60_000,
            },
            DayTime {
                day: 10,
                ms: 30_000,
            },
            DayTime {
                day: 9,
                ms: 999_000,
            },
        ];
        assert_eq!(today_ms(records, 10), 90_000);
    }

    #[test]
    fn the_clock_grows_a_field_when_it_needs_one() {
        assert_eq!(clock_text(0), "00");
        assert_eq!(clock_text(7_900), "07");
        assert_eq!(clock_text(59_999), "59");
        assert_eq!(clock_text(60_000), "01:00");
        assert_eq!(clock_text(12 * 60_000 + 7_000), "12:07");
        assert_eq!(clock_text(3_600_000 - 1), "59:59");
        assert_eq!(clock_text(3_600_000), "1:00:00");
        assert_eq!(clock_text(10 * 3_600_000 + 5 * 60_000 + 9_000), "10:05:09");
    }

    #[test]
    fn minutes_and_goal_share() {
        assert_eq!(whole_minutes(59_999), 0);
        assert_eq!(whole_minutes(120_000), 2);
        assert_eq!(minutes_left(25 * 60_000, 60), Some(35));
        assert_eq!(minutes_left(90 * 60_000, 60), Some(0));
        assert_eq!(minutes_left(5, 0), None);
        assert_eq!(goal_share(30 * 60_000, 60), 0.5);
        assert_eq!(goal_share(90 * 60_000, 60), 1.0);
        assert_eq!(goal_share(30 * 60_000, 0), 0.0);
    }

    fn words(t: TimerText) -> String {
        match t {
            TimerText::Spent(m) => format!("{m}m"),
            TimerText::Left(m) => format!("{m} left"),
            TimerText::Done => "done".into(),
            TimerText::Sitting(m) => format!("this lesson {m}"),
            TimerText::Today(m) => format!("today {m}"),
            TimerText::Clock => "studied today".into(),
            TimerText::Goal(m) => format!("goal {m}"),
            TimerText::LeftLong(m) => format!("{m} minutes left"),
            TimerText::DoneLong => "goal met".into(),
            TimerText::Paused => "pauses".into(),
            TimerText::Hide => "hide".into(),
            TimerText::Show => "show".into(),
            TimerText::Name => "study timer".into(),
        }
    }

    #[component]
    fn Host(today_ms: u64, goal_min: u32, hidden: bool) -> Element {
        rsx! {
            StudyTimer { today_ms, goal_min, hidden, text: words, on_hidden: |_| {}, on_active: |_| {} }
        }
    }

    fn render(today_ms: u64, goal_min: u32, hidden: bool) -> String {
        let mut dom = VirtualDom::new_with_props(
            Host,
            HostProps {
                today_ms,
                goal_min,
                hidden,
            },
        );
        dom.rebuild_in_place();
        dioxus::ssr::render(&dom)
    }

    #[test]
    fn the_pill_shows_today_and_what_is_left() {
        let html = render(25 * 60_000 + 30_000, 60, false);
        assert!(html.contains("25m") && html.contains("35 left"), "{html}");
        assert!(
            html.contains("study timer: today 25 · 35 minutes left"),
            "{html}"
        );
        assert!(html.contains("study-timer-fill"), "{html}");
        assert!(!html.contains("data-hidden"), "{html}");
        // The card: a live stopwatch of today and coloured capsules.
        assert!(
            html.contains("data-base-ms=\"1530000\"") && html.contains(">25:30<"),
            "{html}"
        );
        assert!(html.contains(">studied today<"), "{html}");
        for tone in ["lesson", "goal", "left"] {
            assert!(
                html.contains(&format!("data-tone=\"{tone}\"")),
                "{tone}: {html}"
            );
        }
        // A native popover card, opened by the pill and closed by Hide.
        assert!(
            html.contains("popover=\"auto\"") && html.contains("popovertarget=\"study-timer-card-"),
            "{html}"
        );
        assert!(
            html.contains("popovertargetaction=\"hide\"") && html.contains(">hide<"),
            "{html}"
        );
    }

    #[test]
    fn a_met_goal_shows_a_check_and_no_goal_shows_no_fill() {
        let html = render(61 * 60_000, 60, false);
        assert!(
            html.contains("data-done=\"true\"") && html.contains("study-timer-check"),
            "{html}"
        );
        assert!(html.contains(">done<"), "{html}");
        assert!(html.contains("data-tone=\"done\""), "{html}");
        let html = render(61 * 60_000, 0, false);
        assert!(
            !html.contains("study-timer-fill") && !html.contains("left"),
            "{html}"
        );
    }

    #[test]
    fn hidden_keeps_only_the_clock() {
        let html = render(25 * 60_000, 60, true);
        assert!(
            html.contains("data-hidden=\"true\"") && html.contains("study-timer-clock"),
            "{html}"
        );
        let pill = &html[..html.find("class=\"study-timer-card\"").unwrap()];
        assert!(
            !pill.contains("25m") && !pill.contains("today 25"),
            "{pill}"
        );
        // The card still has the numbers and offers to show them again.
        assert!(
            html.contains(">25:00<") && html.contains(">show<"),
            "{html}"
        );
    }

    #[test]
    fn the_script_pauses_when_hidden_unfocused_or_idle() {
        for needle in [
            "visibilitychange",
            "blur",
            "IDLE",
            "GRACE",
            "dioxus.send",
            "__ID__",
            "removeEventListener",
            "data-base-ms",
            ":popover-open",
        ] {
            assert!(STUDY_TIMER_JS.contains(needle), "script lacks {needle}");
        }
    }
}
