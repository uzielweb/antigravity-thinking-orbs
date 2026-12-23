# Thinking Orbs — Antigravity Plugin

Indicadores visuais **Thinking Orbs** em tempo real no painel lateral do Antigravity, sincronizados via **Lifecycle Hooks** com o estado atual do agente.

Utiliza o motor oficial [`thinking-orbs/engine`](https://github.com/Jakubantalik/Libraries.dev) (licença MIT) em Canvas 2D puro, com os **9 estados animados**, dois presets ajustados (`64px` Avatar e `20px` Inline) e adaptação automática ao tema claro/escuro do Antigravity.

## Como abrir

- **Painel lateral (Aux Pane):** clique no botão **+** no painel lateral e selecione **Thinking Orbs**.
- **Barra lateral esquerda:** clique em **Thinking Orbs**.
- **Via chat:** peça *"Abrir o painel Thinking Orbs"* ou *"Abrir Thinking Orbs no estado searching"*.

## Mapeamento de eventos e estados

| Evento / Ferramenta | Estado da Orb | Rótulo |
| :--- | :--- | :--- |
| `SessionStart` / `Stop` (normal) | `breathing` | Pronto — aguardando instrução |
| `PreInvocation` (`invocationNum = 0`) | `solving` | Analisando e planejando |
| `PreInvocation` (`invocationNum > 0`) | `weaving` | Sintetizando e raciocinando |
| `PreToolUse` (busca / listagem / web) | `searching` | Pesquisando |
| `PreToolUse` (leitura / browser) | `listening` | Lendo e inspecionando |
| `PreToolUse` (edição / escrita) | `composing` | Editando arquivos |
| `PreToolUse` (comando / terminal) | `working` | Executando comando |
| `PreToolUse` (subagentes / swarm / MCP) | `connecting` | Coordenando ferramentas |
| `PreToolUse` (planos / foco / imagem) | `shaping` | Estruturando solução |
| `PostToolUse` (com erro) / `Stop` (erro) | `solving` (tom vermelho) | Erro na ferramenta |
| `PostToolUse` (sucesso) | `weaving` | Processando resultado |
| `PostInvocation` | `composing` | Consolidando resposta |

## Modo de Prévia

Clique em **Prévia** (ou em qualquer um dos 9 cartões de estado) para testar visualmente cada animação, alternando entre os tamanhos `64px Avatar` e `20px Inline` e as velocidades `0.75x`, `1x` e `1.5x`.
