use std::fs;
use std::process::Command;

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
