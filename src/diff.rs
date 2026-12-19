use crate::parser::Value;
use crate::render::to_minified;
use std::collections::BTreeSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffEntry {
    pub path: String,
    pub message: String,
}

pub fn diff_values(left: &Value, right: &Value) -> Vec<DiffEntry> {
    let mut out = Vec::new();
    walk("$", left, right, &mut out);
    out
}

fn walk(path: &str, left: &Value, right: &Value, out: &mut Vec<DiffEntry>) {
    match (left, right) {
        (Value::Object(l), Value::Object(r)) => {
            let mut keys = BTreeSet::new();
            for (k, _) in l {
                keys.insert(k.as_str());
            }
            for (k, _) in r {
                keys.insert(k.as_str());
            }
            for k in keys {
                let child_path = format!("{}.{}", path, k);
                let lv = l.iter().find(|(lk, _)| lk == k).map(|(_, v)| v);
                let rv = r.iter().find(|(rk, _)| rk == k).map(|(_, v)| v);
                match (lv, rv) {
                    (None, Some(v)) => out.push(DiffEntry {
                        path: child_path,
                        message: format!("+ {}", to_minified(v)),
                    }),
                    (Some(v), None) => out.push(DiffEntry {
                        path: child_path,
                        message: format!("- {}", to_minified(v)),
                    }),
                    (Some(a), Some(b)) => walk(&child_path, a, b, out),
                    (None, None) => {}
                }
            }
        }
        (Value::Array(l), Value::Array(r)) => {
            let max_len = l.len().max(r.len());
            for i in 0..max_len {
                let child_path = format!("{}[{}]", path, i);
                match (l.get(i), r.get(i)) {
                    (None, Some(v)) => out.push(DiffEntry {
                        path: child_path,
                        message: format!("+ {}", to_minified(v)),
                    }),
                    (Some(v), None) => out.push(DiffEntry {
                        path: child_path,
                        message: format!("- {}", to_minified(v)),
                    }),
                    (Some(a), Some(b)) => walk(&child_path, a, b, out),
                    (None, None) => {}
                }
            }
        }
        (a, b) if a != b => {
            out.push(DiffEntry {
                path: path.to_string(),
                message: format!("~ {} -> {}", to_minified(a), to_minified(b)),
            });
        }
        _ => {}
    }
}
