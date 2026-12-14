#!/bin/bash
# Ajoute une version au catalogue de engines.lock.json (format 2) : lit la release sur l'API GitHub (noms, tailles et sommes SHA-256 que
# GitHub calcule au dépôt de chaque fichier), **sans rien télécharger**, et écrit l'entrée. Ce que la CI (tools/moteurs_ci.sh) retélécharge
# ensuite est comparé à ces sommes : une différence arrête la Release.
#   tools/ajouter_version_moteur.sh <moteur> <dépôt amont> <étiquette> [libellé]
#   tools/ajouter_version_moteur.sh llama ggml-org/llama.cpp b12977 "b12977 (v1.1.1)"
#   tools/ajouter_version_moteur.sh whisper ggml-org/whisper.cpp b5454 "b5454 (v1.9.5)"
# Règles du catalogue (cadrage versions des moteurs, § 3.2) : au plus 3 versions par moteur, par défaut comprise ; une version déjà au verrou
# est refusée ; jamais de variante CUDA ; source = liste fermée (ggml-org/llama.cpp, ggml-org/whisper.cpp, unslothai/llama.cpp).
# Unsloth (tâche 6) : l'étiquette amont est « bNNNN-mix-<7 hex> » ; l'identifiant Scriibe en est « bNNNN.unsloth.<7 hex> » (sans tiret) ; les
# fichiers s'appellent app-<étiquette>-windows-x64-cpu.zip (et -vulkan), app-<étiquette>-linux-x64-cpu.tar.gz et
# llama-<étiquette>-bin-macos-arm64.tar.gz ; libellé par défaut « bNNNN (Unsloth) ».
#   tools/ajouter_version_moteur.sh llama unslothai/llama.cpp b13171-mix-fb9792b La version ajoutée n'est ni par défaut ni recommandée : changer la version par défaut se fait à la main,
# en relisant le verrou. Les options obligatoires sont celles de la version par défaut, pour le même système et la même variante.
# Variables (essais, sans réseau) : SCRIIBE_RELEASE_JSON = fichier à lire au lieu de l'API (release), SCRIIBE_COMMIT = commit de l'étiquette
# (whisper), SCRIIBE_DATE = date d'entrée, LOCK = autre verrou.
set -euo pipefail
cd "$(dirname "$0")/.."
engine="${1:-}"; repo="${2:-}"; tag="${3:-}"; label="${4:-$tag}"
fail() { echo "ajouter_version_moteur : $*" >&2; exit 1; }
[ -n "$engine" ] && [ -n "$repo" ] && [ -n "$tag" ] || fail "usage : tools/ajouter_version_moteur.sh <whisper|llama> <dépôt amont> <étiquette> [libellé]"
command -v jq >/dev/null || fail "jq est nécessaire"
lock="${LOCK:-engines.lock.json}"
case "$engine/$repo" in
  whisper/ggml-org/whisper.cpp|llama/ggml-org/llama.cpp) ;;
  llama/unslothai/llama.cpp) ;;
  *) fail "moteur « $engine » et dépôt « $repo » : couple refusé (whisper ggml-org/whisper.cpp, llama ggml-org/llama.cpp)" ;;
esac
# Identifiant Scriibe : lettres, chiffres, point, souligné, sans tiret (le tiret sépare la variante dans le nom du dossier).
if [ "$repo" = "unslothai/llama.cpp" ]; then
  [[ "$tag" =~ ^(b[0-9]+)-mix-([0-9a-f]{7})$ ]] || fail "étiquette « $tag » : « bNNNN-mix-<7 chiffres hexadécimaux> » attendu pour unslothai/llama.cpp"
  ver="${BASH_REMATCH[1]}.unsloth.${BASH_REMATCH[2]}"
  [ "$label" != "$tag" ] || label="${BASH_REMATCH[1]} (Unsloth)"
else
  [[ "$tag" =~ ^[A-Za-z0-9._]+$ ]] || fail "étiquette « $tag » : lettres, chiffres, « . » et « _ » seulement (pas de tiret)"
  ver="$tag"
fi
[ "${#label}" -le 64 ] || fail "libellé trop long (64 caractères au plus)"
[ "$(jq -r .format "$lock")" = "2" ] || fail "$lock n'est pas au format 2"
jq -e --arg e "$engine" '.engines[$e]' "$lock" >/dev/null || fail "moteur « $engine » absent de $lock"
jq -e --arg e "$engine" --arg v "$ver" '[.engines[$e] | .version, (.catalogue // [])[].version] | index($v) | not' "$lock" >/dev/null \
  || fail "$engine $ver est déjà au verrou"
