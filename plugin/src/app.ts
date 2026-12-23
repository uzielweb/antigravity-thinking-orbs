import {
  App,
  applyDocumentTheme,
  applyHostStyleVariables,
} from '@modelcontextprotocol/ext-apps';
import {
  MODE_FRAMES,
  resolvePreset,
  paintFrame,
  type OrbState,
  type OrbSize,
} from 'thinking-orbs/engine';

interface HistoryEntry {
  ts: number;
  event: string | null;
  toolName: string | null;
  state: OrbState;
  label: string;
  detail: string;
  isError: boolean;
}

interface OrbSnapshot {
  version?: number;
  mode?: string;
  state: OrbState;
  isError: boolean;
  label: string;
  detail: string;
  event: string | null;
  toolName: string | null;
  modelName: string | null;
  conversationId: string | null;
  updatedAt: number;
  history: HistoryEntry[];
  hasLiveEvents: boolean;
  ageMs?: number;
  stale?: boolean;
  initialPreviewState?: OrbState | null;
}

interface StateMeta {
  state: OrbState;
  title: string;
  ptLabel: string;
  desc: string;
}

const STATES: StateMeta[] = [
  {
    state: 'working',
    title: 'Working',
    ptLabel: 'Executando',
    desc: 'Órbitas inclinadas — comandos e tarefas',
  },
  {
    state: 'searching',
    title: 'Searching',
    ptLabel: 'Pesquisando',
    desc: 'Meridiano de varredura — busca na web e código',
  },
  {
    state: 'solving',
    title: 'Solving',
    ptLabel: 'Analisando',
    desc: 'Faixas se resolvendo — planejamento e diagnóstico',
  },
  {
    state: 'listening',
    title: 'Listening',
    ptLabel: 'Inspecionando',
    desc: 'Onda pelos anéis — leitura de arquivos e contexto',
  },
  {
    state: 'connecting',
    title: 'Connecting',
    ptLabel: 'Conectando',
    desc: 'Constelação — subagentes, MCP e fluxos',
  },
  {
    state: 'weaving',
    title: 'Weaving',
    ptLabel: 'Sintetizando',
    desc: 'Três fios entrelaçados — raciocínio entre passos',
  },
  {
    state: 'composing',
    title: 'Composing',
    ptLabel: 'Escrevendo',
    desc: 'Faixa ondulante — edição de código e resposta',
  },
  {
    state: 'breathing',
    title: 'Breathing',
    ptLabel: 'Pronto',
    desc: 'Anel suave — ocioso aguardando instrução',
  },
  {
    state: 'shaping',
    title: 'Shaping',
    ptLabel: 'Estruturando',
    desc: 'Círculo → triângulo → quadrado — planos e UI',
  },
];

const STATE_MAP = new Map<OrbState, StateMeta>(STATES.map((s) => [s.state, s]));
const ERROR_TINT = { r: 239, g: 68, b: 68 };
const POLL_INTERVAL_MS = 400;
const STALE_MS = 180_000;

let isDark =
  typeof window !== 'undefined' &&
  typeof window.matchMedia === 'function' &&
  window.matchMedia('(prefers-color-scheme: dark)').matches;

const reducedMotionMq =
  typeof window !== 'undefined' && typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-reduced-motion: reduce)')
    : null;
let reducedMotion = Boolean(reducedMotionMq?.matches);

// App state
let viewMode: 'live' | 'preview' = 'live';
let previewState: OrbState = 'searching';
let sizePreset: OrbSize = 64;
let speedMult = 1;
let connected = false;
let canCallServerTools = true;
let isPolling = false;
let pollTimer: number | null = null;
let rafId = 0;
let lastRenderedHistoryKey = '';

let snapshot: OrbSnapshot = {
  state: 'breathing',
  isError: false,
  label: 'Aguardando atividade do agente',
  detail: '',
  event: null,
  toolName: null,
  modelName: null,
  conversationId: null,
  updatedAt: Date.now(),
  history: [],
  hasLiveEvents: false,
  stale: false,
};

function isValidState(value: unknown): value is OrbState {
  return typeof value === 'string' && STATE_MAP.has(value as OrbState);
}

function escapeHtml(text: string): string {
  return text
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;');
}

