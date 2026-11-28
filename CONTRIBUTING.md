# Contributing

**English** · [Français](CONTRIBUTING.fr.md)

## Getting started

Requirements: Git, [Herdr](https://herdr.dev) 0.9.5 or later, the Rust toolchain, 1.95 or later ([rustup](https://rustup.rs)) and, on Windows, the Visual Studio Build Tools with the C++ workload.

```sh
git clone https://github.com/IMSike/Herdr-Plugins.git
cd Herdr-Plugins
git config core.hooksPath .githooks                 # checks commit messages locally
cargo fmt --all --check                             # formatting
cargo clippy --locked --all-targets -- -D warnings  # lints
cargo test --locked                                 # the tests of every crate
sh scripts/plugins-for.test.sh                      # the plugins the workflows build for each system
```

The [Plugins](.github/workflows/validate.yml) workflow runs the same checks on Linux and Windows for each push to `main` or `dev` and each pull request, and checks that the workspace compiles with Rust 1.95, the oldest version it declares (`rust-version`): raise both together.

A plugin under development is linked rather than installed: `herdr plugin link <absolute path to the plugin folder>`. Linking runs no build step, so build it yourself first; `herdr plugin unlink <plugin-id>` removes it and leaves the files alone. Read [Adding a plugin](docs/en/adding-plugins.md) first.

## Principles

- **Quiet by default**: a plugin never blocks or slows Herdr or the agents; a failure is logged, never shown as a modal (only a tool the user has just opened, in its own popup, may show why it failed and wait for a key).
- **Herdr first**: what Herdr's configuration, native keybindings or popups can do is not a plugin.
- **No secrets, no personal data, no machine-specific paths** in the repository.
- **Documented**: each feature explained (what it shows or does, implications, how to turn it off), in both languages.

## Code conventions

- Rust, edition 2024, formatted by `cargo fmt`, with `cargo clippy` clean.
- Each plugin is a crate of the root Cargo workspace, in its own folder with its `herdr-plugin.toml`; code shared by several plugins lives in `crates/` ([ADR 0001](docs/en/adr/0001-rust-cargo-workspace.md)).
- Pure logic (formatting, computations) in modules of its own, without I/O, tested on their own.
- No `unsafe`, with three exceptions: the sidebar's call to Windows' `GetSystemTimes` (`sidebar/src/machine.rs`), the machine's CPU times and the clock of every CPU share, which no dependency gives as precisely without slowing each run; herdr-api's call to Windows' `CancelIoEx` (`crates/herdr-api/src/socket.rs`), which ends a read of Herdr's pipe that Herdr does not answer, which the standard library cannot do; and the sidebar's job objects (`sidebar/src/jobs.rs`, and `sidebar/src/jobs/scenarios.rs`, the tests that play real process trees with them and without), which keep in a pane's figures its processes whose parent ended ([ADR 0014](docs/en/adr/0014-pane-job-objects.md)), and which no safe crate names, nests or hands over to another process. Anything else goes through a safe crate (`sysinfo`, the standard library).
- Identifiers and comments in English; user-facing text in French for now, except the names of the menu's built-in entries (Disk, Settings), which their keys (`d`, `s`) come from.
- Encoding: UTF-8 without BOM, LF. Enforced by `.gitattributes` and `.editorconfig`.

## Documentation

The documentation exists in **English** (`docs/en/`) and **French** (`docs/fr/`), with the same file names. Any change in behavior updates the documentation **in the same commit**, in **both languages**.

## Commit messages

Commit messages and pull request titles follow the [Angular convention](https://github.com/angular/angular/blob/main/contributing-docs/commit-message-guidelines.md):

```
<type>(<scope>): <subject>
```

| Type | Use |
|---|---|
| `feat` | New feature (new plugin, new feature of a plugin) |
| `fix` | Bug fix |
| `docs` | Documentation only |
| `refactor` | Code change that neither fixes a bug nor adds a feature |
| `perf` | Performance improvement |
| `test` | Tests only |
| `build` | Build, dependencies, tooling |
| `ci` | GitHub Actions workflows |
| `revert` | Reverts a previous commit |

Scopes: the plugin's name (`links`, `menu`, `sidebar`), `herdr-api` for the shared crate alone, `repo` for the rest (documentation, workflows, a change of the shared crate with its users in the plugins). A module of the shared crate that belongs to one plugin, as `herdr_api::links` (which the menu reads too), is still the shared crate: `herdr-api` when it changes alone, the documentation of the change included, `repo` with code of the plugins. The commit that creates a plugin keeps that plugin's scope, even when it changes the shared crate too. The subject is in the imperative, lowercase, without a final period. One commit = one coherent change, about one plugin.

The `.githooks/commit-msg` hook and the [Commit messages](.github/workflows/commit-lint.yml) workflow check the type and the scope.

## Versions

Each push to `main` (direct or merged pull request) is tagged and released by the [Version](.github/workflows/release.yml) workflow, following [semantic versioning](https://semver.org):

| Commits since the last version | Bump |
|---|---|
| at least one `feat` | minor: `0.1.0` → `0.2.0` |
| anything else | patch: `0.1.0` → `0.1.1` |
| maintainer's decision only | major: run the workflow manually with `major` |

The first version is `v0.0.0`. There is no changelog for now. The workflow commits nothing: every `herdr-plugin.toml` keeps `version = "0.0.0"`, which Herdr requires but does not use ([ADR 0002](docs/en/adr/0002-plugin-versions.md)).

Each release carries every plugin's binaries and their `SHA256SUMS`, which the plugins' build step downloads: those the [Plugins](.github/workflows/validate.yml) workflow built on `dev` for the same commit, or built by the release workflow (a merged pull request). The release is published, and its tag made, only once every binary is attached ([ADR 0008](docs/en/adr/0008-prebuilt-binaries.md)).

## Pull requests

1. Branch from `main`.
2. The checks above pass, and the change was tried with the plugin linked in Herdr.
3. Documentation updated in both languages.
4. Title following the commit convention (it becomes the commit message on squash merge).

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
