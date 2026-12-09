use super::{
    BlankSlot, CodeBlockExercise, Exercise, ExerciseKind, FillBlankExercise, GradingRule, Lesson,
    LessonNotes, PlaygroundExercise, Unit, EASY_RUST_PLAYLIST,
};

pub fn build_unit() -> Unit {
    Unit {
        id: "unit4",
        number: 4,
        title: "Collections, Control Flow & Core Types",
        subtitle: "Arrays, slices, tuples, Vec<T>, if/match expressions, loops, and struct/enum/Option/Result.",
        color_class: "unit-emerald",
        lessons: vec![lesson_1(), lesson_2(), lesson_3(), lesson_4(), lesson_5()],
    }
}

fn lesson_1() -> Lesson {
    Lesson {
        id: "u4_l1",
        unit_id: "unit4",
        number: 1,
        title: "Arrays, Slices, and Tuples",
        concept_tag: "u4_arrays_tuples",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Arrays have a fixed length and one element type (`[T; N]`), slices borrow a contiguous view (`&[T]`), and tuples group mixed types (`(A, B)`).",
            bullets: vec![
                "Arrays: `let a = [1, 2, 3];` or repeat syntax `let zeros = [0; 5];` (five `0`s).",
                "Slices borrow part of an array or Vec: `let mid = &a[1..3];` (`..` is exclusive of the end, `..=` is inclusive).",
                "Tuples hold mixed types: `let user = (\"Ferris\", 2024);`, accessed with `.0`, `.1` or destructured with `let (name, year) = user;`.",
                "Indexing uses `usize` (e.g. `a[0]`), and Rust checks bounds at runtime to prevent memory corruption.",
            ],
            example_code: "fn main() {\n    let nums = [10, 20, 30, 40];\n    let slice = &nums[1..3];       // [20, 30]\n    let pair = (\"Rust\", 2024);\n    println!(\"{slice:?} | {} {}\", pair.0, pair.1);\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u4_l1_e1",
                concept_tag: "u4_arrays_tuples",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Create an array named `zeros` containing five `0`s using Rust's array repeat syntax.",
                    context_code: None,
                    tokens: vec![
                        "let", "zeros", "=", "[", "0", ";", "5", "]", ";",
                        ",", "5;", "vec!",
                    ],
                    accepted_sequences: vec![vec!["let", "zeros", "=", "[", "0", ";", "5", "]", ";"]],
                    hint: "Repeat syntax is `[value; count]` with a semicolon, not a comma.",
                    explanation: "`[0; 5]` creates `[0, 0, 0, 0, 0]`, whereas `[0, 5]` would only have 2 elements!",
                    wrong_token_feedback: vec![
                        (",", "`[0, 5]` creates a 2-element array `[0, 5]`. Use `;` (`[0; 5]`) to repeat `0` five times!"),
                    ],
                }),
            },
            Exercise {
                id: "u4_l1_e2",
                concept_tag: "u4_arrays_tuples",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Destructure the tuple `point` into variables `x` and `y`.",
                    context_code: Some("let point = (3, 7);"),
                    tokens: vec![
                        "let", "(", "x", ",", "y", ")", "=", "point", ";",
                        "[", "]", "point.0",
                    ],
                    accepted_sequences: vec![vec!["let", "(", "x", ",", "y", ")", "=", "point", ";"]],
                    hint: "Match the tuple's shape with parentheses on the left of `=`.",
                    explanation: "Tuple destructuring (`let (x, y) = point;`) unpacks every field cleanly in one line.",
                    wrong_token_feedback: vec![
                        ("[", "Square brackets destructure arrays/slices; tuples use parentheses `(x, y)`."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l1_e3",
                concept_tag: "u4_arrays_tuples",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Borrow a slice containing the middle two elements (`20` and `30`) of `arr`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let arr = [10, 20, 30, 40];\n    let mid = ", "arr[", "];\n    println!(\"{mid:?}\"); // [20, 30]\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "ref",
                            accepted: vec!["&"],
                            choices: vec!["&", "*", "&mut", ""],
                        },
                        BlankSlot {
                            placeholder: "range",
                            accepted: vec!["1..3", "1..=2"],
                            choices: vec!["1..3", "1..2", "0..2", "2..4"],
                        },
                    ],
                    hint: "Slices are borrowed with `&`, and `1..3` includes indices `1` and `2` (excluding `3`).",
                    explanation: "`&arr[1..3]` (or `&arr[1..=2]`) borrows elements at index 1 and 2 (`[20, 30]`).",
                }),
            },
            Exercise {
                id: "u4_l1_e4",
                concept_tag: "u4_arrays_tuples",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Access the second element (`2024`) of the tuple `info` using dot-index syntax.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let info = (\"Rust\", 2024);\n    println!(\"{}\", info", ");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: ".idx",
                        accepted: vec![".1"],
                        choices: vec![".1", "[1]", ".0", ".2"],
                    }],
                    hint: "Tuples are 0-indexed and use `.0`, `.1`, etc. — NOT `[1]`.",
                    explanation: "Tuple fields can have different types, so Rust uses compile-time `.0`/`.1` access instead of `[index]`.",
                }),
            },
            Exercise {
                id: "u4_l1_e5",
                concept_tag: "u4_arrays_tuples",
                xp: 24,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Given `let scores = [5, 10, 15, 20];` and `let player = (\"Ferris\", 42);`, borrow a slice `middle` of `[10, 15]`, destructure `player` into `(name, level)`, and print:\nFerris lv42: [10, 15]",
                    starter_code: "fn main() {\n    let scores = [5, 10, 15, 20];\n    let player = (\"Ferris\", 42);\n    // Create slice middle, destructure player, and print \"Ferris lv42: [10, 15]\"\n}\n",
                    solution_code: "fn main() {\n    let scores = [5, 10, 15, 20];\n    let player = (\"Ferris\", 42);\n    let middle = &scores[1..3];\n    let (name, level) = player;\n    println!(\"{name} lv{level}: {middle:?}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Ferris lv42: [10, 15]",
                        trim: true,
                    },
                    hints: [
                        "Use `&scores[1..3]` for `[10, 15]` and `let (name, level) = player;`.",
                        "let middle = &scores[1..3];\nlet (name, level) = player;\nprintln!(\"{name} lv{level}: {middle:?}\");",
                        "Remember `{middle:?}` because slices use `Debug` formatting!",
                    ],
                    explanation: "Slices give zero-copy views into arrays, and tuple destructuring makes compound data easy to read.",
                }),
            },
        ],
    }
}

