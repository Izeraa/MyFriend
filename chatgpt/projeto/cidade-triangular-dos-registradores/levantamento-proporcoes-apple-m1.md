# M1 — primeira ficha de áreas e proporções

**Projeto:** Cidade Triangular dos Registradores  
**Status:** levantamento preliminar; valores ainda sujeitos a validação  
**Processador de referência:** Apple M1  
**Área total de referência:** 118,91 mm²  
**Escala matemática de comparação:** 1.000 unidades de área

## 1. Objetivo

Normalizar a área física do Apple M1 para uma base de 1.000 unidades, tornando os cálculos e a comparação com a Cidade Triangular mais simples.

A Cidade Triangular mantém seus **1.000 losangos**. Cada losango é a unidade de referência da malha. No M1, as 1.000 unidades são uma escala matemática normalizada, não uma área física de 1.000 mm².

A comparação é proporcional: depois de medir as regiões do M1, calculamos quanto cada uma representa do total e usamos a mesma proporção como referência para distribuir os componentes na Cidade Triangular.

## 2. Fórmulas

Para uma região de área física conhecida:

\[
U_i = \frac{A_i}{118{,}91}\times1000
\]

A proporção percentual é:

\[
P_i = \frac{A_i}{118{,}91}\times100
\]

Onde:
- \(A_i\): área física publicada para a região, em mm²;
- \(U_i\): unidades na escala normalizada de 1.000;
- \(P_i\): porcentagem da área total do die.

## 3. Regiões com estimativas de área publicadas

Uma análise técnica publicada sobre o M1 apresenta as seguintes estimativas para três regiões de cache:

| Região | Área publicada (mm²) | Unidades / 1.000 | Proporção |
|---|---:|---:|---:|
| Cache L2 Firestorm | 3,500539165 | 29,44 | 2,9439% |
| Cache L2 Icestorm | 1,228958081 | 10,34 | 1,0335% |
| Cache SLC | 2,459106060 | 20,68 | 2,0680% |
| **Subtotal** | **7,188603306** | **60,45** | **6,0454%** |

Os cálculos foram feitos sem arredondar os valores intermediários. A tabela mostra duas casas decimais nas unidades apenas para facilitar a leitura.

## 4. Interpretação para a Cidade Triangular

Como a escala da Cidade Triangular também usa 1.000 unidades (os 1.000 losangos), a correspondência proporcional preliminar é:

- Cache L2 Firestorm: aproximadamente 29,44 unidades de área;
- Cache L2 Icestorm: aproximadamente 10,34 unidades de área;
- Cache SLC: aproximadamente 20,68 unidades de área;
- Subtotal: aproximadamente 60,45 unidades de área.

**Atenção:** unidades fracionárias nesta etapa não significam que um componente ocupará uma fração física de losango no desenho final. Primeiro calculamos as proporções; depois estudamos o encaixe geométrico e a distribuição entre losangos inteiros, sem arredondar cada componente isoladamente e acumular erro.

Também não devemos assumir que um componente corresponde a um único losango. Uma peça pode ocupar vários losangos, e a forma e a conectividade da malha podem exigir adaptações.

## 5. O que estes números ainda não representam

- Não são a área completa dos núcleos Firestorm ou Icestorm: as estimativas listadas são das respectivas regiões de cache L2.
- Não são uma medição completa da GPU, Neural Engine, interfaces de memória ou demais controladores.
- Não demonstram eficiência, desempenho, consumo ou superioridade arquitetural.
- Não determinam, por si só, a área física final de fabricação da Cidade Triangular.

A área de cache é apenas uma parte das regiões que precisamos medir. A planta anotada do M1 identifica blocos como GPU, CPUs Firestorm e Icestorm, Neural Engine, SLC, lógica compartilhada e interfaces de memória, mas nem todos possuem uma área individual publicada e verificável.

## 6. Próximas medições

1. Delimitar a GPU na imagem do die e estimar sua área por análise de pixels.
2. Medir separadamente as regiões dos núcleos Firestorm e Icestorm, evitando contar seus caches L2 duas vezes.
3. Delimitar Neural Engine, interfaces de memória, lógica compartilhada e outros aceleradores.
4. Registrar para cada região: fonte, método, área, unidades normalizadas, percentual e nível de confiança.
5. Conferir se a soma das regiões medidas é coerente com os 1.000 pontos da escala; manter explicitamente uma parcela não identificada quando necessário.

## 7. Fontes

- UC Berkeley, EECS 151, *Modern (Mostly) Digital Systems-On-A-Chip*, slide 6: identifica o M1 com área de 118,91 mm² e apresenta uma planta anotada dos principais blocos.  
  https://www-inst.eecs.berkeley.edu/~eecs151/fa23/static/lectures/lec02.pdf#page=6
- Hasso Plattner Institute, material de aula *CPU Die II – M1 (2020)*, slide 30: planta anotada do die com GPU, núcleos de desempenho e eficiência, cache SLC, Neural Engine e canais LPDDR4X.  
  https://hpi.de/oldsite/fileadmin/user_upload/fachgebiete/rabl/Lectures/WiSe_2023/LSDBR/DBR2023_01_StreamProcessing_Tilmann_Rabl.pdf#page=30
- EE Times China, análise técnica do die M1, tabela de estimativas de área de cache:  
  https://www.eet-china.com/mp/a295196.html

## 8. Nota de rigor

Os valores de cache acima são transcritos de uma análise técnica secundária, não de uma especificação oficial da Apple. A área total de 118,91 mm² vem da referência acadêmica da UC Berkeley. Como as fontes e os métodos de medição não são idênticos, estes números devem ser tratados como **base preliminar de trabalho**, não como metrologia definitiva.

A escala de 1.000 unidades é uma convenção matemática do projeto. Ela facilita a comparação por proporção e pode ser reduzida depois, sem alterar a quantidade de 1.000 losangos nem as proporções pretendidas.
