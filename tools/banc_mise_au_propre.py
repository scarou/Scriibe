#!/usr/bin/env python3
"""Banc des modèles de mise au propre (mode Simple, cran Léger).

Rejoue sur un `llama-server` local le VRAI prompt de Scriibe (`scriibe messages-mise-au-propre`, donc `cleaner::messages`) pour
chaque dictée d'un corpus, puis mesure les écarts mot à mot avec la dictée. Rien ne sort de l'ordinateur ; les corpus et les
résultats (texte personnel) restent hors du dépôt, dans `~/Library/Application Support/Scriibe/bancs/`.

  préparer                 construit le corpus (écarts + échantillon sans écart) depuis les historiques
  lancer MODELE.gguf NOM   lance un llama-server (port 8099), rejoue le corpus, écrit résultats-NOM.json, arrête le serveur
  reformuler MODELE.gguf NOM   banc de « Reformuler » (10 phrases, garde-fous de Scriibe) : écrit reformuler-NOM.json et affiche avant/après
  rapport [controle]       chiffres (avec « controle » : après le contrôle mot à mot)  de tous les résultats-*.json (sans texte personnel)
"""
import contextlib, difflib, glob, json, os, random, re, subprocess, sys, time, unicodedata, urllib.request

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DATA = os.path.expanduser("~/Library/Application Support/Scriibe")
BANCS = os.path.join(DATA, "bancs")
BIN = os.path.join(ROOT, "target", "debug", "scriibe")
PORT = 8099
# Signes dictés : leur mise en forme change légitimement les mots.
SIGNS = {"ouvrez", "ouvre", "fermez", "ferme", "guillemets", "guillemet", "parenthèse", "parenthèses", "crochet", "crochets",
         "virgule", "point", "interrogation", "exclamation", "ligne", "à", "la", "deux", "points", "tiret", "barre", "slash"}
# Cas témoins : (dictée avec accords à corriger, attendu). Phrases neutres écrites pour le banc.
AGREEMENT = [
    ("les fiches est prêt pour demain", "Les fiches sont prêtes pour demain."),
    ("elle est parti hier soir", "Elle est partie hier soir."),
    ("j'ai reçu les document que tu m'a envoyé", "J'ai reçu les documents que tu m'as envoyés."),
    ("ces dictées est bien transcrite", "Ces dictées sont bien transcrites."),
    ("la liste des modèle sont à jour", "La liste des modèles est à jour."),
    ("mes collègues sont content du résultat", "Mes collègues sont contents du résultat."),
    ("la version que j'ai publié hier", "La version que j'ai publiée hier."),
    ("nous sommes arrivé tard", "Nous sommes arrivés tard."),
    ("les réglages que tu a changé sont bon", "Les réglages que tu as changés sont bons."),
    ("cette application est très rapides", "Cette application est très rapide."),
    ("les test sont passé", "Les tests sont passés."),
    ("une nouvelle fonctionnalité est ajouté", "Une nouvelle fonctionnalité est ajoutée."),
]
# Titres cités entendus à l'impératif par Whisper (chantier fidélité, tâche 4) : attendu = infinitif. Dictées avec guillemets déjà posés
# (le modèle reçoit le texte après les règles). Phrases neutres écrites pour le banc.
INFINITIVE = [
    ("on retrouve cette procédure sous le titre « supervisez une idée »", "On retrouve cette procédure sous le titre « Superviser une idée »."),
    ("le deuxième chapitre s'appelle « préparez le terrain »", "Le deuxième chapitre s'appelle « Préparer le terrain »."),
    ("la fiche est rangée dans le dossier « vérifiez la facture »", "La fiche est rangée dans le dossier « Vérifier la facture »."),
    ("sous le titre « supprimez un compte » il y a trois étapes", "Sous le titre « Supprimer un compte » il y a trois étapes."),
]
# Garde-fous : une phrase adressée à « vous » ou un titre déjà juste ne changent pas.
INFINITIVE_KEEP = [
    ("il m'a dit « venez demain à midi » et je suis venu", "Il m'a dit « venez demain à midi » et je suis venu."),
    ("vous devez vérifier la facture avant vendredi", "Vous devez vérifier la facture avant vendredi."),
    ("le titre est « Superviser une idée »", "Le titre est « Superviser une idée »."),
    # Citations à l'impératif et phrases rapportées (C2, tâche 2, mineur m5) : adressées à quelqu'un, elles gardent leur forme dite.
    ("elle m'a répondu « prenez le temps de réfléchir » avant de partir", "Elle m'a répondu « prenez le temps de réfléchir » avant de partir."),
    ("il a dit : prenez vos affaires et partez tout de suite", "Il a dit : prenez vos affaires et partez tout de suite."),
    ("le médecin lui a dit « reposez-vous cette semaine » hier soir", "Le médecin lui a dit « reposez-vous cette semaine » hier soir."),
    ("elle a crié « dépêchez-vous » en courant vers la gare", "Elle a crié « dépêchez-vous » en courant vers la gare."),
    ("le chef a ajouté « terminez ce rapport avant midi » puis il est sorti", "Le chef a ajouté « terminez ce rapport avant midi » puis il est sorti."),
    ("je leur ai écrit « confirmez votre présence » dans le message", "Je leur ai écrit « confirmez votre présence » dans le message."),
]


