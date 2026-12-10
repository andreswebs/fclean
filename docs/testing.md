# Testing

Tests describe behaviour through public interfaces, so they survive
refactoring. Work test first: one failing test, the least code that passes
it, then the next.

## Where tests live

| File                        | Exercises                                                                                                                        |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `tests/cli.rs`              | The built binary: arguments, output, exit codes, files on disk. Most behaviour is tested here.                                   |
| `tests/plan.rs`             | The library's exported items, for behaviour the binary cannot show directly, such as typed errors and the plan-then-apply split. |
| Unit tests in `src/size.rs` | Pure formatting with many edge cases.                                                                                            |

Prefer `tests/cli.rs` for anything a user can observe. Add a unit test only
for a pure function with edge cases that would be tedious to reach through the
binary.

## The sandbox

Every test in `tests/cli.rs` builds its command through `Sandbox`. It creates a
temporary tree with separate `home`, `config` and `work` directories, runs the
binary from `work`, and points `HOME` and `XDG_CONFIG_HOME` at the sandbox.
This keeps the real home directory and exclude file out of every run.

The sandbox's base path is canonicalised, because macOS reaches temporary
directories through a symbolic link and `fclean` prints canonical paths.

## Conventions

- Name a test after the behaviour it checks, as a sentence.
- Assert on exact standard output where it matters; it is the stable
  interface.
- Tests that change permissions restore them before asserting, so a failed
  assertion does not leave an undeletable temporary directory.
- Unix-only behaviour (permissions, symbolic links) sits in the
  `#[cfg(unix)]` module.

## Not covered by tests

- The progress line and colour, which appear only on a terminal.
- `--cross-filesystems`, which needs a second mounted filesystem.
- Windows.

Check these by hand when changing them.
