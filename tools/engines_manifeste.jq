# Le bloc `engines` du manifeste, tiré du verrou engines.lock.json (format 2).
# Entrée : le verrou. --argjson sums '{"nom.zip": {"size": N, "sha256": "…"}}' : les tailles et sommes **recalculées** sur les fichiers de la
# Release (jamais celles que dit GitHub, jamais celles du verrou pour un fichier compilé).
# Haut de chaque moteur = sa version par défaut, au format de toujours (lifecycle, version, files) : une Scriibe d'avant le catalogue lit
# le manifeste sans rien y changer, les champs en plus lui sont inconnus et ignorés. En plus : tag, upstream, label, recommended (si posée
# par le banc), et `catalogue` (les autres versions testées : version, tag, upstream, label, added, files).
# Recopiés d'un fichier : name, size, sha256 (recalculés), root, requiredOptions. from, asset, workflow, source, commit ne servent qu'à la CI
# et au signataire.
def files($sums): .files | with_entries(.value |= with_entries(.value |= (
  . as $f
  | {name: $f.name, size: $sums[$f.name].size, sha256: $sums[$f.name].sha256}
  + (if $f.root then {root: $f.root} else {} end)
  + (if $f.requiredOptions then {requiredOptions: $f.requiredOptions} else {} end)
)));
def meta: {tag: (.tag // .version), upstream: .upstream, label: (.label // .version)};
.engines | with_entries(.value |= (
  . as $e
  | {lifecycle: .lifecycle, version: .version}
  + meta
  + (if (.recommended | type) == "object" then {recommended: .recommended} else {} end)
  + {files: files($sums)}
  + (if (($e.catalogue // []) | length) > 0
     then {catalogue: [$e.catalogue[] | {version: .version} + meta + (if .added then {added: .added} else {} end) + {files: files($sums)}]}
     else {} end)
))
