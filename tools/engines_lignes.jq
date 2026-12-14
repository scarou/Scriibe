# Une ligne par fichier de moteur du verrou engines.lock.json (format 2) : la version par défaut de chaque moteur, puis celles de son
# catalogue. Partagé par tools/moteurs_ci.sh (la CI) et tools/signer_manifeste.sh (le signataire), pour qu'ils lisent le même verrou.
# Chaque ligne : id, version (identifiant Scriibe), tag (étiquette amont), upstream, commit (whisper compilé), label, default (vrai pour la
# version par défaut), system, variant, puis les champs du fichier (name, from, size, sha256, asset, source, root, requiredOptions…).
# `upstream` et `commit` ne se reprennent jamais d'une autre version : une entrée du catalogue les dit elle-même.
.engines | to_entries[] | .key as $id | .value as $e
| ([$e + {default: true}] + [($e.catalogue // [])[] | . + {default: false}])[]
| . as $v
| {id: $id, version: $v.version, tag: ($v.tag // $v.version), upstream: $v.upstream, commit: $v.commit, label: ($v.label // $v.version), default: $v.default}
  as $base
| $v.files | to_entries[] | .key as $system | .value | to_entries[]
| $base + {system: $system, variant: .key} + .value
