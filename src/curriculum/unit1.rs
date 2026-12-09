use super::{
    BlankSlot, CodeBlockExercise, Exercise, ExerciseKind, FillBlankExercise, GradingRule, Lesson,
    LessonNotes, PlaygroundExercise, Unit, EASY_RUST_PLAYLIST,
};

pub fn build_unit() -> Unit {
    Unit {
        id: "unit1",
        number: 1,
        title: "First Steps & Primitive Types",
        subtitle: "Entry points, comments, integers, type inference, chars, bytes, and floats.",
        color_class: "unit-orange",
        lessons: vec![lesson_1(), lesson_2(), lesson_3(), lesson_4()],
    }
}

fn lesson_1() -> Lesson {
    Lesson {
        id: "u1_l1",
        unit_id: "unit1",
        number: 1,
        title: "Hello World & fn main()",
        concept_tag: "u1_hello_world",
        xp_reward: 30,
        notes: LessonNotes {
            summary: "Every executable Rust program begins in a function called main(). Unlike regular functions, macros end with an exclamation mark (!).",
            bullets: vec![
                "fn declares a function; fn main() is the entry point of every Rust binary.",
                "println! is a macro (notice the !) that prints text followed by a newline.",
                "Most statements in Rust end with a semicolon (;).",
                "Strings in double quotes like \"Hello, Ferris!\" are printed as-is.",
            ],
            example_code: "fn main() {\n    println!(\"Hello, world!\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u1_l1_e1",
                concept_tag: "u1_hello_world",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Assemble a valid Rust program that prints \"Hello, Rust!\" inside main.",
                    context_code: None,
                    tokens: vec![
                        "fn", "main()", "{", "println!", "(\"Hello, Rust!\")", ";", "}",
                        "func", "println", "()",
                    ],
                    accepted_sequences: vec![vec![
                        "fn", "main()", "{", "println!", "(\"Hello, Rust!\")", ";", "}",
                    ]],
                    hint: "Start with fn main() { ... } and use the println! macro ending with a semicolon.",
                    explanation: "Rust functions use the `fn` keyword, `println!` requires `!` because it is a macro, and statements end with `;`.",
                    wrong_token_feedback: vec![
                        ("func", "Rust declares functions with `fn`, not `func`."),
                        ("println", "`println!` needs an exclamation mark `!` because it is a macro, not a regular function."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l1_e2",
                concept_tag: "u1_hello_world",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Build two print statements that print \"Ferris\" and then \"2024\".",
                    context_code: Some("fn main() {\n    // Your two lines go here\n}"),
                    tokens: vec![
                        "println!", "(\"Ferris\")", ";", "println!", "(\"2024\")", ";",
                        "print", "echo!",
                    ],
                    accepted_sequences: vec![vec![
                        "println!", "(\"Ferris\")", ";", "println!", "(\"2024\")", ";",
                    ]],
                    hint: "Each `println!(...)` call is its own statement ending with `;`.",
                    explanation: "Every statement inside a function body ends with `;`, and each `println!` adds a newline.",
                    wrong_token_feedback: vec![
                        ("print", "Use the `println!` macro (with `!`) to print a line."),
                        ("echo!", "Rust does not have an `echo!` macro; use `println!`."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l1_e3",
                concept_tag: "u1_hello_world",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: fix the function keyword and macro call so this compiles.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["", " main() {\n    ", "(\"Hello, Ferris!\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "keyword",
                            accepted: vec!["fn"],
                            choices: vec!["fn", "def", "func", "function"],
                        },
                        BlankSlot {
                            placeholder: "macro",
                            accepted: vec!["println!"],
                            choices: vec!["println!", "println", "print", "console.log"],
                        },
                    ],
                    hint: "Rust uses `fn` for functions and `!` at the end of macro names.",
                    explanation: "Without `fn` and `!`, rustc rejects the function header and reports that `println` is a macro needing `!`.",
                }),
            },
            Exercise {
                id: "u1_l1_e4",
                concept_tag: "u1_hello_world",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Complete the statement terminator so rustc compiles both lines cleanly.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    println!(\"Line 1\")", "\n    println!(\"Line 2\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "?",
                        accepted: vec![";"],
                        choices: vec![";", ":", ",", "."],
                    }],
                    hint: "What punctuation terminates statements in Rust?",
                    explanation: "Missing a semicolon between two `println!` statements causes a syntax error in Rust.",
                }),
            },
            Exercise {
                id: "u1_l1_e5",
                concept_tag: "u1_hello_world",
                xp: 20,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Write a complete Rust 2024 program with `fn main()` that prints exactly two lines:\nHello, Rust 2024!\nReady to learn!",
                    starter_code: "fn main() {\n    // Print both lines using println!\n}\n",
                    solution_code: "fn main() {\n    println!(\"Hello, Rust 2024!\");\n    println!(\"Ready to learn!\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Hello, Rust 2024!\nReady to learn!",
                        trim: true,
                    },
                    hints: [
                        "Use two separate `println!(...)` macro calls inside `fn main()`.",
                        "fn main() {\n    println!(\"...\");\n    println!(\"...\");\n}",
                        "Both lines must match the exact capitalization and punctuation.",
                    ],
                    explanation: "`fn main()` is automatically executed when your Rust binary starts, and each `println!` outputs a line to stdout.",
                }),
            },
        ],
    }
}

