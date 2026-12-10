# fclean

Find directories by name and delete them to reclaim disk space.

`fclean` is meant for regenerable build output such as `node_modules`,
`.venv`, `.terraform` and Cargo `target` directories. It knows nothing about
ecosystems: you name what to remove and what to leave alone. Nothing is
deleted unless you pass `--apply`.

```console
$ fclean -r ~/programs node_modules .venv target:Cargo.toml
3.4G    /home/me/programs/infra/live/.venv
1.1G    /home/me/programs/app/node_modules
212M    /home/me/programs/tool/target
fclean: 3 directories, 4.7G would be freed
fclean: dry run, re-run with --apply to delete
```

## Install

`fclean` builds with the latest stable Rust toolchain.

```sh
cargo install --path .
```

## Usage

```text
fclean [OPTIONS] <TARGET>...
```

List what would be removed, largest first:

```sh
fclean node_modules
```

Delete it:

```sh
fclean node_modules --apply
```

Several kinds under one tree, keeping one project:

```sh
fclean -r ~/programs -e legacy .terraform node_modules .venv
```

### Targets

A target is `NAME` or `NAME:MARKER[,MARKER...]`.

- `NAME` is a directory name, matched exactly and case-sensitively.
- With markers, a directory matches only if a file with one of the marker
  names sits beside it. `target:Cargo.toml,pom.xml` matches a `target`
  directory next to a Cargo or Maven manifest, and leaves any other directory
  called `target` alone.

### Options

| Option                      | Meaning                                                     |
| --------------------------- | ----------------------------------------------------------- |
| `-r`, `--root <DIR>`        | Tree to search. Repeatable. Default: the current directory. |
| `-e`, `--exclude <PATTERN>` | Leave matching directories untouched. Repeatable.           |
| `--no-exclude-file`         | Ignore the standing exclude file.                           |
| `--apply`                   | Delete the directories listed.                              |
| `--no-size`                 | Do not measure the directories.                             |
| `--cross-filesystems`       | Descend into other filesystems mounted under a root.        |
| `--force`                   | Allow `/` or the home directory as a root.                  |

### Excludes

Exclude patterns use gitignore syntax and ignore case:

- A pattern without a slash matches a directory name at any depth:
  `-e legacy` protects every directory named `legacy`, `Legacy` included.
- A pattern with a slash is anchored to the root: `-e work/legacy` protects
  only that subtree.
- Negated patterns (`!pattern`) are rejected. An exclude can only protect.

An excluded directory is skipped with everything beneath it, and wins over a
target that also matches it.

Patterns you always want applied go in
`${XDG_CONFIG_HOME:-~/.config}/fclean/exclude`, one per line, with `#` for
comments. The file can only protect directories; targets and roots are always
typed on the command line, so what a run removes is always visible there.

## Behaviour

- **Dry run by default.** Without `--apply`, the run only lists.
- **Matches are not descended into.** A `node_modules` inside another is
  covered by the outer one.
- **Symbolic links are never followed or deleted.**
- **The walk stays on each root's filesystem** unless `--cross-filesystems`
  is given.
- **Broad roots are refused.** `/` and your home directory need `--force`,
  including when they are the current directory.
- **Failures do not stop the run.** Each one is reported, the rest still
  proceed, and the exit status says so.

## Output

Standard output carries only the list: size, a tab, and the path, largest
first, in the same format as `du`. With `--no-size` it is the path alone, in
path order. With `--apply` a line is printed once its directory is gone, so
the output is a record of what was removed.

Progress, the summary, hints and errors go to standard error. Colour is used
there only on a terminal, and never when `NO_COLOR` is set.

## Exit status

| Code | Meaning                                                      |
| ---- | ------------------------------------------------------------ |
| 0    | Completed, including a dry run and a run that found nothing. |
| 1    | At least one directory could not be read or deleted.         |
| 2    | Usage error: bad option, target, pattern or root.            |

## Development

See [AGENTS.md](AGENTS.md) for the commands, and [docs/](docs/) for the
design and the test conventions.

## Authors

**Andre Silva** - [@andreswebs](https://github.com/andreswebs)

## License

This project is licensed under the [GPL-3.0-or-later](LICENSE).
