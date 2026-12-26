import { beforeAll, describe, expect, it } from 'vitest';
import { clearPacks, setPack, translate } from '../../lib/i18n';
import { addRefusal, APP_LIMITS } from './shared';
import en from '../../../../langues/en/interface.json';
import es from '../../../../langues/es/interface.json';

// C13 tâche 4 (M9) : les limites et les doublons de « Mes applications » se disent, en fr, en et es.
beforeAll(() => {
  clearPacks();
  setPack('en', en as Record<string, string>);
  setPack('es', es as Record<string, string>);
});

describe('Mes applications : refus dits à l’écran', () => {
  it('accepte un mot ou un nom nouveau, dans la limite', () => {
    expect(addRefusal('opener', 'ouvre', ['lance'])).toBeNull();
    expect(addRefusal('name', 'Word', ['Safari'])).toBeNull();
    expect(addRefusal('opener', 'x'.repeat(APP_LIMITS.opener), [])).toBeNull();
  });

  it('refuse un doublon (sans tenir compte des majuscules) avec un message', () => {
    const refusal = addRefusal('opener', 'OUVRE', ['ouvre'])!;
    expect(translate(refusal, 'fr', { word: 'OUVRE' })).toBe('« OUVRE » est déjà dans la liste.');
    expect(translate(refusal, 'en', { word: 'OUVRE' })).toBe('“OUVRE” is already in the list.');
    expect(translate(addRefusal('name', 'Word', ['word'])!, 'es', { word: 'Word' })).toBe('«Word» ya se dice para esta aplicación.');
  });

  it('dit la limite de longueur et de nombre', () => {
    const long = addRefusal('opener', 'x'.repeat(APP_LIMITS.opener + 1), [])!;
    expect(translate(long, 'fr', { max: APP_LIMITS.opener })).toBe('Un mot d’ouverture a 40 signes au plus.');
    expect(translate(long, 'en', { max: APP_LIMITS.opener })).toContain('at most 40 characters');
    const many = Array.from({ length: APP_LIMITS.openers }, (_, i) => 'mot' + i);
    const full = addRefusal('opener', 'nouveau', many)!;
    expect(translate(full, 'fr', { count: APP_LIMITS.openers })).toContain('30 mots d’ouverture au plus');
    expect(translate(full, 'es', { count: APP_LIMITS.openers })).toContain('Como máximo 30 palabras de apertura');
    const names = Array.from({ length: APP_LIMITS.names }, (_, i) => 'n' + i);
    expect(translate(addRefusal('name', 'plus', names)!, 'en', { count: APP_LIMITS.names })).toContain('At most 10 names per application');
    expect(translate(addRefusal('name', 'x'.repeat(APP_LIMITS.name + 1), [])!, 'es', { max: APP_LIMITS.name })).toContain('100 caracteres');
  });

  it('signale une phrase calculée qui masque le début d’une commande (fr, en, es)', () => {
    const key = 'Attention : « {phrase} » commence comme la commande « {name} » ; dite avec un complément, c’est cette application qui s’ouvre.';
    const vars = { phrase: 'nouveau mail réunion', name: 'Nouveau mail' };
    expect(translate(key, 'fr', vars)).toContain('« nouveau mail réunion » commence comme la commande « Nouveau mail »');
    expect(translate(key, 'en', vars)).toContain('“nouveau mail réunion” starts like the command “Nouveau mail”');
    expect(translate(key, 'es', vars)).toContain('«nouveau mail réunion» empieza como el comando «Nouveau mail»');
  });
});