fn lesson_2() -> Lesson {
    Lesson {
        id: "u4_l2",
        unit_id: "unit4",
        number: 2,
        title: "Vectors (Vec<T>, vec![], .push())",
        concept_tag: "u4_vectors",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "`Vec<T>` is Rust's growable, heap-allocated list. Every element in a `Vec<T>` must have the same type `T`.",
            bullets: vec![
                "Create an empty vector with `Vec::new()` or initialize with the `vec![1, 2, 3]` macro.",
                "Add elements to the end with `.push(val)` (requires `let mut`) and remove the last with `.pop()`.",
                "Check size with `.len()` and safely index without panicking via `.get(index)` (which returns `Option<&T>`).",
                "Remember: `vec!` is a macro so it needs `!`.",
            ],
            example_code: "fn main() {\n    let mut langs = vec![\"Rust\", \"Wasm\"];\n    langs.push(\"Leptos\");\n    println!(\"{langs:?} (len = {})\", langs.len());\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u4_l2_e1",
                concept_tag: "u4_vectors",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Create a mutable vector `nums` containing `1, 2, 3` using the `vec!` macro.",
                    context_code: None,
                    tokens: vec![
                        "let", "mut", "nums", "=", "vec!", "[1, 2, 3]", ";",
                        "Vec!", "vec", "array!",
                    ],
                    accepted_sequences: vec![vec!["let", "mut", "nums", "=", "vec!", "[1, 2, 3]", ";"]],
                    hint: "The vector macro is lowercase `vec!` with square brackets.",
                    explanation: "`vec![1, 2, 3]` allocates a `Vec<i32>` on the heap containing 3 items.",
                    wrong_token_feedback: vec![
                        ("Vec!", "The type is `Vec<T>` (capital V), but the macro is lowercase `vec!`."),
                        ("vec", "Don't forget the `!` on the `vec!` macro!"),
                    ],
                }),
            },
            Exercise {
                id: "u4_l2_e2",
                concept_tag: "u4_vectors",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Append `40` to `scores` and print its length.",
                    context_code: Some("let mut scores = vec![10, 20, 30];"),
                    tokens: vec![
                        "scores.push(40)", ";", "println!", "(\"{}\", scores.len())", ";",
                        "scores.append(40)", "scores.length()", "push(scores, 40)",
                    ],
                    accepted_sequences: vec![vec![
                        "scores.push(40)", ";", "println!", "(\"{}\", scores.len())", ";",
                    ]],
                    hint: "Use `.push(value)` to add one item and `.len()` to get the length.",
                    explanation: "`.push` appends a single element; `.len()` returns the count as a `usize`.",
                    wrong_token_feedback: vec![
                        ("scores.append(40)", "In Rust, `.append()` moves another `&mut Vec<T>` into `self`. Use `.push(40)` for a single item!"),
                        ("scores.length()", "Rust calls it `.len()`, not `.length()`."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l2_e3",
                concept_tag: "u4_vectors",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Create an empty vector of `String`s using `Vec::new()` with a type annotation.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let mut names: ", " = Vec::new();\n    names.push(String::from(\"Ferris\"));\n    println!(\"{names:?}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "type",
                        accepted: vec!["Vec<String>"],
                        choices: vec!["Vec<String>", "Vec[String]", "Array<String>", "Vec<str>"],
                    }],
                    hint: "Rust generic types use angle brackets: `Vec<T>`.",
                    explanation: "Generic type parameters in Rust always use `<...>` angle brackets: `Vec<String>`.",
                }),
            },
            Exercise {
                id: "u4_l2_e4",
                concept_tag: "u4_vectors",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `items` cannot be mutated because a keyword is missing.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let ", " items = vec![1, 2];\n    items.push(3);\n    println!(\"{items:?}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "keyword",
                        accepted: vec!["mut"],
                        choices: vec!["mut", "vec", "ref", "const"],
                    }],
                    hint: "`.push()` takes `&mut self`, so `items` must be mutable.",
                    explanation: "Because `.push()` modifies the vector's contents and possibly reallocates its buffer, `items` must be declared `let mut`.",
                }),
            },
            Exercise {
                id: "u4_l2_e5",
                concept_tag: "u4_vectors",
                xp: 24,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Create `let mut nums = vec![10, 20];`, push `30` and `40`, pop the last element (discarding or storing it), and print:\n[10, 20, 30] len=3",
                    starter_code: "fn main() {\n    let mut nums = vec![10, 20];\n    // push 30, push 40, pop once, and print \"[10, 20, 30] len=3\"\n}\n",
                    solution_code: "fn main() {\n    let mut nums = vec![10, 20];\n    nums.push(30);\n    nums.push(40);\n    nums.pop();\n    println!(\"{nums:?} len={}\", nums.len());\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "[10, 20, 30] len=3",
                        trim: true,
                    },
                    hints: [
                        "Call `nums.push(30);`, `nums.push(40);`, and `nums.pop();`.",
                        "nums.push(30);\nnums.push(40);\nnums.pop();\nprintln!(\"{nums:?} len={}\", nums.len());",
                        "`.pop()` removes and returns `Some(40)`, leaving `[10, 20, 30]` with length 3.",
                    ],
                    explanation: "`Vec<T>` grows and shrinks dynamically on the heap with `.push()` and `.pop()`.",
                }),
            },
        ],
    }
}

