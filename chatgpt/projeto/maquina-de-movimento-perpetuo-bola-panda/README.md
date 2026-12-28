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


## Especificação visual consolidada — evitar interpretações erradas (2026-12-27)

Esta seção consolida as correções do desenho após comparar as versões de vídeo geradas. Ela deve prevalecer sobre imagens ou descrições anteriores que mostrem as molas em posições diferentes.

### 1. Duas molas magnéticas internas

- São duas molas helicoidais/espirais deitadas, grandes, feitas conceitualmente de fita de Möbius dobrada em formato de mola.
- Ficam uma em cada extremidade do percurso da Bola Panda, frente a frente.
- A orientação obrigatória é: `--->   <---`.
- Portanto, as extremidades ativas apontam para o centro, onde a bola se desloca.
- Não desenhar essas molas como duas barras retas, nem colocá-las abaixo da bola.
- As duas molas magnéticas também devem estar alinhadas e guiadas pelo conjunto de trilhos; não devem aparecer soltas fora do percurso.

### 2. Bola Panda e trilhos

- A Bola Panda fica entre as duas molas magnéticas.
- A bola é guiada e retida por trilhos inferiores e superiores: os trilhos de cima também são necessários, não apenas os de baixo.
- Os trilhos mantêm a bola na trajetória e impedem que ela escape, sem prensá-la nem bloquear seu movimento.
- A bola empurra fisicamente as molas quando chega a elas. Ao comprimi-las, transfere energia cinética para energia potencial elástica; quando as molas retornam, podem devolver parte dessa energia à bola.
- A interação magnética também exerce força sobre a bola durante o movimento, conforme a orientação dos ímãs. O efeito mecânico e o magnético devem ser representados como contribuições distintas, sem sugerir criação de energia.

### 3. Duas molas auxiliares da gangorra

- São componentes diferentes das duas molas magnéticas internas.
- Ficam embaixo da gangorra, inclinadas aproximadamente a 45 graus.
- Não devem ser confundidas com as molas horizontais internas nem desenhadas no lugar delas.

### 4. Caixa e água — decisão ainda em aberto

- A caixa sobre a gangorra deve ser baixa, com altura reduzida em relação às versões de vídeo que ficaram altas.
- Uma versão gerada apareceu completamente cheia de água. O usuário considerou que essa aparência poderia funcionar, mas ainda não decidiu se o tanque deve ficar totalmente cheio ou manter espaço de ar.
- Não tratar o preenchimento total de água como requisito definitivo. A escolha deve ser comparada experimentalmente, considerando arrasto viscoso, turbulência, empuxo e possíveis efeitos sobre o movimento da bola.

### 5. Instrução curta para futuras imagens e vídeos

Representar uma gangorra com uma caixa transparente baixa sobre ela. Dentro da caixa, uma Bola Panda pesada percorre um trilho horizontal, presa entre trilhos inferiores e superiores. Em cada extremidade do percurso há uma mola magnética helicoidal grande, deitada, alinhada aos trilhos e apontada para o centro: à esquerda `--->`, à direita `<---`. A bola fica no meio e empurra fisicamente as molas alternadamente; a interação magnética também atua enquanto a bola se move. Embaixo da gangorra há outras duas molas auxiliares inclinadas a 45 graus. Não substituir as molas helicoidais por barras retas, não colocar as molas magnéticas abaixo da bola e não omitir os trilhos superiores.

### Nota de correção do histórico

A descrição anterior que dizia que as molas magnéticas "NÃO encostam na bola" está superada e não representa o conceito atual. A configuração atual prevê contato mecânico: a Bola Panda empurra e comprime as molas. A repulsão magnética é um efeito adicional, não um substituto obrigatório do contato. As perdas por contato devem ser medidas, não presumidas como zero.


## Nova hipótese: Bola Porco-Espinho e o poder das pontas (2026-12-27)

O usuário propôs investigar uma versão da Bola Panda com pequenas pontas, apelidada de **Bola Porco-Espinho**, para explorar fenômenos eletrostáticos e verificar se eles podem ajudar na movimentação.

### Base física

- Em um condutor eletrizado, a distribuição de carga depende da geometria da superfície. Regiões muito pontiagudas (com pequeno raio de curvatura) podem apresentar maior densidade superficial de carga e campo elétrico local mais intenso.
- Esse fenômeno é conhecido como **poder das pontas**.
- A força elétrica sobre uma carga (q), quando submetida a um campo elétrico externo (E), pode ser representada por (F_e=qE). A direção depende do sinal da carga.
- Um campo elétrico externo e uma configuração assimétrica de eletrodos podem exercer força resultante sobre a bola. As pontas, sozinhas, não garantem que a bola se mova: uma bola simétrica em um campo simétrico pode ter força resultante nula.
- Se o campo perto das pontas ficar suficientemente intenso, pode ocorrer ionização do ar e **descarga corona**. O movimento de íons no ar pode produzir vento iônico, que também poderia exercer uma força sobre a bola, mas depende de alimentação elétrica e das condições do ambiente.

