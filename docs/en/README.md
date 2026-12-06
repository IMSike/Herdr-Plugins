# Documentation

**English** · [Français](../fr/README.md)

## Plugins

| Page | Contents |
|---|---|
| [links](plugins/links.md) | Opens dx's path links on a ctrl+click: preview or tree, File Explorer or the file's program; `links.toml`, the open types and the Danger settings; requirements |
| [menu](plugins/menu.md) | `Tools` pane above the file explorer, or popup menu, that starts a tool (lazygit, gh-dash, VS Code…); its entries and settings, `menu.toml`; updating Herdr, opening the settings, recovering a session |
| [sidebar](plugins/sidebar.md) | Workspace → agents tree with CPU, memory and shells, as sidebar tokens; the rows to add to `config.toml`, `sidebar.toml` |

## Contributing

| Page | Contents |
|---|---|
| [Adding a plugin](adding-plugins.md) | Layout, crate, manifest, code rules, trying it, tests and docs |
| [Architecture decisions](adr/) | [0001](adr/0001-rust-cargo-workspace.md) Rust, one repository, one Cargo workspace · [0002](adr/0002-plugin-versions.md) plugin versions and updates · [0003](adr/0003-menu-bar-above-explorer.md) the menu as a pane above the file explorer · [0004](adr/0004-plugin-settings.md) plugin settings · [0005](adr/0005-herdr-update-entry.md) updating Herdr from the menu · [0006](adr/0006-threshold-colors.md) threshold colors · [0007](adr/0007-state-per-session.md) state per Herdr session · [0008](adr/0008-prebuilt-binaries.md) prebuilt binaries · [0009](adr/0009-new-version-check.md) showing new versions · [0010](adr/0010-session-recovery.md) recovering a session from Herdr's snapshots · [0011](adr/0011-tool-actions.md) an action per tool · [0012](adr/0012-link-dispatch.md) opening dx's path links · [0013](adr/0013-new-plugins-of-a-repository.md) offering the new plugins of a repository · [0014](adr/0014-pane-job-objects.md) Windows job objects per pane |

See also the [contributing guide](../../CONTRIBUTING.md).
