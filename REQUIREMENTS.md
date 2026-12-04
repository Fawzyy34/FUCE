# Suivi de la reprise FUCE

Les exigences du [cahier des charges V2](FUCE_prompt_V2_universel.md) complètent le suivi initial. Les états sont propres à la branche `rework/impulse`. « Implémenté » exige un chemin joignable. La compatibilité confirmée exige un essai en jeu sur la configuration exacte.

| ID | Exigence | État | Mise en œuvre ou preuve attendue |
| --- | --- | --- | --- |
| 1.1 | Application Rust native Windows x64 | En cours | `impulse/crates/app`, vérification Windows 11 et Windows 10 |
| 1.2 | GPL, gratuité, absence de compte FUCE, d’abonnement, de publicité et de télémétrie ajoutée | Implémenté non testé | `LICENSE`, `impulse/LICENSE`, composition locale sans compte |
| 1.3 | Usage solo | Implémenté non testé | Sources et outils destinés aux jeux solo. Aucune intégration anti-cheat activée |
| 2.1 | Réutilisation directe du code d’Impulse et historique récupérable | Validé | Import `bb44843`, second parent `447bfce`, arbres Git identiques |
| 2.2 | Fusion du cache et des fournisseurs FUCE 0.1.0 | Validé | SQLite, registre et fiche testés sur le portable Windows 11 |
| 2.3 | Fusion d’autres projets selon licences et recherche sur forks et composants | En cours | `docs/sources.md`, dépendances upstream GPUI, sources CT sous licences vérifiées |
| 3.1 | Vérification des licences, périmètres et provenance des sources | En cours | Inventaire et exclusions dans `docs/sources.md` |
| 3.2 | Catalogue unifié, progression et synchronisation automatique initiale | Validé | Démarrage propre et résultats de synchronisation. 20 sources actives au [dernier relevé](docs/sources.md) |
| 3.3 | Synchronisation indépendante, cache hors ligne, cache initial distribuable | Validé | 406 références CT et 44 guides dans l’index de départ, transactions SQLite testées et catalogue conservé lors de réponses HTTP 403 |
| 3.4 | Recherche, filtres, découverte et jaquettes | En cours | Recherche et filtres natifs d’Impulse. Jaquettes tierces et découverte restent à couvrir |
| 3.5 | Téléchargement, mises à jour et provenance | Validé | Commit et SHA objet Git, export de Fate vérifié au SHA-256 depuis la fiche native. Liens FLiNG séparés |
| 3.6 | Fusion par identifiant, alias, édition et plateforme en conservant les variantes | En cours | Titres normalisés, AppID Steam sur correspondance de nom non ambiguë. Identifiants multi-boutiques et alias complexes manquants |
| 3.7 | Benchmark daté, en catégories distinctes, première place démontrée | En cours | `docs/sources.md`. Supériorité non établie |
| 3.8 | Wand, XiaoXing, GCM, Fearless, Open Cheat Tables, Hexorg, MBRKiNG, Mydev, Sugirukun, MrAntiFun, GamePressure, Cheat Evolution, GameCopyWorld et autres | En cours | Couverture et obstacles détaillés dans `docs/sources.md` |
| 4.1 | Réutilisation du thème d’origine, GPUI, navigation, dispositions, animations, ressources et contrôles Impulse | En cours | Thème, disposition et recherche comparés à l’amont. Contrôles en jeu non testés |
| 4.2 | Accueil explicite et index disponible au premier lancement | Validé | Démarrage du portable avec catalogue et fiche dès la première ouverture |
| 4.3 | Fiches jeux, favoris, réglages et diagnostics, FR/EN | Implémenté non testé | Vues d’Impulse et clés `fuce-*` dans les catalogues Fluent |
| 4.4 | Écrans spécialisés moteurs, compatibilités, historique et téléchargements | En cours | Les actions sont sur la fiche et les sources sur la page. Historique spécialisé à faire |
| 4.5 | Comparaison de captures sur des exécutables lancés | Validé | Captures Impulse 0.7.0 et FUCE sur le même poste, rapport de validation |
| 5.1 | Tables utilisables avec Cheat Engine et imports locaux | En cours | Téléchargement et export CT intègre, moteur tiers à ouvrir explicitement. Compatibilité d’une table à vérifier |
| 5.2 | Trainers autonomes FLiNG et autres utilisables depuis la fiche | À faire | FLiNG redirige vers l’éditeur. Les imports EXE restent archivés |
| 5.3 | Diagnostic Wand 12.75.0, Tophat et cause racine | Bloqué | `docs/wand-diagnostic.md`. Manifeste stable repéré, paire officielle 12.50/12.75 et journal reproductible manquants. Alternative native Wand et CT |
| 5.4 | Détection des versions Wand et distinction stable/bêta | Validé | Trois tests ciblés et détection réelle de Wand 12.76.0-beta00. L’inventaire ne valide aucune compatibilité |
| 5.5 | Versions officielles autorisées, isolation, déduplication, diagnostics et nettoyage confirmé | En cours | Inventaire en lecture seule. Téléchargement et gestion des versions non intégrés |
| 5.6 | Sélection, 12.50.0 en secours Nine Sols, basculement et rollback | À faire | Compatibilité Nine Sols rapportée uniquement. Les données par jeu/build/moteur/FUCE sont nécessaires |
| 6.1 | Classement 35/25/20/10/10, étoiles et justification | Expérimental | `src/ranking.rs`, calcul et garde-fous testés en isolation. Données de compatibilité vérifiées absentes |
| 6.2 | Sélection automatique et préférence manuelle mémorisée | À faire | Aucun score automatique publié en l’absence de données |
| 6.3 | Compatibilité confirmée, déclarée, inconnue et incompatible | En cours | Modèle à quatre états. Les offres actuelles sont inconnues et affichées ainsi |
| 6.4 | Steam, Epic, GOG, Xbox, Ubisoft, EA, Battle.net, manuel, builds et éditions | En cours | Détection Steam FUCE et inventaire amont conservés. Couverture de correspondance par boutique à valider |
| 6.5 | Architectures, erreurs, intégrité, récupération et mise à jour avec rollback | En cours | Validation des métadonnées, transactions, marquage d’export. Gestion de cycle moteur et tests de reprise à compléter |
| 6.6 | Windows 10/11 x64 et Intel/AMD/NVIDIA | En cours | Matrice séparée. Aucune généralisation matérielle |
| 7.1 | Overlay, hotkeys, profils, cartes, minicarte et téléphone | En cours | Code d’Impulse conservé. Exécution en jeu et portée fonctionnelle dépendantes des capacités du moteur |
| 7.2 | Hors ligne, favoris, historique et diagnostics | En cours | SQLite hors ligne, favoris Impulse, diagnostics de synchro. Historique et tests de restauration à compléter |
| 7.3 | Fournisseurs et moteurs indépendants, démarrage, RAM, CPU et recherche | En cours | Traits amont, fournisseur agrégateur et tâches indépendantes. Mesures à consigner |
| 7.4 | Intégrité, archives, entrées non fiables, identifiants et moindre privilège | Implémenté non testé | Aucun nouveau flux de mot de passe. Aucun moteur externe démarré. Export validé et marquage Windows. L’extraction de trainers est à faire |
| 7.5 | Pas de contournement ni d’altération de Defender, confirmation préalable des opérations sensibles | Implémenté non testé | Composition FUCE sans backend Wand, fichiers externes jamais exécutés automatiquement |
| 8.1 | Suivi numéroté, inventaire des sources et matrice | Implémenté non testé | Ce fichier, `docs/sources.md`, `docs/compatibilite.md` et diagnostic Wand |
| 8.2 | Fmt, Clippy, tests, construction release et GitHub Actions | En cours | `.github/workflows/windows.yml`, preuves de validation à ajouter |
| 8.3 | Tests en jeu sur plusieurs jeux, configurations et installation | À faire | Moteurs et jeux à valider, vérification MSI en environnement distinct |
| 8.4 | Sources, dépôt, README, licences, binaire, portable, MSI, SHA-256, rapports et captures | En cours | Branche de reprise, `packaging/build.ps1`; pas de release officielle avant validation des exigences essentielles |