### Configurações a comparar

1. **Bola lisa condutora:** referência para medir o efeito sem pontas.
2. **Bola com pontas condutoras:** investigar concentração de carga e intensificação local do campo.
3. **Bola com pontas isolantes:** controle experimental para separar o efeito da geometria do efeito da condução elétrica.

### Como testar a hipótese

- Manter massa, dimensões gerais, trilhos e condições mecânicas tão iguais quanto possível.
- Comparar primeiro sem tensão aplicada e depois com campo elétrico externo controlado, registrando tensão, corrente, distância dos eletrodos, velocidade e deslocamento da bola.
- Verificar se há força elétrica direta, vento iônico ou apenas alterações/descargas sem contribuição útil ao movimento.
- Medir a energia elétrica fornecida e compará-la com o ganho de energia mecânica da bola.
- Fazer testes separados para cada geometria, sem misturar os resultados com os efeitos das molas magnéticas, da água ou da gangorra.

### Limites e segurança

O poder das pontas intensifica o campo local, mas não cria energia. A movimentação obtida por eletrodos ou vento iônico depende de energia elétrica externa, que deve entrar no balanço energético. Descargas corona e alta tensão podem causar choque, queimaduras, incêndio e produção de ozônio; portanto, esta etapa deve permanecer como modelo teórico ou ser conduzida apenas em laboratório apropriado, com instrumentação e proteção adequadas. Não improvisar experimentos de alta tensão.

**Status:** hipótese de pesquisa, ainda não testada nem validada na Bola Panda. A ideia é investigar se a geometria pontiaguda e a eletrostática podem fornecer uma contribuição mensurável à movimentação, sem presumir que haverá vantagem.


## Identidade e evolução do projeto: Bola Panda → Bola Porco-Espinho (2026-12-27)

A personagem e o nome original do projeto continuam sendo **Bola Panda**. A Física não substituiu o panda: a **Bola Porco-Espinho** é o apelido divertido de uma variante experimental da Bola Panda, criada para investigar o poder das pontas e fenômenos eletrostáticos.

- **Bola Panda:** configuração original da esfera, sem exigir pontas eletrificadas.
- **Bola Porco-Espinho:** variante conceitual com pontas, especialmente para estudar concentração de carga, intensificação local do campo elétrico, possível corona e eventual contribuição de forças elétricas ou vento iônico.
- A variante não é uma evolução física já comprovada nem precisa substituir a configuração original. É uma ramificação de pesquisa que pode ser comparada com a bola lisa.
- Manter as duas denominações na documentação e nos desenhos: Bola Panda é o nome-base; Bola Porco-Espinho identifica a versão com pontas.

**Nota bem-humorada do laboratório:** a Bola Panda só queria balançar; a Física apresentou o poder das pontas e ela ganhou uma evolução experimental. Isso é uma brincadeira de nomenclatura, não uma conclusão científica.


## Nova hipótese: inverter a orientação de um dos ímãs (2026-12-27)

O usuário propôs uma ideia simples para investigar: se os ímãs das duas extremidades estiverem orientados do mesmo jeito, inverter a orientação de um deles e comparar o comportamento da Bola Panda / Bola Porco-Espinho.

### O que queremos descobrir

- Como a orientação dos polos de cada conjunto magnético altera a força sobre a bola ao longo do percurso.
- Se a configuração original produz atração ou repulsão em cada extremidade.
- Se inverter apenas um dos ímãs cria uma configuração mais favorável ao movimento de ida e volta, ou apenas muda em que trecho o campo ajuda ou se opõe ao movimento.

### Comparação proposta

1. **Configuração A — orientação original:** registrar quais polos estão voltados para o centro em cada extremidade.
2. **Configuração B — um ímã invertido:** inverter fisicamente um dos ímãs, mantendo os demais parâmetros iguais.
3. Medir ou calcular a força magnética em função da posição da bola, a velocidade, o número de ciclos e a energia total dissipada/fornecida.

### Cuidado na interpretação

A orientação dos polos determina se há atração ou repulsão, mas não basta dizer que inverter um ímã necessariamente aumenta o movimento. É preciso mapear o campo e a força resultante durante todo o percurso. Em um sistema magnético passivo e estático, a energia potencial magnética é devolvida conforme a bola retorna; a inversão dos polos muda o perfil de força, mas não cria energia líquida por ciclo. Qualquer mecanismo de comutação ativa também teria consumo energético a contabilizar.

