# Coordenadas cartesianas, círculo trigonométrico e versores na Cidade

**Estudo 009 — 2026-12-21**  
**Status:** proposta matemática de representação; ainda não é teste de desempenho  
**Base:** Cidade circular e plana, com anéis concêntricos de registradores e conexões circulares, radiais e diagonais.

## 1. De onde veio a ideia

A Cidade dos Registradores já é circular, mas sua forma pode ser descrita matematicamente sem abandonar a geometria triangular que motivou o projeto.

A proposta é representar a Cidade em um plano cartesiano 2D e usar o círculo trigonométrico como referência para ângulos e direções. Isso aproxima três partes da pesquisa:

- geometria dos triângulos;
- versores, usados para representar direções;
- coordenadas cartesianas e trigonometria.

O círculo trigonométrico não precisa ser confundido com o tamanho físico do processador. Ele é uma referência matemática para determinar direções. O raio físico de cada anel pode ser diferente de 1.

## 2. Sistema de coordenadas

Adotar o centro da Cidade como origem:

- eixo X: direção horizontal;
- eixo Y: direção vertical;
- origem (0, 0): região central do controlador, memória e cache.

Cada registrador recebe uma posição no plano. Para um registrador em um anel de raio (r) e ângulo θ:

```text
x = r * cos(θ)
y = r * sin(θ)
```

Aqui:
- **r** é a distância do registrador ao centro;
- **θ** é seu ângulo em relação ao eixo X positivo;
- **(x, y)** é sua posição cartesiana.

A conversão inversa, quando necessária, é:

```text
r = sqrt(x*x + y*y)
θ = atan2(y, x)
```

O uso de `atan2` preserva o quadrante correto do ângulo.

## 3. Círculo trigonométrico como referência

No círculo trigonométrico unitário, o raio é 1. Um ponto na direção θ tem coordenadas:

```text
(cos(θ), sin(θ))
```

Esse ponto fornece um versor de direção:

```text
u(θ) = (cos(θ), sin(θ))
```

Na Cidade, o mesmo ângulo pode ser usado em qualquer anel. Para mudar a distância sem mudar a direção, multiplicamos o versor pelo raio:

```text
posição = r * u(θ)
```

Portanto, o círculo unitário funciona como uma régua de direções, enquanto os anéis físicos determinam as distâncias.

## 4. Versores radial e tangencial

Além do versor radial, que aponta para fora do centro, podemos definir um versor tangencial, perpendicular ao radial:

```text
versor radial:     e_r = (cos(θ), sin(θ))
versor tangencial: e_t = (-sin(θ), cos(θ))
```

Eles representam duas direções locais úteis:

- **radial:** aproximar-se do centro ou afastar-se dele;
- **tangencial:** deslocar-se ao redor do anel.

Uma movimentação pode combinar as duas componentes:

```text
deslocamento = a * e_r + b * e_t
```

Os valores **a** e **b** indicam quanto do deslocamento ocorre em cada direção. Isso é uma descrição geométrica; não determina sozinho qual conexão física existe entre dois registradores.

## 5. Relação com triângulos e diagonais

As conexões da Cidade continuam sendo arestas físicas do grafo: circulares, radiais e diagonais. Os versores ajudam a descrever a orientação dessas arestas.

Uma diagonal entre anéis pode ser decomposta em componentes radial e tangencial. Assim podemos comparar:
- uma rota radial seguida de uma rota circular;
- uma conexão diagonal direta;
- uma rota mista com várias arestas.

A decomposição matemática não cria uma ligação física. Uma aresta diagonal só pode ser usada se estiver incluída explicitamente no desenho e na lista de conexões da Cidade.

A geometria triangular continua importante porque define relações entre vértices e ângulos. Os versores permitem expressar essas relações em coordenadas 2D.

## 6. Como atribuir coordenadas aos registradores

Para um modelo com anéis de 6, 12 e 18 registradores, uma primeira regra possível é:

```text
anel k:
  raio = r[k]
  quantidade = n[k]
  ângulo do registrador j = θ0[k] + 2π*j/n[k]

posição(j, k):
  x = r[k] * cos(θ)
  y = r[k] * sin(θ)
```

- **r[k]** define o raio de cada anel.
- **n[k]** é a quantidade de registradores no anel.
- **θ0[k]** permite girar ou alinhar um anel em relação aos outros.
- **j** identifica o registrador dentro do anel.

Os valores de raio e os deslocamentos angulares entre anéis ainda precisam ser definidos a partir do desenho aprovado. Não presumir que todos os anéis tenham o mesmo alinhamento angular.

## 7. Experimento proposto: coordenadas cartesianas contra coordenadas polares

As coordenadas cartesianas e polares descrevem os mesmos pontos; uma não é fisicamente mais rápida que a outra por si só. A comparação útil é entre métodos de cálculo de rota.

Para os mesmos pares de registradores e a mesma lista de arestas, comparar:

1. **Roteamento pelo grafo:** encontrar caminhos usando apenas as conexões físicas disponíveis.
2. **Cálculo cartesiano:** usar posições (x, y) para calcular comprimentos e orientar deslocamentos.
3. **Cálculo polar:** usar diferenças de raio e ângulo para estimar deslocamentos.
4. **Roteamento orientado por versores:** avaliar a direção local de cada aresta e escolher entre conexões realmente existentes.

Registrar separadamente:
- número de saltos;
- comprimento geométrico total;
- custo computacional do algoritmo de roteamento;
- congestionamento e compartilhamento de arestas;
- latência, somente quando houver um modelo de capacidade e custo por conexão.

Não confundir a velocidade de calcular uma rota com a velocidade física de transportar os dados.

## 8. O que está definido e o que permanece em aberto

### Definição proposta
- A Cidade é representada em um plano cartesiano 2D.
- O centro é a origem do sistema.
- Cada anel tem um raio.
- Cada registrador tem coordenadas (x, y) e também pode ser descrito por (r, θ).
- O círculo trigonométrico fornece versores de direção.
- Versores radial e tangencial descrevem movimentos locais.
- Triângulos e diagonais continuam dependendo das conexões físicas definidas no grafo.

### Hipóteses a investigar
- A representação por ângulos e versores pode facilitar o cálculo de rotas diagonais.
- Um roteador local pode usar a direção do destino para escolher o próximo vizinho disponível.
- O uso combinado de coordenadas cartesianas, polares e relações triangulares pode simplificar a descrição da malha.

### Não demonstrado
- Que coordenadas polares ou versores tornam o hardware mais rápido.
- Que a Cidade terá menor latência ou consumo por ser circular.
- Que toda direção calculada corresponde a uma conexão física.
- Que a representação matemática reduz o custo do roteamento em hardware.

## 9. Extensão futura: 3D

Este estudo trata somente da Cidade plana em **2D**. Uma extensão para 3D poderia acrescentar uma coordenada Z e estudar camadas empilhadas, mas isso mudaria a geometria e exigiria outro modelo. Não assumir agora uma Cidade esférica ou um processador tridimensional.

## 10. Próximo passo

Definir as coordenadas (raio e ângulo) dos 36 registradores e registrar todas as arestas físicas circulares, radiais e diagonais. Com essa geometria explícita, será possível calcular caminhos mínimos e comparar rotas sem inventar conexões.

**Conclusão provisória:** o círculo trigonométrico pode ser o sistema de referência angular da Cidade, enquanto o plano cartesiano localiza os registradores e os versores descrevem direções. A geometria circular, a matemática triangular e o roteamento passam a compartilhar uma representação 2D comum.
