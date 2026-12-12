# Monzaire

Um simulador de corrida para PC escrito em Rust com [Bevy](https://bevyengine.org) 0.20. Ele usa a física de carro
do [LibreCorsa](https://github.com/librecorsa/librecorsa): a versão MIT (commit `70b4bf7fb`, 15/11/2026) e,
desde 12/12/2026, o código AGPL-3.0 atual (física, HUD, câmeras e o conversor de mods).

> O Monzaire é um projeto independente. Ele é baseado na física do LibreCorsa, mas não é feito, aprovado nem
> patrocinado pelo LibreCorsa.

## O que tem hoje

- **Física do LibreCorsa, sem alterações.** É o modelo de veículo de 500 Hz do LibreCorsa, nas fontes TypeScript
  originais, que podem ser editadas. Ele inclui:
  - pneus com temperatura, desgaste, graining, bolhas e flat spots;
  - suspensão, aerodinâmica e asas;
  - motor, ERS 2026 e câmbio;
  - piloto automático.
- **Pistas importadas:** a Sebring, convertida a partir de um mod, com o modelo 3D e as colisões da pista original.
  Há também a RISE Motordrome, procedural.
- **Câmeras de F1:**
  - perseguição;
  - T-cam, em cima do capacete;
  - visão do piloto, com o halo e o volante;
  - bico;
  - TV;
  - câmera do pneu, que mostra a deformação, o desgaste, o graining e as bolhas.
- **DualSense (PS5), usando o controle inteiro:**
  - gatilhos adaptativos: o L2 endurece como pedal de freio e vibra no ABS e no travamento; o R2 vibra quando a
    roda patina e quando o controle de tração entra;
  - LEDs de troca de marcha e barra de luz que acompanha o giro;
  - hápticos HD pelo áudio USB do controle, cada um do lado em que acontece: zebra, asfalto, travada, patinada,
    escorregada, batidas, motor e a pancada da troca de marcha.
- **Som de motor** com loops ancorados em RPM e crossfade.

## Como funciona

```
┌──────────────────────────── game/ (Rust + Bevy) ─────────────────────────────┐
│ janela, render, câmeras, HUD, som do motor, pneus desenhados, hápticos HD     │
│                         │  pedais/volante ▲ estado do carro                   │
│                         ▼  (stdin/stdout, uma linha por quadro)               │
│ ┌──────────────────── sim-js/ (Node, TypeScript do LibreCorsa) ─────────────┐ │
│ │ física 500 Hz · pista e colisões · piloto automático · DualSense via HID  │ │
│ └───────────────────────────────────────────────────────────────────────────┘ │
└───────────────────────────────────────────────────────────────────────────────┘
```

O jogo em Rust abre um processo Node (`sim-js/server.cjs`) e conversa com ele por uma linha de texto a cada quadro:

- o jogo manda pedais, volante e botões;
- o Node devolve posição, rotação, giro, marcha, pneus e rodas, os níveis de vibração do DualSense e o estado dos
  pneus (graining, bolhas, flat spots).

O protocolo está documentado em `sim-js/server.cjs` e `game/src/lc_sim.rs`.

## Estrutura

| Pasta | O que tem |
|---|---|
| `game/` | O jogo Bevy. Os arquivos principais estão listados logo abaixo. |
| `sim-js/src/lib/` | Fontes do LibreCorsa (MIT), sem alterações: física, pistas, DualSense. |
| `sim-js/src/monzaire/` | Código do Monzaire do lado do Node: perfis de carro (`cars/`) e o driver do DualSense via node-hid. |
| `sim-js/entry.ts`, `server.cjs` | A ponte entre o jogo e a física. `lc_sim.cjs` é o bundle gerado. |
| `sim-js/tests/` | `realism.ts` mede aceleração, frenagem e força lateral contra o carro real (`tests/refs/*.json`). |
| `tools/` | `import_car.mjs` (carro + som) e `import_track.mjs` (pista), para a sua pasta de dados. |
| `crates/monzaire_physics/` | A primeira tradução da física para Rust. Hoje só alguns tipos dela ainda são usados. |
| `reference/librecorsa-mit/` | Cópia de referência das fontes MIT do LibreCorsa. |
| `docs/` | `PORTING_CARS.md`: como portar qualquer carro ou pista. `ROADMAP.md`: planos. |

Arquivos principais de `game/src/`:

| Arquivo | O que faz |
|---|---|
| `main.rs` | Loop principal, controles, câmeras, HUD |
| `lc_sim.rs` | Comunicação com o processo Node |
| `lc_track.rs` | Pista procedural |
| `track_model.rs` | Pistas importadas |
| `car_model.rs` | Modelo 3D do carro |
| `tyre_visual.rs` | Desenho do pneu |
| `engine_audio.rs` | Som do motor |
| `haptics.rs` | Hápticos HD do DualSense |

## Instalar e rodar (macOS)

Pré-requisitos:
- [Rust](https://rustup.rs);
- [Node.js](https://nodejs.org) 20 ou mais novo.

```bash
cd sim-js
npm install
npm run build
```

```bash
cd ..
cargo run -p monzaire --release
```

O jogo procura o Node em `MONZAIRE_NODE`, no PATH, em `~/.local/node/bin`, no Homebrew e em `/usr/local/bin`.

### Carros e pistas

Carros e pistas **não vêm no repositório**. São arquivos seus, para uso pessoal, e ficam em
`~/Library/Application Support/Monzaire/{cars,tracks}`. Para importar, use `tools/import_car.mjs` e
`tools/import_track.mjs`; o processo completo está em [docs/PORTING_CARS.md](docs/PORTING_CARS.md).

| Variável | Efeito |
|---|---|
| `MONZAIRE_TRACK=<id>` | Escolhe a pista importada. `rise` usa a pista procedural. Sem a variável, abre a Sebring se ela estiver importada. |
| `MONZAIRE_CAR=<id>` | Escolhe o perfil de física (`sim-js/src/monzaire/cars`). |
| `MONZAIRE_SHOTS=<pasta>` | Dá uma volta no piloto automático e salva screenshots de todas as câmeras. |

## Controles

| Ação | Teclado | DualSense |
|---|---|---|
| Acelerar / frear | W / S | R2 / L2 |
| Virar | A / D | Analógico esquerdo |
| Marchas | E / Q | R1 / L1 |
| Boost | Espaço | X |
| Modo reta (asa aberta) | X | Quadrado |
| Câmera | C | Triângulo |
| Câmbio auto/manual | T | |
| Voltar à pista | R | |
| Voltar ao grid | Backspace | Select |
| Piloto automático | P | |

Ligue o DualSense **no cabo USB** para ter os hápticos HD. No Bluetooth, os gatilhos e as luzes funcionam e a
vibração usa o modo "rumble".

## Mexendo na física

```bash
cd sim-js
npm run build
```

O `npm run build` gera de novo o `lc_sim.cjs` depois de qualquer mudança em `src/`.

```bash
npm run realism
```

O `npm run realism` compara o carro com os números reais.

Para criar um carro novo, copie o perfil do LC26 em `src/monzaire/cars/`. Veja
[docs/PORTING_CARS.md](docs/PORTING_CARS.md).

## Importar mods (carros e pistas)

Converte um carro ou pista que você tem de outro jogo (Assetto Corsa sem criptografia, Speed Dreams, pista do
Blender) com o conversor do LibreCorsa, em `converter/`, e instala na sua pasta de dados, só para uso pessoal:

```sh
node tools/import_mod.mjs <pasta ou arquivo .7z/.zip/.rar>
```

O conversor precisa de Node, uv e Python 3.14 (a pasta `toolchain` que o app do LibreCorsa baixa, ou a mesma em
`~/Library/Application Support/Monzaire/toolchain`). O carro convertido aparece sozinho no menu, com a física que o
conversor ajustou sobre um dos modelos de carro.

## Licença

AGPL-3.0. Veja `LICENSE`, que mantém o aviso MIT do LibreCorsa para o código do commit `70b4bf7fb` e diz o que
veio do código AGPL dele. Sem marcas reais: nenhum
logo de equipe, nenhuma marca de pneu.