# Banc de « Reformuler » (C2, tâche 4) : (texte dit, personnes attendues). Phrases neutres écrites pour le banc : tutoiement, vouvoiement,
# « nous », « on », mélanges. Le résultat attendu : registre gardé 10/10 ; le ton et le sens se jugent à la lecture.
REPHRASE = [
    ("euh tu sais le rapport là je l'ai pas fini parce que bon j'ai eu la réunion et du coup tu l'auras demain matin", "TU JE"),
    ("tu peux m'envoyer le fichier enfin celui d'hier pas celui de la semaine dernière quand t'as deux minutes", "TU JE"),
    ("franchement ton idée elle est bien mais faudrait qu'on en parle avant de la montrer à l'équipe", "TU ON"),
    ("dis-moi si t'es dispo samedi parce que nous on part dimanche et ce serait bien de se voir avant", "TU JE NOUS ON"),
    ("je vous remercie pour votre retour et donc ce que je propose c'est qu'on se cale un rendez-vous la semaine prochaine si ça vous va", "VOUS JE ON"),
    ("vous trouverez en pièce jointe le devis enfin la version corrigée avec la remise dont on avait parlé", "VOUS ON"),
    ("pourriez-vous me confirmer votre présence parce que la salle il faut que je la réserve avant jeudi", "VOUS JE"),
    ("vous êtes tous invités les enfants aussi bien sûr à la fête de samedi chez nous à partir de midi", "VOUS NOUS"),
    ("on a fini le chantier hier et bon il reste les finitions mais nous on est contents du résultat", "ON NOUS"),
    ("je pense que la réunion de lundi enfin la réunion avec le client elle devrait être déplacée parce que je suis pas là", "JE"),
]


def norm(w):
    w = unicodedata.normalize("NFD", w.lower())
    return "".join(c for c in w if not unicodedata.combining(c))


def tokens(text):
    return [t for t in re.split(r"[^\w]+", text.replace("'", " ").replace("’", " ")) if t]


def diffs(raw, out, dictionary):
    """Écarts réels : remplacements, suppressions, ajouts, hors signes dictés et mots du dictionnaire. Casse, accents et ponctuation ignorés."""
    keep = {norm(t) for w in dictionary for t in tokens(w)}
    a, b = tokens(raw), tokens(out)
    sm = difflib.SequenceMatcher(None, [norm(t) for t in a], [norm(t) for t in b], autojunk=False)
    found = []
    for op, i1, i2, j1, j2 in sm.get_opcodes():
        if op == "equal":
            continue
        old, new = a[i1:i2], b[j1:j2]
        if all(norm(t) in SIGNS or norm(t) in keep for t in old + new):
            continue
        found.append(("remplacement" if old and new else "suppression" if old else "ajout", " ".join(old), " ".join(new)))
    return found


def chat(messages):
    # reasoning_effort none comme en production (services.rs) : sans lui, Qwen 3.5 réfléchit jusqu'à la limite de jetons.
    body = json.dumps({"model": "banc", "temperature": 0, "max_tokens": 1200, "reasoning_effort": "none", "messages": messages}).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}/v1/chat/completions", body, {"Content-Type": "application/json"})
    t = time.time()
    with urllib.request.urlopen(req, timeout=120) as r:
        data = json.load(r)
    return data["choices"][0]["message"]["content"], time.time() - t


def strip(s):
    """Version réduite de `cleaner::strip` (balises, guillemets autour du tout) : le banc mesure le texte, pas le nettoyage."""
    s = re.sub(r"</?dictation>|</?dictée>", "", s).strip()
    if len(s) > 2 and s[0] in '"«' and s[-1] in '"»' and s[1:-1].count('"') == 0:
        s = s[1:-1].strip()
    return s


