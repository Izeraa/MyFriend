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


## 3.1. Estimativas preliminares de GPU e núcleo Firestorm

Foram localizadas duas estimativas informais de área em uma discussão técnica do AnandTech Forums. O autor declara que fez medições aproximadas sobre imagens do die, portanto os valores não têm o mesmo grau de confiabilidade de um floorplan técnico publicado com método metrológico.

| Região | Área aproximada (mm²) | Unidades / 1.000 | Proporção | Confiança |
|---|---:|---:|---:|---|
| GPU de 8 núcleos | 25,6 | 215,29 | 21,53% | Baixa — medição informal por imagem |
| Conjunto de 4 núcleos Firestorm | 18,0 | 151,37 | 15,14% | Baixa — medição informal por imagem |

**Separação de cache:** os 3,500539165 mm² do L2 Firestorm continuam em linha própria na tabela anterior. A estimativa de 18 mm² foi descrita como área dos quatro núcleos Firestorm, mas a fonte não documenta com precisão os limites usados no desenho. Por isso, não podemos garantir ainda que a estimativa exclua toda a lógica de apoio ou que seus limites coincidam exatamente com os do bloco anotado. Manteremos o cache separado provisoriamente e revisaremos essa fronteira quando tivermos uma imagem de maior resolução ou um floorplan mais detalhado.

A soma aritmética das linhas já levantadas (GPU + quatro Firestorm + três caches) é aproximadamente **427,12 unidades** na escala de 1.000. Isso não é uma cobertura validada de 42,712% do die: há incerteza nas duas estimativas informais, e a delimitação de blocos pode incluir ou excluir lógica compartilhada. Não usar esse subtotal como distribuição final.

## 3.2. Atualização do quadro de trabalho

| Região | Unidades / 1.000 | Estado |
|---|---:|---|
| GPU | 215,29 | Estimativa informal; precisa de medição por pixels |
| 4 núcleos Firestorm | 151,37 | Estimativa informal; fronteira física a confirmar |
| 4 núcleos Icestorm (sem L2) | 43,82 | Derivada de estimativa do A14; baixa confiança |
| Cache L2 Firestorm | 29,44 | Estimativa secundária publicada |
| Cache L2 Icestorm | 10,34 | Estimativa secundária publicada |
| Cache SLC | 20,68 | Estimativa secundária publicada |
| **Soma provisória anterior** | **427,12** | **Antes da estimativa Icestorm; não validada** |
| **Soma incluindo Icestorm estimado** | **470,94** | **Não validada; inclui estimativas de baixa confiança** |



## 3.3. Conjunto Icestorm — estimativa por comparação com o A14

Não foi localizada, nesta etapa, uma medição direta e confiável em mm² dos quatro núcleos Icestorm do M1 isolados do cache. Há, porém, uma estimativa publicada para o Apple A14: aproximadamente **6,44 mm² para os quatro Icestorm com o respectivo cache L2 incluído**. O A14 e o M1 usam o processo TSMC de 5 nm e ambos possuem quatro núcleos Icestorm. Uma comparação baseada em dados da TechInsights indica que a área do bloco de CPU de eficiência permaneceu aproximadamente igual entre A14 e M1.

Usaremos essa evidência apenas como aproximação transferida do A14 para o M1:

| Etapa | Área (mm²) | Unidades / 1.000 | Proporção |
|---|---:|---:|---:|
| 4 Icestorm + L2 (estimativa A14 aplicada ao M1) | 6,44 | 54,16 | 5,42% |
| Cache L2 Icestorm já registrado para M1 | 1,228958081 | 10,34 | 1,03% |
| **4 núcleos Icestorm, excluindo L2 por subtração** | **5,211041919** | **43,82** | **4,38%** |

A linha de 6,44 mm² representa o conjunto com cache e **não deve ser somada novamente** ao quadro geral, pois o cache L2 Icestorm já está contabilizado em separado. Para estimar apenas os núcleos, subtraímos o valor de cache L2 do M1 (1,228958081 mm²) da estimativa do conjunto (6,44 mm²).

