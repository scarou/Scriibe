<script lang="ts">
  // Accueil, écran 2 : bloc « Autorisations » (premier contact § 3.3). Relu toutes les 2 s tant qu'il est à l'écran ; ne demande jamais
  // rien au système (la lecture est sans fenêtre) : seul « Ouvrir le réglage » ouvre un panneau, et seul « Relancer Scriibe » relance.
  import { onDestroy, onMount } from 'svelte';
  import { api } from '../lib/api';
  import { notice } from '../lib/dialog.svelte';
  import { t, tx } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';
  import { allGranted, hasContent, PERMISSIONS_POLL_MS, visibleItems, type PermissionId, type PermissionsView } from '../lib/permissions';

  let view = $state<PermissionsView | null>(null);
  let opened = $state<PermissionId | null>(null);
  let restarting = $state(false);

  let os = $derived(status.os);
  let items = $derived(visibleItems(os, view));

  const labels: Record<PermissionId, { label: string; use: string }> = {
    microphone: { label: tx('Micro'), use: tx('Pour entendre ta voix quand tu maintiens la touche.') },
    'input-monitoring': { label: tx('Surveillance de l’entrée'), use: tx('Pour savoir quand tu maintiens et relâches la touche de dictée, dans n’importe quelle appli.') },
    accessibility: { label: tx('Accessibilité'), use: tx('Pour coller le texte dicté dans l’appli que tu utilises.') },
  };

  async function read() {
    const out = await api<PermissionsView | { ok: false }>('autorisations');
    if (out.ok) view = out;
  }

  async function openPanel(id: PermissionId) {
    const out = await api('autorisations/ouvrir', { id });
    if (!out.ok) return void (await notice(t(out.error)));
    opened = id;
  }

  async function relaunch() {
    restarting = true;
    const out = await api('autorisations/relancer', {});
    if (!out.ok) {
      restarting = false;
      await notice(t(out.error));
    }
  }

  let timer: ReturnType<typeof setInterval> | undefined;
  onMount(() => {
    void read();
    timer = setInterval(() => void read(), PERMISSIONS_POLL_MS);
  });
  onDestroy(() => clearInterval(timer));
</script>

{#if hasContent(os, view)}
  <div class="permissions">
    <h3>{t('Autorisations')}</h3>
    {#if os === 'macos'}
      <p class="muted">{t('macOS demande ton accord pour trois choses. Clique sur « Ouvrir le réglage », puis active Scriibe dans la liste.')}</p>
    {:else if os === 'windows'}
      <p class="alert">{t('Windows bloque le micro pour les applications. Ouvre le réglage et autorise l’accès au microphone, y compris pour les applications de bureau.')}</p>
    {:else if os === 'linux'}
      <p>{t('Sous GNOME, le système va ouvrir lui-même une ou deux fenêtres : l’une pour le raccourci de dictée, l’autre pour le contrôle du clavier. Accepte-les : sans elles, la touche de dictée ne fonctionne pas.')}</p>
    {/if}

    {#each items as i (i.id)}
      <div class="perm">
        <div class="what">
          <b>{t(labels[i.id].label)}</b>
          <span class="muted">{t(labels[i.id].use)}</span>
        </div>
        <div class="state">
          {#if i.state === 'granted'}
            <span class="ok" aria-label={t('Accordée')}>✔ {t('accordée')}</span>
          {:else}
            <button onclick={() => void openPanel(i.id)}>{os === 'windows' ? t('Ouvrir Confidentialité → Microphone') : t('Ouvrir le réglage')}</button>
            {#if opened === i.id}<span class="muted">{t('Une fois activée, ce ✔ s’allume tout seul.')}</span>{/if}
          {/if}
        </div>
      </div>
    {/each}

    {#if os === 'macos' && allGranted(items) && !view?.restart}
      <p class="ok">{t('Les trois autorisations sont accordées.')}</p>
    {/if}
    {#if view?.restart}
      <div class="restart">
        <p>{t('macOS ne prend en compte cette autorisation qu’au démarrage de Scriibe : relance-le.')}</p>
        <button class="primary" onclick={() => void relaunch()} disabled={restarting}>{t('Relancer Scriibe')}</button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .permissions { margin: 16px 0 8px; }
  h3 { margin: 0 0 6px; font-size: 1rem; }
  .perm { display: flex; flex-wrap: wrap; justify-content: space-between; align-items: center; gap: 8px 16px; margin: 8px 0; }
  .what { display: flex; flex-direction: column; min-width: 0; flex: 1 1 220px; }
  .state { display: flex; flex-direction: column; align-items: flex-start; gap: 4px; }
  .ok { color: var(--ok, inherit); font-weight: 600; }
  .alert { color: var(--warn); font-weight: 600; }
  .restart { margin-top: 10px; }
</style>
