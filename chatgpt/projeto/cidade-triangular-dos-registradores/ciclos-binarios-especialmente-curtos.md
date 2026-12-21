# Ciclos Binários Especialmente Curtos
## Estudo 001 — períodos de frações, estados de resto e a Cidade dos Registradores

**Data:** 2026-12-21  
**Status:** investigação matemática exploratória  
**Relações:** divisão binária, aritmética modular, Chuveirinho Reverso e Cidade Triangular dos Registradores.

## 1. Origem da investigação

A pesquisa começou ao observar números ímpares em divisões e tentar aproximá-los por números pares. No exemplo:

\[
35 \quad\text{e}\quad 99
\]

foram escolhidos os pares 36 e 100. A diferença dos produtos cruzados ficou:

\[
36\times99-100\times35=64=2^6.
\]

A identidade geral explica o resultado. Se \(a=A-1\) e \(b=B-1\), então:

\[
A b-B a=A(B-1)-B(A-1)=B-A.
\]

Portanto, o 64 aparece porque \(100-36=64\). É uma identidade algébrica exata, mas não prova, por si só, que a divisão ficou mais simples ou que existe uma vantagem binária automática.

A observação levou a outra pergunta: algumas frações têm expansões binárias periódicas muito curtas? E esses ciclos podem ser úteis como modelo de estados na arquitetura dos registradores?

## 2. Como os bits são gerados

Para uma fração \(n/d\), com \(0\leq n<d\), a expansão binária pode ser produzida repetindo:

\[
2r = qd+r'
\]

onde:

\[
q=\left\lfloor\frac{2r}{d}\right\rfloor\in\{0,1\},
\qquad
r'=2r-qd.
\]