**Limitação importante:** esta subtração combina uma estimativa visual aproximada do A14 com uma estimativa de área de cache publicada para o M1. Portanto, 5,211 mm² e 43,82 unidades são valores derivados e de baixa confiança, não uma medição direta dos núcleos Icestorm do M1. A comparação A14/M1 também não garante que cada limite de bloco e toda a lógica auxiliar sejam idênticos.


## 4. Interpretação para a Cidade Triangular

Como a escala da Cidade Triangular também usa 1.000 unidades (os 1.000 losangos), a correspondência proporcional preliminar é:

- Cache L2 Firestorm: aproximadamente 29,44 unidades de área;
- Cache L2 Icestorm: aproximadamente 10,34 unidades de área;
- Cache SLC: aproximadamente 20,68 unidades de área;
- Subtotal: aproximadamente 60,45 unidades de área.

**Atenção:** unidades fracionárias nesta etapa não significam que um componente ocupará uma fração física de losango no desenho final. Primeiro calculamos as proporções; depois estudamos o encaixe geométrico e a distribuição entre losangos inteiros, sem arredondar cada componente isoladamente e acumular erro.

Também não devemos assumir que um componente corresponde a um único losango. Uma peça pode ocupar vários losangos, e a forma e a conectividade da malha podem exigir adaptações.

## 5. O que estes números ainda não representam

- As áreas dos caches L2 são contabilizadas separadamente dos núcleos. Firestorm e GPU ainda dependem de estimativas informais; Icestorm foi derivado por comparação com o A14, e não medido diretamente no M1.
- Não são uma medição completa da GPU, Neural Engine, interfaces de memória ou demais controladores.
- Não demonstram eficiência, desempenho, consumo ou superioridade arquitetural.
- Não determinam, por si só, a área física final de fabricação da Cidade Triangular.

A área de cache é apenas uma parte das regiões que precisamos medir. A planta anotada do M1 identifica blocos como GPU, CPUs Firestorm e Icestorm, Neural Engine, SLC, lógica compartilhada e interfaces de memória, mas nem todos possuem uma área individual publicada e verificável.

## 6. Próximas medições

1. Obter imagem original do die em alta resolução e medir GPU e conjunto Firestorm por pixels, registrando os limites adotados.
2. Medir o conjunto Icestorm e separar seu cache L2, evitando dupla contagem.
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
- AnandTech Forums, discussão técnica com estimativas informais de GPU (~25,6 mm²) e conjunto de quatro núcleos Firestorm (~18 mm²), explicitamente descritas como medições aproximadas:  
  https://forums.anandtech.com/threads/apple-silicon-soc-thread.2587205/page-76
- TechPowerUp, análise do Apple A14 baseada em imagens de die da ICmasters/SemiAnalysis; estima aproximadamente 6,44 mm² para os quatro Icestorm com cache L2:  
  https://www.techpowerup.com/273981/apple-a14-soc-put-under-the-microscope-die-size-and-transistor-density-calculated
- Tom's Hardware, comparação dos floorplans A14 e M1 com dados da TechInsights; indica que os núcleos de eficiência mantiveram aproximadamente o mesmo tamanho:  
  https://www.tomshardware.com/news/apple-m1-vs-apple-m14-floorplans
- EE Times China, análise do die A14 e estimativa separada para a área do cache L2 Icestorm:  
  https://www.eet-china.com/mp/a295200.html

## 8. Nota de rigor

Os valores de cache acima são transcritos de uma análise técnica secundária, não de uma especificação oficial da Apple. A área total de 118,91 mm² vem da referência acadêmica da UC Berkeley. Como as fontes e os métodos de medição não são idênticos, estes números devem ser tratados como **base preliminar de trabalho**, não como metrologia definitiva.

