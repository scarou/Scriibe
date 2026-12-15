#!/bin/bash
# Prépare, pour un système, les zips des moteurs que décrit engines.lock.json, dans out/ (lancé par .github/workflows/release-moteurs.yml,
# utilisable à la main pour comprendre une erreur).
#   tools/moteurs_ci.sh windows-x64 | linux-x64 | macos-arm64
# Pour chaque fichier du verrou pour ce système :
#   from = upstream : le fichier `asset` (par défaut `name`) de la release `tag` du dépôt `upstream` est téléchargé, sa taille et son SHA-256
#                     doivent être **ceux du verrou** (sinon refus avant tout), puis il est recopié tel quel sous `name` (« ggml-org », ancien
#                     nom de cette origine, est lu pareil) ;
#   from = ci       : fabriqué ici (whisper-server compilé depuis le commit épinglé ; llama.cpp remballé en zip depuis l'archive épinglée
#                     `source`, dont la taille et le SHA-256 sont contrôlés aussi).
# Le verrou (format 2) décrit, par moteur, la version par défaut puis son catalogue : toutes sont préparées et vérifiées ici, pour que chaque
# version du manifeste signé ait été essayée par `--help` sur les trois systèmes avant d'être proposée.
# Ensuite chaque zip est décompressé comme le fera Scriibe et `--help` du programme doit citer toutes les `requiredOptions` du verrou.
# Essai seulement : `SCRIIBE_MOTEUR_CASSE` non vide (variable du dépôt d'essai, refusée sur scarou/Scriibe) remplace le whisper-server de chaque système par
# un programme factice qui annonce les bonnes options à `--help` mais s'arrête aussitôt sinon (tools/moteur_casse.c) : l'essai de démarrage de la mise à
# jour le refuse. Le verrou de l'essai décrit alors le zip Windows de whisper comme `from = ci`.
# Aucune somme n'est lue sur GitHub : ce qui compte est le verrou, relu et signé par l'auteur (tools/signer_manifeste.sh).
set -euo pipefail
cd "$(dirname "$0")/.."
system="${1:-}"
case "$system" in windows-x64|linux-x64|macos-arm64) ;; *) echo "Usage : tools/moteurs_ci.sh windows-x64|linux-x64|macos-arm64"; exit 1 ;; esac
lock="${LOCK:-engines.lock.json}"
command -v jq >/dev/null || { echo "jq est nécessaire"; exit 1; }
# jq de Windows termine ses lignes par CR LF : un « \r » au bout d'une option la ferait manquer à --help.
jq() { command jq "$@" | tr -d '\r'; }
[ "$(jq -r .format "$lock")" = "2" ] || { echo "::error::$lock : format inconnu (2 attendu : version par défaut et catalogue)"; exit 1; }
root_dir="$PWD"
out="$root_dir/out"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
rm -rf "$out" && mkdir -p "$out"
exe=""; [ "$system" = "windows-x64" ] && exe=".exe"

sha_of() { if command -v sha256sum >/dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi; }
size_of() { wc -c < "$1" | tr -d ' '; }
fail() { echo "::error::$*"; exit 1; }

# Un fichier de GitHub doit avoir la taille et la somme du verrou.
pinned() { # fichier taille somme étiquette
  [ "$(size_of "$1")" = "$2" ] || fail "$4 : taille $(size_of "$1") au lieu de $2 (verrou) : refusé"
  [ "$(sha_of "$1")" = "$3" ] || fail "$4 : SHA-256 $(sha_of "$1") au lieu de $3 (verrou) : refusé"
  echo "Conforme au verrou : $4"
}

extract() { # zip dossier
  mkdir -p "$2"
  case "$system" in
    windows-x64) 7z x -y -o"$2" "$1" >/dev/null ;;
    macos-arm64) ditto -x -k "$1" "$2" ;; # comme Scriibe (§ 4.5) : liens symboliques et @rpath gardés
    *) unzip -q "$1" -d "$2" ;;
  esac
}

