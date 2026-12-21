# Cidade Triangular dos Registradores

Projeto novo (Izera, 2026-12-21). Tem a ver com os antigos —
matemática dos triângulos, processador triangular, Alienígenas —
mas é novo e mora na própria pasta.

## Desenho inicial

- Cada registro tem 3 ligações, formando triângulos.
- Os caminhos não se ligam direto: no meio fica um controlador,
  e os triângulos giram para se adaptar a ele.
- A memória também fica no meio, junto do controlador.
- Nas extremidades: CPU, GPU, NPU — ARM como quarta ponta
  recomendada, levantando a cidade para o tetraedro.
- O processador é formado por triângulos, mas o formato geral
  é circular: conectar os triângulos fica mais fácil ao redor
  do centro, sem canto morto como no quadrado.

## Primeiro teste

Anéis de triângulos ao redor do centro (controlador + memória),
registros por anel = 6k:

- 2 anéis: 18 registros, 1,67 saltos médios ao centro
- 3 anéis: 36 registros, 2,33 saltos
- 4 anéis: 60 registros, 3,00 saltos
- 5 anéis: 90 registros, 3,67 saltos

A cidade cresce em anéis e a distância ao centro cresce
devagar: 90 registros a menos de 4 saltos da memória.

## Estudo 001 — o controlador do meio

Cidade circular contra grade quadrada, mesma quantidade de
registros, saltos médios até o centro (controlador + memória):

- 36 registros: circular 2,33 × quadrada 3,00
- 60 registros: circular 3,00 × quadrada 3,97
- 90 registros: circular 3,67 × quadrada 4,83

O círculo ganha porque não tem canto morto: todo registro
está a poucos anéis do centro. E girar o triângulo custa no
máximo um passo de 120° para apontar ao controlador — três
orientações, a certa está sempre a um giro de distância.

## Estudo 002 — memória cache também no meio

Izera, 2026-12-21: a memória cache também fica no meio,
junto do controlador, para o processador ganhar performance.

Todo registro está a poucos saltos do cache central:
36 registros a 2,33 saltos médios, 90 a 3,67. Cache no
centro é cache perto de todos — nenhuma extremidade
(CPU/GPU/NPU/ARM) fica longe da memória que mais usa.
É o princípio da cidade: o que todos precisam mora no meio,
o que cada um faz mora na ponta.

## Estudo 003 — congestionamento com cache central

Todos os registros pedem o cache central ao mesmo tempo.
As ruas do anel interno são o gargalo: só 6 ruas ligam o
primeiro anel ao centro.

- 36 registros: ~6 ticks até todos chegarem
- 60 registros: ~10 ticks
- 90 registros: ~15 ticks

Leitura honesta: cache no meio encurta a distância de cada
um, mas concentra o tráfego de todos. O centro precisa de
ruas largas — ou de cache em camadas, um pedaço em cada
anel, para nem todo pedido precisar chegar ao meio.

## Estudo 004 — calor no centro da cidade

Difusão radial simples: centro com potência 6 (controlador +
memória + cache), cada registro potência 1. Temperatura
aproximada por anel (potência acumulada / perímetro):

- 3 anéis: 2,00 / 2,00 / 2,33
- 5 anéis: 2,00 / 2,00 / 2,33 / 2,75 / 3,20

Leitura: o centro não vira ilha de calor neste modelo — quem
esquenta é a borda, porque a potência total precisa sair
pelo perímetro. O desenho circular espalha a saída do calor
por toda a volta, sem canto para acumular. Limite honesto:
difusão simples, não modelo térmico de silício.

## Estudo 005 — CPU e NPU alinhadas ao hexágono

O anel interno forma um hexágono ao redor do controlador
(observação de Izera, 2026-12-21). Alinhando CPU e NPU aos
vértices opostos do hexágono, o caminho extremidade→centro
é reto, um registro por anel:

- 3 anéis (36 registros): CPU/NPU a 3 saltos retos do centro
- 4 anéis (60): 4 saltos
- 5 anéis (90): 5 saltos

A média geral não muda (2,33 / 3,00 / 3,67), mas as
extremidades ganham avenida reta: sem zigue-zague entre
anéis, o dado da CPU e da NPU desce pelo eixo do hexágono.

## Estudo 006 — ciclos binários especialmente curtos

Ver [ciclos-binarios-especialmente-curtos.md](ciclos-binarios-especialmente-curtos.md). Investiga períodos de expansões binárias de frações, a ordem multiplicativa de 2 módulo o denominador e o percurso dos restos como estados. Inclui os testes 35/51 e 21/85 (períodos de 8 bits) e propõe estudar detecção de ciclos na Cidade dos Registradores. A relação com desempenho de hardware permanece hipótese, não resultado demonstrado.

