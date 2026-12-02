# Cadrage — un pack par langue (ROADMAP n°39)

Conception seulement, rien n'est codé. Demande de l'auteur du 02/12/2026 : au lieu de langues codées en dur, un ensemble de fichiers par langue qui porte tout ce qui fait la spécificité d'une langue : traduction de l'interface, Aide, subtilités de la dictée (signes dictés, commandes vocales, hésitations), consignes de mise au propre, typographie. Rejoint le carnet du 30/11 (« interface et commandes vocales dans chaque langue », « ajouter une langue par un fichier dédié »). **Scribe n'a rien de tel** : tout ce qui suit est propre à Scriibe ; les comportements de Scribe (français, anglais) doivent sortir **identiques**.

Inventaire détaillé, fichier par fichier : `docs/CADRAGE_LANGUES_INVENTAIRE.md` (lu le 02/12/2026, commit `5c2102d`).

## 0. Ce qui existe

- **Quatre axes de langue, indépendants** : langue de dictée (`DictationLanguage` : `fr` `en` `es` `multi`), cible de traduction (`TranslationLanguage` : `en` `es` `de` `it` `pt`), langue d'interface (`UiLanguage` : `auto` `fr` `en`), langue des consignes (`PromptLanguage` : `Fr` `Es`, déduite de la dictée). Un pack de langue n'a pas à les coupler : une interface espagnole avec une dictée française reste possible.
- **Interface** : le texte français sert de clé (`t('…')`, ≈ 780 appels) ; `ui/src/lib/locales/en.ts` (≈ 1 036 clés) et `en-server.ts` (≈ 409 clés, textes venus de Rust, reconnus par égalité de texte) sont importés à la compilation. Menu de l'icône traduit en Rust (`tray_source.rs`). `type Lang = 'fr' | 'en'` en dur côté page, `UiLang { Fr, En }` côté Rust.
- **Aide** : `Help.svelte` (478 l.) et `HelpEn.svelte` (495 l.), jumeaux écrits à la main, structure comparée par `i18n.test.ts`. Guides d'installation et README en `.md` / `.en.md`.
- **Dictée** : 89 signes dans un seul tableau Rust (étiquette `Fr`, `En`, `Es`, `EsBare`, `Both`) ; ≈ 130 phrases de commandes intégrées en trois champs fixes (`phrases_fr/en/es`) ; ≈ 20 listes de mots (hésitations, ouvertures de réponse, mots de signes, accords, nombres) réparties dans 5 fichiers ; 19 phrases inventées par Whisper.
- **Mise au propre** : deux jeux de consignes (`prompt_text.rs` ≈ 40 constantes, `prompt_text_es.rs` ≈ 45) assemblés par deux fonctions jumelles ; empreintes `4ed86f0c1c154918` (fr, Scribe) et `803836907f9c19e9` (es). Dictées `en` et `multi` : consigne **française** (héritée de Scribe). Consignes de traduction et de réécriture de la sélection : françaises, hors empreinte.
- **Constat** : les textes et les listes sont déjà des données, mais les langues sont des `enum` câblés à 3 ou 4 valeurs et des `if spanish` dans une quinzaine de fonctions. Un pack demande donc d'abord de remplacer ces `enum` par un **code de langue** (`"fr"`, `"es"`…) qui pointe vers des données.

## 1. Principes

1. **Un dossier par langue**, embarqué dans l'exécutable pour les langues livrées ; le même format permet d'en ajouter une sans recompiler (§ 5).
2. **Le pack décrit, il ne programme pas.** Ce que l'inventaire classe DONNÉE passe dans le pack ; PARAMÈTRE devient un réglage du pack choisi parmi des comportements que le code connaît ; CODE reste en Rust (règles de grammaire propres à une langue : `word_guard` français, listes espagnoles par « guion »…). Une langue nouvelle qui demande une règle nouvelle demande du code.
3. **Français et anglais identiques à Scribe** : leurs packs sont une **extraction octet pour octet** de ce qui est en Rust aujourd'hui. Les deux empreintes ne bougent pas ; aucun cas de `fixtures/` n'est modifié ; tous restent verts à chaque lot.
4. **Rien de variable avant la dictée** : le pack est lu au lancement (ou au changement de langue), jamais pendant une dictée ; la consigne envoyée au modèle reste stable d'une dictée à l'autre.
5. **Repli sûr** : une clé absente d'un pack retombe sur l'anglais pour l'interface, sur le comportement « neutre » pour la dictée (aucun signe, aucune typographie, consigne française comme `en` aujourd'hui). Un pack invalide est **écarté entier**, avec un message à l'écran et au journal.

## 2. Forme d'un pack

```
langues/
  es/
    langue.json        identité et paramètres (§ 3)
    interface.json     "texte français" → traduction (page, menu de l'icône, messages Rust)
    aide.md            l'Aide, une rubrique par titre « ## »
    dictee.json        signes, commandes, hésitations, phrases inventées, listes des garde-fous
    consignes.json     consignes de mise au propre (facultatif)
    cas.json           cas de référence propres à la langue
```

