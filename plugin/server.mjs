import { McpServer } from '@modelcontextprotocol/sdk/server/mcp.js';
import { StdioServerTransport } from '@modelcontextprotocol/sdk/server/stdio.js';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { z } from 'zod';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const APP_URI = 'ui://thinking-orbs/app.html';
const APP_HTML_PATH = path.join(__dirname, 'dist', 'app.html');
const STATE_DIR = path.join(__dirname, '.state');
const STATE_FILE_PATH = path.join(STATE_DIR, 'state.json');
const STALE_THRESHOLD_MS = 180_000;

const VALID_STATES = [
  'working',
  'searching',
  'solving',
  'listening',
  'connecting',
  'weaving',
  'composing',
  'breathing',
  'shaping',
];

function defaultState() {
  const now = Date.now();
  return {
    version: 1,
    mode: 'live',
    state: 'breathing',
    isError: false,
    label: 'Aguardando atividade do agente',
    detail: '',
    event: null,
    toolName: null,
    modelName: null,
    conversationId: null,
    updatedAt: now,
    history: [],
    hasLiveEvents: false,
    ageMs: 0,
    stale: false,
  };
}

function readOrbState() {
  try {
    if (!fs.existsSync(STATE_FILE_PATH)) {
      return defaultState();
    }
    const raw = fs.readFileSync(STATE_FILE_PATH, 'utf8');
    const data = JSON.parse(raw);
    const state = VALID_STATES.includes(data?.state) ? data.state : 'breathing';
    const updatedAt = Number(data?.updatedAt || Date.now());
    const ageMs = Math.max(0, Date.now() - updatedAt);
    const hasLiveEvents = Boolean(data?.event);
    const stale = state !== 'breathing' && ageMs > STALE_THRESHOLD_MS;

    return {
      version: 1,
      mode: 'live',
      state,
      isError: Boolean(data?.isError),
      label: typeof data?.label === 'string' && data.label ? data.label : 'Aguardando atividade do agente',
      detail: typeof data?.detail === 'string' ? data.detail : '',
      event: typeof data?.event === 'string' ? data.event : null,
      toolName: typeof data?.toolName === 'string' ? data.toolName : null,
      modelName: typeof data?.modelName === 'string' ? data.modelName : null,
      conversationId: typeof data?.conversationId === 'string' ? data.conversationId : null,
      updatedAt,
      history: Array.isArray(data?.history) ? data.history.slice(0, 25) : [],
      hasLiveEvents,
      ageMs,
      stale,
    };
  } catch {
    return defaultState();
  }
}

function resetOrbState() {
  fs.mkdirSync(STATE_DIR, { recursive: true });
  const now = Date.now();
  const clean = {
    version: 1,
    mode: 'live',
    state: 'breathing',
    isError: false,
    label: 'Aguardando atividade do agente',
    detail: '',
    event: null,
    toolName: null,
    modelName: null,
    conversationId: null,
    updatedAt: now,
    history: [],
  };
  const serialized = JSON.stringify(clean);
  const tmpFile = path.join(STATE_DIR, `reset.${process.pid}.${now}.tmp`);
  try {
    fs.writeFileSync(tmpFile, serialized, 'utf8');
    try {
      fs.renameSync(tmpFile, STATE_FILE_PATH);
    } catch {
      fs.writeFileSync(STATE_FILE_PATH, serialized, 'utf8');
    }
  } finally {
    try {
      if (fs.existsSync(tmpFile)) {
        fs.unlinkSync(tmpFile);
      }
    } catch {
      // ignore cleanup failure
    }
  }
  return readOrbState();
}

const server = new McpServer(
  {
    name: 'thinking-orbs',
    version: '1.0.0',
  },
  {
    capabilities: {
      resources: {},
      tools: {},
    },
  }
);

server.registerResource(
  'Thinking Orbs UI',
  APP_URI,
  {
    title: 'Thinking Orbs UI',
    description: 'Painel interativo das Thinking Orbs sincronizado em tempo real com os hooks do Antigravity.',
    mimeType: 'text/html;profile=mcp-app',
    _meta: {
      ui: {
        prefersBorder: false,
      },
    },
  },
  async () => {
    const htmlPath = process.env.THINKING_ORBS_HTML || APP_HTML_PATH;
    const html = fs.readFileSync(htmlPath, 'utf8');
    return {
      contents: [
        {
          uri: APP_URI,
          mimeType: 'text/html;profile=mcp-app',
          text: html,
        },
      ],
    };
  }
);

server.registerTool(
  'open_thinking_orbs',
  {
    title: 'Abrir Thinking Orbs',
    description: 'Abre o painel Thinking Orbs sincronizado ao vivo com os hooks do agente (ou em modo de prévia de um estado específico).',
    inputSchema: {
      state: z
        .enum(VALID_STATES)
        .optional()
        .describe('Opcional: abre diretamente em modo de prévia no estado informado.'),
    },
    _meta: {
      ui: {
        resourceUri: APP_URI,
      },
      'com.google.antigravity/ui': {
        entrypoints: [
          {
            type: 'aux_pane',
            title: 'Thinking Orbs',
          },
          {
            type: 'global',
            title: 'Thinking Orbs',
          },
        ],
      },
    },
  },
  async (args = {}) => {
    const snapshot = readOrbState();
    const initialPreviewState = args?.state && VALID_STATES.includes(args.state) ? args.state : null;
    const summaryText = initialPreviewState
      ? `Thinking Orbs aberto em modo de prévia no estado "${initialPreviewState}".`
      : `Thinking Orbs aberto em modo ao vivo (estado atual: ${snapshot.state} — ${snapshot.label}).`;

    return {
      content: [{ type: 'text', text: summaryText }],
      structuredContent: {
        ...snapshot,
        initialPreviewState,
      },
    };
  }
);

server.registerTool(
  'get_orb_state',
  {
    title: 'Obter estado atual da Thinking Orb',
    description: 'Retorna o snapshot mais recente gravado pelos hooks de ciclo de vida do Antigravity.',
    inputSchema: {},
    _meta: {
      ui: {
        visibility: ['app'],
      },
    },
  },
  async () => {
    const snapshot = readOrbState();
    return {
      content: [{ type: 'text', text: `${snapshot.state}: ${snapshot.label}` }],
      structuredContent: snapshot,
    };
  }
);

server.registerTool(
  'clear_orb_history',
  {
    title: 'Limpar histórico das Thinking Orbs',
    description: 'Limpa o histórico de eventos gravado e redefine o estado para ocioso (breathing).',
    inputSchema: {},
    _meta: {
      ui: {
        visibility: ['app'],
      },
    },
  },
  async () => {
    const snapshot = resetOrbState();
    return {
      content: [{ type: 'text', text: 'Histórico das Thinking Orbs limpo.' }],
      structuredContent: snapshot,
    };
  }
);

const transport = new StdioServerTransport();
await server.connect(transport);
