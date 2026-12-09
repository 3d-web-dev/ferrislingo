use super::{
    BlankSlot, CodeBlockExercise, Exercise, ExerciseKind, FillBlankExercise, GradingRule, Lesson,
    LessonNotes, PlaygroundExercise, Unit, EASY_RUST_PLAYLIST,
};

pub fn build_unit() -> Unit {
    Unit {
        id: "unit3",
        number: 3,
        title: "Memory, Strings & Borrowing Basics",
        subtitle: "Stack vs. heap, Copy types, &str vs. String, const vs. static, and ownership & references.",
        color_class: "unit-purple",
        lessons: vec![lesson_1(), lesson_2(), lesson_3(), lesson_4()],
    }
}

fn lesson_1() -> Lesson {
    Lesson {
        id: "u3_l1",
        unit_id: "unit3",
        number: 1,
        title: "Stack vs. Heap & Copy Types",
        concept_tag: "u3_stack_copy",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Fixed-size primitives (`i32`, `bool`, `char`, `f64`) live on the fast **stack** and implement `Copy`. Growable heap data like `String` **moves** by default unless you `.clone()` it.",
            bullets: vec![
                "Stack data has a known, fixed size at compile time and is super fast to allocate and copy.",
                "Heap data (like `String` or `Vec<T>`) can grow at runtime; assigning `let b = a;` *moves* ownership instead of copying.",
                "Simple stack types (`i32`, `f64`, `bool`, `char`, tuples of `Copy` types) are automatically copied on assignment.",
                "If you genuinely want a deep copy of a heap value like `String`, call `.clone()` explicitly.",
            ],
            example_code: "fn main() {\n    let a = 42;         // i32 is Copy (stack)\n    let b = a;          // copied! both a and b are valid\n    let s1 = String::from(\"heap\");\n    let s2 = s1.clone(); // explicit deep copy\n    println!(\"{a} {b} {s1} {s2}\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u3_l1_e1",
                concept_tag: "u3_stack_copy",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Create a deep copy of heap-allocated `s1` into `s2` so both `s1` and `s2` can still be used.",
                    context_code: Some("let s1 = String::from(\"Ferris\");"),
                    tokens: vec![
                        "let", "s2", "=", "s1.clone()", ";",
                        "s1", "s1.copy()", "mut",
                    ],
                    accepted_sequences: vec![vec!["let", "s2", "=", "s1.clone()", ";"]],
                    hint: "`String` is not `Copy`; use `.clone()` to duplicate heap data.",
                    explanation: "`let s2 = s1;` would *move* `s1`, making `s1` invalid afterwards. `.clone()` allocates a fresh heap copy.",
                    wrong_token_feedback: vec![
                        ("s1", "Assigning `s1` directly *moves* ownership to `s2`, invalidating `s1`! Use `s1.clone()`."),
                        ("s1.copy()", "Rust uses `.clone()` for explicit heap copies, not `.copy()`."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l1_e2",
                concept_tag: "u3_stack_copy",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Copy a stack `i32` variable `n` into `m` (no `.clone()` needed!) and print both.",
                    context_code: Some("let n: i32 = 7;"),
                    tokens: vec![
                        "let", "m", "=", "n", ";", "println!", "(\"{n} {m}\")", ";",
                        "&mut n", "move",
                    ],
                    accepted_sequences: vec![vec!["let", "m", "=", "n", ";", "println!", "(\"{n} {m}\")", ";"]],
                    hint: "Because `i32` implements `Copy`, simple assignment copies its bits on the stack.",
                    explanation: "Stack primitives like `i32`, `char`, `bool`, and `f64` implement `Copy`, so `n` remains usable after `let m = n;`.",
                    wrong_token_feedback: vec![
                        ("&mut n", "No mutable borrow needed — `i32` is trivially copied by value!"),
                    ],
                }),
            },
            Exercise {
                id: "u3_l1_e3",
                concept_tag: "u3_stack_copy",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error (`E0382: borrow of moved value: s1`): call the method that duplicates `s1` on the heap.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let s1 = String::from(\"Rust\");\n    let s2 = s1", ";\n    println!(\"{s1} and {s2}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: ".method()",
                        accepted: vec![".clone()"],
                        choices: vec![".clone()", ".copy()", ".dup()", ".move()"],
                    }],
                    hint: "Which method performs an explicit deep copy in Rust?",
                    explanation: "`.clone()` keeps `s1` alive by making an independent heap allocation for `s2`.",
                }),
            },
            Exercise {
                id: "u3_l1_e4",
                concept_tag: "u3_stack_copy",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Which primitive type lives entirely on the stack and implements `Copy` here?",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let flag: ", " = true;\n    let other = flag;\n    println!(\"{flag} {other}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "type",
                        accepted: vec!["bool"],
                        choices: vec!["bool", "String", "Vec<u8>", "boolean"],
                    }],
                    hint: "Rust's boolean primitive is 4 letters long.",
                    explanation: "`bool` is a 1-byte stack primitive that implements `Copy` (note: Rust spells it `bool`, not `boolean`).",
                }),
            },
            Exercise {
                id: "u3_l1_e5",
                concept_tag: "u3_stack_copy",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Fix the moved-value compiler error below by cloning `original` into `backup`, then append `!` to `backup` and print:\nRust / Rust!",
                    starter_code: "fn main() {\n    let original = String::from(\"Rust\");\n    let mut backup = original; // <- causes E0382 below!\n    backup.push('!');\n    println!(\"{original} / {backup}\");\n}\n",
                    solution_code: "fn main() {\n    let original = String::from(\"Rust\");\n    let mut backup = original.clone();\n    backup.push('!');\n    println!(\"{original} / {backup}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Rust / Rust!",
                        trim: true,
                    },
                    hints: [
                        "Use `.clone()` on `original` so `backup` gets its own heap string.",
                        "let mut backup = original.clone();",
                        "Cloning lets you mutate `backup` with `.push('!')` while `original` stays untouched.",
                    ],
                    explanation: "Because `String` owns heap memory, Rust forces you to be explicit with `.clone()` whenever you want a second owned copy.",
                }),
            },
        ],
    }
}

