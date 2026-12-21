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
