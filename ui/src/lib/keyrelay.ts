/**
 * Quand la fenêtre de Scriibe a le focus, le crochet clavier du système ne reçoit rien (S06, cause inconnue) : la page relaie elle-même
 * ses touches au programme (`api/keys/page`), qui les traite comme celles du crochet. Les répétitions d'une touche tenue sont ignorées,
 * et la perte du focus relâche ce qui était tenu (le relâchement ne serait jamais vu).
 */
export type KeyRelay = {
  down: (e: { code: string; repeat: boolean; editable?: boolean }) => void;
  up: (e: { code: string }) => void;
  blur: () => void;
};

export function createKeyRelay(send: (body: { code?: string; down?: boolean; release?: boolean; editable?: boolean }) => Promise<unknown>): KeyRelay {
  const pressed = new Set<string>();
  // Les messages partent l'un après l'autre, dans l'ordre des touches.
  let sending: Promise<unknown> = Promise.resolve();
  const post = (body: { code?: string; down?: boolean; release?: boolean; editable?: boolean }) => {
    sending = sending.then(() => send(body)).catch(() => {});
  };
  return {
    down(e) {
      if (e.repeat || pressed.has(e.code)) return;
      pressed.add(e.code);
      // `editable` : un champ de texte a le focus (sans lui, une dictée faite ici n'a nulle part où se coller : le programme le dit).
      post(e.editable === undefined ? { code: e.code, down: true } : { code: e.code, down: true, editable: e.editable });
    },
    up(e) {
      // Le relâchement d'une touche appuyée avant la fenêtre est relayé aussi : la dictée a pu commencer par le crochet du système avant
      // que la fenêtre prenne le focus, et ce relâchement est alors le seul qui reste (le programme l'ignore s'il ne sert à rien).
      pressed.delete(e.code);
      post({ code: e.code, down: false });
    },
    blur() {
      if (pressed.size === 0) return;
      pressed.clear();
      post({ release: true });
    },
  };
}