### Relação com a Bola Porco-Espinho

Esta hipótese magnética é separada da hipótese eletrostática das pontas. A orientação dos ímãs deve ser testada isoladamente, primeiro com a bola lisa ou com uma geometria fixa, para não misturar efeitos magnéticos e elétricos.

**Status:** hipótese de pesquisa, ainda não testada nem validada. A proposta é simples: inverter somente um dos ímãs e comparar as duas configurações sob as mesmas condições.


## Nova hipótese: bobinas/espiras associadas às molas magnéticas (2026-12-28)

O usuário propôs acrescentar espiras condutoras ao sistema magnético da Bola Panda para investigar duas funções possíveis: produzir um campo magnético controlado e gerar eletricidade por indução eletromagnética.

A proposta ainda está em fase conceitual. Foram identificadas duas arquiteturas alternativas, que não devem ser tratadas como se já tivessem sido construídas ou testadas.

### Configuração A — solenoide ao redor da caixa

- Enrolar várias voltas de fio condutor ao redor da caixa transparente, formando um solenoide.
- Quando percorrido por corrente elétrica, o enrolamento produz um campo magnético na região interna.
- A orientação do campo e dos polos efetivos depende do sentido da corrente e da geometria do enrolamento.
- Investigar como esse campo interage com as duas molas magnéticas e com a Bola Panda.
- Também é possível medir tensão induzida no enrolamento quando o fluxo magnético através dele varia; a geração depende da variação do fluxo, não apenas da presença de um campo estático.

### Configuração B — uma espira associada a cada mola magnética

- Colocar uma espira condutora junto de cada uma das duas molas magnéticas, uma em cada extremidade do percurso.
- A posição exata ainda precisa ser definida: por exemplo, próxima a uma extremidade da mola ou envolvendo uma parte dela.
- Medir cada espira separadamente para observar a tensão induzida pela variação do fluxo magnético naquela região.
- Depois, se fizer sentido, comparar ligações elétricas em série e outras configurações, registrando a polaridade e a tensão de cada espira.
- Uma única volta normalmente produz menos tensão que uma bobina com muitas voltas, mantidas as demais condições; o resultado depende da variação do fluxo magnético.

### Princípios físicos envolvidos

- **Eletroímã/solenoide:** corrente elétrica em um enrolamento produz campo magnético. O sentido da corrente determina a orientação do campo.
- **Indução de Faraday:** uma variação do fluxo magnético através de uma espira induz uma força eletromotriz. Para uma bobina de N voltas: ε = -N·dΦB/dt.
- **Lei de Lenz:** a corrente induzida tem sentido tal que o campo que produz se opõe à variação do fluxo que a originou. Assim, retirar energia elétrica do movimento pode produzir uma força de oposição e aumentar a resistência ao movimento.
- Um campo magnético estático, por si só, não garante geração contínua de eletricidade. É necessária variação do fluxo através da espira.
- Se o solenoide for alimentado por uma fonte externa para alterar o campo, a energia elétrica consumida deve ser medida e incluída no balanço energético. A eletricidade induzida também deve ser medida separadamente.

### Plano de comparação

1. Registrar a configuração mecânica e magnética original, sem bobinas, como referência.
2. Testar a Configuração A (solenoide ao redor da caixa), primeiro sem corrente e depois com corrente controlada, medindo tensão, corrente e consumo.
3. Testar a Configuração B (uma espira em cada mola), medindo individualmente a tensão induzida durante o movimento.
4. Comparar posição, velocidade, número de ciclos, tensão, corrente e energia elétrica obtida/consumida.
5. Repetir os testes sob as mesmas condições mecânicas e sem misturar, na mesma etapa, os efeitos da Bola Porco-Espinho, da água ou de outras alterações.
6. Verificar se a energia elétrica extraída corresponde a uma redução da energia mecânica do movimento, como esperado pela Lei de Lenz.

### Cuidados e status

As duas arquiteturas são alternativas de pesquisa: solenoide envolvendo a caixa ou espiras individuais associadas às molas. Ainda não foi decidido qual será adotada, nem a posição exata, o número de voltas, o material do fio ou a ligação elétrica. A proposta não demonstra movimento perpétuo nem criação de energia: o objetivo é investigar controle eletromagnético e possível recuperação de parte da energia mecânica como energia elétrica, contabilizando todas as entradas e perdas.

**Status:** hipótese conceitual documentada em 2026-12-28; ainda não simulada, construída ou validada.
