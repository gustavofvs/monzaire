# Auditoria da física do Monzaire

Dezembro de 2026. Fase 1 do plano de evolução da física: diagnóstico antes de mudar qualquer coisa. Os números deste
documento foram medidos com `npm run scenarios` e `npm run realism` (em `sim-js/`), com o *harness* de tempo
`simbench.cjs` na pista de Sebring e com scripts de depuração descritos em cada seção. Nada aqui foi estimado sem dizer
que é estimativa.

## 1. Resumo

A física do Monzaire não é um modelo de arcade. É a física do LibreCorsa (MIT, commit 70b4bf7fb), um corpo rígido de
6 graus de liberdade com quatro massas não suspensas próprias, pneu de escovas (Fiala) com escorregamento combinado,
cinemática 3D de duplo A, trem de força resolvido como restrições, mapa aerodinâmico por altura de rodagem e um modelo
térmico de pneu e freio em várias camadas. O passo de integração é fixo (500 Hz com 4 subpassos, 2 kHz efetivos), e o
resultado é determinístico e praticamente independente da taxa de quadros do jogo (seção 4).

Os problemas reais estão em três lugares, nesta ordem de gravidade:

1. **Parâmetros dos carros do Monzaire.** O LMH 499 e o SR3 XXR são o protótipo LMDh do LibreCorsa com alguns números
   trocados. No SR3, a suspensão (molas, terceira mola, barras, amortecedores, batentes), os pneus e as dobradiças da
   suspensão continuam os de um carro de 1110 kg com 2,5 vezes mais *downforce*: a frequência de rodagem dianteira
   calculada fica perto de 7 Hz (o LMDh roda a 5,4 Hz) e a divisão frente/trás fica invertida. O pneu é o *slick* do
   LMDh com carga de referência de 3,5 kN num carro que apoia cerca de 1,8 kN por roda. A curva de potência era uma
   forma estimada, embora o próprio mod traga a curva de torque em texto aberto (`ui/ui_car.json`).
2. **Fatores de calibração empíricos.** Há multiplicadores ajustados para bater números de referência, com explicação
   escrita, mas sem modelo físico por trás. O mais visível é `LATERAL_GRIP = 1.10` (o pneu agarra 10 % mais de lado que
   na frenagem porque o modelo de escovas precisou disso para dar a aderência lateral filmada). Há também perdas fixas
   de aderência por granulação, bolhas, sujeira e *flat spot* (`0.08`, `0.12`, `0.18`, `0.05` em
   `VehiclePhysics.substep`). Nenhum deles é uma força falsa; são ajustes de escala que precisam de dados para serem
   trocados por modelo.
3. **Entrada e latência, não a física.** A física é de passo fixo, mas o jogo amostra os pedais e o volante uma vez por
   quadro e a física roda num processo separado, um quadro atrás. Se um quadro passa de 0,1 s, o tempo excedente é
   descartado (o carro fica em câmera lenta, não instável).

Não foi encontrada nenhuma força artificial de estabilidade (amortecimento de guinada, “mão invisível”, limite de
ângulo de deriva). A assistência de volante do *gamepad* (`SteeringAssist`) é um filtro de entrada, desligável no menu
(`steeringAssist`), e não toca nas forças.

## 2. Arquitetura e fluxo de dados

```
Bevy (game/src, Rust)                       Node (sim-js/lc_sim.cjs)
 lc_sim.rs  ── "S dt thr brk stick ..." ──▶  server.cjs ─▶ entry.ts step()
            ◀── linha de números (pose,         F12026CarSim.step  (acumulador de controle, 2 ms)
                rodas, pneus, áudio)              └▶ VehiclePhysics.step (acumulador fixo, 2 ms)
                                                       └▶ outerStep × n ─▶ substep × 4  (h = 0,5 ms)
                                                  AiOpponentField.update(dt)  (9 carros, física "lite")
```

- O jogo só desenha e manda entradas. Desde 5e4814a, `step_ahead` nunca segura o quadro: se a física ainda não
  respondeu, desenha a última pose extrapolada pela velocidade e acumula o tempo devido (`owed`) para o próximo passo.
- O passo que sai é `min(owed, 0,1 s)`. O LibreCorsa também limita: `F12026CarSim` a 0,25 s e `VehiclePhysics` a 0,1 s.
  O excedente é perdido, não integrado.
