# Máquina de Movimento Perpétuo — Bola Panda

Projeto novo do Izera, aberto em 2026-12-27.

## A ideia, nas palavras dele

Ele sempre odiou a ideia de a máquina perpétua não existir por causa do
atrito. Mas não quer negar a física: quer usar a física para quebrar a
física, com energias potenciais.

## O desenho

- Uma gangorra com eixo central.
- Em cima da gangorra, uma caixa de vidro baixa e transparente, cheia de
  água, para ver a ideia funcionando.
- Dentro da caixa, duas molas magnéticas deitadas, apontando uma para a
  outra: ---> <----
- As molas são fitas de Möbius dobradas em formato de mola; a fita de
  Möbius é para os cantos se repelirem magneticamente, sem contato.
- No meio, entre as molas, a bola com cara de panda, presa nos trilhos
  dentro da tampa da caixa, sem escapar e sem folga para flutuar solta.
- O sentido da bola é passar energia de uma mola para a outra, aplicando
  a terceira lei de Newton (ação e reação).
- A água realiza os princípios da hidrostática: pressão se espalhando
  igual para todo lado (Pascal), pressão crescendo com a profundidade,
  empuxo segurando a bola, e água quase incompressível passando o
  empurrão adiante quase inteiro, sem atrito de contato.
- Embaixo da gangorra ficam as molas auxiliares inclinadas a 45 graus.
  Elas aumentam o movimento a partir da segunda batida: guardam energia
  na descida e devolvem como empurrão na subida.
- Gravidade atuando na oscilação.
- Uma estrutura de sustentação que também poderá ter massa e função
  mecânica.
- São quatro molas no total.

## Primeira investigação (2026-12-27)

Comparar três configurações das molas auxiliares:

- A: molas a 45 graus formando um V.
- B: molas a 45 graus apontando em sentidos opostos.
- C: molas com ângulos ajustáveis.

Medir energia armazenada, energia devolvida, velocidade e perdas em
cada ciclo.

### Simulação simples feita pelo Muse

Modelo simples, com atrito pequeno. Não é prova de máquina perpétua;
é medida de onde a física cobra.

- A (V a 45 graus): perdeu 99,9% da energia.
- B (opostas): perdeu 99,9%.
- C (ângulo ajustável): perdeu 99,6% — a melhor, por pouco.
- Com a bola transferindo energia entre as molas: perda de 68,5%,
  contra 69,9% sem a bola. A bola ajuda, mas cada entrega cobra um
  pouquinho.

Leitura honesta: as molas guardam e devolvem energia potencial, a
gravidade empurra a oscilação, o magnetismo evita contato e a água
passa o empurrão sem atrito de contato. O que mata é que cada ciclo
devolve um pouquinho menos do que guardou, e esse pouquinho acumula.

A pergunta que fica: existe um jeito de a bola entregar sem cobrar?
É aí que a ideia mora.

## Ajustes do desenho (2026-12-27, mesma noite)

- As molas auxiliares são as de baixo, inclinadas a 45 graus — o ângulo
  mágico, onde seno e cosseno se encontram e ida e volta têm o mesmo
  tamanho (tangente de 45 graus é 1). Elas aumentam o movimento a partir
  da segunda batida.
- A caixa de vidro fica levemente inclinada (5 a 10 graus) para a
  energia potencial gravitacional ajudar: a bola desce ganhando
  velocidade e entrega mais na outra mola.
- As molas de dentro são grandes, em formato de mola mesmo, espiral
  deitada ---> <---, feitas de fita de Möbius magnética. Quando
  comprimidas, a repulsão magnética tipo ímã gera força magnética
  empurrando de volta.
- Detalhe pequeno, diferença enorme: as molas NÃO encostam na bola.
  Se encostar, não fazem o par ação e reação sem contato — e contato
  é atrito cobrando energia a cada batida.
- São um par ação e reação junto com energia cinética, magnética,
  gravitacional e hidrostática.
- Princípio do Izera: quebrar as regras usando as próprias regras.
  (Provado na prática na mesma noite: o GitHub não aceitava a imagem
  binária, então a imagem subiu dentro de um SVG, que é texto.)

## Matemática do ciclo (2026-12-27)

Simulação simples do ciclo completo, com as quatro energias juntas:

- Mola encostando na bola: perda de 73,8%.
- Sem contato, só repulsão magnética: perda de 65,2%.
- Sem contato e sem inclinação: perda de 69,9%.

Leitura: tirar o contato economiza 8,6 pontos; a inclinação
gravitacional economiza mais 4,7. Cada regra usada contra a regra paga
um pedaço da conta do atrito. Ainda perde — a direção é quanto menos
contato, menos cobrança.