# Le zip tel que Scriibe le décompressera : `--help` du programme cite chaque option obligatoire.
check_zip() { # zip root moteur options(json)
  local zip="$1" root="$2" id="$3" options="$4" dir program help missing=""
  dir="$work/check-$(basename "$zip")"
  rm -rf "$dir"; extract "$zip" "$dir"
  [ -n "$root" ] && dir="$dir/$root"
  case "$id" in whisper) program="$dir/whisper-server$exe" ;; *) program="$dir/llama-server$exe" ;; esac
  [ -f "$program" ] || { ls -R "$dir" | head -40; fail "$(basename "$zip") : $(basename "$program") absent à la racine du dossier versionné"; }
  chmod +x "$program" 2>/dev/null || true
  help="$(cd "$dir" && LD_LIBRARY_PATH=. DYLD_LIBRARY_PATH=. "$program" --help 2>&1 < /dev/null || true)"
  echo "── $(basename "$zip") : --help (début) ──"; head -12 <<<"$help"
  while IFS= read -r option; do
    grep -F -q -e "$option" <<<"$help" || missing="$missing $option"
  done < <(jq -r '.[]' <<<"$options")
  [ -z "$missing" ] || fail "$(basename "$zip") : options absentes de --help :$missing (verrou : requiredOptions)"
  echo "Options obligatoires présentes : $(basename "$zip")"
}

# Une ligne par fichier : la version par défaut de chaque moteur, puis son catalogue (tools/engines_lignes.jq, aussi lu par le signataire).
rows="$(jq -c -f tools/engines_lignes.jq "$lock" | jq -c --arg s "$system" 'select(.system == $s)')"
[ -n "$rows" ] || fail "$lock ne décrit aucun moteur pour $system"
# Deux fichiers ne portent jamais le même nom de zip : le second écraserait le premier dans out/.
[ -z "$(jq -r .name <<<"$rows" | sort | uniq -d)" ] || fail "$lock : un même nom de zip sert à deux fichiers"

# Moteur factice (essai seulement) : zip du nom du verrou, programme compilé par le compilateur C du poste.
stub_whisper() { # nom root options(json)
  local name="$1" root="$2" options="$3" pack cc_bin
  [ "$(printf %s "${GITHUB_REPOSITORY:-}" | tr '[:upper:]' '[:lower:]')" != "scarou/scriibe" ] || fail "SCRIIBE_MOTEUR_CASSE est refusée sur scarou/Scriibe"
  pack="$work/stub-$name"; mkdir -p "$pack/${root:-.}"
  for cc_bin in cc gcc clang; do command -v "$cc_bin" >/dev/null && break; done
  command -v "$cc_bin" >/dev/null || fail "aucun compilateur C pour le moteur factice"
  "$cc_bin" -O1 -DOPTIONS="\"$(jq -r 'join(" ")' <<<"$options")\"" -o "$pack/${root:-.}/whisper-server$exe" tools/moteur_casse.c
  # Git Bash de Windows n'a pas `zip` : 7z (celui de extract()).
  if [ "$system" = "windows-x64" ]; then (cd "$pack" && 7z a -tzip "$out/$name" . >/dev/null); else (cd "$pack" && zip -qry "$out/$name" .); fi
  echo "Moteur factice (SCRIIBE_MOTEUR_CASSE) : $name"
}