- Ordem das rodas: há **três** convenções vivas. `VehiclePhysics.wheels` é LF, RF, LR, RR; `F12026CarSim.wheels` é FR,
  FL, RR, RL (mapa `VF_ORDER = [1, 0, 3, 2]`); a telemetria e o jogo são FL, FR, RL, RR (o Rust usa `i ^ 1`). Está
  consistente hoje, mas qualquer campo novo na linha do `step` precisa saber de qual ordem vem.

## 3. Unidades e sistemas de coordenadas

- SI em todo o núcleo: m, kg, s, N, N·m, rad (graus só em tabelas de dados e na telemetria, com sufixo `Deg`), °C para
  temperatura, psi para pressão de pneu (unidade dos dados de origem; convertida onde entra em força), km/h só em
  limites de regras e na telemetria.
- Eixos do corpo: +Z para a frente, +Y para cima, +X para a **esquerda** (o lado direito é −X). Mundo com Y para cima,
  como o three.js. Volante normalizado: + = direita na entrada, mas o ângulo de comando é `−steer · maxSteerRad`.
- Ângulo de deriva e escorregamento: `tanSlipAngle` e `slipRatio` são estados com comprimento de relaxação, não valores
  instantâneos.

Risco: os sinais (X para a esquerda, volante invertido) são a principal fonte de erro ao portar algo de fora; cada
módulo novo deve declarar o sinal no comentário, como o código já faz.

## 4. Numérica

### Integração

- Corpo: Euler semi-implícito (simplético): velocidade, depois posição; Euler das rotações no referencial do corpo com
  a inércia diagonal e o momento angular das rodas (precessão giroscópica); quatérnio integrado em primeira ordem e
  renormalizado a cada subpasso.
- Massas não suspensas: cada cubo tem seu próprio grau de liberdade vertical, integrado da mesma forma. O amortecimento
  do batente é limitado a `0,35 · m_ns / h` para o passo explícito não divergir.
- Massa horizontal = massa total; massa vertical do corpo = massa suspensa (os cubos são integrados à parte). É
  consistente com cubos que acompanham o chassi no plano.
- Estados de pneu (`slipRatio`, `tanSlipAngle`): equação de relaxação de primeira ordem resolvida de forma implícita em
  |vx|, estável também parado.
- Trem de força: motor, embreagem, diferencial autoblocante de rampas e freios como restrições de velocidade com
  impulsos sequenciais (8 iterações), limitados à capacidade de torque de cada elemento.
- Muros: impulso com restituição 0,2 e atrito 0,5.

### Frequências

| Camada | Taxa |
| --- | --- |
| `VehiclePhysics.outerStep` (câmbio, turbo, térmica) | 500 Hz |
| `substep` (pneus, suspensão, trem de força, aero) | 2 kHz (h = 0,5 ms) |
| Carros da IA perto do jogador | 500 Hz × 2 subpassos; consulta ao solo a cada 4 ms |
| Carros da IA longe (> 300 m) | 500 Hz × 1 subpasso; > 600 m: trilho cinemático, sem corpo rígido |
| Térmica dos carros da IA | 125 Hz |
| Entradas do jogador | uma vez por quadro do jogo |

### Independência de quadro (medida)

Um roteiro fixo de 8 s (acelera, ziguezague a 0,7 Hz, freia em curva) com o LMH 499, comparado com o mesmo roteiro com
entradas a 1 kHz:

| Quadros a | Posição final | Velocidade final |
| --- | --- | --- |
| 30 Hz | 2,2 m | 0,56 m/s |
| 60 Hz | 1,1 m | 0,55 m/s |
| 144 Hz | 0,20 m | 0,00 m/s |
| 240 Hz | 0,17 m | 0,00 m/s |
| 60 Hz com ±50 % de variação | 1,5 m | 0,59 m/s |

Com **as mesmas entradas** (amostradas a 60 Hz e mantidas) e só o quadro mudando, a diferença cai para 1 a 2 cm a 60 e
120 Hz e 14 cm a 600 Hz depois de 8 s de manobra, contra 240 Hz. Essa sobra vem da quantização em 2 ms do instante em
que uma entrada nova vale (o acumulador decide em que passo fixo ela cai) e da forma como a taxa de giro do volante é
repartida entre os passos de cada chamada. A física é independente do quadro; o que muda com o quadro é a amostragem
das entradas. Duas execuções iguais dão resultado idêntico bit a bit (determinístico).

### Estabilidade

