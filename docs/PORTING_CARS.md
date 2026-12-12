# Como portar um carro (ou pista) para o Monzaire

Este guia mostra o processo completo que usamos para o LC26 e a Sebring. Ele serve para qualquer carro do Assetto
Corsa ou de outro jogo. O que entra no jogo:

1. o modelo 3D,
2. o som,
3. a física,
4. a validação contra o carro de verdade.

> **Regras que valem sempre**
> - Só uso pessoal. Carros e pistas importados ficam na sua pasta de dados
>   (`~/Library/Application Support/Monzaire/{cars,tracks}`), nunca no repositório, e nunca são compartilhados nem
>   enviados para lugar nenhum.
> - Só use arquivos que **não estão criptografados**. No Assetto Corsa, o `data.acd` é criptografado e **não** se
>   decripta. Use a pasta `data/` quando o mod a traz aberta, ou os números públicos do carro (veja a seção 3).
> - Nada de marcas reais no Monzaire: sem logos de equipe, sem marca de pneu.
> - Código do LibreCorsa: só o MIT (commit `70b4bf7fb` e anteriores, a worktree `~/LibreCorsa/mit-70b4bf7`). O
>   conversor de carros AC do LibreCorsa (`scripts/mods/importers/ac-car.ts`, `ac-physics-patch.ts`) é **posterior**
>   (AGPL): não copie dele. Este guia faz o mesmo trabalho à mão.

---

## Visão geral: onde fica cada coisa

| Parte | Onde | Quem lê |
|---|---|---|
| Física (TypeScript do LibreCorsa) | `sim-js/src/lib/sim/...` | `sim-js/lc_sim.cjs` (bundle), processo Node |
| Perfis de carro | `sim-js/src/monzaire/cars/*.ts` | `MONZAIRE_CAR=<id>` |
| Valores do carro real | `sim-js/tests/refs/<id>.json` | `npm run realism` |
| Modelo 3D do carro + som | `~/Library/Application Support/Monzaire/cars/<id>/` | o jogo (Rust/Bevy) |
| Pista (modelo + colisões + traçado) | `~/Library/Application Support/Monzaire/tracks/<id>/` | o jogo e a física, `MONZAIRE_TRACK=<id>` |
| DualSense | `sim-js/src/monzaire/dualsense-node.ts` + `game/src/haptics.rs` | automático |

O jogo em Rust desenha, toca o som e lê o controle. A cada quadro, ele manda os pedais e o volante para o processo
Node. O Node roda a física **original** do LibreCorsa e devolve uma linha de números: posição, rotação, rodas, pneus,
os níveis da vibração do DualSense, graining e bolhas. O protocolo está em `sim-js/server.cjs` e `game/src/lc_sim.rs`.

---

## 1. Modelo 3D do carro

O jogo espera um GLB "rigado" no layout do LibreCorsa.

**Nós:**
- `CAR`, `BODY`, `STEER_BASE` (o volante);
- `WHEEL_LF/RF/LR/RR`, cada um com `_RIM` e `_TYRE`.

**Extras no nó raiz:**
- `wheelCentres`: centro de cada roda, em metros, no referencial do carro;
- `cameras`: câmeras de bordo. Cada uma tem `pos`, `pitchDeg` e `fov`. As usadas são `cockpit` (olho do piloto, com
  o halo em cena), `tcam` (em cima do santantônio), `bumper` (bico), `nearChase` e `farChase`;
- `helmet.pos`.

**Eixos:** +X esquerda, +Y para cima, +Z para frente, em metros (o mesmo que o Bevy).

### Vindo do Assetto Corsa

O modelo de um carro AC é um `.kn5`. Ele só pode ser lido se **não** estiver criptografado: mods abertos sim, carros
Kunos protegidos não.

1. Exporte o kn5 para FBX ou glTF com uma ferramenta de sua escolha (por exemplo o kn5 exporter do Content Manager).
   Ou importe direto no Blender com um addon de kn5.
