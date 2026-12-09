use super::{
    BlankSlot, CodeBlockExercise, Exercise, ExerciseKind, FillBlankExercise, GradingRule, Lesson,
    LessonNotes, PlaygroundExercise, Unit, EASY_RUST_PLAYLIST,
};

pub fn build_unit() -> Unit {
    Unit {
        id: "unit2",
        number: 2,
        title: "Printing, Mutability & Functions",
        subtitle: "Display vs Debug formatting, let vs let mut, shadowing, code blocks, and expression returns.",
        color_class: "unit-teal",
        lessons: vec![lesson_1(), lesson_2(), lesson_3(), lesson_4()],
    }
}

fn lesson_1() -> Lesson {
    Lesson {
        id: "u2_l1",
        unit_id: "unit2",
        number: 1,
        title: "println!, Display {}, and Debug {:?}",
        concept_tag: "u2_printing",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Rust distinguishes between user-facing formatting (`Display`, `{}`) and programmer-facing inspection (`Debug`, `{:?}` or pretty `{:#?}`).",
            bullets: vec![
                "`{}` uses the `Display` trait — great for strings, numbers, and clean user output.",
                "`{:?}` uses the `Debug` trait — required for types like tuples, arrays, and structs that don't implement `Display`.",
                "Inline capture lets you write `println!(\"{name}\")` or `println!(\"{data:?}\")` directly!",
                "Use `{:.2}` to format floats to 2 decimal places.",
            ],
            example_code: "fn main() {\n    let name = \"Ferris\";\n    let scores = [10, 20, 30];\n    println!(\"Hi, {name}!\");          // Display\n    println!(\"Scores: {scores:?}\");   // Debug\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u2_l1_e1",
                concept_tag: "u2_printing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Print `nums` using Debug formatting inside `println!`.",
                    context_code: Some("let nums = [1, 2, 3];"),
                    tokens: vec![
                        "println!", "(", "\"{:?}\"", ",", "nums", ")", ";",
                        "\"{}\"", "println", "debug!",
                    ],
                    accepted_sequences: vec![vec!["println!", "(", "\"{:?}\"", ",", "nums", ")", ";"]],
                    hint: "Arrays do not implement `Display` (`{}`), so use the Debug placeholder `{:?}`.",
                    explanation: "Arrays implement `Debug` (`{:?}`), which prints `[1, 2, 3]`, but not `Display` (`{}`).",
                    wrong_token_feedback: vec![
                        ("\"{}\"", "Arrays don't implement `Display`! Use `{:?}` for `Debug` formatting."),
                        ("println", "Remember `!` — `println!` is a macro."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l1_e2",
                concept_tag: "u2_printing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Print the `city` variable using inline Display capture syntax.",
                    context_code: Some("let city = \"Tokyo\";"),
                    tokens: vec![
                        "println!", "(\"Hello, {city}!\")", ";",
                        "(\"Hello, $city!\")", "println", "(\"{city:?}\")",
                    ],
                    accepted_sequences: vec![vec!["println!", "(\"Hello, {city}!\")", ";"]],
                    hint: "In Rust, curly braces `{city}` capture local variables directly inside format strings.",
                    explanation: "Rust format strings use `{var}` rather than `$var` or `${var}`.",
                    wrong_token_feedback: vec![
                        ("(\"Hello, $city!\")", "Rust uses `{city}`, not `$city`, for string interpolation in `println!`."),
                        ("(\"{city:?}\")", "Debug formatting `{city:?}` would add extra quotes around `\"Tokyo\"` and omit `Hello, `."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l1_e3",
                concept_tag: "u2_printing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `pair` is a tuple, which cannot be formatted with `{}`. Fix the placeholder.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let pair = (\"Rust\", 2024);\n    println!(\"Pair: ", "\", pair);\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "fmt",
                        accepted: vec!["{:?}", "{:#?}"],
                        choices: vec!["{:?}", "{}", "{:s}", "%v"],
                    }],
                    hint: "Tuples implement `Debug`, not `Display`.",
                    explanation: "`{:?}` formats any type implementing `Debug`, printing `(\"Rust\", 2024)`.",
                }),
            },
            Exercise {
                id: "u2_l1_e4",
                concept_tag: "u2_printing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Format `pi` to exactly 2 decimal places so it prints `3.14`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let pi = 3.14159;\n    println!(\"", "\", pi);\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "fmt",
                        accepted: vec!["{:.2}"],
                        choices: vec!["{:.2}", "{:2}", "{:?}", "{.2}"],
                    }],
                    hint: "Precision starts with a colon and dot: `{:.N}`.",
                    explanation: "`{:.2}` rounds/formats floating-point output to 2 digits after the decimal point.",
                }),
            },
            Exercise {
                id: "u2_l1_e5",
                concept_tag: "u2_printing",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Given `let items = [10, 20, 30];` and `let avg = 20.0;`, print two lines:\nItems: [10, 20, 30]\nAvg: 20.00",
                    starter_code: "fn main() {\n    let items = [10, 20, 30];\n    let avg = 20.0;\n    // Print items with Debug {:?} and avg with 2 decimals {:.2}\n}\n",
                    solution_code: "fn main() {\n    let items = [10, 20, 30];\n    let avg = 20.0;\n    println!(\"Items: {items:?}\");\n    println!(\"Avg: {avg:.2}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Items: [10, 20, 30]\nAvg: 20.00",
                        trim: true,
                    },
                    hints: [
                        "Use `{items:?}` for the array and `{avg:.2}` for the float.",
                        "println!(\"Items: {items:?}\");\nprintln!(\"Avg: {avg:.2}\");",
                        "Inline format specifiers work right after a colon inside `{name:spec}`.",
                    ],
                    explanation: "Combining `{:?}` for debug structures and `{:.2}` for floats covers most day-to-day Rust printing.",
                }),
            },
        ],
    }
}

