# FUCE

Fawzy Ultimate Cheat Engine est un catalogue Windows x64 de trainers et de tables pour jeux solo. FUCE 0.2 utilise le code de l’application native [Impulse 0.7.0](https://github.com/tweak-for-me/impulse/tree/v0.7.0) et conserve ses composants GPUI, ses ressources, son thème, sa navigation et ses préférences. Les données de FUCE 0.1.0 passent par le registre de sources d’Impulse.

Les versions Windows et leurs sommes SHA-256 sont disponibles dans les [Releases GitHub](https://github.com/Fawzyy34/FUCE/releases).

## Utiliser la branche de reprise

Le ZIP portable active le stockage dans son dossier `data` grâce à `portable.flag`. Sans ce marqueur, FUCE utilise `%LOCALAPPDATA%\FUCE` pour le catalogue et son sous-dossier `Impulse` pour les préférences de cette interface.

Le champ de recherche d’Impulse ouvre le catalogue, également accessible par **Ctrl+K**. Les sources se synchronisent au démarrage, avec un délai d’une heure avant de réessayer automatiquement une source. La synchronisation manuelle reste disponible. Un index initial de métadonnées permet de chercher même en cas d’indisponibilité réseau. Dans la fiche du jeu, le panneau des sources propose les liens FLiNG, les guides Universal Save Editor disponibles et le téléchargement des tables GitHub. Une table enregistrée peut être exportée pour être ouverte dans Cheat Engine, après vérification de son empreinte locale. Les tables peuvent contenir des scripts. Les exécutables importés sont conservés sous une extension d’archive.

Le panneau des sources montre aussi les versions Wand détectées en lecture seule. Le code amont du moteur Wand reste dans l’historique et le dossier importé. Sa connexion, l’exécution de trainers et la compatibilité en jeu restent à établir. Consulter le [suivi du cahier des charges](REQUIREMENTS.md), l’[inventaire des sources](docs/sources.md), le [diagnostic Wand](docs/wand-diagnostic.md) et la [matrice](docs/compatibilite.md).

Le [cahier des charges V2](FUCE_prompt_V2_universel.md) et le [journal de reprise](PROGRESS.md) sont versionnés avec le code.

La synchronisation inclut l’archive officielle FLiNG. Les fiches historiques ouvrent l’index de l’éditeur sur le nom de la version. Le panneau des sources donne aussi accès aux catalogues externes, dont Game Cheats Manager et Cheat Happens.

**Découvrir des sources de tables** ouvre les résultats GitHub et les dépôts déjà approuvés. Tu peux filtrer les résultats ou saisir directement un dépôt au format propriétaire/dépôt. Examine les chemins et les pages sources, puis confirme les droits et l’usage solo de ta sélection. FUCE synchronise les chemins approuvés et conserve le dernier catalogue valide en cas de panne. Un jeton GitHub facultatif peut être fourni dans la variable d’environnement `FUCE_GITHUB_TOKEN` pour augmenter le quota. Il est utilisé uniquement pour l’API officielle.

**Inspecter la table** vérifie l’empreinte locale d’un fichier CT enregistré et affiche le nombre d’entrées, de blocs Lua et Auto Assembler et de fichiers intégrés. L’analyse lit le XML UTF-8 jusqu’à 16 Mio sans exécuter les scripts. Ces compteurs ne permettent pas d’établir l’innocuité du fichier.

### Éditer une sauvegarde RPG Maker MZ

Depuis l’accueil, ouvre **Éditeur de sauvegarde RPG Maker MZ** et sélectionne un fichier de partie .rmmzsave. Ferme le jeu avant l’opération. Saisis le nouveau montant d’argent, vérifie l’aperçu et exporte la copie sous un nouveau nom. Garde le fichier d’origine pour pouvoir revenir en arrière. Le jeu attend son nom de slot habituel si tu places la copie dans le dossier des sauvegardes.

Adaptateur expérimental pour le format de bureau standard étudié dans [les scripts MZ](https://github.com/stak/rmmz-corescript/tree/5ecc09ae5170c6aee71c7d9513e553e3dbea116b). Les formats personnalisés par des plugins restent à vérifier.

## Construire

Sur Windows x64, il faut Rust MSVC stable, les outils C++ Visual Studio, `fxc.exe` et `rc.exe` du SDK Windows dans le `PATH`, ainsi que Node.js et pnpm pour le panneau distant inclus par Impulse.

```powershell
./impulse/scripts/panel.ps1
cargo fmt --all -- --check
cargo test --locked
cargo fmt --manifest-path impulse/Cargo.toml --all -- --check
cargo clippy --manifest-path impulse/Cargo.toml --locked -p impulse -p shell -p client --all-targets --release -- -D warnings
cargo test --manifest-path impulse/Cargo.toml --locked --release -p checks -p client -p shell
cargo build --manifest-path impulse/Cargo.toml --locked --release -p impulse
./packaging/build.ps1 -SkipRust -PortableOnly -Output ./dist
```

L’exécutable est produit dans `impulse/target/release/FUCE.exe`. La racine conserve les tests du catalogue et le code de la 0.1.0 pour l’historique de migration. Le code d’Impulse conserve sa licence et ses attributions dans [le dossier importé](impulse/LICENSE). Le code FUCE est sous [GPL-3.0-or-later](LICENSE).