2. No Blender:
   - Escala 1 = 1 m. Aplique rotação e escala (Ctrl+A).
   - Gire o carro para que a frente fique em +Z, se ele vier com a frente em −Z (o caso comum no AC).
   - Renomeie os objetos para o layout acima. No AC eles costumam se chamar `WHEEL_LF`, `RIM_LF`, `TYRE_LF`,
     `STEER_HR`/`STEER_LR`...
   - Ponha a origem de cada roda no centro do cubo.
   - Coloque `wheelCentres` e `cameras` como Custom Properties do objeto raiz (o exportador glTF grava como extras,
     com "Include → Custom Properties" ligado).
   - **Câmeras:** a câmera do cockpit fica na altura dos olhos do piloto, logo atrás do halo. No AC, o `car.ini`
     traz `[GRAPHICS] DRIVEREYES=x,y,z`: use esse ponto, com o X invertido (o AC usa +X à direita). `pitchDeg` fica
     em torno de −5 a −6°, para o horizonte ficar logo acima do halo. A T-cam fica cerca de 30 cm acima e um pouco
     atrás do capacete.
3. Exporte em GLB. Texturas em WebP ou PNG.
4. Importe:
   ```bash
   node tools/import_car.mjs --id meucarro --glb ~/Downloads/meucarro.glb --audio ~/Downloads/meucarro-som
   ```
   O script valida o rig e grava em `~/Library/Application Support/Monzaire/cars/meucarro/`.

### Vindo de outro jogo

O processo é o mesmo:
- extraia a malha com a ferramenta do próprio jogo ou da comunidade, só de arquivos que você tem e que não estejam
  protegidos;
- leve para o Blender, monte o layout acima e exporte em GLB.

---

## 2. Som

O som são loops de motor ancorados em RPM, com um `manifest.json`. O formato é o mesmo que o import do LC26 gerou
(veja `cars/<id>/audio/manifest.json`):

```json
{
  "sampleRate": 48000, "loopSeconds": 2.4,
  "engine": {
    "ext": [ { "file": "engine_ext_on_4000.ogg", "layer": "on",  "rpm": 4000, "channels": 2, "rms": 0.17 },
             { "file": "engine_ext_off_4000.ogg", "layer": "off", "rpm": 4000, "channels": 2, "rms": 0.09 } ],
    "int": [ ... ]
  }
}
```

- `on` é o som com o pé no acelerador, `off` sem. `ext` é o som de fora do carro, `int` o de dentro.
- Use de 4 a 8 RPMs, do ralenti ao limitador, para cada camada. O jogo faz o crossfade entre eles e a correção de
  pitch.
- `rms` é a loudness de cada loop. O jogo nivela os loops com ela, para o volume não pular de um RPM para o outro.

### Do Assetto Corsa

- O som do AC é um banco FMOD (`sfx/<carro>.bank`). Bancos abertos de mods podem ser exportados com o FMOD Bank
  Tools, ou gravados.
- Os eventos `ext_engine` e `int_engine` trazem samples com nomes como `rpm_4000_on`. Corte um loop limpo de cerca
  de 2,4 s de cada um (cruzando no zero) e converta para OGG a 48 kHz.
- Sem acesso ao banco, grave o carro no próprio AC em RPM constante: no dinamômetro, ou em marcha alta com o
  limitador de pit.

---

## 3. Física: fazer o carro se comportar como o de verdade

A física é o modelo do LibreCorsa (`F12026CarSim`), e ele já é parecido com o do AC:
- curva de potência em LUT;
- diferencial `LSD_Ramp`;
- pneus com dados de modelo, de temperatura, de pressão e de cambagem;
- asas como superfícies separadas.

Um carro novo é um **`CarSimProfile`**: um `CarPhysicsConfig` mais os auxílios. O ponto de partida é o perfil do
LC26, em `sim-js/src/lib/sim/f12026-car/Lc26Sim.ts` e `lc26-data.ts`.

### 3.1 Criar o perfil

Crie `sim-js/src/monzaire/cars/meucarro.ts`:

```ts
import type { CarSimProfile } from '@/lib/sim/f12026-car/F12026CarSim';
import { LC26_SIM_PROFILE } from '@/lib/sim/f12026-car/Lc26Sim';

const base = LC26_SIM_PROFILE;
export const MEUCARRO: CarSimProfile = {
  ...base,
  id: 'meucarro',
  hasErs: false, hasDrs: false, turbo: true,
  config: {
    ...base.config,
    screenName: 'Meu carro',
    chassis: { ...base.config.chassis, totalMassKg: 1300, wheelbase: 2.7, /* ... */ },
    engine: { ...base.config.engine, powerCurve: [[1000, 250], [3000, 420], /* rpm, torque Nm */] },
    // gearbox, brakes, aero, tyreCompounds, suspensions...
  },
};
```

Depois registre o perfil em `sim-js/src/monzaire/cars/index.ts` (`CAR_PROFILES.meucarro = MEUCARRO`) e rode
`npm run build` dentro de `sim-js`.

