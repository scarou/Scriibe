<script lang="ts">
  import { onMount } from 'svelte';
  import { api } from '../lib/api';
  import { notice } from '../lib/dialog.svelte';
  import Card from './Card.svelte';
  import { t } from '../lib/i18n.svelte';

  interface Coverage { translated: number; total: number; percent: number }
  interface Shipped { code: string; name: string; nameFr: string; coverage: Coverage | null }
  interface Added {
    code: string;
    kind: 'new' | 'completes';
    name: string | null;
    accepted: boolean;
    coverage: Coverage | null;
    ok: string[];
    missing: string[];
    blocking: string[];
  }

  /** Les packs de langue : livrés, ajoutés (acceptés ou écartés avec la raison), dossier où les poser. Lu une fois : les packs se lisent au lancement. */
  let info = $state<{ folder: string | null; shipped: Shipped[]; added: Added[] } | null>(null);

  onMount(async () => {
    try {
      info = await api('langues/etat');
    } catch {
      info = null;
    }
  });

  async function openFolder() {
    const out = await api('langues/dossier', {});
    if (!out?.ok) await notice(out?.error ?? t('Impossible d’ouvrir le dossier des langues.'));
  }

  const verdict = (a: Added) => (!a.accepted ? t('écartée') : a.kind === 'completes' ? t('complète un pack livré') : t('acceptée'));
</script>

<Card id="packs-langues" title={t('Langues')} intro={t('Les langues livrées avec Scriibe et celles que tu ajoutes toi-même : un dossier par langue, posé dans le dossier des langues, sans rien recompiler. Relance Scriibe après avoir ajouté ou modifié un dossier. Une langue ajoutée ne remplace jamais le français, l’anglais ni l’espagnol.')}>
  {#if info}
    <h4>{t('Livrées avec Scriibe')}</h4>
    <ul class="packs">
      {#each info.shipped as p (p.code)}
        <li>
          <b>{p.name}</b> <span class="muted">({p.code})</span>
          <span class="muted"> — {p.coverage ? t('interface traduite à {percent} %', { percent: p.coverage.percent }) : t('langue source')}</span>
        </li>
      {/each}
    </ul>
    <h4>{t('Ajoutées par toi')}</h4>
    {#if info.added.length}
      <ul class="packs">
        {#each info.added as a (a.code)}
          <li>
            <b>{a.name ?? a.code}</b> <span class="muted">({a.code})</span>
            <span class={a.accepted ? 'ok' : 'bad'}> — {verdict(a)}</span>
            {#if a.coverage}<span class="muted"> · {t('interface traduite à {percent} %', { percent: a.coverage.percent })}</span>{/if}
            {#if a.blocking.length}
              <ul class="reasons bad">
                {#each a.blocking as why (why)}<li>{why}</li>{/each}
              </ul>
            {/if}
            {#if a.missing.length || a.ok.length}
              <details>
                <summary class="muted">{t('Détail')}</summary>
                {#if a.missing.length}
                  <p class="muted"><b>{t('Ce qui manque')}</b></p>
                  <ul class="reasons warn">{#each a.missing as why (why)}<li>{why}</li>{/each}</ul>
                {/if}
                {#if a.ok.length}
                  <p class="muted"><b>{t('Ce qui va')}</b></p>
                  <ul class="reasons ok">{#each a.ok as why (why)}<li>{why}</li>{/each}</ul>
                {/if}
              </details>
            {/if}
          </li>
        {/each}
      </ul>
    {:else}
      <p class="muted">{t('Aucune langue ajoutée.')}</p>
    {/if}
    <div class="row">
      <button onclick={openFolder}>{t('Ouvrir le dossier des langues')}</button>
    </div>
    {#if info.folder}<p class="muted">{t('Dossier : {folder}', { folder: info.folder })}</p>{/if}
  {:else}
    <p class="muted">{t('Les langues ne sont pas lisibles pour l’instant.')}</p>
  {/if}
</Card>

<style>
  h4 { margin: .8rem 0 .3rem; font-size: .95rem; }
  ul.packs, ul.reasons { list-style: none; padding: 0; margin: 0; }
  ul.packs > li { margin: .25rem 0; }
  ul.reasons { padding-left: 1rem; font-size: .88rem; }
  ul.reasons > li { margin: .15rem 0; }
  .row { margin: .6rem 0 .2rem; }
</style>
