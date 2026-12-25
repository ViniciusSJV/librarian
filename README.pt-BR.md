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

O Librarian é um **bibliotecário de evidências para código**. Cada projeto é uma coleção, como *O Senhor dos Anéis*: cada pacote (no Rust, cada crate) é um volume, cada arquivo é um capítulo, cada classe (no Rust, o tipo com o seu `impl`) é uma seção do capítulo, cada função ou método é uma cena, e cada chamada é uma ligação de uma cena para outra.

Uma cena quase nunca se explica sozinha. Aragorn carrega uma espada quebrada: para entendê-la, é preciso ir à cena em que ela se quebrou, na luta contra Sauron, e à cena em que é reforjada. As três estão em pontos diferentes da história, mas uma leva à outra. Com o código é igual, e o grafo é o mapa dessas ligações.

Os agentes são os pesquisadores que chegam ao balcão com uma pergunta. O trabalho do bibliotecário é achar as cenas certas, seguir as ligações e entregar o material com etiquetas honestas:

- **linha cheia:** "esta ligação é certa", porque o código diz (um tipo escrito, um import, o escopo). É o texto dizer "Andúril": só pode ser aquela espada;
- **linha tracejada:** "pode ser esta ou aquela cena". É o texto dizer só "o rei": pode ser Aragorn ou Théoden;
- **lacuna:** "esta eu não sei". O texto não permite saber, e o bibliotecário diz isso em vez de adivinhar.

Quando uma cena é citada pelo nome de uma seção que só a herdou, o bibliotecário confere em qual seção ela foi escrita de fato. Um capítulo que ele não conseguiu ler aparece como lacrado, nunca como em branco. E o acervo são as notas na margem que pessoas conferiram: o que se aprende numa pergunta fica guardado para as próximas.

