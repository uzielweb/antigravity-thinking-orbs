import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const pluginRoot = path.resolve(__dirname, '..');
const stateDir = path.join(pluginRoot, '.state');
const stateFile = path.join(stateDir, 'state.json');
const MAX_HISTORY = 25;
const SELF_TOOL_RE = /thinking[_-]?orbs|get_orb_state|clear_orb_history|open_thinking_orbs/i;

function truncate(val, max = 64) {
  if (val === null || val === undefined) return '';
  const cleaned = String(val).replace(/\s+/g, ' ').trim();
  if (cleaned.length <= max) return cleaned;
  return cleaned.slice(0, max - 1) + '…';
}

function readStdin() {
  return new Promise((resolve) => {
    let data = '';
    process.stdin.setEncoding('utf8');
    process.stdin.on('data', (chunk) => {
      data += chunk;
    });
    process.stdin.on('end', () => resolve(data));
    process.stdin.on('error', () => resolve(data));
  });
}

function mapToolState(toolName) {
  const name = String(toolName || '').toLowerCase();
  if (/search|grep|find|glob|list_|marketplace/.test(name)) {
    return { state: 'searching', label: 'Pesquisando' };
  }
  if (/read_|view_|browser/.test(name)) {
    return { state: 'listening', label: 'Lendo e inspecionando' };
  }
  if (/write_|edit_|replace/.test(name)) {
    return { state: 'composing', label: 'Editando arquivos' };
  }
  if (/run_command|manage_task|terminal/.test(name)) {
    return { state: 'working', label: 'Executando comando' };
  }
  if (/subagent|swarm|workflow|send_message|schedule|mcp/.test(name)) {
    return { state: 'connecting', label: 'Coordenando ferramentas' };
  }
  if (/plan|steps|focus|ask_question|image/.test(name)) {
    return { state: 'shaping', label: 'Estruturando solução' };
  }
  return { state: 'working', label: 'Executando ferramenta' };
}

function extractDetail(payload) {
  const event = payload?.hookEventName || '';
  const toolName = String(payload?.toolCall?.name || '').toLowerCase();
  const args = payload?.toolCall?.args && typeof payload.toolCall.args === 'object'
    ? payload.toolCall.args
    : {};

  if (payload?.error) {
    return truncate(payload.error);
  }

  if (event === 'PreToolUse' || event === 'PostToolUse') {
    const fileArg = args.Path ?? args.path;
    if (typeof fileArg === 'string' && fileArg.trim()) {
      return truncate(path.basename(fileArg));
    }
    if (typeof args.query === 'string' && args.query.trim()) {
      return truncate(args.query);
    }
    if (toolName === 'run_command') {
      if (typeof args.toolSummary === 'string' && args.toolSummary.trim()) {
        return truncate(args.toolSummary);
      }
      if (typeof args.CommandLine === 'string' && args.CommandLine.trim()) {
        const firstToken = args.CommandLine.trim().split(/\s+/)[0] || '';
        return truncate(firstToken, 40);
      }
    }
    if (toolName === 'update_focus' && typeof args.focus === 'string' && args.focus.trim()) {
      return truncate(args.focus);
    }
    if (typeof args.Role === 'string' && args.Role.trim()) {
      return truncate(args.Role);
    }
    if (typeof args.ToolName === 'string' && args.ToolName.trim()) {
      return truncate(args.ToolName);
    }
  }

  if (event === 'Stop' && payload?.terminationReason && payload.terminationReason !== 'NO_TOOL_CALL') {
    return truncate(payload.terminationReason);
  }

  return '';
}

