# Chantier — retour du bêta-testeur hispanophone (ROADMAP n°40 à 47)

Note de chantier des tâches 0 à 18 du découpage (chemin dans `CLAUDE.md`). Un § par tâche : Fait · Pièges · Relais. Contexte : retour du 01/12/2026, Windows 11, GTX 1650 4 Go.

## Tâche 0 — Mise en place

- **Fait** : créée le 02/12/2026 (CLAUDE.md pointé sur le découpage, note créée)
- **Pièges** :
- **Relais** :

## Tâche 1 — Dictée sans moteur : erreur visible

- **Fait** : moteur ou modèle absent → message sur la pastille « Moteur de transcription non installé → Moteurs et modèles » (idem modèle absent, et un message unique quand les deux manquent ; mêmes trois cas pour la mise au propre llama). `missing_both` ajouté au trait `Launcher` (`server.rs`). `install_hint()` renvoie « onglet Moteurs et modèles » partout (plus de `brew`/`winget`/PATH/« à côté de l'appli »). Traductions dans `en-server.ts`, écart noté dans `docs/ECARTS.md`. Test `missing_binary_and_model_together_…` + tests existants adaptés.
- **Pièges** : le texte arrivait déjà à la pastille (`fail_dictation(e.to_string())`) mais illisible pour un débutant ; la pastille n'a pas de lien cliquable, d'où la flèche « → Moteurs et modèles » dans le texte. Aucun encart dans la fenêtre (Accueil) : à voir en tâche 2 avec l'assistant. Le fixture `llama_status` garde son `install_hint` passé en paramètre (cas de Scribe).
- **Relais** : tâche 2 (assistant jamais fini sans moteur, langue « multi », choix du modèle « base »).

## Tâche 2 — Assistant : jamais fini sans moteur

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 3 — Indices et micro

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 4 — Vulkan proposé

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 5 — Whisper CUDA bêta

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 6 — README et guides

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 7 — Essai et publication 0.17.0

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 8 — Message 0.17.0 au testeur

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 9 — Cadrage dictées longues

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 10 — Dictées longues

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 11 — Mode mains libres

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 12 — Dictionnaire

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 13 — Conception de l'espagnol

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 14 — Langue « es »

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 15 — Signes et commandes en espagnol

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 16 — Essai et publication 0.18.0

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 17 — Message 0.18.0 au testeur

- **Fait** : 
- **Pièges** :
- **Relais** :

## Tâche 18 — Clore l'idée

- **Fait** : 
- **Pièges** :
- **Relais** :