fn lesson_2() -> Lesson {
    Lesson {
        id: "u3_l2",
        unit_id: "unit3",
        number: 2,
        title: "&str vs. String",
        concept_tag: "u3_strings",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Rust has two main string types: `&str` (a borrowed, fixed-length string slice) and `String` (an owned, growable heap string).",
            bullets: vec![
                "String literals like `\"hello\"` have type `&str` (borrowed slice, often baked into the binary).",
                "Create an owned `String` via `String::from(\"hi\")`, `\"hi\".to_string()`, or `format!(\"Hi, {name}!\")`.",
                "Owned `String` values can grow with `.push('!')` (single `char`) and `.push_str(\" world\")` (`&str`).",
                "Prefer `&str` for function parameters when you only need to read text — it accepts both `&String` and `&str`!",
            ],
            example_code: "fn main() {\n    let slice: &str = \"Ferris\";\n    let mut owned = String::from(\"Hello, \");\n    owned.push_str(slice);\n    let badge = format!(\"{owned}!\");\n    println!(\"{badge}\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u3_l2_e1",
                concept_tag: "u3_strings",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Create a mutable owned `String` named `greeting` from `\"Hello\"` using `String::from`.",
                    context_code: None,
                    tokens: vec![
                        "let", "mut", "greeting", "=", "String::from", "(\"Hello\")", ";",
                        "str::from", "new String", "&str",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "mut", "greeting", "=", "String::from", "(\"Hello\")", ";",
                    ]],
                    hint: "Use `String::from(\"Hello\")` with `let mut`.",
                    explanation: "`String::from` allocates an owned, growable UTF-8 string on the heap.",
                    wrong_token_feedback: vec![
                        ("new String", "Rust doesn't have a `new` operator keyword — constructors are associated functions like `String::from(...)`."),
                        ("str::from", "Use `String::from` to construct an owned `String`."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l2_e2",
                concept_tag: "u3_strings",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Build a new `String` named `msg` combining `name` and `year` using `format!`.",
                    context_code: Some("let name = \"Rust\";\nlet year = 2024;"),
                    tokens: vec![
                        "let", "msg", "=", "format!", "(\"{name} {year}\")", ";",
                        "println!", "format", "String!",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "msg", "=", "format!", "(\"{name} {year}\")", ";",
                    ]],
                    hint: "`format!` works just like `println!`, except it returns a `String` instead of printing.",
                    explanation: "`format!` builds an owned `String` without consuming or mutating its inputs.",
                    wrong_token_feedback: vec![
                        ("println!", "`println!` prints to stdout and returns `()`, not a `String`. Use `format!`."),
                        ("format", "Don't forget `!` — `format!` is a macro."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l2_e3",
                concept_tag: "u3_strings",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Convert the string literal `&str` into an owned `String` and append `\" World\"`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let mut s = \"Hello\"", ";\n    s.", "(\" World\");\n    println!(\"{s}\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: ".method()",
                            accepted: vec![".to_string()", ".to_owned()"],
                            choices: vec![".to_string()", ".as_str()", ".into_str()", ".clone()"],
                        },
                        BlankSlot {
                            placeholder: "append",
                            accepted: vec!["push_str"],
                            choices: vec!["push_str", "push", "append_str", "concat"],
                        },
                    ],
                    hint: "`.to_string()` converts `&str` -> `String`, and `.push_str(...)` appends a string slice (`.push` is only for a single `char`).",
                    explanation: "`.push` appends one `char` (like `'!'`), while `.push_str` appends a `&str` slice.",
                }),
            },
            Exercise {
                id: "u3_l2_e4",
                concept_tag: "u3_strings",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Annotate `title` as a borrowed string slice.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let title: ", " = \"Easy Rust\";\n    println!(\"{title}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "type",
                        accepted: vec!["&str", "&'static str"],
                        choices: vec!["&str", "str", "String", "char"],
                    }],
                    hint: "String literals are borrowed references to `str`, written with `&`.",
                    explanation: "Bare `str` has an unknown size at compile time, so Rust always accesses string slices behind a reference: `&str`.",
                }),
            },
            Exercise {
                id: "u3_l2_e5",
                concept_tag: "u3_strings",
                xp: 24,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write a function `fn make_banner(lang: &str, edition: u16) -> String` that returns `\"Rust [2024]\"` style strings using `format!`. In `main()`, print `make_banner(\"Rust\", 2024)`.",
                    starter_code: "// Write fn make_banner(lang: &str, edition: u16) -> String\n\nfn main() {\n    println!(\"{}\", make_banner(\"Rust\", 2024));\n}\n",
                    solution_code: "fn make_banner(lang: &str, edition: u16) -> String {\n    format!(\"{lang} [{edition}]\")\n}\n\nfn main() {\n    println!(\"{}\", make_banner(\"Rust\", 2024));\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("Rust [2024]"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_make_banner() {\n        assert_eq!(make_banner(\"Rust\", 2024), \"Rust [2024]\");\n        assert_eq!(make_banner(\"Wasm\", 2026), \"Wasm [2026]\");\n    }\n}",
                    },
                    hints: [
                        "Use `format!(\"{lang} [{edition}]\")` as the return expression (no semicolon).",
                        "fn make_banner(lang: &str, edition: u16) -> String {\n    format!(\"{lang} [{edition}]\")\n}",
                        "Accepting `&str` and returning `String` is one of the most idiomatic Rust patterns!",
                    ],
                    explanation: "`format!` returns a newly owned `String`, making it safe to return out of a function.",
                }),
            },
        ],
    }
}