- \(r\): resto atual;
- \(q\): próximo bit binário;
- \(r'\): novo resto;
- \(d\): denominador.

Como existem apenas os restos \(0,1,\ldots,d-1\), um resto acabará se repetindo. Se a fração está simplificada e o denominador é ímpar, a sequência é periódica desde o primeiro bit fracionário.

Quando \(n\) e \(d\) são coprimos e \(d\) é ímpar, o comprimento do período é a menor potência positiva \(k\) que satisfaz:

\[
2^k\equiv1\pmod d.
\]

Esse comprimento é a **ordem multiplicativa de 2 módulo \(d\)**. O período depende do denominador, não do numerador, desde que o numerador seja coprimo com ele.

## 3. Experimento A — comparar 35/99 e 35/97

\[
99-35=64=2^6
\]
\[
97-35=62
\]

Períodos calculados pela ordem multiplicativa:

| Fração | Denominador | Período binário |
|---|---:|---:|
| 35/99 | 99 | 30 bits |
| 35/97 | 97 | 48 bits |

A diferença ser uma potência de 2 não garante um período curto. O período é governado pela estrutura modular do denominador.

## 4. Experimento B — denominadores da forma 35 + 2^n

Mantendo o numerador 35 e variando a potência de 2 acrescentada:

| Fração | Denominador | Período |
|---|---:|---:|
| 35/36 | 36 | 6 bits, após 2 bits iniciais |
| 35/37 | 37 | 36 bits |
| 35/39 | 39 | 12 bits |
| 35/43 | 43 | 14 bits |
| 35/51 | 51 | 8 bits |
| 35/67 | 67 | 66 bits |
| 35/99 | 99 | 30 bits |
| 35/163 | 163 | 162 bits |

A fração 35/36 tem uma parte inicial não periódica porque o denominador contém um fator 2. Depois de dois bits, começa o ciclo de seis bits.

O caso 35/51 chamou atenção:

\[
2^8=256=5\times51+1
\]

Logo, \(2^8\equiv1\pmod{51}\), e o período tem 8 bits.

## 5. Experimento C — diferença fixa de 64

Agora foi mantida a relação \(d=a+64\), variando o numerador ímpar:

| Numerador | Denominador | Período |
|---:|---:|---:|
| 1 | 65 | 12 |
| 3 | 67 | 66 |
| 5 | 69 | 22 |
| 7 | 71 | 35 |
| 9 | 73 | 9 |
| 11 | 75 | 20 |
| 13 | 77 | 30 |
| 15 | 79 | 39 |
| 17 | 81 | 54 |
| 19 | 83 | 82 |
| 21 | 85 | 8 |

Exemplo de ciclo curto:

\[
2^8=256=3\times85+1.
\]

Portanto, o período de 21/85 é 8 bits.

**Correção conceitual:** como os numeradores testados são coprimos com seus denominadores, mudar o numerador não altera o período para um mesmo denominador. O que muda a ordem multiplicativa é o denominador.

## 6. Caminho de estados: exemplo 35/51

Aplicando a regra de dobrar o resto:

| Etapa | Resto atual | Dobro | Bit | Próximo resto |
|---:|---:|---:|---:|---:|
| 1 | 35 | 70 | 1 | 19 |
| 2 | 19 | 38 | 0 | 38 |
| 3 | 38 | 76 | 1 | 25 |
| 4 | 25 | 50 | 0 | 50 |
| 5 | 50 | 100 | 1 | 49 |
| 6 | 49 | 98 | 1 | 47 |
| 7 | 47 | 94 | 1 | 43 |
| 8 | 43 | 86 | 1 | 35 |

O resto retorna a 35. Assim:

\[
\frac{35}{51}=0,\overline{10101111}_2.
\]

O ciclo contém oito estados e oito bits.

## 7. Possível conexão com a Cidade dos Registradores

O percurso pode ser visto como uma máquina de estados:

1. um registrador mantém o resto atual;
2. um deslocamento à esquerda equivale a dobrar o resto;
3. uma comparação/subtração determina o bit seguinte e o novo resto;
4. o novo resto volta ao registrador;
5. um detector de repetição identifica o fechamento do ciclo.

Duas estratégias de memória podem ser comparadas:

- **Histórico explícito:** guardar os restos já visitados e procurar uma repetição;
- **Detecção com memória constante:** usar algoritmos de detecção de ciclo, como Floyd, para encontrar repetição sem guardar toda a lista de estados.

Um ciclo curto significa menos estados distintos a percorrer para descobrir o período daquela fração. Isso pode ser útil em tarefas de análise de períodos, geração de bits ou detecção de ciclos.

**Limite importante:** um período matemático curto não significa automaticamente uma divisão executada em menos ciclos de clock. O hardware ainda precisa realizar comparações, deslocamentos, subtrações e controle. Uma vantagem de desempenho só poderá ser afirmada após definir um circuito, implementar ou simular a arquitetura e comparar a mesma tarefa com uma referência.

## 8. Relação geométrica ainda em aberto

Foi sugerido representar cada resto como uma posição num segmento de comprimento \(d\):

\[
r+(d-r)=d.
\]

Para \(d=51\), por exemplo:

\[
35+16=51,\quad 19+32=51,\quad 38+13=51.
\]

Isso permite visualizar cada resto como uma posição complementar. A ideia de representar as transições por pontos, segmentos, triângulos ou versores permanece uma hipótese de visualização. Ainda não foi demonstrado que essa representação reduz operações ou memória.

## 9. Próximos testes

1. Gerar automaticamente períodos para muitos denominadores ímpares.
2. Agrupar denominadores por ordem multiplicativa de 2.
3. Investigar quais propriedades fatoriais do denominador favorecem períodos curtos.
4. Comparar detecção de ciclos com histórico explícito e com algoritmo de memória constante.
5. Simular a unidade de resto com largura de registrador definida.
6. Medir quantidade de operações, memória, latência e custo de controle.
7. Só depois comparar possíveis implementações na Cidade dos Registradores.
8. Investigar se a representação geométrica dos estados oferece alguma vantagem mensurável.

## 10. Conclusão provisória

Foi demonstrado, por cálculo modular, que determinadas frações têm ciclos binários curtos. Os exemplos 35/51 e 21/85 têm períodos de oito bits.

A descoberta matemática é a relação entre o período e a ordem multiplicativa de 2 módulo o denominador. A possível aplicação arquitetural está em estudar os restos como estados de uma máquina e explorar a detecção de ciclos.

A pesquisa ainda não demonstra um novo método de divisão nem uma melhoria de desempenho de processador.

**Ideia central:** estudar os ciclos binários não apenas como dígitos de uma fração, mas como caminhos de estados que podem ser analisados e eventualmente aproveitados por uma arquitetura de registradores.
