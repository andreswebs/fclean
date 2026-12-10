# Architecture

One package holds a library and a binary. The binary parses arguments, builds
the library's `Options`, and turns the result into output and an exit code.
Everything that decides what is selected or deleted lives in the library.

The library's interface is internal to this project and may change in any
release. Its crate documentation says so; keep it that way until a real
consumer exists.

## Flow

1. The binary builds `Options` from the arguments and the standing exclude
   file.
2. `Plan::new` merges the targets, resolves the roots, walks them, and
   measures the candidates if asked. It deletes nothing.
3. A dry run prints the plan. `Plan::apply` deletes each candidate in order
   and hands every outcome to a callback, which prints or reports it.

## Library modules

| Module       | Owns                                                                                                    |
| ------------ | ------------------------------------------------------------------------------------------------------- |
| `lib.rs`     | The exported items and nothing else.                                                                    |
| `error.rs`   | `Error` and its messages. Messages describe the problem, never a flag to fix it.                        |
| `plan.rs`    | `Options`, `Plan`, `Candidate`, `Progress`: orchestration, measuring in parallel, sort order, deletion. |
| `select.rs`  | Target parsing and merging, root resolution and the broad-root guard, the walk.                         |
| `exclude.rs` | `Excludes`: pattern validation, the exclude file format, matching relative to a root.                   |
| `measure.rs` | Disk usage of a tree, counted as `du` does.                                                             |

## Binary modules

| Module      | Owns                                                                                                                         |
| ----------- | ---------------------------------------------------------------------------------------------------------------------------- |
| `main.rs`   | Building `Options`, locating the exclude file, the output lines, the summary, exit codes, and the advice attached to errors. |
| `cli.rs`    | The clap definition and the help text, examples included.                                                                    |
| `report.rs` | Standard error: progress line, colour, notes, errors.                                                                        |
| `size.rs`   | Human-readable sizes.                                                                                                        |

## Where a change goes

- New selection or deletion behaviour: the library, with a matching field on
  `Options` if it is configurable.
- New wording, a new flag, or a new advice line: the binary.
- Environment lookups (`HOME`, `XDG_CONFIG_HOME`, `NO_COLOR`) stay in the
  binary. The library receives their results as values, which keeps it
  testable without touching the environment.
