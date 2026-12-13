# Evolução da física: registro das mudanças

Cada entrada segue o método do plano: problema, solução física com equações e unidades, implementação, medição antes
e depois (`npm run scenarios` em `sim-js/`), custo de CPU. O diagnóstico de partida está em `FISICA-AUDITORIA.md`.

## Como medir

```
cd sim-js
npm run scenarios                                   # LMH 499
MONZAIRE_CAR=sr3-xxr npm run scenarios              # outro carro
SCEN_OUT=antes.json SCEN_ONLY=straight,ride npm run scenarios
```

Grupos (`SCEN_ONLY`): `straight` (aceleração; frenagem travando, com ABS e com o melhor pedal fixo), `handling` (manobras
ISO 4138, 7401, 9816, 7975), `tyres` (curva estável com pneu quente, frio e gasto), `ride` (variação de carga do pneu e
aceleração vertical em reta sobre a textura da pista), `numerics` (independência de quadro e determinismo), `cpu`.

Notas de método:

- Tudo roda sem ajudas (*preset* “pro”), na pista plana de teste do LibreCorsa, exceto a linha “ABS”.
- A desaceleração de pico é a média de 100 ms. O pico de um passo de 8 ms (`npm run realism`) é ruído.
- A medida de CPU é a mais rápida de 5 rodadas de 200 quadros: outras sessões usando a máquina só somam tempo. Mesmo
  assim, compare só números tirados na mesma hora.

## 2026-12-13 — Bateria de cenários automáticos

`sim-js/tests/scenarios.ts`, `npm run scenarios`. Reaproveita as manobras ISO de `tests/lib/handling-tests.ts` e
acrescenta frenagem com média de 100 ms, travamento (primeira roda abaixo de −0,3 de escorregamento), melhor pedal fixo,
estado do pneu, rodagem, independência de quadro com as mesmas entradas e com entradas por quadro, determinismo e CPU.
Linha de base do LMH 499 e do SR3 em `FISICA-AUDITORIA.md`.

## 2026-12-13 — SR3 XXR: curva de potência do próprio mod

**Problema.** A curva de potência do SR3 era uma forma estimada (`[Radical, est shape]`), embora o mod publique a sua em
`ui/ui_car.json`, um JSON aberto ao lado do `data.acd` (que continua criptografado e não foi aberto).

**Física.** O arquivo dá torque T (N·m) por rotação n (rpm). Potência no virabrequim: P = T · ω = T · n · π / 30
(W). Ex.: 186,5 N·m a 7500 rpm → 146,5 kW; 165,1 N·m a 10 000 rpm → 172,8 kW (= 232 bhp, o número da Radical).

**Implementação.** `sim-js/src/monzaire/cars/sr3-xxr.ts`, tabela `POWER` com os pontos do arquivo de 500 a 10 500 rpm,
mantendo o corte de 400 rpm acima do limitador.

**Antes → depois.** 0-200 km/h 12,62 → 12,57 s; 0-100 km/h 3,67 s (a largada é limitada por tração, escorregamento de
pico 0,32). Diferença pequena porque a forma estimada já era próxima; agora é dado, não estimativa.

**CPU.** Nenhuma mudança (uma tabela).

## 2026-12-13 — SR3 XXR: suspensão re-escalada pela massa suspensa

**Problema.** O SR3 herdava molas, terceira mola, barras, batentes e amortecedores do protótipo LMDh de 1135 kg. No
SR3 (742 kg, 42 % na frente) isso dá, só com as molas:

| Eixo | Massa suspensa por canto | Taxa em *heave* por roda | Frequência | LMDh |
| --- | --- | --- | --- | --- |
| Frente | 139 kg | 265 N/mm | 6,95 Hz | 5,45 Hz |
| Trás | 196 kg | 245 N/mm | 5,63 Hz | 4,86 Hz |

Um carro com 40 % da *downforce* do LMDh rodava mais duro que ele, e com a frente mais dura que a traseira, o contrário
do carro de origem.

**Física.** Uma massa m sobre uma taxa k oscila a f = √(k/m) / 2π (Hz); um amortecedor c a amortece com
ζ = c / (2 √(k m)). Multiplicar k e c pelo mesmo fator m′/m mantém f e ζ, e também a deflexão estática e aerodinâmica
(m g / k), para a qual os *packers* e os batentes foram posicionados. O fator é por eixo:
m_eixo = M · fração_eixo − 2 · m_não_suspensa_canto. Frente: 277,6 / 452,7 = 0,613; trás: 392,4 / 525,2 = 0,747.

Não há dado público das taxas do SR3. A suposição explícita é que ele roda as mesmas frequências e fatores de
amortecimento do carro de origem (≈ 5,4 Hz na frente, 4,9 Hz atrás; ζ ≈ 0,50–0,72). Isso é derivado, não medido;
continua sendo a parte a trocar quando houver dado do carro real.

**Implementação.** `sr3-xxr.ts`: `RATE_SCALE` calculado das massas (nada digitado à mão), aplicado a mola, mola auxiliar,
terceira mola e seu *packer*, batente (taxa, progressão, batente duro, amortecimento) e barra de cada eixo, e aos quatro
modos de amortecedor (base, *heave*, rolagem, arfagem). Folgas e cursos ficam iguais.

**Verificação na simulação** (taxas lidas do carro montado, depois de assentar): frente 162 N/mm por roda em *heave* →
5,45 Hz, ζ 0,50; trás 183 N/mm → 4,86 Hz, ζ 0,54 — os mesmos do LMDh. Com a rigidez do pneu em série (288 e 318 N/mm),
4,35 e 3,87 Hz.

**Antes → depois** (SR3, `npm run scenarios`):

| Medida | Antes | Depois |
| --- | --- | --- |
| Variação de carga do pneu dianteiro em reta, 120 km/h | 14,1 % | 9,8 % |
| Variação de carga do pneu traseiro, 120 km/h | 8,7 % | 7,1 % |
| Aceleração vertical da carroceria, 120 km/h (RMS) | 0,024 g | 0,019 g |
| Variação de carga dianteira, 220 km/h | 8,1 % | 7,0 % |
| Degrau de volante: *overshoot* de guinada | 14,7 % | 12,8 % |
| Frear em curva: curvatura 1 s depois | × 1,06 | × 1,08 |
| Curva estável 160 km/h | 2,10 g | 2,11 g |
| 200→0 com ABS | 96,6 m | 94,6 m |
| Pneu frio / quente / gasto a 120 km/h | 1,49 / 1,92 / 1,77 g | 1,50 / 1,93 / 1,77 g |

O pneu do SR3 fica mais tempo em contato firme com a pista ondulada (menos variação de carga = mais aderência média em
pista irregular, como Sebring), o carro responde ao volante com menos *overshoot*, e nada mudou onde não devia (aderência
de pico no plano, estado do pneu, independência de quadro, determinismo).

**CPU.** 352 → 349 µs por quadro de 1/60 s (mesma hora, mesma máquina): sem mudança, só números.

**O que falta validar.** As frequências reais do SR3 e a rigidez vertical do pneu dele (o pneu ainda é o do LMDh em outro
tamanho). Sem dado público.
