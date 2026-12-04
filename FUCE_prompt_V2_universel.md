# FUCE — Plateforme universelle de cheats solo | Cahier des charges V2

## 1. Reprise obligatoire et ambition

La première version de FUCE était très décevante : interface générique violette, catalogue limité, premier lancement vide, aucun moteur utilisable annoncé. La deuxième session a été interrompue par le quota. Ton dernier compte rendu annonce la reprise d’Impulse 0.7.0, son thème noir et vert, un index initial, 921 jeux normalisés, 223 tables distinctes, 767 liens FLiNG et 15 sources. Ce sont des résultats annoncés à vérifier, pas une validation globale.

**Reprends exactement là où tu t’es arrêté. Ne recommence ni le projet, ni les recherches déjà effectuées.** Inspecte AGENTS.md, branches, commits, modifications non commitées, rapports, tests et livrables ; retrouve les tâches inachevées. Préserve les progrès utiles et corrige les régressions. Le cahier des charges précédent reste obligatoire et est enrichi ici. Ne réduis pas arbitrairement le périmètre.

FUCE doit devenir la plateforme gratuite et open source la plus complète et universelle possible pour les jeux solo : trainers, Cheat Tables, mods, scripts, éditeurs de sauvegardes, outils spécialisés par moteur, création de cheats assistée par IA. Objectif : dépasser largement Wand, FLiNG, Cheat Happens et les autres concurrents en couverture réelle et diversité, avec des preuves. Windows 10/11 x64, application native Rust/GPUI, sans publicité, abonnement FUCE, compte FUCE obligatoire, fonctionnalités premium ni télémétrie ajoutée. Aucun contournement d’anti-cheat, DRM, signatures, authentifications ou accès payants ; uniquement des jeux solo hors ligne et des modifications autorisées.

Priorités : catalogue maximal, compatibilité et fonctionnement réel, fiabilité, interface Impulse, performances, sécurité. Je ne veux plus de maquette ou de simple annuaire présenté comme un produit fini.

## 2. Réutilise et fusionne l'existant au lieu de repartir de zéro

Utilise activement **Superpowers, Craft Anything, Rust Anything, GitHub et Graphify**, lorsqu'ils sont disponibles. Inspecte AGENTS.md, le dépôt actuel, ses dépendances et son historique avant toute modification.

**Impulse est la base obligatoire de FUCE, en particulier son véritable code d'interface.** Forke ou importe son code conformément à sa licence, conserve ses fonctionnalités compatibles, puis découple progressivement l'interface et les moteurs. Récupère les composants utiles de FUCE 0.1.0 (catalogue, cache, détection Steam, téléchargements, tests) et fusionne-les avec cette base. Préserve l'historique et travaille sur des branches Git récupérables.

Effectue des recherches approfondies sur GitHub, GitLab, Codeberg et les communautés de modding : dépôts, forks, branches, commits, issues, pull requests, bibliothèques, moteurs, composants graphiques et projets méconnus. Analyse notamment :

- https://github.com/tweak-for-me/impulse
- https://github.com/dyang886/Game-Cheats-Manager
- https://github.com/longbridge/gpui-component
- https://github.com/digital-dev/Apprentice
- https://github.com/satyajiit/openforge-aio