fn lesson_2() -> Lesson {
    Lesson {
        id: "u1_l2",
        unit_id: "unit1",
        number: 2,
        title: "Comments (//, /* */, ///)",
        concept_tag: "u1_comments",
        xp_reward: 30,
        notes: LessonNotes {
            summary: "Rust ignores comments during compilation, and supports rich Markdown documentation comments with `///`.",
            bullets: vec![
                "`//` starts a single-line comment until the end of the line.",
                "`/* ... */` creates a block comment that can span multiple lines — and in Rust, block comments can even be nested!",
                "`///` writes outer doc comments for the item right below it (used by `rustdoc`).",
                "Unlike Python or shell scripts, `#` is NOT a comment in Rust — `#` starts attributes like `#[derive(Debug)]`.",
            ],
            example_code: "/// Prints a friendly greeting.\nfn main() {\n    // Single-line comment\n    /* Inline /* nested */ block comment */\n    println!(\"Comments are ignored by rustc!\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u1_l2_e1",
                concept_tag: "u1_comments",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Add a single-line comment saying `Greet the user` above a `println!(\"Hi!\");` statement.",
                    context_code: Some("fn main() {\n    // Assemble below\n}"),
                    tokens: vec![
                        "// Greet the user", "println!", "(\"Hi!\")", ";",
                        "# Greet the user", "-- Greet the user", "println",
                    ],
                    accepted_sequences: vec![vec!["// Greet the user", "println!", "(\"Hi!\")", ";"]],
                    hint: "Rust uses `//` for single-line comments, not `#` or `--`.",
                    explanation: "`//` begins a line comment in Rust. `#` is reserved for attributes like `#[test]`.",
                    wrong_token_feedback: vec![
                        ("# Greet the user", "`#` is NOT a comment in Rust — it's used for attributes like `#[derive(Debug)]`."),
                        ("-- Greet the user", "`--` is SQL/Haskell syntax; Rust uses `//` for single-line comments."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l2_e2",
                concept_tag: "u1_comments",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Write a doc comment for `fn greet()` using triple-slash doc syntax.",
                    context_code: None,
                    tokens: vec![
                        "/// Says hello", "fn", "greet()", "{", "}",
                        "/** Says hello */", "// Says hello", "func",
                    ],
                    accepted_sequences: vec![
                        vec!["/// Says hello", "fn", "greet()", "{", "}"],
                        vec!["/** Says hello */", "fn", "greet()", "{", "}"],
                    ],
                    hint: "Outer documentation comments start with `///` right above the function.",
                    explanation: "`///` attaches documentation directly to the following item so `cargo doc` generates HTML docs for it.",
                    wrong_token_feedback: vec![
                        ("// Says hello", "`//` is a regular comment; use `///` to create a Rust doc comment!"),
                        ("func", "Use `fn` to declare a Rust function."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l2_e3",
                concept_tag: "u1_comments",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Fill in the inline block comment delimiters around `temporary note` so `let x = 10;` still compiles.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let x = ", " temporary note ", " 10;\n    println!(\"{x}\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "open",
                            accepted: vec!["/*"],
                            choices: vec!["/*", "//", "///", "<!--"],
                        },
                        BlankSlot {
                            placeholder: "close",
                            accepted: vec!["*/"],
                            choices: vec!["*/", "//", "-->", "*"],
                        },
                    ],
                    hint: "Inline comments in the middle of a line require an opening and closing block delimiter.",
                    explanation: "`/* ... */` can appear right in the middle of a line without commenting out the rest of the line.",
                }),
            },
            Exercise {
                id: "u1_l2_e4",
                concept_tag: "u1_comments",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: replace the invalid comment marker so this doc comment compiles.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["", " Entry point for the app\nfn main() {\n    println!(\"OK\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "doc",
                        accepted: vec!["///", "//"],
                        choices: vec!["///", "#", "--", ";;"],
                    }],
                    hint: "Doc comments use three forward slashes.",
                    explanation: "`///` is a valid Rust doc comment; `#`, `--`, and `;;` are not comments in Rust.",
                }),
            },
            Exercise {
                id: "u1_l2_e5",
                concept_tag: "u1_comments",
                xp: 20,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Comment out the broken `println!` line so that ONLY `Clean output!` is printed, and keep a `///` doc comment above `fn main()`.",
                    starter_code: "/// Prints a clean message.\nfn main() {\n    println!(\"DO NOT PRINT THIS\");\n    println!(\"Clean output!\");\n}\n",
                    solution_code: "/// Prints a clean message.\nfn main() {\n    // println!(\"DO NOT PRINT THIS\");\n    println!(\"Clean output!\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Clean output!",
                        trim: true,
                    },
                    hints: [
                        "Put `//` in front of the first `println!` line.",
                        "// println!(\"DO NOT PRINT THIS\");",
                        "Commenting out the first line prevents it from executing while leaving the second line intact.",
                    ],
                    explanation: "Single-line `//` comments are the fastest way to disable a line of code while keeping it readable.",
                }),
            },
        ],
    }
}

