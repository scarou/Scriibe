#!/bin/bash
# Signe le manifeste d'une version en brouillon, puis propose de publier le brouillon.
# Lancé par l'auteur sur son Mac, après tools/publier_macos.sh et la fin des workflows Windows et Linux :
#   tools/signer_manifeste.sh 0.14.0
# Contrôles, dans l'ordre : version jamais signée (journal local), Release en brouillon sans manifeste, commit de l'étiquette = commit de ce
# Mac, attestation de provenance de chaque fichier Windows et Linux (bon dépôt, bon workflow, commit de l'étiquette), zip Mac identique à
# celui déposé par publier_macos.sh et signé, installateur Mac (.dmg) identique à
# celui déposé et contenant la même application que le zip, installateurs Windows et Linux attestés (script Linux regénéré et comparé), **moteurs** (si le commit a un engines.lock.json, format 2 : chaque zip du verrou, version par
# défaut et catalogue compris, est dans le brouillon, attesté par release-moteurs.yml, et ceux recopiés de l'amont (`from: upstream`) ont la taille
# et la somme épinglées dans le verrou ; le bloc `engines` du manifeste porte le catalogue), workflows changés depuis
# la dernière version signée (montrés, « oui » demandé). Les sommes sont recalculées ici, sur les fichiers téléchargés ; rien de ce que dit
# GitHub n'est repris tel quel. Le manifeste porte alors `engines` (lot 3), et toujours le bloc `installers`
# (taille et SHA-256 des installateurs).
# Clé : la clé courante (mot de passe demandé) ; clé de secours : SCRIIBE_CLE=<fichier>. Dépôt d'essai : SCRIIBE_DEPOT=scarou/scriibe-essai
# (clé d'essai, sans mot de passe). Clés et journal : ~/Library/Application Support/Scriibe-signature/ (hors iCloud).
set -euo pipefail
cd "$(dirname "$0")/.."
version="${1:-}"
[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "Usage : tools/signer_manifeste.sh x.y.z (par exemple 0.14.0)"; exit 1; }
depot="${SCRIIBE_DEPOT:-scarou/Scriibe}"
dir="$HOME/Library/Application Support/Scriibe-signature"
case "$depot" in
  scarou/Scriibe) cle="${SCRIIBE_CLE:-$dir/scriibe-courante.key}"; publiques=("$dir/scriibe-courante.pub" "$dir/scriibe-secours.pub") ;;
  scarou/scriibe-essai) cle="$dir/scriibe-essai.key"; publiques=("$dir/scriibe-essai.pub") ;;
  *) echo "Dépôt inconnu : $depot (scarou/Scriibe ou scarou/scriibe-essai)"; exit 1 ;;
esac
[ -f "$cle" ] || { echo "Clé de signature introuvable : $cle"; exit 1; }
command -v minisign >/dev/null || { echo "minisign absent : brew install minisign"; exit 1; }
journal="$dir/versions-signees.tsv"
touch "$journal"
tag="v$version"
demander() { local r; read -r -p "$1 (oui/non) " r; [ "$r" = "oui" ]; }

# 1. Une version ne se signe qu'une fois (toute livraison a un nouveau numéro).
if awk -F'\t' -v d="$depot" -v v="$version" '$1==d && $2==v {found=1} END {exit !found}' "$journal"; then
  echo "La version $version de $depot est déjà signée (journal $journal) : refusé. Une nouvelle livraison prend un nouveau numéro."; exit 1
