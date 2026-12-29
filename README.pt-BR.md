<p align="center">
  <img src="docs/img/cover/cover-pt-br.png" alt="Capa do Librarian: Graph Engine testa sem explicar, Evidence Builder organiza e seleciona, os agentes interpretam fora do núcleo" width="100%">
</p>

<h1 align="center">Librarian</h1>

<p align="center">
  <em>Condensar fatos a partir de vapores de nuances.</em>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-111111?style=flat-square" alt="Licença: Apache-2.0"></a>
  <img src="https://img.shields.io/badge/rust-stable-111111?style=flat-square" alt="Rust">
  <img src="https://img.shields.io/badge/analisa-Rust%20%C2%B7%20Python-111111?style=flat-square" alt="Analisa Rust e Python">
  <img src="https://img.shields.io/badge/status-em%20reestrutura%C3%A7%C3%A3o-111111?style=flat-square" alt="Status: em reestruturação">
</p>

<p align="center">
  <a href="README.md">English</a> · <strong>Português</strong>
</p>

---

## Inspiração

O Librarian é um **bibliotecário de evidências para código**, inspirado no Bibliotecário de *Snow Crash*, de Neal Stephenson. No romance, ele é um programa que acha e organiza o que está escrito sobre religiões antigas, mitos e línguas, e é a ele que Hiro recorre na investigação. Ele entrega os fatos (aqui, o que está escrito no código) e conta o que outros pesquisadores já concluíram (o acervo, aprovado por uma pessoa).

Algumas histórias mudam conforme o povo que as conta. A deusa Asherah passa pelos mitos sumérios, babilônios e hebreus, e nem sempre com o mesmo nome: são caminhos diferentes que se cruzam. O Bibliotecário mostra esses caminhos (aqui, a ambiguidade: a linha tracejada).

Mas, quando Hiro quer saber por que o sumério desapareceu, ele conta o que se sabe, que o povo foi conquistado, e para ali (aqui, a lacuna). Sendo só um programa, estaria *"on very thin ice to speculate"*: especular seria pisar em gelo fino. Quem liga os pontos e conclui é Hiro.

Essa é a filosofia do Librarian: entregar tudo o que está escrito e parar onde o gelo fica fino. O projeto é a biblioteca, e o que está escrito nela, o código, é a fonte da verdade. Cada arquivo é um livro, cada classe (no Rust, o tipo com o seu `impl`) é um capítulo, cada função ou método é uma passagem, e cada chamada é uma referência de uma passagem a outra. O que explica uma passagem pode estar a uma referência de distância ou a vinte, e estar perto não é o mesmo que importar. O grafo é o mapa dessas referências.

Os agentes fazem o papel de Hiro: perguntam, interpretam e concluem. O bibliotecário acha a passagem de partida, segue as referências, agrupa o que encontrou e entrega com etiquetas honestas:

- **linha cheia:** "esta referência é certa", porque o código diz (um tipo escrito, um import, o escopo);
- **linha tracejada:** "pode ser esta ou aquela passagem". Ele mostra as candidatas lado a lado e não escolhe por você;
- **lacuna:** "esta eu não sei". Dali em diante é gelo fino: ele avisa e para, em vez de adivinhar;
- **fora do projeto:** "a referência é certa, mas continua em outra biblioteca", e ele para ali.

Quando uma passagem é citada pelo nome de um capítulo que só a herdou, o bibliotecário confere em qual capítulo ela foi escrita de fato. Um livro que ele não conseguiu ler aparece como lacrado, nunca como em branco. E o acervo são as notas de quem pesquisou antes, conferidas por pessoas: o que se aprende numa pergunta fica guardado para as próximas.

