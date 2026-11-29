# Sources et couverture du catalogue

Relevé du 29 novembre 2026. Les bases des concurrents évoluent et leurs catégories de contenu diffèrent.

## Sources actives dans FUCE

| Source | Accès et périmètre | Références |
| --- | --- | ---: |
| [FLiNG](https://flingtrainer.com/all-trainers/) | Index public A–Z, liens vers les pages de l’éditeur | 767 liens |
| [Mydev](https://github.com/bbfox0703/Mydev-Cheat-Engine-Tables) | GPL-3.0. Tables de l’auteur, attribution Open Cheat Tables (OCT). Répertoires d’outils, fixtures et tables ciblées hors périmètre écartés | 144 CT |
| [Minnowo](https://github.com/Minnowo/cheat-engine-tables) | GPL-3.0. Apple Worm 2, Fate et Plants vs. Zombies | 3 CT |
| [David Kendig](https://github.com/DavidKendig/Cheat-Engine-Tables) | MIT. Pillars of Eternity | 1 CT |
| [Ninsec](https://github.com/Ninsec/sekiro-shadows-die-modify) | MIT. Sekiro: Shadows Die Twice | 1 CT |
| [Jisopo](https://github.com/jisopo/CheatEngineTables) | GPL-2.0. Sélection de jeux surtout anciens, avec variantes de version. Variante GOG de Deliver Us The Moon retenue. Titres multijoueur et titre non identifié écartés | 38 CT |
| [mrowrpurr](https://github.com/mrowrpurr/MyCheatEngineTables) | 0BSD. RPG classiques et récents. Expérimentation et table Halo écartées | 12 CT |
| [SuiMachine](https://github.com/SuiMachine/CheatEngine-Scripts) | WTFPL. Correctifs de caméra et de rendu, débogage local et jeu solo. Copie AquaNox écartée | 6 CT |
| [SeryogaSK](https://github.com/SeryogaSSK/Cheat-Enable-Table-by-SeryogaSK) | GPL-3.0. Cinq tables solo maintenues en 2026. Toys Co. compté une fois | 5 CT |
| [INSIDE FreeCam](https://github.com/sashaok123/playdead-INSIDE-FreeCam) | Unlicense. Caméra libre pour INSIDE | 1 CT |
| [Heysyn](https://github.com/sheysyn/NFS_UGs_and_MW_clutch_trainer) | MIT. Mod d’embrayage pour les Need for Speed historiques, dérivé du [projet MIT de clod44](https://github.com/clod44/NFSU2Clutch) | 3 CT |
| [ItsAllAboutTheCode](https://github.com/ItsAllAboutTheCode/cheat-engine-tables) | GPL-3.0. Tables de butin Utawarerumono, avec deux builds de Monochrome Mobius. Tables de validation de contenu et d’attachement automatique écartées | 4 CT |
| [zoomdbz](https://github.com/zoomdbz/Cyberpunk-2077-Cheat-Engine-Cheat-tables) | GPL-3.0. Table historique de Cyberpunk 2077 publiée en 2020 | 1 CT |
| [Med0x](https://github.com/Med0x/CheatEngineProjects) | GPL-3.0. Tables de l’auteur pour Plants vs. Zombies et Splash Carnival | 2 CT |
| [ike9000e](https://github.com/ike9000e/Ninja-Gaiden-2-Cheat-List-Collection) | GPL-3.0. Ninja Gaiden II Xbox 360 via Xenia | 2 CT |

Les 14 dépôts sont publics et gratuits à consulter. Le relevé a vérifié les fichiers de licence des dépôts et la présence des tables dans les arbres Git. FUCE vérifie l’identifiant de licence au rafraîchissement et associe chaque table à son dépôt, à un commit et à l’empreinte de son objet Git. Les téléchargements passent directement par GitHub et sont vérifiés avant mise en cache. Le catalogue initial contient les références et leurs attributions. Les fichiers CT restent hébergés chez leurs auteurs.

L’index FLiNG sert à la navigation vers les pages publiques. Le [robots.txt de FLiNG](https://flingtrainer.com/robots.txt) laisse accessible l’index A–Z et écarte ses répertoires de téléchargement et de pièces jointes. La licence de réutilisation des exécutables FLiNG reste à établir.

L’import local de `.CT` et `.EXE` est disponible sans fournisseur distant. Il ne fait pas partie des chiffres publics ci-dessous.

## Mesures FUCE

| Mesure | Relevé |
| --- | ---: |
| Fournisseurs distants synchronisés | 15 |
| Entrées distantes | 990 |
| Tables CT référencées et adressables au téléchargement | 223 |
| Empreintes d’objets Git distinctes pour les CT référencées | 223 |
| Clés de titre normalisées avec table CT | 207 |
| Pages FLiNG distinctes et clés de titre normalisées FLiNG | 767 |
| Clés de titre présentes dans les deux ensembles | 53 |
| Clés de titre normalisées de l’ensemble | 921 |
| Exécutables de trainers livrés ou téléchargés depuis un fournisseur FUCE | 0 |
| Compatibilités en jeu confirmées par ce relevé | 0 |

Les dix dépôts ajoutés apportent 74 tables. Le nombre de clés mesure les titres regroupés après normalisation de la casse, des accents et de la ponctuation et application d’alias par source. Une édition, un titre localisé ou un homonyme peut encore demander une correspondance manuelle. Chaque version d’une table conserve son propre chemin et sa révision.

Le relevé des tables provient de la synchronisation utilisée par [le générateur de catalogue initial](../examples/catalog_seed.rs). L’index FLiNG a été interrogé avec le code de FUCE. Un essai indépendant a téléchargé la table de Jisopo pour I Am Alive, de 14 076 octets, depuis son commit public et vérifié son empreinte Git avant la copie locale. Cette vérification porte sur le fichier de cet essai. [Test reproductible](../tests/live.rs)

Le rafraîchissement complet des dépôts peut utiliser 42 appels à l’API GitHub. Le débit anonyme dépend de la limite par IP et peut être partagé avec d’autres clients. Les erreurs d’accès, de licence et les retours incomplets détectés conservent le dernier instantané valide du fournisseur. [Limites GitHub](https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api)

## Comparaison

| Catalogue | Jeux déclarés ou mesurés | Autres unités publiées | Source du relevé |
| --- | ---: | --- | --- |
| FUCE | 921 clés de titre | 223 CT adressables et 767 liens de trainers | Mesures ci-dessus |
| Wand / WeMod | Plus de 4 000 jeux pris en charge | Près de 9 000 mods ajoutés à des jeux existants en 2025, aucun total de fichiers dans cette annonce | [Annonce Wand de février 2026](https://wand.com/de/news/changes-to-wands-free-plan) |
| PLITCH | Plus de 5 800 jeux | Plus de 80 000 options Premium, plus de 28 000 options Basic | [Comparatif de PLITCH](https://blogs.plitch.com/en/blog/plitch-vs-wemod-pc-cheat-tool-comparison), consulté le 29 novembre 2026 |
| Cheat Happens / Aurora | 10 351 jeux | 47 813 trainers, catalogue complet Premium | [Index Cheat Happens](https://www.cheathappens.com/trainers.asp), consulté le 29 novembre 2026 |
| Freeplay | 7 034 jeux annoncés | 8 896 tables converties et 258 041 options, données issues de Fearless Revolution | [Dépôt Freeplay](https://github.com/antaresjay/freeplay), consulté le 29 novembre 2026 |
| Game Cheats Manager | Total de jeux uniques indisponible | 20+ GCM, 500+ communauté, 1 100+ FLiNG, 50+ XiaoXing et 1 800+ tables, chiffres annoncés par catégorie | [Page GCM](https://gamezonelabs.com/products/gcm), consultée le 29 novembre 2026 |
| MrAntiFun | Total de jeux uniques indisponible | Environ 5 100 fils de discussion dans la section Game Trainers | [Forum MrAntiFun](https://mrantifun.net/), consulté le 29 novembre 2026 |

À titre indicatif, les compteurs de jeux déclarés dépassent les 921 clés FUCE de plus de 3 079 pour Wand, plus de 4 879 pour PLITCH, 9 430 pour Cheat Happens et 6 113 pour Freeplay. Les règles de déduplication, le niveau de couverture par plateforme et les builds pris en charge varient selon le catalogue. Une option de jeu, un fichier CT, une version de trainer et un lien externe sont des unités distinctes. La première place mondiale reste non démontrée.

## Sources étudiées hors synchronisation intégrale

| Source | Résultat de l’examen |
| --- | --- |
| [Wand / WeMod](https://wand.com/terms) | Client officiel et catalogue public. Aucun flux tiers autorisé ni licence de redistribution des exécutables établi. |
| [FLiNG Archives](https://archive.flingtrainer.com/) | HTTP 200 et 464 liens RAR relevés dans l’index historique. Le site ne fournit pas de fiches de jeu individuelles pour cette archive. Les entrées sont des liens de téléchargement directs et la réutilisation des binaires reste à établir. |
| [XiaoXing](https://gamezonelabs.com/products/gcm) | Auteur référencé par GCM. Aucun index tiers documenté avec autorisation de mise en cache ou de réutilisation établi. |
| [GCM Trainers](https://github.com/dyang886/Game-Cheats-Manager) | GCM décrit ses trainers exclusifs comme open source. Le dépôt GPL-3.0 identifié porte sur le client. L’[index public](https://gamezonelabs.com/products/gcm/trainers) ne fournissait aucun résultat dans la réponse lue. Les URL source, licences des fichiers et critères solo des trainers exclusifs restent à vérifier individuellement. |
| [GCM Community](https://gamezonelabs.com/products/gcm) | Dépôts soumis par des utilisateurs, y compris des fichiers trouvés ailleurs. La revue du service et la licence de son client ne couvrent pas la provenance ou l’autorisation de redistribution de chaque fichier. |
| [Fearless Revolution](https://fearlessrevolution.com/) | Forum multi-auteurs, pièces jointes et produits distincts. Autorisation et provenance à établir par table. |
| [Open Cheat Tables](https://opencheattables.com/) | Forum multi-auteurs. Le sous-ensemble explicitement licencié et attribué de Mydev est actif via son dépôt d’auteur. |
| [Hexorg](https://github.com/Hexorg/CheatEngineTables) | 5 606 chemins CT dans l’arbre Git consulté. Le dépôt décrit un agrégat de forums à filtrer et GitHub ne déclare aucune licence de dépôt. |
| [MBRKiNG](https://github.com/MBRKiNG/CE-Tables) et [atul1503](https://github.com/atul1503/Cheat-Engine-Tables) | Collections GitHub sans licence de dépôt déclarée ni autorisation uniforme établie pour les fichiers. |
| [Sugirukun](https://github.com/sugirukun/Cheat-Engine-Tables) | Fork GPL-3.0 de Mydev, 292 commits derrière et aucun commit propre au relevé. Les 154 chemins CT reprennent les mêmes tables ou des révisions antérieures. |
| [MrAntiFun](https://mrantifun.net/) | Index et forum publics. Licence de redistribution des trainers et flux tiers autorisé non établis. Le catalogue Wand comprend aussi du travail de cet auteur. |
| [GamePressure](https://www.gamepressure.com/info/?v=terms-of-use) | Téléchargements publics pour usage personnel. Les conditions réservent la reproduction et renvoient vers l’éditeur pour une autorisation de réutilisation. |
| [Cheat Evolution](https://cheatevolution.com/terms-of-service/) | Offre propriétaire et forum où les auteurs gardent leurs droits. Le site reçoit une licence pour son propre service. [Conditions du forum](https://forum.cheatevolution.com/help/terms/) |
| [GameCopyWorld](https://gamecopyworld.eu/disclaimer.shtml) | Archive qui mêle contenus de plusieurs auteurs et correctifs de protections de disque, avec des conditions de téléchargement limitées. |
| [Apprentice](https://github.com/digital-dev/Apprentice) | Moteur GPL-3.0 avec profils JSON et conversion CT. L’arbre étudié ne contient pas de collection CT prête à synchroniser. |
| [OpenForge AIO](https://github.com/satyajiit/openforge-aio) | Moteur MIT dont les profils déclaratifs utilisent principalement TOML. L’arbre étudié ne contient pas de collection CT. |
| [Freeplay Tables](https://github.com/antaresjay/freeplay-tables) | Corpus de tables converties depuis Fearless Revolution, sans licence de dépôt déclarée. Les crédits et la procédure de retrait ne fournissent pas d’autorisation de chaque auteur. |
| [ObsceneNameHere](https://github.com/ObsceneNameHere/CheatTables), [TheRedBull](https://github.com/TheRedBull/CheatEngine_PickCrafter) | Dépôts licenciés avec matériel de provenance mixte ou dont le mainteneur précise qu’il n’est pas l’auteur original. |
| [Ritansh2004](https://github.com/Ritansh2004/Cheat-Engine-Cheat-Tables), [voidfiction](https://github.com/voidfiction/cet-astroneer) | Dépôts licenciés, sans fichier CT dans l’arbre public étudié. |
| [The Grand Archives](https://github.com/The-Grand-Archives) | Licence selon le dépôt, et présence de jeux protégés. Aucun dépôt de cette organisation inclus dans l’intégration actuelle. |

Les inventaires de forums et les agrégateurs restent des pistes de découverte. Une extension de la couverture passe par les sources d’auteur avec licence par fichier, un index tiers explicitement autorisé, ou l’import d’un fichier local obtenu par l’utilisateur.