fi
# 2. Brouillon, sans manifeste.
info="$(gh release view "$tag" --repo "$depot" --json isDraft,assets 2>/dev/null)" || { echo "Pas de Release $tag sur $depot : lance d'abord tools/publier_macos.sh."; exit 1; }
[ "$(jq -r .isDraft <<<"$info")" = "true" ] || { echo "La Release $tag n'est pas un brouillon : refusé (signer avant de publier)."; exit 1; }
jq -e '.assets[] | select(.name == "scriibe-manifest.json" or .name == "scriibe-manifest.json.sig")' <<<"$info" >/dev/null && { echo "Le brouillon $tag a déjà un manifeste : refusé."; exit 1; }
# 3. Le commit de l'étiquette est celui de ce Mac.
commit="$(gh api "repos/$depot/commits/$tag" --jq .sha)" || { echo "Étiquette $tag introuvable sur $depot."; exit 1; }
[ "$commit" = "$(git rev-parse HEAD)" ] || { echo "L'étiquette $tag pointe sur ${commit:0:7}, ce Mac est sur $(git rev-parse --short=7 HEAD) : refusé."; exit 1; }
[ "$(grep -m1 '^version' Cargo.toml | sed 's/.*"\(.*\)".*/\1/')" = "$version" ] || { echo "Cargo.toml ne porte pas la version $version."; exit 1; }

# 4. Les fichiers, téléchargés et contrôlés ici.
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
mac="Scriibe-$version-macos.zip"; dmg="Scriibe-macos.dmg"; winsetup="Scriibe-windows-setup.exe"; linsetup="installer-scriibe-linux.sh"; win="scriibe-windows-x64.zip"; lin="scriibe-linux-x64.zip"
gh release download "$tag" --repo "$depot" --dir "$tmp" --pattern "$mac" --pattern "$dmg" --pattern "$win" --pattern "$lin" --pattern "$winsetup" --pattern "$linsetup"
for f in "$mac" "$dmg" "$win" "$lin" "$winsetup" "$linsetup"; do
  [ -f "$tmp/$f" ] || { echo "$f manque dans le brouillon : attends la fin des workflows (gh run list --repo $depot --branch $tag)."; exit 1; }
done
atteste() {
  gh attestation verify "$tmp/$1" --repo "$depot" --signer-workflow "github.com/$depot/.github/workflows/$2" \
    --source-ref "refs/tags/$tag" --source-digest "$commit" --deny-self-hosted-runners >/dev/null \
    || { echo "Attestation refusée pour $1 (workflow $2, commit ${commit:0:7}) : refusé."; exit 1; }
  echo "Attestation vérifiée : $1"
}
atteste "$win" release-windows.yml
atteste "$lin" release-linux.yml
atteste "$winsetup" release-windows.yml
atteste "$linsetup" release-linux.yml
# Le script Linux doit être exactement celui qu'on regénère ici : modèle du dépôt, et somme du zip vérifié ci-dessus.
tools/generer_installeur_linux.sh "$tmp/$lin" "$version" "$depot" | cmp -s - "$tmp/$linsetup" \
  || { echo "$linsetup du brouillon diffère de celui attendu (modèle du dépôt, somme du zip) : refusé."; exit 1; }
