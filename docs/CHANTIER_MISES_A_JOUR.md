# Chantier — mises à jour, lots 1 à 3

Note de la tâche (règle « Relais » du `CLAUDE.md`). Découpage : `~/Library/Mobile Documents/com~apple~CloudDocs/IA-OS/1 - Projets/scriibe/decoupages/decoupage-2026-11-29-mises-a-jour-lots-1-3.md`. Cadrage : `docs/CADRAGE_MISES_A_JOUR.md`.

## Tâche 0

- Fait :
- Pièges :
- Relais :

## Tâche 1

- Fait : trois clés minisign (Ed25519), une signature d'essai vérifiée avec chacune (29/11/2026).

| Clé | Identifiant | Clé publique | Clé privée |
|---|---|---|---|
| Courante | 750ABB33E0639E5D | `RWRdnmPgM7sKdfipEBKvC8Nxb/xel9Im/m8k4C7fsUVgAjk3sGKiCNXP` | Mac de l'auteur, `~/Library/Application Support/Scriibe-signature/scriibe-courante.key`, mot de passe (rangé dans son gestionnaire de mots de passe) |
| Secours | F781671658B12503 | `RWQDJbFYFmeB92pt7xGk7lKlnDU+VXscNLATEO9/Hhaei+Yl9Olmq26w` | Note sécurisée du gestionnaire de mots de passe de l'auteur, seule copie (supprimée du Mac) ; mot de passe à part, sur papier. Écart à D1 (clé USB prévue), choisi par l'auteur |
| Essai | 00121529517D4136 | `RWQ2QX1RKRUSANBpFe83dHWojFXtB2Uk5bDTbTAi2xon6kkMXqnZ6Oz8` | Mac de l'auteur, `~/Library/Application Support/Scriibe-signature/scriibe-essai.key`, **sans mot de passe** (choix de l'auteur : signée par Claude pour le dépôt d'essai ; ne vaut que pour `depot-essai`) |

Clés publiques aussi dans le même dossier (`*.pub`).
- Pièges :
- Relais :

## Tâche 2

- Fait : manifeste signé de l'application (`crates/cli/src/web/manifest.rs`, branché dans `update.rs`), page Mise à jour (Release non vérifiable, mise à jour à la main, certificat Mac changé), contrôle `tools/verifier_sans_essai.sh` (CI, workflows de Release, `publier_macos.sh`). 959 tests verts, dont 20 nouveaux.

**Format 1, tel que codé.** Fichiers de la Release : `scriibe-manifest.json` (64 Ko au plus) et `scriibe-manifest.json.sig` (signature minisign, 4 Ko au plus, prehashed : celle que `minisign -S` fait par défaut).

```json
{
  "format": 1,
  "product": "scriibe",
  "version": "0.14.0",
  "date": "2026-12-01",
  "settingsSchema": 3,
  "uiStateVersion": 1,
  "app": {
    "windows-x64": {"name": "scriibe-windows-x64.zip", "size": 18343080, "sha256": "<64 hex>"},
    "macos-arm64": {"name": "Scriibe-0.14.0-macos.zip", "size": 21359614, "sha256": "<64 hex>", "signer": "<empreinte du certificat>"},
    "linux-x64":   {"name": "scriibe-linux-x64.zip", "size": 19000000, "sha256": "<64 hex>"}
  }
}
```

- Obligatoires : `format` (entier ≥ 1), `product` = `scriibe`, `version` (x.y.z sans « v », égale à l'étiquette), `settingsSchema`, `uiStateVersion` (entiers). `date` facultative.
- `app.<système>` : `name` (sans `/` ni `\`, nom exact du fichier de la Release), `size` (> 0), `sha256` (64 hex). Mac : `signer` obligatoire, l'empreinte `certificate leaf = H"…"` de `codesign -d -r- Scriibe.app` (aujourd'hui `6b1bdc4fd16781f1a157c9283da99b954851b087`, certificat « Scribe Dev »). Une entrée illisible est ignorée (système « sans fichier »).
- Évolution : champs, systèmes, variantes, `engines` inconnus ignorés ; `format` > 1 → « cette version se met à jour à la main » (lien vers la page de la Release).
- Ordre des contrôles : taille du manifeste → signature (clé courante ou secours ; + clé d'essai avec `depot-essai`) → `product` → `format` → champs → version = étiquette → fichier du système présent dans la Release → règle de version (`Purpose` : mise à jour strictement plus récente ; `Reinstall` et `GoBack` prêts pour les tâches 4 et 10) → téléchargement plafonné à `size` → taille et SHA-256 → décompression → Mac : certificat du fichier = `signer`, puis `codesign --verify -R=<exigence de la version installée>` sauf si la page a prévenu du changement.
- Dépôt d'essai, compilé avec `--features depot-essai` : `scarou/scriibe-depot-essai` (à créer à la tâche 3, nom fixé dans `update.rs`).

- Pièges :
  - Les manifestes de test (`crates/cli/src/web/testdata/`) sont signés par trois clés propres aux tests (A, B acceptées ; C inconnue), clés privées jetées : pour en ajouter un, regénérer des clés et resigner tout le dossier.
  - Clippy Windows (`x86_64-pc-windows-gnu`) impossible sur le Mac (pas de mingw) : la CI Windows le fera.
  - `minisign-verify` 0.3.0 ajouté (crates.io, sans dépendance) ; `sha2` 0.10 déjà dans `Cargo.lock`.
- Relais :

## Tâche 3

- Fait :
- Pièges :
- Relais :

## Tâche 4

- Fait :
- Pièges :
- Relais :

## Tâche 5

- Fait :
- Pièges :
- Relais :

## Tâche 6

- Fait :
- Pièges :
- Relais :

## Tâche 7

- Fait :
- Pièges :
- Relais :

## Tâche 8

- Fait :
- Pièges :
- Relais :

## Tâche 9

- Fait :
- Pièges :
- Relais :

## Tâche 10

- Fait :
- Pièges :
- Relais :

## Tâche 11

- Fait :
- Pièges :
- Relais :

## Tâche 12

- Fait :
- Pièges :
- Relais :

## Tâche 13

- Fait :
- Pièges :
- Relais :

## Tâche 14

- Fait :
- Pièges :
- Relais :

## Tâche 15

- Fait :
- Pièges :
- Relais :

## Tâche 16

- Fait :
- Pièges :
- Relais :

## Tâche 17

- Fait :
- Pièges :
- Relais :

## Tâche 18

- Fait :
- Pièges :
- Relais :

## Tâche 19

- Fait :
- Pièges :
- Relais :
