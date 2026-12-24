//! Shared review-history preparation. Consumers decide which events qualify,
//! their order, and how their local clock maps each event to a study day.
//! [`same_as`] links duplicate items so they share one schedule.

pub mod same_as;

/// A minimum of 400 training examples is required to fit personal weights.
pub const MIN_REVIEWS_TO_OPTIMIZE: usize = 400;

/// Produce one training history for each review on a later study day.
/// Same-day reviews stay in the history as short-term steps. They never
/// become the final observation of a training example.
pub fn training_prefixes<R: Clone>(
    ordered_reviews: impl IntoIterator<Item = (i64, u32)>,
    mut make_review: impl FnMut(u32, u32) -> R,
) -> impl Iterator<Item = Vec<R>> {
    let mut previous = None;
    let mut reviews = Vec::new();
    let mut ends = Vec::new();
    for (day, rating) in ordered_reviews {
        let gap = previous.map_or(0, |previous| {
            u32::try_from(day.saturating_sub(previous).max(0)).unwrap_or(u32::MAX)
        });
        reviews.push(make_review(rating, gap));
        if gap > 0 {
            ends.push(reviews.len());
        }
        previous = Some(day);
    }
    ends.into_iter().map(move |end| reviews[..end].to_vec())
}

/// The amount of time to the next review, measured either from the
/// answer itself or in the app's local study calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReviewDelay {
    Millis(i64),
    StudyDays(i64),
}

/// Match the established FSRS due-date rounding. Short intervals have a
/// ten-minute minimum. The app supplies the actual start of a study day.
pub fn review_delay(interval_days: f32) -> ReviewDelay {
    const DAY_MS: i64 = 86_400_000;
    const MIN_SHORT_INTERVAL_MS: i64 = 10 * 60_000;
    if interval_days < 1.0 {
        ReviewDelay::Millis(((interval_days * DAY_MS as f32) as i64).max(MIN_SHORT_INTERVAL_MS))
    } else {
        ReviewDelay::StudyDays(interval_days.round() as i64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_delay_preserves_short_intervals_and_study_day_rounding() {
        assert_eq!(review_delay(0.0), ReviewDelay::Millis(600_000));
        assert_eq!(review_delay(0.25), ReviewDelay::Millis(21_600_000));
        assert_eq!(review_delay(1.0), ReviewDelay::StudyDays(1));
        assert_eq!(review_delay(1.49), ReviewDelay::StudyDays(1));
        assert_eq!(review_delay(1.5), ReviewDelay::StudyDays(2));
        assert_eq!(review_delay(3650.0), ReviewDelay::StudyDays(3650));
    }

    #[test]
    fn historical_replay_preserves_short_term_steps_and_training_prefixes() {
        let history = [(100, 1), (100, 3), (102, 4), (101, 2), (103, 3)];
        let generated: Vec<_> = training_prefixes(history, |rating, gap| (rating, gap)).collect();
        assert_eq!(
            generated,
            [
                vec![(1, 0), (3, 0), (4, 2)],
                vec![(1, 0), (3, 0), (4, 2), (2, 0), (3, 2)],
            ]
        );
        assert_eq!(
            training_prefixes([], |rating, gap| (rating, gap)).count(),
            0
        );
        assert_eq!(
            training_prefixes([(100, 1), (100, 3)], |rating, gap| (rating, gap)).count(),
            0
        );
    }
}