fn lesson_2() -> Lesson {
    Lesson {
        id: "u2_l2",
        unit_id: "unit2",
        number: 2,
        title: "Variables: let vs. let mut",
        concept_tag: "u2_mutability",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Variables in Rust are immutable by default. You must opt in to mutability with `let mut` — making state changes explicit and safe.",
            bullets: vec![
                "`let x = 5;` binds `x` immutably — reassigning `x = 6;` is a compiler error!",
                "`let mut score = 10;` allows changing `score` later (e.g. `score += 5;`).",
                "Even with `mut`, a variable's *type* cannot change (e.g. you can't assign a `&str` to an `i32`).",
                "Immutability by default prevents accidental mutation bugs across large programs.",
            ],
            example_code: "fn main() {\n    let mut score = 10;\n    score += 5;\n    println!(\"Score is {score}\"); // 15\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u2_l2_e1",
                concept_tag: "u2_mutability",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a mutable integer named `score` set to `10` and print it.",
                    context_code: None,
                    tokens: vec![
                        "let", "mut", "score", "=", "10", ";", "println!", "(\"{score}\")", ";",
                        "var", "println", "const",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "mut", "score", "=", "10", ";", "println!", "(\"{score}\")", ";",
                    ]],
                    hint: "Place `mut` immediately after `let`, before the variable name.",
                    explanation: "`let mut` opts into mutability; without `mut`, `score` would be read-only.",
                    wrong_token_feedback: vec![
                        ("var", "Rust uses `let mut`, not `var`, for mutable variables."),
                        ("println", "Don't forget `!` on `println!`."),
                        ("const", "Constants are always immutable; use `let mut` here."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l2_e2",
                concept_tag: "u2_mutability",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Increment `lives` by `1` and print `lives`.",
                    context_code: Some("let mut lives = 3;"),
                    tokens: vec![
                        "lives", "+=", "1", ";", "println!", "(\"{lives}\")", ";",
                        "lives++", "let", "mut",
                    ],
                    accepted_sequences: vec![vec![
                        "lives", "+=", "1", ";", "println!", "(\"{lives}\")", ";",
                    ]],
                    hint: "Rust does not have a `++` operator — use `+= 1`.",
                    explanation: "Rust intentionally omits `++` and `--` to avoid confusing pre/post-increment side effects. Use `+= 1`!",
                    wrong_token_feedback: vec![
                        ("lives++", "Rust doesn't have a `++` operator! Use `lives += 1;` instead."),
                        ("let", "You are updating an existing mutable variable, not declaring a new one."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l2_e3",
                concept_tag: "u2_mutability",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error (`E0384: cannot assign twice to immutable variable`): add the missing keyword.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let ", " count = 0;\n    count += 1;\n    println!(\"{count}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "keyword",
                        accepted: vec!["mut"],
                        choices: vec!["mut", "var", "let", "ref"],
                    }],
                    hint: "Which 3-letter keyword makes a `let` binding mutable?",
                    explanation: "Adding `mut` after `let` tells rustc you intend to mutate `count`.",
                }),
            },
            Exercise {
                id: "u2_l2_e4",
                concept_tag: "u2_mutability",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Add `15` to the mutable `xp` variable using the compound assignment operator.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let mut xp = 10;\n    xp ", " 15;\n    println!(\"{xp}\"); // 25\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "op",
                        accepted: vec!["+="],
                        choices: vec!["+=", "=+", "++", "=="],
                    }],
                    hint: "Compound addition assignment is `+=`.",
                    explanation: "`xp += 15;` adds 15 in place to the mutable binding `xp`.",
                }),
            },
            Exercise {
                id: "u2_l2_e5",
                concept_tag: "u2_mutability",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Create a mutable variable `score` starting at `10`, add `25` to it, double it (`*= 2`), and print `Final score: 70`.",
                    starter_code: "fn main() {\n    let score = 10;\n    // Fix mutability, add 25, multiply by 2, and print \"Final score: 70\"\n}\n",
                    solution_code: "fn main() {\n    let mut score = 10;\n    score += 25;\n    score *= 2;\n    println!(\"Final score: {score}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Final score: 70",
                        trim: true,
                    },
                    hints: [
                        "Change `let score` to `let mut score`.",
                        "let mut score = 10;\nscore += 25;\nscore *= 2;\nprintln!(\"Final score: {score}\");",
                        "`(10 + 25) * 2` equals `70`.",
                    ],
                    explanation: "Explicit `let mut` makes it immediately obvious to readers and the compiler which bindings change over time.",
                }),
            },
        ],
    }
}