fn lesson_3() -> Lesson {
    Lesson {
        id: "u3_l3",
        unit_id: "unit3",
        number: 3,
        title: "const vs. static",
        concept_tag: "u3_const_static",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "`const` and `static` declare global compile-time values in `SCREAMING_SNAKE_CASE`, and BOTH always require an explicit type annotation.",
            bullets: vec![
                "`const MAX_XP: u32 = 1000;` is inlined wherever it is used (no fixed memory address).",
                "`static APP_NAME: &str = \"FerrisLingo\";` lives at one fixed memory address for the entire `'static` lifetime of the program.",
                "Neither `const` nor `static` can use type inference — you MUST write `: Type`.",
                "Unlike `let`, `const` and `static` can be declared at module/file scope outside `fn main()`.",
            ],
            example_code: "const EDITION: u16 = 2024;\nstatic GREETING: &str = \"Welcome to FerrisLingo\";\n\nfn main() {\n    println!(\"{GREETING} (Rust {EDITION})\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u3_l3_e1",
                concept_tag: "u3_const_static",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a compile-time constant `MAX_SCORE` of type `u32` equal to `100`.",
                    context_code: None,
                    tokens: vec![
                        "const", "MAX_SCORE", ":", "u32", "=", "100", ";",
                        "let", "mut", "final",
                    ],
                    accepted_sequences: vec![vec!["const", "MAX_SCORE", ":", "u32", "=", "100", ";"]],
                    hint: "Constants use `const NAME: Type = value;` and are never `mut`.",
                    explanation: "`const` requires an explicit type (`: u32`) and by Rust convention uses `SCREAMING_SNAKE_CASE`.",
                    wrong_token_feedback: vec![
                        ("mut", "A `const` can NEVER be mutable!"),
                        ("let", "Use `const` for compile-time constants."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l3_e2",
                concept_tag: "u3_const_static",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a global `static` string slice `LANG` set to `\"Rust\"`.",
                    context_code: None,
                    tokens: vec![
                        "static", "LANG", ":", "&str", "=", "\"Rust\"", ";",
                        "String", "var", "const",
                    ],
                    accepted_sequences: vec![vec!["static", "LANG", ":", "&str", "=", "\"Rust\"", ";"]],
                    hint: "`static` requires a type annotation (`&str` for string literals).",
                    explanation: "`static LANG: &str = \"Rust\";` places the string reference at a fixed memory location for the whole program.",
                    wrong_token_feedback: vec![
                        ("String", "`String::from` allocates on the heap and cannot initialize a `static` directly; use `&str`."),
                        ("const", "The prompt specifically asks for a `static` item (fixed memory address)."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l3_e3",
                concept_tag: "u3_const_static",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `const` does NOT allow type inference. Add the missing type annotation.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["const SECS_PER_MIN", " = 60;\nfn main() {\n    println!(\"{SECS_PER_MIN}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: ": type",
                        accepted: vec![": u32", ": u8", ": u16", ": u64", ": usize", ": i32"],
                        choices: vec![": u32", "= u32", "-> u32", ""],
                    }],
                    hint: "Every `const` and `static` must declare `: Type`.",
                    explanation: "rustc requires explicit types on `const` and `static` items so global constants have unambiguous types everywhere.",
                }),
            },
            Exercise {
                id: "u3_l3_e4",
                concept_tag: "u3_const_static",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Choose the keyword for a global value with a single fixed memory address across the entire program.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["", " APP_TAG: &str = \"v1\";\nfn main() {\n    println!(\"{APP_TAG}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "keyword",
                        accepted: vec!["static"],
                        choices: vec!["static", "const", "let", "global"],
                    }],
                    hint: "`const` is inlined; which keyword keeps one fixed memory location?",
                    explanation: "`static` variables occupy a fixed spot in memory for the program's lifetime (`'static`), whereas `const` values are inlined at each use site.",
                }),
            },
            Exercise {
                id: "u3_l3_e5",
                concept_tag: "u3_const_static",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Define `const EDITION: u16 = 2024;` and `static MASCOT: &str = \"Ferris\";` outside `fn main()`, then print:\nFerris loves Rust 2024!",
                    starter_code: "// Define const EDITION and static MASCOT here\n\nfn main() {\n    // Print: Ferris loves Rust 2024!\n}\n",
                    solution_code: "const EDITION: u16 = 2024;\nstatic MASCOT: &str = \"Ferris\";\n\nfn main() {\n    println!(\"{MASCOT} loves Rust {EDITION}!\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Ferris loves Rust 2024!",
                        trim: true,
                    },
                    hints: [
                        "Both `const` and `static` require explicit type annotations (`: u16` and `: &str`).",
                        "const EDITION: u16 = 2024;\nstatic MASCOT: &str = \"Ferris\";",
                        "Use `println!(\"{MASCOT} loves Rust {EDITION}!\");` inside `main()`.",
                    ],
                    explanation: "Global `const` and `static` items can be referenced inside any function in scope without passing them as parameters.",
                }),
            },
        ],
    }
}

