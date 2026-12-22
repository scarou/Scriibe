import { describe, expect, it, vi } from 'vitest';
import { historyRefresher } from './historyrefresh';

describe('relecture de l’historique', () => {
  it('ne relit rien tant que le repère ne change pas', async () => {
    let stamp = '1';
    const read = vi.fn(async () => ['a']);
    const apply = vi.fn();
    const history = historyRefresher(async () => stamp, read, apply);
    await history.poll();
    await history.poll();
    expect(read).toHaveBeenCalledTimes(1);
    expect(apply).toHaveBeenCalledTimes(1);
    stamp = '2';
    await history.poll();
    expect(read).toHaveBeenCalledTimes(2);
  });

  it('ignore une relecture partie avant une suppression : la ligne ne revient pas', async () => {
    let rows = ['a', 'b'];
    let stamp = 1;
    let release = () => {};
    let slow = true;
    let shown: string[] = [];
    const read = async () => {
      const out = [...rows];
      if (slow) {
        slow = false;
        await new Promise<void>((done) => (release = done));
      }
      return out;
    };
    const history = historyRefresher(async () => String(stamp), read, (out) => (shown = out));
    const late = history.poll();
    await vi.waitFor(() => expect(slow).toBe(false));
    await history.change(async () => {
      rows = ['b'];
      stamp++;
    });
    expect(shown).toEqual(['b']);
    release();
    await late;
    expect(shown).toEqual(['b']);
  });
});
