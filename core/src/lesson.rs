//! 7-step lesson model and per-step progress tracking.

use std::fmt;

use serde::Serialize;

use crate::buddy::{buddy, SoundBuddy};
use crate::phoneme::{phoneme, Phoneme};

/// Maximum pronunciation score allowed for a lesson step.
pub const MAX_SCORE: u8 = 100;

/// Ordered steps inside a single phoneme lesson.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LessonStep {
    Meet,
    LookListen,
    Imitate,
    Vocabulary,
    Game,
    Chat,
    Reward,
}

impl LessonStep {
    /// All seven lesson steps in teaching order.
    pub const ALL: [LessonStep; 7] = [
        LessonStep::Meet,
        LessonStep::LookListen,
        LessonStep::Imitate,
        LessonStep::Vocabulary,
        LessonStep::Game,
        LessonStep::Chat,
        LessonStep::Reward,
    ];

    /// Display title shown to children in Vietnamese.
    pub fn title_vi(self) -> &'static str {
        match self {
            LessonStep::Meet => "Gặp bạn",
            LessonStep::LookListen => "Nhìn & nghe",
            LessonStep::Imitate => "Bắt chước",
            LessonStep::Vocabulary => "Từ vựng",
            LessonStep::Game => "Trò chơi",
            LessonStep::Chat => "Trò chuyện",
            LessonStep::Reward => "Phần thưởng",
        }
    }

    /// Whether this step involves AI pronunciation scoring or dialogue.
    pub fn needs_ai(self) -> bool {
        matches!(
            self,
            LessonStep::Imitate | LessonStep::Vocabulary | LessonStep::Game | LessonStep::Chat
        )
    }

    /// Whether this step requires live network connectivity.
    pub fn needs_network(self) -> bool {
        matches!(self, LessonStep::Chat)
    }
}

/// Complete lesson data assembled for a target IPA phoneme.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lesson {
    pub phoneme: &'static Phoneme,
    pub buddy: Option<&'static SoundBuddy>,
    pub words: Vec<&'static str>,
    pub steps: [LessonStep; 7],
}

/// Build the default 7-step lesson for an IPA symbol, if it exists in the chart.
pub fn lesson_for(symbol: &str) -> Option<Lesson> {
    let target = phoneme(symbol)?;
    Some(Lesson {
        phoneme: target,
        buddy: buddy(symbol),
        words: target.examples.to_vec(),
        steps: LessonStep::ALL,
    })
}

/// Errors returned when updating [`LessonProgress`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LessonError {
    /// Score exceeded the valid `0..=100` range.
    ScoreOutOfRange(u8),
    /// Attempted to record a score after all 7 steps have finished.
    LessonComplete,
}

impl fmt::Display for LessonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LessonError::ScoreOutOfRange(score) => {
                write!(
                    f,
                    "score {score} is out of range (expected 0..={MAX_SCORE})"
                )
            }
            LessonError::LessonComplete => {
                write!(f, "cannot record score after the lesson is complete")
            }
        }
    }
}

impl std::error::Error for LessonError {}

/// Tracks the child's current step index and per-step scores across a lesson.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LessonProgress {
    pub current: usize,
    pub scores: [Option<u8>; 7],
}

impl Default for LessonProgress {
    fn default() -> Self {
        Self::start()
    }
}

impl LessonProgress {
    /// Create fresh progress starting at the first lesson step.
    pub fn start() -> Self {
        Self {
            current: 0,
            scores: [None; 7],
        }
    }

    /// Return the active step, or `None` once the lesson has finished.
    pub fn current_step(&self) -> Option<LessonStep> {
        LessonStep::ALL.get(self.current).copied()
    }

    /// Record a `0..=100` score on the current step (overwriting any previous attempt).
    pub fn record_score(&mut self, score: u8) -> Result<(), LessonError> {
        if score > MAX_SCORE {
            return Err(LessonError::ScoreOutOfRange(score));
        }

        let Some(slot) = self.scores.get_mut(self.current) else {
            return Err(LessonError::LessonComplete);
        };

        *slot = Some(score);
        Ok(())
    }

    /// Advance to the next step and return it, or `None` when the lesson is complete.
    pub fn advance(&mut self) -> Option<LessonStep> {
        if self.current < LessonStep::ALL.len() {
            self.current += 1;
        }
        self.current_step()
    }

    /// Return `true` after advancing past the final step.
    pub fn is_complete(&self) -> bool {
        self.current >= LessonStep::ALL.len()
    }

