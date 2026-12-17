# ChessRS

[English](README.md) · **Français**

ChessRS ouvre chess.com dans sa propre fenêtre native au lieu d'un onglet de navigateur de plus.
C'est le vrai site, affiché tel quel dans la vue web du système (WebView2 sous Windows,
WKWebView sous macOS, WebKitGTK sous Linux), avec son propre profil pour rester connecté, sa
propre icône dans le lanceur, et un seul petit binaire écrit en Rust.

## Installation

| Système | Téléchargement | Ensuite |
|---|---|---|
| Windows 10 / 11 (x64) | [ChessRS-windows-x64.exe](https://github.com/PIWI10/chessrs/releases/latest/download/ChessRS-windows-x64.exe) | le lancer ; l'épingler au menu Démarrer ou à la barre des tâches |
| macOS 11+ (Apple silicon et Intel) | [ChessRS-macos.dmg](https://github.com/PIWI10/chessrs/releases/latest/download/ChessRS-macos.dmg) | glisser ChessRS dans Applications |
| Linux x86_64 | une commande, ci-dessous | ChessRS apparaît dans le lanceur |

```sh
curl -fsSL https://raw.githubusercontent.com/PIWI10/chessrs/main/install.sh | sh
```

Le script Linux n'a pas besoin de root : il télécharge la dernière release, vérifie son
SHA-256, puis pose le binaire dans `~/.local/bin`, l'icône dans `~/.local/share/icons` et un
lanceur dans `~/.local/share/applications`. Il faut WebKitGTK 4.1, présent sur la plupart des
bureaux (Arch : `webkit2gtk-4.1`, Debian/Ubuntu : `libwebkit2gtk-4.1-0`, Fedora :
`webkit2gtk4.1`). `sh install.sh --uninstall` le retire.

**Premier lancement.** Les fichiers ne sont pas signés avec un certificat payant, le système
demande donc une fois :

- Windows SmartScreen : *Informations complémentaires*, puis *Exécuter quand même*.
- macOS : s'il dit que ChessRS ne peut pas être vérifié, ouvrir *Réglages Système →
  Confidentialité et sécurité* et cliquer *Ouvrir quand même* (ou
  `xattr -dr com.apple.quarantine /Applications/ChessRS.app`).

Chaque fichier a son `.sha256` à côté dans la
[release](https://github.com/PIWI10/chessrs/releases/latest).

## Fonctionnalités

- **Sa propre fenêtre**, avec l'icône de ChessRS, pas un onglet perdu parmi d'autres.
- **Son propre profil** : connexion une fois pour toutes. La connexion Google ou Apple reste
  dans la fenêtre.
- **Sons de partie** sans clic préalable sur la page.
- **Liens vers d'autres sites** ouverts dans le navigateur par défaut ; les fenêtres
  surgissantes de chess.com restent dans l'app. Seuls de vrais clics ouvrent le navigateur,
  jamais une publicité.
- **Taille de fenêtre** mémorisée d'un lancement à l'autre.
- **Menu macOS** avec les Cmd+C, Cmd+V, Cmd+Q habituels.
- **En plus sous Linux** (socle [webapps-rs](https://github.com/PIWI10/webapps-rs)) : instance
  unique, pilotage depuis le terminal, et un correctif WebKitGTK pour le bouton « Commencer la
  partie » qui tremblait d'un pixel au survol.

## Ligne de commande (Linux)

```
chessrs [--hidden] [URL]          lance, ou ramène la fenêtre déjà ouverte
chessrs show | hide | toggle      affiche, cache, bascule
chessrs quit | reload             ferme, recharge
chessrs open URL|/chemin          va à une page (chessrs open /puzzles)
chessrs search TEXTE              recherche chess.com
chessrs url                       adresse de la page en cours
chessrs --version
```

Sous Windows et macOS : `chessrs --version`, et `chessrs URL` ouvre cette page de chess.com.

## Compiler

Rust 1.88 ou plus récent. Linux demande aussi les paquets de développement de WebKitGTK, GTK 3
et libsoup 3 (Arch : `sudo pacman -S --needed webkit2gtk-4.1 gtk3 libsoup3 base-devel`) ;
Windows et macOS rien de plus.

```sh
git clone https://github.com/PIWI10/chessrs && cd chessrs
cargo build --release      # target/release/chessrs
./install.sh               # Linux : compile puis installe dans ~/.local
```

## Fonctionnement

```
src/main.rs        page d'accueil, domaines gardés, icône ; sous Linux passe la main à webshell
src/native.rs      Windows et macOS : fenêtre tao + vue web wry, profil, liens, menu macOS
src/links.rs       quelles adresses restent dans la fenêtre (testé)
src/chess.css      Linux seulement : remet la colonne de droite sur des pixels entiers
build.rs           Windows : le logo devient l'icône de chessrs.exe
assets/            logo (source SVG, PNG, ICO)
packaging/macos/   Info.plist de ChessRS.app
install.sh         installation Linux (archive de release, sources, ou curl | sh)
.github/workflows/release.yml   compile les trois systèmes, lance ChessRS sous Windows et
                                macOS jusqu'au chargement de chess.com, publie la release
```

Profils : `%LOCALAPPDATA%\ChessRS` sous Windows, `~/Library/Application Support/ChessRS` (et le
stockage propre de WebKit) sous macOS, `~/.local/share/webapps-rs/chessrs` sous Linux.

## État

- Linux : utilisé sous Arch Linux (Omarchy, Hyprland, NVIDIA) ; connexion gardée d'un
  lancement à l'autre, correctif du bouton mesuré dans la page.
- Windows et macOS : chaque release est compilée sur les machines de GitHub, lancée, et doit
  charger une page de chess.com avant d'être publiée. Pas encore essayé à la main sur un
  ordinateur personnel.
- La connexion Google dans la fenêtre n'a pas été essayée ; Google refuse parfois les vues web
  intégrées. E-mail et mot de passe marchent.

## Licence

MIT.