fn lesson_3() -> Lesson {
    Lesson {
        id: "u4_l3",
        unit_id: "unit4",
        number: 3,
        title: "Control Flow: if/else Expressions & match",
        concept_tag: "u4_control_flow",
        xp_reward: 40,
        notes: LessonNotes {
            summary: "In Rust, both `if`/`else` and `match` are **expressions** that return values! `match` is exhaustive — the compiler guarantees you handle every possible case.",
            bullets: vec![
                "`if` conditions do NOT need parentheses, and MUST evaluate to a `bool` (no truthy integers!).",
                "`let label = if score >= 50 { \"pass\" } else { \"retry\" };` — both branches must return the same type.",
                "`match` arms use fat arrows `=>` and can match literals, ranges (`1..=5`), OR patterns (`1 | 2`), and catch-all `_`.",
                "Because `match` must be exhaustive, rustc catches forgotten edge cases at compile time.",
            ],
            example_code: "fn main() {\n    let n = 3;\n    let size = if n > 5 { \"big\" } else { \"small\" };\n    let word = match n {\n        1 => \"one\",\n        2 | 3 => \"a few\",\n        _ => \"many\",\n    };\n    println!(\"{size}, {word}\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u4_l3_e1",
                concept_tag: "u4_control_flow",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Use an `if`/`else` expression to assign `\"even\"` if `n % 2 == 0`, otherwise `\"odd\"`.",
                    context_code: Some("let n = 4;"),
                    tokens: vec![
                        "let", "kind", "=", "if", "n % 2 == 0", "{", "\"even\"", "}", "else", "{", "\"odd\"", "}", ";",
                        "?", ":", "elif",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "kind", "=", "if", "n % 2 == 0", "{", "\"even\"", "}", "else", "{", "\"odd\"", "}", ";",
                    ]],
                    hint: "Rust replaces the ternary `?:` operator with `if cond { a } else { b }`.",
                    explanation: "Because `if`/`else` is an expression, Rust doesn't need a separate `?:` ternary operator.",
                    wrong_token_feedback: vec![
                        ("?", "Rust does not have a `?:` ternary operator — use `if ... { ... } else { ... }`!"),
                        ("elif", "Rust spells it `else if`, not `elif`."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l3_e2",
                concept_tag: "u4_control_flow",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Write a `match` expression on `code` handling `200 => \"OK\"` and a catch-all `_ => \"Other\"`.",
                    context_code: Some("let code = 200;"),
                    tokens: vec![
                        "let", "msg", "=", "match", "code", "{", "200", "=>", "\"OK\"", ",", "_", "=>", "\"Other\"", ",", "}", ";",
                        "->", "default", "switch",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "msg", "=", "match", "code", "{", "200", "=>", "\"OK\"", ",", "_", "=>", "\"Other\"", ",", "}", ";",
                    ]],
                    hint: "`match` uses fat arrows `=>` and `_` for the catch-all arm.",
                    explanation: "`match` checks arms top-to-bottom; `_` matches anything not already covered so the `match` is exhaustive.",
                    wrong_token_feedback: vec![
                        ("->", "Match arms use fat arrow `=>` (`->` is for function return types)."),
                        ("default", "Rust's wildcard catch-all pattern in `match` is `_`, not `default`."),
                        ("switch", "Rust uses `match`, which is exhaustive and returns a value!"),
                    ],
                }),
            },
            Exercise {
                id: "u4_l3_e3",
                concept_tag: "u4_control_flow",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Complete the inclusive range pattern `1..=5` and catch-all arm in `match`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let day = 3;\n    let kind = match day {\n        ", " => \"weekday\",\n        6 | 7 => \"weekend\",\n        ", " => \"invalid\",\n    };\n    println!(\"{kind}\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "range",
                            accepted: vec!["1..=5"],
                            choices: vec!["1..=5", "1..5", "1-5", "1 to 5"],
                        },
                        BlankSlot {
                            placeholder: "catch-all",
                            accepted: vec!["_"],
                            choices: vec!["_", "else", "default", "*"],
                        },
                    ],
                    hint: "Inclusive range patterns in `match` require `..=` (`1..=5`).",
                    explanation: "`1..=5` matches 1, 2, 3, 4, and 5 inclusively, while `_` handles all remaining `i32` values.",
                }),
            },
            Exercise {
                id: "u4_l3_e4",
                concept_tag: "u4_control_flow",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `if` requires a `bool` expression, not a raw integer `x`.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let x = 5;\n    if x ", " {\n        println!(\"nonzero\");\n    }\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "cmp",
                        accepted: vec!["!= 0", "> 0"],
                        choices: vec!["!= 0", "== true", "", "&& 1"],
                    }],
                    hint: "Compare `x` explicitly to `0` so the condition is a `bool`.",
                    explanation: "Rust never silently converts integers to booleans — always write explicit comparisons like `x != 0`.",
                }),
            },
            Exercise {
                id: "u4_l3_e5",
                concept_tag: "u4_control_flow",
                xp: 25,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write `fn grade_letter(score: u8) -> &'static str` using `match`:\n- `90..=100` => `\"A\"`\n- `80..=89` => `\"B\"`\n- `70..=79` => `\"C\"`\n- `_` => `\"Keep practicing\"`\nPrint `grade_letter(92)` in `main()`.",
                    starter_code: "fn grade_letter(score: u8) -> &'static str {\n    // Use match with inclusive ranges ..=\n    \"\"\n}\n\nfn main() {\n    println!(\"{}\", grade_letter(92));\n}\n",
                    solution_code: "fn grade_letter(score: u8) -> &'static str {\n    match score {\n        90..=100 => \"A\",\n        80..=89 => \"B\",\n        70..=79 => \"C\",\n        _ => \"Keep practicing\",\n    }\n}\n\nfn main() {\n    println!(\"{}\", grade_letter(92));\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("A"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_grades() {\n        assert_eq!(grade_letter(100), \"A\");\n        assert_eq!(grade_letter(90), \"A\");\n        assert_eq!(grade_letter(85), \"B\");\n        assert_eq!(grade_letter(70), \"C\");\n        assert_eq!(grade_letter(65), \"Keep practicing\");\n    }\n}",
                    },
                    hints: [
                        "Match on `score` with `90..=100 => \"A\"`, `80..=89 => \"B\"`, `70..=79 => \"C\"`, and `_ => \"Keep practicing\"`.",
                        "match score {\n    90..=100 => \"A\",\n    80..=89 => \"B\",\n    70..=79 => \"C\",\n    _ => \"Keep practicing\",\n}",
                        "No semicolon after the `match` block makes it the function's return expression!",
                    ],
                    explanation: "Range patterns (`90..=100`) with exhaustive `match` make branching logic crystal clear and bug-free.",
                }),
            },
        ],
    }
}