    /// Compute the arithmetic mean of all recorded scores, or `None` if no steps are scored.
    pub fn average_score(&self) -> Option<f32> {
        let mut sum: u32 = 0;
        let mut count: u32 = 0;

        for score in self.scores.iter().flatten() {
            sum += u32::from(*score);
            count += 1;
        }

        if count == 0 {
            None
        } else {
            Some(sum as f32 / count as f32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lesson_steps_metadata_and_flags() {
        assert_eq!(
            LessonStep::ALL,
            [
                LessonStep::Meet,
                LessonStep::LookListen,
                LessonStep::Imitate,
                LessonStep::Vocabulary,
                LessonStep::Game,
                LessonStep::Chat,
                LessonStep::Reward,
            ]
        );

        let titles: Vec<_> = LessonStep::ALL.iter().map(|s| s.title_vi()).collect();
        assert_eq!(
            titles,
            [
                "Gặp bạn",
                "Nhìn & nghe",
                "Bắt chước",
                "Từ vựng",
                "Trò chơi",
                "Trò chuyện",
                "Phần thưởng",
            ]
        );

        let ai_flags: Vec<_> = LessonStep::ALL.iter().map(|s| s.needs_ai()).collect();
        assert_eq!(ai_flags, [false, false, true, true, true, true, false]);

        let net_flags: Vec<_> = LessonStep::ALL.iter().map(|s| s.needs_network()).collect();
        assert_eq!(net_flags, [false, false, false, false, false, true, false]);

        let json = serde_json::to_string(&LessonStep::LookListen).unwrap();
        assert_eq!(json, "\"look_listen\"");
    }

    #[test]
    fn lesson_for_unknown_returns_none() {
        assert!(lesson_for("xyz").is_none());
        assert!(lesson_for("").is_none());
    }

    #[test]
    fn lesson_for_ae_has_anna_buddy_and_examples() {
        let lesson = lesson_for("æ").unwrap();
        assert_eq!(lesson.phoneme.symbol, "æ");
        assert_eq!(lesson.buddy.unwrap().name, "Anna Cá Sấu");
        assert_eq!(lesson.words, ["apple", "cat", "hat"]);
        assert_eq!(lesson.steps, LessonStep::ALL);
    }

    #[test]
    fn lesson_for_phoneme_without_buddy_still_builds() {
        let lesson = lesson_for("p").unwrap();
        assert_eq!(lesson.phoneme.symbol, "p");
        assert!(lesson.buddy.is_none());
        assert_eq!(lesson.words, ["pig", "apple", "cup"]);
    }

    #[test]
    fn progress_walks_all_7_steps_and_stops_after_last() {
        let mut progress = LessonProgress::start();
        assert!(!progress.is_complete());
        assert_eq!(progress.current_step(), Some(LessonStep::Meet));

        let mut visited = Vec::new();
        while let Some(step) = progress.current_step() {
            visited.push(step);
            let next = progress.advance();
            if visited.len() < LessonStep::ALL.len() {
                assert_eq!(next, Some(LessonStep::ALL[visited.len()]));
                assert!(!progress.is_complete());
            } else {
                assert_eq!(next, None);
                assert!(progress.is_complete());
            }
        }

        assert_eq!(visited, LessonStep::ALL);
        assert_eq!(progress.current, 7);
        assert_eq!(progress.advance(), None);
        assert_eq!(progress.current, 7);
        assert_eq!(progress.current_step(), None);
        assert!(progress.is_complete());
    }

    #[test]
    fn record_score_validates_bounds_and_completion() {
        let mut progress = LessonProgress::default();
        assert_eq!(progress.record_score(0), Ok(()));
        assert_eq!(progress.record_score(100), Ok(()));
        assert_eq!(progress.scores[0], Some(100));

        assert_eq!(
            progress.record_score(101),
            Err(LessonError::ScoreOutOfRange(101))
        );
        assert_eq!(
            progress.record_score(u8::MAX),
            Err(LessonError::ScoreOutOfRange(u8::MAX))
        );

        for _ in 0..7 {
            progress.advance();
        }
        assert!(progress.is_complete());
        assert_eq!(progress.record_score(80), Err(LessonError::LessonComplete));
        assert_eq!(
            progress.record_score(101),
            Err(LessonError::ScoreOutOfRange(101))
        );
    }

    #[test]
    fn average_score_is_none_initially_and_ignores_unscored_steps() {
        let mut progress = LessonProgress::start();
        assert_eq!(progress.average_score(), None);

        progress.record_score(0).unwrap();
        let zero_avg = progress.average_score().unwrap();
        assert!(zero_avg.abs() < 1e-6);

        progress.advance(); // LookListen (skip scoring)
        progress.advance(); // Imitate
        progress.record_score(80).unwrap();
        progress.advance(); // Vocabulary
        progress.record_score(95).unwrap();

        let avg = progress.average_score().unwrap();
        let expected = (0.0 + 80.0 + 95.0) / 3.0;
        assert!((avg - expected).abs() < 1e-6);
    }
}
