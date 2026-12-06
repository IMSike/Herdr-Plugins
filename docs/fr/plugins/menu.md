# menu

[English](../../en/plugins/menu.md) · **Français**

Lance un outil (lazygit, gh-dash, VS Code…) d'un clic ou d'une touche, met à jour Herdr et les plugins installés depuis GitHub, règle les plugins, et récupère les panes et les agents qu'une session a perdus. Dans un onglet qui affiche l'explorateur de fichiers de [herdr-explorer](https://github.com/gcaudan/herdr-explorer), le menu est un petit pane `Tools` au-dessus de lui, dans sa colonne : une ligne d'icônes, le nom de celle sous la souris, et le CPU et la mémoire de Herdr et de la machine. Ailleurs, c'est un petit popup. Les outils en terminal s'ouvrent dans un grand popup au-dessus du workspace courant ; les onglets et les panes restent tels quels derrière, et quitter l'outil ferme le popup.

```
   󰊢    󰊤    󰨞    󰋊    󰄪    󰚰    󰒓
                btop
       2% 3,1G · 󰍹 10% 22,4G
```

## Installation

```sh
herdr plugin install IMSike/Herdr-Plugins/menu
```

Liez ensuite une touche à son action dans le `config.toml` de Herdr :

```toml
[[keys.command]]
key = "prefix+space"
type = "plugin_action"
command = "imsike.menu.open"
description = "menu des outils"
```

lazygit, gh-dash, VS Code et btop ont aussi chacun leur propre action, `imsike.menu.lazygit`, `imsike.menu.gh-dash`, `imsike.menu.vscode` et `imsike.menu.btop`, qui lance l'outil directement, sans le menu, comme le ferait le menu en popup : dans le même popup, dans le même dossier (voir [`cwd`](#entrées)), avec le même message d'erreur. L'action lance l'entrée de `menu.toml` qui porte le même libellé (`lazygit`, `gh-dash`, `VS Code`, `btop`, sans tenir compte de la casse), l'entrée intégrée quand `menu.toml` n'en a pas ; renommer l'entrée ramène donc l'action à l'entrée intégrée. Aucune touche ne leur est liée par défaut :

```toml
[[keys.command]]
key = "prefix+l"
type = "plugin_action"
command = "imsike.menu.lazygit"
description = "lazygit"
```

Herdr lie lui-même certaines touches (`prefix+l` déplace le focus sur le pane de droite, `prefix+c` crée un onglet, `prefix+b` masque la sidebar…) : donnez une autre touche à son action, ou `""` pour la libérer, dans la section `[keys]` (`herdr --default-config` les liste).

Les icônes sont des glyphes [Nerd Font](https://www.nerdfonts.com) : sans Nerd Font dans le terminal, elles s'affichent comme des blancs ou des carrés.

## Utilisation

**Avec l'explorateur.** Le pane `Tools` s'ouvre avec l'explorateur, quelle que soit la façon dont il s'ouvre (`prefix+f`, ouverture automatique dans un nouvel onglet), et se ferme avec lui. Cliquez sur une icône, ou tapez la touche de l'entrée quand le pane a le focus ; le survol affiche l'entrée en jaune. Un outil qui ne peut pas démarrer affiche pourquoi en rouge, sous les icônes, pendant 5 secondes. Un double-clic, ou une touche maintenue, lance l'entrée une seule fois. Seuls `prefix+space`, qui ferme le pane et le rouvre, et la fermeture de l'explorateur ferment le pane : aucune touche tapée dans le pane (Échap, `q`, Ctrl+C) ne le ferme, pour qu'une touche Échap de trop ne le fasse pas disparaître. Pour que l'explorateur, lui aussi, ne se ferme plus que par `prefix+f`, retirez les touches de son action `close` dans son `keys.json` (`{ "explorer": { "close": [] } }`, voir [sa documentation](https://github.com/gcaudan/herdr-explorer/blob/main/docs/configuration.md)) ; Échap ferme toujours la preview.

Les icônes tiennent sur une ligne ; la ligne du dessous affiche le nom de l'icône sous la souris, et rien sinon.

Sous les icônes, le CPU et la mémoire des processus de Herdr (son serveur et tout ce qu'il lance, panes de tous les workspaces compris, pas seulement ceux du workspace affiché), puis de la machine, tels que la [sidebar](sidebar.md) les mesure, en gras, affichés de deux façons, selon `totals` :

- `line` (par défaut) : une ligne, `2% 3,1G · 󰍹 10% 22,4G`.
- `bars` : quatre lignes, `CPU :`, `RAM :`, `CPU 󰍹 :`, `RAM 󰍹 :`, chacune avec une barre aussi large que le pane le permet, puis sa valeur. Une barre fine (`━━━━╸────`) se remplit, par demi-case, de la part de la machine (mémoire de Herdr : de la mémoire de la machine), chaque case dans la couleur que prend sa place dans un dégradé du vert au rouge passant par les [seuils](sidebar.md#couleurs-par-seuil) de son chiffre ; sa partie vide est teintée, en atténué, de la couleur de la zone de chaque seuil, si bien que la barre montre à quelle distance est le seuil suivant. La part de CPU de Herdr manque au premier passage de la sidebar : sa barre reste vide, avec `–`.

Avec les couleurs par seuil de la sidebar (`colors = true` dans `sidebar.toml`), chaque chiffre est vert, jaune, orange ou rouge selon ses seuils. Sans la sidebar, ou quand ses chiffres ont plus de 30 secondes, les lignes restent vides. Le pane demande 2 lignes, pour ses icônes et le nom en dessous, plus celles de ses totaux (1 ou 4).

**Sans l'explorateur.** `prefix+space` ouvre le menu en popup, titré du nom du dossier du workspace. Choisissez une entrée par sa touche, par les flèches (ou `j`/`k`) et Entrée, ou d'un clic. Échap, `q` ou Ctrl+C ferme le menu. La touche propre à une entrée l'emporte sur `j`, `k` et `q`. L'entrée **Disk** n'appartient qu'au pane `Tools` : le menu en popup l'omet.

Un outil en terminal démarre dans le dossier du workspace (ou celui d'un terminal, voir plus bas), dans un popup de 95 % du terminal. Quand il ne peut pas démarrer ou se termine en erreur, le popup affiche pourquoi et attend Entrée. Un programme qui a sa propre fenêtre (VS Code) démarre directement, sans popup, et continue de tourner quand le menu ou le pane `Tools` se ferme.

## Entrées

Sans configuration, le menu propose :

| Touche | Entrée | Commande |
|---|---|---|
| `l` | lazygit | `lazygit` |
| `g` | gh-dash | `gh dash` (l'extension [gh-dash](https://github.com/dlvhdr/gh-dash) de la CLI GitHub) |
| `c` | VS Code | `code .` : le dossier du workspace dans VS Code |
| `d` | Disk | action intégrée `disk` : les chiffres du dossier du workspace, voir [plus bas](#entrées-intégrées) |
| `b` | btop | `btop` (sous Windows, `btop4win` quand seul lui est dans le `PATH`) : le moniteur système [btop](https://github.com/aristocratos/btop) (CPU, mémoire, disques, réseau, processus) |
| `s` | Settings | action intégrée `settings` : l'écran des réglages, qui met aussi à jour Herdr et les plugins installés depuis GitHub, en vert quand l'un d'eux a une nouvelle version, voir [plus bas](#entrées-intégrées) |

Le plugin n'installe aucun de ces outils. Un outil absent ouvre tout de même son popup, qui affiche `« btop » introuvable dans le PATH : installez-le, ou changez sa commande dans menu.toml` et attend Entrée. btop s'installe avec le gestionnaire de paquets du système (`apt install btop`, `brew install btop`…) ; sous Windows, c'est [btop4win](https://github.com/aristocratos/btop4win) (`winget install aristocratos.btop4win`, ou `scoop install btop`). Scoop l'installe sous le nom `btop` ; winget aussi quand il peut créer ce lien (mode développeur ou administrateur), et sinon met son dossier dans le `PATH`, où il s'appelle `btop4win`. L'entrée lance `btop`, ou `btop4win` quand seul lui est dans le `PATH` ; Herdr voit un `PATH` modifié par une installation une fois redémarré.

Pour choisir les vôtres, écrivez `menu.toml` dans le dossier de configuration du plugin (`herdr plugin config-dir imsike.menu` l'affiche ; l'écran des réglages le crée, avec tous les réglages en commentaire, la première fois qu'il en enregistre un ou qu'il ouvre les fichiers). Ses entrées remplacent toutes les entrées intégrées ; un fichier sans entrée les garde :

```toml
[[entries]]
key = "l"                 # un caractère
label = "lazygit"
command = ["lazygit"]     # programme et arguments, lancés sans shell
icon = "󰊢"                # facultatif : un glyphe Nerd Font ; la touche sinon

[[entries]]
key = "b"
label = "btop"
command = ["btop"]
cwd = "pane"              # "workspace" (par défaut) ou "pane", voir plus bas

[[entries]]
key = "c"
label = "VS Code"
command = ["code", "."]
popup = false             # un programme avec sa propre fenêtre : pas de popup

[[entries]]
key = "u"
label = "Update"
action = "update"         # ou "settings", "disk" : une entrée intégrée, à la place de command
```

Le dossier où démarre un outil :

| `cwd` | Depuis le pane `Tools` | Depuis le menu en popup |
|---|---|---|
| `workspace` | le dossier de l'explorateur | le dossier du workspace |
| `pane` | le dossier du premier terminal de l'onglet | le dossier du pane actif |

Une commande est cherchée dans les dossiers du `PATH` écrits en entier : une entrée vide (`PATH=:/usr/bin`) ou `.` lancerait un programme de ce nom trouvé dans le dossier du workspace, celui d'un dépôt cloné par exemple. Sous Windows, elle est cherchée avant les dossiers du système (`bash` est le premier du `PATH`, Git Bash par exemple, pas celui de WSL), et un fichier batch (`code` est `code.cmd`) se lance sans préciser son extension ; un nom donné avec son extension (`code.cmd`, `bash.exe`) est cherché de la même façon.

Un fichier illisible ou invalide (champ inconnu, commande vide, commande et action à la fois, touche utilisée deux fois) est ignoré : le menu affiche les entrées intégrées, et affiche l'erreur : le menu en popup au-dessus de sa ligne d'aide, le pane `Tools` en rouge sous les icônes pendant 5 secondes. Le menu en popup lit le fichier à chaque ouverture ; le pane `Tools` le relit dans les 2 secondes qui suivent un changement, et prend la hauteur de ses nouveaux totaux. Un outil démarre tel que le menu l'affichait, même si le fichier a changé entre-temps.

## Réglages

En tête de `menu.toml`, avant les entrées ; l'écran des réglages les change aussi :

| Réglage | Par défaut | Effet |
|---|---|---|
| `decimal_comma` | `true` | `1,5G` (`true`) ou `1.5G` (`false`) |
| `percent_space` | `false` | `0,2%` (`false`) ou `0,2 %` avec une espace fine insécable (`true`) |
| `cpu_decimal` | `false` | les parts de CPU des totaux : `4%` (`false`) ou `4,2%` (`true`) |
| `memory_unit` | `"M"` | `853M`, `2,4G` (`"M"`) ; `853Mo`, `2,4Go` (`"Mo"`) ; `853MB`, `2,4GB` (`"MB"`) ; `K`, `M` ou `G` selon la taille |
| `memory_space` | `false` | `2,4Go` (`false`) ou `2,4 Go` avec une espace fine insécable avant l'unité (`true`) |
| `totals` | `"line"` | les totaux du pane `Tools` : `"line"` (une ligne) ou `"bars"` (quatre lignes avec barres), voir [Utilisation](#utilisation) |
| `check_updates` | `true` | l'entrée Settings et la ligne **Mettre à jour…** des réglages en vert quand Herdr ou un plugin installé depuis GitHub a une nouvelle version, voir [Nouvelles versions](#nouvelles-versions) |

Le réglage `layout` des versions précédentes, qui proposait deux lignes d'icônes, a disparu : un fichier qui le contient encore reste valide, le réglage est ignoré.

## Entrées intégrées

**Disk** (`d`) passe le pane `Tools` aux chiffres du dossier du workspace (celui de l'explorateur), sous un bouton **󰁍 Retour** (Échap, `q` ou Retour arrière reviennent aussi) :

- la taille totale de ses fichiers, tous fichiers compris (`.git` et dossiers de build aussi), et la part qu'elle représente de son disque. Un fichier lié plusieurs fois (liens durs, comme ceux de pnpm) compte à chaque fois, et un fichier cloud non téléchargé (OneDrive) compte pour sa taille entière ;
- son nombre de fichiers, hors `.git`, l'âge des chiffres à partir d'une heure (`· 3 h`), et une icône : un clic sur les chiffres, ou `r`, mesure à nouveau le dossier (`…` pendant la lecture).

Le dossier n'est mesuré que pendant que cette page est affichée : revenir arrête la mesure. Un dossier illisible (supprimé, refusé) ou qui ne répond pas à temps (un partage réseau disparu) est signalé en rouge, et aucun chiffre n'est gardé pour lui ; de même pour un explorateur dont Herdr ne donne pas le dossier. Dans les deux cas, `r` réessaie.

**Mettre à jour…**, une ligne de l'écran des réglages (section **Mises à jour**), met à jour Herdr et les plugins installés depuis GitHub ; c'était l'entrée Update du menu, que `action = "update"` dans `menu.toml` donne toujours. Elle ouvre une fenêtre de terminal à part (et ferme les réglages), hors de Herdr : Herdr refuse de se mettre à jour depuis l'un de ses panes. Sous Windows, c'est une nouvelle fenêtre de console (ouverte par `cmd /d /c start`) ; ailleurs, le premier terminal trouvé parmi `x-terminal-emulator`, `gnome-terminal`, `konsole`, `xfce4-terminal`, `kitty`, `alacritty`, `wezterm`, `foot` et `xterm`. Dans cette fenêtre :

1. Elle cherche ce qui a une nouvelle version (voir [Nouvelles versions](#nouvelles-versions)) : Herdr, et chaque plugin installé depuis GitHub ; et les plugins de leurs dépôts qui ne sont pas installés (voir [Nouveaux plugins](#nouveaux-plugins)). Herdr y figure aussi quand sa nouvelle version n'a pas pu être connue (canal preview, pas de réponse), puisque `herdr update` la trouve seul. Quand il n'y a rien, elle le dit et s'arrête.
2. Elle affiche la liste, les mises à jour cochées, les nouveaux plugins (`Nouveau plugin Links (imsike.links)`) non : Espace ou un clic décoche (ou coche) une ligne, haut et bas (ou `j`/`k`) se déplacent, Entrée lance ce qui est coché, Échap, `q` ou Ctrl+C annulent. Une liste plus haute que la fenêtre défile. Un nouveau plugin laissé décoché au moment d'Entrée n'est plus proposé.
3. Herdr d'abord, s'il est coché (la nouvelle version d'un plugin peut demander celle de Herdr) : `herdr update` installe sa dernière version, avec `--handoff` quand le serveur sait passer ses sessions à la nouvelle version, ce qu'il ne sait pas faire sous Windows.
4. Puis les plugins cochés : `herdr plugin update <id>…`, sans `--yes` : Herdr peut y demander confirmation, comme à l'installation. Leurs panes et leurs commandes prennent la nouvelle version à leur prochain lancement ; rien ne s'arrête. Elle cherche ensuite de nouveau ce qui a une nouvelle version, même quand une étape a échoué : l'icône ne reste verte que pour ce qui est encore nouveau. Une étape en échec arrête les suivantes (les plugins ne sont pas mis à jour quand Herdr n'a pas pu l'être), et la fenêtre dit pourquoi. Puis les nouveaux plugins cochés : `herdr plugin install <owner>/<repo>/<dossier>`, sans `--yes` non plus : Herdr montre ce que le plugin peut faire et demande. Quand la mise à jour a apporté des plugins à un dépôt, une deuxième liste, **Nouveaux plugins**, les propose de la même façon.
5. Si Herdr a été mis à jour, `herdr status --json` indique si le serveur en cours est encore l'ancienne version. Sinon, la fenêtre dit que Herdr est à jour : le client déjà ouvert garde son ancienne version jusqu'à ce que vous vous détachiez (`prefix+q`) et relanciez `herdr`.
6. Si oui, elle dit combien de panes se ferment et combien d'agents s'arrêtent (`5 panes, dont 2 agents (1 au travail)`) et demande `Redémarrer maintenant ? [o/N]`. Toute autre réponse que `o`, `oui`, `y` ou `yes` annule : la nouvelle version tournera au prochain démarrage du serveur.
7. Une fois confirmé, elle arrête le serveur (`herdr server stop`, `herdr session stop <nom>` pour une session nommée) : **tous les panes se ferment et tous les agents s'arrêtent**, comme quand on quitte Herdr. Puis elle propose de relancer Herdr dans cette fenêtre (`[o/N]`), dans la même session ; sinon elle met la commande qui le relance dans le presse-papiers, `herdr`, ou `herdr --session <nom>` pour une session nommée (avec `clip`, `wl-copy`, `xclip` ou `xsel`, le premier qui fonctionne), à coller dans un terminal.

La fenêtre attend Entrée avant de se fermer, erreur comprise. Tant qu'elle est ouverte, relancer la mise à jour dit qu'une mise à jour est en cours au lieu d'en ouvrir une deuxième. Sans affichage graphique (en SSH), ou quand le terminal se ferme aussitôt, l'écran des réglages le dit en rouge (le pane `Tools`, pour une entrée `update`) : lancez `herdr update` (et `herdr plugin update`) hors de Herdr. Un plugin lié depuis un dossier (`herdr plugin link`) n'est jamais proposé : Herdr ne le met pas à jour.

**Settings** (`s`) ouvre un écran de réglages dans un popup de 70 % de la largeur du terminal et 80 % de sa hauteur :

```
 󰒓 Réglages   Affichage   Sidebar   Liens   Système                      1/12

 Format des nombres ──────────────────────────────────────── 4% · 853M · 2,4G
 ▌ Virgule décimale           2.4G   2,4G
   Espace avant %             4%   4 %
   CPU avec une décimale      4%   4,2%
   Unités de la mémoire       2,4G   2,4Go   2,4GB
   Espace avant l'unité       2,4G   2,4 G

 Totaux CPU / mémoire ───────────────────────────────────────────────────────
   Pane Tools                 une ligne   barres
   Barre d'onglets            non   oui

 Couleurs par seuil ─────────────────────────────────────────────────────────
   Couleurs                   non   oui
   Seuils CPU (Herdr)         ━━ 10 ━━ 25 ━━ 50 ━━ %
   Seuils mémoire (Herdr)     ━━ 1 ━━ 2 ━━ 4 ━━ Go
   Seuils CPU (machine)       ━━ 50 ━━ 70 ━━ 90 ━━ %
   Seuils mémoire (machine)   ━━ 60 ━━ 75 ━━ 90 ━━ %
 ──────────────────────────────────── decimal_comma · menu.toml, sidebar.toml
   Sépare les décimales par une virgule (2,4 Go) ou par un point (2.4 Go), dans le
   pane Tools comme dans la sidebar.
   ✓ enregistré dans menu.toml et sidebar.toml                     ↶ annuler
 ↑↓ naviguer   ←→ choisir   Espace suivant   u annuler   Tab onglet   Échap fermer
```

- Les réglages sont répartis en onglets, nommés dans la barre de titre, l'actuel en jaune : **Affichage** (formats des nombres, totaux CPU et mémoire, couleurs par seuil), **Sidebar** (durée de vie des valeurs, shells, sous Windows une section Danger), **Liens** (ce que fait un clic sur un fichier et sur un dossier, les types ouverts, la section Danger) et **Système** (mises à jour, fichiers de configuration, rechargement de Herdr, récupération d'une session). L'onglet d'un plugin non installé n'apparaît pas ; dans un popup étroit, le titre laisse la place aux onglets, puis seul l'onglet actuel est nommé.
- Dans un onglet, les réglages sont groupés en sections, chaque valeur dans une colonne à elle, sur toute la largeur du popup. Un réglage à quelques valeurs les montre toutes, l'actuelle en évidence (en jaune sur la ligne choisie) ; les formats des nombres sont montrés comme ils écriraient un chiffre, avec le format actuel, et l'en-tête de leur section montre une part de CPU et deux tailles dans ce format. Un nombre (`‹ 20 s ›`) montre les flèches qui le changent. Une liste (les shells, les types ouverts) montre chacun de ses éléments dans une case, sur autant de lignes qu'il faut, suivis d'une case `+` pour en ajouter un ; l'élément choisi est en jaune, avec un `✕` qui le retire. Un jeu de seuils montre ses trois valeurs entre les quatre couleurs (`━━ 10 ━━ 25 ━━ 50 ━━ %`), la valeur choisie en jaune ; sans les couleurs par seuil (**Couleurs** à `non`) et avec les totaux sur une ligne (**Totaux**), les seuils sont grisés, puisqu'ils ne servent pas.
- Un réglage qui n'est pas à sa valeur par défaut a un bouton à droite de sa ligne, `↺ défaut` sur la ligne choisie (`↺` sur les autres), qui l'y remet.
- Sous la liste : ce que fait la ligne choisie, en détail (sur une à trois lignes selon la hauteur du popup), avec le réglage et les fichiers qu'elle écrit au bout du trait qui la précède ; la dernière chose faite (`✓` en vert, ou `✗` en rouge avec la raison), avec un bouton `↶ annuler` qui la défait (puis `↷ refaire`, qui la refait) ; et les touches de la ligne choisie. Seule la dernière modification s'annule : les fichiers qu'elle a écrits reprennent leur contenu d'avant ; si l'un d'eux a changé depuis (à la main, par exemple), rien n'est annulé, et l'écran le dit en rouge.
- Activer **Lancer les programmes** ou retirer le dernier type ouvert demande confirmation, sur la ligne d'état, en rouge : Entrée ou **Confirmer** le fait, toute autre touche ou **Annuler** laisse tout tel quel.
- Touches : haut et bas (ou `j`/`k`) choisissent une ligne, Début/Fin (ou `g`/`G`) la première ou la dernière, Tab l'onglet suivant et Maj+Tab le précédent (en faisant le tour), `1` à `4` un onglet par sa place, depuis sa première ligne. Gauche et droite (ou `h`/`l`) déplacent un choix vers sa première ou sa dernière valeur (en s'y arrêtant), changent un nombre de 5, et choisissent un élément d'une liste ou une valeur d'un jeu de seuils. Entrée ou Espace passent un choix à sa valeur suivante, en faisant le tour, lancent l'action de la ligne, ou commencent la saisie : du nombre, de l'élément ou du seuil choisi, ou d'un élément à ajouter sur la case `+`. La saisie part de la valeur actuelle, en évidence : la première touche la remplace, Retour arrière l'efface ; Entrée enregistre, Échap annule. Sur la case `+`, plusieurs éléments séparés par des virgules ou des espaces s'ajoutent ensemble. Suppr ou Retour arrière retirent l'élément choisi, `r` remet la ligne à sa valeur par défaut, `u` annule (ou refait) la dernière modification. Chaque changement est enregistré aussitôt. Échap, `q` ou Ctrl+C ferme l'écran.
- Souris : un clic sur un onglet l'affiche, survoler une ligne la sélectionne et met en évidence la case ou le bouton sous la souris, un clic sur l'une de ses valeurs choisit cette valeur, un clic sur `‹` ou `›` change un nombre, sur un élément d'une liste ou un seuil le choisit (un seuil, ou la case `+`, se saisit aussitôt), sur `✕` retire l'élément, sur `↺ défaut` ou `↶ annuler` fait ce qu'ils disent ; un clic ailleurs sur la ligne fait comme Entrée (sauf sur une liste, qu'il sélectionne seulement), et la molette fait défiler la liste sans déplacer la sélection (la touche suivante la ramène en vue) ; la barre de défilement montre seulement où en est la liste.
- La description d'un réglage prend les lignes qu'il lui faut, autant pour tous ceux d'un onglet, tant que la liste les lui laisse : une liste longue garde la moitié de la place, et la description se termine alors par `…`.
- Dans un petit popup, la liste défile (une barre de défilement contre le bord droit dit où elle en est), et la description, puis la ligne d'état, lui laissent la place ; un nom ou une valeur trop longs sont coupés avec `…`, et un texte saisi montre sa fin.

Un fichier qui est un lien (déployé par stow ou chezmoi, par exemple) reste un lien : c'est le fichier vers lequel il pointe qui est écrit. Quand le fichier reste ignoré après un changement (un autre de ses réglages est invalide), l'écran le dit en rouge, avec la raison, et affiche la nouvelle valeur, que le fichier contient : le changement suivant la remet.

| Ligne | Effet | Fichier |
|---|---|---|
| Virgule décimale, Espace avant %, CPU avec une décimale, Unités de la mémoire, Espace avant l'unité | `decimal_comma`, `percent_space`, `cpu_decimal`, `memory_unit`, `memory_space` | `menu.toml` et `sidebar.toml` |
| Pane Tools (Totaux CPU / mémoire) | `totals` | `menu.toml` |
| Signaler les mises à jour | `check_updates` | `menu.toml` |
| Mettre à jour… | met à jour Herdr et les plugins installés depuis GitHub, en vert suivi de ce qui a une nouvelle version, voir [Entrées intégrées](#entrées-intégrées) | |
| Reproposer les plugins refusés | affichée tant qu'un nouveau plugin a été refusé : oublie les plugins refusés, proposés de nouveau dès la vérification suivante, voir [Nouveaux plugins](#nouveaux-plugins) | |
| Durée de vie d'une valeur | `ttl_seconds`, de 1 à 600 secondes : Entrée pour la taper, gauche et droite par pas de 5 | `sidebar.toml` |
| Shells | `shells` : un élément par shell, à modifier, retirer, ou ajouter sur la case `+` | `sidebar.toml` |
| Compter les processus détachés | `jobs`, la section **Danger** de l'onglet Sidebar, affichée sous Windows seulement : **non** (par défaut), **sûr** ou **exhaustif**, soit `"off"`, `"safe"` et `"full"`. Le shell de chaque pane est mis dans des job objects, qui gardent dans ses chiffres les processus dont le parent s'est terminé ; l'aide dit ce que chaque niveau compte et l'échec que **exhaustif** peut causer à un programme qui doit quitter son job, ce qu'aucun programme mesuré ne fait ([sidebar](sidebar.md#jobs-windows)) | `sidebar.toml` |
| Barre d'onglets (Totaux CPU / mémoire) | `tab_bar` | `sidebar.toml` |
| Couleurs | `colors` : les [couleurs par seuil](sidebar.md#couleurs-par-seuil) | `sidebar.toml` |
| Seuils CPU, Seuils mémoire (Herdr ; machine) | les quatre jeux de seuils : chacune des trois valeurs se choisit et se tape à part ; elles doivent rester croissantes | `sidebar.toml` |
| Ctrl+clic sur un fichier | `file` : ce que fait un ctrl+clic sur un fichier de dx, **aperçu** (l'aperçu de herdr-explorer), **sélection** (dans l'Explorateur de fichiers) ou **application** (son programme), voir [links](links.md) | `links.toml` |
| Ctrl+clic sur un dossier | `folder` : ce que fait un ctrl+clic sur un dossier de dx, **arbre** (l'arbre de herdr-explorer) ou **sélection** (dans l'Explorateur de fichiers), voir [links](links.md) | `links.toml` |
| Types ouverts | `open_types` : les types que l'application par défaut peut ouvrir, un élément par type, à modifier, retirer, ou ajouter sur la case `+` (avec ou sans son point, casse indifférente ; seule la dernière extension compte : `gz`, pas `tar.gz` ; un type qui contient une espace ou un caractère qu'aucun nom de lien ne peut porter, ou qui finit par un point, est refusé, voir [Types ouverts](links.md#types-ouverts)). Retirer le dernier type demande confirmation, et la liste vide est dite en rouge (plus aucun fichier ne s'ouvre alors avec son programme, sauf avec `run_programs`). La liste que le fichier contient à ce moment est modifiée sur place, pour ce seul type : ses commentaires (sauf celui de la ligne d'un type retiré, qui part avec lui), les types écrits à la main entre-temps et ceux que le plugin laisse de côté restent, et l'écran montre ensuite le fichier tel qu'il est. Le bouton `↺ défaut` remet la liste livrée avec le plugin : toute la liste est remplacée, ce qui y était écrit (commentaires, types que le plugin laisse de côté) compris | `links.toml` |
| Lancer les programmes | `run_programs`, la section **Danger** : un fichier d'un autre type s'ouvre aussi avec son programme. L'activer demande confirmation, et réactive **Confirmer avant d'ouvrir**, à chaque fois | `links.toml` |
| Confirmer avant d'ouvrir | `confirm_programs`, montré une fois `run_programs` activé : un popup montre le vrai chemin et attend Entrée | `links.toml` |
| Ouvrir les fichiers de configuration… | ouvre les fichiers dans un éditeur, voir plus bas | |
| Recharger la configuration de Herdr | recharge le `config.toml` de Herdr et dit si Herdr l'a appliqué, en partie (une section qu'il refuse ou qui demande un redémarrage garde ses réglages actuels : la première raison est affichée), ou refusé | |
| Récupérer une session… | ouvre les snapshots de la session, pour en restaurer un, voir [Récupérer une session](#récupérer-une-session) | |

L'onglet Sidebar, les totaux de la barre d'onglets et les couleurs par seuil n'apparaissent que si le plugin [sidebar](sidebar.md) est installé, l'onglet Liens que si le plugin [links](links.md) l'est ; le titre des sections Danger est en rouge. Quand la sidebar ignore son `sidebar.toml` (réglage inconnu, seuils pas en ordre…), l'écran dit pourquoi en rouge et affiche les valeurs par défaut, celles qu'utilise la sidebar ; ses shells et ses seuils ne sont alors pas modifiés depuis l'écran tant que le fichier n'est pas corrigé, pour ne pas remplacer les vôtres par celles-là (un réglage peut toujours être remis par défaut ou basculé). Des shells ou des seuils changés à la main depuis que l'écran les a affichés sont affichés tels que le fichier les tient, et la modification faite alors est à refaire. Quand le plugin links met son `links.toml` de côté (une erreur de syntaxe, un réglage inconnu, une valeur fausse d'un autre réglage), l'écran dit pourquoi en rouge et affiche ce que le plugin applique alors : **sélection**, aucun programme lancé ; il n'écrit rien dans ce fichier tant qu'il n'est pas corrigé (à la main, depuis « Ouvrir les fichiers de configuration… »), pour ne pas remplacer vos valeurs par celles-là. Les valeurs changées à la main pendant que l'écran est ouvert sont gardées. Un type que le plugin links écarte de `open_types` est dit en rouge aussi. Mettez à jour le menu et le plugin links ensemble : un links plus ancien ne connaît pas un réglage qu'écrit un menu plus récent (comme `folder`), et met tout le fichier de côté. Un fichier est écrit en gardant ses commentaires et ses autres réglages : un réglage en commentaire y prend sa valeur à sa place. Le fichier d'un plugin qui n'existe pas encore est d'abord créé depuis son modèle, tous les réglages en commentaire à leur valeur par défaut.

**Ouvrir les fichiers de configuration…** ouvre ensemble le `config.toml` de Herdr (le chemin que donne l'aide de Herdr, qui suit `HERDR_CONFIG_PATH`), `menu.toml`, `sidebar.toml` quand la sidebar est installée, et `links.toml` quand le plugin links l'est. L'éditeur est `VISUAL`, sinon `EDITOR` (arguments permis) ; sans eux, sous Windows, VS Code quand il est dans le `PATH`, sinon le Bloc-notes, une fenêtre par fichier ; ailleurs `nano`, sinon `vi`. L'écran des réglages se ferme et Herdr reste libre d'utilisation :

- un éditeur qui a sa propre fenêtre (VS Code, Bloc-notes, Sublime Text, gedit…) démarre seul, hors de Herdr ;
- un éditeur en terminal (`nano`, `vim`, `hx`…) s'ouvre dans un nouvel onglet de Herdr ; une fois fermé, l'onglet demande `Recharger la configuration de Herdr ? [O/n]`, puis se ferme sur Entrée.

Ouvert depuis un pane `Tools`, l'écran fait aussi passer ce pane à deux boutons : **󰑓 Recharger** (ou `r`, Entrée) recharge la configuration de Herdr une fois les fichiers enregistrés, **󰁍 Retour** ramène les icônes. La sidebar lit son fichier à chaque passage, et le pane `Tools` relit `menu.toml` quand il change : seul le `config.toml` de Herdr demande le rechargement.

Le plugin ne fait qu'ouvrir le `config.toml` de Herdr : il ne l'écrit jamais ([ADR 0004](../adr/0004-plugin-settings.md), [ADR 0005](../adr/0005-herdr-update-entry.md)).

## Récupérer une session

Quand les shells des panes meurent ensemble (sous Windows, une mise à jour de PowerShell du Microsoft Store les ferme tous), le serveur Herdr survit, mais retire ces panes, et leurs agents s'arrêtent avec eux. Herdr garde des copies de la mise en page de chaque session, ses snapshots (jusqu'à 48, une toutes les 15 minutes au plus) : la ligne **Récupérer une session…** de l'écran des réglages, section Session, en restaure un ([ADR 0010](../adr/0010-session-recovery.md)).

Elle ouvre, dans le même popup, les snapshots de la session courante, du plus récent au plus ancien :

- en haut, ce que contient la session aujourd'hui (`Aujourd'hui : 1 espace · 2 onglets · 2 panes · 0 agent`) ;
- pour chaque snapshot, sa date et son âge (`11/11 14:05  il y a 2 h 10`), en jaune ce qui manque aujourd'hui à la session (`+3 absents` : un agent se reconnaît à sa conversation, ou à sa commande de reprise, un shell à son dossier), et ce qu'il contient. Un snapshot illisible, ou dont le format n'est pas la version 3 de `session.json`, est marqué `✗` avec la raison, et ne peut pas être restauré ;
- sous la liste, le snapshot choisi en détail : ses espaces, ses onglets, et chaque pane avec son dossier, `shell` ou son agent ; ce qui manque à la session est marqué `+` en jaune. Un agent Claude Code montre le titre de sa conversation (`claude · Corrige le test (c73a3ff4)`), sinon son dernier message, lus dans les fichiers de Claude Code (`~/.claude/projects`, ou le dossier de `CLAUDE_CONFIG_DIR`) ; un autre agent, ou une conversation que ces fichiers ne donnent pas, montre le début de son identifiant.

Haut et bas (ou `j`/`k`, la molette, la souris) choisissent un snapshot, Début/Fin (ou `g`/`G`) le premier ou le dernier, Page préc./Page suiv. font défiler le détail, Échap, `q` ou Ctrl+C reviennent aux réglages. Entrée ouvre une fenêtre de terminal à part, hors de Herdr, comme la mise à jour ; dans cette fenêtre :

1. Elle rappelle le snapshot et ce qu'il contient, combien de panes se ferment et d'agents s'arrêtent, et demande `Restaurer ? [o/N]`. Toute autre réponse que `o`, `oui`, `y` ou `yes` ne change rien.
2. Une fois confirmé, elle arrête le serveur (`herdr server stop`, `herdr session stop <nom>` pour une session nommée) : **tous les panes se ferment, y compris ceux qui avaient survécu**. Une fois que Herdr le dit arrêté, elle copie le `session.json` que le serveur a laissé dans `session-before-restore-<date>-<heure>.json`, à côté de lui, et écrit le snapshot à sa place. Si le serveur ne s'est pas arrêté au bout de 10 secondes, rien n'est restauré, et la fenêtre le dit.
3. Elle met la commande qui relance Herdr dans le presse-papiers (`herdr`, ou `herdr --session <nom>` pour une session nommée), et l'affiche pour la recopier plus tard. Une fois collée dans un terminal, Herdr recrée les panes du snapshot dans leurs dossiers et relance chaque agent sur sa conversation (le réglage `resume_agents_on_restore` de Herdr, actif par défaut).

Ce qui n'est pas récupéré :

- ce qui a changé dans les 15 minutes avant la mort des panes : Herdr n'a peut-être pas encore écrit de snapshot qui le contienne ;
- le tour en cours d'un agent : il revient après son dernier message enregistré ;
- ce qui tournait dans un pane sans être un agent (un serveur de développement, un watcher) : le pane revient comme un shell dans son dossier.

Pour revenir en arrière, serveur arrêté, copiez le fichier `session-before-restore-*.json` à la place de `session.json`, dans le dossier de la session (`herdr session list --json` le donne).

## Nouvelles versions

Quand Herdr ou un plugin installé depuis GitHub a une nouvelle version, l'icône Settings du pane `Tools` passe en vert, et son nom au survol dit laquelle (`Settings · Herdr 0.9.6 · Explorer`) ; dans le menu en popup, la ligne Settings est verte, suivie de la même liste ; dans l'écran des réglages, la ligne **Mettre à jour…** est verte, suivie de la même liste. Une entrée `update` de `menu.toml` passe aussi en vert. La vérification a lieu au démarrage de Herdr, puis toutes les 4 heures tant qu'un pane `Tools` est ouvert ([ADR 0009](../adr/0009-new-version-check.md)) :

- **Herdr** : sa version installée (`herdr status --json`) est comparée à la dernière version stable, que donne `https://herdr.dev/latest.json` (avec `curl`). Sur le canal preview, rien n'est comparé : ce fichier donne la version stable.
- **Plugins** : pour chaque plugin installé depuis GitHub, le commit installé (que donne Herdr) est comparé à celui que la référence d'installation désigne maintenant sur GitHub (`git ls-remote` en HTTPS seulement, même quand votre configuration de Git envoie GitHub vers SSH : la branche par défaut sans `--ref`, sinon la branche, ou le tag, de ce nom exact). Un plugin installé sur un commit précis ne change jamais.

Le résultat est gardé dans le dossier d'état du plugin (`updates.json`) et partagé par tous les panes `Tools` et le menu en popup ; une seule vérification tourne à la fois (`updates.lock`). Pour ne plus rien vérifier ni afficher, `check_updates = false` (ligne **Signaler les mises à jour** des réglages) : la mise à jour cherche toujours, elle, ce qui a une nouvelle version quand vous la lancez. L'annonce des nouvelles versions par Herdr lui-même (`update.version_check` dans son `config.toml`) est indépendante : chacune se désactive sans l'autre.

### Nouveaux plugins

Un plugin ajouté à un dépôt après l'installation des autres (links, après menu et sidebar) est proposé aussi ([ADR 0013](../adr/0013-new-plugins-of-a-repository.md)). Herdr clone le dépôt entier d'un plugin installé depuis l'un de ses dossiers : à chaque vérification, les dossiers voisins de chacun de ces plugins, dans ce clone, sont lus, sans rien demander à GitHub. Un plugin est proposé quand son manifeste donne un id non installé (un plugin lié compte comme installé), que ses `platforms` contiennent votre système, et que vous ne l'avez pas refusé. Il passe en vert comme une nouvelle version, suivi de `(nouveau)` (`Settings · Links (nouveau)`), et la mise à jour le propose décoché. Une fois coché, il s'installe depuis la même branche ou le même tag que le plugin à côté duquel il a été trouvé.

Un nouveau plugin laissé décoché quand vous validez la liste (Entrée, pas Échap) est refusé : il est retenu dans le dossier d'état (`declined-plugins.json`), et n'est plus proposé ni signalé. La ligne **Reproposer les plugins refusés** des réglages, affichée tant qu'il y en a un, les oublie : ils sont proposés de nouveau dès la vérification suivante.

Le clone est au commit installé : un plugin ajouté au dépôt se voit une fois qu'un plugin de ce dépôt est mis à jour, et la fenêtre de mise à jour le propose juste après cette mise à jour. Un plugin que vous avez désinstallé est de nouveau proposé, décoché, jusqu'à ce que vous le refusiez.

## Fonctionnement, implications

**Le pane `Tools`**

- C'est un pane Herdr ordinaire. Herdr ne coupe que vers la droite ou vers le bas : le pane s'ouvre sous l'explorateur, puis échange sa place avec lui, et le focus revient au pane qui l'avait.
- Il s'ouvre sur l'événement `pane.created` de l'explorateur, une fois que celui-ci ne bouge plus (il se place et se dimensionne juste après son ouverture : environ une seconde). Il se ferme sur l'événement `pane.closed`, dès que son onglet n'a plus d'explorateur, ou plus de pane terminal en dehors de lui et des panes propres à l'explorateur (Preview, Search…), pour que l'explorateur puisse fermer son onglet comme il le fait seul.
- Un pane `Tools` se reconnaît à son libellé et à un fichier vide au nom de son id de pane dans le dossier `bars` du dossier de la session (voir plus bas), écrit à son ouverture et retiré à sa fermeture : un pane que vous renommez `Tools` n'est jamais fermé ni pris pour la barre. Les panes de l'explorateur se reconnaissent toujours à leur seul libellé (Explorer, Preview…) : un terminal renommé ainsi ne compte plus comme terminal. `prefix+space` et l'ouverture d'un explorateur passent chacun leur tour sur la barre d'un onglet, par un verrou de l'onglet (`opening-<id de l'onglet>.lock`, retiré au démarrage de Herdr une fois son onglet disparu) : un onglet n'a jamais deux barres.
- Herdr donne à un plugin un seul dossier d'état pour toutes ses sessions (`herdr --session <nom>`), dont les ids de panes et d'onglets recommencent à `w1`. Ce qui nomme un pane ou un onglet (le dossier `bars`, les verrous des onglets, les drapeaux des fichiers ouverts depuis un pane `Tools`, `files-open-*`) est donc gardé dans un dossier de la session, `sessions/<session>/` du dossier d'état (`default` pour la session que `herdr` lance sans `--session`). Les chiffres d'un dossier, le verrou de la mise à jour et la dernière recherche des nouvelles versions sont partagés par toutes les sessions.
- Il demande 3 lignes (6 avec `totals = "bars"`), mais Herdr ne donne jamais moins d'un dixième d'un split à chacun de ses côtés : sur un écran de moins de dix fois cela (30 lignes, 60 avec les barres), il est plus haut. Il reprend sa hauteur quand la fenêtre change de taille.
- **Tant qu'il est ouvert, l'explorateur ne garde plus sa largeur** : `<` et `>` ne font plus rien, et sa largeur suit celle de la fenêtre en proportion. L'explorateur ne cherche sa largeur que sur toute la hauteur de son propre pane ; une correction lui est proposée.
- Les lignes des totaux lisent, toutes les 2 secondes, un fichier que la sidebar écrit dans son dossier de la session à chacun de ses passages (toutes les 5 secondes) : le pane ne mesure rien lui-même.
- Les chiffres du disque sont mesurés en arrière-plan, seulement pendant que la page Disk est affichée (revenir arrête une lecture en cours, sauf si le dossier est sur un partage réseau qui ne répond plus : sa lecture l'attend, et les lectures suivantes du dossier attendent celle-là) : tout le dossier est lu, ce qui prend un moment sur un gros dossier (`node_modules`, dossiers de build). La lecture s'arrête après 200 000 fichiers et dossiers ou 2 secondes, au premier atteint : les chiffres commencent alors par `≥` (au moins). Une lecture demandée d'un clic va jusqu'à 5 millions de fichiers et dossiers ou 60 secondes.
- Les chiffres sont gardés dans un fichier du dossier d'état du plugin, un par dossier (son chemin et ses chiffres ; s'il ne peut pas être écrit, le pane l'affiche en rouge pendant 5 secondes) : les panes d'un même dossier les partagent (pendant que l'un d'eux lit le dossier, les autres attendent ses chiffres), et un pane qui les affiche à nouveau ne relit pas le dossier. Ils sont mesurés à nouveau une fois plus vieux que :

  | Fichiers et dossiers lus | Nouvelle mesure après |
  | --- | --- |
  | moins de 10 000 | 2 minutes |
  | moins de 50 000 | 15 minutes |
  | moins de 200 000 | 2 heures |
  | plus, ou lecture arrêtée à sa limite | 1 jour |

- Il trouve l'explorateur par le nom de son pane, `Explorer` ; une version de l'explorateur qui le renommerait ramènerait le menu au seul popup.
- Après un redémarrage de Herdr, Herdr restaure le pane comme un simple shell ; le plugin le ferme au démarrage, et l'explorateur, en se rouvrant, en reçoit un nouveau.

**Le menu en popup**

- Herdr n'affiche qu'un popup à la fois. L'action reste donc en cours tant que le menu est ouvert : elle attend que le menu écrive le choix dans un fichier du dossier d'état du plugin, puis ouvre le popup de l'outil une fois celui du menu disparu. Pendant l'attente, elle occupe environ 4 Mo de mémoire, vérifie le fichier 20 fois par seconde, et vérifie une fois par seconde que le menu tourne encore, par un verrou que le menu tient et que le système libère quand le menu se termine, même tué.
- Si le popup du menu est fermé par autre chose que le menu lui-même, l'action voit en moins d'une seconde que le menu n'est plus là, et s'arrête.

**Réglages et mise à jour**

- L'écran des réglages est un popup : Herdr attend tant qu'il est ouvert, mais il ne reste ouvert que le temps de changer des réglages. Les éditeurs tournent en dehors, dans leur fenêtre ou dans un onglet.
- L'écran de récupération lit les snapshots et le `session.json` de la session courante, et, pour les titres, ne parse que les lignes de titre des conversations de Claude Code : il n'écrit rien. Ces fichiers sont ceux de Claude Code, pas un format documenté : s'ils changent, l'écran n'affiche plus que les identifiants. Seule la fenêtre, une fois la restauration confirmée, écrit dans le dossier de la session de Herdr.
- La fenêtre de mise à jour tourne hors de Herdr, sans la variable par laquelle Herdr signale ses panes (`HERDR_ENV`) ; elle continue si le pane `Tools` se ferme.
- La recherche des nouvelles versions interroge `herdr.dev` (une requête) et GitHub (une par plugin installé depuis GitHub), sans rien envoyer d'autre que ces requêtes, au démarrage de Herdr (par la commande de démarrage du plugin) puis toutes les 4 heures (par un pane `Tools`, sur un fil à part : il n'attend jamais). Chaque requête s'arrête au bout de 20 secondes. Ce qui ne répond pas garde ce que la vérification précédente avait trouvé : hors ligne, rien de nouveau ne passe au vert, une nouvelle version déjà trouvée reste affichée, et quand rien n'a répondu, un pane `Tools` vérifie de nouveau 10 minutes plus tard.
- Le commit d'un plugin est comparé, pas sa release : juste après un push sur son dépôt, avant la publication de sa release, un plugin peut passer au vert, et sa mise à jour compiler avec `cargo` ou échouer ([ADR 0008](../adr/0008-prebuilt-binaries.md)).
- Dans un dépôt à plusieurs plugins, un commit sur l'un d'eux les fait tous passer au vert : Herdr retient le commit du dépôt, pas celui du plugin.
- Les nouveaux plugins sont lus dans le clone que Herdr garde du dépôt d'un plugin (`plugin.list` le donne, `managed_path`), dont Herdr ne documente pas qu'il contient le dépôt entier : si un Herdr futur ne clonait que le dossier du plugin, plus aucun nouveau plugin ne serait proposé, et le reste marcherait comme avant.
- Un Herdr installé par un gestionnaire de paquets (Homebrew, mise, Nix) passe au vert comme un autre ; il se met à jour par son gestionnaire, pas par `herdr update`.
- Un programme lancé à part (`popup = false`, un éditeur qui a sa propre fenêtre) et Herdr relancé depuis la fenêtre de mise à jour ne reçoivent aucune des variables qui ne valent que dans le pane `Tools` : `HERDR_ENV`, `HERDR_PANE_ID`, `HERDR_WORKSPACE_ID`, `HERDR_TAB_ID`, `HERDR_BIN_PATH`, `HERDR_PLUGIN_*` et `HERDR_MENU_*`.

Les commandes tournent sous votre compte, avec votre environnement, comme tout programme lancé dans un pane.

## Désactiver

Pour retirer une entrée intégrée, listez dans `menu.toml` les entrées à garder. Pour désactiver tout le menu, retirez la touche de `config.toml`, puis `herdr plugin disable imsike.menu` (ou `herdr plugin uninstall imsike.menu`) : les panes `Tools` se ferment avec leur explorateur ; ceux que Herdr restaure à son démarrage suivant, devenus de simples shells, se ferment à la main. `menu.toml` reste dans le dossier de configuration, et les fichiers des chiffres (`stats-<hash>.json`, avec leur verrou `stats-<hash>.lock`), le verrou de la mise à jour (`update.lock`), la dernière recherche des nouvelles versions (`updates.json`, avec son verrou `updates.lock`), les nouveaux plugins refusés (`declined-plugins.json`), et les dossiers des sessions (`sessions` : les verrous des onglets et le dossier `bars` de chaque session) dans le dossier d'état, et les copies faites avant une restauration (`session-before-restore-*.json`) dans les dossiers des sessions de Herdr, jusqu'à ce que vous les supprimiez.
