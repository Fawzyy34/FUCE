# Journal de reprise FUCE

## 29 novembre 2026

- Base rework/impulse au commit b42a712e53f67d9e5987ccbbad88a45266c62480. L’import exact d’Impulse 0.7.0 est conservé en bb44843. La [CI Windows de la base](https://github.com/Fawzyy34/FUCE/actions/runs/46239469785) a réussi.
- Le [V2](FUCE_prompt_V2_universel.md) a été lu intégralement et ajouté à la racine au commit 4107a2b. Son SHA-256 correspond au document fourni, e686e87c0d54e43e35fe8d6ad1e697b15cac2d20a5ff04f9b2558fea5c4b7745.
- Base mesurée avant ce lot. 15 sources, 990 références distantes, 223 tables, 767 pages FLiNG et 921 clés de titre. Les unités et les exclusions sont détaillées dans [l’inventaire](docs/sources.md). Cette mesure ne confirme aucune compatibilité en jeu.
- Le catalogue mesure désormais 18 sources, 1 038 références et 947 clés de titre, soit 26 de plus. Parmi ces titres, 925 ont une table ou un lien FLiNG et 22 ont uniquement un guide de sauvegarde. Le cache initial comprend 227 tables référencées et 44 guides. Aucune compatibilité en jeu n’a été mesurée.
- Les tests réseau ciblés ont validé les quatre nouveaux téléchargements CT, les 44 guides du catalogue épinglé et les 767 liens FLiNG. Les quatre CT ont été enregistrées dans SQLite, relues et analysées sans exécution. La synchronisation complète de tous les dépôts reste à refaire après renouvellement du quota GitHub.
- Les tests de format MZ vérifient l’ouverture, la modification de l’argent, la conservation octet pour octet du reste du JSON, le refus d’écrasement et le rejet des flux corrompus. L’éditeur est expérimental jusqu’à une vérification en jeu. L’inspecteur CT vérifie l’empreinte avant de lire le XML et refuse les fichiers modifiés ou invalides.
- Wand 12.75.0 et Tophat restent au dernier [diagnostic documenté](docs/wand-diagnostic.md). La paire officielle reproductible et les journaux comparables sont toujours nécessaires pour conclure.

Prochaine tâche V2. Ajouter la découverte de dépôts en quarantaine au panneau des sources et réutiliser la validation de provenance existante. Poursuivre en parallèle les essais sur un jeu MZ autorisé et l’analyse de tables avant ouverture explicite dans un moteur externe.