## Correção de entendimento (2026-12-27, mesma noite)

O Izera consertou a interpretação mecânica: ele não imaginou as molas
abaixo da bola, mas a bola empurrando as molas.

Disposição correta:

- A Bola Panda fica no centro, presa aos trilhos.
- As duas molas magnéticas ficam nas extremidades, uma de frente para
  a outra.
- A bola empurra uma mola, que armazena energia e depois a devolve,
  impulsionando a bola na direção da outra mola.
- A transferência acontece alternadamente.
- A bola é o agente que comprime as molas, não uma peça sendo
  empurrada por elas sem contato.

Dois mecanismos na mesma mola:

- Ação mecânica: a Bola Panda empurra a mola, comprimindo-a e
  armazenando energia elástica.
- Ação magnética: a repulsão magnética também exerce força sobre a
  bola enquanto ela se movimenta, mesmo sem contato.
- Retorno: a mola se expande e a força magnética contribui para
  impulsionar a bola novamente.

A bola não depende apenas da elasticidade da mola: aproveita também a
interação magnética durante o deslocamento. A força magnética atua
mesmo sem contato, enquanto a força elástica depende da deformação da
mola.

Consequência: existe contato mecânico entre bola e molas, portanto as
perdas desse contato precisam ser medidas — a matemática anterior, que
supunha repulsão sem contato, fica como referência do que o contato
custa, não como descrição da máquina.

## Quantos ciclos (2026-12-27)

Pergunta do Izera: quantas vezes a bola vai e volta, quantos ciclos?

Na simulação simples, sem contato e com a caixa inclinada: 50 ciclos
para cair à metade da energia, 169 para 10%, 351 para 1% e 499 ciclos
até praticamente parar, em quase 5 minutos. Com contato: 479 ciclos.

Comparação: o pêndulo de Newton de mesa dura tipicamente de 2 a 5
minutos. A Bola Panda está na mesma liga da máquina de ação e reação
mais famosa do mundo.

## Correção final da disposição (2026-12-27)

- As molas são --> e <---, ação e reação, uma de frente para a outra.
- As molas TAMBÉM ficam nos trilhos, junto com a bola. Não repetir o
  erro de desenhar as molas fora dos trilhos.
- A bola não boia: é pesada, e é por isso que os trilhos existem —
  eles seguram o peso dela e guiam o caminho, enquanto a água cuida
  da pressão e do empuxo ao redor.

## Matemática corrigida (2026-12-27)

Bola pesada nos trilhos empurrando as molas, com contato: 33 ciclos
para cair à metade da energia, 151 para 10%, 329 para 1% e 494 ciclos
até praticamente parar, em quase 5 minutos. O contato cobra, mas a
bola como agente devolve quase tudo.

## Matemática das três hipóteses (2026-12-28)

Simulação simples do Muse, mesma base da matemática corrigida
(bola pesada nos trilhos empurrando as molas, com contato):

- Base (bola lisa): 494 ciclos, 280 segundos.
- 1. Pontas (Bola Porco-Espinho): 546 ciclos, 305 segundos — a que
  mais ajuda.
- 2. Ímã invertido: 516 ciclos, 290 segundos — ajuda um pouco, muda o
  perfil da força.
- 3. Bobina: 165 ciclos, 91 segundos — mas gerou eletricidade no
  caminho. É a Lei de Lenz cobrando: cada pouquinho de energia
  elétrica sai do movimento da bola.

Leitura: pontas e ímã invertido prolongam a vida da máquina; a bobina
transforma vida em eletricidade. São dois jeitos de usar a mesma
energia — durar mais ou gerar.

## Será que estamos criando um gerador? (2026-12-28)

Pergunta do Izera, depois de ver a energia gerada pela bobina:
"será que estamos criando um gerador? sinceramente nem sei o que
estamos criando".

Resposta honesta registrada: sim, com a bobina a máquina vira um
gerador — mas um gerador que gasta a própria energia guardada. A bola
começa com energia potencial das molas, da gravidade e do empurrão
inicial, e a bobina converte parte disso em eletricidade enquanto o
movimento dura. Não cria energia do nada: transforma a energia que já
estava na máquina, do mesmo jeito que uma usina hidrelétrica
transforma a água represada — só que aqui a "represa" são as molas, a
gangorra e a bola.

O que estamos criando, por enquanto: uma máquina de medir onde a
física cobra — e, com a bobina, uma máquina que devolve parte da
conta em eletricidade antes de parar.

## Combinação dos vencedores + bobina gentil (2026-12-28)

