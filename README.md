# Thinking Orbs para Google Antigravity

Indicadores visuais **Thinking Orbs** em tempo real para o **Google Antigravity**, sincronizados via **Lifecycle Hooks** com o que o agente está fazendo agora (pensando, pesquisando, lendo, editando, executando comandos, coordenando subagentes, erro e pronto).

O repositório inclui duas experiências integradas:

1. **Plugin Nativo do Antigravity (`plugin/`)** — painel interativo **MCP App** no painel lateral (`Aux Pane`) e na barra lateral esquerda, com sincronização automática de tema claro/escuro e timeline de atividade recente.
2. **Widget Desktop Nativo em Rust (`desktop/`)** — executável Win32 portátil (**~476 KB**, **~10 MB de RAM**, **zero DLLs externas**, sem console) com transparência real por pixel, **formato redondo ou horizontal**, **12 opções de cor/fundo** (incluindo *Preto*, *Branco* e *Transparente*) e menu na bandeja do Windows.

Baseado no motor matemático MIT [`thinking-orbs`](https://github.com/Jakubantalik/Libraries.dev) de Jakub Antalik.

---

## Arquitetura

```text
Antigravity Lifecycle Hooks (SessionStart, PreInvocation, PreToolUse, PostToolUse, PostInvocation, Stop)
        │
        ▼
plugin/hooks/report-state.mjs
        │  grava atomicamente
        ▼
~/.gemini/config/plugins/thinking-orbs/.state/state.json
        ├──► Plugin MCP App (painel lateral + barra lateral do Antigravity, polling 400ms)
        └──► thinking-orbs-desktop.exe (widget flutuante Win32 em Rust, monitora mtime em tempo real)
```

---

## Instalação Rápida

### Pré-requisitos
- **Google Antigravity**
- **Node.js 18+** (para instalar e gerar a interface do plugin)
- **Windows 10/11 (x64)** (opcional, apenas para o widget desktop `.exe`)
- **Rust stable** (opcional, apenas se quiser compilar o `.exe` do zero)

### 1. Instalar o Plugin no Antigravity

Clone o repositório e execute o instalador para o seu ambiente:

```bash
git clone https://github.com/uzielweb/antigravity-thinking-orbs.git
cd antigravity-thinking-orbs
```

- **Git Bash / macOS / Linux:**
  ```bash
  ./install.sh
  ```
- **Windows (Prompt de Comando / `cmd.exe`):**
  ```bat
  install.bat
  ```

> O instalador copia o plugin para `~/.gemini/config/plugins/thinking-orbs/`, preserva qualquer `.state/` existente, executa `npm install --legacy-peer-deps` e compila `dist/app.html`.

Depois, no Antigravity:
1. Clique no botão **+** no painel lateral (**Aux Pane**) e selecione **Thinking Orbs** *(ou clique em **Thinking Orbs** na barra lateral esquerda)*.
2. Caso a entrada ainda não apareça por cache da interface, atualize a UI ou reinicie o Antigravity uma vez.

### 2. Instalar o Widget Desktop no Windows (`.exe`)

#### Opção A — Download pronto (recomendado)
1. Baixe `thinking-orbs-desktop-windows-x64.exe` na página de [Releases](https://github.com/uzielweb/antigravity-thinking-orbs/releases/latest).
2. Execute com duplo clique — ele já se conecta automaticamente ao `state.json` criado pelo plugin.

#### Opção B — Compilar do código-fonte (Rust)
```bash
# Via instalador (Git Bash):
./install.sh --build-desktop

# Ou manualmente:
cd desktop
cargo test
cargo build --release
```
O executável será gerado em `desktop/target/release/thinking-orbs-desktop.exe`.

> **Nota (Windows `x86_64-pc-windows-gnu`):** se você tiver `LLVM-MinGW` antes de `WinLibs/mingw64` no `PATH`, priorize o diretório `WinLibs/mingw64/bin` para linkar `libgcc`/`libgcc_eh` corretamente. Em `x86_64-pc-windows-msvc` (padrão no GitHub Actions), compila diretamente sem ajustes.

---

## Os 9 Estados e Mapeamento de Hooks

| Estado | Animação | Evento / Ferramenta no Antigravity | Rótulo |
| :--- | :--- | :--- | :--- |
| `breathing` | Anel suave pulsando | `SessionStart` / `Stop` (normal) | Pronto — aguardando instrução |
| `solving` | Faixas se resolvendo (cubo) | `PreInvocation` (`invocationNum = 0`) | Analisando e planejando |
| `weaving` | Três fios entrelaçados | `PreInvocation` (`invocationNum > 0`) / `PostToolUse` (ok) | Sintetizando / Processando |
| `searching` | Globo com meridiano de varredura | `PreToolUse` (`search`, `grep`, `find`, `glob`, `list_`, `marketplace`) | Pesquisando |
| `listening` | Onda pelos anéis | `PreToolUse` (`read_`, `view_`, `browser`) | Lendo e inspecionando |
| `composing` | Faixa ondulante | `PreToolUse` (`write_`, `edit_`, `replace`) / `PostInvocation` | Editando / Consolidando |
| `working` | Partículas em órbitas inclinadas | `PreToolUse` (`run_command`, `manage_task`, `terminal`, fallback) | Executando comando |
| `connecting` | Constelação com sinais viajando | `PreToolUse` (`subagent`, `swarm`, `workflow`, `send_message`, `schedule`, `mcp`) | Coordenando ferramentas |
| `shaping` | Círculo → triângulo → quadrado | `PreToolUse` (`plan`, `steps`, `focus`, `ask_question`, `image`) | Estruturando solução |
| *Erro* | Destaque vermelho pulsante | `PostToolUse` / `Stop` com `error` | Erro na ferramenta / Interrompido |

---

## Todas as Opções — Widget Desktop (`.exe`)

Clique com o **botão direito** sobre o widget (ou no ícone da bandeja do Windows / *System Tray*) para abrir o menu completo:

### Formato (2 modos)
- **Redondo (Orb):** esfera clássica com fundo circular e aura suave.
- **Horizontal (Barra):** cápsula horizontal arredondada com a Thinking Orb à esquerda e um **visualizador cinético horizontal** à direita adaptado para cada um dos 9 estados (onda rolante, scanner em matriz, 3 pistas paralelas, constelação ligada, 3 fios entrelaçados, faixa ondulante, blocos alinhando, pulso e geometria).

### Cor / Fundo (12 opções)
1. **Arco-íris** *(padrão)* — gradiente multicor giratório vibrante
2. **Aurora** — esmeralda, ciano, índigo, violeta e rosa
3. **Pôr do Sol** — coral, magenta, violeta, ouro e âmbar
4. **Oceano** — safira, azul, ciano, turquesa e céu
5. **Neon Cyber** — ciano elétrico, magenta neon, violeta e verde
6. **Esmeralda** — tons de verde e turquesa
7. **Ouro & Âmbar** — tons quentes dourados
8. **Rosa & Rubi** — tons de rubi, rosa e lilás
9. **Reativo ao Estado** — muda a paleta automaticamente conforme o estado atual do agente
10. **Preto (Obsidian)** — fundo escuro translúcido com borda grafite discreta (pulsa vermelho em erro)
11. **Branco (Claro)** — fundo claro fosco com pontos grafite escuros (ideal para wallpapers claros)
12. **Transparente (Sem Fundo)** — apenas os pontos flutuando com sombra sutil para leitura em fundos claros ou escuros (exibe contorno vermelho pulsante apenas em erro)

### Tamanhos (4 presets)
- `Pequeno (72px)`
- `Médio (96px)`
- `Grande (116px)` *(padrão)*
- `Extra Grande (152px)`

### Posicionamento e Comportamento
- **Arrastar livremente:** clique e arraste com o botão esquerdo para qualquer lugar (suporta múltiplos monitores). A posição `(x, y)` e demais preferências ficam salvas automaticamente em `~/.gemini/config/plugins/thinking-orbs/.state/desktop-config.json`.
- **Cantos transparentes:** cliques fora do círculo/cápsula passam direto para as janelas abaixo.
- **Posição rápida:** *Superior Esquerdo*, *Superior Direito*, *Inferior Esquerdo*, *Inferior Direito* e *Centro*.
- **Modo / Testar Estado:** *Ao vivo (Antigravity)* ou prévia manual de qualquer um dos 9 estados.
- **Sempre no topo:** mantém o widget acima das outras janelas.
- **Travar posição:** impede arrastar acidentalmente.
- **Passar cliques (Click-through):** deixa o mouse atravessar todo o widget *(para destravar, use o ícone na bandeja do Windows)*.
- **Iniciar com o Windows:** ativa/desativa registro em `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\AntigravityThinkingOrbs`.
- **Instância única:** evita abrir cópias duplicadas.
- **Tooltip dinâmico:** passe o mouse no ícone da bandeja do sistema para ver o estado e ferramenta atual.

---

## Todas as Opções — Plugin MCP App (Dentro do Antigravity)

- **Modo Ao Vivo vs Prévia:** acompanhe o agente via hooks em tempo real (`polling` sequencial a cada `400ms`) ou clique em qualquer um dos **9 cartões de estado** para pré-visualizar.
- **Presets oficiais:** `64px Avatar` e `20px Inline`.
- **Velocidade:** `0.75x`, `1x` e `1.5x`.
- **Timeline de atividade recente:** exibe as últimas 10 transições com horário, estado, ferramenta e detalhe sanitizado (com botão **Limpar**).
- **Tema e acessibilidade:** sincroniza automaticamente com o tema claro/escuro do Antigravity e respeita `prefers-reduced-motion`.
- **Guardas de segurança:** o hook ignora chamadas da própria telemetria (`get_orb_state`, `clear_orb_history`, `open_thinking_orbs`), trunca detalhes, não injeta passos e opera em modo *fail-open* para nunca travar o loop do agente.

---

## Estrutura do Repositório

```text
antigravity-thinking-orbs/
├── plugin/
│   ├── plugin.json              # Manifesto do plugin Antigravity
│   ├── mcp_config.json          # Registro do servidor MCP (stdio)
│   ├── hooks.json               # Registro dos 6 lifecycle hooks
│   ├── package.json
│   ├── build-ui.mjs             # Empacotador esbuild -> dist/app.html
│   ├── server.mjs               # Servidor MCP App (open_thinking_orbs, get_orb_state, clear_orb_history)
│   ├── assets/logo.svg
│   ├── hooks/report-state.mjs   # Telemetria atômica dos hooks -> .state/state.json
│   └── src/app.ts               # Interface Canvas 2D usando thinking-orbs/engine
├── desktop/
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── src/
│       ├── main.rs              # Janela Win32 layered, drag, tray icon, menu e autostart
│       ├── orbs.rs              # Porte Rust 1:1 dos 9 estados MIT thinking-orbs
│       ├── renderer.rs          # Renderização BGRA anti-aliased (Circle/Horizontal + 12 estilos)
│       └── state.rs             # Leitura ao vivo de state.json e persistência desktop-config.json
├── docs/release.yml.example     # Workflow GitHub Actions (copiar para .github/workflows/release.yml)
├── install.sh                   # Instalador Bash (Git Bash / macOS / Linux)
├── install.bat                  # Instalador CMD (Windows, sem PowerShell)
├── LICENSE
└── README.md
```

---

## Desinstalação

- **Plugin:** remova a pasta `~/.gemini/config/plugins/thinking-orbs/` (ou desabilite em **Plugins** no Antigravity).
- **Widget desktop:** feche pelo menu **Fechar** (se ativou *Iniciar com o Windows*, desmarque antes) e apague o arquivo `.exe`.

---

## Licença e Créditos

Distribuído sob a licença **MIT** — veja [LICENSE](LICENSE).

Algoritmos matemáticos dos 9 estados **Thinking Orbs** portados de [`thinking-orbs`](https://github.com/Jakubantalik/Libraries.dev) (MIT © Jakub Antalik).
