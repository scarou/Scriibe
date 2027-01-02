import type { Status } from './api';
import { tx } from './i18n';

/** Ce que l'assistant de premier lancement demande à l'API : la machine mesurée et les chaînes proposées. */
export interface AssistantChain {
  id: string;
  title: string;
  detail: string;
  timing: string;
  measured: boolean;
  needs: string[];
  needs_key: 'openrouter' | null;
  /** Deepgram ou OpenRouter : refusée tant que « Hors ligne strict » est coché. */
  online: boolean;
}

export interface Assistant {
  done: boolean;
  machine: {
    physical_cores: number;
    logical_cores: number;
    ram_gb: number;
    gpus_known: boolean;
    gpus: { name: string; vram_gb: number | null; integrated: boolean; capable: boolean }[];
    capable_gpu: boolean;
  };
  chains: AssistantChain[];
  recommended: string;
  has_openrouter_key: boolean;
}

/**
 * Les éléments de la page Installation. Les noms sont **ceux des cartes** (`crates/cli/src/web/catalog.rs`, déjà traduits) : « Il reste à
 * faire » doit nommer la ligne que la personne trouvera à télécharger, dans la même langue (mineur 1 de la relecture du 07/12).
 */
export const needLabels: Record<string, string> = {
  'whisper-server': 'whisper-server',
  'whisper-server-mac': tx('whisper-server (Mac)'),
  'whisper-server-linux': tx('whisper-server (Linux)'),
  'whisper-base': tx('Modèle Whisper « base »'),
  'whisper-small-q8': tx('Modèle Whisper « small » (quantifié q8_0) — conseillé sans carte graphique'),
  'whisper-small': tx('Modèle Whisper « small »'),
  'whisper-turbo': tx('Modèle Whisper « large-v3-turbo » (quantifié) — recommandé'),
  'llama-server': tx('llama-server (processeur)'),
  'llama-server-mac': tx('llama-server (Mac, Metal)'),
  'llama-server-linux': tx('llama-server (Linux, processeur)'),
  'llama-vulkan': tx('llama-server (carte graphique Vulkan)'),
  'qwen-1.5b': tx('Modèle de mise au propre « Qwen 2.5 1,5 B »'),
  'qwen-3b': tx('Modèle de mise au propre « Qwen 2.5 3 B »'),
  'gemma-4-e4b': tx('Modèle de mise au propre « Gemma 4 E4B » (français-anglais) — recommandé'),
};

/** Les modèles d'un moteur de transcription d'après `speech_engines` ; sans liste (serveur plus ancien), ceux de Whisper de l'ancien champ. */
function speechModels(s: Status, id: 'whisper' | 'deepgram'): string[] {
  return s.speech_engines?.find((e) => e.id === id)?.models ?? (id === 'whisper' ? s.whisper.models : []);
}

const has = (paths: string[], part: string) => paths.some((p) => p.toLowerCase().includes(part));

/** Est-ce que cet élément est déjà installé ? (Pour llama-server Vulkan, la présence du programme suffit : la version se choisit à la page Installation.) */
export function isInstalled(id: string, s: Status): boolean {
  switch (id) {
    case 'whisper-server':
    case 'whisper-server-mac':
    case 'whisper-server-linux':
      return !!s.whisper.binary;
    case 'whisper-base':
      return has(speechModels(s, 'whisper'), 'ggml-base');
    case 'whisper-small-q8':
      // Le modèle conseillé sans carte graphique : un autre modèle Whisper déjà installé reste celui qu'on utilise, rien n'est proposé en plus.
      return speechModels(s, 'whisper').length > 0;
    case 'whisper-small':
      return has(speechModels(s, 'whisper'), 'ggml-small.bin');
    case 'whisper-turbo':
      return has(speechModels(s, 'whisper'), 'large-v3-turbo');
    case 'llama-server':
    case 'llama-server-mac':
    case 'llama-server-linux':
    case 'llama-vulkan':
      return !!s.llama.binary;
    case 'gemma-4-e4b':
      return has(s.llama.models, 'gemma-4-e4b');
    case 'qwen-1.5b':
      return has(s.llama.models, 'qwen2.5-1.5b');
    case 'qwen-3b':
      return has(s.llama.models, 'qwen2.5-3b');
    default:
      return false;
  }
}

/** Ce qui manque pour une chaîne : éléments à installer et clé à saisir. */
export function missing(chain: AssistantChain, s: Status): { items: string[]; key: boolean } {
  return {
    items: chain.needs.filter((id) => !isInstalled(id, s)),
    key: chain.needs_key !== null && !s.keys[chain.needs_key],
  };
}