while IFS= read -r row <&3; do
  f() { jq -r "$1 // empty" <<<"$row"; }
  id="$(f .id)"; version="$(f .version)"; tag="$(f .tag)"; upstream="$(f .upstream)"; name="$(f .name)"; from="$(f .from)"; root="$(f .root)"
  # `asset` : le nom du fichier chez l'amont, quand il diffère de son nom dans la Release de Scriibe (whisper-bin-x64.zip de chaque version).
  asset="$(f .asset)"; asset="${asset:-$name}"; commit="$(f .commit)"
  options="$(jq -c '.requiredOptions // []' <<<"$row")"
  echo; echo "══ $id $version ($system, $(f .variant)) → $name ══"
  if [ -n "${SCRIIBE_MOTEUR_CASSE:-}" ] && [ "$id" = "whisper" ]; then
    stub_whisper "$name" "$root" "$options"
    check_zip "$out/$name" "$root" "$id" "$options"
    echo "Prêt : $name ($(size_of "$out/$name") octets, SHA-256 $(sha_of "$out/$name"))"
    continue
  fi
  case "$from" in
    upstream|ggml-org)
      dl="$work/dl-$name"; mkdir -p "$dl"
      gh release download "$tag" --repo "$upstream" --pattern "$asset" --dir "$dl"
      pinned "$dl/$asset" "$(f .size)" "$(f .sha256)" "$asset"
      cp "$dl/$asset" "$out/$name"
      ;;
    ci)
      case "$id" in
        whisper)
          # whisper.cpp ne publie pas de whisper-server pour Linux ni pour Mac : compilé ici depuis le commit épinglé.
          src="$work/whisper.cpp-$tag"
          git clone --depth 1 --branch "$tag" "https://github.com/$upstream" "$src"
          [ -n "$commit" ] && [ "$(git -C "$src" rev-parse HEAD)" = "$commit" ] || fail "whisper.cpp $tag : le commit n'est plus celui du verrou ($commit) : refusé"
          if [ "$system" = "macos-arm64" ]; then
            # Bibliothèque Metal embarquée dans le programme : un seul fichier, sans .metallib à côté.
            cmake -S "$src" -B "$src/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_METAL=ON \
              -DGGML_METAL_EMBED_LIBRARY=ON -DCMAKE_OSX_DEPLOYMENT_TARGET=13.0 -DWHISPER_BUILD_TESTS=OFF
          else
            # AVX2 / FMA comme plancher (tout PC depuis 2015 environ), bibliothèques liées, sans OpenMP.
            cmake -S "$src" -B "$src/build" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF -DGGML_NATIVE=OFF -DGGML_OPENMP=OFF \
              -DGGML_AVX=ON -DGGML_AVX2=ON -DGGML_FMA=ON -DGGML_F16C=ON -DGGML_AVX512=OFF -DWHISPER_BUILD_TESTS=OFF
          fi
          cmake --build "$src/build" -j"$(getconf _NPROCESSORS_ONLN 2>/dev/null || echo 4)" --config Release --target whisper-server
          pack="$work/pack-$name"; mkdir -p "$pack"
          cp "$src/build/bin/whisper-server" "$pack/"
          chmod +x "$pack/whisper-server"
          if [ "$system" = "macos-arm64" ]; then otool -L "$pack/whisper-server"; else ldd "$pack/whisper-server"; fi
          (cd "$pack" && zip -qry "$out/$name" whisper-server)
          ;;
        llama)
          # llama.cpp publie une archive .tar.gz pour Linux et pour Mac ; Scriibe ne lit que des zip : remballée (§ 4.1, § 4.5).
          sname="$(jq -r .source.name <<<"$row")"
          dl="$work/dl-$sname"; mkdir -p "$dl"
          gh release download "$tag" --repo "$upstream" --pattern "$sname" --dir "$dl"
          pinned "$dl/$sname" "$(jq -r .source.size <<<"$row")" "$(jq -r .source.sha256 <<<"$row")" "$sname"
          src="$work/src-$name"; mkdir -p "$src" && tar -xzf "$dl/$sname" -C "$src"
          server="$(find "$src" -type f -name llama-server | head -1)"
          [ -n "$server" ] || fail "llama-server absent de $sname"
          pack="$work/pack-$name"; mkdir -p "$pack"
          if [ "$system" = "macos-arm64" ]; then
            # Tout le dossier du programme, liens symboliques compris (libllama.dylib → libllama.0.dylib…).
            cp -a "$(dirname "$server")/." "$pack/"
          else
            cp "$server" "$pack/"
            find "$src" \( -type f -o -type l \) \( -name '*.so' -o -name '*.so.*' \) -exec cp -L {} "$pack/" \;
          fi
          chmod +x "$pack/llama-server"
          ls -l "$pack"
          (cd "$pack" && zip -qry "$out/$name" .)
          ;;
        *) fail "moteur « $id » : pas de recette de fabrication pour from = ci" ;;
      esac
      ;;
    *) fail "$id : « from » inconnu : « $from »" ;;
  esac
  check_zip "$out/$name" "$root" "$id" "$options"
  echo "Prêt : $name ($(size_of "$out/$name") octets, SHA-256 $(sha_of "$out/$name"))"
done 3<<<"$rows"

echo; echo "══ out/ ══"; ls -l "$out"
