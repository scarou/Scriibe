<script lang="ts">
  import HelpInline from './HelpInline.svelte';
  import type { Inline } from '../lib/aide';
  import { nav } from '../lib/nav.svelte';
  import { t } from '../lib/i18n.svelte';

  /** Le texte d'une rubrique de l'Aide en nœuds (gras, italique, code, boutons vers un onglet) : tout est affiché comme texte, jamais comme HTML. */
  let { nodes }: { nodes: Inline[] } = $props();
</script>

{#each nodes as node, n (n)}
  {#if node.t === 'text'}{node.text}
  {:else if node.t === 'b'}<b><HelpInline nodes={node.c} /></b>
  {:else if node.t === 'i'}<i><HelpInline nodes={node.c} /></i>
  {:else if node.t === 'code'}<code>{node.text}</code>
  {:else if node.t === 'br'}<br />
  {:else if node.t === 'go'}<button class="go" onclick={() => nav.go(node.tab, node.anchor)} title={t('Ouvrir : {label}', { label: node.label })}>→ {node.label}</button>
  {:else if node.t === 'assistant'}<button class="go" onclick={() => nav.openAssistant()} title={t('Ouvrir : {label}', { label: node.label })}>→ {node.label}</button>
  {/if}
{/each}

<style>
  .go { font-size: 0.9rem; }
</style>