fn lesson_4() -> Lesson {
    Lesson {
        id: "u4_l4",
        unit_id: "unit4",
        number: 4,
        title: "Loops (loop, while, for with ranges)",
        concept_tag: "u4_loops",
        xp_reward: 40,
        notes: LessonNotes {
            summary: "Rust gives you three loops: `loop` (infinite until `break`, can even return a value!), `while` (condition-based), and `for` (safest & most idiomatic over ranges and collections).",
            bullets: vec![
                "`for i in 1..=5` loops `1, 2, 3, 4, 5` (inclusive), while `1..5` loops `1, 2, 3, 4` (exclusive).",
                "`loop { ... break value; }` can return a value directly from `break`!",
                "`while count > 0 { ... }` runs while the boolean condition stays true.",
                "Looping over a borrowed collection (`for item in &vec`) keeps ownership of `vec` intact.",
            ],
            example_code: "fn main() {\n    let mut sum = 0;\n    for n in 1..=4 {\n        sum += n;\n    }\n    println!(\"1+2+3+4 = {sum}\"); // 10\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u4_l4_e1",
                concept_tag: "u4_loops",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Write a `for` loop that prints `1`, `2`, and `3` using an inclusive range.",
                    context_code: None,
                    tokens: vec![
                        "for", "i", "in", "1..=3", "{", "println!", "(\"{i}\")", ";", "}",
                        "1..3", "of", "range(1, 3)",
                    ],
                    accepted_sequences: vec![vec![
                        "for", "i", "in", "1..=3", "{", "println!", "(\"{i}\")", ";", "}",
                    ]],
                    hint: "Use `for i in 1..=3` to include `3`.",
                    explanation: "`1..=3` yields 1, 2, and 3, whereas `1..3` stops before 3 (yielding only 1 and 2).",
                    wrong_token_feedback: vec![
                        ("1..3", "`1..3` excludes 3! Use `1..=3` to include 3."),
                        ("of", "Rust loops use `in`, not `of`."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l4_e2",
                concept_tag: "u4_loops",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Return `42` from a `loop` expression using `break`.",
                    context_code: None,
                    tokens: vec![
                        "let", "answer", "=", "loop", "{", "break", "42", ";", "}", ";",
                        "return", "while true",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "answer", "=", "loop", "{", "break", "42", ";", "}", ";",
                    ]],
                    hint: "In Rust, `break value;` exits a `loop` and yields `value` as the loop's result.",
                    explanation: "Unlike `while`, Rust's `loop` knows it can only exit via `break`, so `break 42;` safely returns `42`!",
                    wrong_token_feedback: vec![
                        ("return", "`return 42;` would exit the entire enclosing function instead of assigning to `answer`."),
                        ("while true", "Prefer `loop` over `while true` — `loop` can return values via `break`!"),
                    ],
                }),
            },
            Exercise {
                id: "u4_l4_e3",
                concept_tag: "u4_loops",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Borrow `nums` in the `for` loop so `nums` can still be printed afterwards.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let nums = vec![2, 4, 6];\n    for n in ", "nums {\n        println!(\"{n}\");\n    }\n    println!(\"All: {nums:?}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "ref",
                        accepted: vec!["&"],
                        choices: vec!["&", "*", "mut", ""],
                    }],
                    hint: "Iterating over `nums` by value consumes it; prefix with `&` to borrow it.",
                    explanation: "`for n in &nums` borrows each element as `&i32` so `nums` stays valid after the loop.",
                }),
            },
            Exercise {
                id: "u4_l4_e4",
                concept_tag: "u4_loops",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Complete the `while` loop condition so it counts down `3`, `2`, `1`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let mut n = 3;\n    ", " n > 0 {\n        println!(\"{n}\");\n        n -= 1;\n    }\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "keyword",
                        accepted: vec!["while"],
                        choices: vec!["while", "loop", "for", "until"],
                    }],
                    hint: "Condition-driven loops use `while`.",
                    explanation: "`while n > 0` repeats until `n` reaches `0`.",
                }),
            },
            Exercise {
                id: "u4_l4_e5",
                concept_tag: "u4_loops",
                xp: 25,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write `fn sum_up_to(n: u32) -> u32` using a `for` loop over `1..=n` to return the sum `1 + 2 + ... + n`. Print `sum_up_to(5)` in `main()`.",
                    starter_code: "fn sum_up_to(n: u32) -> u32 {\n    // Loop over 1..=n and accumulate total\n    0\n}\n\nfn main() {\n    println!(\"{}\", sum_up_to(5));\n}\n",
                    solution_code: "fn sum_up_to(n: u32) -> u32 {\n    let mut total = 0;\n    for i in 1..=n {\n        total += i;\n    }\n    total\n}\n\nfn main() {\n    println!(\"{}\", sum_up_to(5));\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("15"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_sum_up_to() {\n        assert_eq!(sum_up_to(0), 0);\n        assert_eq!(sum_up_to(1), 1);\n        assert_eq!(sum_up_to(5), 15);\n        assert_eq!(sum_up_to(10), 55);\n    }\n}",
                    },
                    hints: [
                        "Initialize `let mut total = 0;`, loop `for i in 1..=n { total += i; }`, and return `total`.",
                        "let mut total = 0;\nfor i in 1..=n {\n    total += i;\n}\ntotal",
                        "Notice that when `n == 0`, `1..=0` is empty so the loop runs 0 times and returns `0`!",
                    ],
                    explanation: "Range-based `for` loops are idiomatic, fast, and eliminate off-by-one and out-of-bounds bugs.",
                }),
            },
        ],
    }
}

