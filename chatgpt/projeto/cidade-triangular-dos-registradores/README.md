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

## Estudo 006 — cache em camadas contra avenida larga

Dívida do Estudo 003: 90 registros pedindo o cache central
levam ~15 ticks pelas 6 avenidas do hexágono. Testando as
duas saídas na mesma cidade:

- Só cache central: 15 ticks
- Avenidas com largura 3: 5 ticks
- Cache em camadas, 80% acerta no próprio anel: 3 ticks
- Cache em camadas, 95%: 1 tick

Na escala: 468 registros levam 78 ticks só com centro,
16 com camadas a 80%. Sem camadas o tempo cresce com o
total dividido pelas 6 portas; com camadas, só a fração
que erra viaja ao centro.

Limite honesto: a taxa de acerto foi suposta, não medida,
e a coerência entre camadas fica como próxima dívida.

Conclusão: centro manda e guarda o que todos precisam,
mas cada anel guardar o que ele mesmo mais usa desafoga
as avenidas melhor que alargá-las. Forma calcula, centro
manda, ponta executa — e anel lembra.

## Estudo 007 — dois ímãs no meio, campos concêntricos

Ideia de Izera, 2027-01-02: dois ímãs no meio fazendo
campos concêntricos até o centro, para aumentar a
velocidade da informação. Detalhe em
`imas-concentricos-sincronia.md`. É uma das ideias da
CidadeSim 2, a próxima geração da cidade.

Leitura: campo não viaja mais rápido que o fio — o atraso
é parar em cada losango. A onda concêntrica chega em todo
mundo ao mesmo tempo: é o relógio e o alto-falante da
Cidade, não a estrada dos dados.

Cidade de 1000 losangos, raio de ~18 saltos:

- Aviso por saltos: ~18 ciclos, 999 transmissões
- Aviso por campo: 1 pulso, todos ouvem juntos
- Latência cai ~18x, transmissões caem ~999x

Dado normal continua pelos triângulos: fio carrega muito
mais que o alto-falante. Status: hipótese com modelo
simples. Próxima dívida: escutar o pulso sem o campo
bagunçar os registradores.