- Proteções explícitas contra estado explodido (`stateIsSane`, `BLOWN_UP_SPEED_MS = 200`, `BLOWN_UP_SPIN_RADS = 40`).
- Limites (`clamp`) em `slipRatio` e `tanSlipAngle` (±5) e no ganho de câmber (0,6 a 1,1): proteções numéricas, não
  forças.
- Amortecimento de contato em baixa velocidade (`LOW_SPEED_DAMPING = 0,3`, abaixo de 4 m/s) para o carro parado não
  vibrar na mola do pneu. É um termo dissipativo dentro do círculo de atrito, desaparece acima de 4 m/s.

## 5. Subsistemas

### 5.1 Pneus (`VehiclePhysics.substep`, `brush-tyre.ts`)

Modelo: escovas (Fiala, Pacejka cap. 3.2.3) com pressão parabólica, zona de aderência e de deslizamento, escorregamento
combinado anisotrópico por norma-p e decaimento pós-pico C¹ (`F(u) = nível + (1 − nível) / (1 + 0,6 · v · (u − 1)²)`).
A família “fórmula mágica” também existe, usada por outros carros do LibreCorsa.

Dependências do μ de pico: carga (tabela ou lei de potência em torno de Fz0), temperatura por faixa (interna, meio,
externa: superfície, banda de rodagem e carcaça), pressão (lei do gás com a temperatura do gás), câmber (curva por
grau, com o carregamento de cada faixa), desgaste por faixa, histórico térmico, granulação, bolhas, sujeira, *flat
spot*, água (filme, aquaplanagem, WLF), superfície da pista e evolução da pista.

Também tem: comprimento de relaxação dependente da carga, trilho pneumático que cai até o limite, momento de
capotamento (Mx), torção da área de contato (torque de estacionamento), crescimento centrífugo do raio, raio rolante e
raio carregado separados.

Problemas:

- `LATERAL_GRIP = 1.10` no LMDh (e 1.131 no GT3): μ lateral 10 % acima do longitudinal por calibração. Pneus reais
  costumam ter μx igual ou um pouco acima de μy. É o maior fator de calibração do pneu.
- Perdas por estado da banda como fatores fixos (granulação 8 %, bolhas 12 %, sujeira 18 %, *flat spot* 5 % em
  `treadGrip` e `degradation`). Têm o sinal certo e magnitudes plausíveis, mas não vêm de um modelo.
- O pneu do LMH 499 é o *slick* do LMDh com Fz0 = 3,5 kN (`[est]` no próprio arquivo: os dados do fornecedor não são
  públicos). O do SR3 é o mesmo pneu em outro tamanho: com a lei de carga (expoente 0,82), a ~1,8 kN por roda ele dá
  cerca de 11 % mais μ do que a 3,5 kN, como um pneu de protótipo grande muito descarregado, não como o pneu do SR3.

Medido (LMH 499, curva estável a 120 km/h, tudo igual exceto o pneu):

| Pneu | Pico lateral | Gradiente de subesterço |
| --- | --- | --- |
| Quente e novo | 2,01 g | 0,42 °/g |
| Frio (20 °C em todas as camadas) | 1,53 g | 0,57 °/g |
| Gasto (85 % da banda) | 1,83 g | 0,46 °/g |

O piloto sente frio, quente e gasto: o efeito existe e tem tamanho de corrida.

### 5.2 Suspensão e geometria

Cinemática 3D de duplo A e tirante de direção resolvida a cada subpasso (câmber, convergência, Ackermann, *bump steer*,
centro de rolagem, anti-mergulho e anti-agachamento como trabalho virtual `F · dr/dz`, ganho de câmber, cáster, KPI,
*scrub*), relação de instalação pelo balancim (taxa × alavanca²), molas com mola auxiliar, terceira mola (*heave*) com
*packer*, batentes progressivos, batente de extensão, barras estabilizadoras, amortecedores de dois estágios por
rolagem, *heave* e arfagem, complacência de buchas (convergência e câmber sob força), torção do chassi.

Problemas:

- As dobradiças do LMDh são o “layout GT de *push-rod* do simulador `[est]`”, não as de um carro real. O LMH 499 e o SR3
  herdam esse layout; o SR3 troca as bitolas (`trackWidthFront/Rear`) sem mover as dobradiças.
