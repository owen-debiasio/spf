# spf Roadmap

> [!IMPORTANT]  
> Last updated: `December 20, 2026 @ 10:09 AM EST`

Here's an idea list that I've thrown together of things I want to add/change
over time. These are only IDEAS and are not guaranteed to be implemented.

Related:

- [TODO list](todo.md)
- [SPF Changelog](changes.md)

## Work in progress

These are some features that are currently being worked on. Things may be
delayed, removed, or added to the list.

<!-- markdownlint-disable MD013 -->

| Feature                                                                         | Priority  | Due Date (version) |
| ------------------------------------------------------------------------------- | --------- | ------------------ |
| Restructure and clean up codebase                                               | Low       | v1.0.0             |
| Use `Path` and `Pathbuf` instead of using paths as strings in libraries and cli | Undecided | v1.0.0             |
| Add a `.toml` configuration system for spf cli                                  | Undecided | v1.0.0             |

<!-- markdownlint-enable MD013 -->

## List of Proposed Features

This is an ambitious list of features I want to add to spf. Entries can be
dropped out of the list at any point.

> [!NOTE]  
> If the entry due date is `NaN`, this means that it is not guaranteed, and are
> more likely drop out of the list at any point.

<!-- markdownlint-disable MD013 -->

| Feature                                                                                       | Priority  | Due Date (version) |
| --------------------------------------------------------------------------------------------- | --------- | ------------------ |
| Implement custom spf errors (via something like `error.rs`) for libraries, `anyhow` for CLI   | Undecided | v1.0.0             |
| Unit Tests (via `cargo test`)                                                                 | Undecided | v1.0.0             |
| Ability to install packages through a remote repository using a remote package installer tool | Undecided | v1.0.0             |
| Make the spf libraries, remote package installer, and the cli separate workspaces             | Undecided | v1.0.0             |
| Pull Request/Issue templates for Github repository                                            | Undecided | v1.0.0             |
| Rewrite and create new documentation in [the docs directory](./docs/)                         | Undecided | v1.0.0             |
| Remote package repository support (Ubuntu PPA, AUR, Cargo)                                    | NaN       | NaN                |
| Intel x86_64 and M-series Apple Silicon (aarch64) MacOS support                               | NaN       | NaN                |
| GUI Package install tool (GTK4)                                                               | NaN       | NaN                |
| Make a spf local package installer and a package retriever (like apt and dpkg)                | NaN       | NaN                |

<!-- markdownlint-enable MD013 -->