Étudie également Wand/WeMod, FLiNG, Cheat Engine, PLITCH, Cheat Happens Aurora, CoSMOS, Cheat Evolution, GameBuff, ArtMoney, Squalr, GameGuardian, Fearless Revolution, Open Cheat Tables et leurs alternatives. Explore FMHY (https://fmhy.net/gaming-tools), Awesome, Build Your Own X, les forums spécialisés, itch.io, les communautés de modding et les documentations officielles. Utilise les recherches par sujets, formats, forks, dépendances et références croisées ; respecte les quotas et conditions des services.

Ne te contente pas de t'inspirer des projets : **réutilise, adapte et fusionne réellement leurs composants open source pertinents** lorsque leurs licences et leurs architectures le permettent. Vérifie la maintenance, la sécurité et la compatibilité avant intégration. Ne réécris que ce qui doit l'être. Respecte les licences, les attributions et les protections des services tiers.

## 3. Catalogue mondial : jeux, trainers, tables, mods, scripts et sauvegardes

Je veux que FUCE vise la première place mondiale en nombre de jeux uniques, fournisseurs, trainers, tables Cheat Engine, mods utiles, scripts et éditeurs de sauvegardes accessibles, avec une couverture nettement supérieure à celle de chaque concurrent lorsque les sources autorisées le permettent. C'est une priorité absolue, pas une fonctionnalité secondaire.

Recherche et intègre le maximum de sources, notamment : Wand/WeMod, FLiNG, XiaoXing, GCM Trainers, GCM Community, Fearless Revolution, Open Cheat Tables, Hexorg CheatEngineTables, MBRKiNG CE-Tables, Mydev Cheat Tables, Sugirukun Cheat Tables, MrAntiFun, GamePressure, Cheat Evolution, GameCopyWorld, les dépôts GitHub indépendants, les communautés et les importations locales. Explore aussi Apprentice et OpenForge.

Cette liste est un point de départ, pas une limite. Recherche d'autres catalogues, archives, agrégateurs et dépôts de tables pour les jeux anciens, rares, récents, indépendants, AAA, itch.io, fangames, RPG Maker, jeux narratifs et titres obscurs. Étudie aussi les catalogues et APIs autorisés de Nexus Mods, ModDB, GameBanana, Thunderstore, les wikis spécialisés et les dépôts propres à chaque jeu. Privilégie les mods qui apportent des cheats, options de difficulté, outils de debug ou modifications de sauvegardes ; distingue-les des mods purement cosmétiques. Vérifie les autorisations, licences, formats, conditions d'accès, gratuité, provenance, maintenance et compatibilité de chaque source. N'intègre pas de contenu sans autorisation appropriée.

Implémente un catalogue unifié avec synchronisation automatique initiale, progression visible, synchronisation indépendante par source, cache hors ligne, recherche instantanée, filtres, jaquettes, favoris, téléchargement, mises à jour et attribution. Utilise un cache initial distribuable si autorisé. Une panne réseau ou fournisseur ne doit pas vider le catalogue ni bloquer l'application.

Déduplique les jeux par identifiants, alias, noms, éditions et plateformes sans perdre les variantes pertinentes. Mesure séparément les jeux uniques indexés, les jeux avec au moins une offre de cheat, les jeux avec au moins un cheat effectivement testé, les fournisseurs découverts/actifs, trainers, tables, mods, scripts, éditeurs de sauvegardes, liens externes, fichiers téléchargeables, intégrations exécutables et compatibilités confirmées. Compte les variantes et forks sans les confondre avec des contenus distincts. Ne gonfle jamais les chiffres avec des doublons ou de simples liens présentés comme des trainers intégrés.

Établis un benchmark chiffré, daté et sourcé face aux principaux concurrents. Poursuis la recherche et l'intégration tant que des sources pertinentes et autorisées restent raisonnablement exploitables. Si la supériorité mondiale ne peut pas être démontrée, indique exactement les écarts, limites de mesure et blocages ; ne prétends pas avoir atteint l'objectif.

### Découverte automatique et continue des sources

Implémente un mécanisme extensible de découverte de nouveaux dépôts et fournisseurs, et non une simple liste codée en dur : recherche autorisée par thèmes, extensions, descriptions, métadonnées, forks et références ; sources suggérées par l’utilisateur ; indexation incrémentale et périodique configurable. Reconnais les formats, rattache les fichiers aux jeux et builds, déduplique les miroirs, attribue les auteurs, mesure fraîcheur et couverture. Utilise ETag/cache, pagination, quotas, backoff et reprises pour éviter les limitations GitHub déjà rencontrées. Les découvertes non vérifiées restent en quarantaine logique : contrôle des licences et de la provenance, validation du format, approbation si nécessaire, avant publication dans le catalogue ou exécution. Aucun téléchargement/exécution massif de binaires inconnus. Fournis une interface de gestion des sources, erreurs, statut, exclusions et mises à jour. Prévois un SDK ou contrat simple pour ajouter un fournisseur sans modifier le cœur.

## 4. Interface : réutilisation directe d'Impulse, non négociable

Je ne veux plus de design généré depuis zéro, d'AI slop violet, de rectangles génériques ou d'une interface administrative rudimentaire.

**Conserve et enrichis directement l’interface d’Impulse déjà reprise depuis son code source**, avec son thème original par défaut, son layout, ses composants GPUI, ses espacements, sa navigation, ses animations, ses icônes, ses jaquettes, ses fiches de jeux et ses contrôles de cheats. Ne te contente pas d'une imitation. La personnalisation des couleurs doit rester facultative.

Utilise Craft Anything et les composants existants de GPUI Component pour les adaptations nécessaires. Pour les nouveaux écrans, conserve strictement la cohérence visuelle d'Impulse. Inspire-toi des meilleures fonctionnalités de Wand, PLITCH, Aurora et Playnite sans dénaturer cette base.

Prévois accueil, découverte, catalogue, jeux installés, fiches détaillées, trainers et tables, classement, moteurs, compatibilités, diagnostics, favoris, téléchargements, historique, paramètres, éditeur de sauvegardes, scanner mémoire, gestion des mods et atelier de tables/IA, en français et en anglais. Pas d'Electron.

Lance réellement l'application et compare des captures d'écran de FUCE avec celles d'Impulse. Corrige les écarts injustifiés. Le premier lancement ne doit plus présenter un écran vide sans explication.

## 5. Moteurs fonctionnels et Wand/Tophat

FUCE doit permettre de sélectionner, préparer et utiliser réellement les trainers ou tables compatibles depuis les fiches de jeux, pas seulement de rediriger vers des sites. Réutilise les moteurs existants : Wand lorsque son intégration est autorisée, trainers autonomes (FLiNG et autres), Cheat Engine, moteurs open source et imports locaux. Prévois des intégrations adaptées lorsque le contrôle unifié est impossible.

Implémente le Wand Engine Manager multi-version. Prends Wand 12.75.0 comme cible initiale de diagnostic. Mes résultats précédents avec Impulse 0.7.0 sur Nine Sols étaient :

- 12.49.0 et 12.50.0 : fonctionnelles.
- 12.51.0 à 12.75.0 : incompatibilités sur les versions effectivement testées.
- 12.76.0 bêta : `Plugin signature verification failed (reason=verification_error)`.
- 12.29.0 : fonctionnelle directement dans Wand, incompatible avec Impulse.

La transition Tophat 2.2.1 vers 2.3.0 est une hypothèse de régression, pas une cause confirmée. Analyse l'historique Git, les dépendances, interfaces autorisées, changements de Tophat, journaux et mécanismes de validation pour identifier la cause racine. Ne contourne jamais les signatures, authentifications, accès payants, restrictions officielles ou anti-cheats.

Le gestionnaire doit détecter les moteurs installés, récupérer les versions officielles autorisées, isoler plusieurs versions simultanément, distinguer stable/bêta, sélectionner automatiquement ou manuellement la version compatible, proposer un secours (12.50.0 pour Nine Sols après validation), mémoriser les résultats par jeu/build/moteur/Tophat/FUCE, dédupliquer par SHA-256, exporter les diagnostics, gérer le rollback et le nettoyage avec confirmation, et basculer vers FLiNG, Cheat Engine ou un autre moteur compatible.

Ne généralise pas Nine Sols aux autres jeux. Si Wand reste bloqué par des protections ou restrictions légitimes, documente-le et privilégie les alternatives autorisées. FUCE doit fonctionner indépendamment de Wand.

## 6. Universalité : adaptateurs spécialisés par moteur de jeu

Détecte automatiquement les installations, y compris jeux portables ou manuels hors catalogue : sélection de dossiers et exécutables, import par glisser-déposer, scan ciblé avec accord, identification par signatures locales, métadonnées, fichiers et versions. Un jeu inconnu doit pouvoir disposer d’une fiche locale et utiliser les outils compatibles sans attendre son référencement. Affiche le moteur et sa version, le build, l’architecture et le niveau de confiance ; autorise une correction manuelle. Ne déduis jamais la compatibilité d’un cheat de la seule présence d’un moteur.

Crée des adaptateurs indépendants et réutilisables, avec détection, capacités, prérequis, versions supportées, diagnostics, installation/désinstallation approuvées et restauration. Étudie au minimum :

| Moteur / famille | Pistes à évaluer (non exclusives) |
|---|---|
| Unity Mono et IL2CPP | BepInEx, MelonLoader, Harmony/HarmonyX, RuntimeUnityEditor, UnityExplorer |
| Unreal Engine 4/5 et versions antérieures | UE4SS, outils de modding autorisés adaptés aux versions |
| Godot | GDRE Tools, Godot Mod Loader, outils de sauvegarde et API de mods |
| GameMaker | UndertaleModTool, éditeurs de données et sauvegardes compatibles |
| RPG Maker (2000/2003, XP, VX/Ace, MV/MZ), Wolf RPG | RPG Save Editor, outils et plugins spécifiques aux versions |
| Construct 2/3, jeux HTML/JS, Twine | Éditeurs de sauvegardes et interfaces de modding documentées |
| Ren’Py | Éditeurs de sauvegardes, outils de debug et modding autorisés |
| MonoGame/XNA/FNA et .NET | Harmony, BepInEx et API compatibles |
| RE Engine | REFramework et outils adaptés aux versions |
| Autres moteurs, dont propriétaires, Source, id Tech, CryEngine, Gamebryo/Creation, GDevelop, GameMaker anciens | Outils spécifiques, SDK officiels, consoles de debug et plugins autorisés ; scanner générique en dernier recours |

Recherche les meilleures alternatives, y compris projets moins connus. Pour chaque famille, implémente les capacités effectivement accessibles : détection de propriétés, variables, inventaire, ressources, santé, statistiques, vitesse ou options de debug selon les jeux ; présente uniquement les fonctions démontrées compatibles. Privilégie les API de modding officielles et solutions réversibles. Un adaptateur commun ne garantit pas que tous les jeux du moteur fonctionneront. Prévois des profils par jeu/build, diagnostics et fallback vers tables, trainers ou sauvegardes. N’intègre pas de code propriétaire ni de techniques destinées à contourner des protections.

## 7. Atelier Cheat Tables, scanner mémoire et IA

Développe un atelier de tables `.CT` compatible avec les moteurs existants : import/export, inspection sans exécution, édition, recherche, organisation, comparaison de versions et fusion avec résolution des conflits. Préserve les identifiants, dépendances, groupes, types, scripts et métadonnées ; garde les originaux et l’attribution. Valide XML, types, références et fonctionnalités de format supportées ; signale les scripts dangereux, fonctions inconnues, dépendances manquantes et incompatibilités. Ne lance jamais implicitement les scripts Lua/Auto Assembler d’une table importée.

Intègre un scanner mémoire avancé pour les processus de jeux solo autorisés, en réutilisant Cheat Engine, Apprentice, Squalr ou un moteur compatible plutôt que tout réimplémenter. Prévois recherche typée, valeurs exactes/inconnues, filtres successifs, comparaisons, historique, observation et édition explicite de valeurs, profils, diagnostics et export de tables. Limite l’accès au processus sélectionné et les privilèges ; privilégie les modes utilisateur et tests sur jeux locaux de démonstration.

Ajoute un assistant IA facultatif de génération, adaptation, réparation et validation de Cheat Tables, utile même lorsqu’aucune table n’existe. Il doit exploiter le moteur détecté, les métadonnées locales, les résultats du scanner et les exemples autorisés ; proposer une table candidate explicable et permettre une vérification manuelle. Les valeurs, adresses et compatibilités ne doivent jamais être inventées. Une table générée ou réparée reste expérimentale jusqu’à des tests réels : valeur attendue, activation/désactivation, redémarrage, chargement de sauvegarde, changement de build si accessible, absence de corruption constatée. Prévois versionnage, diff, sauvegarde, rollback et validation avant diffusion. L’IA ne doit pas exécuter directement du code généré non approuvé ni accéder librement aux secrets, au réseau ou au système.

Privilégie un modèle local facultatif et des interfaces de fournisseurs interchangeables. Aucun service payant obligatoire, aucune clé intégrée, aucun envoi de mémoire, fichiers ou données personnelles à un service distant sans consentement explicite. Prévois un mode sans IA pleinement fonctionnel, des limites de ressources et un choix de modèle adapté au matériel. Ne promets pas de générer des cheats fonctionnels pour tous les jeux.

## 8. Éditeur universel de sauvegardes et gestionnaire de mods

Intègre ou adapte des éditeurs de sauvegardes existants, avec détection du jeu et du format, profils par version, éditeur structuré (argent, statistiques, inventaire, progression, variables), prévisualisation des changements, validation, sauvegardes automatiques, export et restauration. Gère notamment JSON/XML, formats RPG Maker, Ren’Py, Unity, Unreal et autres formats documentés ou autorisés ; les formats inconnus restent en lecture seule jusqu’à validation. Ne modifie pas une sauvegarde cloud ou en cours d’écriture sans avertissement et accord. Traite les fichiers comme non fiables, sans désérialisation exécutable arbitraire. Ne prétends pas qu’un éditeur générique supporte toutes les variantes d’un format.

Ajoute un gestionnaire de mods/scripts utiles aux cheats solo : dépendances, versions, ordre de chargement, conflits, profils, activation/désactivation, historique, sauvegarde et désinstallation propre. Utilise les gestionnaires et chargeurs existants quand c’est préférable ; isole leurs dépendances du cœur Rust. Pour un jeu donné, propose l’approche la plus fiable (trainer, table, mod, sauvegarde ou outil spécialisé) et indique ses avantages, risques et restrictions.

### Projets à étudier et réutiliser en priorité

En plus des projets précédents, compare ces pistes ; vérifie leur licence, maintenance, portée réelle, sécurité et possibilité de réutilisation. Les URL sont des points de départ, pas des choix imposés :

- Universal Save Editor : https://github.com/Lucasifium/universal-save-editor
- RPG Save Editor : https://github.com/truongthang2211/RPGSaveEditor
- SaveEditor : https://github.com/paradoxie/saveeditor
- wemod-linux : https://github.com/Klannato/wemod-linux (étudie notamment son indexation, ses tables et son approche IA ; ne suppose pas que son moteur Linux est portable vers Windows).
- Universal Modder : https://github.com/rehan-remade/universal-modder
- RuntimeUnityEditor : https://github.com/ManlyMarco/RuntimeUnityEditor
- BepInEx : https://github.com/BepInEx/BepInEx
- UE4SS : https://github.com/UE4SS-RE/RE-UE4SS
- UndertaleModTool : https://github.com/UnderminersTeam/UndertaleModTool
- Cheat Engine, Apprentice, Harmony, MelonLoader, GDRE Tools, UnityExplorer, REFramework, Godot Mod Loader, Squalr et autres alternatives pertinentes.

Compare les solutions avant intégration. Tu as toute liberté de choisir une meilleure solution que celles proposées, de fusionner les composants compatibles ou d’utiliser des outils externes via des adaptateurs documentés. Ne force pas tous les projets à être réécrits en Rust ; garde FUCE natif et modulaire. N’ajoute pas de dépendances inutiles.

## 9. Classement intelligent et compatibilité maximale

Pour chaque jeu, classe les solutions de cheats (trainers, tables, mods, éditeurs et fournisseurs) (Top 1, Top 2, etc.) avec étoiles sur 5 si les données sont suffisantes, justification, fonctionnalités, provenance et maintenance. Pondération initiale : compatibilité 35 %, confiance 25 %, fonctionnalités 20 %, maintenance 10 %, ergonomie 10 %. Permets la sélection automatique du meilleur trainer et une préférence manuelle mémorisée.

Distingue compatibilité confirmée, déclarée, inconnue et incompatible. N'invente aucune note et ne recommande jamais un fichier suspect ou incompatible.

Détecte automatiquement jeux, builds, éditions et plateformes : Steam, Epic, GOG, Xbox/Microsoft Store, Ubisoft Connect, EA App, Battle.net et installations manuelles, jeux hors catalogue et builds locaux lorsque possible. Gère les architectures, dépendances, erreurs réseau, téléchargements interrompus, fichiers corrompus, pannes de fournisseurs, récupération après crash, mises à jour sécurisées et rollback. Vise Windows 10/11 x64 et les configurations Intel, AMD et NVIDIA pertinentes, avec peu de dépendances et de manipulations manuelles.

## 10. Fonctionnalités avancées, architecture et sécurité

Conserve les fonctionnalités compatibles d'Impulse et complète-les : overlay en jeu, contrôle depuis le téléphone, hotkeys personnalisables, profils de cheats, cartes interactives, minicarte, mode hors ligne, favoris, historique, téléchargements et diagnostics. Indique les limitations réelles par moteur ; pas de boutons factices.

Privilégie l'architecture existante et Rust/GPUI, GPUI Component, SQLite, Tokio, Reqwest, Serde et Tracing selon les besoins. Fournisseurs et moteurs indépendants, isolés et remplaçables. Optimise démarrage, RAM, CPU, recherche, cache, jaquettes et fluidité.

Vérifie la provenance et l'intégrité des téléchargements, protège contre les archives malveillantes et les entrées non fiables, sécurise les identifiants, limite les privilèges et demande l'approbation avant l'exécution de code externe non approuvé. SHA-256 ne garantit pas l'innocuité. Ne désactive pas Defender et n'ajoute aucune exclusion antivirus automatique. Respecte GPL-3.0 et les licences tierces. Demande mon accord avant toute dépense, suppression irréversible ou modification système sensible.

## 11. Tests, suivi obligatoire et livraison

Crée `REQUIREMENTS.md` avec chaque exigence numérotée, son état (à faire, en cours, implémenté non testé, validé, expérimental ou bloqué), les fichiers concernés et les preuves. Maintiens un inventaire des sources étudiées/intégrées/rejetées avec raisons, ainsi qu'une matrice de compatibilité.

Ordre de travail depuis l’état existant : vérifier l’avancement et corriger les blocages → catalogue et découverte de sources (priorité continue) + premiers moteurs réellement utilisables → diagnostic Wand en parallèle sans bloquer le reste → adaptateurs spécialisés, scanner, sauvegardes et mods → atelier de tables/IA → classement, fonctionnalités avancées, optimisation et validation. Livre chaque tranche de bout en bout, sans maquette vide. Parallélise seulement les tâches indépendantes utiles. Maintiens un fichier `PROGRESS.md` avec le dernier commit, commandes exécutées, résultats, blocages et prochaine tâche précise ; actualise-le après chaque étape importante, pas uniquement à la fin d’une session. Réutilise les recherches et tests déjà documentés.

Utilise Superpowers pour TDD, débogage systématique et revues. Exécute `cargo fmt --check`, `cargo clippy`, `cargo test`, `cargo build --release` et GitHub Actions. Teste les fournisseurs, cache, erreurs, classement, détection de jeux hors catalogue et moteurs, téléchargements, moteurs, basculements, rollback, interface, installation et performances. Ajoute des fixtures et jeux solo de test autorisés par famille de moteur, tests de tables valides/invalides, fusion et réparation, sauvegardes corrompues, mods en conflit, génération IA avec et sans modèle, et découverte de sources sous quotas. Pour chaque adaptateur, prouve au moins un parcours réel sur un jeu accessible avant de le déclarer validé ; distingue les tests de détection des tests de cheats effectifs. Lance le binaire distribué et teste réellement l'utilisation en jeu sur plusieurs configurations et jeux accessibles. Ne confonds pas compilation, tests simulés et tests fonctionnels réels. Documente les tests réussis, échoués et non exécutés.

Livre le code source, dépôt GitHub, README, documentation, licences, FUCE.exe, version portable, installateur MSI, sommes SHA-256, rapports de tests, matrice de compatibilité et captures réelles. Ne qualifie pas une version d'officielle tant que les exigences essentielles ne sont pas validées. Toute exigence bloquée doit être justifiée avec une alternative recherchée, sans abandonner le reste du projet.

Travaille concrètement, par étapes fonctionnelles et commits récupérables. Si une limite de session ou de quota t'oblige à t'arrêter, sauvegarde l'avancement et les prochaines tâches pour reprendre exactement au même endroit. Évite les analyses répétitives, la surarchitecture et les rapports inutiles : **économise les tokens en réutilisant le travail existant, pas en sacrifiant mes exigences.**

**Objectif final : FUCE doit viser la plateforme universelle de cheats solo la plus complète, avec le catalogue le plus vaste démontrable, plusieurs méthodes de cheats réellement fonctionnelles, une interface issue d’Impulse, une compatibilité maximale et la capacité de traiter des jeux inconnus. Ne confonds jamais un titre indexé avec un jeu dont un cheat fonctionne. Reprends immédiatement le travail à partir du dernier état vérifié.**
