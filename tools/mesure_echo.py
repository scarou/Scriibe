#!/usr/bin/env python3
"""Mesure de « l'écho » du dictionnaire : mots de « Mes mots » qui sortent sans avoir été prononcés.

Usage : mesure_echo.py --serveur WHISPER_SERVER --modele GGML --dictionnaire dictionary.json --corpus DOSSIER
        [--listes 0,5,10,20,tout] [--passes 3] [--langue fr]

DOSSIER contient `corpus.md` (textes de vérité) et `audio/wav/<Id>.wav` (16 kHz mono 16 bits).
La requête, la reprise en plein contexte et le filtre d'écho reprennent `crates/engines/src/whisper.rs`,
le gain des voix faibles `crates/platform/src/audio.rs` (niveau approché par fenêtres de 10 ms).
Avec `--port`, le serveur est déjà lancé ailleurs (par exemple sur un autre PC, par un tunnel SSH) et le
script ne le lance ni ne l'arrête. Avec `--delais`, ne mesure que le temps de réponse des audios de 10 à 25 s
(médiane des passes), et le temps du seul envoi (requête sur une adresse inconnue) pour le retrancher.
N'affiche que des chiffres : ni texte transcrit, ni mot du dictionnaire. Rien n'est écrit sur le disque.
Lance son propre serveur sur un port libre et ne l'arrête que par son processus.
"""
import argparse, array, difflib, io, json, math, os, random, re, socket, statistics, subprocess, sys, time, unicodedata, urllib.request, uuid, wave
from pathlib import Path

SHORT_SECONDS, SHORT_CTX = 9.0, 512
SILENT, TARGET, MAX_GAIN = 0.004, 0.06, 10.0


def fold(s):
    return unicodedata.normalize("NFD", s.lower()).encode("ascii", "ignore").decode()


def tokens(s):
    return re.findall(r"[^\W_]+", s.lower())


def contains(hay, needle):
    n = len(needle)
    return n > 0 and any(hay[i:i + n] == needle for i in range(len(hay) - n + 1))


def sounds_like(entry, ref):
    """Le mot absent ressemble-t-il à un passage prononcé (orthographe corrigée, pas invention) ?"""
    target = fold("".join(tokens(entry)))
    n = len(tokens(entry))
    for size in (n - 1, n, n + 1, n + 2):
        for i in range(max(0, len(ref) - size + 1) if size > 0 else 0):
            if difflib.SequenceMatcher(None, target, fold("".join(ref[i:i + size]))).ratio() >= 0.75:
                return True
    return False


def clean(text):
    return " ".join(re.sub(r"\[[^\]]*\]", " ", text).split())


def strip_echo(text, words):
    words = [w for w in words if w]
    for length in range(len(words), 2, -1):
        for start in range(len(words) - length + 1):
            run = ", ".join(words[start:start + length]).lower()
            low = text.lower()
            if len(low) != len(text):
                continue
            at = low.find(run)
            if at >= 0:
                head = text[:at].rstrip().rstrip(",").rstrip()
                tail = text[at + len(run):].lstrip().lstrip(".,").lstrip()
                text = head + (" " if head and tail else "") + tail
    return text


