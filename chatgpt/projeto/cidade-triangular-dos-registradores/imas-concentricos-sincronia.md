# Dois ímãs no meio — campos concêntricos de sincronia

Ideia de Izera, 2027-01-02, nas palavras dele: "dois ímãs no
meio, eles fazem campos concêntricos até o centro — pode
aumentar a velocidade de informação talvez".

Esta é uma das ideias da **CidadeSim 2** (decisão de
Izera, 2027-01-02): peça da próxima geração da cidade,
não remendo na atual.

## O desenho

Dois ímãs no centro da Cidade emitem campos em anéis
concêntricos que se expandem até a borda. A informação de
sincronia e os avisos urgentes viajam pela onda, não de
losango em losango.

## O serviço certo da peça

Campo magnético não carrega informação mais rápido que o
fio: os dois viajam perto da velocidade da luz. O que
atrasa na Cidade não é a viagem, é parar em cada losango
no caminho, igual ônibus parando em todo ponto.

O que a onda faz bem é chegar em todo mundo ao mesmo
tempo. Chip de verdade já usa essa ideia: distribuição de
clock e redes sem fio dentro do chip, onde um transmissor
fala com todos de uma vez.

Na Cidade, os dois ímãs são o relógio e o alto-falante:
um pulso concêntrico sincroniza todos os registradores no
mesmo instante, e um aviso urgente ("cache atualizou")
chega ao centro e às pontas sem fila de saltos. O caminho
normal dos dados continua pelos triângulos; o campo é o
atalho da sincronia.

Onde não serve: carregar os dados normais. Campo é
alto-falante, não caminhão — todo mundo ouve, mas pouca
informação por vez, e ímã forte demais no meio bagunçaria
os registradores em volta.

## Matemática (modelo simples, parâmetros assumidos)

Cidade de 1000 losangos, raio de ~18 saltos do centro
até a borda. Aviso do centro para a cidade inteira:

- Por saltos: ~18 ciclos de latência até a borda e
  999 transmissões de losango em losango.
- Por campo concêntrico: 1 pulso, todos ouvem ao mesmo
  tempo. Latência cai ~18x, transmissões caem ~999x.

Sincronia: num chip de 2 cm, o campo leva ~33
picossegundos do centro à borda — um décimo de um ciclo
de 3 GHz. A cidade inteira acorda praticamente no mesmo
instante, sem o atraso de quem mora longe do centro.

Quantidade de dados: fio carrega dezenas de GB/s por
caminho, muitos caminhos ao mesmo tempo. Campo é um
alto-falante só: poucos Gb/s divididos por todos. Para
dado normal, os triângulos ganham de lavada.

Energia do aviso: repassar 999 vezes custa ~999 unidades
(assumido); transmitir uma vez pelo campo, umas 5 a 20.
Sincronizar pelo campo é muito mais barato que
sincronizar por repasse.

## Status e limite honesto

Hipótese documentada com modelo simples, não demonstrada
em silício. A ideia não acelera o caminhão de dados — ela
elimina a fila do aviso: 18 ciclos viram 1, 999 repasses
viram 1 pulso.

Próxima dívida: como os registradores escutam o pulso sem
o campo bagunçar o estado deles — blindagem, frequência
separada ou acoplamento indutivo entre camadas.