fn lesson_3() -> Lesson {
    Lesson {
        id: "u1_l3",
        unit_id: "unit1",
        number: 3,
        title: "Integer Types & Type Inference",
        concept_tag: "u1_integers",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "Rust integers come in signed (`i8`..`i128`, `isize`) and unsigned (`u8`..`u128`, `usize`) flavors. When you don't annotate an integer, Rust defaults to `i32`.",
            bullets: vec![
                "Signed (`i8`, `i16`, `i32`, `i64`, `i128`) can be negative or positive; unsigned (`u8`..`u128`) are 0 or positive only.",
                "`isize` and `usize` match your computer's pointer size (32-bit or 64-bit); `usize` is used for indexing.",
                "Underscores make large numbers readable: `1_000_000` equals `1000000`.",
                "Type inference lets Rust deduce types from context, or you can write a type suffix like `42_u8` or annotation `let n: u16 = 42;`.",
            ],
            example_code: "fn main() {\n    let default_int = 100;       // inferred as i32\n    let small: u8 = 255;         // 0..=255\n    let big = 1_000_000_i64;     // underscores + type suffix\n    println!(\"{default_int}, {small}, {big}\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u1_l3_e1",
                concept_tag: "u1_integers",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare an immutable unsigned 8-bit integer named `age` with value `25`.",
                    context_code: None,
                    tokens: vec![
                        "let", "age", ":", "u8", "=", "25", ";",
                        "i8", "uint8", "var",
                    ],
                    accepted_sequences: vec![vec!["let", "age", ":", "u8", "=", "25", ";"]],
                    hint: "Type annotations follow the variable name after a colon: `let name: Type = value;`.",
                    explanation: "`u8` is an 8-bit unsigned integer holding values from `0` to `255`.",
                    wrong_token_feedback: vec![
                        ("i8", "`i8` is signed (can be negative). For unsigned 8-bit, use `u8`."),
                        ("uint8", "Rust spells unsigned 8-bit integer as `u8`, not `uint8`."),
                        ("var", "Rust uses `let` to bind variables, never `var`."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l3_e2",
                concept_tag: "u1_integers",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a signed 64-bit integer named `balance` initialized to `-500`.",
                    context_code: None,
                    tokens: vec![
                        "let", "balance", ":", "i64", "=", "-500", ";",
                        "u64", "int64", "let mut",
                    ],
                    accepted_sequences: vec![vec!["let", "balance", ":", "i64", "=", "-500", ";"]],
                    hint: "Negative numbers require a signed integer type (`i` prefix).",
                    explanation: "`i64` is a signed 64-bit integer; unsigned types like `u64` cannot store `-500`.",
                    wrong_token_feedback: vec![
                        ("u64", "`u64` is unsigned and cannot hold negative values like `-500`! Use `i64`."),
                        ("int64", "In Rust, signed 64-bit integers are written `i64`."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l3_e3",
                concept_tag: "u1_integers",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `256` overflows `u8` (max 255). Pick the smallest unsigned integer type that fits `256`.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let score: ", " = 256;\n    println!(\"{score}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "type",
                        accepted: vec!["u16"],
                        choices: vec!["u8", "u16", "i8", "char"],
                    }],
                    hint: "`u8` only goes from 0 to 255. What's the next unsigned width up?",
                    explanation: "`u8` maxes out at 255 (`2^8 - 1`). `u16` holds `0..=65_535`, easily fitting `256`.",
                }),
            },
            Exercise {
                id: "u1_l3_e4",
                concept_tag: "u1_integers",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Rust won't add two different integer types automatically. Cast `small` to `i32` with `as`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let small: u8 = 10;\n    let big: i32 = 300;\n    let total = big + (small ", " ", ");\n    println!(\"{total}\");\n}"],
                    blanks: vec![
                        BlankSlot {
                            placeholder: "op",
                            accepted: vec!["as"],
                            choices: vec!["as", "to", "into", ":"],
                        },
                        BlankSlot {
                            placeholder: "type",
                            accepted: vec!["i32"],
                            choices: vec!["i32", "u8", "f64", "bool"],
                        },
                    ],
                    hint: "Primitive numeric casting uses the `as` keyword: `value as TargetType`.",
                    explanation: "Rust never silently converts integer types; `small as i32` explicitly converts `u8` to `i32` so it can be added to `big`.",
                }),
            },
            Exercise {
                id: "u1_l3_e5",
                concept_tag: "u1_integers",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Create `let a: u8 = 200;` and `let b: u16 = 300;`. Compute their sum as a `u16` named `total` (using `as u16`) and print `Total: 500`.",
                    starter_code: "fn main() {\n    let a: u8 = 200;\n    let b: u16 = 300;\n    // Compute total as u16 and print \"Total: 500\"\n}\n",
                    solution_code: "fn main() {\n    let a: u8 = 200;\n    let b: u16 = 300;\n    let total: u16 = (a as u16) + b;\n    println!(\"Total: {total}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "Total: 500",
                        trim: true,
                    },
                    hints: [
                        "Convert `a` to `u16` using `a as u16` before adding `b`.",
                        "let total = a as u16 + b;\nprintln!(\"Total: {total}\");",
                        "Casting `a` to `u16` widens it safely so `200 + 300 = 500` fits without overflow.",
                    ],
                    explanation: "Explicit casting with `as` prevents subtle integer overflow and mixed-width bugs.",
                }),
            },
        ],
    }
}