fn lesson_4() -> Lesson {
    Lesson {
        id: "u3_l4",
        unit_id: "unit3",
        number: 4,
        title: "Ownership, References (&), and &mut",
        concept_tag: "u3_borrowing",
        xp_reward: 40,
        notes: LessonNotes {
            summary: "Instead of giving away ownership of a value to a function, you can **borrow** it with `&` (shared read-only) or `&mut` (exclusive read-write).",
            bullets: vec![
                "Every value in Rust has one owner; when the owner leaves scope, the value is dropped.",
                "`&T` creates an immutable reference — you can have **many** `&T` readers at the same time.",
                "`&mut T` creates a mutable reference — you can have **only one** active `&mut T` at a time (and no `&T` alongside it).",
                "Borrowing prevents data races and use-after-free bugs at compile time with zero runtime cost!",
            ],
            example_code: "fn print_len(text: &String) {\n    println!(\"len = {}\", text.len());\n}\n\nfn add_bang(text: &mut String) {\n    text.push('!');\n}\n\nfn main() {\n    let mut s = String::from(\"Rust\");\n    add_bang(&mut s);\n    print_len(&s);\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u3_l4_e1",
                concept_tag: "u3_borrowing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Call `show_len` by borrowing `name` immutably (so `main` keeps ownership of `name`).",
                    context_code: Some("fn show_len(s: &String) { println!(\"{}\", s.len()); }\nlet name = String::from(\"Ferris\");"),
                    tokens: vec![
                        "show_len", "(", "&name", ")", ";",
                        "name", "*name", "&mut name",
                    ],
                    accepted_sequences: vec![vec!["show_len", "(", "&name", ")", ";"]],
                    hint: "Prefix `name` with `&` to pass a shared reference.",
                    explanation: "Passing `&name` lends `name` to `show_len` without moving ownership away from `main`.",
                    wrong_token_feedback: vec![
                        ("name", "Passing `name` without `&` tries to move ownership, which doesn't match `&String`!"),
                        ("*name", "`*` dereferences a pointer; `&` creates a reference."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l4_e2",
                concept_tag: "u3_borrowing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a function `exclaim` that mutably borrows a `String` and appends `'!'`.",
                    context_code: None,
                    tokens: vec![
                        "fn", "exclaim", "(", "s:", "&mut String", ")", "{", "s.push('!')", ";", "}",
                        "&String", "mut s: String",
                    ],
                    accepted_sequences: vec![vec![
                        "fn", "exclaim", "(", "s:", "&mut String", ")", "{", "s.push('!')", ";", "}",
                    ]],
                    hint: "A mutable borrow parameter has type `&mut String`.",
                    explanation: "`s: &mut String` lets `exclaim` mutate the caller's `String` in place without taking ownership.",
                    wrong_token_feedback: vec![
                        ("&String", "`&String` is an immutable borrow, so `s.push('!')` wouldn't compile! Use `&mut String`."),
                        ("mut s: String", "`mut s: String` takes ownership instead of borrowing! Use `s: &mut String`."),
                    ],
                }),
            },
            Exercise {
                id: "u3_l4_e3",
                concept_tag: "u3_borrowing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Pass a mutable reference to `reset` so `score` becomes `0`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn reset(n: ", " i32) {\n    *n = 0;\n}\nfn main() {\n    let mut score = 50;\n    reset(", " score);\n    println!(\"{score}\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "ref",
                            accepted: vec!["&mut"],
                            choices: vec!["&mut", "&", "mut", "*"],
                        },
                        BlankSlot {
                            placeholder: "arg",
                            accepted: vec!["&mut"],
                            choices: vec!["&mut", "&", "mut", "*"],
                        },
                    ],
                    hint: "Both the function signature and the call site must explicitly write `&mut`.",
                    explanation: "Rust makes mutable borrows explicit at call sites too (`reset(&mut score)`) so mutation is never hidden.",
                }),
            },
            Exercise {
                id: "u3_l4_e4",
                concept_tag: "u3_borrowing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `r` is a `&mut i32`. Dereference `r` to add `10` to the underlying integer.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let mut x = 5;\n    let r = &mut x;\n    ", "r += 10;\n    println!(\"{x}\"); // 15\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "op",
                        accepted: vec!["*"],
                        choices: vec!["*", "&", "mut", "$"],
                    }],
                    hint: "Which unary operator follows (dereferences) a reference?",
                    explanation: "`*r` dereferences the `&mut i32` so `+= 10` modifies the `i32` value (`x`) rather than the reference itself.",
                }),
            },
            Exercise {
                id: "u3_l4_e5",
                concept_tag: "u3_borrowing",
                xp: 25,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write `fn append_rust(s: &mut String)` that appends `\" + Rust\"` to `s`. In `main()`, create `let mut title = String::from(\"Wasm\");`, borrow it mutably in `append_rust`, and print `title`.",
                    starter_code: "// Write fn append_rust(s: &mut String)\n\nfn main() {\n    let mut title = String::from(\"Wasm\");\n    // Call append_rust(&mut title) and print title\n}\n",
                    solution_code: "fn append_rust(s: &mut String) {\n    s.push_str(\" + Rust\");\n}\n\nfn main() {\n    let mut title = String::from(\"Wasm\");\n    append_rust(&mut title);\n    println!(\"{title}\");\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("Wasm + Rust"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_append_rust() {\n        let mut a = String::from(\"Wasm\");\n        append_rust(&mut a);\n        assert_eq!(a, \"Wasm + Rust\");\n        let mut b = String::from(\"Zero\");\n        append_rust(&mut b);\n        assert_eq!(b, \"Zero + Rust\");\n    }\n}",
                    },
                    hints: [
                        "Use `s.push_str(\" + Rust\");` inside `fn append_rust(s: &mut String)`.",
                        "fn append_rust(s: &mut String) {\n    s.push_str(\" + Rust\");\n}",
                        "Remember to call `append_rust(&mut title);` with `&mut` at the call site!",
                    ],
                    explanation: "Mutable references let functions modify data cleanly while leaving ownership with the caller.",
                }),
            },
        ],
    }
}
