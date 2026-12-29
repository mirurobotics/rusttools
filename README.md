# rusttools

Miru's custom Rust linter, the Rust counterpart of [gotools](https://github.com/mirurobotics/gotools)' lint rules.

## Usage

The crate builds one binary, `lint-imports`. Consuming repos install it pinned to a commit and run it on their sources:

```sh
cargo install --quiet --locked --git https://github.com/mirurobotics/rusttools --rev <sha> lint-imports
lint-imports --path src --config rusttools.toml
```

Inside this repo, `cargo run -- <flags>` runs the same binary.

| Flag | Default | Purpose |
| --- | --- | --- |
| `--path <dir>` | | Files to check for imports, `funclen`, `filelen`, `funcorder`, `nestdepth`, `todoissue`, `varname`, `namelen`, `errfmt`, `mutableglobal`, `funccomment`, `privdoc`, `docrestate`, `doclen`, `straycomment`, `commentedcode`, `genericname`, `retvals` and `mapkey` |
| `--fix` | off | Rewrite import blocks in place |
| `--config <file>` | nearest `rusttools.toml` in or above the working directory | Import group labels, internal crates and excluded rules |
| `--funclen-threshold <n>` | 30 | Max code lines per function, tests included; a multi-line struct, array or `vec!` literal counts as one unless it contains a block, match or closure; macro arguments are parsed and inspected in statement and expression position; 0 disables |
| `--filelen-threshold <n>` | 300 | Max code lines per file, tests included; 0 disables |
| `--nestdepth-threshold <n>` | 2 | Max nested control-flow blocks (`if`/`else`, `match`, loops) in a function or closure body, tests included: `else if`, match arms and `let`-`else` add no depth, plain `else` contents count like the then-branch, and closures and `async` blocks start at depth 0; 0 disables |
| `--doclen-threshold <n>` | 1 | Max prose lines per doc comment outside function bodies; an item's doc comments count together; blank first and last lines are not counted; 0 disables |
| `--doclen-module-threshold <n>` | 20 | Max prose lines per inner (`//!`) doc comment of a file or `mod`; 0 disables |
| `--assert-paths <dir>...` | | Test files to check for `field-by-field-assert` |
| `--assert-threshold <n>` | 4 | Field asserts on one receiver that trigger it |

To turn rules off for the whole repo, list them in `rusttools.toml` by the name shown in brackets in their diagnostics; an excluded rule reports nothing, and an unknown name is an error. Import checks can't be excluded.

```toml
exclude = ["funccomment", "varname"]
```

To suppress a rule:

- `funclen`: put `// lint:allow(funclen)` on the line with the `fn` keyword (or a closure's opening `|`), or on the line directly above it.
- `filelen`: put `// lint:allow(filelen)` on the file's first line.
- `funcorder`: put `// lint:allow(funcorder)` on the line with the `fn` keyword, or on the line directly above it. The function is then neither reported nor counted as a caller.
- `nestdepth`: put `// lint:allow(nestdepth)` on the reported `if`, `match` or loop line, or on the line directly above it.
- `todoissue`: put `// lint:allow(todoissue)` in the same run of comment lines as the `TODO` or `FIXME`, written in the same style (`//`, `///` or `//!`).
- `varname`: put `// lint:allow(varname)` on the line that declares the short name, or on the line directly above it.
- `namelen`: put `// lint:allow(namelen)` on the line that declares the long name, or on the line directly above it.
- `errfmt`: put `// lint:allow(errfmt)` on the line where the error string starts, or on the line directly above it.
- `mutableglobal`: put `// lint:allow(mutableglobal)` on the line that declares the `static`, or on the line directly above it.
- `funccomment`: put `// lint:allow(funccomment)` on a line of the same run of whole-line comments, or inside the trailing comment itself. A run of whole-line comments is reported once. `lint:allow` markers and comments that start with `SAFETY:` are never reported.
- `privdoc`: put `// lint:allow(privdoc)` on the line where the doc comment starts, or on the line directly above it. A doc comment on an item outside the exported API is reported. An item must be plain `pub`, as `pub(crate)` and other restricted visibilities count as private, and a field's struct must be `pub` too. Enum variants and trait items follow their enum or trait, and impl items their own visibility, so trait impl items are always reported, and so is clap help text on a private type. A file's own `//!` docs, docs inside function bodies, and `impl` blocks, `macro_rules!`, `use` and `extern` items are skipped.
- `docrestate`: put `// lint:allow(docrestate)` on the line directly above the doc comment. An outer doc comment (`///` or `/** */`) outside function bodies on a function, method, struct, enum, union, trait, type alias, constant, static, module, associated item, named field or variant is reported when, apart from filler words such as `the` or `returns`, it only repeats the item's name or the words in it. Text with quotes, backticks or standalone symbols such as `+` or `[]` is never reported.
- `doclen`: put `// lint:allow(doclen)` on the line directly above the doc comment.
- `straycomment`: put `// lint:allow(straycomment)` on a line of the same run of whole-line comments. A run of whole-line comments outside function bodies is reported once, at its first comment that isn't a `lint:allow` marker, unless it comes before the file's first token or sits directly above code. Doc comments and attributes count as code, so a comment after a file's `//!` docs is not a header; a shebang and a closing `}`, `)` or `]` don't. Comments on a line with code and doc comments are never reported. Comments inside function bodies are left to `funccomment`, except bodies inside macro invocations such as `macro_rules!`, which syn doesn't parse.
- `commentedcode`: put `// lint:allow(commentedcode)` on a line of the same run of whole-line comments. Only plain `//` and `/* */` comments on their own lines are checked, and a run is reported once: at its first non-blank line when the whole run is Rust code, otherwise at its first unindented `//` line that starts code, alone or with the lines below it, so indented examples in prose are skipped. Code is items, `let`s, control flow and expressions ending in `;`; a bare expression such as `foo()` or `x.y` is not. A `lint:allow` marker for another rule splits the run, but a run of whole-line comments is still reported only once.
- `genericname`: put `// lint:allow(genericname)` on the line that declares the module, or on the line directly above it; for a package, put it on the first line of `src/lib.rs`, or of `src/main.rs` without a `lib.rs`. A module or package is reported when its whole name is `util`, `utils`, `helper`, `helpers`, `common` or `misc`, so `string_utils` is not. A package's name is the `[package]` `name` in the `Cargo.toml` beside `src`.
- `retvals`: put `// lint:allow(retvals)` on the line with the `fn` keyword, or on the line directly above it. A function, inherent method or trait declaration's method is reported when it returns a non-empty tuple, directly or inside `Result` or `Option`, `(T, bool)` included. Collections, iterators and futures of tuples count as one value. Methods in `impl Trait for` blocks and closures are not reported.
- `mapkey`: put `// lint:allow(mapkey)` on the line that names the map type, or on the line directly above it. A `HashMap` or `BTreeMap` written with a built-in key, such as `HashMap<String, _>` or `BTreeMap<&str, _>`, is reported; an alias such as `type DeviceID = String` is enough to pass. Built-ins are `String`, `str`, `char`, `bool`, integers and floats, also behind references. Sets, tuple keys, other map types, inferred key types and code inside macros are not reported.
- `field-by-field-assert`: put `// lint:allow(field-by-field-assert)` anywhere from the line with the test body's opening brace through the line with its closing brace.

Two subcommands gate test coverage, run from the repo root with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) installed. Each directory under `src` with measured files is a module, and its region coverage counts only the files directly in it. Its minimum is the first line of its `.covgate` file, in percent, or `min_coverage` in `rusttools.toml` without one. cargo-llvm-cov leaves `tests.rs` and `*_tests.rs` files and `tests/` directories out of the report, so they are not modules. Files with a `// Code generated ... DO NOT EDIT.` line at the top, below nothing but `//` comments and blank lines, don't count either, and a directory with nothing left to count needs no `.covgate`:

- `lint-imports covgate` runs the tests once and fails if any module is below its minimum, or if a `.covgate` is below `min_coverage`. Unless `--no-tightness` is set, it also fails when a `.covgate` minimum lags coverage by more than `--tightness-tolerance`.
- `lint-imports covratchet` raises each `.covgate` minimum to the module's current coverage, writing a `.covgate` for modules without one that meet `min_coverage`, and never lowers a minimum.

