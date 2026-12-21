#!/usr/bin/env python3
"""Mesure des transcriptions Whisper d'un corpus épelé (corpus-epeler).

Usage : mesure_epeler.py DOSSIER_CORPUS modele1 modele2 ...
Lit DOSSIER/references.tsv et DOSSIER/transcriptions/<modele>.<id>.txt.
Trois niveaux : brut (identique), lettres (lettres et chiffres seuls, casse
ignorée), règle (fusion sans modèle : mots -> signes, séparateurs retirés
entre caractères isolés, alphabet radio réduit aux initiales).
"""
import re, sys, unicodedata, json
from pathlib import Path

def plain(s):
    return unicodedata.normalize("NFD", s).encode("ascii", "ignore").decode().lower()

def alnum(s):
    return re.sub(r"[^0-9a-z]", "", plain(s))

def lev(a, b):
    p = list(range(len(b) + 1))
    for i, x in enumerate(a, 1):
        c = [i]
        for j, y in enumerate(b, 1):
            c.append(min(p[j] + 1, c[j - 1] + 1, p[j - 1] + (x != y)))
        p = c
    return p[-1]

def radio_initials(text):
    words = [w for w in re.split(r"[\s,.;]+", text) if w]
    out, i = [], 0
    while i < len(words):
        w = words[i]
        if i + 1 < len(words) and plain(words[i + 1]) == "comme":
            out.append(w[0]); i += 3  # « A comme Anatole »
        else:
            out.append(w[0]); i += 1  # OTAN : première lettre du mot
    return "".join(out)

def rule(text, typ):
    t = text.strip()
    if typ == "radio":
        return radio_initials(t)
    if typ == "courriel":
        t = re.sub(r"(?i)\b(?:à ?robase|a ?r+obase|arobase)\b", "@", t)
        t = re.sub(r"(?i)\s*\bpoint\b\s*", ".", t)
        t = re.sub(r"(?i)\s*\btiret\b\s*", "-", t)
        t = re.sub(r"(?i)\s*\bsous-tiret\b\s*", "_", t)
    else:
        t = re.sub(r"(?i)\s*\btiret\b\s*", "-", t)
        t = re.sub(r"(?i)\s*\bpoint\b\s*", ".", t)
    # retire les séparateurs entre caractères isolés (« D-U-P », « 0, 9, 2 »)
    t = re.sub(r"(?<=\w)[\s,\-]+(?=\w(?![\w]))", "", t) if typ != "courriel" else t
    prev = None
    while prev != t:
        prev = t
        t = re.sub(r"\b(\w)[\s,\-]+(?=\w\b)", r"\1", t)
    return t.strip(" .,;")

def main():
    d = Path(sys.argv[1]); models = sys.argv[2:]
    refs = [l.rstrip("\n").split("\t") for l in (d / "references.tsv").read_text().splitlines()[1:]]
    res = {}
    for m in models:
        rows = []
        for id_, typ, dire, att in refs:
            f = d / "transcriptions" / f"{m}.{id_}.txt"
            out = f.read_text().strip() if f.exists() else ""
            r = rule(out, typ.split(" ")[0])
            ref_a = alnum(att)
            sig = lambda s: re.sub(r"[^0-9a-z@.\-_]", "", plain(s))
            ok_brut = out == att
            ok_let = alnum(out) == ref_a
            ok_reg = (sig(r) == sig(att)) if typ == "courriel" else (alnum(r) == ref_a)
            ok_reg_casse = r == att
            dist = lev(alnum(r), ref_a)
            seps = len(re.findall(r"[,\-.;]", out)) if typ in ("nom", "code") or typ.startswith("mot") else 0
            rows.append(dict(id=id_, type=typ.split(" ")[0], out=out, regle=r, brut=ok_brut,
                             lettres=ok_let, regle_ok=ok_reg, regle_casse=ok_reg_casse,
                             dist=dist, n=len(ref_a), seps=seps))
        res[m] = rows
    (d / "mesure.json").write_text(json.dumps(res, ensure_ascii=False, indent=1))
    types = sorted({r["type"] for r in next(iter(res.values()))}, key=lambda t: [x[1] for x in refs].index(t) if t in [x[1] for x in refs] else 0)
    for m, rows in res.items():
        print(f"\n== {m}")
        print(f"{'type':10} {'n':>3} {'brut':>5} {'lettres':>8} {'règle':>6} {'règle+casse':>12} {'car.juste%':>11} {'avec sép.':>10}")
        for t in types + ["TOTAL"]:
            s = [r for r in rows if t == "TOTAL" or r["type"] == t]
            n = len(s); chars = sum(r["n"] for r in s)
            acc = 100 * (1 - sum(r["dist"] for r in s) / chars)
            print(f"{t:10} {n:3} {sum(r['brut'] for r in s):5} {sum(r['lettres'] for r in s):8} {sum(r['regle_ok'] for r in s):6} {sum(r['regle_casse'] for r in s):12} {acc:10.1f} {sum(1 for r in s if r['seps']):10}")

if __name__ == "__main__":
    main()
