# jsonfmt

[![Release](https://img.shields.io/github/v/release/XRen78/jsonfmt?style=flat-square&color=58a6ff)](https://github.com/XRen78/jsonfmt/releases)
[![License: MIT](https://img.shields.io/badge/license-MIT-green?style=flat-square)](./LICENSE)
[![Rust](https://img.shields.io/badge/Rust-zero--deps-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)

**Zero-dependency Rust CLI** to format, minify, validate, query by dot-path, and structurally diff JSON files.

```text
$ jsonfmt diff staging.json prod.json
$.database.pool_size: ~ 10 -> 50
$.features.beta: - true
$.tls.enabled: + true

$ jsonfmt get users.0.email data.json --raw
ada@example.com
```

## Installation

Download from [Releases](https://github.com/XRen78/jsonfmt/releases) or install from source:

```bash
cargo install --git https://github.com/XRen78/jsonfmt
```

## Commands

```bash
jsonfmt format data.json --sort-keys --indent 2
jsonfmt minify data.json --write
jsonfmt format data.json --check --sort-keys --indent 2
jsonfmt minify data.json --check
jsonfmt check config.json
jsonfmt get server.port config.json
jsonfmt diff config.a.json config.b.json
```

### Check formatting without changing files

`format --check` and `minify --check` compare the input byte for byte with the
command's normal output, including the final newline and any formatting options.
They never write to the file or to stdout. Exit status is **0** for an exact match,
**1** for different formatting or invalid JSON, and **2** for usage or I/O errors.
These flags cannot be combined with `--write`. Omit the file name or use `-` to
check stdin. The standalone `jsonfmt check` command still checks syntax only.

## License

MIT — see [LICENSE](./LICENSE).