- SR3: molas e amortecedores do LMDh num carro de 742 kg. Calculado dos dados: frente ≈ 265 kN/m por roda em *heave*
  sobre ≈ 139 kg suspensos por canto → ≈ 7 Hz; trás ≈ 245 kN/m sobre ≈ 196 kg → ≈ 5,6 Hz. O LMDh tem 5,4 / 4,9 Hz.
  Mais rígido na frente e mais alto que o carro de origem num carro com 40 % da *downforce*.

### 5.3 Dinâmica do veículo

Corpo rígido completo; transferência de carga emerge das forças nas áreas de contato e nos braços (não há fórmula de
transferência de carga em lugar nenhum, o que é o certo). O peso do combustível age no tanque, não no CG. Precessão das
rodas incluída.

Medido no LMH 499 (manobras ISO de `tests/lib/handling-tests.ts`, 160 km/h):

| Manobra | Resultado |
| --- | --- |
| Rampa de volante (ISO 4138) | 2,27 g, subesterço 0,48 °/g |
| Degrau de volante (ISO 7401) | T90 0,075 s, pico 0,158 s, *overshoot* 9 % |
| Seno 0,5 / 1 / 2 Hz | atraso de guinada 3 / 7 / 17°, ganho estável |
| Tirar o pé em curva (ISO 9816) | curvatura × 1,10, deriva máx. 1,0° |
| Frear em curva (ISO 7975) | curvatura × 1,40, deriva máx. 0,9° |
| Acelerar na saída (90 km/h) | curvatura × 1,00, deriva máx. 2,2° |

O carro rotaciona ao frear em curva e ao tirar o pé (como deve), sem rodar. Sobresterço por tirar o pé e por potência
existem, mas pequenos neste carro (tração integral acima de 190 km/h, pneus iguais nos dois eixos).

### 5.4 Motor e transmissão

Curva de potência por rpm (tabela), curva de freio-motor, inércia do motor, resposta de torque (subida/descida),
turbo com *spool* dependente do fluxo de escape e *anti-lag*, embreagem com janela automática, câmbio sequencial com
tempo de troca e corte, autoblocante de rampas com pré-carga e mapas (entrada / meio / saída), semieixos complacentes,
eficiência fixa do câmbio, líquido de arrefecimento com redução de potência acima de 112 °C, híbrido (ERS) e motor
dianteiro do LMH acima de 190 km/h.

Problemas: eficiência de transmissão é um número só (sem perda dependente de carga e rotação); a curva do SR3 era
estimada embora o mod publique a sua (`ui_car.json`: 186,5 N·m de 7500 a 8000 rpm, 172,8 kW a 10 000 rpm).

### 5.5 Aerodinâmica

Mapa por altura de rodagem dianteira e traseira (CL·A, CD·A e balanço), com sensibilidade a rolagem e guinada (tabelas),
asas com curva por ângulo de ataque (inclui a arfagem do carro), centro de pressão do arrasto acima do CG (gera arfagem),
força lateral, vento, densidade do ar, esteira de outro carro (`setAeroWakeState`: menos *downforce* e menos arrasto
atrás de outro carro), atraso de primeira ordem na resposta aerodinâmica.

Problema: no SR3 a aerodinâmica é a do LMDh escalada (40 % da *downforce*, 65 % do arrasto, asas a 82 % da distância) —
estimativa declarada.

### 5.6 Freios

Pressão hidráulica com atraso de 12 a 18 ms, *brake-by-wire* traseiro onde existe, torque por coeficiente da pastilha
dependente da temperatura, disco de duas camadas (superfície e núcleo), ABS de três fases por roda (alívio, manutenção,
reaplicação) referenciado ao pico de escorregamento real de cada roda.

Medido (LMH 499, sem ajudas):

| Frenagem | 200→0 | 300→0 |
| --- | --- | --- |
| Pedal cheio, rodas travam (a 194 e 250 km/h) | 93,6 m | 168,2 m |
| Melhor pedal fixo (varredura de 0,30 a 1,00) | 83,5 m (pedal 0,70) | 159,7 m (pedal 0,80) |
| ABS do *preset* semi-pro | 88,9 m | — |
| Referência aproximada do 499P | 75 m | 160 m |

