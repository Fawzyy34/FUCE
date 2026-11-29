# Audit de la préversion

## Choix de base

- **Impulse v0.7.0**, Rust et GPL-3.0. L’application utilise GPUI Kit et offre des fonctions d’overlay et de contrôle à distance. Son client Wand est couplé au chargement de composants Tophat dans un processus cible. FUCE utilise la même famille GPUI pour l’interface et un catalogue indépendant écrit pour ce projet. Aucun code d’Impulse n’est inclus dans FUCE. [Tag v0.7.0](https://github.com/tweak-for-me/impulse/tree/v0.7.0) · [Manifeste du workspace](https://github.com/tweak-for-me/impulse/blob/v0.7.0/Cargo.toml)
- **Game Cheats Manager**, C++ et GPL-3.0. Son téléchargement et sa gestion de trainers pour jeux solo servent de référence fonctionnelle. [Dépôt](https://github.com/dyang886/Game-Cheats-Manager)
- **GPUI Component / GPUI Kit** fournit le socle natif accéléré. La préversion utilise GPUI Kit 0.9.1 et sa couche Base pour la fenêtre et les champs texte. Les cartes et la navigation sont propres à FUCE. [Projet](https://github.com/longbridge/gpui-kit)
- **Apprentice**, GPL-3.0, documente un éditeur mémoire Windows avec import/export CT. **OpenForge AIO**, MIT, privilégie des déclarations TOML et un frontend Tauri. **Squalr** expose un scanner Rust. L’interopérabilité entre chaque moteur et l’ensemble du format Cheat Engine reste à mesurer. [Apprentice](https://github.com/digital-dev/Apprentice) · [OpenForge](https://github.com/satyajiit/openforge-aio) · [Squalr](https://github.com/Squalr/Squalr) · [Cheat Engine](https://github.com/cheat-engine/cheat-engine)

## Couverture

Wand et PLITCH publient des tailles de catalogue bien supérieures à la préversion. Les définitions diffèrent selon la source. Wand compte notamment des jeux avec guides et cartes et distingue plusieurs types de contenu. Son compteur ne mesure donc pas directement les références de trainers comparables à celles de FUCE. [Catalogue Wand](https://wand.com/games) · [Présentation PLITCH](https://plitch.zendesk.com/hc/en-001/articles/37834494013085-What-is-PLITCH)

Le catalogue FLiNG exploité couvre l’index A–Z publié depuis mai 2019. L’archive antérieure, XiaoXing, les flux GCM, Fearless Revolution, Open Cheat Tables, Hexorg, MBRKiNG, Sugirukun, MrAntiFun, GamePressure, Cheat Evolution et GameCopyWorld restent hors synchronisation. Hexorg ne présentait pas de licence de dépôt déclarée dans GitHub lors du relevé. Les répertoires communautaires servent à découvrir des sources. Chaque attribution et autorisation de distribution reste propre à ses fichiers. [Index FLiNG](https://flingtrainer.com/all-trainers/) · [Archive FLiNG](https://archive.flingtrainer.com/) · [Hexorg](https://github.com/Hexorg/CheatEngineTables) · [Index FMHY](https://fmhy.net/gaming-tools)

## Diagnostic Wand / Tophat

L’inspection statique du tag Impulse v0.7.0 a établi que le client identifie les fichiers installés de Tophat, utilise un service dans le processus cible ou un hôte de trainer selon le cas et échange les messages Tophat avec un serveur h2/gRPC. L’historique consulté comporte des changements dans la gestion des installations et dans le téléchargement des trainers. Ces éléments ne déterminent pas où est produit `verification_error` dans une version propriétaire de Tophat, ni la nature précise du contrôle qui échoue. [Installation dans Impulse](https://github.com/tweak-for-me/impulse/blob/v0.7.0/crates/wand/src/install.rs) · [Serveur Tophat](https://github.com/tweak-for-me/impulse/blob/v0.7.0/crates/wand/src/tophat/server.rs) · [Historique](https://github.com/tweak-for-me/impulse/commits/v0.7.0/crates/wand)

L’inventaire local n’a fourni aucun couple officiel 12.50.0 et 12.75.0 exploitable pour une comparaison. Les données privées du profil Wand ont été écartées. L’association avec Tophat 2.3.0 reste une hypothèse rapportée. La preuve demanderait des versions officielles appariées, le même jeu et build, un relevé des signatures par architecture et un journal reproductible. La matrice sépare strictement les résultats rapportés des tests de FUCE.

## Points de maintenance

- SQLite remplace le jeu de données d’un fournisseur dans une transaction. Une erreur réseau, une licence GitHub modifiée, un arbre tronqué ou un index FLiNG vide ou incomplet conserve la dernière copie valide.
- Les GitHub autorisés sont déclarés dans `src/providers.rs`. Chaque table correspond à un commit et à une empreinte d’objet Git. Le téléchargement HTTPS refuse les redirections, vérifie cette empreinte puis archive sous SHA-256. Les téléchargements sont limités à 16 Mio, les imports à 128 Mio. Une empreinte établit l’identité du fichier, pas son innocuité.
- La fusion normalise la casse, les accents et la ponctuation. La première version ne résout pas les alias complexes, les identifiants interboutiques ou les homonymes. Les chiffres comptent les clés de titre et chaque variante reste accessible.
- Les connexions réseau et la lecture des manifestes Steam sont hors du fil de l’interface. Les sources se synchronisent indépendamment. Les mises à jour d’un catalogue laissent les copies locales intactes. Le classement automatique, le moteur de compatibilité, les moteurs tiers et la mise à jour automatique de FUCE restent à développer.
