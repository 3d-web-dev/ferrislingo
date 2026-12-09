use js_sys::Date;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const STORAGE_KEY: &str = "ferrislingo_progress_v1";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ConceptMastery {
    pub box_level: u8,
    pub strength: u8,
    pub correct_count: u32,
    pub miss_count: u32,
    pub last_reviewed_ms: f64,
    pub next_review_ms: f64,
}

impl ConceptMastery {
    pub fn new(now_ms: f64) -> Self {
        Self {
            box_level: 1,
            strength: 50,
            correct_count: 0,
            miss_count: 0,
            last_reviewed_ms: now_ms,
            next_review_ms: now_ms,
        }
    }

    pub fn is_due(&self, now_ms: f64) -> bool {
        now_ms >= self.next_review_ms || self.strength < 65
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UserProgress {
    pub version: u32,
    pub xp: u32,
    pub completed_lessons: BTreeSet<String>,
    pub completed_exercises: BTreeSet<String>,
    pub streak_count: u32,
    pub longest_streak: u32,
    pub last_active_day: Option<String>,
    pub active_days: BTreeSet<String>,
    pub concepts: BTreeMap<String, ConceptMastery>,
    pub weak_spots: Vec<String>,
    pub review_sessions_completed: u32,
}

impl Default for UserProgress {
    fn default() -> Self {
        Self {
            version: 1,
            xp: 0,
            completed_lessons: BTreeSet::new(),
            completed_exercises: BTreeSet::new(),
            streak_count: 0,
            longest_streak: 0,
            last_active_day: None,
            active_days: BTreeSet::new(),
            concepts: BTreeMap::new(),
            weak_spots: Vec::new(),
            review_sessions_completed: 0,
        }
    }
}

pub fn now_ms() -> f64 {
    Date::now()
}

fn format_date_ymd(d: &Date) -> String {
    let year = d.get_full_year();
    let month = d.get_month() + 1;
    let day = d.get_date();
    format!("{year:04}-{month:02}-{day:02}")
}

pub fn local_today() -> String {
    let d = Date::new_0();
    format_date_ymd(&d)
}

pub fn local_yesterday() -> String {
    let d = Date::new_0();
    let y = Date::new_with_year_month_day(d.get_full_year(), d.get_month() as i32, d.get_date() as i32 - 1);
    format_date_ymd(&y)
}

fn leitner_interval_ms(box_level: u8) -> f64 {
    const HOUR: f64 = 3_600_000.0;
    const DAY: f64 = 86_400_000.0;
    match box_level {
        1 => 2.0 * HOUR,
        2 => 12.0 * HOUR,
        3 => 2.0 * DAY,
        4 => 5.0 * DAY,
        _ => 14.0 * DAY,
    }
}

impl UserProgress {
    /// Returns the live streak count accounting for missed days.
    pub fn effective_streak(&self) -> u32 {
        let today = local_today();
        let yesterday = local_yesterday();
        match self.last_active_day.as_deref() {
            Some(day) if day == today || day == yesterday => self.streak_count,
            _ => 0,
        }
    }

    pub fn practiced_today(&self) -> bool {
        let today = local_today();
        self.last_active_day.as_deref() == Some(today.as_str())
    }

    pub fn record_daily_activity(&mut self) {
        let today = local_today();
        let yesterday = local_yesterday();

        if self.last_active_day.as_deref() == Some(today.as_str()) {
            // Already counted for today
        } else if self.last_active_day.as_deref() == Some(yesterday.as_str()) {
            self.streak_count = self.streak_count.saturating_add(1);
        } else {
            self.streak_count = 1;
        }

        if self.streak_count > self.longest_streak {
            self.longest_streak = self.streak_count;
        }
        self.last_active_day = Some(today.clone());
        self.active_days.insert(today);
    }

    pub fn record_exercise_correct(
        &mut self,
        exercise_id: &str,
        concept_tag: &str,
        xp_gain: u32,
        is_review: bool,
    ) {
        let now = now_ms();
        let first_time = self.completed_exercises.insert(exercise_id.to_string());
        let earned = if first_time || is_review {
            xp_gain
        } else {
            (xp_gain / 3).max(2)
        };
        self.xp = self.xp.saturating_add(earned);

        // If this exercise was in weak_spots and answered correctly during review (or re-mastered), remove it
        if is_review {
            self.weak_spots.retain(|id| id != exercise_id);
        }

        let entry = self
            .concepts
            .entry(concept_tag.to_string())
            .or_insert_with(|| ConceptMastery::new(now));
        entry.correct_count = entry.correct_count.saturating_add(1);
        entry.box_level = (entry.box_level + 1).min(5);
        entry.strength = (entry.strength.saturating_add(18)).min(100);
        entry.last_reviewed_ms = now;
        entry.next_review_ms = now + leitner_interval_ms(entry.box_level);
    }

    pub fn record_exercise_mistake(&mut self, exercise_id: &str, concept_tag: &str) {
        let now = now_ms();
        if !self.weak_spots.iter().any(|id| id == exercise_id) {
            self.weak_spots.push(exercise_id.to_string());
        }

        let entry = self
            .concepts
            .entry(concept_tag.to_string())
            .or_insert_with(|| ConceptMastery::new(now));
        entry.miss_count = entry.miss_count.saturating_add(1);
        entry.box_level = 1;
        entry.strength = entry.strength.saturating_sub(20).max(15);
        entry.last_reviewed_ms = now;
        // Due soon for spaced repetition
        entry.next_review_ms = now;
    }

    pub fn record_lesson_complete(&mut self, lesson_id: &str, bonus_xp: u32) {
        let first_time = self.completed_lessons.insert(lesson_id.to_string());
        let award = if first_time { bonus_xp } else { (bonus_xp / 2).max(10) };
        self.xp = self.xp.saturating_add(award);
        self.record_daily_activity();
    }

    pub fn record_review_session_complete(&mut self, bonus_xp: u32) {
        self.review_sessions_completed = self.review_sessions_completed.saturating_add(1);
        self.xp = self.xp.saturating_add(bonus_xp);
        self.record_daily_activity();
    }

    pub fn due_concept_tags(&self) -> Vec<String> {
        let now = now_ms();
        self.concepts
            .iter()
            .filter(|(_, m)| m.is_due(now))
            .map(|(k, _)| k.clone())
            .collect()
    }

    pub fn concept_strength(&self, concept_tag: &str) -> Option<u8> {
        self.concepts.get(concept_tag).map(|m| m.strength)
    }

    pub fn export_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn import_json(raw: &str) -> Result<Self, String> {
        let parsed: Self = serde_json::from_str(raw.trim())
            .map_err(|e| format!("Invalid progress JSON: {e}"))?;
        if parsed.version == 0 || parsed.version > 10 {
            return Err("Unsupported FerrisLingo save version.".to_string());
        }
        Ok(parsed)
    }
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub fn load_progress() -> UserProgress {
    let Some(storage) = local_storage() else {
        return UserProgress::default();
    };
    let Ok(Some(raw)) = storage.get_item(STORAGE_KEY) else {
        return UserProgress::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_progress(progress: &UserProgress) {
    if let Some(storage) = local_storage()
        && let Ok(json) = serde_json::to_string(progress)
    {
        let _ = storage.set_item(STORAGE_KEY, &json);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_export_import_roundtrip() {
        let mut p = UserProgress::default();
        p.xp = 145;
        p.streak_count = 4;
        p.longest_streak = 4;
        p.last_active_day = Some("2026-12-08".to_string());
        p.completed_lessons.insert("u1_l1".to_string());
        p.weak_spots.push("u1_l1_e1".to_string());

        let exported = p.export_json();
        let imported = UserProgress::import_json(&exported).expect("valid json");
        assert_eq!(p, imported);
        assert!(UserProgress::import_json("not json").is_err());
    }
}
