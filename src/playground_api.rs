use crate::curriculum::GradingRule;
use gloo_net::http::Request;
use serde::{Deserialize, Serialize};

pub const PLAYGROUND_EXECUTE_URL: &str = "https://play.rust-lang.org/execute";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaygroundRequest {
    pub channel: &'static str,
    pub mode: &'static str,
    pub edition: &'static str,
    pub crate_type: &'static str,
    pub tests: bool,
    pub code: String,
    pub backtrace: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PlaygroundResponse {
    pub success: bool,
    #[serde(default)]
    pub stdout: String,
    #[serde(default)]
    pub stderr: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ExecutionError {
    NetworkOrCors(String),
    RateLimited(String),
    HttpStatus(u16, String),
}

impl ExecutionError {
    pub fn message(&self) -> String {
        match self {
            ExecutionError::NetworkOrCors(m) => {
                format!("Could not reach Rust Playground (offline or blocked): {m}")
            }
            ExecutionError::RateLimited(m) => {
                format!("Rust Playground is temporarily rate-limiting requests: {m}")
            }
            ExecutionError::HttpStatus(code, m) => {
                format!("Rust Playground returned HTTP {code}: {m}")
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct GradeResult {
    pub passed: bool,
    pub summary: String,
    pub stdout: String,
    pub stderr: String,
}

pub async fn execute_rust_2024(code: String, tests: bool) -> Result<PlaygroundResponse, ExecutionError> {
    let payload = PlaygroundRequest {
        channel: "stable",
        mode: "debug",
        edition: "2024",
        crate_type: "bin",
        tests,
        code,
        backtrace: false,
    };

    let req = Request::post(PLAYGROUND_EXECUTE_URL)
        .header("Content-Type", "application/json")
        .json(&payload)
        .map_err(|e| ExecutionError::NetworkOrCors(e.to_string()))?;

    let resp = req
        .send()
        .await
        .map_err(|e| ExecutionError::NetworkOrCors(e.to_string()))?;

    let status = resp.status();
    if status == 429 {
        return Err(ExecutionError::RateLimited(
            "Too many requests. Wait a moment or open directly in Rust Playground.".to_string(),
        ));
    }
    if !(200..300).contains(&status) {
        let body = resp.text().await.unwrap_or_default();
        return Err(ExecutionError::HttpStatus(status, body));
    }

    resp.json::<PlaygroundResponse>()
        .await
        .map_err(|e| ExecutionError::NetworkOrCors(format!("Malformed response: {e}")))
}

pub async fn run_and_grade(user_code: &str, rule: &GradingRule) -> Result<GradeResult, ExecutionError> {
    match rule {
        GradingRule::ExpectedStdout { expected, trim } => {
            let res = execute_rust_2024(user_code.to_string(), false).await?;
            if !res.success {
                return Ok(GradeResult {
                    passed: false,
                    summary: "Compilation or runtime error — check the rustc output below and try again!".to_string(),
                    stdout: res.stdout,
                    stderr: res.stderr,
                });
            }
            let actual = if *trim { res.stdout.trim() } else { res.stdout.as_str() };
            let exp = if *trim { expected.trim() } else { *expected };
            if actual == exp {
                Ok(GradeResult {
                    passed: true,
                    summary: "Compiles cleanly on Rust 2024 and matches expected output!".to_string(),
                    stdout: res.stdout,
                    stderr: res.stderr,
                })
            } else {
                Ok(GradeResult {
                    passed: false,
                    summary: format!(
                        "Your code compiled, but stdout didn't match.\nExpected:\n{exp}\n\nActual:\n{actual}"
                    ),
                    stdout: res.stdout,
                    stderr: res.stderr,
                })
            }
        }
        GradingRule::StdoutContains { required } => {
            let res = execute_rust_2024(user_code.to_string(), false).await?;
            if !res.success {
                return Ok(GradeResult {
                    passed: false,
                    summary: "Compilation or runtime error — check rustc's message below!".to_string(),
                    stdout: res.stdout,
                    stderr: res.stderr,
                });
            }
            let missing: Vec<&str> = required
                .iter()
                .copied()
                .filter(|needle| !res.stdout.contains(needle))
                .collect();
            if missing.is_empty() {
                Ok(GradeResult {
                    passed: true,
                    summary: "Compiled cleanly and produced all expected output!".to_string(),
                    stdout: res.stdout,
                    stderr: res.stderr,
                })
            } else {
                Ok(GradeResult {
                    passed: false,
                    summary: format!(
                        "Your code compiled, but stdout was missing: {}",
                        missing.join(", ")
                    ),
                    stdout: res.stdout,
                    stderr: res.stderr,
                })
            }
        }
        GradingRule::HiddenTests {
            test_harness,
            expected_stdout,
        } => {
            // Step 1: Run user code normally so they see real stdout (and check expected_stdout if provided)
            let run_res = execute_rust_2024(user_code.to_string(), false).await?;
            if !run_res.success {
                return Ok(GradeResult {
                    passed: false,
                    summary: "Your code has a compiler or runtime error. Read rustc's diagnostic below!".to_string(),
                    stdout: run_res.stdout,
                    stderr: run_res.stderr,
                });
            }

            if let Some(exp) = expected_stdout
                && run_res.stdout.trim() != exp.trim()
            {
                return Ok(GradeResult {
                    passed: false,
                    summary: format!(
                        "Program output didn't match.\nExpected: {}\nActual: {}",
                        exp.trim(),
                        run_res.stdout.trim()
                    ),
                    stdout: run_res.stdout,
                    stderr: run_res.stderr,
                });
            }

            // Step 2: Run hidden #[cfg(test)] harness
            let combined = format!("{user_code}\n\n{test_harness}");
            let test_res = execute_rust_2024(combined, true).await?;
            if test_res.success {
                Ok(GradeResult {
                    passed: true,
                    summary: "All hidden Rust 2024 unit tests passed!".to_string(),
                    stdout: run_res.stdout,
                    stderr: run_res.stderr,
                })
            } else {
                Ok(GradeResult {
                    passed: false,
                    summary: "Your code ran, but one or more automated verification tests failed. Check the test output below:".to_string(),
                    stdout: if !test_res.stdout.is_empty() {
                        test_res.stdout
                    } else {
                        run_res.stdout
                    },
                    stderr: test_res.stderr,
                })
            }
        }
    }
}

/// Builds a URL that opens the user's code directly in the official Rust Playground (Edition 2024).
pub fn open_in_playground_url(code: &str) -> String {
    let encoded: String = js_sys::encode_uri_component(code)
        .as_string()
        .unwrap_or_default();
    format!("https://play.rust-lang.org/?version=stable&mode=debug&edition=2024&code={encoded}")
}
