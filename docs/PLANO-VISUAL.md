# Plano visual: Monzaire com cara de jogo AAA

Objetivo: carro e pista bonitos, um HUD minimalista e calmo, no espírito da interface do Claude, e uma garagem de verdade no menu, com o clima de NFS Heat, mas com arte própria.

## Por que hoje parece genérico

- **HUD:** são muitos blocos ao mesmo tempo (tempo, setores, lista, pneus, telemetria, pedais, mapa, altimetria, atalhos). Todos têm o mesmo peso, a mesma borda e o mesmo fundo, e nada tem hierarquia.
- **Menu:** o fundo é um espaço abstrato (tubos no preto), sem lugar nenhum. Uma garagem AAA tem chão de concreto, paredes, objetos, luz vindo de fontes reais e reflexos.
- **Carro:** a pintura é um material simples. Faltam verniz com "flake" metálico, reflexos do ambiente onde o carro está, sombra de contato e pós-processamento (gradação de cor, exposição automática, granulação leve).
- **Desempenho:** no Ultra o jogo cai para 30–35 FPS. Um jogo AAA precisa de 60 estáveis antes de ganhar mais efeitos.

## Fase 1: base de desempenho (antes de qualquer efeito)

1. Trocar o MSAA pelo TAA do Bevy (`TemporalAntiAliasing`). Fica mais nítido em movimento e é mais barato na tela retina.
2. Resolução interna ajustável (por exemplo 75% na retina), com nitidez de reescala.
3. Rivais com nível de detalhe: modelo completo até 60 m, modelo simplificado até 260 m e nada além disso.
4. Sombras: cascatas com distância ajustada à câmera do carro, e só o carro do jogador projetando sombra em alta resolução.
5. Medir com o diagnóstico de quadros do Bevy, procurando o que pesa por sistema, e fixar a meta: **60 FPS no "Alto" numa corrida com 10 carros**.

Pronto quando: a corrida em Sebring fica em 60 FPS no Alto, medido em três execuções.

## Fase 2: HUD minimalista

**Princípios:**
- **Pouco na tela.** Por padrão aparecem só três coisas:
  - embaixo, no centro: velocidade grande, marcha e uma linha fina de giro;
  - no canto superior esquerdo, em texto pequeno: posição e volta ("P4 · Volta 2/3");
  - no canto superior direito: tempo da volta, com o delta só quando houver referência.
- **O resto aparece só quando importa e depois some sozinho.** O tempo do setor fica 3 s ao cruzar a linha. A lista de pilotos aparece por alguns segundos quando você ganha ou perde posição. Pneus aparecem quando saem da janela de temperatura. Bandeiras surgem como uma faixa discreta.
- **Uma tecla (segurar Tab ou o touchpad)** mostra tudo: lista completa, pneus, telemetria e mapa.

**Visual:**
- **Tipografia:** números grandes em New York, a serifada do sistema da Apple, e rótulos pequenos em SF Pro com pouco peso. Os dois são lidos do sistema e não vão no repositório.
- **Cores:** texto em branco quente (não azulado), fundos de vidro escuro bem leves com cantos de 14–16 px, sem bordas fortes e uma única cor de destaque, quente e suave, usada só para o que é "seu" (sua linha na lista, seu melhor tempo).
- **Espaço:** respiro generoso, alinhamento a uma grade de 8 px e nenhum painel encostado em outro.
- **Movimento:** entradas e saídas com fade e um deslize curto (200–300 ms, desaceleração suave). Nada pisca e nada pulsa sem motivo.
- **Largada:** um número só, grande e serifado, no centro, que esmaece de um para o outro, com as cinco luzes como cinco pontos discretos acima.

Pronto quando: um print em reta, um em curva, um de largada e um de resultado leem bem em menos de um segundo, sem cobrir a pista.

## Fase 3: a garagem do menu

Uma garagem 3D de verdade, original, com o clima de oficina noturna:

- **Chão e paredes:** concreto polido com poças e marcas de pneu, refletindo as luzes (reflexos em espaço de tela do Bevy, `ScreenSpaceReflections`). Paredes de bloco e chapa, com um mural grafitado próprio do Monzaire na parede de fundo.
- **Luz:** painéis de LED no teto, tubos de neon em uma ou duas cores, uma placa "MONZAIRE" em neon e uma luz quente de bancada. A luz vem dessas fontes, não de um céu.
- **Objetos:** elevador de carro, pilhas de pneus, bancada com ferramentas, caixas e uma moto ou outro carro coberto ao fundo, desfocado.
- **Câmera:** profundidade de campo leve (fundo desfocado, carro nítido), movimentos lentos de câmera entre as abas e o carro girando no elevador na tela do Carro.

**Recursos:** texturas e HDRIs CC0 do Poly Haven ou do ambientCG e modelos CC0. Cada download será pedido antes, com nome, origem e tamanho. A geometria simples (paredes, chão, bancadas) pode ser gerada em código, sem baixar nada.

Pronto quando: um print do menu passaria por uma tela de jogo comercial.

## Fase 4: o carro bonito

- Pintura com verniz e "flake" metálico (`clearcoat`, mapa normal de flocos), cor rica e pouco rugosa.
- Um mapa de reflexo do próprio ambiente: a garagem no menu e o céu e a pista na corrida, renderizado em cubemap e atualizado devagar.
- Sombra de contato sob o carro (oclusão de ambiente em espaço de tela, SSAO).
- Pneus foscos, discos de freio que esquentam e vidros com reflexo.
- Pós-processamento: gradação de cor por cena, exposição automática, vinheta e granulação muito leves, bloom só no que passa do branco.

## Fase 5: pista

- Asfalto com marcas de borracha na trajetória, grama com variação e zebras nítidas.
- Hora do dia: pôr do sol e noite com as luzes da pista, como o clima noturno de NFS.
- Partículas leves: poeira ao sair da pista e fumaça de pneu.

## Fase 6: menus na mesma linguagem do HUD

Mesma tipografia, mesmas cores e mesmo movimento do HUD. Os blocos da tela principal ficam, mas mais finos e sóbrios.

## Ordem e verificação

1 → 2 → 3 → 4 → 5 → 6. Cada fase termina com prints em vários pontos (reta, curva, largada, menu, noite), conferidos contra o "pronto quando". Só depois a fase é enviada ao GitHub.

## Sobre a Unreal

Rever depois da fase 4. Se o Bevy não chegar no visual com essas técnicas, a migração vai para a UE5 (versão estável), mantendo a física do LibreCorsa como processo à parte. Isso exige reescrever menus, HUD, câmeras e corrida, e lembrar que o código AGPL não pode ser distribuído junto com a Unreal (uso pessoal tudo bem).

## Decisões que dependem de você

- Liberar downloads de texturas e HDRIs CC0 (Poly Haven ou ambientCG) para a garagem e a pintura. Cada arquivo será pedido antes, com nome, origem e tamanho.
- A cor de destaque do HUD: quente e suave (padrão do plano) ou outra.
- Começar pela fase 1 (desempenho), que é a recomendação, ou pular direto para o HUD.
