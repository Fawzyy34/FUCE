# FUCE

Fawzy Ultimate Cheat Engine est un catalogue Windows gratuit et open source de trainers et de tables Cheat Engine pour jeux solo. La préversion 0.1.0 propose une interface native Rust/GPUI en français et en anglais, sans compte, publicité, abonnement ni télémétrie FUCE.

## Démarrer

Décompressez l’archive portable dans un dossier accessible en écriture et ouvrez `FUCE.exe`. Le fichier `portable.flag` active le stockage dans le dossier `data` voisin. L’installateur MSI est destiné à une installation par utilisateur. Sans le marqueur portable, le catalogue et les préférences se trouvent dans `%LOCALAPPDATA%\FUCE`.

1. Dans **Catalogue**, cliquez sur **Synchroniser** pour interroger les sources publiques. Le cache reste consultable hors ligne.
2. Recherchez un jeu, filtrez les références par type, puis ouvrez la fiche. Elle regroupe les variantes et conserve leurs liens d’origine. Vous pouvez enregistrer le jeu dans vos favoris.
3. Sur une fiche FLiNG, **Page source** ouvre la page de l’éditeur. Sur une fiche GitHub, **Télécharger la table** vérifie le fichier et l’ajoute à **Bibliothèque**.
4. Dans **Bibliothèque**, vous pouvez également importer un fichier `.CT` ou `.EXE` et indiquer son jeu. Les copies des exécutables sont archivées en `.exe.fuce`. Les tables peuvent contenir des scripts.
5. **Jeux installés** affiche les installations Steam détectées et leurs numéros de build. **Sources et réglages** affiche les dernières synchronisations, permet d’exporter les diagnostics et mémorise le choix de langue et la couleur d’accent.

La synchronisation contacte FLiNG et l’API publique de GitHub. L’ouverture d’un lien implique la politique du site externe. FUCE ne lance ni jeu, ni table, ni trainer et n’ouvre aucun port réseau.

## Sources actives

| Source | Format | Accès |
| --- | --- | --- |
| [FLiNG](https://flingtrainer.com/all-trainers/) | Trainers | Liens vers le catalogue A–Z de l’éditeur |
| [Mydev](https://github.com/bbfox0703/Mydev-Cheat-Engine-Tables) | Tables CT | Téléchargement direct depuis le dépôt GPL-3.0 |
| [Minnowo](https://github.com/Minnowo/cheat-engine-tables) | Tables CT | Téléchargement direct depuis le dépôt GPL-3.0 |
| [DavidKendig](https://github.com/DavidKendig/Cheat-Engine-Tables) | Tables CT | Téléchargement direct depuis le dépôt MIT |
| [Ninsec](https://github.com/Ninsec/sekiro-shadows-die-modify) | Tables CT | Téléchargement direct depuis le dépôt MIT |
| Local | Tables et trainers | Fichier sélectionné par l’utilisateur |

La compatibilité en jeu reste inconnue pour les références. Les fiches distinguent la détection d’une installation Steam de la compatibilité d’un trainer. Consultez la [matrice de compatibilité](docs/compatibilite.md) et l’[audit technique](docs/audit.md).

## Développer

Sur Windows x64, installez Rust MSVC stable et le SDK Windows avec les outils C++ de Visual Studio. Pour construire le MSI, installez WiX Toolset 4.0.6 dans un dossier d’outils.

```powershell
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked --release
cargo test --locked --no-default-features --test live -- --ignored --nocapture
./packaging/build.ps1 -Output ./dist -Wix C:/outils/wix/wix.exe
```

Les tests `live` nécessitent les services publics et une installation Steam. La CI les laisse désactivés par défaut. Le code de FUCE est sous [GPL-3.0-or-later](LICENSE). Les dépendances conservent leurs licences. Les paquets binaires incluent leurs notices.