A escala de 1.000 unidades é uma convenção matemática do projeto. Ela facilita a comparação por proporção e pode ser reduzida depois, sem alterar a quantidade de 1.000 losangos nem as proporções pretendidas.


## Neural Engine (16 núcleos) — estimativa visual preliminar

O Apple M1 possui um Neural Engine de 16 núcleos. A planta anotada do die publicada pela TechInsights identifica uma região própria como “NPU”. A análise comparativa da TechInsights entre A14 e M1 informa fator de área de 0,9 para o NPU do M1 em relação ao A14, descrevendo-o como aproximadamente do mesmo tamanho. Isso é evidência comparativa, não uma área absoluta em mm².

### Estimativa por proporção de pixels

Foi feita uma leitura visual preliminar da imagem anotada do die M1 disponibilizada pela TechInsights (imagem exibida em 512 × 480 px). Tomando a região delimitada como NPU e comparando sua área aproximada em pixels com a área total visível do die, a fração fica em torno de 3,4% do die.

Na escala normalizada de 1.000 unidades:

- Neural Engine: aproximadamente **34 unidades**.
- Percentual aproximado: **3,4%**.
- Área física equivalente, se aplicada a referência de 118,91 mm²: cerca de **4,0 mm²**.

**Confiança: baixa / estimativa visual.** A imagem é pequena, as fronteiras do bloco são traçadas sobre a fotografia e a delimitação pode incluir ou excluir lógica periférica. O valor de 34 unidades deve ser tratado como hipótese de trabalho, não como medida oficial. A estimativa em mm² é apenas uma conversão derivada e não deve ser confundida com medição direta.

Fontes:
- TechInsights, comparação A14/M1: fator NPU de 0,9 e imagens dos dies: https://www.techinsights.com/ko/node/33562
- TechInsights, imagem anotada do die M1: https://www.techinsights.com/sites/default/files/2021-01/m1-die-photo_0.jpg
- UC Berkeley EECS151, referência de área total do M1 (118,91 mm²): https://www-inst.eecs.berkeley.edu/~eecs151/fa23/static/lectures/lec02.pdf#page=6
- Tom's Hardware, especificação de 16 núcleos neurais do A14 e ressalva sobre a qualidade da imagem usada na estimativa: https://www.tomshardware.com/news/apple-a14-bionic-revealed

Próximo passo: medir os blocos de interface de memória (controladores DDR/PHY), distinguindo canais físicos, lógica de controle e regiões de I/O; não somar toda a faixa de borda como se fosse apenas controlador.


## Interface de memória LPDDR4X — controlador + PHY

A análise da SemiAnalysis sobre os dies M1 e M2 estima que o conjunto **controlador de memória + PHY** dedicado à interface LPDDR4X de 128 bits do M1 ocupa aproximadamente **8,1 mm²**. A fonte compara esse conjunto com o equivalente do A15 (4,3 mm² para 64 bits LPDDR4X) e com o M2 (14 mm² para 128 bits LPDDR5).

O M1 utiliza uma interface LPDDR4X de 128 bits, organizada em oito canais de 16 bits. A análise de floorplan do AnandTech, reproduzida em materiais técnicos, mostra os canais distribuídos junto às bordas superiores e laterais do die. A região visível não deve ser confundida com uma área exclusivamente de controlador: inclui a implementação física da interface, especialmente os PHYs.

### Normalização

Referência do die M1: 118,91 mm².

- Área estimada de controlador + PHY: **8,1 mm²**.
- Proporção: **6,81%** do die.
- Escala normalizada: **68,12 unidades / 1.000**.

Fórmula: (8,1 / 118,91) × 1.000 = 68,12 unidades.

**Classificação: estimativa técnica publicada, confiança média.** A SemiAnalysis atribui o valor ao conjunto controlador + PHY; a fonte não fornece uma divisão pública confiável entre a lógica do controlador e os circuitos PHY. Portanto, registrar como um único conjunto nesta etapa. Não dividir 8,1 mm² arbitrariamente entre subcomponentes.