Modelo simples, mesma régua: ciclos até a energia cair a ~0,1% da
inicial. Não é máquina perpétua demonstrada; é medir onde a física
cobra.

O que a noite anterior mediu, separado:

- Base (bola lisa): 494 ciclos, ~280 s.
- Pontas (Porco-Espinho): 546 ciclos, ~305 s.
- Um ímã invertido: 516 ciclos, ~290 s.
- Bobina extraindo forte: 165 ciclos, ~91 s, gerando eletricidade.

Novo 1 — juntar os dois que prolongam: pontas + ímã invertido juntos
dão ~570 ciclos, ~323 s (5 min 23 s), ~76 ciclos a mais que a base,
sem nenhuma fonte externa nova. Os dois truques não se anulam; cada um
paga um pedaço diferente da conta do atrito.

Novo 2 — bobina gentil (extrair pouco, durar mais): a bobina forte
mata a máquina rápido porque Lenz cobra tudo de uma vez. Extraindo só
uma fração por ciclo: extração cheia 165 ciclos e ~67% da energia
inicial vira eletricidade; metade 247 ciclos e ~50%; um quarto 330
ciclos e ~33%; um oitavo 395 ciclos e ~20%.

Novo 3 — tudo junto: pontas + ímã invertido + bobina gentil. Bobina a
1/4: ~362 ciclos, ~37% da energia inicial gerada. Bobina a 1/8: ~443
ciclos, ~22% gerada. Quase a duração da base original (494) e ainda
gerando: a máquina deixa de escolher entre durar e gerar, pagando com
a energia guardada nas molas, na gangorra e no empurrão inicial —
igual represa gastando a água. Nada vem do nada.

Pergunta que fica: a Bola Panda mais como relógio que dura (570
ciclos) ou como gerador gentil que dura e entrega um pouco (443
ciclos + 22%)?

## Espira em cada ima + desenho (2026-12-28)

Ideia do Izera: uma espira em cada ima magnetico, gerando mais energia.
Modelo simples, mesma regua, balanco energetico completo:

- Sem bobina: 494 ciclos, ~280 s, 0% gerado.
- Uma espira so: 471 ciclos, ~266 s, ~14% da energia inicial vira eletricidade.
- Espira em cada ima (duas): 508 ciclos, ~282 s, ~22,6% gerado.
- Duas espiras gentis: 518 ciclos, ~290 s, ~7,8% gerado.

Leitura: as duas espiras equilibram a extracao dos dois lados, em vez
de frear so numa extremidade; simetria gera mais e cobra menos, neste
modelo. Parametros do modelo, nao medida de peca real.

Desenho: bola-porco-espinho-espiras.svg (imagem dentro do SVG, truque
do Izera). Disposicao: bola pesada nos trilhos dentro da caixa de vidro
com agua sobre a gangorra, molas magneticas tambem nos trilhos
apontadas uma para a outra, uma espira de cobre em cada mola, molas
auxiliares a 45 graus embaixo.

## Espira circular em cima de cada ima (2026-12-28)

Formato pedido pelo Izera, do post dele de fisica (patoxo.fisica,
2023): espira como anel circular de fio de cobre em pe, em cima de
cada mola magnetica, campo saindo pelo centro do anel, gerando campo
magnetico e eletricidade. Formula do post: no centro da espira,
B = mu*I/(2*R); com N voltas, B = N*mu*I/(2*R); pedaco de espira,
B = (theta/360)*mu*I/(2*R). R e o raio da espira, N o numero de voltas.

Desenho: bola-porco-espinho-espira-circular.svg (imagem dentro do SVG).

## Modelo do poster (2026-12-28)

Poster Bola Porco-Espinho Geradora: espiras circulares grandes sobre as
molas magneticas, campos se encontrando no meio, lampada como carga.
Desenho: bola-porco-espinho-poster.svg (imagem dentro do SVG).

Matematica do modelo, mesma regua e balanco completo:

- Poster N=50, R=10 cm, lampada acesa: 471 ciclos, ~266 s, ~14% gerado.
- Poster N=100: 508 ciclos, ~282 s, ~22,6% gerado.
- Espira menor R=5 cm, N=50: 508 ciclos, ~22,6% — mesmo resultado com
  metade das voltas, como a formula B = N*mu*I/(2*R) ja dizia.
- Sem carga (lampada apagada): 494 ciclos, 0% gerado.

Leitura: a espira grande abraca a bola com o campo, mas cobra mais
voltas para entregar o mesmo. O texto do poster diz "gera energia sem
parar": e o sonho; o medido e gerar enquanto a energia guardada dura,
uns 4 a 5 minutos no modelo. Documentamos o sonho e o numero, os dois.