function formatRelativeTime(ts: number): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - ts) / 1000));
  if (diffSec < 2) return 'agora';
  if (diffSec < 60) return `há ${diffSec}s`;
  const diffMin = Math.floor(diffSec / 60);
  if (diffMin < 60) return `há ${diffMin}min`;
  const diffHr = Math.floor(diffMin / 60);
  return `há ${diffHr}h`;
}

function formatShortTime(ts: number): string {
  try {
    return new Date(ts).toLocaleTimeString('pt-BR', {
      hour: '2-digit',
      minute: '2-digit',
      second: '2-digit',
    });
  } catch {
    return '';
  }
}

// Build DOM
const root = document.getElementById('app')!;
root.innerHTML = `
  <header class="topbar">
    <div class="brand">
      <span class="live-dot" id="live-dot" aria-hidden="true"></span>
      <span class="brand-title">Thinking Orbs</span>
    </div>
    <div class="segmented" role="group" aria-label="Modo de exibição">
      <button type="button" id="btn-live" class="seg-btn active" aria-pressed="true">Ao vivo</button>
      <button type="button" id="btn-preview" class="seg-btn" aria-pressed="false">Prévia</button>
    </div>
  </header>

  <main class="content">
    <section class="stage" aria-live="polite">
      <div class="orb-frame" id="orb-frame">
        <canvas id="hero-canvas" role="img" aria-label="Indicador Thinking Orb"></canvas>
      </div>
      <div class="status-meta">
        <div class="status-label-row">
          <span class="status-label" id="status-label">Pronto</span>
          <span class="state-chip" id="state-chip">breathing</span>
        </div>
        <div class="status-sub" id="status-sub">Aguardando atividade do agente</div>
        <div class="detail-row" id="detail-row" hidden>
          <span class="tool-badge" id="tool-badge" hidden></span>
          <span class="detail-text" id="detail-text"></span>
        </div>
        <div class="error-banner" id="error-banner" hidden></div>
        <div class="stale-hint" id="stale-hint" hidden>Sem novos eventos há mais de 3 min — o agente pode estar ocioso.</div>
      </div>

      <div class="controls">
        <div class="control-group">
          <span class="control-label">Tamanho</span>
          <div class="pill-group" role="group" aria-label="Tamanho da orb">
            <button type="button" class="pill-btn active" data-size="64" aria-pressed="true">64px Avatar</button>
            <button type="button" class="pill-btn" data-size="20" aria-pressed="false">20px Inline</button>
          </div>
        </div>
        <div class="control-group">
          <span class="control-label">Velocidade</span>
          <div class="pill-group" role="group" aria-label="Velocidade da animação">
            <button type="button" class="pill-btn" data-speed="0.75" aria-pressed="false">0.75x</button>
            <button type="button" class="pill-btn active" data-speed="1" aria-pressed="true">1x</button>
            <button type="button" class="pill-btn" data-speed="1.5" aria-pressed="false">1.5x</button>
          </div>
        </div>
      </div>
    </section>

    <section class="panel">
      <div class="panel-header">
        <h2>Estados (9)</h2>
        <span class="panel-hint" id="gallery-hint">Clique para pré-visualizar</span>
      </div>
      <div class="gallery-grid" id="gallery-grid"></div>
    </section>

    <section class="panel">
      <div class="panel-header">
        <h2>Atividade recente</h2>
        <button type="button" class="ghost-btn" id="btn-clear">Limpar</button>
      </div>
      <ul class="history-list" id="history-list">
        <li class="history-empty">Nenhum evento capturado ainda.</li>
      </ul>
    </section>
  </main>
`;

const liveDotEl = document.getElementById('live-dot')!;
const btnLive = document.getElementById('btn-live') as HTMLButtonElement;
const btnPreview = document.getElementById('btn-preview') as HTMLButtonElement;
const heroCanvas = document.getElementById('hero-canvas') as HTMLCanvasElement;
const orbFrameEl = document.getElementById('orb-frame')!;
const statusLabelEl = document.getElementById('status-label')!;
const stateChipEl = document.getElementById('state-chip')!;
const statusSubEl = document.getElementById('status-sub')!;
const detailRowEl = document.getElementById('detail-row')!;
const toolBadgeEl = document.getElementById('tool-badge')!;
const detailTextEl = document.getElementById('detail-text')!;
const errorBannerEl = document.getElementById('error-banner')!;
const staleHintEl = document.getElementById('stale-hint')!;
const galleryGridEl = document.getElementById('gallery-grid')!;
const historyListEl = document.getElementById('history-list')!;
const btnClear = document.getElementById('btn-clear') as HTMLButtonElement;
const galleryHintEl = document.getElementById('gallery-hint')!;

const sizeButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-size]'));
const speedButtons = Array.from(document.querySelectorAll<HTMLButtonElement>('[data-speed]'));

interface MiniRenderer {
  state: OrbState;
  canvas: HTMLCanvasElement;
  ctx: CanvasRenderingContext2D | null;
  card: HTMLButtonElement;
  preset: ReturnType<typeof resolvePreset>;
}

const miniRenderers: MiniRenderer[] = [];

for (const meta of STATES) {
  const card = document.createElement('button');
  card.type = 'button';
  card.className = 'state-card';
  card.dataset.state = meta.state;
  card.title = `${meta.title} — ${meta.desc}`;

  const canvas = document.createElement('canvas');
  canvas.className = 'mini-canvas';
  canvas.setAttribute('aria-hidden', 'true');

  const textWrap = document.createElement('div');
  textWrap.className = 'state-card-text';

  const nameRow = document.createElement('div');
  nameRow.className = 'state-card-name';
  nameRow.textContent = meta.ptLabel;

  const keyRow = document.createElement('div');
  keyRow.className = 'state-card-key';
  keyRow.textContent = meta.state;

  textWrap.appendChild(nameRow);
  textWrap.appendChild(keyRow);
  card.appendChild(canvas);
  card.appendChild(textWrap);

  card.addEventListener('click', () => {
    viewMode = 'preview';
    previewState = meta.state;
    updateUI();
    renderOnce();
  });

  galleryGridEl.appendChild(card);

  miniRenderers.push({
    state: meta.state,
    canvas,
    ctx: canvas.getContext('2d'),
    card,
    preset: resolvePreset(meta.state, 20),
  });
}

function getDpr(): number {
  return Math.min(2, (typeof window !== 'undefined' && window.devicePixelRatio) || 1);
}

function syncCanvasDimensions() {
  const dpr = getDpr();
  const displaySize = sizePreset === 64 ? 128 : 40;
  heroCanvas.width = Math.round(displaySize * dpr);
  heroCanvas.height = Math.round(displaySize * dpr);
  heroCanvas.style.width = `${displaySize}px`;
  heroCanvas.style.height = `${displaySize}px`;
  orbFrameEl.classList.toggle('compact', sizePreset === 20);

  for (const mini of miniRenderers) {
    const s = 20;
    mini.canvas.width = Math.round(s * dpr);
    mini.canvas.height = Math.round(s * dpr);
    mini.canvas.style.width = `${s}px`;
    mini.canvas.style.height = `${s}px`;
  }
}

function activeState(): OrbState {
  return viewMode === 'preview' ? previewState : snapshot.state;
}

function renderFrameAt(nowSec: number) {
  const dpr = getDpr();
  const curState = activeState();
  const displaySize = sizePreset === 64 ? 128 : 40;
  const logicalSize = sizePreset;
  const scaleFactor = displaySize / logicalSize;

  const heroCtx = heroCanvas.getContext('2d');
  if (heroCtx) {
    const preset = resolvePreset(curState, logicalSize);
    const frameFn = MODE_FRAMES[preset.mode];
    const t = reducedMotion ? 0.6 : nowSec * preset.speed * speedMult;
    const tint = viewMode === 'live' && snapshot.isError ? ERROR_TINT : undefined;

    heroCtx.setTransform(dpr * scaleFactor, 0, 0, dpr * scaleFactor, 0, 0);
    heroCtx.clearRect(0, 0, logicalSize, logicalSize);
    paintFrame(heroCtx, frameFn(logicalSize, t, preset.opts), isDark, tint);
  }

  for (const mini of miniRenderers) {
    if (!mini.ctx) continue;
    const frameFn = MODE_FRAMES[mini.preset.mode];
    const t = reducedMotion ? 0.6 : nowSec * mini.preset.speed * speedMult;
    const isActiveMini = mini.state === curState;
    const tint =
      isActiveMini && viewMode === 'live' && snapshot.isError ? ERROR_TINT : undefined;

    mini.ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    mini.ctx.clearRect(0, 0, 20, 20);
    paintFrame(mini.ctx, frameFn(20, t, mini.preset.opts), isDark, tint);
  }
}

