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

/** Les éléments de la page Installation, avec ce qui prouve qu'ils sont là. */
export const needLabels: Record<string, string> = {
  'whisper-server': 'whisper-server',
  'whisper-base': tx('Modèle Whisper « base »'),
  'whisper-small': tx('Modèle Whisper « small »'),
  'whisper-turbo': tx('Modèle Whisper « turbo »'),
  'llama-server': 'llama-server',
  'llama-vulkan': tx('llama-server (Vulkan)'),
  'qwen-0.5b': tx('Modèle Qwen 2.5 0,5 B'),
  'qwen-1.5b': tx('Modèle Qwen 2.5 1,5 B'),
  'qwen-3b': tx('Modèle Qwen 2.5 3 B'),
};

const has = (paths: string[], part: string) => paths.some((p) => p.toLowerCase().includes(part));

/** Est-ce que cet élément est déjà installé ? (Pour llama-server Vulkan, la présence du programme suffit : la version se choisit à la page Installation.) */
export function isInstalled(id: string, s: Status): boolean {
  switch (id) {
    case 'whisper-server':
    case 'whisper-server-linux':
      return !!s.whisper.binary;
    case 'whisper-base':
      return has(s.whisper.models, 'ggml-base');
    case 'whisper-small':
      return has(s.whisper.models, 'ggml-small');
    case 'whisper-turbo':
      return has(s.whisper.models, 'large-v3-turbo');
    case 'llama-server':
    case 'llama-server-linux':
    case 'llama-vulkan':
      return !!s.llama.binary;
    case 'qwen-0.5b':
      return has(s.llama.models, 'qwen2.5-0.5b');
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
