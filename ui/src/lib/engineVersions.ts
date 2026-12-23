import type { DownloadProgress } from './api';
import type { Translate } from './engineVersion';

/** Une version du catalogue d'un moteur, telle que `api/engines/versions` la rend (état lu sur le disque). */
export interface VersionRow {
  version: string;
  label: string;
  default: boolean;
  recommended: boolean;
  /** Version amont installée directement : hors du catalogue, non vérifiée par Scriibe. */
  unverified?: boolean;
  state: 'in-service' | 'damaged' | 'previous' | 'installed' | 'to-download';
  chosen: boolean;
  /** Le bouton de programme dont l'identifiant porte l'installation (`llama-server-mac`) ; vide si ce système n'en a pas. */
  program: string | null;
  variant: string;
  /** La version de Scriibe mise de côté par une mise à jour la garde : elle ne se désinstalle pas. */
  setAside?: boolean;
}

/** Ce que la page peut faire d'une version : installer (à côté), mettre en service, tester ; la version en service n'a que son état. */
export interface RowActions {
  install: boolean;
  putInService: boolean;
  test: boolean;
  /** La version en service est refusée au lancement (modifiée, ou installée avant les marques) : la retélécharger. */
  reinstall: boolean;
}

export function rowActions(row: VersionRow): RowActions {
  const ready = row.state === 'installed' || row.state === 'previous';
  return {
    install: row.state === 'to-download' && !!row.program,
    putInService: ready && !!row.program,
    test: ready,
    reinstall: row.state === 'damaged' && !!row.program,
  };
}

export function stateLabel(row: VersionRow, t: Translate): string {
  if (row.state === 'in-service') return t('en service');
  if (row.state === 'damaged') return t('en service, refusée : à réinstaller');
  if (row.state === 'previous') return t('précédente, gardée');
  if (row.state === 'installed') return t('installée');
  return t('à télécharger');
}

/** Les repères d'une version : par défaut, recommandée, choisie. */
export function marks(row: VersionRow, t: Translate): string[] {
  const out: string[] = [];
  if (row.default) out.push(row.recommended ? t('recommandée') : t('par défaut'));
  if (row.unverified) out.push(t('non vérifiée par Scriibe'));
  if (row.chosen) out.push(t('choisie'));
  return out;
}

/** La version par défaut est-elle autre que celle en service ? Alors « Revenir à la version par défaut » a un sens. */
export function canReturnToDefault(rows: VersionRow[]): boolean {
  const inService = rows.find((r) => r.state === 'in-service');
  return !!inService && !inService.default && rows.some((r) => r.default && !!r.program);
}

/** L'alerte « Ne dicte pas », sur tous les onglets tant que le serveur dit qu'un test de versions (`test`) ou un essai de version (`trial`) tourne ; `null` : pas d'alerte. */
export function engineBusyMessage(kind: 'test' | 'trial' | null | undefined, t: Translate): string | null {
  if (kind === 'test') return t('Ne dicte pas pendant le test, cela l’interrompt.');
  if (kind === 'trial') return t('Ne dicte pas pendant l’essai de la version, cela le perturbe.');
  return null;
}

/** Le bouton « Désinstaller » d'une ligne : seulement pour une version installée ou précédente ; grisé (avec sa raison) si la mise à jour de Scriibe l'a mise de côté. */
export type UninstallState = 'none' | 'allowed' | 'set-aside';

export function uninstallState(row: VersionRow): UninstallState {
  if (row.state !== 'installed' && row.state !== 'previous') return 'none';
  return row.setAside ? 'set-aside' : 'allowed';
}

/** La confirmation : version, place libérée et « suppression définitive » ; pour la précédente, ce qui disparaît avec elle. */
export function uninstallMessage(engine: string, version: string, size: string, previous: boolean, t: Translate): string {
  const lines = [
    t('Désinstaller {engine} {version} ?', { engine, version }),
    t('Place libérée : {size}. Suppression définitive : ni corbeille ni archive, il faudra la retélécharger pour la retrouver.', { size }),
  ];
  if (previous) lines.push(t('C’est la version précédente : « Revenir » et le retour automatique en cas de panne ne seront plus possibles.'));
  return lines.join('\n');
}

/** L'identifiant que l'installation envoie à `downloads/start` : `programme@version` (mise en service) ou `…#a-cote` (installée à côté). */
export function installId(row: VersionRow, beside: boolean): string {
  return `${row.program}@${row.version}${beside ? '#a-cote' : ''}`;
}

/** L'avancement d'une installation de version dans l'état des téléchargements (les deux identifiants possibles). */
export function progressOf(versions: Record<string, DownloadProgress> | undefined, row: VersionRow): DownloadProgress | undefined {
  return versions?.[installId(row, true)] ?? versions?.[installId(row, false)];
}

/** Une version amont (non vérifiée) n'a sa ligne que si elle est sur l'ordinateur, en cours de téléchargement ou en échec : sinon c'est la
 *  trace d'une ancienne demande d'installation. Les versions du catalogue restent toujours proposées. */
export function rowShown(versions: Record<string, DownloadProgress> | undefined, row: VersionRow): boolean {
  if (!row.unverified || row.state !== 'to-download') return true;
  const state = progressOf(versions, row)?.state;
  return state === 'running' || state === 'failed';
}

/** Durée en secondes avec un chiffre après la virgule (« 1,2 s » : la virgule vient du formateur de la page). */
export function seconds(millis: number | null | undefined, fmt: (n: number) => string): string {
  return millis === null || millis === undefined ? '—' : `${fmt(Math.round(millis / 100) / 10)} s`;
}

export function percentOf(share: number | null | undefined): string {
  return share === null || share === undefined ? '—' : `${Math.round(share * 100)} %`;
}

export interface Seen {
  stable: { tag: string; published: string | null; url: string; build: string | null } | null;
  latest: { tag: string; published: string | null; url: string } | null;
  builds_since?: number | null;
  /** La version que « Installer » prendrait ici ; `null` : l'auteur ne publie rien pour cet ordinateur. */
  installable?: { tag: string; version: string } | null;
  /** La version par défaut du catalogue à laquelle `builds_since` se compte. */
  reference?: string;
}

/** La ligne « dernière stable » ou « dernière build » de la veille : étiquette, build liée, date. */
export function releaseLine(kind: 'stable' | 'latest', seen: Seen | undefined, when: (iso: string) => string, t: Translate): string {
  const r = seen?.[kind];
  if (!r) return '—';
  const parts = [r.tag];
  if (kind === 'stable') parts.push(`= ${(r as NonNullable<Seen['stable']>).build ?? '?'}`);
  if (r.published) parts.push(`(${when(r.published)})`);
  if (kind === 'latest' && seen?.builds_since) parts.push('· ' + t('{n} builds depuis {reference}', { n: seen.builds_since, reference: seen.reference ?? '' }));
  return parts.join(' ');
}