function renderOnce() {
  renderFrameAt(performance.now() / 1000);
}

function updateUI() {
  const curState = activeState();
  const meta = STATE_MAP.get(curState) ?? STATES[7];
  const isErrorLive = viewMode === 'live' && snapshot.isError;
  const isStale =
    viewMode === 'live' &&
    snapshot.hasLiveEvents &&
    snapshot.state !== 'breathing' &&
    (Boolean(snapshot.stale) || Date.now() - snapshot.updatedAt > STALE_MS);

  // Mode buttons
  btnLive.classList.toggle('active', viewMode === 'live');
  btnLive.setAttribute('aria-pressed', String(viewMode === 'live'));
  btnPreview.classList.toggle('active', viewMode === 'preview');
  btnPreview.setAttribute('aria-pressed', String(viewMode === 'preview'));

  // Live indicator dot
  liveDotEl.classList.toggle('live', viewMode === 'live' && snapshot.hasLiveEvents && !isErrorLive);
  liveDotEl.classList.toggle('error', isErrorLive);
  liveDotEl.classList.toggle('preview', viewMode === 'preview');

  // Size & speed buttons
  for (const btn of sizeButtons) {
    const active = Number(btn.dataset.size) === sizePreset;
    btn.classList.toggle('active', active);
    btn.setAttribute('aria-pressed', String(active));
  }
  for (const btn of speedButtons) {
    const active = Number(btn.dataset.speed) === speedMult;
    btn.classList.toggle('active', active);
    btn.setAttribute('aria-pressed', String(active));
  }

  // Hero text readout
  heroCanvas.setAttribute('aria-label', `Thinking Orb: ${meta.ptLabel} (${curState})`);
  stateChipEl.textContent = curState;
  stateChipEl.classList.toggle('error', isErrorLive);

  if (viewMode === 'preview') {
    statusLabelEl.textContent = `${meta.ptLabel} · Prévia`;
    statusSubEl.textContent = meta.desc;
    detailRowEl.hidden = true;
    errorBannerEl.hidden = true;
    staleHintEl.hidden = true;
    galleryHintEl.textContent = 'Modo prévia ativo';
  } else {
    statusLabelEl.textContent = snapshot.hasLiveEvents ? snapshot.label : meta.ptLabel;
    statusSubEl.textContent = snapshot.hasLiveEvents
      ? `${meta.title} · atualizado ${formatRelativeTime(snapshot.updatedAt)}`
      : 'Aguardando atividade dos hooks do Antigravity';
    galleryHintEl.textContent = 'Clique para pré-visualizar';

    const showTool = Boolean(snapshot.toolName);
    const showDetail = Boolean(snapshot.detail) && !isErrorLive;
    if (showTool || showDetail) {
      detailRowEl.hidden = false;
      toolBadgeEl.hidden = !showTool;
      toolBadgeEl.textContent = snapshot.toolName ?? '';
      detailTextEl.textContent = showDetail ? snapshot.detail : '';
    } else {
      detailRowEl.hidden = true;
    }

    if (isErrorLive) {
      errorBannerEl.hidden = false;
      errorBannerEl.textContent = snapshot.detail || 'Erro detectado na última execução.';
    } else {
      errorBannerEl.hidden = true;
    }

    staleHintEl.hidden = !isStale;
  }

  // Highlight active gallery card
  for (const mini of miniRenderers) {
    mini.card.classList.toggle('active', mini.state === curState);
    mini.card.classList.toggle('error', mini.state === curState && isErrorLive);
  }

  // Update history timeline only when changed
  const history = Array.isArray(snapshot.history) ? snapshot.history.slice(0, 10) : [];
  const historyKey = history
    .map((h) => `${h.ts}:${h.state}:${h.toolName ?? ''}:${h.isError ? 1 : 0}`)
    .join('|');

  btnClear.disabled = !canCallServerTools || history.length === 0;

  if (historyKey !== lastRenderedHistoryKey) {
    lastRenderedHistoryKey = historyKey;
    if (history.length === 0) {
      historyListEl.innerHTML = '<li class="history-empty">Nenhum evento capturado ainda.</li>';
    } else {
      historyListEl.innerHTML = history
        .map((entry) => {
          const detailPart = entry.detail
            ? `<span class="history-detail">${escapeHtml(entry.detail)}</span>`
            : '';
          const toolPart = entry.toolName
            ? `<span class="history-tool">${escapeHtml(entry.toolName)}</span>`
            : '';
          return `
            <li class="history-item ${entry.isError ? 'is-error' : ''}">
              <span class="history-time">${escapeHtml(formatShortTime(entry.ts))}</span>
              <span class="history-state">${escapeHtml(entry.state)}</span>
              <div class="history-main">
                <span class="history-label">${escapeHtml(entry.label)}</span>
                ${toolPart}${detailPart}
              </div>
            </li>
          `;
        })
        .join('');
    }
  }
}

