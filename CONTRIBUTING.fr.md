# Contribuer

[English](CONTRIBUTING.md) · **Français**

## Pour commencer

Prérequis : Git, [Herdr](https://herdr.dev) 0.9.5 ou plus récent, le toolchain Rust, 1.95 ou plus récent ([rustup](https://rustup.rs)) et, sous Windows, les Build Tools de Visual Studio avec la charge de travail C++.

```sh
git clone https://github.com/IMSike/Herdr-Plugins.git
cd Herdr-Plugins
git config core.hooksPath .githooks                 # vérifie les messages de commit en local
cargo fmt --all --check                             # mise en forme
cargo clippy --locked --all-targets -- -D warnings  # lints
cargo test --locked                                 # les tests de chaque crate
sh scripts/plugins-for.test.sh                      # les plugins que les workflows compilent pour chaque système
```

Le workflow [Plugins](.github/workflows/validate.yml) lance les mêmes vérifications sous Linux et Windows à chaque push sur `main` ou `dev` et pour chaque pull request, et vérifie que le workspace compile avec Rust 1.95, la plus ancienne version qu'il déclare (`rust-version`) : relevez les deux ensemble.

Un plugin en développement est lié plutôt qu'installé : `herdr plugin link <chemin absolu du dossier du plugin>`. La liaison ne lance aucune étape de build : compilez-le d'abord vous-même ; `herdr plugin unlink <id-du-plugin>` le retire sans toucher aux fichiers. Lisez d'abord [Ajouter un plugin](docs/fr/adding-plugins.md).

## Principes

- **Discret par défaut** : un plugin ne bloque ni ne ralentit jamais Herdr ou les agents ; un échec est journalisé, jamais affiché en fenêtre modale (seul un outil que l'utilisateur vient d'ouvrir, dans son propre popup, peut afficher pourquoi il a échoué et attendre une touche).
- **Herdr d'abord** : ce que la configuration, les raccourcis natifs ou les popups de Herdr savent faire n'est pas un plugin.
- **Aucun secret, aucune donnée personnelle, aucun chemin propre à une machine** dans le dépôt.
- **Documenté** : chaque fonctionnalité est expliquée (ce qu'elle affiche ou fait, implications, comment la désactiver), dans les deux langues.

## Conventions de code

- Rust, édition 2024, formaté par `cargo fmt`, sans avertissement de `cargo clippy`.
- Chaque plugin est une crate du workspace Cargo racine, dans son propre dossier avec son `herdr-plugin.toml` ; le code partagé par plusieurs plugins vit dans `crates/` ([ADR 0001](docs/fr/adr/0001-rust-cargo-workspace.md)).
- La logique pure (mise en forme, calculs) dans des modules à part, sans entrées-sorties, testés seuls.
- Pas d'`unsafe`, à trois exceptions près : l'appel de la sidebar à `GetSystemTimes` de Windows (`sidebar/src/machine.rs`), les temps CPU de la machine et l'horloge de chaque part de CPU, qu'aucune dépendance ne donne aussi précisément sans ralentir chaque passage ; l'appel de herdr-api à `CancelIoEx` de Windows (`crates/herdr-api/src/socket.rs`), qui met fin à une lecture du pipe de Herdr à laquelle Herdr ne répond pas, ce que la bibliothèque standard ne sait pas faire ; et les job objects de la sidebar (`sidebar/src/jobs.rs`, et `sidebar/src/jobs/scenarios.rs`, les tests qui jouent de vrais arbres de processus avec et sans eux), qui gardent dans les chiffres d'un pane ses processus dont le parent s'est terminé ([ADR 0014](docs/fr/adr/0014-pane-job-objects.md)), et qu'aucune crate sûre ne sait nommer, imbriquer ni confier à un autre processus. Tout le reste passe par une crate sûre (`sysinfo`, la bibliothèque standard).
- Identifiants et commentaires en anglais ; textes affichés à l'utilisateur en français pour l'instant, sauf les noms des entrées intégrées du menu (Disk, Settings), d'où viennent leurs touches (`d`, `s`).
- Encodage : UTF-8 sans BOM, LF. Imposé par `.gitattributes` et `.editorconfig`.

## Documentation

La documentation existe en **anglais** (`docs/en/`) et en **français** (`docs/fr/`), avec les mêmes noms de fichiers. Tout changement de comportement met à jour la documentation **dans le même commit**, dans **les deux langues**.

## Messages de commit

Les messages de commit et les titres de pull request suivent la [convention Angular](https://github.com/angular/angular/blob/main/contributing-docs/commit-message-guidelines.md) :

```
<type>(<portée>): <sujet>
```

| Type | Usage |
|---|---|
| `feat` | Nouvelle fonctionnalité (nouveau plugin, nouvelle fonctionnalité d'un plugin) |
| `fix` | Correction de bug |
| `docs` | Documentation seule |
| `refactor` | Changement de code qui ne corrige pas de bug et n'ajoute pas de fonctionnalité |
| `perf` | Amélioration des performances |
| `test` | Tests seuls |
| `build` | Build, dépendances, outillage |
| `ci` | Workflows GitHub Actions |
| `revert` | Annule un commit précédent |

Portées : le nom du plugin (`links`, `menu`, `sidebar`), `herdr-api` pour la seule crate partagée, `repo` pour le reste (documentation, workflows, un changement de la crate partagée avec ses utilisateurs dans les plugins). Un module de la crate partagée propre à un plugin, comme `herdr_api::links` (que le menu lit aussi), reste la crate partagée : `herdr-api` quand il change seul, la documentation du changement comprise, `repo` avec du code des plugins. Le commit qui crée un plugin garde la portée de ce plugin, même s'il change aussi la crate partagée. Le sujet est à l'impératif, en minuscules, sans point final. Un commit = un changement cohérent, sur un seul plugin.

Le hook `.githooks/commit-msg` et le workflow [Commit messages](.github/workflows/commit-lint.yml) vérifient le type et la portée.

## Versions

Chaque push sur `main` (direct ou pull request fusionnée) reçoit un tag et une release du workflow [Version](.github/workflows/release.yml), selon le [versionnage sémantique](https://semver.org/lang/fr/) :

| Commits depuis la dernière version | Incrément |
|---|---|
| au moins un `feat` | mineure : `0.1.0` → `0.2.0` |
| autre chose | correctif : `0.1.0` → `0.1.1` |
| décision du mainteneur seulement | majeure : lancer le workflow à la main avec `major` |

La première version est `v0.0.0`. Pas de changelog pour l'instant. Le workflow ne commite rien : chaque `herdr-plugin.toml` garde `version = "0.0.0"`, que Herdr exige mais n'utilise pas ([ADR 0002](docs/fr/adr/0002-plugin-versions.md)).

Chaque release porte les binaires de tous les plugins et leurs `SHA256SUMS`, que l'étape de build des plugins télécharge : ceux que le workflow [Plugins](.github/workflows/validate.yml) a compilés sur `dev` pour le même commit, ou compilés par le workflow de release (une pull request fusionnée). La release n'est publiée, et son tag posé, qu'une fois tous les binaires joints ([ADR 0008](docs/fr/adr/0008-prebuilt-binaries.md)).

## Pull requests

1. Partir de `main`.
2. Les vérifications ci-dessus passent, et le changement a été essayé avec le plugin lié dans Herdr.
3. Documentation à jour dans les deux langues.
4. Titre conforme à la convention de commit (il devient le message de commit au squash merge).

## Licence

En contribuant, vous acceptez que vos contributions soient publiées sous la [licence MIT](LICENSE).