## Exigences ajoutées en V2

| ID V2 | Exigence | État | Mise en œuvre ou preuve attendue |
| --- | --- | --- | --- |
| 3.1 | Catalogue typé des mods, scripts et éditeurs de sauvegardes | En cours | 44 liens de guides, distincts des tables et trainers. Entrées de mods et scripts à faire |
| 3.2 | Découverte autorisée, suggestions, dédoublonnage des miroirs et quarantaine | Validé | Recherche GitHub, estimation par arbre Git, revue et sélection, vérification de licence, exclusion persistante et téléchargement de la table approuvée. Voir `tests/discovery.rs` |
| 3.3 | SDK de fournisseur, recherche périodique, ETag, quotas, reprise, exclusions et interface de gestion | En cours | Découverte horaire, actualisation manuelle, pagination, ETag, backoff GitHub, liste de dépôts et approbation. Intervalles configurables et SDK externe à faire |
| 4.1 | Éditeur de sauvegardes, scanner mémoire, mods, atelier de tables et IA intégrés aux composants Impulse FR/EN | En cours | Éditeur MZ relié au panneau natif. Autres interfaces à faire |
| 6.1 | Fiches de jeux hors catalogue, installation manuelle, glisser-déposer, version, build, architecture, moteur et confiance | À faire | Ajouter la détection locale et l’édition de l’identification |
| 6.2 | Adaptateurs indépendants et réversibles pour toutes les familles du §6, profils et diagnostics | En cours | src/mz_save.rs couvre l’argent d’une sauvegarde de bureau standard MZ. Aucun support en jeu confirmé pour un adaptateur |
| 7.1 | Atelier CT avec inspection statique, édition, diff, fusion, vérification des types, références, scripts et dépendances | En cours | Inspection XML des tables enregistrées, repérage des scripts et fichiers intégrés. Édition, diff, fusion et analyse des dépendances à faire |
| 7.2 | Scanner mémoire réutilisé, typage, filtres, historique, observation, édition et export | À faire | Tester dans des jeux de démonstration autorisés et documenter la portée |
| 7.3 | IA locale facultative pour génération, adaptation, réparation et validation des CT | À faire | Gérer provenance, limites, absence de modèle, contrôle manuel, diff et rollback |
| 8.1 | Éditeur de sauvegardes structuré, profils, prévisualisation, sauvegarde, export et restauration | Expérimental | .rmmzsave MZ standard, aperçu du montant et copie atomique sans écrasement. Autres valeurs et formats à faire |
| 8.2 | Formats JSON, XML, RPG Maker, Ren’Py, Unity, Unreal et autres formats autorisés | En cours | Un sous-ensemble MZ de bureau. Identification par jeu et formats supplémentaires à documenter |
| 8.3 | Gestion des mods, versions, dépendances, ordre, conflits, profils, sauvegarde et désinstallation | À faire | Étudier les chargeurs existants, tester conflits et restauration |
| 9.1 | Recommandations pour trainers, tables, mods, éditeurs et fournisseurs | À faire | Étendre le classement existant aux catégories V2 avec des preuves par jeu et build |
| 11.1 | Journal de reprise par jalon, commandes, résultats, blocages, prochaine action | Validé | [PROGRESS.md](PROGRESS.md) dans le dépôt |
| 11.2 | Fixtures et parcours réels par famille, quotas, tables, mods, sauvegardes, IA avec et sans modèle | En cours | Fixtures des fournisseurs et du format MZ. Parcours en jeu, mods et IA à faire |

## Reprise

Poursuivre sur `rework/impulse`. L’entrée native est `impulse/crates/app/src/main.rs` et l’adaptateur est `impulse/crates/client/src/catalog.rs`. Le catalogue initial se reconstruit avec `cargo run --locked --no-default-features --example catalog_seed`. Pour les recherches Wand, conserver séparément les observations rapportées et les versions réellement inspectées.