jq -e --arg e "$engine" '1 + ((.engines[$e].catalogue // []) | length) < 3' "$lock" >/dev/null \
  || fail "$engine a déjà 3 versions (par défaut comprise) : retire-en une du verrou avant d'en ajouter"
# Une version du catalogue peut venir d'un autre dépôt que la version par défaut (Unsloth) : le couple moteur/dépôt est déjà contrôlé plus haut.
[ "$repo" = "unslothai/llama.cpp" ] || jq -e --arg e "$engine" --arg u "$repo" '.engines[$e].upstream == $u' "$lock" >/dev/null \
  || fail "$repo n'est pas la source du moteur $engine dans $lock"

# La release : API GitHub, ou fichier d'essai.
if [ -n "${SCRIIBE_RELEASE_JSON:-}" ]; then
  release="$(cat "$SCRIIBE_RELEASE_JSON")"
else
  command -v gh >/dev/null || fail "gh est nécessaire (API GitHub, lecture seule)"
  release="$(gh api "repos/$repo/releases/tags/$tag")" || fail "release $tag introuvable sur $repo"
fi
[ "$(jq -r .tag_name <<<"$release")" = "$tag" ] || fail "la release lue n'est pas $tag"

# Un fichier de la release : nom exact → {name, size, sha256} ; la somme vient de `digest` (« sha256:… »), sinon refus.
asset() { # nom
  local line sum
  line="$(jq -c --arg n "$1" '.assets[] | select(.name == $n) | {size, digest}' <<<"$release")"
  [ -n "$line" ] || fail "$tag : fichier « $1 » absent de la release (noms changés en amont ?)"
  sum="$(jq -r '.digest // "" | sub("^sha256:"; "")' <<<"$line")"
  [[ "$sum" =~ ^[0-9a-f]{64}$ ]] || fail "$tag : « $1 » n'a pas de somme SHA-256 publiée par GitHub : refusé"
  jq -c --arg s "$sum" '{size, sha256: $s}' <<<"$line"
}
# Options obligatoires de la version par défaut, même système et même variante.
options() { jq -c --arg e "$engine" --arg s "$1" --arg v "$2" '.engines[$e].files[$s][$v].requiredOptions' "$lock"; }
# Un fichier recopié tel quel de l'amont (`upstream`) ; `asset` seulement si le nom amont diffère du nom dans la Release de Scriibe.
upstream_file() { # système variante nom_scriibe nom_amont [root]
  local info; info="$(asset "$4")"
  jq -n -c --argjson i "$info" --arg n "$3" --arg a "$4" --arg r "${5:-}" --argjson o "$(options "$1" "$2")" \
    '{name: $n} + (if $a != $n then {asset: $a} else {} end) + {from: "upstream"} + $i + (if $r != "" then {root: $r} else {} end) + {requiredOptions: $o}'
}