### 3.2 De onde tirar cada número (arquivos do AC → campos)

Os `.ini` e `.lut` só podem ser usados quando estão **abertos**, na pasta `data/` do mod.

| Arquivo AC | Seção / chave | Campo no Monzaire |
|---|---|---|
| `car.ini` | `[BASIC] TOTALMASS` (sem o piloto) | `chassis.totalMassKg` (+75 kg do piloto, se for o caso) |
| `car.ini` | `[BASIC] INERTIA` | `chassis.inertia` (pitch/roll/yaw: Y, Z, X do AC) |
| `car.ini` | `[CONTROLS] STEER_LOCK`, `STEER_RATIO` | `chassis.maxRoadWheelDeg` = lock / ratio |
| `suspensions.ini` | `[BASIC] WHEELBASE`, `CG_LOCATION` | `chassis.wheelbase`, `frontWeightFraction` |
| `suspensions.ini` | `[FRONT]/[REAR] TRACK`, `SPRING_RATE`, `DAMP_*`, `ROD_LENGTH`, `ARB` | `chassis.trackWidth*`, `suspensions.*` |
| `engine.ini` + `power.lut` | torque por RPM (o `power.lut` é **torque** no eixo, em Nm) | `engine.powerCurve` |
| `engine.ini` | `[ENGINE_DATA] INERTIA`, `MINIMUM`, `LIMITER` | `engine.inertia`, `idleRpm`, limitador |
| `engine.ini` | `[COAST_REF]` | `engine.coastCurve` |
| `engine.ini` | `[TURBO_n]` | `engine.turbo` |
| `drivetrain.ini` | `[GEARS] GEAR_n`, `FINAL` | `gearbox.ratios`, `finalDrive` |
| `drivetrain.ini` | `[GEARBOX] CHANGE_UP_TIME` (ms) | `gearbox.shiftTimeS` (÷1000) |
| `drivetrain.ini` | `[DIFFERENTIAL] POWER`, `COAST`, `PRELOAD` | `differential.settings` |
| `brakes.ini` | `MAX_TORQUE`, `FRONT_SHARE` | `brakes.maxTorqueNm`, balanço |
| `aero.ini` | `[WING_n] CHORD, SPAN, LUT_AOA_CL, LUT_AOA_CD, ZONE_*` | `aero.wings[]` |
| `aero.ini` | `[FIN_n]`, `[DYNAMIC_CONTROLLER_n]` | `aero.wings[]`, DRS |
| `tyres.ini` | `[FRONT]/[REAR] RADIUS, WIDTH, RIM_RADIUS` | `tyreCompounds.*.front/rear` (`TyreGeometry`) |
| `tyres.ini` | `DY_REF, DX_REF, DY_CURVE, FZ0, LS_EXPY, FRICTION_LIMIT_ANGLE, CAMBER_GAIN...` | `tyreCompounds.*.modelData` |
| `tyres.ini` | `[THERMAL_*] PERFORMANCE_CURVE, SURFACE_TRANSFER, CORE_TRANSFER` | `tyreCompounds.*.thermalData` |
| `tyres.ini` | `PRESSURE_STATIC, PRESSURE_IDEAL, PRESSURE_D_GAIN` | `tyreCompounds.*.pressureData` |
| `tyres.ini` | `WEAR_CURVE` (`.lut`) | `tyreCompounds.*.wear.curve` |
| `electronics.ini` | `[ABS]`, `[TRACTION_CONTROL]` | `electronics`, `tcMinSpeedMs` |

**Quando o `data.acd` é fechado**, monte o carro com números públicos:
- ficha técnica do fabricante: massa, potência e torque, relações de marcha, entre-eixos, bitolas, pneus;
- regulamento da categoria;
- telemetria e onboards publicados.

Comece de um perfil parecido (o LC26 para monopostos; para GT, ajuste massa, aero e pneus) e calibre com a seção 4.

### 3.3 Escolher o carro no jogo

```bash
MONZAIRE_CAR=meucarro ./target/release/monzaire
```

O modelo 3D vem de `cars/<id>/`. O jogo usa o primeiro carro importado que encontrar. Use o mesmo id no modelo e no
perfil.

---

## 4. Validar contra o carro de verdade

1. Junte os números reais do carro em `sim-js/tests/refs/meucarro.json`. O formato é o mesmo de `lc26.json`:
   - `t100`, `t200`: tempos de 0–100 e 0–200 km/h, em s;
   - `vmaxKmh`;
   - `brake200m`, `brake300m`: distâncias de frenagem, em m;
   - `peakBrakeG`;
   - `latG`: g lateral em regime a 90/180/250 km/h.

   Fontes: testes de revista, telemetria pública, dados da categoria. Registre a fonte no campo `note`.
