# Ajouter une langue à Scriibe

🇬🇧 [English version](LANGUES.en.md)

Une langue de Scriibe est un **dossier de fichiers** (un « pack »). Les langues livrées (français, anglais, espagnol) sont embarquées ; tu peux en ajouter d'autres **sans compiler**, en posant un dossier dans le dossier de données de Scriibe. Format détaillé : `docs/I18N.md`. Dans l'Aide de l'appli : Apparence → « Ajouter une langue ».

## 1. Où poser le dossier

Dans le sous-dossier `langues` du dossier de données :

| Système | Dossier |
|---|---|
| macOS | `~/Library/Application Support/Scriibe/langues/` |
| Windows | `%APPDATA%\Scriibe\langues\` |
| Linux | `~/.local/share/scriibe/langues/` (ou `$XDG_DATA_HOME/scriibe/langues/`) |

Le plus simple : Réglages → Apparence → carte « Langues » → **Ouvrir le dossier des langues** (il est créé s'il manque). `SCRIIBE_DATA` déplace tout le dossier de données.

**Le nom du dossier est le code de la langue** : 2 ou 3 lettres minuscules (`it`, `pt`, `de`…). Exemple : `…/Scriibe/langues/it/`.

## 2. Les fichiers

| Fichier | Obligatoire ? | Rôle |
|---|---|---|
| `langue.json` | **oui** | `code` (le même que le nom du dossier), `nom` (dans la langue), `nomFr` (en français), réglages `dictee` (`multi`, `signesCommuns`, `listesDictees`, `aLaLigneSeul`, `motAMot`, `amorcesPartout` ; clé absente = faux) et `typographie` (`espaceInsecableAvant`, `guillemets`, `signesOuvrants`). Copie celui d'une langue proche (`langues/es/langue.json`). |
| `interface.json` | **oui** | « texte français » → traduction, pour l'interface (`langues/en/interface.json` est le modèle ; `{valeur}` doit rester identique). **Un `{}` suffit** : tout s'affiche alors en anglais. |
| `dictee.json` | non | Ce qui se dicte : `signes` (« virgule », « point d'interrogation »…, avec `dit`, `motif` regex, `ecrit`, `nature`), `commandes` (13 commandes vocales → phrases), `sites` (adresses de recherche, `{q}`), `amorcesRecherche`, `amorcesApplications` (mots d'ouverture « ouvre », « lance »… des applications vocales, facultatif), `objetsCourriel`, `pivots`, `guillemets`, `mots`, et pour le signal du Dictionnaire (facultatifs) `motsLusEnContexte` (mots qu'une règle ne lit qu'en contexte) et `exemplesLusEnContexte` (phrase d'exemple par mot). |
| `consignes.json` | non | La consigne de mise au propre envoyée au modèle, dans ta langue (modèle : `langues/es/consignes.json`, 29 clés + `styles` + `exemples` ; la clé `infinitif`, propre au français, est facultative). |
| `aide.md` | non | L'Aide dans ta langue (voir `docs/I18N.md` pour le format). |

Les autres fichiers du dossier sont ignorés (signalés). Aucun lien symbolique n'est suivi ; chaque fichier est en UTF-8 et fait 8 Mo au plus.

## 3. Ce qui se passe quand c'est facultatif et absent

- **Sans `interface.json`** : le pack est refusé (c'est ce qui le fait apparaître comme langue). Une langue « dictée seulement » est un pack dont `interface.json` vaut `{}`.
- **Texte d'interface non traduit** : affiché en anglais, puis en français. La carte « Langues » donne le pourcentage traduit.
- **Sans `dictee.json`, ou avec des `commandes` absentes** : pas de signes dictés, **pas de commande vocale** dans cette langue (aucune phrase par défaut). Chaque commande sans phrase est signalée.
- **Sans `consignes.json`** : la mise au propre reçoit la **consigne française** : le modèle écrit alors en français pour une dictée dans ta langue. Écris ce fichier dès que tu sais le faire.
- **Sans `aide.md`** : l'Aide anglaise est montrée.
- `listesParDefaut` n'existe pas pour un pack ajouté (ignoré) : le pack par défaut reste le français.

## 4. Vérifier avant de poser

```bash
scriibe langue verifier chemin/vers/it
```

C'est la **même vérification que le lancement** (`scriibe_core::packs::check_folder`). Le rapport a trois parties :

- **Ce qui va** (✓) : ce qui a été lu et accepté ;
- **Ce qui manque** (–) : pas bloquant (traductions, Aide, commandes, consigne) ;
- **Ce qui bloque** (✗) : le pack serait **écarté entier** ; le code de sortie est alors non nul.

Bloquent : un nom de dossier qui n'est pas un code ; `langue.json` absent, illisible, d'un autre code, sans `nom` ni `nomFr` ; `interface.json` absent ou illisible ; `dictee.json` ou `consignes.json` invalides (motif, nature…) ; une phrase donnée à deux commandes ; un signe écrit de deux façons ; et, si le pack est `multi`, un signe ou une phrase qui entre en collision avec le français, l'anglais ou l'espagnol.

`scriibe langue liste` montre ce que le lancement verrait dans ton dossier de données (livrées, ajoutées, acceptées ou écartées).

## 5. Poser, relancer, choisir

1. Copie le dossier dans `langues/` (§ 1).
2. **Relance Scriibe** : les packs sont lus **une seule fois, au lancement**. Un dossier ajouté ou modifié pendant que Scriibe tourne n'est pas vu avant la relance.
3. La langue apparaît dans « Langue de l'interface » (Apparence) et dans « Langue dictée » (Dicter). La carte « Langues » dit si le pack est accepté ou écarté, avec les raisons ; le journal aussi (lignes « langues: … »).

## 6. Pièges

- **Relance nécessaire** (voir § 5).
- **`interface.json` obligatoire**, même vide.
- **Sans `dictee.json`/`commandes`, aucune commande vocale** ; **sans `consignes.json`, consigne française**.
- **Un dossier au code d'une langue livrée** (`fr`, `en`, `es`) ne remplace rien : seul `interface.json` complète les clés absentes ; le reste est ignoré.
- **Phrases personnalisées perdues** : tes phrases de commande propres à une langue sont rangées dans les réglages par code de langue. Si le pack disparaît ou devient invalide, la langue n'existe plus au lancement : ses phrases sont perdues à la prochaine écriture des réglages, et la langue dictée retombe sur le français.
- Les raisons de la vérification sont écrites en français (comme le journal).
- Le dossier `fixtures/packs_ajoutes/it` est un **modèle de départ**, pas une traduction italienne à utiliser.

## 7. Exemple : le pack « it » du dépôt

`fixtures/packs_ajoutes/it/` contient `langue.json`, `interface.json` (six textes), `dictee.json` (trois signes, les 13 commandes, la recherche, l'objet des courriels). Vérification :

```bash
scriibe langue verifier fixtures/packs_ajoutes/it
```

Résultat : accepté, interface à 0 %, remarques sur l'interface, l'Aide et la consigne. Pour l'améliorer : traduire `interface.json` (clés de `langues/en/interface.json`), ajouter `consignes.json`, puis `aide.md`.
