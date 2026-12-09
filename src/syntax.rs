#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    Type,
    Macro,
    String,
    Char,
    Comment,
    Number,
    Lifetime,
    Attribute,
    Function,
    Punct,
}

impl TokenKind {
    pub fn css_class(self) -> &'static str {
        match self {
            TokenKind::Plain => "tok-plain",
            TokenKind::Keyword => "tok-kw",
            TokenKind::Type => "tok-type",
            TokenKind::Macro => "tok-macro",
            TokenKind::String => "tok-str",
            TokenKind::Char => "tok-str",
            TokenKind::Comment => "tok-cmt",
            TokenKind::Number => "tok-num",
            TokenKind::Lifetime => "tok-life",
            TokenKind::Attribute => "tok-attr",
            TokenKind::Function => "tok-fn",
            TokenKind::Punct => "tok-punct",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
    "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];

const BUILTIN_TYPES: &[&str] = &[
    "bool", "char", "str", "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64",
    "u128", "usize", "f32", "f64", "String", "Vec", "Option", "Result", "Some", "None", "Ok",
    "Err", "Box", "Copy", "Clone", "Debug", "Display", "Default",
];

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident_continue(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

pub fn tokenize_rust(source: &str) -> Vec<Token> {
    let chars: Vec<char> = source.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut out = Vec::new();

    while i < len {
        let c = chars[i];

        // Whitespace
        if c.is_whitespace() {
            let start = i;
            while i < len && chars[i].is_whitespace() {
                i += 1;
            }
            out.push(Token {
                kind: TokenKind::Plain,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Line comment // or doc comment ///
        if c == '/' && i + 1 < len && chars[i + 1] == '/' {
            let start = i;
            while i < len && chars[i] != '\n' {
                i += 1;
            }
            out.push(Token {
                kind: TokenKind::Comment,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Block comment /* ... */ (supports nesting)
        if c == '/' && i + 1 < len && chars[i + 1] == '*' {
            let start = i;
            let mut depth = 1;
            i += 2;
            while i < len && depth > 0 {
                if chars[i] == '/' && i + 1 < len && chars[i + 1] == '*' {
                    depth += 1;
                    i += 2;
                } else if chars[i] == '*' && i + 1 < len && chars[i + 1] == '/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            out.push(Token {
                kind: TokenKind::Comment,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Attribute #[...] or #![...]
        if c == '#'
            && ((i + 1 < len && chars[i + 1] == '[')
                || (i + 2 < len && chars[i + 1] == '!' && chars[i + 2] == '['))
        {
            let start = i;
            let mut depth = 0;
            while i < len {
                if chars[i] == '[' {
                    depth += 1;
                } else if chars[i] == ']' {
                    depth -= 1;
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                    continue;
                }
                i += 1;
            }
            out.push(Token {
                kind: TokenKind::Attribute,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Byte string / byte char literal b"..." or b'...'
        if c == 'b' && i + 1 < len && (chars[i + 1] == '"' || chars[i + 1] == '\'') {
            let quote = chars[i + 1];
            let start = i;
            i += 2;
            while i < len {
                if chars[i] == '\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if chars[i] == quote {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(Token {
                kind: if quote == '"' {
                    TokenKind::String
                } else {
                    TokenKind::Char
                },
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Raw string r#"..."# or r"..."
        if c == 'r' && i + 1 < len && (chars[i + 1] == '"' || chars[i + 1] == '#') {
            let start = i;
            let mut j = i + 1;
            let mut hashes = 0;
            while j < len && chars[j] == '#' {
                hashes += 1;
                j += 1;
            }
            if j < len && chars[j] == '"' {
                j += 1;
                while j < len {
                    if chars[j] == '"' {
                        let mut k = j + 1;
                        let mut matched = 0;
                        while matched < hashes && k < len && chars[k] == '#' {
                            matched += 1;
                            k += 1;
                        }
                        if matched == hashes {
                            j = k;
                            break;
                        }
                    }
                    j += 1;
                }
                i = j;
                out.push(Token {
                    kind: TokenKind::String,
                    text: chars[start..i].iter().collect(),
                });
                continue;
            }
        }

        // Normal string "..."
        if c == '"' {
            let start = i;
            i += 1;
            while i < len {
                if chars[i] == '\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if chars[i] == '"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            out.push(Token {
                kind: TokenKind::String,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Char literal or lifetime
        if c == '\'' {
            let start = i;
            // Check for escaped char '\n' or simple char 'a'
            if i + 2 < len && chars[i + 1] == '\\' {
                i += 2;
                while i < len && chars[i] != '\'' && chars[i] != '\n' {
                    i += 1;
                }
                if i < len && chars[i] == '\'' {
                    i += 1;
                }
                out.push(Token {
                    kind: TokenKind::Char,
                    text: chars[start..i].iter().collect(),
                });
                continue;
            } else if i + 2 < len && chars[i + 2] == '\'' {
                i += 3;
                out.push(Token {
                    kind: TokenKind::Char,
                    text: chars[start..i].iter().collect(),
                });
                continue;
            } else if i + 1 < len && is_ident_start(chars[i + 1]) {
                i += 1;
                while i < len && is_ident_continue(chars[i]) {
                    i += 1;
                }
                out.push(Token {
                    kind: TokenKind::Lifetime,
                    text: chars[start..i].iter().collect(),
                });
                continue;
            }
        }

        // Numbers
        if c.is_ascii_digit() {
            let start = i;
            i += 1;
            while i < len {
                let ch = chars[i];
                if ch.is_ascii_alphanumeric() || ch == '_' {
                    i += 1;
                } else if ch == '.'
                    && i + 1 < len
                    && chars[i + 1].is_ascii_digit()
                    && (i + 1 >= len || chars[i + 1] != '.')
                {
                    i += 1;
                } else {
                    break;
                }
            }
            out.push(Token {
                kind: TokenKind::Number,
                text: chars[start..i].iter().collect(),
            });
            continue;
        }

        // Identifiers, keywords, types, macros, functions
        if is_ident_start(c) {
            let start = i;
            while i < len && is_ident_continue(chars[i]) {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();

            if i < len && chars[i] == '!' {
                i += 1;
                let mut macro_text = word;
                macro_text.push('!');
                out.push(Token {
                    kind: TokenKind::Macro,
                    text: macro_text,
                });
            } else if KEYWORDS.contains(&word.as_str()) {
                out.push(Token {
                    kind: TokenKind::Keyword,
                    text: word,
                });
            } else if BUILTIN_TYPES.contains(&word.as_str()) {
                out.push(Token {
                    kind: TokenKind::Type,
                    text: word,
                });
            } else if i < len && chars[i] == '(' {
                out.push(Token {
                    kind: TokenKind::Function,
                    text: word,
                });
            } else if word.chars().next().is_some_and(|ch| ch.is_ascii_uppercase()) {
                out.push(Token {
                    kind: TokenKind::Type,
                    text: word,
                });
            } else {
                out.push(Token {
                    kind: TokenKind::Plain,
                    text: word,
                });
            }
            continue;
        }

        // Multi-char punctuation
        if i + 1 < len {
            let pair = (c, chars[i + 1]);
            if matches!(
                pair,
                ('-', '>')
                    | ('=', '>')
                    | (':', ':')
                    | ('.', '.')
                    | ('=', '=')
                    | ('!', '=')
                    | ('<', '=')
                    | ('>', '=')
                    | ('&', '&')
                    | ('|', '|')
                    | ('+', '=')
                    | ('-', '=')
                    | ('*', '=')
                    | ('/', '=')
            ) {
                let text: String = chars[i..i + 2].iter().collect();
                i += 2;
                out.push(Token {
                    kind: TokenKind::Punct,
                    text,
                });
                continue;
            }
        }

        // Single punctuation
        out.push(Token {
            kind: TokenKind::Punct,
            text: c.to_string(),
        });
        i += 1;
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_preserves_exact_source_bytes_for_cursor_alignment() {
        let sample = "/// Doc comment\n#[derive(Debug)]\nfn main() {\n    /* nested /* block */ */\n    let s: &'static str = r#\"raw\"#;\n    let b = b'R';\n    let c = '🦀';\n    println!(\"{s} {b} {c} {}\", 3.14_f64);\n}\n";
        let tokens = tokenize_rust(sample);
        let reconstructed: String = tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(reconstructed, sample);
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Macro && t.text == "println!"));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Keyword && t.text == "fn"));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Lifetime && t.text == "'static"));
        assert!(tokens.iter().any(|t| t.kind == TokenKind::Attribute && t.text == "#[derive(Debug)]"));
    }
}