function applySnapshot(next: Partial<OrbSnapshot> | undefined | null) {
  if (!next || typeof next !== 'object') return;
  snapshot = {
    version: next.version ?? 1,
    mode: next.mode ?? 'live',
    state: isValidState(next.state) ? next.state : 'breathing',
    isError: Boolean(next.isError),
    label: typeof next.label === 'string' && next.label ? next.label : 'Aguardando atividade do agente',
    detail: typeof next.detail === 'string' ? next.detail : '',
    event: typeof next.event === 'string' ? next.event : null,
    toolName: typeof next.toolName === 'string' ? next.toolName : null,
    modelName: typeof next.modelName === 'string' ? next.modelName : null,
    conversationId: typeof next.conversationId === 'string' ? next.conversationId : null,
    updatedAt: Number(next.updatedAt || Date.now()),
    history: Array.isArray(next.history) ? next.history : [],
    hasLiveEvents: Boolean(next.hasLiveEvents ?? next.event),
    ageMs: typeof next.ageMs === 'number' ? next.ageMs : undefined,
    stale: Boolean(next.stale),
    initialPreviewState: isValidState(next.initialPreviewState) ? next.initialPreviewState : null,
  };
  updateUI();
}

// Animation loop
function startLoop() {
  if (rafId || reducedMotion || document.visibilityState === 'hidden') return;
  const tick = () => {
    if (document.visibilityState === 'hidden' || reducedMotion) {
      rafId = 0;
      return;
    }
    renderFrameAt(performance.now() / 1000);
    rafId = requestAnimationFrame(tick);
  };
  rafId = requestAnimationFrame(tick);
}

function stopLoop() {
  if (rafId) {
    cancelAnimationFrame(rafId);
    rafId = 0;
  }
}

// Sequential polling (no overlapping in-flight calls)
function schedulePoll() {
  if (pollTimer !== null) {
    window.clearTimeout(pollTimer);
    pollTimer = null;
  }
  if (!connected || !canCallServerTools || viewMode !== 'live' || document.visibilityState === 'hidden') {
    return;
  }
  pollTimer = window.setTimeout(async () => {
    pollTimer = null;
    if (isPolling || viewMode !== 'live' || document.visibilityState === 'hidden') {
      schedulePoll();
      return;
    }
    isPolling = true;
    try {
      const res = await app.callServerTool({
        name: 'get_orb_state',
        arguments: {},
      });
      if (res?.structuredContent) {
        applySnapshot(res.structuredContent as unknown as OrbSnapshot);
      }
    } catch {
      // Silently ignore transient abort/disconnect errors during live polling
    } finally {
      isPolling = false;
      schedulePoll();
    }
  }, POLL_INTERVAL_MS);
}

// Wire controls
btnLive.addEventListener('click', () => {
  viewMode = 'live';
  updateUI();
  renderOnce();
  schedulePoll();
});

