import { describe, expect, it } from 'vitest';
import { nameTaker, type VoiceApp } from '../components/commands/shared';

const app = (id: string, name: string, names?: string[]): VoiceApp => ({ id, name, appId: id, phrases: [], names });

describe('nom déjà pris par une application de la liste', () => {
  const apps = [app('appli.1', 'Safari'), app('appli.2', 'Word', ['le traitement de texte'])];

  it('trouve le nom par défaut ou un nom ajouté, sans tenir compte des majuscules', () => {
    expect(nameTaker(apps, 'safari')?.id).toBe('appli.1');
    expect(nameTaker(apps, 'Le traitement  de texte')?.id).toBe('appli.2');
  });
  it('ne compte ni un nom remplacé ni l’application elle-même', () => {
    expect(nameTaker(apps, 'Word')).toBeUndefined();
    expect(nameTaker(apps, 'Safari', 'appli.1')).toBeUndefined();
  });
});