fn lesson_3() -> Lesson {
    Lesson {
        id: "u2_l3",
        unit_id: "unit2",
        number: 3,
        title: "Shadowing & Code Blocks { ... }",
        concept_tag: "u2_shadowing",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Shadowing lets you declare a new variable with the same name using `let` — even with a brand-new type! Code blocks `{ ... }` create inner scopes and evaluate to their final expression.",
            bullets: vec![
                "Re-using `let x = ...;` shadows the previous `x` without needing `mut`.",
                "Unlike `mut`, shadowing CAN change the type (e.g., `let spaces = \"   \"; let spaces = spaces.len();`).",
                "A code block `{ ... }` is an expression: its last line without a semicolon becomes its value.",
                "Variables declared inside an inner `{ ... }` block disappear when the block ends.",
            ],
            example_code: "fn main() {\n    let x = 5;\n    let x = x + 1; // shadows x -> 6\n    let doubled = {\n        let x = x * 2; // inner shadow -> 12\n        x              // no semicolon: returns 12\n    };\n    println!(\"x = {x}, doubled = {doubled}\"); // 6, 12\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u2_l3_e1",
                concept_tag: "u2_shadowing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Shadow `input` (a string slice) with its integer length using `.len()`.",
                    context_code: Some("let input = \"rust\";"),
                    tokens: vec![
                        "let", "input", "=", "input.len()", ";",
                        "mut", "input =", "len(input)",
                    ],
                    accepted_sequences: vec![vec!["let", "input", "=", "input.len()", ";"]],
                    hint: "Shadowing requires a brand-new `let` keyword so the type can change from `&str` to `usize`.",
                    explanation: "Writing `let input = input.len();` creates a new binding of type `usize` that shadows the old `&str`.",
                    wrong_token_feedback: vec![
                        ("mut", "You cannot change a variable's type using `mut` — use `let` to shadow it!"),
                        ("len(input)", "In Rust, `.len()` is a method called with dot syntax: `input.len()`."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l3_e2",
                concept_tag: "u2_shadowing",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Bind `y` to a code block that creates `let a = 4;` and returns `a * 3` (no trailing semicolon on the return expression!).",
                    context_code: None,
                    tokens: vec![
                        "let", "y", "=", "{", "let", "a", "=", "4", ";", "a * 3", "}", ";",
                        "return", "a * 3;",
                    ],
                    accepted_sequences: vec![vec![
                        "let", "y", "=", "{", "let", "a", "=", "4", ";", "a * 3", "}", ";",
                    ]],
                    hint: "Put `a * 3` without a semicolon as the last item inside `{ ... }`, then end the `let y = { ... };` statement with `;`.",
                    explanation: "Omitting the semicolon on `a * 3` makes the block evaluate to `12` instead of `()` (unit).",
                    wrong_token_feedback: vec![
                        ("a * 3;", "Adding a semicolon turns `a * 3` into a statement that yields `()`, not `12`!"),
                        ("return", "`return` exits the whole enclosing function, not just the `{ ... }` block!"),
                    ],
                }),
            },
            Exercise {
                id: "u2_l3_e3",
                concept_tag: "u2_shadowing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `val` is immutable, so reassigning it fails. Add the keyword to shadow `val` instead.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let val = \"42\";\n    ", " val = 42;\n    println!(\"{val}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "keyword",
                        accepted: vec!["let"],
                        choices: vec!["let", "mut", "var", "const"],
                    }],
                    hint: "Shadowing uses `let` again — which also lets `val` change from `&str` to `i32`!",
                    explanation: "Using `let val = 42;` shadows the string `\"42\"` with an integer `42`.",
                }),
            },
            Exercise {
                id: "u2_l3_e4",
                concept_tag: "u2_shadowing",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Make the block return `100` instead of `()` by completing the final expression.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let total = {\n        let base = 25;\n        ", "\n    };\n    println!(\"{total}\"); // 100\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "expr",
                        accepted: vec!["base * 4", "4 * base", "100"],
                        choices: vec!["base * 4", "base * 4;", "return base * 4;", "let base = 100;"],
                    }],
                    hint: "No semicolon on the final expression of a block!",
                    explanation: "`base * 4` without a semicolon evaluates to `100` and becomes the value of `total`.",
                }),
            },
            Exercise {
                id: "u2_l3_e5",
                concept_tag: "u2_shadowing",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Start with `let x = 5;`. Shadow `x` with `x + 3` (`8`). Then create `let result = { let x = x * 10; x + 2 };` and print:\nOuter: 8, Block: 82",
                    starter_code: "fn main() {\n    let x = 5;\n    // Shadow x to 8, compute result using a block expression, then print\n}\n",
                    solution_code: "fn main() {\n    let x = 5;\n    let x = x + 3;\n    let result = {\n        let x = x * 10;\n        x + 2\n    };\n    println!(\"Outer: {x}, Block: {result}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Outer: 8, Block: 82",
                        trim: true,
                    },
                    hints: [
                        "Inner shadows only last inside `{ ... }` — outer `x` stays `8`.",
                        "let x = x + 3;\nlet result = {\n    let x = x * 10;\n    x + 2\n};",
                        "Notice `x + 2` has NO semicolon so the block evaluates to `82`.",
                    ],
                    explanation: "Inner block shadows never overwrite outer bindings once the block closes!",
                }),
            },
        ],
    }
}