def repeats_itself(text):
    words = [w.strip("'-").lower() for w in re.split(r"[^\w'-]+", text.replace("’", "'"))]
    words = [w for w in words if w]
    n = len(words)
    if n >= 2 and n % 2 == 0 and words[:n // 2] == words[n // 2:]:
        return True
    for size in range(1, n // 2 + 1):
        for at in range(n - 2 * size + 1):
            if words[at:at + size] != words[at + size:at + 2 * size]:
                continue
            third = at + 3 * size <= n and words[at:at + size] == words[at + 2 * size:at + 3 * size]
            cut = size >= 2 and at + 2 * size < n and n - (at + 2 * size) < size and words[at + 2 * size:] == words[at:at + n - (at + 2 * size)]
            if size >= 4 or third or cut:
                return True
    return False


def is_number_run(text):
    parts = [t for t in re.split(r"[\W_]+", text) if t]
    if not all(t.isdigit() or t.lower() in ("et", "and") for t in parts):
        return False
    return sum(t.isdigit() for t in parts) >= 6


def read_pcm(path):
    with wave.open(str(path)) as w:
        assert (w.getframerate(), w.getnchannels(), w.getsampwidth()) == (16000, 1, 2), path.name
        return array.array("h", w.readframes(w.getnframes()))


def prepare(pcm):
    """(wav tel qu'envoyé, durée, niveau avant gain)."""
    level = max((math.sqrt(sum((x / 32768) ** 2 for x in pcm[i:i + 160]) / len(pcm[i:i + 160])) for i in range(0, len(pcm), 160)), default=0.0)
    gain = min(TARGET / level, MAX_GAIN) if SILENT <= level < TARGET else 1.0
    if gain > 1:
        pcm = array.array("h", (max(-32768, min(32767, round(x * gain))) for x in pcm))
    out = io.BytesIO()
    with wave.open(out, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(16000)
        w.writeframes(pcm.tobytes())
    return out.getvalue(), len(pcm) / 16000, level


def derived(pcms, refs):
    """Prises difficiles, en mémoire : début de chaque dictée courte, et bruit blanc seul au-dessus du seuil muet."""
    out = {}
    for i, pcm in pcms.items():
        if i[0] in "LD" and len(pcm) <= SHORT_SECONDS * 16000:
            # On saute le silence du début avant de couper.
            start = next((k for k in range(0, len(pcm) - 160, 160) if max(map(abs, pcm[k:k + 160])) > 600), 0)
            for seconds in (0.6, 1.0, 1.5):
                out[f"T{seconds}-{i}"] = ("coupé", pcm[start:start + int(seconds * 16000)], refs[i])
    rng = random.Random(1)
    for level in (0.005, 0.012, 0.03):
        for seconds in (0.5, 1.0, 2.0, 3.0, 6.0):
            noise = array.array("h", (round(rng.gauss(0, level) * 32767) for _ in range(int(seconds * 16000))))
            out[f"B{level}-{seconds}"] = ("bruit", noise, "")
    return out


def post(port, wav, lang, words, ctx):
    boundary = "mesure-" + uuid.uuid4().hex
    body = bytearray(f'--{boundary}\r\nContent-Disposition: form-data; name="file"; filename="audio.wav"\r\nContent-Type: audio/wav\r\n\r\n'.encode())
    body += wav + b"\r\n"
    fields = [("response_format", "json"), ("temperature", "0.0"), ("language", lang)]
    if ctx:
        fields.append(("audio_ctx", str(ctx)))
    prompt = ", ".join(w for w in words if w)
    if prompt:
        fields.append(("prompt", prompt))
    for name, value in fields:
        body += f'--{boundary}\r\nContent-Disposition: form-data; name="{name}"\r\n\r\n{value}\r\n'.encode()
    body += f"--{boundary}--\r\n".encode()
    req = urllib.request.Request(f"http://127.0.0.1:{port}/inference", data=bytes(body),
                                 headers={"Content-Type": f"multipart/form-data; boundary={boundary}"})
    with urllib.request.urlopen(req, timeout=180) as r:
        return clean(json.load(r)["text"])


def transcribe(port, wav, seconds, lang, words):
    """Rend (avant filtre, après filtre, reprise faite)."""
    short = seconds <= SHORT_SECONDS
    raw = post(port, wav, lang, words, SHORT_CTX if short else None)
    final = strip_echo(raw, words)
    if short and (repeats_itself(final) or (is_number_run(final) and seconds <= 2.0)):
        raw = post(port, wav, lang, words, None)
        return raw, strip_echo(raw, words), True
    return raw, final, False


def references(corpus):
    refs = {}
    for line in (corpus / "corpus.md").read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if re.fullmatch(r"L\d\d", cells[0]):
            refs[cells[0]] = cells[1]
        elif re.fullmatch(r"D\d\d", cells[0]) and len(cells) >= 4:
            refs[cells[0]] = cells[-1]
        elif re.fullmatch(r"S\d\d", cells[0]):
            refs[cells[0]] = ""
    return refs


def analyse(text, ref, full):
    """Mots du dictionnaire entier : inventés, variantes d'un mot prononcé, prononcés et bien écrits."""
    out, said = tokens(text), tokens(ref)
    found = [w for w in full if contains(out, tokens(w))]
    invented, variant, right = [], [], []
    for w in found:
        if contains(said, tokens(w)):
            right.append(w)
        elif sounds_like(w, said):
            variant.append(w)
        else:
            invented.append(w)
    rest = list(out)
    for w in sorted(found, key=lambda x: -len(tokens(x))):
        n = len(tokens(w))
        i = 0
        while i <= len(rest) - n:
            if rest[i:i + n] == tokens(w):
                del rest[i:i + n]
            else:
                i += 1
    return invented, variant, right, bool(found) and not rest


def delays(port, audio, lang, lists, passes):
    chosen = {i: v for i, v in audio.items() if 10 <= v[1] <= 25}
    sending = []
    for wav, _, _ in chosen.values():
        start = time.monotonic()
        try:
            urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{port}/envoi-seul", data=wav), timeout=60).close()
        except OSError:
            pass
        sending.append(time.monotonic() - start)
    print(f"audios de 10 à 25 s : {len(chosen)} ; envoi seul, médiane {statistics.median(sending):.2f} s, maximum {max(sending):.2f} s")
    first = next(iter(chosen.values()))
    transcribe(port, first[0], first[1], lang, [])  # chauffe
    for name, words in lists.items():
        per_file = {i: [] for i in chosen}
        for _ in range(passes):
            for i, (wav, seconds, _) in chosen.items():
                start = time.monotonic()
                transcribe(port, wav, seconds, lang, words)
                per_file[i].append(time.monotonic() - start)
        medians = {i: statistics.median(v) for i, v in per_file.items()}
        values = list(medians.values())
        print(f"liste {name} : médiane {statistics.median(values):.1f} s, minimum {min(values):.1f} s, maximum {max(values):.1f} s")
        print("  " + ", ".join(f"{i} {audio[i][1]:.1f}→{t:.1f}" for i, t in medians.items()), flush=True)


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--serveur")
    p.add_argument("--modele")
    p.add_argument("--port", type=int, help="serveur déjà lancé sur 127.0.0.1:PORT")
    p.add_argument("--delais", action="store_true")
    p.add_argument("--dictionnaire", required=True)
    p.add_argument("--corpus", required=True, type=Path)
    p.add_argument("--listes", default="0,5,10,20,tout")
    p.add_argument("--passes", type=int, default=3)
    p.add_argument("--langue", default="fr")
    p.add_argument("--derivees", action="store_true", help="ajoute les prises coupées et les bruits fabriqués en mémoire")
    a = p.parse_args()
    if not a.port and not (a.serveur and a.modele):
        p.error("--serveur et --modele, ou --port")

    full = [w for w in json.loads(Path(a.dictionnaire).read_text(encoding="utf-8"))["words"] if w]
    refs = references(a.corpus)
    files = sorted((a.corpus / "audio/wav").glob("*.wav"))
    assert files and all(f.stem in refs for f in files), "audio sans texte de vérité"
    pcms = {f.stem: read_pcm(f) for f in files}
    audio = {i: prepare(pcm) for i, pcm in pcms.items()}
    group = {i: "silence" if i.startswith("S") else "court" if audio[i][1] <= SHORT_SECONDS else "long" for i in audio}
    if a.derivees:
        extra = derived(pcms, refs)
        audio = {}
        group = {}
        for i, (kind, pcm, ref) in extra.items():
            audio[i], group[i], refs[i] = prepare(pcm), kind, ref

    # Listes : N premiers mots du fichier ; « tirN » : N mots tirés au sort (graine fixe).
    lists = {}
    for name in a.listes.split(","):
        if name == "tout":
            lists[name] = full
        elif name.startswith("tir"):
            lists[name] = random.Random(1).sample(full, int(name[3:]))
        else:
            lists[name] = full[:int(name)]

    port, proc = a.port, None
    if not port:
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        threads = min(os.cpu_count() or 4, 8)
        proc = subprocess.Popen([a.serveur, "-m", a.modele, "--host", "127.0.0.1", "--port", str(port), "-l", "auto", "-t", str(threads)],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    results = {}
    try:
        for _ in range(240):
            assert proc is None or proc.poll() is None, "le serveur s'est arrêté"
            try:
                socket.create_connection(("127.0.0.1", port), 0.5).close()
                break
            except OSError:
                time.sleep(0.5)
        print(f"serveur {'pid ' + str(proc.pid) if proc else 'externe'}, port {port} ; {len(full)} mots ; {len(audio)} audios ; {a.passes} passes", flush=True)
        if a.delais:
            delays(port, audio, a.langue, lists, a.passes)
            return
        for name, words in lists.items():
            for n in range(a.passes):
                for i, (wav, seconds, _) in audio.items():
                    results[name, n, i] = transcribe(port, wav, seconds, a.langue, words)
            print(f"liste {name} faite", flush=True)
    finally:
        if proc:
            proc.terminate()
            proc.wait(10)

    muted = sorted(i for i in audio if audio[i][2] < SILENT)
    print(f"\nArrêtés par le seuil « micro muet » avant Whisper : {len(muted)} ({', '.join(muted) or 'aucun'})")
    # Mots inventés sans aucune liste : le témoin.
    base = {(i, w) for (name, n, i), r in results.items() if name == "0" for w in analyse(r[0], refs[i], full)[0]}
    for name, words in lists.items():
        print(f"\n== liste {name} : {len(words)} mots, {len(', '.join(words))} caractères ==")
        echoed = sorted({i for (k, _, i), r in results.items() if k == name and analyse(r[0], refs[i], full)[0]})
        if not a.derivees and echoed:
            print("avec mot inventé avant filtre : " + ", ".join(f"{i} ({audio[i][1]:.1f} s, niveau {audio[i][2]:.4f})" for i in echoed))
        for g in ("silence", "court", "long", "coupé", "bruit", "tous"):
            ids = [i for i in audio if g in ("tous", group[i])]
            if not ids:
                continue
            c = dict.fromkeys(("avant", "après", "du_prompt", "entendus", "seuls1", "seuls2", "seuls3", "mêlés", "variantes", "justes", "reprises", "vides"), 0)
            ever = set()
            for n in range(a.passes):
                for i in ids:
                    raw, final, retried = results[name, n, i]
                    c["reprises"] += retried
                    before = analyse(raw, refs[i], full)
                    invented, variant, right, only = analyse(final, refs[i], full)
                    c["avant"] += bool(before[0])
                    c["variantes"] += bool(variant)
                    c["justes"] += len(right)
                    c["vides"] += not final
                    if invented:
                        ever.add(i)
                        c["après"] += 1
                        c["entendus"] += audio[i][2] >= SILENT
                        c["du_prompt"] += any((i, w) not in base for w in invented)
                        if only:
                            c["seuls%d" % min(len(invented) + len(variant) + len(right), 3)] += 1
                        else:
                            c["mêlés"] += 1
            total = len(ids) * a.passes
            print(f"{g:8} sorties {total:4} | avec mot inventé : avant filtre {c['avant']} ({c['avant'] / total:.0%}), après {c['après']} "
                  f"({c['après'] / total:.0%}), dont dues à la liste {c['du_prompt']}, non muets {c['entendus']} ; fichiers touchés {len(ever)}/{len(ids)}")
            print(f"{'':8} texte fait seulement de mots de la liste : 1 mot {c['seuls1']}, 2 mots {c['seuls2']}, 3+ {c['seuls3']} ; mêlé au texte {c['mêlés']} ; "
                  f"variantes d'un mot dit {c['variantes']} ; mots dits bien écrits {c['justes']} ; reprises {c['reprises']} ; sorties vides {c['vides']}")


if __name__ == "__main__":
    sys.exit(main())