fn lesson_4() -> Lesson {
    Lesson {
        id: "u1_l4",
        unit_id: "unit1",
        number: 4,
        title: "char, Bytes, and Floats (f32, f64)",
        concept_tag: "u1_char_float",
        xp_reward: 35,
        notes: LessonNotes {
            summary: "A Rust `char` is a 4-byte Unicode Scalar Value in single quotes (even emoji!), a byte literal is `b'A'` (`u8`), and decimal numbers default to `f64`.",
            bullets: vec![
                "Single quotes `'a'` or `'🦀'` create a `char` (always 4 bytes). Double quotes `\"a\"` create a string slice (`&str`).",
                "Byte literals like `b'A'` have type `u8` (ASCII only, 1 byte).",
                "Floating-point types are `f32` and `f64`; Rust defaults float literals like `3.14` to `f64`.",
                "Like integers, you cannot add `f32` and `f64` directly without casting (`as f64`).",
            ],
            example_code: "fn main() {\n    let crab: char = '🦀';\n    let byte_a: u8 = b'A'; // 65\n    let pi = 3.14159;      // inferred as f64\n    println!(\"{crab} {byte_a} {pi}\");\n}",
            playlist_url: EASY_RUST_PLAYLIST,
        },
        exercises: vec![
            Exercise {
                id: "u1_l4_e1",
                concept_tag: "u1_char_float",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a `char` variable named `crab` containing the crab emoji `'🦀'`.",
                    context_code: None,
                    tokens: vec![
                        "let", "crab", ":", "char", "=", "'🦀'", ";",
                        "\"🦀\"", "str", "u8",
                    ],
                    accepted_sequences: vec![vec!["let", "crab", ":", "char", "=", "'🦀'", ";"]],
                    hint: "A `char` uses single quotes `'...'`, not double quotes.",
                    explanation: "Rust `char` values are 4-byte Unicode scalar values wrapped in single quotes — so `'🦀'` is a single valid `char`!",
                    wrong_token_feedback: vec![
                        ("\"🦀\"", "Double quotes create a `&str` string slice. Use single quotes `'🦀'` for a `char`!"),
                        ("str", "Single characters use the `char` type, not `str`."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l4_e2",
                concept_tag: "u1_char_float",
                xp: 10,
                kind: ExerciseKind::CodeBlock(CodeBlockExercise {
                    prompt: "Declare a 64-bit float `price` set to `9.99`.",
                    context_code: None,
                    tokens: vec![
                        "let", "price", ":", "f64", "=", "9.99", ";",
                        "float", "double", "i64",
                    ],
                    accepted_sequences: vec![vec!["let", "price", ":", "f64", "=", "9.99", ";"]],
                    hint: "Rust names 64-bit IEEE-754 floats `f64`.",
                    explanation: "Rust only has two float types: `f32` and `f64` (never `float` or `double`).",
                    wrong_token_feedback: vec![
                        ("float", "Rust uses `f32` or `f64` instead of `float`."),
                        ("double", "Rust calls a 64-bit float `f64`, not `double`."),
                    ],
                }),
            },
            Exercise {
                id: "u1_l4_e3",
                concept_tag: "u1_char_float",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Create an ASCII byte literal for `'R'` stored as a `u8`.",
                    mode_badge: "Fill in the Blank",
                    segments: vec!["fn main() {\n    let byte: u8 = ", ";\n    println!(\"{byte}\"); // prints 82\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "byte literal",
                        accepted: vec!["b'R'"],
                        choices: vec!["b'R'", "'R'", "\"R\"", "82_char"],
                    }],
                    hint: "Prefix a single-quoted ASCII character with `b` to make a `u8` byte literal.",
                    explanation: "`b'R'` evaluates to the `u8` ASCII value `82`, whereas `'R'` is a 4-byte `char`.",
                }),
            },
            Exercise {
                id: "u1_l4_e4",
                concept_tag: "u1_char_float",
                xp: 12,
                kind: ExerciseKind::FillBlank(FillBlankExercise {
                    prompt: "Spot the compiler error: `a` is `f32` and `b` is `f64`. Cast `a` so they can be added.",
                    mode_badge: "Spot the Compiler Error",
                    segments: vec!["fn main() {\n    let a: f32 = 1.5;\n    let b: f64 = 2.5;\n    let sum = a ", " + b;\n    println!(\"{sum}\");\n}"],
                    blanks: vec![BlankSlot {
                        placeholder: "cast",
                        accepted: vec!["as f64"],
                        choices: vec!["as f64", "as f32", "as i64", ""],
                    }],
                    hint: "Widen `a` from `f32` to `f64` to match `b`.",
                    explanation: "`a as f64` converts the 32-bit float to `f64` so `1.5 + 2.5` compiles and equals `4`.",
                }),
            },
            Exercise {
                id: "u1_l4_e5",
                concept_tag: "u1_char_float",
                xp: 22,
                kind: ExerciseKind::Playground(PlaygroundExercise {
                    prompt: "Declare `let letter: char = 'R';`, `let ascii: u8 = b'R';`, and `let ratio: f64 = 3.5;`. Print them on one line as:\nR 82 3.5",
                    starter_code: "fn main() {\n    // Declare letter (char), ascii (u8 byte literal), and ratio (f64)\n    // Print: R 82 3.5\n}\n",
                    solution_code: "fn main() {\n    let letter: char = 'R';\n    let ascii: u8 = b'R';\n    let ratio: f64 = 3.5;\n    println!(\"{letter} {ascii} {ratio}\");\n}\n",
                    grading: GradingRule::ExpectedStdout {
                        expected: "R 82 3.5",
                        trim: true,
                    },
                    hints: [
                        "Use `'R'` for `char`, `b'R'` for `u8`, and `3.5` for `f64`.",
                        "let letter: char = 'R';\nlet ascii: u8 = b'R';\nlet ratio: f64 = 3.5;\nprintln!(\"{letter} {ascii} {ratio}\");",
                        "`println!` formats `char`, `u8`, and `f64` directly with `{name}`.",
                    ],
                    explanation: "Notice how `'R'` prints as `R` (Unicode scalar) while `b'R'` prints as `82` (its `u8` ASCII byte value).",
                }),
            },
        ],
    }
}