case "$engine/$repo" in
  llama/unslothai/llama.cpp)
    # Windows : zip de l'amont recopié tel quel sous un nom qui porte l'identifiant ; Linux et Mac : archive remballée en zip par la CI.
    files="$(jq -n -c \
      --argjson wcpu "$(upstream_file windows-x64 cpu "llama-$ver-bin-win-cpu-x64.zip" "app-$tag-windows-x64-cpu.zip")" \
      --argjson wvk "$(upstream_file windows-x64 vulkan "llama-$ver-bin-win-vulkan-x64.zip" "app-$tag-windows-x64-vulkan.zip")" \
      --argjson lsrc "$(jq -n -c --arg n "app-$tag-linux-x64-cpu.tar.gz" --argjson i "$(asset "app-$tag-linux-x64-cpu.tar.gz")" '{name: $n} + $i')" \
      --argjson msrc "$(jq -n -c --arg n "llama-$tag-bin-macos-arm64.tar.gz" --argjson i "$(asset "llama-$tag-bin-macos-arm64.tar.gz")" '{name: $n} + $i')" \
      --argjson lopt "$(options linux-x64 cpu)" --argjson mopt "$(options macos-arm64 metal)" \
      --arg lname "llama-server-$ver-linux-x64.zip" --arg mname "llama-server-$ver-macos-arm64.zip" \
      '{"windows-x64": {cpu: $wcpu, vulkan: $wvk},
        "linux-x64": {cpu: {name: $lname, from: "ci", workflow: "release-moteurs.yml", source: $lsrc, requiredOptions: $lopt}},
        "macos-arm64": {metal: {name: $mname, from: "ci", workflow: "release-moteurs.yml", source: $msrc, requiredOptions: $mopt}}}')"
    commit="null"
    ;;
  llama/*)
    files="$(jq -n -c \
      --argjson wcpu "$(upstream_file windows-x64 cpu "llama-$tag-bin-win-cpu-x64.zip" "llama-$tag-bin-win-cpu-x64.zip")" \
      --argjson wvk "$(upstream_file windows-x64 vulkan "llama-$tag-bin-win-vulkan-x64.zip" "llama-$tag-bin-win-vulkan-x64.zip")" \
      --argjson lsrc "$(jq -n -c --arg n "llama-$tag-bin-ubuntu-x64.tar.gz" --argjson i "$(asset "llama-$tag-bin-ubuntu-x64.tar.gz")" '{name: $n} + $i')" \
      --argjson msrc "$(jq -n -c --arg n "llama-$tag-bin-macos-arm64.tar.gz" --argjson i "$(asset "llama-$tag-bin-macos-arm64.tar.gz")" '{name: $n} + $i')" \
      --argjson lopt "$(options linux-x64 cpu)" --argjson mopt "$(options macos-arm64 metal)" \
      --arg lname "llama-server-$tag-linux-x64.zip" --arg mname "llama-server-$tag-macos-arm64.zip" \
      '{"windows-x64": {cpu: $wcpu, vulkan: $wvk},
        "linux-x64": {cpu: {name: $lname, from: "ci", workflow: "release-moteurs.yml", source: $lsrc, requiredOptions: $lopt}},
        "macos-arm64": {metal: {name: $mname, from: "ci", workflow: "release-moteurs.yml", source: $msrc, requiredOptions: $mopt}}}')"
    commit="null"
    ;;
  whisper/*)
    # whisper.cpp ne publie pas de whisper-server pour Linux ni pour Mac : compilé par la CI depuis le commit de l'étiquette.
    commit="${SCRIIBE_COMMIT:-}"
    if [ -z "$commit" ]; then
      commit="$(gh api "repos/$repo/git/ref/tags/$tag" --jq '.object | select(.type == "commit") | .sha')" \
        || fail "commit de l'étiquette $tag introuvable (étiquette annotée ? donne SCRIIBE_COMMIT)"
    fi
    [[ "$commit" =~ ^[0-9a-f]{40}$ ]] || fail "commit « $commit » illisible (40 chiffres hexadécimaux attendus)"
    commit="\"$commit\""
    files="$(jq -n -c \
      --argjson wcpu "$(upstream_file windows-x64 cpu "whisper-$tag-bin-x64.zip" "whisper-bin-x64.zip" Release)" \
      --argjson lopt "$(options linux-x64 cpu)" --argjson mopt "$(options macos-arm64 metal)" \
      --arg lname "whisper-server-$tag-linux-x64.zip" --arg mname "whisper-server-$tag-macos-arm64.zip" \
      '{"windows-x64": {cpu: $wcpu},
        "linux-x64": {cpu: {name: $lname, from: "ci", workflow: "release-moteurs.yml", requiredOptions: $lopt}},
        "macos-arm64": {metal: {name: $mname, from: "ci", workflow: "release-moteurs.yml", requiredOptions: $mopt}}}')"
    ;;
esac

entry="$(jq -n -c --arg v "$ver" --arg t "$tag" --arg r "$repo" --arg l "$label" --arg d "${SCRIIBE_DATE:-$(date +%F)}" --argjson c "$commit" --argjson f "$files" \
  '{version: $v, tag: $t, upstream: $r, label: $l, added: $d} + (if $c != null then {commit: $c} else {} end) + {files: $f}')"
tmp="$(mktemp)"
trap 'rm -f "$tmp"' EXIT
jq --arg e "$engine" --argjson entry "$entry" '.engines[$e].catalogue = ((.engines[$e].catalogue // []) + [$entry])' "$lock" > "$tmp"
cp "$tmp" "$lock"
echo "Ajouté à $lock : $engine $ver ($label), $(jq -r '[.. | objects | select(has("sha256"))] | length' <<<"$entry") sommes lues sur GitHub, rien téléchargé."
echo "À faire : relire le verrou (git diff), lancer cargo test -p scriibe-engines --test lock, puis publier avec la version de Scriibe suivante."
