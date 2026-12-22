/** Relecture de la page Historique : seulement quand le repère a changé, et jamais avec une réponse partie avant une suppression. */
export function historyRefresher<T>(stamp: () => Promise<string>, read: () => Promise<T>, apply: (out: T) => void) {
  let shown: string | null = null;
  let generation = 0;
  let polling = false;

  async function refresh() {
    const before = generation;
    // Le repère est pris avant la lecture : un changement survenu entre les deux fait relire au tour suivant.
    const next = await stamp();
    if (next === shown) return;
    const out = await read();
    if (before !== generation) return;
    shown = next;
    apply(out);
  }

  return {
    /** La relecture périodique : une seule à la fois. */
    async poll() {
      if (polling) return;
      polling = true;
      try {
        await refresh();
      } finally {
        polling = false;
      }
    },
    /** Une suppression (ou tout changement demandé par la page), puis la relecture. */
    async change(send: () => Promise<unknown>) {
      generation++;
      try {
        await send();
      } finally {
        generation++;
        shown = null;
      }
      await refresh();
    },
  };
}