Travado, a roda dianteira dá Fx/Fz ≈ 1,06 contra ≈ 1,6 no pico: a perda por travamento está presente. A 300 km/h o
carro bate a referência; a 200 km/h para 11 % mais longe no melhor pedal — falta aderência ou *downforce* a média
velocidade, ou a referência (“~3 g”) está otimista; os dados não bastam para decidir. O ABS para 6 % mais longe que o
melhor pedal fixo, nos dois carros (SR3: 94,6 m contra 89,4 m): o ABS de um carro de corrida deveria empatar ou ganhar
de um pedal fixo. É calibração do controlador (margem de escorregamento, níveis), não da física do pneu.

Observação de método: o “pico de frenagem” de `npm run realism` é Δv/Δt de um único passo de 8 ms (4,18 g no LMH).
Isso é ruído; o número físico é a média de 100 ms de `npm run scenarios`.

### 5.7 Superfície da pista

Colisores da pista separados da malha visual (`TrackColliderQuery`), superfícies marcadas no GLB (`userData.surface`,
`grip`), textura fina da pista sob a área de contato, perfis de laje de concreto, atrito por superfície molhada,
arrasto de solo solto (grama, brita) fora do círculo de atrito do pneu, golpe de zebra (`kerbHit`), sujeira no pneu ao
sair da pista, evolução da pista (borracha).

Sebring hoje marca `road`, `runoff`, `grass` e `kerb`; há material `Gravel` na malha visual mas nenhuma superfície
`gravel` marcada, então caixas de brita leem como o que estiver embaixo.

### 5.8 Eletrônica e ajudas

TC de dois canais, ABS, mapas de motor e diferencial, limitador de *pit*, autopiloto (IA). O *preset* “pro” desliga
TC e ABS; os testes de física rodam nele.

## 6. CPU e alocações

| Medida | Valor |
| --- | --- |
| Carro do jogador, quadro de 1/60 s (33 subpassos) | 0,6 a 1,1 ms (≈ 20 a 33 µs por subpasso) |
| 9 carros da IA, mesmo quadro | 2,8 a 3,7 ms (≈ 0,4 ms por carro, física "lite") |
| Passo + quadro de corrida, Sebring, 9 IA | média 4,05 ms, p95 7,1 ms, pior 27,7 ms |
| `telemetryJson()` (HUD) | 0,03 ms, ≈ 5,3 kB por quadro |
| Coleta de lixo, sozinho, 1200 quadros | 61 coletas, 10,6 ms no total, pior pausa 1,1 ms |
| Coleta de lixo, 9 IA, 1200 quadros | 266 coletas, 58 ms no total, pior pausa 3,4 ms |

O núcleo usa vetores e arrays de rascunho no nível do módulo e não aloca no subpasso. As alocações por quadro vêm da
camada de cima (montagem da linha do `step` com *spread*, `raceFrame()` com `map`, JSON do HUD) e da IA. O custo cresce
com o dt de cada chamada (mais passos fixos), e a IA custa cerca de três vezes o carro do jogador. O pior caso de 27,7 ms
não é coleta de lixo (pausa máxima 3,4 ms): candidato a planejamento da IA ou desotimização do JIT; ainda não medido.

## 7. Cálculos duplicados e inconsistências

- `tyrePeakMu` é avaliado duas vezes por roda e subpasso (x e y) com a mesma interpolação de carga; barato, mas é o
  tipo de coisa que cresce.
- O pneu aparece também em modelos de planejamento separados (`speedProfile`: μ lateral, μ longitudinal, força máxima
  de freio) usados pela IA e pelos pontos de frenagem. São cópias resumidas do pneu e do freio: quando o pneu muda,
  precisam ser recalibradas à mão (o `Lc26Sim.ts` já mostra isso acontecendo: “μ 1,4 nos freios planeja 2 a 5 % mais
  longo”). No SR3, `muLat: 1.3` e `muLong: 1.25` no planejamento não batem com o pneu que ele realmente usa.
- `padLateralMu` e `understeerRadPerMs2` nos perfis: números medidos na pista de teste e gravados à mão para o
  autopiloto. Ficam velhos a cada mudança de pneu ou suspensão.
- Três ordens de rodas (seção 2).

## 8. Dependências entre subsistemas

```
temperatura ─┬─▶ pressão (gás) ─▶ rigidez vertical, área de contato, μ
             ├─▶ μ por faixa ─────────────────────────────────────────┐
desgaste ────┤                                                         ├─▶ força do pneu ─▶ corpo
câmber ◀── cinemática ◀── curso ◀── forças nos braços ◀────────────────┘        │
carga ◀── suspensão ◀── aero (altura de rodagem, arfagem) ◀── atitude do corpo ◀┘
escorregamento ◀── trem de força / freios (restrições) ◀── torque do pneu
```

