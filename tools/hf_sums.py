#!/usr/bin/env python3
"""Lit sur Hugging Face (API publique, lecture seule) la révision, la taille et le SHA-256 des modèles du catalogue de Scriibe
(`crates/cli/src/web/catalog.rs`, table `MODEL_SOURCES`) et imprime les trois valeurs de chaque modèle, à recopier dans la table.

Rien n'est téléchargé : seules les listes de fichiers (`/api/models/<dépôt>` et `/tree/<révision>`) sont lues. Le SHA-256 est le champ
`lfs.oid` de l'API. À relancer quand un modèle change de fichier ; relire la différence avant de la commiter.

Usage : python3 -I tools/hf_sums.py
"""

import json
import re
import sys
import urllib.request
from pathlib import Path

CATALOG = Path(__file__).resolve().parent.parent / "crates/cli/src/web/catalog.rs"
SOURCE = re.compile(r'ModelSource\s*\{\s*id:\s*"([^"]+)",\s*repo:\s*"([^"]+)",\s*file:\s*"([^"]+)"', re.S)


def get(url):
    request = urllib.request.Request(url, headers={"User-Agent": "scriibe", "Accept": "application/json"})
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)


def main():
    models = SOURCE.findall(CATALOG.read_text(encoding="utf-8"))
    if not models:
        sys.exit("aucun modèle trouvé dans catalog.rs")
    for ident, repo, name in models:
        revision = get("https://huggingface.co/api/models/" + repo)["sha"]
        tree = get("https://huggingface.co/api/models/" + repo + "/tree/" + revision)
        entry = next((e for e in tree if e["path"] == name), None)
        if entry is None or "lfs" not in entry:
            sys.exit(ident + " : fichier absent ou sans somme (" + name + ")")
        print(ident)
        print('    revision: Some("' + revision + '"),')
        print('    sha256: Some("' + entry["lfs"]["oid"] + '"),')
        print("    size: Some(" + str(entry["lfs"]["size"]) + "),")


if __name__ == "__main__":
    main()