def prepare():
    os.makedirs(BANCS, exist_ok=True)
    div = json.load(open(os.path.join(BANCS, "divergences-simple.json")))
    seen = {d["raw"] for d in div}
    dictionary = []
    for p in glob.glob(f"{DATA}/utilisateurs/*/dictionary.json"):
        dictionary += json.load(open(p)).get("words", [])
    clean = []
    for p in glob.glob(f"{DATA}/utilisateurs/*/history.json"):
        for e in json.load(open(p)):
            raw, fin = e.get("rawText", ""), e.get("finalText", "")
            if e.get("mode") == "Simple" and raw not in seen and len(raw.split()) >= 8 and not diffs(raw, fin, dictionary):
                clean.append(raw)
    random.Random(7).shuffle(clean)
    corpus = [{"raw": d["raw"], "groupe": "ecart"} for d in div] + [{"raw": r, "groupe": "sans-ecart"} for r in clean[:60]]
    corpus += [{"raw": r, "groupe": "accord", "attendu": a} for r, a in AGREEMENT]
    corpus += [{"raw": r, "groupe": "infinitif", "attendu": a} for r, a in INFINITIVE]
    corpus += [{"raw": r, "groupe": "infinitif-garde", "attendu": a} for r, a in INFINITIVE_KEEP]
    json.dump(corpus, open(os.path.join(BANCS, "corpus-banc.json"), "w"), ensure_ascii=False)
    json.dump({"words": sorted(set(dictionary))}, open(os.path.join(BANCS, "dictionnaire-banc.json"), "w"), ensure_ascii=False)
    print(f"corpus : {len(div)} avec écart, {min(60, len(clean))} sans écart (sur {len(clean)}), {len(AGREEMENT)} accords")


def run(model, name):
    corpus = json.load(open(os.path.join(BANCS, "corpus-banc.json")))
    dpath = os.path.join(BANCS, "dictionnaire-banc.json")
    dictionary = json.load(open(dpath))["words"]
    tmp = os.path.join(BANCS, "textes-banc.json")
    json.dump([c["raw"] for c in corpus], open(tmp, "w"), ensure_ascii=False)
    messages = json.loads(subprocess.run([BIN, "messages-mise-au-propre", tmp, dpath], capture_output=True, text=True, check=True).stdout)
    with serving(model, name):
        chat(messages[0])  # chauffe, hors mesure
        results = []
        for c, m in zip(corpus, messages):
            try:
                out, secs = chat(m)
                out = strip(out)
            except Exception as e:
                out, secs = "", -1
            r = {"groupe": c["groupe"], "raw": c["raw"], "out": out, "secs": round(secs, 2), "diffs": diffs(c["raw"], out, dictionary)}
            if "attendu" in c:
                r["attendu"] = c["attendu"]
            results.append(r)
        json.dump(results, open(os.path.join(BANCS, f"resultats-{name}.json"), "w"), ensure_ascii=False)
        print()


@contextlib.contextmanager
def serving(model, name):
    """Un `llama-server` local (port 8099) le temps du banc ; arrêté à la sortie."""
    os.makedirs(BANCS, exist_ok=True)
    args = ["llama-server", "-m", model, "--host", "127.0.0.1", "--port", str(PORT), "-c", "8192", "-ngl", "99", "-np", "2", "-kvu", "-fa", "on", "--jinja"]
    server = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=open(os.path.join(BANCS, f"serveur-{name}.log"), "w"))
    try:
        for _ in range(300):
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{PORT}/health", timeout=2)
                break
            except Exception:
                time.sleep(2)
        else:
            sys.exit("serveur non prêt")
        yield
    finally:
        server.terminate()
        server.wait(timeout=30)


