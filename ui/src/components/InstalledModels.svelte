<script lang="ts">
  import { onMount } from 'svelte';
  import { api, type ExtraModel, type InstalledModel, type ModelsState } from '../lib/api';
  import { confirmBox, notice } from '../lib/dialog.svelte';
  import Card from './Card.svelte';
  import { taille } from '../lib/display.svelte';
  import { t, tx } from '../lib/i18n.svelte';
  import { status } from '../lib/status.svelte';

  let folder = $state('');
  let models = $state<InstalledModel[]>([]);
  /** Les modèles du dossier choisi : lus sur place, jamais de bouton « Supprimer » (le serveur refuse aussi). */
  let extra = $state<ExtraModel[]>([]);

  const kinds = { llama: tx('mise au propre'), whisper: tx('transcription'), partial: tx('téléchargement interrompu') } as const;

  async function load() {
    const out = await api<ModelsState>('models');
    folder = out.folder;
    models = out.models;
    extra = out.extra?.models ?? [];
  }

  async function remove(m: InstalledModel) {
    const warn = m.used ? '\n\n' + t('C’est le modèle utilisé en ce moment : il faudra en choisir un autre ({page:engines}) ou en installer un.') : '';
    if (!(await confirmBox(`${t('Supprimer {name} ({size}) ?', { name: m.name, size: taille(m.size) })}\n${m.path}${warn}`, { confirm: t('Supprimer'), danger: true }))) return;
    const out = await api('models/delete', { path: m.path, name: m.name });
    if (!out.ok) await notice(out.error);
    await load();
    await status.refresh();
  }

  onMount(() => {
    void load();
    const timer = setInterval(() => void load(), 3000);
    return () => clearInterval(timer);
  });
</script>

<Card id="modeles-installes" title={t('Modèles installés')} help="engines">
  {#if models.length || extra.length}
    <table>
      <tbody>
        {#each models as m (m.path)}
          <tr>
            <td>{m.name}{#if m.used} <span class="tag">{t('utilisé')}</span>{/if}</td>
            <td class="muted">{t(kinds[m.kind])}</td>
            <td class="muted">{taille(m.size)}</td>
            <td><button onclick={() => remove(m)}>{t('Supprimer')}</button></td>
          </tr>
        {/each}
        {#each extra as m (m.path)}
          <tr>
            <td title={m.path}>{m.name}{#if m.used} <span class="tag">{t('utilisé')}</span>{/if}</td>
            <td class="muted">{t(kinds[m.kind])}</td>
            <td class="muted">{taille(m.size)}</td>
            <td class="muted">{t('dans le dossier choisi (lecture seule)')}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="muted">{t('Aucun modèle dans le dossier de Scriibe pour l’instant.')}</p>
  {/if}
  <p class="muted">{t('Dossier de Scriibe : {folder}. Les modèles du dossier choisi ({carte:install-dossier-des-modeles}) sont lus sur place : Scriibe ne les supprime jamais.', { folder })}</p>
</Card>
