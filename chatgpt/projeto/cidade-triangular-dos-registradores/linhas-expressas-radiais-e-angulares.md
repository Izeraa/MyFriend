# Linhas expressas radiais e angulares: rotas da Cidade

**Estudo 011 — 2026-12-21**  
**Status:** conceito de arquitetura e hipótese de roteamento; ainda sem teste de desempenho  
**Base:** Cidade circular e plana, formada por triângulos/losangos organizados em anéis concêntricos.

## 1. Motivos para a organização circular

Este estudo reúne três razões levantadas por Izera para a Cidade ter formato circular:

1. **Losangos encaixados:** a repetição dos losangos ajuda a formar os anéis concêntricos e, simultaneamente, cria linhas inclinadas em diferentes ângulos.
2. **Mais conexões possíveis:** a disposição pode oferecer mais ligações e alternativas de percurso entre registradores do que uma organização em bairros isolados. Isso é uma possibilidade topológica, não uma vantagem já medida.
3. **Rotas rápidas entre centro e bairros:** a Cidade deve permitir caminhos diretos em direção ao centro e caminhos angulares entre bairros, como linhas de trem que conectam regiões diferentes.

O formato circular, portanto, não é escolhido apenas pela aparência. Ele é uma maneira de organizar anéis e direções angulares na mesma estrutura.

## 2. Duas famílias de linhas expressas

### 2.1 Linhas radiais — bairro ↔ centro

Conectam registradores dos anéis externos ao núcleo central (controlador, memória e cache), e também permitem o caminho inverso.

Objetivo: encontrar uma rota curta e rápida para operações que precisam chegar ao centro. A rota pode seguir um eixo radial ou uma sequência de conexões radiais existentes.

### 2.2 Linhas angulares — bairro ↔ bairro

Conectam registradores de setores diferentes por arestas inclinadas dos losangos, sem obrigar toda comunicação a entrar no centro e sair novamente.

Objetivo: oferecer uma rota direta entre regiões da Cidade. A rota pode combinar deslocamentos radiais e tangenciais, ou seguir uma sequência diagonal já existente na malha.

### 2.3 Rotas mistas

Uma mensagem pode usar uma linha radial em parte do percurso e uma linha angular em outra parte. O roteador deve escolher entre as rotas válidas de acordo com o destino e o custo estimado.

A analogia ferroviária descreve a organização dos caminhos; não implica que exista um único trilho dedicado a cada par de registradores.

## 3. Regra preliminar: evitar ida e volta física redundante

Foi recuperada da conversa uma orientação aproximada: não criar uma linha de ida e outra de volta como duplicação desnecessária quando uma única ligação física bidirecional puder atender ao tráfego.

Esta regra deve ser entendida com cuidado:

- **Ligação bidirecional:** uma conexão entre dois nós pode permitir tráfego nos dois sentidos, conforme a implementação elétrica e o protocolo.
- **Dois canais unidirecionais:** também podem ser uma escolha válida, por exemplo, para permitir transmissão simultânea em sentidos opostos (full-duplex). Não são automaticamente um erro.
- **Caminho redundante:** duplicar uma rota sem benefício claro pode aumentar fios, área, switches, capacitância, energia e complexidade.
- **Ciclo ou retorno:** uma rede pode conter ciclos úteis e rotas alternativas. O que deve ser evitado é o retorno inútil no caminho de um pacote, não todo ciclo na topologia.

Portanto, a regra registrada é uma **diretriz de economia e clareza de conexões**, não uma proibição absoluta de links em sentidos opostos. A decisão entre uma ligação bidirecional e dois canais separados precisa considerar largura de banda, simultaneidade, controle e custo físico.

## 4. Cruzamentos, encontros e conexões

A frase “as linhas não se tocam” não será adotada como regra absoluta sem conferir o desenho original. Para evitar ambiguidade, o projeto deve distinguir:

- **Cruzamento geométrico sem junção:** duas linhas se cruzam no desenho, mas não há conexão elétrica entre elas.
- **Junção em um nó:** as linhas chegam ao mesmo registrador ou roteador e podem trocar dados por meio dele.
- **Passagem por níveis diferentes:** duas ligações podem cruzar-se fisicamente sem contato elétrico, se o processo de fabricação e o layout permitirem.
- **Aresta duplicada:** duas representações do desenho descrevem a mesma conexão física; deve ser contada uma única vez no grafo, salvo se houver canais físicos separados intencionais.

O grafo da Cidade deve indicar explicitamente quais encontros são nós e quais cruzamentos não estabelecem comunicação.

## 5. Mais conexões não significa automaticamente mais velocidade

Aumentar a quantidade de conexões pode criar caminhos alternativos e reduzir gargalos, mas também pode elevar:

- área ocupada por fios e roteadores;
- capacitância e energia de comunicação;
- congestionamento em nós muito conectados;
- complexidade de arbitragem e roteamento;
- dificuldade de temporização e implementação física.

A avaliação precisa comparar ganho de conectividade com o custo das ligações adicionais.

## 6. Experimento proposto

Quando o desenho e suas arestas forem definidos:

1. Identificar registradores, centro e bairros/setores.
2. Marcar cada ligação radial, circular e angular.
3. Marcar quais ligações são bidirecionais e quais usam canais separados por sentido.
4. Marcar cruzamentos sem junção e junções reais.
5. Escolher pares de origem/destino: registrador→centro, centro→registrador e bairro→bairro.
6. Calcular rotas radiais, angulares e mistas sobre o mesmo grafo.
7. Comparar número de saltos, comprimento físico, latência estimada, utilização dos links, congestionamento, área e energia estimada.
8. Testar falhas de links e verificar se rotas alternativas continuam disponíveis.

Não presumir que a menor distância geométrica seja a rota mais rápida: a rota válida depende das conexões físicas, da largura de banda, do tráfego e dos roteadores.

## 7. Relação com estudos anteriores

- **Estudo 007:** trapézios e caminhos angulares.
- **Estudo 008:** roteamento por destino e comunicação sem fio local.
- **Estudo 009:** coordenadas cartesianas, círculo trigonométrico e versores.
- **Estudo 010:** losangos, linhas angulares e lei dos cossenos.

Este estudo acrescenta a interpretação funcional dessas linhas como rotas expressas radiais, angulares e mistas.

## 8. Referência técnica externa

A literatura de Networks-on-Chip modela a topologia como um grafo de nós e ligações, e distingue a topologia física do algoritmo que escolhe os caminhos. Também existem propostas de canais bidirecionais reconfiguráveis e estudos de topologias com múltiplos caminhos. Isso dá contexto técnico às perguntas deste estudo, mas não valida antecipadamente a Cidade.

- [Oblivious Routing in On-Chip Bandwidth-Adaptive Networks](https://people.csail.mit.edu/mkinsy/papers/cho_pact09.pdf) — discute canais bidirecionais e a possibilidade de compartilhar ligações entre tráfego em sentidos opostos.
- [Networks on Chips: Structure and Design Methodologies](https://onlinelibrary.wiley.com/doi/10.1155/2012/509465) — apresenta a arquitetura BiNoC, com canais cuja direção pode ser reconfigurada.

## 9. Conclusão provisória

A Cidade circular pode ser entendida como uma rede de transporte de dados com duas direções estruturais principais: **radial**, para chegar ao centro, e **angular**, para atravessar de um bairro a outro. Os losangos podem organizar essas linhas e os anéis ao mesmo tempo.

A orientação de evitar ida e volta redundante fica registrada como hipótese de economia de interconexão, sem proibir canais separados, ciclos úteis ou rotas alternativas. A vantagem real só poderá ser avaliada quando o desenho for convertido em um grafo completo e comparado por simulação.
