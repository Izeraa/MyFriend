Teste — e se CPU e GPU ficarem afastadas do centro?
Cidade Triangular dos Registradores · 2026-12-27

A ideia é do Izera (2026-12-26): no futuro, outro simulador com CPU e GPU
afastadas, mas conectadas ao centro. Este teste mede só o afastamento,
sem NPU e sem ARM ainda.

Como foi medido
- Mesma cidade de 1000 losangos e 5024 ligações do SVG.
- Primeiro reproduzi o desenho atual e os números bateram com os de ontem:
  controlador 8,11 de temperatura média, pico 8,48, CPU a 5,66 saltos do
  centro e GPU a 5,79.
- Depois troquei os losangos de CPU/GPU mais internos por losangos livres
  mais externos, dentro do setor de cada uma. Mesma quantidade de cada
  componente e mesma potência total: só muda onde o calor nasce.
- Temperatura é o modelo simples de difusão já usado: calor espalha pros
  vizinhos e sai pela borda. Não é modelo de silício.

Resultado

Desenho atual (CPU/GPU coladas)
- Controlador: 8,11 · pico da cidade: 8,48
- CPU: 5,66 saltos do centro · temperatura 5,06
- GPU: 5,79 saltos do centro · temperatura 6,10
- CPU até GPU: 6,82 saltos em média, pior 11

Afastando 50 losangos (25 de CPU + 25 de GPU)
- Controlador: 7,30 · pico: 7,60
- CPU: 6,50 saltos · temperatura 4,31
- GPU: 6,55 saltos · temperatura 5,29
- CPU até GPU: 6,88 saltos em média, pior 14

Afastando 100 losangos (50 de CPU + 50 de GPU)
- Controlador: 6,71 · pico: 6,93
- CPU: 7,12 saltos · temperatura 3,80
- GPU: 7,13 saltos · temperatura 4,75
- CPU até GPU: 7,77 saltos em média, pior 16

Leitura honesta
- Afastar funciona pro calor: com 100 losangos afastados, o centro cai
  de 8,11 pra 6,71, cerca de 17% mais frio, e o pico cai de 8,48 pra 6,93.
- O preço é viagem: CPU e GPU saem de menos de 6 saltos pra pouco mais
  de 7 saltos do centro, e conversar entre si também fica mais longe.
- O pior caso da cidade não muda: continua 10 saltos até a borda, e todo
  mundo continua alcançando o centro (1000/1000).
- Meio caminho existe: afastar 50 já esfria o centro pra 7,30 custando
  menos de 1 salto a mais.

Conclusão: colado é o desenho da velocidade; afastado é o desenho do
frescor. A forma deixa escolher, e agora a escolha tem número dos dois lados.
