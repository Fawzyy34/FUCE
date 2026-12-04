# Matrice de compatibilité

## Expériences communiquées avec Nine Sols

| Moteur | Client | Résultat rapporté | Reproduit avec FUCE |
| --- | --- | --- | --- |
| Wand 12.29.0 | Wand natif | Fonctionnel | Non |
| Wand 12.29.0 | Impulse 0.7.0 | Incompatible | Non |
| Wand 12.49.0 | Impulse 0.7.0 | Fonctionnel | Non |
| Wand 12.50.0 | Impulse 0.7.0 | Fonctionnel | Non |
| Wand 12.51.0 à 12.75.0 | Impulse 0.7.0 | Incompatibilités sur les versions effectivement testées | Non |
| Wand 12.76.0 bêta | Impulse 0.7.0 | `Plugin signature verification failed (reason=verification_error)` | Non |

Le build de Nine Sols, la liste exhaustive des versions intermédiaires testées et la correspondance exacte avec chaque version de Tophat sont inconnus. Aucun résultat de ce tableau ne s’étend à un autre jeu.

## FUCE 0.1.0

Cette section conserve le relevé historique de la préversion.

| Surface | Statut |
| --- | --- |
| Windows 11 x64 | Application et catalogue testés en local. Voir le rapport de validation livré avec la release. |
| Windows 10 x64 | Cible visée. Exécution sur un poste Windows 10 non vérifiée. |
| Steam | Inventaire local testé. Le numéro de build lu ne valide pas les trainers. |
| Epic, GOG, Xbox, Ubisoft Connect, EA App, Battle.net | Détection à venir. |
| Références FLiNG | Pages indexées. Compatibilité d’exécution inconnue. |
| Tables CT | Téléchargement et intégrité testés sur une table. Exécution inconnue. |
| Trainers autonomes | Import et stockage opaque. Exécution inconnue. |
| Wand et Tophat | Versions ci-dessus rapportées pour Nine Sols. Aucune prise en charge intégrée. |

## Branche de reprise Impulse

| Surface | État constaté |
| --- | --- |
| Windows 11 x64 | Impulse 0.7.0 et FUCE lancés. Vérification de l’interface à partir des captures des deux exécutables |
| Windows 10 x64 et autres configurations | À tester |
| Catalogue et cache | 20 sources et 1 108 titres normalisés, dont 20 couverts uniquement par un guide. Les 179 nouveaux téléchargements CT ont passé les contrôles Git et XML |
| Steam | Au moins une correspondance réelle avec jaquette observée dans la barre latérale d’Impulse. Build de jeu non établi pour cette fiche |
| Table Fate | Téléchargement et export validés. Exécution et compatibilité en jeu inconnues |
| Éditeur RPG Maker MZ Windows | Expérimental. Lecture et export d’une copie avec un nouveau montant testés sur une fixture de format standard. Aucun chargement en jeu vérifié |
| Universal Save Editor | 44 guides PC solo indexés. La compatibilité des versions des jeux reste à vérifier |
| Wand | Inventaire local en lecture seule. Wand 12.76.0-beta00 détecté. La 12.75.0 figure au manifeste stable de l’éditeur |
| Tophat, trainers autonomes, autres moteurs | Aucune exécution confirmée dans cette branche |
| MSI | Charge utile extraite et comparée au portable. Installation en environnement vierge non testée |
