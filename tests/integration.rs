use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_jsonfmt")
}

#[test]
fn format_query_and_diff_work_end_to_end() {
    let dir = std::env::temp_dir().join(format!("jsonfmt_test_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();

    let a = dir.join("a.json");
    let b = dir.join("b.json");
    fs::write(&a, r#"{"b":2,"a":{"users":[{"name":"Ada"}]}}"#).unwrap();
    fs::write(&b, r#"{"b":3,"a":{"users":[{"name":"Ada"}]},"c":true}"#).unwrap();

    // 1. format with --sort-keys
    let fmt = Command::new(bin())
        .args(["format", a.to_str().unwrap(), "--sort-keys"])
        .output()
        .unwrap();
    assert!(fmt.status.success());
    let fmt_out = String::from_utf8_lossy(&fmt.stdout);
    assert!(fmt_out.find("\"a\"").unwrap() < fmt_out.find("\"b\"").unwrap());

    // 2. get nested path --raw
    let get = Command::new(bin())
        .args(["get", "a.users.0.name", a.to_str().unwrap(), "--raw"])
        .output()
        .unwrap();
    assert!(get.status.success());
    assert_eq!(String::from_utf8_lossy(&get.stdout).trim(), "Ada");

    // 3. structural diff
    let diff = Command::new(bin())
        .args(["diff", a.to_str().unwrap(), b.to_str().unwrap()])
        .output()
        .unwrap();
    assert_eq!(diff.status.code(), Some(1));
    let diff_out = String::from_utf8_lossy(&diff.stdout);
    assert!(diff_out.contains("$.b: ~ 2 -> 3"));
    assert!(diff_out.contains("$.c: + true"));

    let _ = fs::remove_dir_all(&dir);
}

fn run_stdin(args: &[&str], input: &[u8]) -> Output {
    let mut child = Command::new(bin())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(input).unwrap();
    child.wait_with_output().unwrap()
}

fn assert_style_check(result: Output, code: i32, error: &str) {
    assert_eq!(
        result.status.code(),
        Some(code),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&result.stderr);
    if error.is_empty() {
        assert!(stderr.is_empty());
    } else {
        assert!(stderr.contains(error), "{stderr}");
    }
}

#[test]
fn format_check_honors_sorting_and_custom_indent() {
    let args = ["format", "--check", "--sort-keys", "--indent", "4", "-"];
    assert_style_check(run_stdin(&args, b"{\n    \"a\": 1,\n    \"b\": 2\n}\n"), 0, "");
    for input in [
        &b"{\n    \"b\": 2,\n    \"a\": 1\n}\n"[..],
        &b"{\n  \"a\": 1,\n  \"b\": 2\n}\n"[..],
    ] {
        assert_style_check(run_stdin(&args, input), 1, "Formatting differs");
    }
}

#[test]
fn minify_check_compares_exact_output_and_rejects_invalid_json() {
    let args = ["minify", "--check"];
    assert_style_check(run_stdin(&args, b"{\"a\":1}\n"), 0, "");
    for input in [
        &b"{\"a\": 1}\n"[..],
        &b"{\"a\":1}"[..],
        &b"{\"a\":1}\r\n"[..],
    ] {
        assert_style_check(run_stdin(&args, input), 1, "Formatting differs");
    }
    assert_style_check(run_stdin(&args, b"{\"a\":}\n"), 1, "Invalid JSON");
    assert_style_check(run_stdin(&args, b"\"\xff\"\n"), 1, "Invalid JSON");
}

#[test]
fn file_style_check_never_writes_and_rejects_conflict_before_reading() {
    let dir = std::env::temp_dir().join(format!("jsonfmt_style_check_{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let content = b"{ \"a\": 1 }\n";
    fs::write(dir.join("input.json"), content).unwrap();

    let run = |args: &[&str]| {
        Command::new(bin())
            .args(args)
            .current_dir(&dir)
            .output()
            .unwrap()
    };

    let mismatch = run(&["minify", "--check", "input.json"]);
    let conflict = run(&["format", "--check", "-w", "missing.json"]);
    let missing = run(&["format", "--check", "missing.json"]);
    let after = fs::read(dir.join("input.json")).unwrap();
    fs::remove_dir_all(&dir).unwrap();

    assert_style_check(mismatch, 1, "Formatting differs");
    assert_style_check(conflict, 2, "--check cannot be combined with --write");
    assert_style_check(missing, 2, "Failed to read");
    assert_eq!(after.as_slice(), content);
}