Tudo é resolvido no mesmo subpasso, na ordem cinemática → suspensão → pneus → trem de força → aero → integração. A aero
usa as alturas do subpasso corrente e as forças de pneu usam o câmber do subpasso corrente (sem atraso artificial de
um quadro). A térmica roda a 500 Hz, fora do subpasso, o que é adequado (constantes de tempo de segundos).

## 9. Lista de problemas, por prioridade

| # | Problema | Onde | Impacto | Tipo |
| --- | --- | --- | --- | --- |
| 1 | ~~Suspensão do SR3 é a do LMDh (≈ 7 Hz na frente, divisão invertida)~~ corrigido | `monzaire/cars/sr3-xxr.ts` | Alto no SR3 | Parâmetro herdado |
| 2 | Pneu do SR3 e do LMH é o do LMDh, Fz0 3,5 kN | idem, `lmh-499.ts` | Alto | Parâmetro estimado |
| 3 | ~~Curva de potência do SR3 estimada com dado disponível no mod~~ corrigido | `sr3-xxr.ts` | Médio | Parâmetro |
| 4 | `LATERAL_GRIP` 1,10 / 1,131 | `LcLmdhConfig.ts`, GT3 | Médio | Calibração |
| 5 | Perdas fixas de granulação, bolhas, sujeira, *flat spot* | `VehiclePhysics.substep` | Baixo | Calibração |
| 6 | Modelos de planejamento (`speedProfile`, `padLateralMu`) fora de sincronia com o pneu | perfis | Médio (IA) | Duplicação |
| 7 | Entradas amostradas por quadro, 1 quadro de latência, tempo > 0,1 s descartado | `lc_sim.rs`, acumuladores | Médio (sensação) | Arquitetura |
| 8 | Brita não marcada em Sebring | `track.glb` | Baixo | Dado da pista |
| 9 | Eficiência de transmissão constante | trem de força | Baixo | Simplificação |
| 10 | Dobradiças da suspensão `[est]` em todos os protótipos | `LcLmdhConfig.ts` | Médio | Parâmetro estimado |
| 11 | ABS para 6 % mais longe que o melhor pedal fixo | `brake-hydraulics.ts`, níveis | Médio | Controlador |
| 12 | LMH custa ≈ 3 vezes o SR3 por quadro (0,98 contra 0,35 ms) | trem de força AWD / freio | Baixo | CPU, não medido por partes |

## 10. O que não dá para validar com o que existe

- Pneus: nenhum dado de fornecedor (Michelin, Goodyear, Avon) é público para esses carros. O `data.acd` do SR3 está
  criptografado e não será aberto; o único dado legível do mod é `ui/ui_car.json` (massa, potência, curva de torque).
- Referências de desempenho do 499P (`tests/refs/lmh-499.json`) são aproximadas, de declarações de equipe e vídeo.
- Frequências e amortecimento reais do SR3: sem dado público.

## 11. Plano de evolução

Um subsistema de cada vez, cada um com: inspeção, equações e unidades, implementação, `npm run scenarios` antes e depois,
custo de CPU, documentação neste diretório.

1. **Feito nesta rodada** (ver `FISICA-EVOLUCAO.md`): bateria de cenários automáticos (`sim-js/tests/scenarios.ts`,
   `npm run scenarios`); curva de potência do SR3 a partir de `ui_car.json`; suspensão do SR3 re-escalada pela massa
   suspensa de cada eixo.
2. ABS: medir por que perde 6 % para o pedal fixo e corrigir o controlador.
3. Pneu: separar `LATERAL_GRIP` em anisotropia de rigidez (já existe `longStiffnessMult`) e μ, com teste de elipse de
   atrito; dar ao SR3 um Fz0 coerente com a carga dele.
4. Recalcular automaticamente `speedProfile`, `padLateralMu` e `understeerRadPerMs2` a partir da pista de teste, em vez
   de números gravados à mão.
5. Telemetria por roda completa na linha do `step` (Fx, Fy, Fz, ângulos, temperaturas, curso, câmber, convergência),
   acrescentando campos no fim, sem reordenar.
6. Entrada: carimbar o tempo de cada amostra de entrada no Rust e mandá-las todas, para a física aplicar cada uma no
   passo fixo certo, em vez de uma por quadro.