- `fr/` n'a pas de `interface.json` (le français est la clé) ; il a tous les autres fichiers.
- Format **JSON** partout : lu nativement par la page et par Rust (`serde_json`, déjà là), facile à valider.

## 3. Contenu, domaine par domaine

| Domaine | Dans le pack (donnée) | Paramètre du pack | Reste du code |
|---|---|---|---|
| Identité | code ISO (`es`), nom dans la langue (« Español »), nom en français, sens d'écriture, formats de date et de nombre (`Intl`) | — | — |
| Interface | toutes les traductions (`en.ts` + `en-server.ts` fusionnés), menu de l'icône | — | `t()`, repli |
| Aide | `aide.md` | — | rendu Markdown, recherche, liens vers les onglets |
| Signes dictés | dit, motif, écrit, nature, « seul sur sa ligne », mots descriptifs (« el », « un »…) | listes dictées (oui/non, mot de puce), « à la ligne » dit seul | moteur d'application des signes, combinaison en `multi` |
| Commandes vocales | phrases des 8 commandes intégrées, sites de recherche, courriel, applications, mots pivots, paires de guillemets | — | reconnaissance, validation des phrases |
| Transcription | code envoyé à Whisper et à Deepgram | détection auto en `multi` | — |
| Hésitations, inventions | hésitations, reprises, phrases inventées sur silence | — | filtres |
| Garde-fous | mots d'ouverture d'une réponse, mots « déjà propre », mots de signes ignorés | contrôle mot à mot (oui/non) | `word_guard` (français seulement) |
| Mise au propre | lignes de consigne, phrases de style des modes, ligne de genre, exemples | tutoiement / vouvoiement, balises `<dictée>` | assemblage (une seule fonction au lieu de deux) |
| Typographie | — | espace insécable avant `; : ! ?`, style de guillemets (`« »` espacés, `« »` collés, `“ ”`), signes ouvrants `¿ ¡` | règles de retouche |
| Banc, phrases types, test de frappe | phrases | — | banc |
| Traduction (cible) | nom de la langue, 7 exemples traduits | — | consigne de traduction (française, D10) |

## 4. Ce qui change dans le code

