//! Simplified SM-2 spaced repetition scheduling for children's IPA phoneme review.
//!
//! Threshold rationale for ages 4–10:
//! - Passing begins at 60/100 so young learners stay encouraged while scores below 60 trigger a next-day review.
//! - The 3-day second interval and 60-day maximum interval match how quickly young children forget motor pronunciation skills without regular reinforcement.
//! - Clamping ease within [1.3, 2.8] and leaving ease unchanged on lapses prevents a single microphone glitch or background noise from trapping a sound in overly frequent reviews.

use serde::Serialize;

/// Default SM-2 ease factor for a newly introduced phoneme.
pub const DEFAULT_EASE: f32 = 2.5;
/// Lower bound for the SM-2 ease factor.
pub const MIN_EASE: f32 = 1.3;
/// Upper bound for the SM-2 ease factor.
pub const MAX_EASE: f32 = 2.8;
/// Maximum interval between reviews (in days) for young learners.
pub const MAX_INTERVAL_DAYS: u32 = 60;
/// Maximum valid pronunciation score before clamping.
pub const MAX_SCORE: u8 = 100;

/// Calendar day represented as the number of days since a caller-chosen epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Day(pub u32);

impl Day {
    /// Return a new [`Day`] shifted forward by `days`, saturating at [`u32::MAX`].
    pub fn add_days(self, days: u32) -> Self {
        Self(self.0.saturating_add(days))
    }
}

/// Spaced repetition state for a single phoneme practiced by a child.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct ReviewState {
    pub repetitions: u32,
    pub interval_days: u32,
    pub ease: f32,
    pub due: Day,
    pub last_score: Option<u8>,
}

impl ReviewState {
    /// Initialize a fresh review state due immediately on `today` with default ease (`2.5`).
    pub fn new(today: Day) -> Self {
        Self {
            repetitions: 0,
            interval_days: 0,
            ease: DEFAULT_EASE,
            due: today,
            last_score: None,
        }
    }
}

fn score_to_quality(score: u8) -> u8 {
    match score {
        0..=39 => 1,
        40..=59 => 2,
        60..=69 => 3,
        70..=84 => 4,
        _ => 5,
    }
}

fn sanitize_ease(ease: f32) -> f32 {
    if ease.is_finite() {
        ease.clamp(MIN_EASE, MAX_EASE)
    } else {
        DEFAULT_EASE
    }
}

/// Compute the next [`ReviewState`] using a simplified SM-2 algorithm given a `0..=100` score
/// (scores above `100` are clamped to `100`) recorded on `today`.
pub fn review(state: &ReviewState, score: u8, today: Day) -> ReviewState {
    let clamped_score = score.min(MAX_SCORE);
    let quality = score_to_quality(clamped_score);
    let base_ease = sanitize_ease(state.ease);

    let (repetitions, interval_days, ease) = if quality < 3 {
        (0, 1, base_ease)
    } else {
        let interval_days = match state.repetitions {
            0 => 1,
            1 => 3,
            _ => (((state.interval_days as f32) * base_ease).round() as u32)
                .clamp(1, MAX_INTERVAL_DAYS),
        };
        let d = f32::from(5 - quality);
        let updated_ease = (base_ease + (0.1 - d * (0.08 + d * 0.02))).clamp(MIN_EASE, MAX_EASE);
        (
            state.repetitions.saturating_add(1),
            interval_days,
            updated_ease,
        )
    };

    ReviewState {
        repetitions,
        interval_days,
        ease,
        due: today.add_days(interval_days),
        last_score: Some(clamped_score),
    }
}

