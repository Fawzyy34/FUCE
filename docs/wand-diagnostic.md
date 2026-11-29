# Diagnostic Wand et WeMod

## Cible et constat sur Windows

Le 29 novembre 2026, l’inventaire local de FUCE a détecté **Wand 12.76.0-beta00** dans les applications installées pour l’utilisateur Windows. Le manifeste stable public de l’éditeur a répondu HTTP 200 avec une seule version, `Wand-12.75.0-full.nupkg` (277 994 709 octets et une somme SHA-1). [Manifeste stable de WeMod](https://api.wemod.com/client/channels/stable/RELEASES)

FUCE collecte `DisplayName` et `DisplayVersion` des entrées Wand et WeMod dans le registre Windows. Il repère aussi les dossiers `app-<version>` avec un fichier `Wand.exe` ou `WeMod.exe` dans les emplacements locaux habituels. Le diagnostic classe la version selon son suffixe, regroupe les observations identiques et fournit des libellés d’emplacement anonymisés. La signature, l’intégrité du paquet et son fonctionnement avec un jeu restent à établir.

## Comparaison publique d’Impulse et hypothèse Tophat

Le répertoire `crates/wand/src/tophat` et le fichier `crates/wand/Cargo.toml` sont identiques entre les tags Impulse v0.6.1 (`b993cdb`) et v0.7.0 (`447bfce`). Des fichiers de l’adaptateur Wand et le fichier `Cargo.lock` ont changé. Les notes du commit `0f61540`, livré avec la v0.7.0, signalent notamment des changements sur les requêtes Wand et la gestion du délai de téléchargement. La version du composant distribué avec Wand et l’origine du message de vérification de signature restent à identifier. [Comparaison des tags d’Impulse](https://github.com/tweak-for-me/impulse/compare/v0.6.1...v0.7.0) · [Commit `0f61540`](https://github.com/tweak-for-me/impulse/commit/0f6154085cf5eea35051c03ae43660ccf26c75b6)

La transition Tophat 2.2.1 vers 2.3.0 reste une hypothèse. Le signalement `Plugin signature verification failed (reason=verification_error)` concerne un essai rapporté avec Nine Sols, Impulse 0.7.0 et une bêta 12.76.0. L’essai reste à reproduire. Le build du jeu, la plateforme, l’édition, la révision du trainer, les versions exactes de Tophat et les journaux de l’essai manquent. Voir la [matrice des résultats de compatibilité](compatibilite.md).

## Pistes autorisées pour Nine Sols

- **Application Wand officielle.** L’éditeur propose Nine Sols dans son catalogue. Après un passage au canal stable dans les réglages, Wand conserve la version bêta jusqu’à la prochaine mise à jour stable ou une réinstallation officielle. [Fiche Nine Sols](https://wand.com/fr/games/nine-sols) · [Consignes de l’éditeur sur les canaux de mise à jour](https://community.wemod.com/t/want-to-try-new-wand-features-first-join-the-beta/378879)
- **FLiNG.** L’index de l’éditeur contient une entrée Nine Sols. Sa fiche individuelle a renvoyé HTTP 403 lors de la consultation. Le build compatible et le comportement du trainer restent inconnus dans FUCE. [Index FLiNG](https://flingtrainer.com/all-trainers/)
- **Cheat Engine.** Une table provenant d’une source identifiable peut être importée dans FUCE. Il faut une table correspondant au build et un essai en jeu avant de déclarer cette piste compatible. [Documentation de Cheat Engine](https://www.cheatengine.org/help/AboutCheatEngine.htm)

L’intégration Wand exige une interface tierce autorisée. Le canal public documente une distribution vers l’application de l’éditeur. La mise à disposition de la 12.50.0, le téléchargement de versions depuis FUCE, leur isolation, la sélection de la version à exécuter et le retour arrière restent à établir avec l’éditeur.

## Classement des candidats

Le classement s’appuie sur une preuve associée au jeu, à son build, à sa plateforme, à son édition, à la version du moteur, à Tophat pour Wand ou WeMod, à la version de FUCE et à la révision du fichier. Une observation incompatible prime sur une observation positive pour la même configuration. Une compatibilité déclarée reste visible sans obtenir de note. Les cinq pondérations sont 35 % pour la compatibilité confirmée, 25 % pour la confiance, 20 % pour les fonctionnalités, 10 % pour la maintenance et 10 % pour l’ergonomie. Les critères chiffrés doivent tous être documentés, avec une provenance et une compatibilité confirmée. Les candidats suspects restent sans classement. Les mesures nécessaires au classement des entrées actuelles du catalogue restent à recueillir.