Ele não interpreta o conteúdo, não mede, não executa, não propõe mudanças e não fala com modelos de linguagem. Isso é trabalho dos agentes. O que ele garante é que tudo o que entrega aponta para bytes reais do projeto. Ele foi feito para declarar o que ficou de fora; os limites conhecidos estão [abaixo](#limitações-conhecidas).

A frase do topo adapta uma linha do mesmo romance.

> **Em reestruturação (desde 30/11/2026).** Este README descreve o Librarian para onde o projeto está indo. Partes já existem, outras estão sendo construídas passo a passo, e o que muda em cada passo está em [Estado da reestruturação](#estado-da-reestruturação). As versões anteriores, com o envio ao modelo, a medição e a Escada, estão no [histórico](docs/historico/).

## Objetivo

Construir uma camada determinística de evidências para análise de código, em que toda ligação seja rastreável até a sua origem no projeto e receba uma classificação explícita de certeza. O Librarian reduz falsas conclusões ao separar relações observadas, candidatos ambíguos, lacunas e limites da análise. Agentes podem interpretar essa evidência, mas hipóteses não são promovidas a fatos sem verificação humana.

> **Confiabilidade = evidência rastreável + regras determinísticas + classificação explícita da incerteza + validação humana + limites declarados.**

## O problema

Um agente que analisa um projeto costuma receber contexto demais, ou escolher sozinho o que ler. Nos dois casos, a resposta pode soar correta sem que dê para saber de onde ela veio, e o pior erro não é a falta de informação: é o **caminho falso**, uma ligação afirmada com certeza que não existe. É pisar em gelo fino sem avisar ninguém.

O Librarian separa duas coisas: **o que o código afirma** e **o que alguém interpreta**. A primeira é mecânica e conferível, e fica com ele. A segunda fica com os agentes e com as pessoas.

## Como funciona

```mermaid
flowchart LR
    Q[Pergunta do agente] --> N[Nós de entrada]
    N --> P[Percurso pelas ligações]
    P --> E[Entrega pelo contrato]
    E --> A[Agente interpreta]
    A -->|lacuna| C{Mais evidência?}
    C -->|até 3 pedidos| P
    C -->|sem resposta| H[Pessoa decide]
    H --> F[Acervo de fatos]
    F -. reaproveitado .-> E
```

_Este é o fluxo completo. Hoje o Librarian já monta e confere as ligações; guardar, percorrer e entregar são os passos 6 e 7._

1. **A pergunta** chega em linguagem natural, e o Librarian acha o nó ou os nós de entrada no grafo. *Hoje os nós de entrada são informados à mão; a busca pelo léxico volta depois da reestruturação.*
2. **O percurso** segue as referências como um compilador: segue as linhas cheias, segue as tracejadas que uma pessoa confirmou, e **para** nas tracejadas sem confirmação, nas lacunas e nos limites de profundidade. Cada parada é declarada.
3. **A entrega**, conforme o pedido: as fichas sem acervo, as fichas com os fatos validados por pessoas, ou o caminho inteiro. Sempre com **selos** (o que vale para a evidência inteira), **lacunas** (o que não se sabe) e **o que ficou de fora**.
4. **O ciclo da lacuna:** o agente pode pedir mais evidência até 3 vezes. Sem resposta, uma pessoa decide, e o fato vai para o acervo, onde é reaproveitado nas próximas perguntas.

### O visto é só de pessoa

Uma tracejada vira caminho seguido quando uma pessoa dá o **visto**: "conferi, é este". O visto fica num registro à parte, só de acréscimo, que nunca apaga o que a regra disse. Se o código mudar, o visto passa para "a revisar". O agente propõe, a pessoa valida.

### Etiquetas honestas no caminho

Cada ligação da entrega diz o que o percurso fez com ela, como a anotação que o bibliotecário deixa ao lado de cada referência:

| Situação | Etiqueta (`traversal`) |
|---|---|
| Ligação certa para o projeto, ou tracejada com visto | `followed`: "fui até lá, está aqui" |
| Tracejada sem visto | `not_followed`: "há mais de uma leitura; falta alguém conferir" |
| Ligação certa para fora do projeto (ex.: uma biblioteca) | `out_of_project`: "continua em outra biblioteca" |
| Lacuna | `gap`: "daqui em diante é gelo fino" |
| O percurso bateu no limite | `cut`: "parei aqui; há mais referências adiante" |

Cada ligação também diz **que tipo de relação** é (`call`, `field_read`, `field_write`, `control_dependence`). Os tipos que o Librarian ainda não calcula são declarados em toda entrega, para o silêncio não parecer "não existe".

O formato inteiro está no [contrato de entrega v0](docs/plano/contrato/delivery-v0.schema.json), com [exemplos](docs/plano/contrato/exemplos/).

### O que já funciona hoje

#### Como uma chamada vira ligação

```mermaid
flowchart LR
  A["Código do projeto<br/>Rust e Python"] --> B["Leitores<br/>syn e o parser de Python do Ruff"]
  B --> C["Edição imutável<br/>com hashes"]
  C --> D["Grafo de símbolos<br/>funções, métodos, classes"]
  D --> E{"Cada chamada:<br/>qual é o alvo?"}
  E -->|"o tipo diz"| F["Linha cheia"]
  E -->|"o tipo diz, e é<br/>de uma biblioteca"| G["Linha cheia<br/>para fora do projeto"]
  E -->|"pode ser A ou B"| H["Linha tracejada<br/>com as candidatas"]
  E -->|"não dá para saber"| I["Lacuna com o motivo<br/>sem candidata, acima do limite,<br/>acesso dinâmico, macro"]
  B -.->|"arquivo que não conseguiu ler"| K["Arquivo declarado<br/>como não lido"]
```

#### Como se confere que a ligação está certa

```mermaid
flowchart LR
  A["Amostra conferida por pessoa<br/>no código-fonte"] --> B["Portão roda o Librarian<br/>em 3 projetos"]
  B --> C["Cada chamada ganha uma categoria<br/>correta, ambígua, sem candidato..."]
  C --> D{"Piorou ou mudou<br/>fora do previsto?"}
  D -->|"não"| E["Aprovado"]
  D -->|"sim"| F["Reprovado:<br/>volta para o código"]
  E -.->|"se mudou, a pessoa aprova"| H["Linha de base nova"]
  C -.->|"ligação falsa"| J["Não entra na base<br/>sem decisão"]
```

_A aprovação da linha de base é uma regra de trabalho do projeto: o programa não a impõe._

## O que o Librarian não faz

| Não faz | Quem faz |
|---|---|
| Interpretar o código ou explicar o que ele significa | Os agentes |
| Medir desempenho, executar o projeto, propor mudanças | Os agentes (impacto, performance, experimentos) |
| Falar com um modelo de linguagem | Os agentes |
| Transformar uma hipótese em fato | Uma pessoa |
| Gerar texto na hora | Ninguém: avisos e recusas têm um código fixo, de um catálogo único |

## Rastreabilidade

- **Fontes:** a *edition* guarda os bytes de cada arquivo, com SHA-256, e a verificação refaz a extração sem depender do projeto original. Um hash comprova consistência, não autenticidade.
- **Ligações:** cada ligação aponta o arquivo, as linhas e os bytes que a autorizaram, e de onde veio a certeza (o tipo escrito, o import, o escopo).
- **Vistos:** só de pessoa, num registro só de acréscimo, separado do veredito da regra.
- **Fatos:** guardam a origem completa e são reconferidos a cada edition: **vigente**, **desatualizado** ou **revogado**. Vigente quer dizer que o texto citado continua igual, não que o sentido foi revisto.
- **Pedidos:** cada pedido de entrega é gravado com o seu hash.

Cada mudança de regra passa por um **portão de precisão**: as ligações são comparadas com uma verdade validada à mão (amostras do Healthchecks e do servidor do Polar, em Python, e de um ray tracer, em Rust). Um passo só é aceito se o portão aprovar.

**Medido até aqui (15/12/2026):** nenhuma linha cheia falsa nas amostras validadas dos três projetos (201 chamadas no Polar). Isso vale para essas amostras, não para toda chamada nem para todo projeto.

## Componentes

| Crate | Papel |
|---|---|
| [`librarian-ingest`](crates/librarian-ingest/README.md) | A edition, os extractors (Rust e Python), as ligações, o percurso e o inventário |
| [`librarian-graph-engine`](crates/librarian-graph-engine/WORKFLOW-V0.1.md) | Dossiês e a conferência da query preparada |
| `librarian-core` | Os contratos compartilhados |
| [`librarian-evidence`](crates/librarian-evidence/README.md) | O Evidence Builder: monta, confere e refaz o pacote de evidências de cada pergunta e a sugestão do envelope, só com os dados que recebe; não lê arquivo, não chama o Git nem um modelo |
| [`librarian-llm-engine`](crates/librarian-llm-engine/README.md) | O contrato de afirmações e a conferência mecânica das citações. O envio ao modelo saiu no passo 1 |
| [`librarian-studio`](crates/librarian-studio/README.md) | O servidor local e a página: o balcão onde a pessoa navega pelo grafo, segue as chamadas e prepara as perguntas (o visto chega no passo 6) |

## Estado da reestruturação

Um vício do bibliotecário por vez, com o portão de precisão no fim de cada passo:

| Passo | O que muda | Na analogia | Estado |
|---|---|---|---|
| 0 | A régua de precisão | Separar textos já conferidos à mão, para julgar o catálogo por eles | feito |
| 1 | Sai o que não é do bibliotecário: medição, Escada, Régua, envio ao modelo, prosa, skills, cidade 3D | Devolver a Hiro o que é trabalho de Hiro | feito |
| 2 | Inglês e catálogo único de avisos | Etiquetas padronizadas | feito |
| 3 | Identidade estável de cada símbolo | Número de tombo permanente | feito |
| 4 | "Só um com esse nome" deixa de ser certeza | Parar de chutar pelo título | feito |
| 4b | O tipo escrito no código vira linha cheia | Ler a etiqueta escrita na lombada | feito |
| 5a | Os formatos gravados sem texto para o modelo; arquivo não lido declarado; fatos de agente marcados | Rótulos honestos em cada entrega | feito |
| 5b | O que não vê, declarado nas rotas: macros, acesso dinâmico, por que uma chamada não tem ligação, o limite de nós; selos em cada nó e ligação | Avisar quais páginas ficaram de fora | feito |
| 5c | A resposta por contrato | Conferir o formulário de volta | feito |
| 5d | Endurecer a certeza: as cinco perguntas que ficaram abertas | Rever as etiquetas duvidosas antes de passar a tinta | feito |
| 5e | Um terceiro projeto de teste: o servidor do Polar (Python, FastAPI) | Testar o catálogo numa terceira biblioteca antes de passar a tinta | feito |
| 5f | A verdade do Polar: a amostra validada entra no portão de precisão | O bibliotecário confere as etiquetas da terceira biblioteca | feito |
| 5f2 | O leitor de Python novo (o parser do Ruff), com o antigo mantido para os perfis antigos; sem regra nova | Aprender a ler a escrita nova | feito |
| 5g | Os singletons de serviço: o tipo de uma variável de módulo construída uma vez por uma classe do projeto | Ler o nome escrito no texto antes de chutar pelo título | feito |
| 5h | Os nomes de `TYPE_CHECKING` e as `@overload`: o alvo é o que roda, nunca um nome que só existe para o verificador de tipos nem uma assinatura sem corpo | Ler o livro, não a sinopse da contracapa | feito |
| 5i | O `Self` que um método de classe devolve: `X.from_session(session)` dá um `X` ou uma subclasse, não a classe que escreve o método. Antes, a correção de linhas cheias falsas possíveis | Quem nasce numa família leva o nome dela, não o do escriba | feito |
| 5j | O Python inteiro medido, sem regra nova: as linhas cheias do Polar e do Healthchecks comparadas com um verificador de tipos, e uma amostra das que ele não julga conferida por uma pessoa | Fazer o inventário da biblioteca inteira antes de passar o catálogo à tinta | planejado |
| 5k | Um segundo projeto Rust, grande, o ripgrep: medido e corrigido | Testar o catálogo numa quarta biblioteca, de outra língua | planejado |
| 5l | A verdade do ripgrep: uma amostra validada por uma pessoa, e o quarto projeto no portão de precisão | O bibliotecário confere as etiquetas da quarta biblioteca | planejado |
| 6 | Ligações e vistos guardados | O catálogo à tinta e o carimbo num livro à parte | planejado |
| 7 | Percurso e entrega pelo contrato | Entregar o pacote pelo formulário | planejado |
| 8 | Uma página simples para buscar e dar o visto | O balcão de consulta | planejado |

**Depois do passo 8:** o extrator de Python reescrito sobre o leitor novo, com leitura e escrita de campo separadas; o recorte por relevância; o perfil do Django (rota → view); a busca e o léxico de volta; e os agentes.

O plano completo, as decisões e os relatórios de cada passo estão em [`docs/plano/`](docs/plano/) e [`docs/reports/`](docs/reports/).

## Instalar e executar

**Requisitos:** [Rust](https://www.rust-lang.org/tools/install) stable. Ao abrir a vista Caminho pela primeira vez, conexão para baixar o ELK do jsDelivr (até o passo 8); o resto da página não baixa nada.

```sh
git clone https://github.com/ViniciusSJV/librarian.git
cd librarian
cargo run --release --locked -p librarian-studio
```

Abra <http://127.0.0.1:8765/>. Para outra porta, acrescente `-- --port 9000`. No Windows, um duplo clique em `STUDIO.cmd` compila, sobe o servidor e abre o navegador.

**Onde ficam os dados:** em `.studio/`, na raiz do Librarian, fora do Git. O Librarian só escreve no projeto analisado quando você pede.

**Pela linha de comando:**

```sh
echo '{"project":"meu-projeto","inputs":["src"]}' > sources.json

cargo run --locked -p librarian-ingest --bin librarian_ingest -- generate ../meu-projeto sources.json ./edition
cargo run --locked -p librarian-ingest --bin librarian_ingest -- verify ./edition
cargo run --locked -p librarian-ingest --bin librarian_ingest -- graph ./edition ./graph.json v2
cargo run --locked -p librarian-ingest --bin librarian_ingest -- investigate inventory ./edition
```

## Limitações conhecidas

- **Só o que está escrito.** O Librarian lê nomes e tipos escritos no código e não infere tipos. Homônimos ficam como candidatos (tracejada). Chamadas dentro de macros não são vistas; desde o passo 5b as rotas declaram cada macro que pode esconder uma.
- **Relações de campo não são calculadas** (leitura e escrita), nas duas linguagens, e no Python o extrator de hoje não distingue a escrita da leitura de campo. A entrega declara isso.
- **Dependência de controle** ("B só roda se uma condição em A deixar") não é calculada.
- **Sintaxe de Python que o leitor não aceita.** Desde o passo 5f2 (perfil v12), o leitor de Python é o parser do Ruff, que lê os 40 arquivos do servidor do Polar que o leitor antigo não lia (o `except A, B:` do 3.14 e uma f-string). Um arquivo com t-string ou com default num parâmetro de tipo ainda é recusado inteiro, com o diagnóstico `python_construct_not_supported` (nenhum nos três projetos de teste). Um arquivo não lido não tem nenhuma função nem chamada no grafo, e uma chamada a uma função dele sai como lacuna que diz não haver candidata no projeto, e, desde o passo 5g, a lacuna diz que o arquivo não foi lido (menos quando a função chega por um `__init__.py` que a reexporta). As editions dos perfis v1 a v11 continuam com o leitor antigo.
- **Workspaces Rust com várias crates:** um `use outra_crate::…` sai como linha cheia para fora do projeto mesmo quando essa crate também é analisada. É uma linha cheia falsa conhecida (48 no workspace do próprio Librarian, nenhuma no ray tracer), a corrigir no passo do segundo projeto Rust.
- **Ausência numa vista não prova que ninguém usa.** O Librarian diz o que viu e o que não conseguiu ver.
- **Os 26 fatos do piloto no Healthchecks** foram aprovados pela revisão de um agente, não por uma pessoa. Desde o passo 5a eles saem com o selo `FACTS_APPROVED_BY_AGENT`; nenhum fato sai como revisado por pessoa até existir o campo de quem revisou.
- **Plataforma.** O uso real está registrado só no Windows. O CI roda `cargo test` em Ubuntu e Windows; as baterias de tela da página ficam fora dele e dependem de dados locais.

## Tecnologias

Workspace em Rust, sem banco de dados. Extração com `syn` (Rust) e, no Python, o `ruff_python_parser` do Ruff desde o perfil v12 (o `rustpython-parser` fica para os perfis v1 a v11 e para as anotações escritas como texto), atrás de uma fronteira de extractors com perfis versionados; editions antigas continuam verificáveis. O servidor é HTTP mínimo sobre `std`, e a página é um único `index.html`. Não há embeddings nem busca vetorial.

## Documentação

[Visão e método](docs/plano/visao-e-metodo.md) · [Estado atual](docs/plano/00-estado.md) · [Plano](docs/plano/PLANO.md) · [Decisões](docs/plano/decisoes.md) · [Contrato de entrega v0](docs/plano/contrato/delivery-v0.schema.json) · [Piloto Python 1 (Healthchecks)](docs/reports/PILOTO-1-HEALTHCHECKS.md) · [Histórico](docs/historico/)

## Licença

[Apache License 2.0](LICENSE).
