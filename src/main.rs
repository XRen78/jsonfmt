use jsonfmt::diff::diff_values;
use jsonfmt::parser::{parse, Value};
use jsonfmt::render::{to_minified, to_pretty};
use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => {
            println!("jsonfmt {}", VERSION);
            ExitCode::SUCCESS
        }
        "format" | "fmt" => run_format(&args[1..], false),
        "minify" | "min" => run_format(&args[1..], true),
        "check" => run_check(&args[1..]),
        "get" => run_get(&args[1..]),
        "diff" => run_diff(&args[1..]),
        other => {
            eprintln!("Unknown command '{}'. Run 'jsonfmt --help'.", other);
            ExitCode::from(2)
        }
    }
}

fn read_input(path: Option<&str>) -> Result<String, (io::ErrorKind, String)> {
    match path {
        Some("-") | None => {
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| (e.kind(), format!("Failed to read stdin: {}", e)))?;
            Ok(buf)
        }
        Some(p) => fs::read_to_string(p)
            .map_err(|e| (e.kind(), format!("Failed to read '{}': {}", p, e))),
    }
}

fn run_format(args: &[String], minify: bool) -> ExitCode {
    let mut file: Option<String> = None;
    let mut indent: usize = 2;
    let mut sort_keys = false;
    let mut write_in_place = false;
    let mut check_only = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--indent" | "-i" => {
                i += 1;
                let Some(v) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                    eprintln!("Invalid integer for --indent");
                    return ExitCode::from(2);
                };
                indent = v;
            }
            "--sort-keys" | "-s" => sort_keys = true,
            "--write" | "-w" => write_in_place = true,
            "--check" => check_only = true,
            "-" => file = None,
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag '{}'", flag);
                return ExitCode::from(2);
            }
            p => file = Some(p.to_string()),
        }
        i += 1;
    }

    if check_only && write_in_place {
        eprintln!("--check cannot be combined with --write");
        return ExitCode::from(2);
    }

    let raw = match read_input(file.as_deref()) {
        Ok(s) => s,
        Err((io::ErrorKind::InvalidData, e)) if check_only => {
            eprintln!("Invalid JSON: {}", e);
            return ExitCode::from(1);
        }
        Err((_, e)) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };

    let mut val = match parse(&raw) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Invalid JSON: {}", e);
            return ExitCode::from(1);
        }
    };

    if sort_keys {
        val.sort_keys();
    }

    let rendered = if minify {
        format!("{}\n", to_minified(&val))
    } else {
        to_pretty(&val, indent)
    };

    if check_only {
        if raw == rendered {
            return ExitCode::SUCCESS;
        }
        match file.as_deref() {
            Some(p) => eprintln!("Formatting differs: '{}'", p),
            None => eprintln!("Formatting differs: stdin"),
        }
        return ExitCode::from(1);
    }

    if write_in_place {
        let Some(ref p) = file else {
            eprintln!("--write requires an input file path");
            return ExitCode::from(2);
        };
        if let Err(e) = fs::write(p, rendered) {
            eprintln!("Failed to write '{}': {}", p, e);
            return ExitCode::from(2);
        }
    } else {
        print!("{}", rendered);
    }

    ExitCode::SUCCESS
}

fn run_check(args: &[String]) -> ExitCode {
    let path = args.first().map(String::as_str);
    let raw = match read_input(path) {
        Ok(s) => s,
        Err((_, e)) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    match parse(&raw) {
        Ok(_) => {
            println!("Valid JSON");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("Invalid JSON: {}", e);
            ExitCode::from(1)
        }
    }
}

fn run_get(args: &[String]) -> ExitCode {
    let Some(query_path) = args.first() else {
        eprintln!("Usage: jsonfmt get <dot.path> [FILE] [--raw]");
        return ExitCode::from(2);
    };
    let mut file: Option<&str> = None;
    let mut raw_str = false;

    for a in &args[1..] {
        match a.as_str() {
            "--raw" | "-r" => raw_str = true,
            "-" => file = None,
            p => file = Some(p),
        }
    }

    let input = match read_input(file) {
        Ok(s) => s,
        Err((_, e)) => {
            eprintln!("{}", e);
            return ExitCode::from(2);
        }
    };
    let val = match parse(&input) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Invalid JSON: {}", e);
            return ExitCode::from(1);
        }
    };

    match val.query(query_path) {
        Some(Value::String(s)) if raw_str => {
            println!("{}", s);
            ExitCode::SUCCESS
        }
        Some(found) => {
            print!("{}", to_pretty(found, 2));
            ExitCode::SUCCESS
        }
        None => {
            eprintln!("Path '{}' not found", query_path);
            ExitCode::from(1)
        }
    }
}

fn run_diff(args: &[String]) -> ExitCode {
    if args.len() != 2 {
        eprintln!("Usage: jsonfmt diff <fileA.json> <fileB.json>");
        return ExitCode::from(2);
    }
    let a = match fs::read_to_string(&args[0]).and_then(|s| parse(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to load '{}': {}", args[0], e);
            return ExitCode::from(2);
        }
    };
    let b = match fs::read_to_string(&args[1]).and_then(|s| parse(&s).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("Failed to load '{}': {}", args[1], e);
            return ExitCode::from(2);
        }
    };

    let diffs = diff_values(&a, &b);
    if diffs.is_empty() {
        println!("No structural differences.");
        ExitCode::SUCCESS
    } else {
        for d in &diffs {
            println!("{}: {}", d.path, d.message);
        }
        ExitCode::from(1)
    }
}

fn print_help() {
    println!(
        r#"jsonfmt {} — Zero-dependency JSON formatter, minifier, validator, query & diff CLI.

USAGE:
  jsonfmt <COMMAND> [OPTIONS]

COMMANDS:
  format [FILE]          Pretty-print JSON (--indent N, --sort-keys, --write or --check)
  minify [FILE]          Minify JSON (--sort-keys, --write or --check)
  check [FILE]           Validate JSON syntax (exit 0 if valid, 1 if invalid)
  get <PATH> [FILE]      Query a value by dot-path (e.g. users.0.name) [--raw]
  diff <A> <B>           Structural diff between two JSON files

FORMAT CHECKS:
  Use format --check or minify --check to compare without writing.
  Omit FILE or use - to read stdin.
  Exit 0 if unchanged, 1 if formatting differs or JSON is invalid, 2 on usage or I/O errors."#,
        VERSION
    );
}
