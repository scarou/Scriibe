# Le bloc `engines` du manifeste (format : docs/CHANTIER_MISES_A_JOUR.md § Tâche 14), tiré du verrou engines.lock.json.
# Entrée : le verrou. --argjson sums '{"nom.zip": {"size": N, "sha256": "…"}}' : les tailles et sommes **recalculées** sur les fichiers de la
# Release (jamais celles que dit GitHub, jamais celles du verrou pour un fichier compilé). Sont recopiés : lifecycle, version, name, root,
# requiredOptions. upstream, from, workflow, source, commit ne servent qu'à la CI et au signataire.
.engines | with_entries(.value |= {
  lifecycle: .lifecycle,
  version: .version,
  files: (.files | with_entries(.value |= with_entries(.value |= (
    . as $f
    | {name: $f.name, size: $sums[$f.name].size, sha256: $sums[$f.name].sha256}
    + (if $f.root then {root: $f.root} else {} end)
    + (if $f.requiredOptions then {requiredOptions: $f.requiredOptions} else {} end)
  ))))
})