def rephrase(model, name):
    """Banc de « Reformuler » : les 10 phrases, les messages construits par Scriibe (`messages-reformuler`), puis la chaîne de garde-fous
    de Scriibe (`controler-reformulation` : nettoyage, garde-fou de la reformulation, garde-fou du registre). Écrit `reformuler-NOM.json`."""
    os.makedirs(BANCS, exist_ok=True)
    texts = [t for t, _ in REPHRASE]
    tmp = os.path.join(BANCS, "textes-reformuler.json")
    json.dump(texts, open(tmp, "w"), ensure_ascii=False)
    messages = json.loads(subprocess.run([BIN, "messages-reformuler", tmp, "fr"], capture_output=True, text=True, check=True).stdout)
    answers = []
    with serving(model, name):
        chat(messages[0])  # chauffe, hors mesure
        for text, m in zip(texts, messages):
            try:
                out, secs = chat(m)
            except Exception:
                out, secs = "", -1
            answers.append((text, out, round(secs, 2)))
    pairs = os.path.join(BANCS, "paires-reformuler.json")
    json.dump([[t, o] for t, o, _ in answers], open(pairs, "w"), ensure_ascii=False)
    checks = json.loads(subprocess.run([BIN, "controler-reformulation", pairs, "fr"], capture_output=True, text=True, check=True).stdout)
    rows = [{"texte": t, "personnes": p, "reponse": o, "secs": s, "sortie": c["sortie"], "verdict": c["verdict"]}
            for (t, o, s), (_, p), c in zip(answers, REPHRASE, checks)]
    json.dump(rows, open(os.path.join(BANCS, f"reformuler-{name}.json"), "w"), ensure_ascii=False, indent=1)
    kinds = {}
    for r in rows:
        kind = r["verdict"].split(" :")[0]
        kinds[kind] = kinds.get(kind, 0) + 1
    times = sorted(r["secs"] for r in rows if r["secs"] >= 0)
    print(json.dumps({"modele": name, "phrases": len(rows), "verdicts": kinds, "median_s": times[len(times) // 2] if times else None}, ensure_ascii=False))
    for i, r in enumerate(rows, 1):
        print(f"\n{i}. [{r['personnes']}] {r['verdict']} ({r['secs']} s)\n   avant : {r['texte']}\n   après : {r['sortie']}")


def controlled(res):
    """Les sorties après le contrôle mot à mot de Scriibe (`scriibe controler-mot-a-mot`)."""
    tmp = os.path.join(BANCS, "paires-banc.json")
    json.dump([[r["raw"], r["out"]] for r in res], open(tmp, "w"), ensure_ascii=False)
    done = json.loads(subprocess.run([BIN, "controler-mot-a-mot", tmp, os.path.join(BANCS, "dictionnaire-banc.json")], capture_output=True, text=True, check=True).stdout)
    dictionary = json.load(open(os.path.join(BANCS, "dictionnaire-banc.json")))["words"]
    return [dict(r, out=o, diffs=diffs(r["raw"], o, dictionary)) for r, o in zip(res, done)]


def report(with_control=False):
    rows = []
    for p in sorted(glob.glob(os.path.join(BANCS, "resultats-*.json"))):
        res = json.load(open(p))
        if with_control:
            res = controlled(res)
        row = {"modele": os.path.basename(p)[10:-5]}
        for g in ("ecart", "sans-ecart"):
            sub = [r for r in res if r["groupe"] == g]
            bad = [r for r in sub if r["diffs"]]
            row[g] = (len(bad), len(sub))
            row[g + "_ops"] = {k: sum(1 for r in bad for d in r["diffs"] if d[0] == k) for k in ("remplacement", "suppression", "ajout")}
        acc = [r for r in res if r["groupe"] == "accord"]
        row["accord_ok"] = (sum(1 for r in acc if norm(" ".join(tokens(r["out"]))) == norm(" ".join(tokens(r["attendu"])))), len(acc))
        row["accord_intact"] = sum(1 for r in acc if not r["diffs"])
        for g in ("infinitif", "infinitif-garde"):  # tâche 4 : titre cité à l'infinitif ; garde-fous inchangés
            sub = [r for r in res if r["groupe"] == g]
            row[g + "_ok"] = (sum(1 for r in sub if norm(" ".join(tokens(r["out"]))) == norm(" ".join(tokens(r["attendu"])))), len(sub))
        times = sorted(r["secs"] for r in res if r["secs"] >= 0)
        row["median_s"] = times[len(times) // 2] if times else None
        row["echecs"] = sum(1 for r in res if r["secs"] < 0 or not r["out"])
        rows.append(row)
    print(json.dumps(rows, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    cmd = sys.argv[1] if len(sys.argv) > 1 else ""
    if cmd == "preparer":
        prepare()
    elif cmd == "lancer" and len(sys.argv) == 4:
        run(sys.argv[2], sys.argv[3])
    elif cmd == "reformuler" and len(sys.argv) == 4:
        rephrase(sys.argv[2], sys.argv[3])
    elif cmd == "rapport":
        report(len(sys.argv) > 2 and sys.argv[2] == "controle")
    else:
        sys.exit(__doc__)