`min_coverage` is a top-level key from 80 (the default) to 100, read from the nearest `rusttools.toml` in or above the working directory. No module can be exempt: one that is short needs tests.

Both subcommands run `cargo llvm-cov --json --manifest-path Cargo.toml` and append every argument after the first `--` verbatim, so `lint-imports covgate -- --package app -- --skip slow::` passes `--package app` to cargo-llvm-cov and `--skip slow::` to the test binaries.

| Flag | Default | Purpose |
| --- | --- | --- |
| `--no-tightness` | off | Don't fail `covgate` when a `.covgate` minimum lags coverage |
| `--tightness-tolerance <percent>` | 0.5 | Max gap in percentage points between coverage and a `.covgate` minimum |

`lint-imports lint` runs the whole Rust lint suite from the repo root, with [cargo-machete](https://github.com/bnjbvr/cargo-machete) and [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) installed: the custom linter above, `cargo fmt`, `cargo machete`, `cargo audit`, `cargo clippy --no-deps --all-targets` with warnings denied, and a second `cargo clippy` pass that [bans panics](#panics) outside tests. It runs every step even after one fails, prints how long each took, and fails naming the steps that failed. By default it fixes what it can: the custom linter runs as with `--fix`, `cargo fmt` rewrites files, and `cargo clippy --fix --allow-dirty --all-targets` runs before the clippy checks. If one clippy command fails, those after it are skipped. It also takes the custom linter's `--config`, `--assert-paths` and threshold flags.

| Flag | Default | Purpose |
| --- | --- | --- |
| `--path <dir>` | `[lint]` `path`, else `src` | Directory the custom linter checks, like the top-level `--path` |
| `--assert-paths <dir>...` | `[lint]` `assert_paths` | Test files to check for `field-by-field-assert` |
| `--no-fix` | off | Check without fixing, as CI does: `cargo fmt -- --check` and no `--fix` |

In the config file, the `[lint]` table holds the defaults above, and `packages` limits `cargo fmt` and `cargo clippy` to those packages with `--package`; `cargo machete` and `cargo audit` still cover the whole workspace. An unknown key in the file is an error. When the config file found or given can't be read or parsed, or excludes an unknown rule, both commands fail before checking anything.

```toml
[lint]
path = "app"
assert_paths = ["app"]
packages = ["app"]
```

## Panics

`lint-imports lint` denies these clippy lints in libraries, binaries and build scripts, but not in tests, benches or examples: `panic`, `unreachable`, `todo`, `unimplemented`, `unwrap_used`, `expect_used`, `indexing_slicing` and `string_slice`. Return an error, or use `get` and match on the `Option`.

It denies `disallowed_macros` there too. To ban `assert!`, `assert_eq!`, `assert_ne!` and their `debug_` forms, copy `disallowed-macros` from [`clippy.toml`](clippy.toml) into the consuming repo and set `disallowed_macros = "allow"` in its `[lints.clippy]`, so tests can still assert.

If a panic is the only right behavior, put `#[expect(clippy::<lint>, reason = "...")]` on the smallest item that needs it.

## Rules covered by clippy and rustc

Some gotools rules already exist in clippy or rustc, so rusttools doesn't reimplement them. rusttools enforces them on itself; copy the `[lints.rust]` and `[lints.clippy]` tables from its [`Cargo.toml`](Cargo.toml) and its [`clippy.toml`](clippy.toml) into each consuming repo. In a workspace, put them under `[workspace.lints.rust]` and `[workspace.lints.clippy]` in the root manifest and add `lints.workspace = true` to each member; cargo ignores a `[lints]` table in a virtual manifest.

| gotools rule | Lint |
| --- | --- |
| `paramcount` | `too_many_arguments` |
| `nofmt` | `print_stdout`, `print_stderr`, `dbg_macro` |

rustfmt covers gotools' `collapse`, `funcsig` and `funcinline`, and `linelen` only in part: it leaves long string literals, comments and some macro bodies unbroken.
