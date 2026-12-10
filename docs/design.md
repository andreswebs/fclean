# Design decisions

These decisions shape what `fclean` does. Each was chosen deliberately; change
one only knowingly, and update this file when you do.

| Topic       | Decision                                                                     | Reason                                                                                             |
| ----------- | ---------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Scope       | Free-form directory names, with an optional sibling-marker guard             | The caller decides what is removable; the guard keeps a name like `target` safe                    |
| Grammar     | Targets positional, `--root` repeatable, defaulting to the current directory | Matches `fd` and `rg`                                                                              |
| Deletion    | Dry run by default, `--apply` deletes, no confirmation prompt                | One deliberate flag, the same in scripts and terminals                                             |
| Broad roots | `/` and the home directory refused without `--force`                         | A typo there costs the most                                                                        |
| Excludes    | Gitignore syntax, pruned from the walk, negation rejected                    | A bare word for the common case, an anchored path for the precise one; an exclude can only protect |
| Case        | Excludes case-insensitive; targets and markers case-sensitive                | Each errs in its safe direction                                                                    |
| Markers     | Compared against the parent's listing, and must be files                     | A case-insensitive filesystem must not loosen a marker match                                       |
| Links       | Never followed, never a candidate                                            | Deletion stays inside the tree that was named                                                      |
| Filesystems | The walk stays on each root's filesystem                                     | Never reach into a mounted volume by accident                                                      |
| Sizes       | Measured by default as disk usage, `--no-size` to skip                       | "How much" is the question a dry run answers                                                       |
| Failures    | Continue, report each, exit 1                                                | Deletions are independent of each other                                                            |
| Output      | `du`-style lines on standard output, everything else on standard error       | Familiar and pipeable                                                                              |
| Persistence | A standing exclude file only                                                 | Persist what protects, never what deletes                                                          |
| Filters     | None beyond name, marker and exclude                                         | Keeps the model to three concepts                                                                  |

## Target rules

- A name or marker that is empty, `.`, `..`, or contains `/` is a usage
  error.
- The same name given both bare and with markers is a usage error.
- The same name given twice with markers has its marker lists merged.
- A directory whose name contains `:` cannot be targeted.

## Root rules

- Roots are canonicalised before the walk.
- A root inside another root is dropped, so nothing is visited twice.

## Not included

These were considered and left out. They are the likely first additions if a
need appears:

- JSON output.
- A size floor such as `--larger-than`.
- An age filter. "Recently used" is a heuristic that can be wrong both ways.
- Glob target names, presets, moving to trash, an interactive prompt.
