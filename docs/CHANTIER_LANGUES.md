# Chantier packs de langue — note des tâches

Découpage : `decoupage-2026-12-02-packs-langue.md` (vault IA-OS). Cadrage : `docs/CADRAGE_LANGUES.md`. Un § par tâche ; le § Relais sert à la règle « Relais » du CLAUDE.md.

## Tâche 0

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 1

- **Fait** : l'interface passe en pack. `langues/{fr,en}/langue.json` ; `langues/en/interface.json` = `en.ts` + `en-server.ts` fusionnés (1 449 clés, `en` l'emporte sur les 3 doublons, comme avant) ; `en.ts` et `en-server.ts` supprimés. Rust : `crates/cli/src/langues.rs` (packs embarqués par rust-embed, repli sur l'anglais, `resolve`, `translate`) ; routes `api/langues` et `api/langues/<code>/interface` ; `UiLanguage` et `UiLang` deviennent des codes (`UiLanguage::AUTO/FR/EN`, `from_code` : `auto` ou 2-3 lettres minuscules ; `resolve(system, packs)`) ; filtre de `ui_state.rs` ouvert aux codes ; menu de l'icône : texte français = clé du pack, anglais écrit en Rust en repli. Page : `i18n.ts` (`setPack`, `resolveLanguage(choice, système, packs)`, modèles à valeur triés du plus précis au plus général), `i18n.svelte.ts` (`init` lit la liste puis le pack **avant** d'afficher, dans `boot.ts`), `Lang` = `string`, liste des langues du réglage tirée des packs. Tests : `i18n.test.ts` lit les JSON ; nouveau test « aucune traduction orpheline » (page ou texte Rust/`crates/*/data`) ; cas d'ouverture (`es`, `auto` sous `es-MX`/`de-DE`, clé absente → anglais) en vitest et en Rust. Contrôles : `cargo fmt`, `clippy -D warnings`, `cargo test --workspace` (1 182 passés, 40 suites), `npm run check` (0 erreur), `npm test` (215), `npm run build`.
- **Pièges** : (1) 8 traductions que la recherche littérale ne retrouve pas dans le Rust, gardées dans `UNMATCHED` (`i18n.test.ts`) : 2 assemblées en Rust (`Collé — micro faible…`, `Le nom est trop long (40…)`), 6 **à trancher** (`désinstallation impossible`, `restauration impossible`, `Texte refusé`, `Adresse refusée`, deux messages « modes masqués du fichier » : probablement orphelines). (2) Les modèles à valeur de la page (`Collé en {language}`) passent maintenant avec ceux du Rust : sans tri par précision, ils masquaient `Collé en {language} — micro faible…`. (3) macOS n'a pas `\b` dans `sed` : utiliser `perl -pi`. (4) `ui/dist` doit être construit avant `cargo test` (rust-embed). (5) Pas de cas dans `fixtures/langues.json` : le format de `fixtures/` est rigide, les cas du cadrage § 9 (lot 1) sont des tests vitest et Rust. (6) Non vérifié en direct : la route et l'affichage dans une vraie fenêtre (essai à faire en tâche 2 avec le pack `es`).
- **Relais** : pour la tâche 2 : ajouter `langues/es/{langue.json,interface.json}` (clé = texte français ; une clé absente retombe sur l'anglais) ; `i18n.test.ts` ne vérifie encore que `en` : étendre aux packs de langue (valeurs `{…}` identiques, clés ⊆ celles de `en`). `format.ts` ne distingue que `fr`/`en` (nombres, Mo/MB) : `es` aurait le format français ; `Dictionary.svelte` filtre les signes sur `fr`/`en`/`both` ; l'Aide non-fr montre `HelpEn` (Aide en Markdown : lot 2). Le menu de l'icône cherche `fr → es` dans le pack : ajouter les textes du menu au pack `es` pour le traduire.

## Tâche 2

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 3

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 4

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 5

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 6

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 7

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 8

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 9

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 10

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 11

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 12

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 13

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 14

- **Fait** : 
- **Pièges** : 
- **Relais** : 

## Tâche 15

- **Fait** : 
- **Pièges** : 
- **Relais** : 
