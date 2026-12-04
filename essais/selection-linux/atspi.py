#!/usr/bin/env python3
"""Sonde AT-SPI : le texte sélectionné de l'appli active (pas de touche envoyée, presse-papiers intact). Usage : atspi.py [secondes]"""
import sys, time, gi
gi.require_version("Atspi", "2.0")
from gi.repository import Atspi

time.sleep(float(sys.argv[1]) if len(sys.argv) > 1 else 0)
desk = Atspi.get_desktop(0)
print(f"[atspi] applis visibles : {desk.get_child_count()}")
found = []

def walk(node, app, depth=0, active=False):
    if depth > 40:
        return
    try:
        st = node.get_state_set()
        role = node.get_role_name()
        if st.contains(Atspi.StateType.FOCUSED) or st.contains(Atspi.StateType.SELECTABLE_TEXT) or st.contains(Atspi.StateType.EDITABLE):
            try:
                n = Atspi.Text.get_n_selections(node)
                if n > 0:
                    s, e = Atspi.Text.get_selection(node, 0).start_offset, Atspi.Text.get_selection(node, 0).end_offset
                    txt = Atspi.Text.get_text(node, s, e)
                    found.append((app, role, st.contains(Atspi.StateType.FOCUSED), txt))
            except Exception:
                pass
        for i in range(node.get_child_count()):
            walk(node.get_child_at_index(i), app, depth + 1, active)
    except Exception:
        pass

for i in range(desk.get_child_count()):
    app = desk.get_child_at_index(i)
    name = app.get_name()
    for j in range(app.get_child_count()):
        win = app.get_child_at_index(j)
        try:
            ws = win.get_state_set()
            act = ws.contains(Atspi.StateType.ACTIVE)
        except Exception:
            continue
        print(f"[atspi]  {name} / {win.get_name()!r} active={act}")
        if act:
            walk(win, name)
if not found:
    print("[atspi] RIEN : aucune sélection de texte lisible dans la fenêtre active")
for app, role, foc, txt in found:
    print(f"[atspi] LU {len(txt)} caractères dans {app} ({role}, focus={foc}) : {txt[:60]!r}")
