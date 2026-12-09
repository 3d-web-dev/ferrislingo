pub mod unit1;
pub mod unit2;
pub mod unit3;
pub mod unit4;

pub const EASY_RUST_PLAYLIST: &str =
    "https://www.youtube.com/playlist?list=PLfllocyHVgsRwLkTAhG0E-2QxCf-ozBkk";

#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    pub id: &'static str,
    pub number: usize,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub color_class: &'static str,
    pub lessons: Vec<Lesson>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Lesson {
    pub id: &'static str,
    pub unit_id: &'static str,
    pub number: usize,
    pub title: &'static str,
    pub concept_tag: &'static str,
    pub xp_reward: u32,
    pub notes: LessonNotes,
    pub exercises: Vec<Exercise>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LessonNotes {
    pub summary: &'static str,
    pub bullets: Vec<&'static str>,
    pub example_code: &'static str,
    pub playlist_url: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Exercise {
    pub id: &'static str,
    pub concept_tag: &'static str,
    pub xp: u32,
    pub kind: ExerciseKind,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExerciseKind {
    CodeBlock(CodeBlockExercise),
    FillBlank(FillBlankExercise),
    Playground(PlaygroundExercise),
}

#[derive(Clone, Debug, PartialEq)]
pub struct CodeBlockExercise {
    pub prompt: &'static str,
    pub context_code: Option<&'static str>,
    pub tokens: Vec<&'static str>,
    pub accepted_sequences: Vec<Vec<&'static str>>,
    pub hint: &'static str,
    pub explanation: &'static str,
    pub wrong_token_feedback: Vec<(&'static str, &'static str)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BlankSlot {
    pub placeholder: &'static str,
    pub accepted: Vec<&'static str>,
    pub choices: Vec<&'static str>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FillBlankExercise {
    pub prompt: &'static str,
    pub mode_badge: &'static str,
    pub segments: Vec<&'static str>,
    pub blanks: Vec<BlankSlot>,
    pub hint: &'static str,
    pub explanation: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub enum GradingRule {
    ExpectedStdout {
        expected: &'static str,
        trim: bool,
    },
    #[allow(dead_code)]
    StdoutContains {
        required: Vec<&'static str>,
    },
    HiddenTests {
        test_harness: &'static str,
        expected_stdout: Option<&'static str>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlaygroundExercise {
    pub prompt: &'static str,
    pub starter_code: &'static str,
    pub solution_code: &'static str,
    pub grading: GradingRule,
    pub hints: [&'static str; 3],
    pub explanation: &'static str,
}

pub fn all_units() -> Vec<Unit> {
    vec![
        unit1::build_unit(),
        unit2::build_unit(),
        unit3::build_unit(),
        unit4::build_unit(),
    ]
}

pub fn find_lesson(lesson_id: &str) -> Option<(Unit, Lesson)> {
    for unit in all_units() {
        if let Some(lesson) = unit.lessons.iter().find(|l| l.id == lesson_id).cloned() {
            return Some((unit, lesson));
        }
    }
    None
}

pub fn all_exercises() -> Vec<(String, Exercise)> {
    let mut list = Vec::new();
    for unit in all_units() {
        for lesson in unit.lessons {
            for ex in lesson.exercises {
                list.push((lesson.title.to_string(), ex));
            }
        }
    }
    list
}

pub fn concept_label(tag: &str) -> String {
    for unit in all_units() {
        for lesson in unit.lessons {
            if lesson.concept_tag == tag {
                return format!("U{}·{} {}", unit.number, lesson.number, lesson.title);
            }
        }
    }
    tag.replace('_', " ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};
    use std::process::Command;

    #[test]
    fn verify_curriculum_structure_and_solvability() {
        let units = all_units();
        assert_eq!(units.len(), 4, "Expected Units 1-4");

        let mut seen_lesson_ids = BTreeSet::new();
        let mut seen_exercise_ids = BTreeSet::new();
        let mut playground_count = 0;

        for unit in &units {
            assert!(
                unit.lessons.len() >= 4,
                "Unit {} has fewer than 4 lessons",
                unit.id
            );
            for lesson in &unit.lessons {
                assert!(
                    seen_lesson_ids.insert(lesson.id),
                    "Duplicate lesson id: {}",
                    lesson.id
                );
                assert!(
                    lesson.exercises.len() >= 5,
                    "Lesson {} has fewer than 5 exercises",
                    lesson.id
                );
                assert!(
                    lesson.notes.bullets.len() >= 2 && lesson.notes.bullets.len() <= 5,
                    "Lesson {} notes bullets count out of range",
                    lesson.id
                );
                assert!(
                    matches!(
                        lesson.exercises.last().map(|e| &e.kind),
                        Some(ExerciseKind::Playground(_))
                    ),
                    "Lesson {} should end with a Playground exercise",
                    lesson.id
                );

                for ex in &lesson.exercises {
                    assert!(
                        seen_exercise_ids.insert(ex.id),
                        "Duplicate exercise id: {}",
                        ex.id
                    );
                    match &ex.kind {
                        ExerciseKind::CodeBlock(cb) => {
                            assert!(!cb.accepted_sequences.is_empty(), "No accepted seq for {}", ex.id);
                            let mut available: BTreeMap<&str, usize> = BTreeMap::new();
                            for tok in &cb.tokens {
                                *available.entry(*tok).or_insert(0) += 1;
                            }
                            for seq in &cb.accepted_sequences {
                                let mut needed: BTreeMap<&str, usize> = BTreeMap::new();
                                for tok in seq {
                                    *needed.entry(*tok).or_insert(0) += 1;
                                }
                                for (tok, count) in needed {
                                    let have = available.get(tok).copied().unwrap_or(0);
                                    assert!(
                                        have >= count,
                                        "Exercise {} needs {}x {:?}, but token bank only has {}",
                                        ex.id,
                                        count,
                                        tok,
                                        have
                                    );
                                }
                            }
                        }
                        ExerciseKind::FillBlank(fb) => {
                            assert_eq!(
                                fb.segments.len(),
                                fb.blanks.len() + 1,
                                "FillBlank {} segments/blanks mismatch",
                                ex.id
                            );
                            for blank in &fb.blanks {
                                assert!(
                                    !blank.accepted.is_empty(),
                                    "FillBlank {} has empty accepted list",
                                    ex.id
                                );
                            }
                        }
                        ExerciseKind::Playground(_) => {
                            playground_count += 1;
                        }
                    }
                }
            }
        }

        assert_eq!(playground_count, 17, "Expected 17 Playground exercises across 17 lessons");
    }

    #[test]
    fn verify_all_playground_solutions_compile_and_pass_rust_2024() {
        let tmp_dir = std::env::temp_dir().join("ferrislingo_verify_2024");
        std::fs::create_dir_all(&tmp_dir).unwrap();

        for (_, ex) in all_exercises() {
            let ExerciseKind::Playground(pg) = ex.kind else {
                continue;
            };

            let rs_path = tmp_dir.join(format!("{}.rs", ex.id));
            let bin_path = tmp_dir.join(format!("{}_bin", ex.id));
            std::fs::write(&rs_path, pg.solution_code).unwrap();

            // Compile with Rust Edition 2024
            let compile = Command::new("rustc")
                .args([
                    "--edition",
                    "2024",
                    rs_path.to_str().unwrap(),
                    "-o",
                    bin_path.to_str().unwrap(),
                ])
                .output()
                .expect("rustc must be available");
            assert!(
                compile.status.success(),
                "Solution for {} failed to compile on Rust 2024:\n{}",
                ex.id,
                String::from_utf8_lossy(&compile.stderr)
            );

            // Execute binary and check stdout
            let run = Command::new(&bin_path).output().unwrap();
            assert!(
                run.status.success(),
                "Solution for {} exited with error:\n{}",
                ex.id,
                String::from_utf8_lossy(&run.stderr)
            );
            let stdout = String::from_utf8_lossy(&run.stdout).to_string();

            match pg.grading {
                GradingRule::ExpectedStdout { expected, trim } => {
                    let a = if trim { stdout.trim() } else { stdout.as_str() };
                    let e = if trim { expected.trim() } else { expected };
                    assert_eq!(a, e, "Stdout mismatch for {}", ex.id);
                }
                GradingRule::StdoutContains { required } => {
                    for req in required {
                        assert!(
                            stdout.contains(req),
                            "Stdout for {} missing {:?}; got {:?}",
                            ex.id,
                            req,
                            stdout
                        );
                    }
                }
                GradingRule::HiddenTests {
                    test_harness,
                    expected_stdout,
                } => {
                    if let Some(exp) = expected_stdout {
                        assert_eq!(stdout.trim(), exp.trim(), "Stdout mismatch for {}", ex.id);
                    }
                    let combined = format!("{}\n\n{}", pg.solution_code, test_harness);
                    let test_rs = tmp_dir.join(format!("{}_test.rs", ex.id));
                    let test_bin = tmp_dir.join(format!("{}_test_bin", ex.id));
                    std::fs::write(&test_rs, combined).unwrap();

                    let tc = Command::new("rustc")
                        .args([
                            "--edition",
                            "2024",
                            "--test",
                            test_rs.to_str().unwrap(),
                            "-o",
                            test_bin.to_str().unwrap(),
                        ])
                        .output()
                        .unwrap();
                    assert!(
                        tc.status.success(),
                        "Hidden tests for {} failed to compile:\n{}",
                        ex.id,
                        String::from_utf8_lossy(&tc.stderr)
                    );
                    let tr = Command::new(&test_bin).output().unwrap();
                    assert!(
                        tr.status.success(),
                        "Hidden tests for {} failed:\n{}\n{}",
                        ex.id,
                        String::from_utf8_lossy(&tr.stdout),
                        String::from_utf8_lossy(&tr.stderr)
                    );
                }
            }
        }

        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