# 4 bis. Les moteurs du verrou (lot 3) : dans le brouillon, attestés, et ceux de ggml-org conformes aux sommes épinglées.
verrou="$(git show "$commit:engines.lock.json" 2>/dev/null || true)"
sums='{}'
if [ -n "$verrou" ]; then
  jq -e '.format == 2 and (.engines | type == "object")' <<<"$verrou" >/dev/null || { echo "engines.lock.json : format inconnu (2 attendu) ou illisible : refusé."; exit 1; }
  # Une ligne par fichier, catalogue compris (tools/engines_lignes.jq, lu aussi par la CI) : la version par défaut puis les autres.
  moteurs="$(jq -c -f tools/engines_lignes.jq <<<"$verrou")" || { echo "engines.lock.json : illisible : refusé."; exit 1; }
  [ -n "$moteurs" ] || { echo "engines.lock.json : aucun fichier de moteur : refusé."; exit 1; }
  [ -z "$(jq -r .name <<<"$moteurs" | sort | uniq -d)" ] \
    || { echo "engines.lock.json : un même nom de zip sert à deux fichiers : refusé."; exit 1; }
  # Au plus 3 versions par moteur, par défaut comprise, et une source dans la liste fermée (sinon le catalogue gonflerait la Release).
  jq -e '[.engines[] | 1 + ((.catalogue // []) | length)] | all(. <= 3)' <<<"$verrou" >/dev/null || { echo "engines.lock.json : plus de 3 versions pour un moteur : refusé."; exit 1; }
  jq -e '[.engines[] | .upstream, (.catalogue // [])[].upstream] | all(. == "ggml-org/llama.cpp" or . == "ggml-org/whisper.cpp" or . == "unslothai/llama.cpp")' <<<"$verrou" >/dev/null \
    || { echo "engines.lock.json : dépôt d'origine hors de la liste (ggml-org/llama.cpp, ggml-org/whisper.cpp, unslothai/llama.cpp) : refusé."; exit 1; }
  mkdir "$tmp/moteurs"
  echo; echo "── Moteurs (engines.lock.json) ──"
  while IFS= read -r ligne <&3; do
    nom="$(jq -r .name <<<"$ligne")"; origine="$(jq -r .from <<<"$ligne")"
    case "$nom" in */*|*\\*|"") echo "Nom de zip de moteur invalide : « $nom » : refusé."; exit 1 ;; esac
    gh release download "$tag" --repo "$depot" --dir "$tmp/moteurs" --pattern "$nom" \
      || { echo "$nom manque dans le brouillon : attends la fin de release-moteurs.yml (gh run list --repo $depot --branch $tag)."; exit 1; }
    [ -f "$tmp/moteurs/$nom" ] || { echo "$nom manque dans le brouillon : attends la fin de release-moteurs.yml."; exit 1; }
    taille="$(stat -f %z "$tmp/moteurs/$nom")"; somme="$(shasum -a 256 "$tmp/moteurs/$nom" | cut -d' ' -f1)"
    if [ "$origine" = "upstream" ] || [ "$origine" = "ggml-org" ]; then
      [ "$taille" = "$(jq -r .size <<<"$ligne")" ] && [ "$somme" = "$(jq -r .sha256 <<<"$ligne")" ] \
        || { echo "$nom : taille ou SHA-256 différents de ceux épinglés dans le verrou : refusé."; exit 1; }
    elif [ "$origine" != "ci" ]; then
      echo "$nom : origine « $origine » inconnue dans le verrou : refusé."; exit 1
    fi
    atteste "moteurs/$nom" release-moteurs.yml
    sums="$(jq -c --arg n "$nom" --argjson t "$taille" --arg s "$somme" '. + {($n): {size: $t, sha256: $s}}' <<<"$sums")"
  done 3<<<"$moteurs"
fi
attendu="$(cat "$dir/zips-mac/${depot//\//_}-$version.sha256" 2>/dev/null || true)"
[ -n "$attendu" ] && [ "$(shasum -a 256 "$tmp/$mac" | cut -d' ' -f1)" = "$attendu" ] \
  || { echo "Le zip Mac du brouillon n'est pas celui déposé par publier_macos.sh sur ce Mac : refusé."; exit 1; }
mkdir "$tmp/mac" && ditto -x -k "$tmp/$mac" "$tmp/mac"
codesign --verify --deep --strict "$tmp/mac/Scriibe.app" || { echo "Scriibe.app du zip Mac : signature invalide."; exit 1; }
signer="$(codesign -d -r- "$tmp/mac/Scriibe.app" 2>&1 | sed -n 's/.*certificate leaf = H"\([0-9a-fA-F]*\)".*/\1/p' | tr 'A-F' 'a-f' | head -1)"
[ -n "$signer" ] || { echo "Scriibe.app n'est pas signée par un certificat (signature ad hoc ?) : refusé."; exit 1; }
[ "$(plutil -extract CFBundleShortVersionString raw "$tmp/mac/Scriibe.app/Contents/Info.plist")" = "$version" ] \
  || { echo "Scriibe.app ne porte pas la version $version."; exit 1; }