Ele não interpreta o conteúdo, não mede, não executa, não propõe mudanças e não fala com modelos de linguagem. Isso é trabalho dos agentes. O que ele garante é que tudo o que entrega aponta para bytes reais do projeto. Ele foi feito para declarar o que ficou de fora; os limites conhecidos estão [abaixo](#limitações-conhecidas).

O nome vem do Bibliotecário de *Snow Crash*, de Neal Stephenson, um programa que guarda conhecimento e responde a partir dele. A frase acima adapta uma linha do mesmo romance.

> **Em reestruturação (desde 30/11/2026).** Este README descreve o Librarian para onde o projeto está indo. Partes já existem, outras estão sendo construídas passo a passo, e o que muda em cada passo está em [Estado da reestruturação](#estado-da-reestruturação). As versões anteriores, com o envio ao modelo, a medição e a Escada, estão no [histórico](docs/historico/).

## O problema

Um agente que analisa um projeto costuma receber contexto demais, ou escolher sozinho o que ler. Nos dois casos, a resposta pode soar correta sem que dê para saber de onde ela veio, e o pior erro não é a falta de informação: é o **caminho falso**, uma ligação afirmada com certeza que não existe.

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
    F -.reaproveitado.-> E
```

_Este é o fluxo completo. Hoje o Librarian já monta e confere as ligações; guardar, percorrer e entregar são os passos 6 e 7._

1. **A pergunta** chega em linguagem natural, e o Librarian acha o nó ou os nós de entrada no grafo. *Hoje os nós de entrada são informados à mão; a busca pelo léxico volta depois da reestruturação.*
2. **O percurso** segue as referências como um compilador: segue as linhas cheias, segue as tracejadas que uma pessoa confirmou, e **para** nas tracejadas sem confirmação, nas lacunas e nos limites de profundidade. Cada parada é declarada.
3. **A entrega**, conforme o pedido: as fichas sem acervo, as fichas com os fatos validados por pessoas, ou o caminho inteiro. Sempre com **selos** (o que vale para a evidência inteira), **lacunas** (o que não se sabe) e **o que ficou de fora**.
4. **O ciclo da lacuna:** o agente pode pedir mais evidência até 3 vezes. Sem resposta, uma pessoa decide, e o fato vai para o acervo, onde é reaproveitado nas próximas perguntas.

### O visto é só de pessoa

Uma tracejada vira caminho seguido quando uma pessoa dá o **visto**: "conferi, é este". O visto fica num registro à parte, só de acréscimo, que nunca apaga o que a regra disse. Se o código mudar, o visto passa para "a revisar". O agente propõe, a pessoa valida.

### Placas honestas no caminho

Cada ligação da entrega diz o que o percurso fez com ela, como as placas de uma estrada:

| Situação | Placa (`traversal`) |
|---|---|
| Ligação certa para o projeto, ou tracejada com visto | `followed`: seguida |
| Tracejada sem visto | `not_followed`: "ponte aguardando vistoria" |
| Ligação certa para fora do projeto (ex.: uma biblioteca) | `out_of_project`: "fim da estrada" |
| Lacuna | `gap`: "a estrada some no mapa" |
| O percurso bateu no limite | `cut`: "o mapa acaba aqui, continua na folha 2" |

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
| 0 | A régua de precisão | Aferir a balança antes de pesar | feito |
| 1 | Sai o que não é do bibliotecário: medição, Escada, Régua, envio ao modelo, prosa, skills, cidade 3D | Parar de fazer experiências de laboratório no balcão | feito |
| 2 | Inglês e catálogo único de avisos | Etiquetas padronizadas | feito |
| 3 | Identidade estável de cada símbolo | Número de tombo permanente | feito |
| 4 | "Só um com esse nome" deixa de ser certeza | Parar de chutar pelo título | feito |
| 4b | O tipo escrito no código vira linha cheia | Ler a etiqueta escrita na lombada | feito |
| 5a | Os formatos gravados sem texto para o modelo; arquivo não lido declarado; fatos de agente marcados | Rótulos honestos em cada entrega | feito |
| 5b | O que não vê, declarado nas rotas: macros, acesso dinâmico, por que uma chamada não tem ligação, o limite de nós; selos em cada nó e ligação | Avisar quais páginas ficaram de fora | feito |
| 5c | A resposta por contrato | Conferir o formulário de volta | feito |
| 5d | Endurecer a certeza: as cinco perguntas que ficaram abertas | Rever as etiquetas duvidosas antes de passar a tinta | feito |
| 5e | Um terceiro projeto de teste: o servidor do Polar (Python, FastAPI) | Testar o catálogo numa terceira coleção antes de passar a tinta | feito |
| 5f | A verdade do Polar: a amostra validada entra no portão de precisão | O bibliotecário confere as etiquetas da terceira coleção | feito |
| 5f2 | O leitor de Python novo (o parser do Ruff), com o antigo mantido para os perfis antigos; sem regra nova | Contratar um leitor que entende a letra nova | feito |
| 5g | Os singletons de serviço: o tipo de uma variável de módulo construída uma vez por uma classe do projeto | Ler o nome escrito na cena antes de chutar pelo título | feito |
| 5h | Os nomes de `TYPE_CHECKING` e as `@overload`: o alvo é o que roda, nunca um nome que só existe para o verificador de tipos nem uma assinatura sem corpo | Ler o livro, não a sinopse da contracapa | feito |
| 5i | O `Self` que um método de classe devolve: `X.from_session(session)` dá um `X` ou uma subclasse, não a classe que escreve o método. Antes, a correção de linhas cheias falsas possíveis | Quem nasce numa família leva o nome dela, não o do cronista | planejado |
| (a nomear) | O Python inteiro medido, sem regra nova: as linhas cheias do Polar e do Healthchecks comparadas com um verificador de tipos, e uma amostra das que ele não julga conferida por uma pessoa | Fazer o inventário da coleção inteira antes de passar o catálogo à tinta | planejado |
| (a nomear) | Um segundo projeto Rust, grande, o ripgrep: medido, corrigido e com a verdade validada | Testar o catálogo numa quarta coleção, de outra língua | planejado |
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
- **Sintaxe de Python que o leitor não aceita.** Desde o passo 5f2 (perfil v12), o leitor de Python é o parser do Ruff, que lê os 40 arquivos do servidor do Polar que o leitor antigo não lia (o `except A, B:` do 3.14 e uma f-string). Um arquivo com t-string ou com default num parâmetro de tipo ainda é recusado inteiro, com o diagnóstico `python_construct_not_supported` (nenhum nos três projetos de teste). Um arquivo não lido não tem nenhuma função nem chamada no grafo, e uma chamada a uma função dele sai como lacuna que diz não haver candidata no projeto, sem dizer que o arquivo não foi lido (a corrigir no passo 5g). As editions dos perfis v1 a v11 continuam com o leitor antigo.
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