Também não somar novamente a região visual dos oito canais do floorplan: ela é uma representação espacial da mesma interface, não um componente adicional.

Fontes:
- SemiAnalysis, “Apple M2 Die Shot and Architecture Analysis – Big Cost Increase And A15 Based IP”, 10 de junho de 2022, seção “Memory controller + PHY”: https://semianalysis.com/2022/06/10/apple-m2-die-shot-and-architecture/
- Tom's Hardware, “Die Shots of Apple's A14 Bionic & M1 SoCs Compared”: https://www.tomshardware.com/news/apple-m1-vs-apple-m14-floorplans
- HPI, slide com floorplan anotado do M1: https://hpi.de/oldsite/fileadmin/user_upload/fachgebiete/rabl/Lectures/WiSe_2023/LSDBR/DBR2023_01_StreamProcessing_Tilmann_Rabl.pdf#page=30
- UC Berkeley EECS151, área de referência do M1: 118,91 mm²: https://www-inst.eecs.berkeley.edu/~eecs151/fa23/static/lectures/lec02.pdf#page=6

Próximo passo: investigar os blocos de I/O de alta velocidade (Thunderbolt/USB4, PCIe e respectivas PHYs), sem confundi-los com a interface LPDDR4X já contabilizada.


## I/O de alta velocidade — Thunderbolt/USB4, PCIe e PHYs

### O que as fontes permitem afirmar

A análise do die shot e a documentação técnica identificam no M1 blocos associados a Thunderbolt/USB4 e PCI Express Gen 4. Uma análise visual mais recente do die identifica regiões rotuladas como controladores Thunderbolt e I/O PHYs para PCIe/USB. O artigo também compara diferentes interpretações da topologia PCIe e relaciona controladores a dispositivos conectados no sistema.

A EE Times ressalta que a Apple não publicou uma correspondência oficial entre todos os nomes funcionais e suas posições físicas no die. A própria análise de teardown alerta que nem todos os blocos funcionais podem ser identificados com segurança apenas pela fotografia do chip.

### Decisão de contabilização

**Área física: não contabilizada nesta etapa.**

Não foi encontrada, nas fontes públicas consultadas, uma medida confiável em mm² que delimite separadamente:
- controladores Thunderbolt/USB4;
- PHYs Thunderbolt/USB;
- controlador(es) PCIe;
- PHYs PCIe;
- lógica de interconexão compartilhada.

A fotografia anotada permite reconhecer regiões candidatas, mas não estabelece limites de silício suficientemente confiáveis para calcular uma área. A área total não identificada do M1 também impede atribuir automaticamente todo espaço residual a esses blocos.

Portanto, **não adicionar unidades à soma normalizada ainda**. Não somar regiões rotuladas por interpretações diferentes do mesmo die, nem assumir que cada porta externa corresponde a um bloco físico independente.

### Classificação provisória para o inventário

| Grupo funcional | Estado |
|---|---|
| Thunderbolt / USB4 — controladores | Identificado funcionalmente; área pendente |
| USB — PHYs / I/O PHYs | Região candidata identificada; área pendente |
| PCIe — controlador e PHYs | Identificado funcionalmente; topologia física/área pendente |
| Lógica compartilhada de I/O | Não delimitada; área pendente |

**Confiança:** média para a existência das funções e identificação aproximada das regiões; baixa para a interpretação detalhada de cada retângulo do die; nenhuma estimativa de área foi aceita.

Fontes:
- Vengineer, “Apple M1 の キレイな Die shot を眺めてみて！” (2026-05-24), análise visual de Thunderbolt, PCIe e I/O PHYs: https://vengineer.hatenablog.com/entry/2026/05/24/080000
- EE Times, “Exposing Apple Mini M1 SoC”, lista funções Thunderbolt/USB4 e PCIe e adverte que nem todos os blocos têm localização física identificável: https://www.eetimes.com/exposing-apple-mini-m1-soc/3/
- EE Times Asia, “Teardown: Identifying Apple M1’s Distinct Circuit Blocks”: https://www.eetasia.com/teardown-identifying-apple-m1s-distinct-circuit-blocks/
- TechInsights, relatório de floorplan M1, que inclui identificação de blocos, dimensões e percentuais de utilização (relatório comercial): https://www.techinsights.com/products/dfr-2012-801