## Estudo 007 — trapézios e caminhos angulares

Ver [trapezios-e-caminhos-angulares.md](trapezios-e-caminhos-angulares.md). Investiga como triângulos entre os anéis de 6, 12 e 18 registradores podem formar regiões trapezoidais e oferecer rotas diagonais. A hipótese é que dados possam mudar de direção angularmente sem seguir apenas caminhos radiais e circulares. O próximo passo é definir as coordenadas e todas as arestas físicas da malha antes de calcular caminhos e congestionamento. Nenhuma vantagem de desempenho foi presumida.

## Estudo 008 — roteamento por destino e comunicação sem fio local

Ver [roteamento-por-destino-e-comunicacao-sem-fio.md](roteamento-por-destino-e-comunicacao-sem-fio.md). Registra a ideia de pacotes com destino e roteamento por próximo salto, além da possibilidade de enlaces por micro-ondas entre partes do processador. A proposta fica guardada para depois: nenhuma pesquisa ou simulação foi iniciada. Distingue antenas pequenas já usadas em redes sem fio comerciais de antenas integradas para comunicação entre núcleos (WiNoC), que ainda enfrentam desafios de área, energia, calor, multipercurso e integração.

## Estudo 009 — coordenadas cartesianas, círculo trigonométrico e versores

Ver [coordenadas-cartesianas-circulo-trigonometrico-e-versores.md](coordenadas-cartesianas-circulo-trigonometrico-e-versores.md). Propõe representar a Cidade circular e plana em coordenadas cartesianas 2D, usar coordenadas polares para descrever os anéis e o círculo trigonométrico como referência de ângulos. Define versores radial e tangencial e relaciona essas direções às conexões triangulares, radiais, circulares e diagonais. É uma representação matemática proposta, ainda sem teste de desempenho.

## Estudo 010 — losangos, linhas angulares e lei dos cossenos

Ver [losangos-linhas-angulares-e-lei-dos-cossenos.md](losangos-linhas-angulares-e-lei-dos-cossenos.md). Registra a observação de que losangos empilhados/encaixados podem formar os anéis concêntricos e, ao mesmo tempo, estabelecer linhas em diferentes ângulos. Aplica a lei dos cossenos para calcular a distância entre registradores em posições radiais e angulares diferentes. Distingue distância geométrica, arco e caminho pelas conexões físicas. É uma hipótese geométrica a testar, não uma vantagem de desempenho demonstrada.

## Estudo 011 — linhas expressas radiais e angulares

Ver [linhas-expressas-radiais-e-angulares.md](linhas-expressas-radiais-e-angulares.md). Registra a Cidade como uma rede de rotas expressas: linhas radiais ligam bairros ao centro; linhas angulares conectam bairros entre si pelos losangos; rotas mistas combinam as duas. Também documenta a diretriz preliminar de evitar conexões físicas redundantes de ida e volta quando uma ligação bidirecional bastar, sem proibir canais separados, ciclos úteis ou cruzamentos sem junção. A topologia e o desempenho ainda precisam ser testados.


## Estudo 012 — avaliação externa e envio para a comunidade NoC

Ver [plano-de-avaliacao-externa-e-envio-para-noc.md](plano-de-avaliacao-externa-e-envio-para-noc.md). Registra a intenção de, quando a pesquisa e a documentação estiverem maduras, preparar um pacote técnico e enviar a proposta a pesquisadores e comunidades de Networks-on-Chip (NoC) por e-mail, pedindo avaliação crítica. Inclui checklist de topologia, roteamento, simulações reproduzíveis, comparações, custos físicos e preparação da mensagem. É uma etapa futura condicionada à conclusão do projeto.


## Estudo 014 — posicionamento adaptável por arquitetura x64 e ARM

Ver [posicionamento-adaptavel-por-arquitetura-x64-e-arm.md](posicionamento-adaptavel-por-arquitetura-x64-e-arm.md). Registra a escolha de investigar a CPU emitindo comandos para a GPU com o controlador coordenando a comunicação, sem presumir que todos os dados precisem atravessá-lo. Propõe comparar uma disposição que favoreça CPU+GPU em sistemas x64 com outra que favoreça ARM+GPU em sistemas ARM, usando as rotas limpas observadas no desenho. É uma hipótese de posicionamento adaptável, ainda sem validação por simulação ou hardware.
