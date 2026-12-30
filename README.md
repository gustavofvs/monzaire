# Monzaire

Um simulador de corrida multiplataforma (**macOS, Windows e Linux**) escrito em Rust com [Bevy](https://bevyengine.org) 0.20 e a física de veículo de 500 Hz do [LibreCorsa](https://github.com/librecorsa/librecorsa).

> O Monzaire é um projeto independente baseado na física do LibreCorsa, sem vínculo oficial com o projeto original.

## Destaques da versão `v0.2.0`

- **Tela cheia nativa e transição instantânea:** abre em `BorderlessFullscreen` (alternável com `F11`, `Alt+Enter` ou em `Ajustes → Gráficos`). Voltar ao menu acontece dentro da mesma janela, sem fechar e reabrir o jogo.
- **Suporte completo a controles:** Xbox, DualSense, DualShock e gamepads genéricos com fallback de eixo Z para gatilhos, navegação completa no menu, indicador ao vivo de controle conectado, vibração nativa e `node-hid` embutido para gatilhos adaptativos/LEDs/lightbar do DualSense.
- **Modo Rodovia (Costura):** acelere em uma rodovia elevada procedural de 14,28 km e 7 faixas (`Anel Expresso`: 4 faixas a favor + 3 na contramão), desviando do tráfego dinâmico (IDM, setas, frenagem e colisões reais), com **raspões finos, combos, barra de linha, recordes** e modo **Dia / Noite com faróis**.
- **Renderização PBR com reflexos e faróis detalhados:** iluminação de estúdio com cubemap softbox, clearcoat na pintura e vidros transparentes, tonemapping `TonyMcMapface` e faróis internos detalhados (modo estilizado opcional via `MONZAIRE_TOON=1`).
- **BMW M3 Competition (G80):** física calibrada para o S58 3.0L biturbo (510 cv, 650 Nm, M Steptronic 8 marchas, Active M Diff), modelo 3D `.glb` real (CC BY 4.0) importado no rig padrão do Monzaire com faróis internos detalhados, vidros transparentes, **labaredas no escapamento** e banco de som S58 com **estralos reais**.
- **Carros e pistas prontos (`data/`):** `lc26` (F1 2026, CC BY 4.0), `m3-g80` (BMW M3 G80, CC BY 4.0), `gt3-296` (Ferrari 296 GT3, CC BY-NC 4.0), `lmh-499` (Hypercar LMH, CC BY-NC-SA 4.0), `sr3-xxr`, `rodovia-anel`, `rise-short` (GP 5,34 km) e `RISE Motordrome` procedural. Mods pessoais extras carregam automaticamente da pasta local do usuário.
- **Monzaire Launcher (Tauri v2):** interface moderna estilo macOS/Apple com React, Tailwind, shadcn/ui e Magic UI, verificação SHA-256 e Node.js portátil embutido.

## Instalação rápida

### Opção 1: Monzaire Launcher (recomendado)
Baixe o launcher na página de [Releases](https://github.com/gustavofvs/monzaire/releases/latest):
- **macOS (Apple Silicon):** `Monzaire-Launcher-macos-arm64.dmg`
- **Windows (x64):** `Monzaire-Launcher-windows-x64-setup.exe`
- **Linux (x64):** `Monzaire-Launcher-linux-x64.deb` (ou `.tar.gz`)

Abra o launcher, escolha a pasta (opcional) e clique em **Instalar**. Ele baixa o pacote completo (com Node.js portátil embutido), verifica o SHA-256, cria o atalho no sistema e oferece o botão **Jogar Agora**.

### Opção 2: Script de linha de comando
- **macOS / Linux:**
  ```sh
  curl -fsSL https://raw.githubusercontent.com/gustavofvs/monzaire/main/scripts/install.sh | sh
  ```
- **Windows (PowerShell):**
  ```powershell
  irm https://raw.githubusercontent.com/gustavofvs/monzaire/main/scripts/install.ps1 | iex
  ```

### Pastas de dados e mods pessoais
- **macOS:** `~/Library/Application Support/Monzaire/{cars,tracks}`
- **Windows:** `%APPDATA%\Monzaire\{cars,tracks}`
- **Linux:** `~/.local/share/monzaire/{cars,tracks}`

## Como compilar a partir do código-fonte

Pré-requisitos: [Rust](https://rustup.rs) stable e [Node.js](https://nodejs.org) 20+.

```sh
cd sim-js && npm ci && npm run build && cd ..
cargo build --release -p monzaire
cd launcher && npm ci && npx tauri build
```

Para regenerar os assets procedurais embutidos:

```sh
node tools/make_highway.mjs --out data/tracks/rodovia-anel rodovia-anel
node tools/gen_audio_banks.mjs
```

### Testes

```sh
cd sim-js && MONZAIRE_CAR=m3-g80 npm run realism && npm run scenarios && cd ..
cargo test --workspace
```

## Estrutura do repositório

| Pasta | Conteúdo |
|---|---|
| `game/` | Aplicativo Bevy 0.20 (render, câmeras, HUD, áudio, modo Rodovia/Costura) |
| `launcher/` | **Monzaire Launcher** multiplataforma (instalador, atualizador e `--cli`) |
| `sim-js/` | Ponte Node.js + física de veículo 500 Hz do LibreCorsa |
| `data/` | Modelos 3D `.glb`, bancos de áudio e pistas embutidas (`lc26`, `lmh-499`, `sr3-xxr`, `gt3-296`, `m3-g80`, `rodovia-anel`, `rise-short`) |
| `scripts/` | Scripts de instalação rápida (`install.sh`, `install.ps1`) |
| `tools/` | Geradores procedurais (`make_highway.mjs`, `gen_audio_banks.mjs`) e importadores locais de mods |
| `crates/monzaire_physics/` | Tipos base e primeira tradução da física em Rust |
| `converter/` | Conversor local de mods de uso pessoal |
| `docs/` | Documentação técnica e auditorias de física |

## Controles

| Ação | Teclado | DualSense |
|---|---|---|
| Acelerar / frear | `W` / `S` | `R2` / `L2` |
| Virar | `A` / `D` | Analógico esquerdo |
| Marchas | `E` / `Q` | `R1` / `L1` |
| Boost | `Espaço` | `✕` |
| Modo reta | `X` | `□` |
| Câmera | `C` | `△` |
| Câmbio auto/manual | `T` | — |
| Voltar à pista / Grid | `R` / `Backspace` | `Select` |
| Piloto automático | `P` | — |
| Pausa | `Esc` | `Options` |

## Licença

AGPL-3.0. Veja [LICENSE](LICENSE). Mods de terceiros com licença pessoal não são incluídos no repositório nem nas releases públicas.