- Les `enum` de langue (`DictationLanguage`, `Langs`/`Active`, `commands::Lang`, `PromptLanguage`, `UiLang`/`UiLanguage`, `type Lang` de la page) deviennent un **code de langue** validé contre les packs chargés. `multi` reste une valeur à part.
- `VoicePhrases { fr, en, es }` devient une table `code → phrases` ; le JSON des réglages garde les clés `fr`, `en`, `es` : un fichier de réglages existant (et celui de Scribe) se relit sans changement.
- `system_prompt_in` et `system_prompt_es` fusionnent en une fonction qui lit les lignes du pack ; les deux empreintes restent les mêmes.
- La page charge `interface.json` par une route `api/langues/<code>/interface` au lieu d'un `import` ; l'Aide par `api/langues/<code>/aide`. Le français reste la clé, donc les ≈ 780 appels `t()` ne changent pas.
- Les messages Rust traduits par égalité de texte : un test vérifie qu'aucune traduction n'est orpheline (aujourd'hui absent, fragile).

## 5. Ajouter une langue sans recompiler

- Packs livrés : embarqués (`rust-embed`, comme `ui/dist`).
- Packs ajoutés : `<dossier de données>/langues/<code>/`, lus au lancement, servis par la même route. Un bouton « Ouvrir le dossier des langues » dans les Réglages, et une ligne par pack trouvé (valide, écarté et pourquoi).
- Vérification au chargement, et en ligne de commande pour qui écrit un pack (`scriibe langue verifier <dossier>`) : JSON lisible, code ISO, motifs de signes compilables, pas de phrase de commande en double, collisions avec les autres langues de `multi`, couverture de l'interface (pourcentage de clés traduites, sans bloquer).
- Un pack ne peut ni exécuter de code, ni lire hors de son dossier : il n'apporte que du texte et des motifs.

## 6. Décisions

D1, D3, D4, D5 et D6 : **tranchées par l'auteur le 02/12/2026**, selon la proposition. Les autres : proposition, à confirmer au découpage.

| # | Sujet | Proposition | Pourquoi | Autre choix |
|---|---|---|---|---|
| D1 | Périmètre | Tout le tableau du § 3, livré par lots (§ 7) | La demande vise « tout ce qui fait la spécificité d'une langue » | Interface et Aide seulement (lots 1 et 2) : gain rapide, la dictée reste en dur |
| D2 | Clé de l'interface | Garder le texte français comme clé | ≈ 780 appels inchangés ; `i18n.test.ts` continue de servir | Identifiants (`settings.language.label`) : plus propre, refonte de toute la page |
| D3 | Format de l'Aide | Markdown (`aide.md`), avec une petite syntaxe pour les liens vers un onglet ; les deux Svelte disparaissent | Un traducteur n'écrit pas de Svelte ; plus de jumeau à tenir à la main | Garder Svelte pour fr et en, Markdown pour les autres : deux mécanismes |
| D4 | Langues ajoutées sans recompiler | Oui (lot 5), dans le dossier de données | Demande du carnet du 30/11 ; le bêta-testeur pourrait relire l'espagnol sans attendre une version | Non : toute langue passe par le dépôt et une version |
| D5 | Un pack ajouté peut-il remplacer un pack livré ? | Non : il ajoute un code nouveau ; il complète seulement les clés absentes d'un pack livré | Le français et l'anglais restent ceux de Scribe ; pas de dictée cassée par un fichier posé à la main | Oui, l'ajouté prime : liberté totale, support plus difficile |
| D6 | Consignes de mise au propre dans le pack | Oui pour fr et es (extraction, empreintes inchangées) ; facultatif pour un pack ajouté (absent → consigne française, comme `en` aujourd'hui) | Une consigne mal écrite dégrade toutes les dictées : la rendre facultative évite le pire | Consignes toujours en Rust : un pack ajouté n'a jamais de consigne propre |
| D7 | `multi` | Reste fr + en + es (langues livrées) ; un pack déclare s'il entre dans `multi`, le vérificateur refuse une collision | Plus de langues en `multi` = plus de faux signes | `multi` = toutes les langues installées |
| D8 | Typographie | Trois paramètres (§ 3) ; le français garde `french_typography` à l'identique (cas `typography.json`) | Couvre fr, es, en et la plupart des langues latines | Une règle par langue en code |
| D9 | Langue d'interface | `auto` choisit la langue du système si un pack existe, sinon anglais ; le menu liste les packs valides | Un Espagnol a son interface sans rien régler | — |
| D10 | Traduction (cible) et réécriture de la sélection | Inchangées (consignes françaises) ; seuls le nom et les exemples de la cible vont dans le pack | Hors empreinte, sans banc : y toucher est un autre chantier | — |
| D11 | Première langue nouvelle | Espagnol pour l'interface et l'Aide : brouillon par un modèle, relu par le bêta-testeur hispanophone (ROADMAP n°47) | Seul locuteur natif disponible, demande déjà faite | Attendre un traducteur |

## 7. Lots

| Lot | Contenu | Risque | Sortie |
|---|---|---|---|
| 1 | Interface : `interface.json` chargé par route, code de langue côté page et Rust, `UiLanguage` ouvert ; test des orphelines Rust ; pack `es` d'interface (D11) | faible | interface en espagnol |
| 2 | Aide en Markdown (fr, en, es) ; recherche et liens conservés | moyen (rendu, recherche) | Aide en espagnol |
| 3 | Dictée en données : signes, commandes, hésitations, inventions, listes des garde-fous extraits dans `dictee.json` (fr, en, es) ; `enum` remplacés par le code de langue | **élevé** (cœur, 399 cas) | aucun changement visible : tous les cas verts |
| 4 | Consignes et typographie : une seule fonction d'assemblage, paramètres typographiques | élevé (empreintes) | aucun changement visible : empreintes inchangées |
| 5 | Packs ajoutés : dossier de données, vérification, carte des langues, `scriibe langue verifier`, guide « Ajouter une langue » (fr, en) | moyen | une langue ajoutée par un fichier |

Les lots 1 et 2 apportent quelque chose à l'utilisateur ; les lots 3 et 4 sont une refonte sans effet visible, à faire **avant** le lot 5. Chaque lot : découpé avec `/superviser`, essayé sur Mac, Windows, Linux pour ce qui touche à l'interface.

## 8. Ce qui ne change pas

- Comportement en `fr`, `en`, `es`, `multi` : identique à 0.18.1, empreintes `4ed86f0c1c154918` et `803836907f9c19e9` comprises.
- Cas de `fixtures/` existants : aucun modifié ; ils deviennent les cas des packs fr, en, es (ils restent dans `fixtures/`, le pack les cite).
- Réglages existants et fichiers de profil : relus sans conversion.
- Journal, rapport et documentation du projet : en français.

## 9. Cas de référence à créer

Nouveau fichier `fixtures/langues.json` (propre à Scriibe), complété à chaque lot :

| Lot | Cas |
|---|---|
| 1 | clé absente du pack → texte anglais ; `uiLanguage` `es` relu ; `auto` sous un système `es-MX` → `es` ; sous `de-DE` sans pack → `en` |
| 3 | les 100 cas de `spoken_signs.json` et les 61 de `espagnol.json` passent par les packs ; phrases perso `voiceCommands.fr` d'un fichier de Scribe relues |
| 4 | empreintes fr et es inchangées après extraction ; deux dictées : messages identiques sauf le dernier |
| 5 | pack JSON illisible → écarté, message ; motif invalide → écarté ; code déjà livré → ne remplace rien ; collision en `multi` → refus ; pack sans consigne → consigne française |

## 10. Plus tard

- Consigne de mise au propre en anglais (`en` garde la française, héritée de Scribe).
- Contrôle mot à mot et banc dans une autre langue que le français (D9 et D13 de `docs/CADRAGE_ESPAGNOL.md`).
- Guides d'installation et README dans d'autres langues.
- Partage de packs entre utilisateurs (dépôt, téléchargement depuis l'application).