btnPreview.addEventListener('click', () => {
  viewMode = 'preview';
  if (!isValidState(previewState)) {
    previewState = snapshot.state;
  }
  updateUI();
  renderOnce();
  if (pollTimer !== null) {
    window.clearTimeout(pollTimer);
    pollTimer = null;
  }
});

for (const btn of sizeButtons) {
  btn.addEventListener('click', () => {
    const nextSize = Number(btn.dataset.size) === 20 ? 20 : 64;
    sizePreset = nextSize;
    syncCanvasDimensions();
    updateUI();
    renderOnce();
  });
}

for (const btn of speedButtons) {
  btn.addEventListener('click', () => {
    const val = Number(btn.dataset.speed);
    if (val === 0.75 || val === 1 || val === 1.5) {
      speedMult = val;
      updateUI();
    }
  });
}

btnClear.addEventListener('click', async () => {
  if (!canCallServerTools) return;
  btnClear.disabled = true;
  try {
    const res = await app.callServerTool({
      name: 'clear_orb_history',
      arguments: {},
    });
    if (res?.structuredContent) {
      lastRenderedHistoryKey = '';
      applySnapshot(res.structuredContent as unknown as OrbSnapshot);
    }
  } catch {
    // ignore
  } finally {
    updateUI();
  }
});

document.addEventListener('visibilitychange', () => {
  if (document.visibilityState === 'hidden') {
    stopLoop();
    if (pollTimer !== null) {
      window.clearTimeout(pollTimer);
      pollTimer = null;
    }
  } else {
    renderOnce();
    startLoop();
    schedulePoll();
  }
});

if (reducedMotionMq) {
  reducedMotionMq.addEventListener('change', (ev) => {
    reducedMotion = ev.matches;
    if (reducedMotion) {
      stopLoop();
      renderOnce();
    } else {
      startLoop();
    }
  });
}

// Refresh relative timestamps once per second when in live mode
window.setInterval(() => {
  if (viewMode === 'live' && snapshot.hasLiveEvents && document.visibilityState !== 'hidden') {
    updateUI();
  }
}, 1000);

// MCP Apps SDK setup — register handlers BEFORE connect()
const app = new App({ name: 'Thinking Orbs', version: '1.0.0' }, {});

function syncHostTheme(ctx: ReturnType<App['getHostContext']>) {
  if (!ctx) return;
  if (ctx.theme === 'dark' || ctx.theme === 'light') {
    isDark = ctx.theme === 'dark';
    applyDocumentTheme(ctx.theme);
  }
  if (ctx.styles?.variables) {
    applyHostStyleVariables(ctx.styles.variables);
  }
  renderOnce();
}

app.ontoolinput = ({ arguments: args }) => {
  const requested = args && typeof args === 'object' ? (args as Record<string, unknown>).state : null;
  if (isValidState(requested)) {
    viewMode = 'preview';
    previewState = requested;
    updateUI();
    renderOnce();
  }
};

app.ontoolresult = (result) => {
  const data = result?.structuredContent as unknown as OrbSnapshot | undefined;
  if (data) {
    if (isValidState(data.initialPreviewState)) {
      viewMode = 'preview';
      previewState = data.initialPreviewState;
    } else {
      viewMode = 'live';
    }
    applySnapshot(data);
    renderOnce();
    schedulePoll();
  }
};

app.onhostcontextchanged = (ctx) => {
  syncHostTheme(ctx);
};

// Initial layout & paint immediately so frame never flashes blank
syncCanvasDimensions();
updateUI();
renderOnce();
startLoop();

async function init() {
  try {
    await app.connect();
    connected = true;
    const caps = app.getHostCapabilities();
    canCallServerTools = caps?.serverTools !== undefined ? Boolean(caps.serverTools) : true;
    syncHostTheme(app.getHostContext());

    if (canCallServerTools && viewMode === 'live') {
      try {
        const res = await app.callServerTool({
          name: 'get_orb_state',
          arguments: {},
        });
        if (res?.structuredContent) {
          applySnapshot(res.structuredContent as unknown as OrbSnapshot);
        }
      } catch {
        // Wait for next poll or tool result
      }
    }
    schedulePoll();
  } catch {
    // Allow standalone preview rendering even outside a host
    canCallServerTools = false;
    updateUI();
  }
}

void init();