function mapEvent(payload) {
  const event = payload?.hookEventName || '';
  const toolName = payload?.toolCall?.name || null;
  const hasError = Boolean(payload?.error);
  const detail = extractDetail(payload);

  switch (event) {
    case 'SessionStart':
      return {
        event,
        toolName: null,
        state: 'breathing',
        isError: false,
        label: 'Sessão iniciada',
        detail: '',
      };

    case 'PreInvocation': {
      const invNum = Number(payload?.invocationNum ?? 0);
      if (invNum === 0) {
        return {
          event,
          toolName: null,
          state: 'solving',
          isError: false,
          label: 'Analisando e planejando',
          detail: '',
        };
      }
      return {
        event,
        toolName: null,
        state: 'weaving',
        isError: false,
        label: 'Sintetizando e raciocinando',
        detail: '',
      };
    }

    case 'PostInvocation':
      return {
        event,
        toolName: null,
        state: 'composing',
        isError: false,
        label: 'Consolidando resposta',
        detail: '',
      };

    case 'PreToolUse': {
      const mapped = mapToolState(toolName);
      return {
        event,
        toolName,
        state: mapped.state,
        isError: false,
        label: mapped.label,
        detail,
      };
    }

    case 'PostToolUse':
      if (hasError) {
        return {
          event,
          toolName,
          state: 'solving',
          isError: true,
          label: 'Erro na ferramenta',
          detail,
        };
      }
      return {
        event,
        toolName,
        state: 'weaving',
        isError: false,
        label: 'Processando resultado',
        detail,
      };

    case 'Stop':
      if (payload?.terminationReason === 'ERROR' || hasError) {
        return {
          event,
          toolName: null,
          state: 'solving',
          isError: true,
          label: 'Interrompido com erro',
          detail,
        };
      }
      return {
        event,
        toolName: null,
        state: 'breathing',
        isError: false,
        label: 'Pronto — aguardando instrução',
        detail: '',
      };

    default:
      return null;
  }
}

function readExistingHistory() {
  try {
    if (!fs.existsSync(stateFile)) return [];
    const raw = fs.readFileSync(stateFile, 'utf8');
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed?.history) ? parsed.history : [];
  } catch {
    return [];
  }
}

function writeStateAtomic(nextState) {
  fs.mkdirSync(stateDir, { recursive: true });
  const serialized = JSON.stringify(nextState);
  const tmpFile = path.join(stateDir, `state.${process.pid}.${Date.now()}.tmp`);
  try {
    fs.writeFileSync(tmpFile, serialized, 'utf8');
    try {
      fs.renameSync(tmpFile, stateFile);
    } catch {
      fs.writeFileSync(stateFile, serialized, 'utf8');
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
}

async function main() {
  let eventName = '';
  try {
    const rawInput = await readStdin();
    if (rawInput && rawInput.trim()) {
      const payload = JSON.parse(rawInput);
      eventName = String(payload?.hookEventName || '');

      const toolName = String(payload?.toolCall?.name || '');
      if (
        (eventName === 'PreToolUse' || eventName === 'PostToolUse') &&
        SELF_TOOL_RE.test(toolName)
      ) {
        process.stdout.write('{}\n');
        return;
      }

      const mapped = mapEvent(payload);
      if (mapped) {
        const now = Date.now();
        const prevHistory = readExistingHistory();
        const entry = {
          ts: now,
          event: mapped.event,
          toolName: mapped.toolName,
          state: mapped.state,
          label: mapped.label,
          detail: mapped.detail,
          isError: mapped.isError,
        };
        const history = [entry, ...prevHistory].slice(0, MAX_HISTORY);

        const nextState = {
          version: 1,
          mode: 'live',
          state: mapped.state,
          isError: mapped.isError,
          label: mapped.label,
          detail: mapped.detail,
          event: mapped.event,
          toolName: mapped.toolName,
          modelName: payload?.modelName || null,
          conversationId: payload?.conversationId || null,
          updatedAt: now,
          history,
        };
        writeStateAtomic(nextState);
      }
    }
  } catch {
    // Fail-open strictly so a hook error never disrupts the agent loop
  }

  if (eventName === 'Stop') {
    process.stdout.write('{"decision":"stop"}\n');
  } else {
    process.stdout.write('{}\n');
  }
}

main().catch(() => {
  process.stdout.write('{}\n');
});