fn lesson_4() -> Lesson {
    Lesson {
        id: "u2_l4",
        unit_id: "unit2",
        number: 4,
        title: "Functions, Parameters & Expression Returns",
        concept_tag: "u2_functions",
        xp_reward: 40,
        notes: LessonNotes {
            summary: "Every Rust function parameter must declare its type. Return types follow `->`, and the final expression (without a semicolon) is returned automatically.",
            bullets: vec![
                "Parameter types are always explicit: `fn add(a: i32, b: i32) -> i32`.",
                "If a function doesn't specify `-> Type`, it implicitly returns the empty tuple `()` (unit).",
                "Putting a semicolon on the last line makes it a statement returning `()` — a classic Rust beginner error!",
                "Use `return` only for early returns; idiomatic Rust returns the final expression directly.",
            ],
            example_code: "fn multiply(a: i32, b: i32) -> i32 {\n    a * b // no semicolon = returned!\n}\n\nfn main() {\n    println!(\"{}\", multiply(6, 7)); // 42\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u2_l4_e1",
                concept_tag: "u2_functions",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Build a function `square` that takes `n: i32` and returns `i32` (`n * n`).",
                    context_code: None,
                    tokens: vec![
                        "fn", "square(n: i32)", "->", "i32", "{", "n * n", "}",
                        ":", "n * n;", "def",
                    ],
                    accepted_sequences: vec![vec!["fn", "square(n: i32)", "->", "i32", "{", "n * n", "}"]],
                    hint: "Use `-> i32` for the return type and omit the semicolon on `n * n`.",
                    explanation: "In Rust, return types use `->` and the final expression without `;` is implicitly returned.",
                    wrong_token_feedback: vec![
                        ("n * n;", "Removing the `;` returns `n * n`. With `;`, the function returns `()`, causing a type mismatch!"),
                        (":", "Return types use an arrow `->`, not a colon `:`."),
                        ("def", "Rust uses `fn`, not `def`."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l4_e2",
                concept_tag: "u2_functions",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Assemble the signature of a function `greet` that takes `name: &str` and returns nothing (`()`).",
                    context_code: None,
                    tokens: vec![
                        "fn", "greet", "(", "name: &str", ")", "{", "println!", "(\"Hi, {name}!\")", ";", "}",
                        "-> void", "name", "func",
                    ],
                    accepted_sequences: vec![vec![
                        "fn", "greet", "(", "name: &str", ")", "{", "println!", "(\"Hi, {name}!\")", ";", "}",
                    ]],
                    hint: "Functions returning nothing omit `-> ...` (there is no `void` keyword in Rust).",
                    explanation: "Rust has no `void` keyword; omitting `-> Type` means the function returns the unit type `()`.",
                    wrong_token_feedback: vec![
                        ("-> void", "Rust doesn't have `void`! Simply omit the return type (or write `-> ()`)."),
                        ("name", "Every Rust function parameter MUST include its type (`name: &str`)."),
                    ],
                }),
            },
            Exercise {
                id: "u2_l4_e3",
                concept_tag: "u2_functions",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Complete the return arrow and return expression for `double`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn double(x: i32) ", " i32 {\n    ", "\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "arrow",
                            accepted: vec!["->"],
                            choices: vec!["->", "=>", ":", "="],
                        },
                        BlankSlot {
                            placeholder: "expr",
                            accepted: vec!["x * 2", "2 * x", "x + x"],
                            choices: vec!["x * 2", "x * 2;", "return x * 2", "x *= 2;"],
                        },
                    ],
                    hint: "Functions use thin arrow `->` and return the tail expression with no semicolon.",
                    explanation: "`->` specifies a function's return type (`=>` is for `match` arms), and `x * 2` without `;` returns the result.",
                }),
            },
            Exercise {
                id: "u2_l4_e4",
                concept_tag: "u2_functions",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `add` is missing the parameter type on `b`.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn add(a: i32, b", ") -> i32 {\n    a + b\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: ": type",
                        accepted: vec![": i32"],
                        choices: vec![": i32", " i32", "= i32", "-> i32"],
                    }],
                    hint: "Parameter types are separated from names by a colon.",
                    explanation: "Unlike local `let` variables, Rust never infers function parameter types — every parameter needs `name: Type`.",
                }),
            },
            Exercise {
                id: "u2_l4_e5",
                concept_tag: "u2_functions",
                xp: 25,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write a function `fn add_and_double(a: i32, b: i32) -> i32` that returns `(a + b) * 2` using an expression return (no semicolon). In `main()`, print `add_and_double(3, 4)`.",
                    starter_code: "// Write fn add_and_double(a: i32, b: i32) -> i32\n\nfn main() {\n    println!(\"{}\", add_and_double(3, 4));\n}\n",
                    solution_code: "fn add_and_double(a: i32, b: i32) -> i32 {\n    (a + b) * 2\n}\n\nfn main() {\n    println!(\"{}\", add_and_double(3, 4));\n}\n",
                    grading: GradingRule::HiddenTests {
                        expected_stdout: Some("14"),
                        test_harness: "#[cfg(test)]\nmod ferrislingo_tests {\n    use super::*;\n    #[test]\n    fn checks_add_and_double() {\n        assert_eq!(add_and_double(3, 4), 14);\n        assert_eq!(add_and_double(0, 5), 10);\n        assert_eq!(add_and_double(-2, 7), 10);\n    }\n}",
                    },
                    hints: [
                        "Declare `fn add_and_double(a: i32, b: i32) -> i32` and return `(a + b) * 2` without a semicolon.",
                        "fn add_and_double(a: i32, b: i32) -> i32 {\n    (a + b) * 2\n}",
                        "Hidden unit tests will call `add_and_double` with several inputs to verify your function!",
                    ],
                    explanation: "Clean expression-based functions make Rust concise and composable.",
                }),
            },
        ],
    }
}
