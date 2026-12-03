# Chantier — menu de gauche repliable et hors ligne strict

ROADMAP n°38 (menu repliable) et n°36 (option « hors ligne strict »). Découpage : `decoupage-2026-12-03-menu-hors-ligne.md` (dossier du projet dans le carnet). Version visée : **0.21.0**. Cette note est la « note de la tâche » de la règle Relais du `CLAUDE.md`.

## Décisions (03/12)

Décidées par l'auteur :

- **D1 (n°38)** : replier les groupes du menu de gauche (clic sur le titre d'un groupe), état retenu d'une ouverture à l'autre ; le groupe de l'onglet ouvert reste visible. L'onglet Commandes n'est pas touché.
- **D2 (n°36, mise à jour de Scriibe)** : exception sur clic. Vérification automatique coupée ; « Vérifier maintenant » reste, avec une ligne qui dit qu'il va sur GitHub.
- **D3 (n°36, téléchargements)** : exception sur clic. Rien d'automatique (dont la mise à jour des moteurs au lancement) ; un téléchargement ou une recherche Hugging Face demandés par un bouton restent permis, avec la mention « en ligne ».
- **D4 (n°36, moteur en ligne choisi)** : refus + message. Choix Deepgram et OpenRouter grisés dans les Réglages ; une dictée avec un moteur en ligne est refusée avec un message qui dit de passer en local ; aucun repli silencieux.

Par défaut (proposées avec le découpage) :

- **D5** : « Tester la clé » Deepgram/OpenRouter bloqué aussi.
- **D6** : LM Studio ou Ollama à une adresse non locale (ni `localhost`, ni `127.0.0.1`, ni `::1`) traités comme en ligne.
- **D7** : les commandes vocales qui ouvrent une recherche (Google, Amazon, YouTube, Wikipédia) ne sont pas concernées : Scriibe n'envoie rien, il ouvre le navigateur à la demande ; l'Aide le dit.
- **D8** : Scribe n'a pas cette option : écart noté dans `docs/ECARTS.md` ; un fichier de réglages de Scribe se relit sans erreur (option absente = décochée).

Règles communes : commit local entre deux tâches, pas de push hors publication (tâche 7) ; aucun cas de `fixtures/` modifié ; empreinte de prompt `4ed86f0c1c154918` inchangée ; tout texte de l'interface en fr, en, es (`docs/I18N.md`).

## Tâche 0 — Mise en place

- **Fait** : CLAUDE.md pointé sur le découpage ; cette note créée.
- **Pièges** :
- **Relais** :

## Tâche 1 — Menu de gauche repliable

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 2 — Inventaire réseau

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 3 — Hors ligne : moteurs

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 4 — Hors ligne : mises à jour et téléchargements

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 5 — Réglage dans l'interface

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 6 — Relecture sécurité

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 7 — Essai et publication 0.21.0

- **Fait** :
- **Pièges** :
- **Relais** :

## Tâche 8 — Clore l'idée

- **Fait** :
- **Pièges** :
- **Relais** :
