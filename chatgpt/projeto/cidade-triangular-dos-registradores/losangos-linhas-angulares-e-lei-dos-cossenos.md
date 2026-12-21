# Losangos empilhados, linhas angulares e lei dos cossenos na Cidade

**Estudo 010 — 2026-12-21**  
**Status:** interpretação geométrica e hipótese matemática; ainda sem teste de desempenho  
**Base:** Cidade circular e plana, construída por unidades triangulares/losangulares organizadas em anéis.

## 1. A observação que motivou o estudo

A Cidade não é apenas um conjunto de círculos concêntricos. Sua estrutura pode ser vista como **losangos empilhados ou encaixados**, cuja repetição ajuda a formar os anéis circulares.

A observação importante é que esses losangos também estabelecem **linhas em diferentes ângulos**. Portanto, a mesma estrutura geométrica pode oferecer duas referências ao mesmo tempo:

1. **Referência circular:** os conjuntos de peças formam anéis concêntricos ao redor do centro.
2. **Referência angular:** as arestas e diagonais dos losangos formam direções inclinadas que atravessam setores e podem conectar posições de anéis diferentes.

Isso amplia a interpretação do Estudo 009: as coordenadas cartesianas e polares localizam os registradores, enquanto a estrutura de losangos pode fornecer direções e relações de distância entre eles.

## 2. Por que a lei dos cossenos entra aqui

A lei dos cossenos calcula a distância entre dois pontos quando conhecemos duas distâncias e o ângulo entre elas.

Para dois registradores descritos a partir do centro da Cidade:
- primeiro registrador a uma distância radial **r₁**;
- segundo registrador a uma distância radial **r₂**;
- diferença angular entre eles **Δθ**.

A distância reta entre os dois é:

```text
d² = r₁² + r₂² - 2*r₁*r₂*cos(Δθ)
d  = sqrt(r₁² + r₂² - 2*r₁*r₂*cos(Δθ))
```

Essa é a lei dos cossenos aplicada ao triângulo formado pelo centro e pelos dois registradores.

Ela permite calcular a distância geométrica entre registradores em anéis diferentes, inclusive quando não estão alinhados radialmente.

## 3. Caso especial: dois registradores no mesmo anel

Quando os dois registradores estão no mesmo anel, temos r₁ = r₂ = r. A fórmula fica:

```text
d² = 2*r²*(1 - cos(Δθ))
d  = 2*r*sin(Δθ/2)
```

Essa distância é a corda do círculo, isto é, a linha reta entre os dois registradores. Ela não é igual ao percurso pela borda do anel, que acompanha o arco circular.

É importante distinguir:
- **corda:** distância reta;
- **arco:** distância ao longo do anel;
- **rota da malha:** percurso pelas conexões físicas disponíveis.

## 4. Losangos e diagonais

Um losango possui lados iguais e duas diagonais. Se o lado mede **s** e um dos ângulos internos mede **φ**, suas diagonais têm comprimentos:

```text
diagonal maior/menor:
d₁ = 2*s*cos(φ/2)
d₂ = 2*s*sin(φ/2)
```

A identificação de qual expressão representa a diagonal maior depende de φ ser agudo ou obtuso; os comprimentos podem ser tratados sem atribuir previamente uma orientação à peça.

Na Cidade, essas diagonais e os lados inclinados podem estabelecer linhas angulares entre registradores. A lei dos cossenos permite calcular distâncias em triângulos formados por essas linhas, enquanto a geometria do losango ajuda a descrever as relações internas de cada peça.

**Atenção:** uma diagonal geométrica só é uma rota de comunicação se o projeto incluir essa ligação como aresta física. A fórmula mede distância; não cria conexão.

## 5. Como isso se relaciona aos versores

No Estudo 009, foram definidos:
- versor radial: direção para dentro/fora do centro;
- versor tangencial: direção ao redor do anel.

As linhas angulares dos losangos podem ser descritas como combinações dessas direções. Em termos geométricos, uma direção inclinada pode ter componente radial e componente tangencial.

Isso cria uma linguagem comum:
- coordenadas cartesianas: posição (x, y);
- coordenadas polares: raio e ângulo (r, θ);
- versores: direção local;
- lei dos cossenos: distância entre posições com ângulo conhecido;
- losangos: unidades geométricas que organizam arestas e diagonais.

## 6. Experimento proposto

Escolher pares de registradores em anéis iguais e diferentes. Para cada par, calcular:

1. distância reta pela lei dos cossenos;
2. comprimento do arco, quando estiverem no mesmo anel;
3. comprimento das rotas pelas arestas circulares, radiais e diagonais realmente existentes;
4. quantidade de saltos da rota;
5. diferença entre distância geométrica e custo da rota.

Depois comparar:
- rota radial seguida de rota circular;
- rota por linhas angulares dos losangos;
- rota mista.

A comparação deve usar as mesmas posições e a mesma lista de conexões. Se uma linha angular não existir como conexão física, ela pode ser usada como referência geométrica, mas não como caminho de dados.

## 7. Hipóteses e limites

### Hipóteses
- Os losangos empilhados podem explicar simultaneamente a formação dos anéis concêntricos e das linhas angulares.
- As linhas angulares podem oferecer conexões diagonais úteis entre registradores.
- A lei dos cossenos pode ajudar a comparar distâncias entre registradores em anéis diferentes.
- A combinação de losangos, triângulos e versores pode simplificar o modelo geométrico da Cidade.

### Ainda não demonstrado
- Que as linhas angulares reduzem o número de saltos.
- Que uma distância reta menor produz menor latência.
- Que a estrutura losangular reduz energia, congestionamento ou calor.
- Que todas as diagonais geométricas devem virar conexões físicas.

## 8. Próximo passo

Marcar no desenho quais segmentos formam cada losango e quais registradores são seus vértices. Atribuir coordenadas 2D aos vértices e ângulos às linhas. Em seguida, aplicar a lei dos cossenos a pares de registradores e comparar as distâncias com os caminhos reais do grafo.

**Conclusão provisória:** os losangos não precisam ser vistos apenas como peças que, empilhadas, produzem círculos concêntricos. Eles também podem organizar uma rede de direções angulares. A lei dos cossenos fornece uma ferramenta para medir as distâncias associadas a essas direções, enquanto o grafo da Cidade determina quais delas são caminhos físicos de comunicação.