Próximo passo: estudar os blocos de mídia e imagem (ISP, codificação/decodificação de vídeo e processamento de áudio), mantendo as funções que não têm limites públicos identificáveis como pendentes.


## Processamento de mídia, imagem e áudio

### Funções confirmadas no Apple M1

A documentação oficial da Apple confirma a presença dos seguintes recursos dedicados:
- **ISP (Image Signal Processor):** processamento do sinal da câmera, incluindo redução de ruído, faixa dinâmica e balanço de branco.
- **Media Engine:** mecanismos dedicados e eficientes para codificação e decodificação de vídeo.
- **Processamento de áudio:** bloco/recursos dedicados de áudio identificados na descrição funcional do SoC.
- **Display Engine:** lógica de exibição e saída de vídeo, que deve ser tratada separadamente do ISP e do Media Engine.

A Apple também informa que o M1 inclui aceleradores de aprendizado de máquina na CPU e GPU. Eles não devem ser somados automaticamente ao Neural Engine: são blocos funcionais distintos, mas suas fronteiras físicas precisam ser identificadas.

### Área física e normalização

**Nenhuma área foi adicionada à soma nesta etapa.**

As fontes públicas confirmam a existência das funções, mas não fornecem dimensões confiáveis em mm² para delimitar separadamente ISP, Media Engine, processador de áudio e Display Engine no die M1. A análise da EE Times destaca que muitos blocos funcionais anunciados não têm localização física oficialmente identificada pela Apple. A planta anotada da Berkeley mostra regiões como Shared Logic e outras áreas sem uma correspondência inequívoca com cada função de mídia.

O vídeo técnico de High Yield baseado em die shots de alta resolução apresenta uma análise visual dos blocos de Display Engine, ISP e Media Engine, mas a descrição pública consultada não fornece medidas em mm² verificáveis para cada bloco. Não converter estimativas visuais sem limites definidos em unidades da Cidade Triangular.

| Bloco | Função confirmada | Área em mm² | Unidades / 1.000 |
|---|---|---:|---:|
| ISP | Sim | Pendente | Pendente |
| Media Engine (encode/decode) | Sim | Pendente | Pendente |
| Processamento de áudio | Sim | Pendente | Pendente |
| Display Engine | Sim | Pendente | Pendente |
| Aceleradores ML na CPU/GPU | Sim | Pendente | Pendente |

**Confiança:** alta para a existência das funções (documentação oficial); baixa para sua localização física individual; área não medida.

Fontes:
- Apple, “M1 Overview”: https://www.apple.com/euro/business/mac/pdf/Apple-at-Work-M1-Overview.pdf
- Apple Newsroom, “Apple unleashes M1”: https://www.apple.com/sg/newsroom/2020/11/apple-unleashes-m1/
- EE Times Asia, “Apple Mini M1 SoC Teardown”: https://www.eetasia.com/apple-mini-m1-soc-teardown/
- EE Times, “Exposing Apple Mini M1 SoC”, página 3: https://www.eetimes.com/exposing-apple-mini-m1-soc/3/
- UC Berkeley EECS151, planta anotada do M1: https://www-inst.eecs.berkeley.edu/~eecs151/fa23/static/lectures/lec02.pdf#page=6
- High Yield, “Apple M1 Chip Deep-Dive” (análise visual de die shots de alta resolução; capítulos sobre Display Engine, ISP e Media Engine): https://www.youtube.com/watch?v=mHEWMiHgyU8

Próximo passo: investigar os blocos de segurança e armazenamento — Secure Enclave, aceleradores criptográficos e controlador SSD — mantendo funções e áreas físicas separadas.
