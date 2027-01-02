# CidadeSim 2

Segunda geração da Cidade Triangular dos Registradores
(Izera, 2027-01-02). A CidadeSim original continua onde
está; esta pasta é o desenho novo, que muda a cidade
inteira em vez de remendar a atual.

## Definição (Izera, 2027-01-02)

A CidadeSim 1 era um processador comum com a maior
velocidade possível — pelo menos a nossa tentativa — e
ficou extraordinária. A CidadeSim 2 será a mais realista:
com folga de calor e mais "completa", com NPU e ARM, se
couber. A 1 foi a maior velocidade possível; a 2 é a
maior velocidade que sobrevive.

## Peças do desenho

- **Dois ímãs no meio, campos concêntricos** — relógio e
  alto-falante da cidade: sincronia e avisos urgentes em
  1 pulso, sem fila de saltos. Detalhe e matemática em
  `../imas-concentricos-sincronia.md` (Estudo 007).
- **Pontas afastadas do núcleo** — no teste da CidadeSim
  original, afastar 100 losangos esfriou o centro de 8,11
  para 6,71, com as pontas a ~7,1 saltos do cache. Colado
  é velocidade, afastado é frescor. Na CidadeSim 2, a
  sincronia pela onda não paga o afastamento; só o dado
  normal paga os saltos.
- **CPU, GPU, NPU e ARM nas pontas, se couber** — quatro
  pontas levantam a cidade para o tetraedro. Cada ponta
  nova é mais calor e mais tráfego para o centro; onde
  cada uma mora (colada pela velocidade ou afastada pelo
  frescor) é conta a fazer.

## Preocupação que guia o desenho

Latência (Izera, 2027-01-02): afastar esfria, mas cada
losango a mais é um salto a mais, e salto é tempo. A
CidadeSim 2 existe para medir essa troca com a sincronia
por campo no meio.

## Status

Desenho inicial documentado. Nenhuma simulação da
CidadeSim 2 ainda. Próximos passos candidatos: matemática
de onde cada ponta cabe, e o simulador novo.