2. Rode:
   ```bash
   cd sim-js && MONZAIRE_CAR=meucarro npm run realism
   ```
   O teste acelera, freia e faz curvas em regime numa pista plana. Ele imprime cada medida ao lado da real, com a
   diferença em %.
3. Ajuste uma coisa por vez e rode de novo:

   | Sintoma | Mexa em |
   |---|---|
   | aceleração baixa a baixa velocidade | tração: `modelData` (DX_REF), diferencial, relações curtas |
   | aceleração baixa a alta velocidade | `powerCurve`, `aero.drag` |
   | velocidade final errada | `aero.drag` (CdA), última marcha, limitador |
   | frena longo demais | `brakes.maxTorqueNm`, DX_REF dos pneus |
   | pouco g lateral a baixa velocidade | grip mecânico: DY_REF, `LS_EXPY`, cambagem |
   | pouco g lateral a alta velocidade | downforce: CL das asas e do assoalho |
   | sai de frente / de traseira | balanço aero (zonas das asas), ARB, molas, diferencial |

4. Por fim, dirija. Os números fecham as médias; o comportamento quem fecha é você:
   - transferência de peso na frenagem,
   - o carro rodando no limite,
   - zebras,
   - pneu frio e pneu gasto.

**Onde o LC26 está hoje** (pista plana, densidade do ar da RISE):

| Medida | LC26 | Real (aprox.) |
|---|---|---|
| 0–100 km/h | 2,70 s | 2,6 s |
| 0–200 km/h | 5,08 s | 4,8 s |
| 200→0 km/h | 56,8 m | 52 m |
| 300→0 km/h | 100,9 m | 105 m |
| Pico de frenagem | 5,5 g | ~5 g |
| Lateral a 90 km/h | 2,07 g | ~2,4 g |
| Lateral a 180 km/h | 3,18 g | ~3,6 g |
| Lateral a 250 km/h | 4,30 g | ~4,3 g |

A velocidade final na pista plana fica em 294 km/h, porque lá não há zona de modo reta e a bateria se esgota. Em
circuito, com o modo X liberado nas retas, o carro vai mais rápido.

---

## 5. Pista

Uma pista já convertida no LibreCorsa (um mod importado lá) traz `track_data.json` (traçado, larguras, zebras, zonas)
e um GLB com o visual e as colisões (`Track_Collider_Road`, `Track_Collider_Wall_*`).

```bash
node tools/import_track.mjs --id sebring --data ~/Documents/LibreCorsa/mods/<mod>/<pista>/track_data.json
```

```bash
MONZAIRE_TRACK=sebring ./target/release/monzaire
```

- `MONZAIRE_TRACK` sem valor abre a Sebring, se ela estiver importada. `MONZAIRE_TRACK=rise` volta para a RISE.
- A física anda sobre as malhas de colisão do GLB. O jogo desenha o GLB e esconde os nós de física.

**Testar toda pista nova:**
1. Dê uma volta inteira, com o autopilot (P) ou dirigindo.
2. Olhe retas, curvas, pit lane, arquibancadas, largada, luz e sombras, texturas faltando, transparência (grades,
   árvores), objetos flutuando, zebras e muros.
3. Corrija o que estiver errado e converta de novo.

---

## 6. DualSense

Funciona sozinho com o controle no **USB**:

- **Gatilhos adaptativos.** O L2 endurece como um pedal de freio e vibra no ABS ou no travamento. O R2 vibra no
  patinar e no controle de tração.
- **Luzes.** Os LEDs de jogador viram luzes de troca de marcha e piscam no ponto de troca. A lightbar vai de verde
  a vermelho com o giro e pisca azul no limite. O LED do microfone acende no boost.
- **Hápticos HD.** Pelo áudio USB do controle, canais 3 e 4: zebra de cada lado, asfalto e ondulações, travamento,
  patinar, arrasto e escorregar, impactos, motor e a pancada da troca de marcha.

No Bluetooth, os gatilhos e as luzes funcionam e a vibração usa o modo "rumble" (sem hápticos HD).

A lógica é a do LibreCorsa (`dualsense-feedback.ts`). As intensidades do Monzaire estão em `MONZAIRE_DUALSENSE`, em
`sim-js/src/monzaire/dualsense-node.ts`.