# L'installateur Mac : celui déposé par publier_macos.sh, et la même application que le zip.
attendu_dmg="$(cat "$dir/dmg-mac/${depot//\//_}-$version.sha256" 2>/dev/null || true)"
[ -n "$attendu_dmg" ] && [ "$(shasum -a 256 "$tmp/$dmg" | cut -d' ' -f1)" = "$attendu_dmg" ] \
  || { echo "Le .dmg du brouillon n'est pas celui déposé par publier_macos.sh sur ce Mac : refusé."; exit 1; }
mkdir "$tmp/volume"
hdiutil attach "$tmp/$dmg" -readonly -nobrowse -noautoopen -mountpoint "$tmp/volume" -quiet || { echo "Le .dmg ne se monte pas : refusé."; exit 1; }
identique=1
diff -r "$tmp/mac/Scriibe.app" "$tmp/volume/Scriibe.app" >/dev/null 2>&1 || identique=""
hdiutil detach "$tmp/volume" -quiet || hdiutil detach "$tmp/volume" -force -quiet
[ -n "$identique" ] || { echo "Scriibe.app du .dmg différente de celle du zip : refusé."; exit 1; }
echo "Installateur Mac vérifié : $dmg"

# Une version publiée de scarou/Scriibe ne contient ni la clé ni le dépôt d'essai : chaque exécutable des trois zips est contrôlé ici, quel que
# soit le workflow qui l'a compilé (relecture du lot 1, I3).
if [ "$depot" = "scarou/Scriibe" ]; then
  mkdir "$tmp/win" "$tmp/lin" && unzip -q "$tmp/$win" -d "$tmp/win" && unzip -q "$tmp/$lin" -d "$tmp/lin"
  for exe in "$tmp/win/scriibe.exe" "$tmp/lin/scriibe" "$tmp/mac/Scriibe.app/Contents/MacOS/Scriibe"; do
    [ -f "$exe" ] || { echo "Exécutable introuvable dans un zip : ${exe#"$tmp"/}."; exit 1; }
    tools/verifier_sans_essai.sh "$exe" >/dev/null || { echo "${exe#"$tmp"/} contient la clé ou le dépôt d'essai : refusé."; exit 1; }
  done
  echo "Aucune clé ni dépôt d'essai dans les trois exécutables."
fi

# 5. Workflows changés depuis la dernière version signée de ce dépôt.
dernier="$(awk -F'\t' -v d="$depot" '$1==d {c=$3} END {print c}' "$journal")"
# Le commit noté peut avoir disparu (historique réécrit) : on prend alors celui de l'étiquette de cette version. Introuvable des
# deux façons : refusé, jamais « aucun changement » par défaut (un git diff en échec ne rend rien).
if [ -n "$dernier" ] && ! git cat-file -e "$dernier^{commit}" 2>/dev/null; then
  dernier_version="$(awk -F'\t' -v d="$depot" '$1==d {v=$2} END {print v}' "$journal")"
  etiquette="$(git rev-parse -q --verify "refs/tags/v$dernier_version^{commit}" || true)"
  [ -n "$etiquette" ] || { echo "Le commit de la dernière version signée ($dernier_version, ${dernier:0:7}) est introuvable, et l'étiquette v$dernier_version aussi (git fetch --tags ?) : impossible de comparer les workflows, refusé."; exit 1; }
  echo "Le commit noté pour $dernier_version (${dernier:0:7}) n'existe plus (historique réécrit ?) : comparaison avec l'étiquette v$dernier_version (${etiquette:0:7})."
  dernier="$etiquette"
fi
if [ -z "$dernier" ]; then
  echo; echo "Première version signée pour $depot : relis les workflows qui ont produit les fichiers :"
  git ls-tree --name-only "$commit" .github/workflows/
  demander "Les workflows de ${commit:0:7} sont-ils ceux que tu attends ?" || { echo "Annulé : rien n'est signé."; exit 0; }
elif ! changes="$(git diff --name-only "$dernier" "$commit" -- .github/workflows/)"; then
  echo "Comparaison des workflows impossible (${dernier:0:7} → ${commit:0:7}) : refusé."; exit 1
elif [ -n "$changes" ]; then
  echo; echo "Workflows changés depuis la dernière version signée (${dernier:0:7}) :"
  git --no-pager diff "$dernier" "$commit" -- .github/workflows/
  demander "Ces changements sont-ils voulus ?" || { echo "Annulé : rien n'est signé."; exit 0; }
fi

# 6. Le manifeste (format 1, crates/cli/src/web/manifest.rs), signé puis revérifié avec les clés publiques acceptées.
schema="$(git show "$commit:crates/core/src/settings.rs" | sed -n 's/^pub const SETTINGS_SCHEMA: u64 = \([0-9]*\);.*/\1/p' | head -1)"
ui="$(git show "$commit:crates/platform/src/ui_state.rs" | sed -n 's/^const VERSION: u64 = \([0-9]*\);.*/\1/p' | head -1)"
[ -n "$schema" ] && [ -n "$ui" ] || { echo "SETTINGS_SCHEMA ou la version de ui-state introuvable dans le code."; exit 1; }
entree() { printf '{"name": "%s", "size": %s, "sha256": "%s"%s}' "$1" "$(stat -f %z "$tmp/$1")" "$(shasum -a 256 "$tmp/$1" | cut -d' ' -f1)" "${2:-}"; }
manifeste="$tmp/scriibe-manifest.json"
moteurs_json=""
[ -z "$verrou" ] || moteurs_json=",
  \"engines\": $(jq -c --argjson sums "$sums" -f tools/engines_manifeste.jq <<<"$verrou")"
cat > "$manifeste" <<JSON
{
  "format": 1,
  "product": "scriibe",
  "version": "$version",
  "date": "$(date -u +%Y-%m-%d)",
  "settingsSchema": $schema,
  "uiStateVersion": $ui,
  "app": {
    "windows-x64": $(entree "$win"),
    "macos-arm64": $(entree "$mac" ", \"signer\": \"$signer\""),
    "linux-x64": $(entree "$lin")
  },
  "installers": {
    "macos-arm64": $(entree "$dmg"),
    "windows-x64": $(entree "$winsetup"),
    "linux-x64": $(entree "$linsetup")
  }$moteurs_json
}
JSON
jq -e . "$manifeste" >/dev/null || { echo "Manifeste mal formé."; exit 1; }
echo; echo "── Manifeste ──"; cat "$manifeste"
demander "Signer ce manifeste avec $(basename "$cle") ?" || { echo "Annulé : rien n'est signé."; exit 0; }
minisign -S -s "$cle" -m "$manifeste" -x "$manifeste.sig" -t "scriibe $version $depot"
ok=""
for p in "${publiques[@]}"; do minisign -V -q -p "$p" -m "$manifeste" -x "$manifeste.sig" 2>/dev/null && ok=1; done
[ -n "$ok" ] || { echo "La signature n'est vérifiée par aucune clé acceptée pour $depot (mauvaise clé ?) : rien n'est déposé."; exit 1; }
gh release upload "$tag" "$manifeste" "$manifeste.sig" --repo "$depot"
printf '%s\t%s\t%s\t%s\t%s\n' "$depot" "$version" "$commit" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$(shasum -a 256 "$manifeste" | cut -d' ' -f1)" >> "$journal"
echo "Manifeste signé et déposé dans le brouillon $tag."

# 7. Publication du brouillon (visible de tous, proposée aux Scriibe installés).
if demander "Publier la version $version sur $depot maintenant ?"; then
  gh release edit "$tag" --repo "$depot" --draft=false --latest
  echo "Publié : https://github.com/$depot/releases/tag/$tag"
else
  echo "Brouillon gardé : gh release edit $tag --repo $depot --draft=false --latest pour le publier."
fi
