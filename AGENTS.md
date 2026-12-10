# AGENTS.md

`fclean` is a Rust command that finds directories by name and deletes them to
reclaim disk space, built as a library with a thin command-line driver.

## Rules

- Never run `fclean --apply` against a real directory tree. Exercise deletion
  only through the test suite, which works in temporary directories.
- Never let a test read the real home directory or exclude file. Build every
  command through the test sandbox, which sets `HOME` and `XDG_CONFIG_HOME`.
- Do not weaken a safety default without the maintainer's explicit approval:
  dry run without `--apply`, the refusal of `/` and the home directory, no
  negated excludes, case-sensitive targets with case-insensitive excludes,
  symbolic links never followed or matched, staying on one filesystem, and
  targets never read from configuration.
- The library must not mention command-line flags, print, or decide exit
  codes. Return a typed `Error` and let the binary word it.
- Write behaviour changes test first, through the public interface: the
  binary or the library's exported items, never private functions.
- Documentation must not reference paths outside this repository.

## Commands

```sh
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo test
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps
```

All four must pass before a change is done. Use the latest stable Rust and
the latest release of each dependency.

## Read when needed

- [docs/architecture.md](docs/architecture.md): read before changing code, to
  know whether a change belongs in the library or the binary and which module
  owns it.
- [docs/design.md](docs/design.md): read before changing what a run selects,
  deletes or prints, or any option, so the change keeps the recorded
  decisions or knowingly revisits one.
- [docs/testing.md](docs/testing.md): read before writing or changing a test.