/// Return up to `limit` phoneme symbols that are due on or before `today`, ordered by most
/// overdue first, then lowest `last_score` first, and finally alphabetically by symbol.
pub fn due_today<'a>(
    states: impl IntoIterator<Item = (&'a str, &'a ReviewState)>,
    today: Day,
    limit: usize,
) -> Vec<&'a str> {
    let mut due_items: Vec<(&'a str, &'a ReviewState)> = states
        .into_iter()
        .filter(|(_, state)| state.due <= today)
        .collect();

    due_items.sort_by(|(sym_a, state_a), (sym_b, state_b)| {
        (state_a.due, state_a.last_score, *sym_a).cmp(&(state_b.due, state_b.last_score, *sym_b))
    });

    due_items.truncate(limit);
    due_items.into_iter().map(|(symbol, _)| symbol).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_state_starts_due_today_with_default_ease() {
        let state = ReviewState::new(Day(10));
        assert_eq!(state.repetitions, 0);
        assert_eq!(state.interval_days, 0);
        assert!((state.ease - DEFAULT_EASE).abs() < 1e-6);
        assert_eq!(state.due, Day(10));
        assert_eq!(state.last_score, None);
    }

    #[test]
    fn low_score_resets_and_schedules_tomorrow() {
        let s0 = ReviewState::new(Day(1));
        let after_very_low = review(&s0, 20, Day(1));
        assert_eq!(after_very_low.repetitions, 0);
        assert_eq!(after_very_low.interval_days, 1);
        assert_eq!(after_very_low.due, Day(2));
        assert_eq!(after_very_low.last_score, Some(20));

        // Build a streak then fail with score 59 (quality 2).
        let s1 = review(&s0, 85, Day(1));
        let s2 = review(&s1, 85, s1.due);
        assert_eq!(s2.repetitions, 2);
        assert_eq!(s2.interval_days, 3);

        let reset = review(&s2, 59, s2.due);
        assert_eq!(reset.repetitions, 0);
        assert_eq!(reset.interval_days, 1);
        assert_eq!(reset.due, s2.due.add_days(1));
        assert_eq!(reset.last_score, Some(59));
        assert!((reset.ease - s2.ease).abs() < 1e-6);
    }

    #[test]
    fn streak_of_85_produces_intervals_1_3_8() {
        let s0 = ReviewState::new(Day(0));
        let s1 = review(&s0, 85, Day(0));
        assert_eq!(s1.repetitions, 1);
        assert_eq!(s1.interval_days, 1);
        assert_eq!(s1.due, Day(1));
        assert!((s1.ease - 2.6).abs() < 1e-5);

        let s2 = review(&s1, 85, Day(1));
        assert_eq!(s2.repetitions, 2);
        assert_eq!(s2.interval_days, 3);
        assert_eq!(s2.due, Day(4));
        assert!((s2.ease - 2.7).abs() < 1e-5);

        let s3 = review(&s2, 85, Day(4));
        assert_eq!(s3.repetitions, 3);
        assert_eq!(s3.interval_days, 8);
        assert_eq!(s3.due, Day(12));
        assert!((s3.ease - 2.8).abs() < 1e-5);
    }

    #[test]
    fn quality_threshold_boundaries() {
        let base = ReviewState {
            repetitions: 1,
            interval_days: 1,
            ease: 2.5,
            due: Day(5),
            last_score: Some(75),
        };

        assert_eq!(review(&base, 39, Day(5)).repetitions, 0);
        assert_eq!(review(&base, 40, Day(5)).repetitions, 0);
        assert_eq!(review(&base, 59, Day(5)).repetitions, 0);

        let q3_low = review(&base, 60, Day(5));
        let q3_high = review(&base, 69, Day(5));
        assert_eq!(q3_low.repetitions, 2);
        assert_eq!(q3_low.interval_days, 3);
        assert!((q3_low.ease - 2.36).abs() < 1e-5);
        assert!((q3_high.ease - 2.36).abs() < 1e-5);

        let q4_low = review(&base, 70, Day(5));
        let q4_high = review(&base, 84, Day(5));
        assert!((q4_low.ease - 2.5).abs() < 1e-5);
        assert!((q4_high.ease - 2.5).abs() < 1e-5);

        let q5 = review(&base, 85, Day(5));
        assert!((q5.ease - 2.6).abs() < 1e-5);
    }

    #[test]
    fn ease_stays_clamped_within_bounds() {
        let mut high = ReviewState::new(Day(0));
        for _ in 0..20 {
            let next_day = high.due;
            high = review(&high, 100, next_day);
            assert!(high.ease <= MAX_EASE);
            assert!(high.ease >= MIN_EASE);
        }
        assert!((high.ease - MAX_EASE).abs() < 1e-6);

        let mut low = ReviewState::new(Day(0));
        for _ in 0..20 {
            let next_day = low.due;
            low = review(&low, 60, next_day);
            assert!(low.ease >= MIN_EASE);
            assert!(low.ease <= MAX_EASE);
        }
        assert!((low.ease - MIN_EASE).abs() < 1e-6);

        let corrupted = ReviewState {
            repetitions: 2,
            interval_days: 5,
            ease: f32::NAN,
            due: Day(1),
            last_score: None,
        };
        let recovered = review(&corrupted, 75, Day(1));
        assert!((recovered.ease - DEFAULT_EASE).abs() < 1e-6);
    }

    #[test]
    fn interval_is_capped_at_60_days() {
        let mut state = ReviewState::new(Day(0));
        for _ in 0..10 {
            let next_day = state.due;
            state = review(&state, 95, next_day);
            assert!(state.interval_days <= MAX_INTERVAL_DAYS);
        }
        assert_eq!(state.interval_days, MAX_INTERVAL_DAYS);
    }

    #[test]
    fn score_above_100_is_clamped_to_100() {
        let initial = ReviewState::new(Day(3));
        let clamped = review(&initial, 150, Day(3));
        let exact = review(&initial, 100, Day(3));

        assert_eq!(clamped, exact);
        assert_eq!(clamped.last_score, Some(100));
    }

    #[test]
    fn due_today_orders_by_overdue_then_lowest_score_and_respects_limit() {
        let today = Day(10);
        let states = [
            (
                "future",
                ReviewState {
                    repetitions: 1,
                    interval_days: 2,
                    ease: 2.5,
                    due: Day(11),
                    last_score: Some(20),
                },
            ),
            (
                "due_today_high",
                ReviewState {
                    repetitions: 1,
                    interval_days: 1,
                    ease: 2.5,
                    due: Day(10),
                    last_score: Some(90),
                },
            ),
            (
                "due_today_low",
                ReviewState {
                    repetitions: 1,
                    interval_days: 1,
                    ease: 2.5,
                    due: Day(10),
                    last_score: Some(50),
                },
            ),
            (
                "due_today_new",
                ReviewState {
                    repetitions: 0,
                    interval_days: 0,
                    ease: 2.5,
                    due: Day(10),
                    last_score: None,
                },
            ),
            (
                "overdue_2_days_80",
                ReviewState {
                    repetitions: 2,
                    interval_days: 3,
                    ease: 2.6,
                    due: Day(8),
                    last_score: Some(80),
                },
            ),
            (
                "overdue_2_days_40",
                ReviewState {
                    repetitions: 0,
                    interval_days: 1,
                    ease: 2.5,
                    due: Day(8),
                    last_score: Some(40),
                },
            ),
        ];

        let refs = states.iter().map(|(sym, st)| (*sym, st));
        assert_eq!(
            due_today(refs.clone(), today, 10),
            vec![
                "overdue_2_days_40",
                "overdue_2_days_80",
                "due_today_new",
                "due_today_low",
                "due_today_high",
            ]
        );
        assert_eq!(
            due_today(refs.clone(), today, 3),
            vec!["overdue_2_days_40", "overdue_2_days_80", "due_today_new"]
        );
        assert!(due_today(refs, today, 0).is_empty());
    }

    #[test]
    fn day_addition_saturates_at_u32_max() {
        assert_eq!(Day(u32::MAX - 2).add_days(10), Day(u32::MAX));
    }
}