fn lesson_5() -> Lesson {
    Lesson {
        id: "u4_l5",
        unit_id: "unit4",
        number: 5,
        title: "Intro to struct, enum, Option & Result",
        concept_tag: "u4_types",
        xp_reward: 45,
        notes: LessonNotes {
            summary: "Rust models domain data with `struct` (AND types) and `enum` (OR types). Instead of `null` or exceptions, Rust uses `Option<T>` (`Some`/`None`) and `Result<T, E>` (`Ok`/`Err`).",
            bullets: vec![
                "`struct User { name: String, xp: u32 }` bundles named fields together.",
                "`enum Direction { North, South, East, West }` represents one of several variants (variants can even hold data!).",
                "`Option<T>` is either `Some(value)` or `None` — no null pointer crashes!",
                "`Result<T, E>` is either `Ok(value)` or `Err(error)` — forcing explicit, safe error handling.",
            ],
            example_code: "struct Learner {\n    name: String,\n    xp: u32,\n}\n\nfn safe_div(a: i32, b: i32) -> Option<i32> {\n    if b == 0 { None } else { Some(a / b) }\n}\n\nfn main() {\n    let l = Learner { name: String::from(\"Ferris\"), xp: 120 };\n    println!(\"{} ({} XP) -> {:?}\", l.name, l.xp, safe_div(10, 2));\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u4_l5_e1",
                concept_tag: "u4_types",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Define a `struct` named `Point` with two `i32` fields: `x` and `y`.",
                    context_code: None,
                    tokens: vec![
                        "struct", "Point", "{", "x: i32,", "y: i32,", "}",
                        "class", "type", "x = i32;",
                    ],
                    accepted_sequences: vec![vec!["struct", "Point", "{", "x: i32,", "y: i32,", "}"]],
                    hint: "Rust uses `struct Name { field: Type, ... }` (never `class`).",
                    explanation: "Structs define custom product types with named fields separated by commas.",
                    wrong_token_feedback: vec![
                        ("class", "Rust has `struct` + `impl`, not `class`!"),
                        ("x = i32;", "Struct fields use `name: Type,` with a colon and comma."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l5_e2",
                concept_tag: "u4_types",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Match an `Option<i32>` named `maybe` to return the inner number or `0` if `None`.",
                    context_code: Some("let maybe: Option<i32> = Some(7);"),
                    tokens: vec![
                        "let", "val", "=", "match", "maybe", "{", "Some(n)", "=>", "n,", "None", "=>", "0,", "}", ";",
                        "null", "Ok(n)", "Err(_)",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "val", "=", "match", "maybe", "{", "Some(n)", "=>", "n,", "None", "=>", "0,", "}", ";",
                    ]],
                    hint: "`Option<T>` has two variants: `Some(n)` and `None`.",
                    explanation: "Matching `Some(n)` and `None` forces you to handle the missing case explicitly — eliminating null bugs!",
                    wrong_token_feedback: vec![
                        ("null", "Rust has no `null`! Missing values are represented by `None`."),
                        ("Ok(n)", "`Ok`/`Err` belong to `Result<T, E>`. `Option<T>` uses `Some`/`None`."),
                    ],
                }),
            },
            Exercise {
                id: "u4_l5_e3",
                concept_tag: "u4_types",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Complete `safe_divide` so dividing by zero returns `Err(...)` and valid division returns `Ok(...)`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn safe_divide(a: i32, b: i32) -> Result<i32, &'static str> {\n    if b == 0 {\n        ", "(\"cannot divide by zero\")\n    } else {\n        ", "(a / b)\n    }\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "variant",
                            accepted: vec!["Err"],
                            choices: vec!["Err", "None", "Error", "Throw"],
                        },
                        BlankSlot {
                            placeholder: "variant",
                            accepted: vec!["Ok"],
                            choices: vec!["Ok", "Some", "Value", "Return"],
                        },
                    ],
                    hint: "`Result<T, E>` has variants `Ok(T)` and `Err(E)`.",
                    explanation: "`Ok` wraps a successful result and `Err` wraps an error value — no hidden exceptions!",
                }),
            },
            Exercise {
                id: "u4_l5_e4",
                concept_tag: "u4_types",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Define an `enum` `Status` with variants `Ready` and `Done`, then construct `Status::Ready`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["", " Status {\n    Ready,\n    Done,\n}\nfn main() {\n    let s = Status", "Ready;\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "keyword",
                            accepted: vec!["enum"],
                            choices: vec!["enum", "struct", "union", "trait"],
                        },
                        BlankSlot {
                            placeholder: "sep",
                            accepted: vec!["::"],
                            choices: vec!["::", ".", "->", ":"],
                        },
                    ],
                    hint: "Enum variants are namespaced under the enum name with double colons `::`.",
                    explanation: "`Status::Ready` accesses the `Ready` variant of the `Status` enum using `::`.",
                }),
            },
            Exercise {
                id: "u4_l5_e5",
                concept_tag: "u4_types",
                xp: 30,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Define `struct Book { title: String, pages: u32 }` and `fn first_item(list: &[i32]) -> Option<i32>` returning `Some(list[0])` if non-empty or `None` if empty. In `main()`, create a `Book` titled `\"Easy Rust\"` with `250` pages and print:\nEasy Rust (250p) | Some(10) | None",
                    starter_code: "struct Book {\n    title: String,\n    pages: u32,\n}\n\nfn first_item(list: &[i32]) -> Option<i32> {\n    // Return None if list.is_empty(), else Some(list[0])\n    None\n}\n\nfn main() {\n    let b = Book {\n        title: String::from(\"Easy Rust\"),\n        pages: 250,\n    };\n    let a = first_item(&[10, 20]);\n    let empty = first_item(&[]);\n    println!(\"{} ({}p) | {a:?} | {empty:?}\", b.title, b.pages);\n}\n",
                    solution_code: "struct Book {\n    title: String,\n    pages: u32,\n}\n\nfn first_item(list: &[i32]) -> Option<i32> {\n    if list.is_empty() {\n        None\n    } else {\n        Some(list[0])\n    }\n}\n\nfn main() {\n    let b = Book {\n        title: String::from(\"Easy Rust\"),\n        pages: 250,\n    };\n    let a = first_item(&[10, 20]);\n    let empty = first_item(&[]);\n    println!(\"{} ({}p) | {a:?} | {empty:?}\", b.title, b.pages);\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("Easy Rust (250p) | Some(10) | None"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_first_item_and_book() {\n        assert_eq!(first_item(&[10, 20]), Some(10));\n        assert_eq!(first_item(&[]), None);\n        assert_eq!(first_item(&[-5]), Some(-5));\n        let book = Book { title: String::from(\"Test\"), pages: 12 };\n        assert_eq!(book.pages, 12);\n    }\n}",
                    },
                    hints: [
                        "Check `if list.is_empty() { None } else { Some(list[0]) }` (or `list.first().copied()`).",
                        "fn first_item(list: &[i32]) -> Option<i32> {\n    if list.is_empty() { None } else { Some(list[0]) }\n}",
                        "`list.first().copied()` is also a great one-liner that returns `Option<i32>`!",
                    ],
                    explanation: "Structs, enums, `Option`, and `Result` are the foundation of safe, expressive Rust architecture!",
                }),
            },
        ],
    }
}
