# Passo 5b, Parada 1: as declarações nas rotas

**Data:** 03/12/2026. **Base:** `main` em `aea77e7` (passo 5a, CI verde no run `47092083907`, conferido pela API pública nesta sessão). **Só leitura:** nenhum arquivo de `crates/`, `tools/`, das fixtures ou da `.studio` original mudou. O único arquivo do repositório mudado nesta parada fora deste relatório é `docs/plano/00-estado.md` (o 5a fechado com o CI verde, pedido do usuário; entra no commit do fechamento do 5b). Spec: [spec-05](../../plano/spec-05-lacunas-e-selos.md), seção "Divisão" e seções A e B; RD-147 e RD-148.

**Como foi feito.** Leitura do código e `grep`. Para as contagens: uma cópia da `.studio` no scratchpad da sessão, um run novo de cada projeto gerado nela com o binário de `aea77e7` (como o portão faz), e três scripts de leitura no scratchpad: `conta.js` e `dyn.js` (sobre o `graph-v2.json`), `macros.js` (varredura léxica das fontes do ray tracer) e `rotas.js` (pergunta `/api/calls` e `/api/used-by` de cada símbolo, profundidade 1). A `.studio` original só foi copiada.

**Como ler:** [verificado] é o que li no código ou contei; [leitura] é interpretação minha. Caminhos relativos a `crates/` quando começam por `librarian-`. Os números de linha são de `aea77e7`.

## 0. Resumo para decidir

- **Nada do 5b precisa mudar formato gravado, com uma exceção: o envelope.** As declarações de `/api/calls` e `/api/used-by` saem do grafo gravado (que já tem as marcas do passo 3) e de fatos lidos das fontes preservadas na hora da rota, como no 4b (`CallFacts`, `resolve.rs:45`; lidos por `call_facts`, `lib.rs:582`). **A resposta do envelope é o próprio registro gravado** (`store.rs:618-638`: o `out` vai inteiro para o `SuggestionRecord`): qualquer declaração nova nele muda o formato gravado. Por isso **parei nesse ponto** (D5).
- **O A4 já foi quase todo feito no passo 2** (RD-96): o `/api/calls` já dá o motivo pelo identificador do catálogo (`NO_CANDIDATE_IN_PROJECT`, `ABOVE_CANDIDATE_LIMIT`) com a contagem em campo próprio, e a página agrupa por ele. Falta: o aviso inteiro (tipo e frase fixa), a lista das candidatas acima do limite (o grafo guarda só o número) e o identificador nos "acima do limite" do `/api/used-by`.
- **O A3 é o que cresce:** o extrator Rust não tem ocorrência nenhuma de macro (`rust.rs:2`, "No macro expansion"); o 5b leria as invocações das fontes preservadas na hora da rota. O ray tracer tem **81 invocações de macro em símbolos de produção e 480 em teste**; com uma chamada escrita dentro, 20 e 255. O `getattr` e afins o grafo já vê como chamada (**12 em produção no Healthchecks**, 0 no ray tracer). O "nome em texto" o extrator não vê: fica no selo `WRITTEN_NAMES_ONLY` (a spec já prevê).
- **Os arquivos não extraídos não podem ser "pedidos" nas rotas de hoje:** `/api/calls` e `/api/used-by` só aceitam um nó do grafo (`v2.rs:553`, `uses.rs:334`). Proposta: o item vai para o passo 7, onde está a "lacuna da entrega" (D4).
- **Nenhum identificador novo:** todos estão no catálogo e no contrato v0 (seção 3).
- **Portão, baterias e página não mudam,** se os avisos forem acrescentados sem tirar nenhum campo de hoje (D1): as mesmas contagens e o mesmo número de verificações (seção 4).
- **Tamanho:** médio; recomendo manter o 5b como passo próprio (D8).
- **Decisões:** D1 a D8 (seção 7), uma por bloco.

## 1. O tamanho: a spec diz N; o código mostra M

### 1.1 Por item [verificado, salvo onde marcado]

| Item | A spec diz | O código mostra | Onde é produzido | Onde sai hoje | O que muda no 5b |
|---|---|---|---|---|---|
| **A3 macro** (`MACRO_NOT_EXPANDED`) | FM-6: 43 chamadas em produção e 272 em teste; "só um texto geral hoje" | **Nenhuma ocorrência de macro no grafo.** O extrator Rust usa o `syn`, que não abre os tokens de uma macro; não há `visit_macro` em `extractors/rust.rs` (o único "macro" é o comentário `:2`). Os 43 e 272 da FM-6 vêm do rust-analyzer, no gabarito (`docs/reports/fase-2/2.4e-parada-2.md`, seção 10), não do Librarian. O texto geral ficou no `manifest.json` e, desde o 5a, nos selos do bundle | nenhum lugar | não sai em `/api/calls` nem em `/api/used-by` (`Calls`, `v2.rs:307-322`; `Uses`, `uses.rs:126-141`) | ler as invocações de macro das fontes preservadas na carga (um campo novo em `CallFacts`, como o 4b fez; nada gravado) e declarar `MACRO_NOT_EXPANDED` em cada uma que importa (D2) |
| **A3 acesso dinâmico** (`DYNAMIC_ACCESS`) | `getattr`, nome em texto, na ocorrência | **O `getattr` o grafo já vê**: é uma ocorrência `call_observed` com o rótulo `getattr` (a ocorrência guarda só o nome chamado). Healthchecks: 6 `getattr`, 4 `hasattr`, 2 `setattr`, 1 `import_module`, todos em produção; ray tracer: 0. **O nome em texto (uma string que nomeia uma declaração) o extrator não vê** | a ocorrência: `extractors/python.rs` (as chamadas) | sai hoje como uma chamada comum, em `unresolved` ou `out_of_project` (a resposta de cada uma na seção 5) | declarar `DYNAMIC_ACCESS` na ocorrência (D3); o nome em texto fica no selo `WRITTEN_NAMES_ONLY`, como a spec prevê ("Riscos") |
| **A3 arquivos não extraídos** (`FILE_TYPE_NOT_EXTRACTED`) | templates, `.js`, `.css`, outras extensões, "como lacuna da entrega quando pedidos" | a descoberta só guarda o que o perfil extrai (`lib.rs:271-273`, `registry.discovers`) e nada registra o resto. **As rotas do 5b não recebem arquivo:** o `node` tem de ser um símbolo do grafo, senão `INVALID_REQUEST` (`v2.rs:553-555`, `uses.rs:334-336`) | nenhum | nenhum | **nada no 5b; proposta: passo 7** (D4) |
| **A4** motivos de "sem ligação" | passam a sair como avisos com detalhes (a contagem, as candidatas), "não como texto"; cita `graph/v2.rs:431-434` | **desde o passo 2 o motivo já é o identificador do catálogo**: `reason: reason.as_str()` (`v2.rs:644`), com a contagem em `candidates` (`:645`); a página agrupa e explica pelo identificador (`web/index.html:1166-1178`). O que falta: o tipo e a frase (o aviso inteiro); **as candidatas acima do limite** (o grafo guarda só quantas, `graph.rs:430-431`; o limite é 8 no perfil v11, `extractors/mod.rs:587`); no `/api/used-by`, os "acima do limite" saem numa lista sem identificador (`uses.rs:131-134`, `Aside`, `:99-107`) | `v2::answer`, `v2.rs:508-511` | `/api/calls`, `unresolved[]` (`v2.rs:346-379`); `/api/used-by`, `above_limit[]` | um aviso do catálogo por chamada sem ligação, com os detalhes (D1); as candidatas acima do limite pelo nome, na hora da rota, como o `uses.rs` já faz (`:227-235`, `may_reach`) |
| **A5** `NODE_LIMIT` | com o ponto de onde continuar (RD-2) | `/api/calls`: cada ligação deixada de fora já sai em `unresolved` com `reason: NODE_LIMIT` e o alvo em `to` (`v2.rs:663-679`), mais `truncated: true`. **Um caso não sai:** o `__init__` que uma instanciação roda, quando não cabe, só liga o `truncated` (`v2.rs:692-699`), sem entrada. `/api/used-by`: só `truncated: true` (`uses.rs:363-366`, `:385-388`); **os nós deixados de fora não são ditos** | `v2.rs:663`, `:698`; `uses.rs:364`, `:386` | `truncated` e as entradas `NODE_LIMIT` | um aviso `NODE_LIMIT` (`cut`) com o ponto de onde continuar, nas duas rotas, contando o caso da instanciação (D6) |
| **B** selos de nó e de ligação | `INSIDE_LAMBDA` e `ORDER_DEPENDENT_IDENTITY` (do passo 3) ligados; o campo pronto para `REVIEWED_BY_PERSON` (passo 6), `VIA_DASHED_AGENT_CHOICE` e `VIA_DASHED_FOLLOW_ALL` (passo 7) | as marcas estão no grafo gravado desde o perfil v10: `order_dependent` e `inside_lambda` no nó (`v2.rs:38-44`), calculados em `graph.rs:197-241`. **Nenhuma rota as passa adiante**: `CallLink` (`v2.rs:382-436`), `UnresolvedCall` (`:346-379`), `OutOfProjectCall` (`:326-343`), `Use` (`uses.rs:60-97`), `Aside` (`:99-107`) e `UsedNode` (`v2.rs:177-188`) não têm campo de selo | o grafo (perfil v10 em diante) | nenhum lugar | um campo `seals` em cada ligação, entrada e nó das duas rotas, lido do nó da ocorrência ou do símbolo (D7) |

**Os runs da `.studio` são de antes do passo 3** (18/11; perfil `rust-structural-v6`/`python-structural-v4`, sem identidade nem marcas) [verificado]: ali o 5b não teria selo nenhum para dar. O portão não usa esses runs para medir: gera um run novo com o binário em teste (`tools/precisao/portao.js:533`). As contagens abaixo são sobre runs novos, gerados numa cópia.

### 1.2 O que muda em cada crate [leitura, proposta]

| Crate | O que muda |
|---|---|
| `librarian-ingest` | `graph/v2.rs` (os avisos e os selos do `/api/calls`), `graph/uses.rs` (os do `/api/used-by`), `resolve.rs` (um campo novo em `CallFacts`, lido na carga), `extractors/rust.rs` (as invocações de macro, no `call_facts`); testes novos |
| `librarian-studio` | nada além de passar a resposta, que já é o `serde_json::to_value` da struct (`main.rs:133`, `:143`); se D5 = A, o envelope não muda |
| `librarian-core` | nada: os identificadores e os selos já existem |
| os outros | nada |

## 2. Dá para fazer sem mudar nada gravado? [verificado onde citado; o resto, leitura]

| Item | Sem mudar gravado? | Por quê |
|---|---|---|
| A3 macro em `/api/calls` e `/api/used-by` | **sim** | as invocações saem das fontes preservadas da edition, lidas na carga como os fatos do 4b (`lib.rs:582`; `CallFacts` não é gravado); o grafo e a edition saem idênticos |
| A3 `getattr` | **sim** | a ocorrência já está no grafo; a regra de cada chamada não muda |
| A3 arquivos não extraídos | não se aplica | não há como pedir um arquivo nas rotas (D4) |
| A4, A5, B em `/api/calls` e `/api/used-by` | **sim** | nenhuma das duas respostas é gravada: `main.rs:128-144` só devolve; o `calls_from` usado por dentro (`envelope.rs:240`, `owner.rs:412`, `instrument.rs:326`) lê campos um a um, nunca serializa a resposta inteira (`envelope.rs:241`, `:271-286`; `owner.rs:418`); nenhuma fixture guarda uma resposta dessas rotas (`grep` de `"unresolved"` nas fixtures: só `search.json`, que é outra coisa) |
| **qualquer declaração nova em `/api/envelope/suggest`** | **não** | a resposta é o registro: `suggestion::record(.., &out)` (`store.rs:635`, `librarian-evidence/src/suggestion.rs:48-52`) grava o `out` e o H4 o refaz e compara (`suggestion.rs:68-98`). Mudar o `out` muda o formato `envelope-2` e as 2 sugestões gravadas (`ingest/tests/evidence-fixtures/suggestion-record.golden.json` e a do `evidence-v1`). **Parei aqui:** D5 |

O envelope já declara, desde o 5a, o que está no registro: `SAME_NAME_CANDIDATES` e `ABOVE_CANDIDATE_LIMIT` com a contagem (`envelope.rs:284-293`), as lacunas de campo (`:212`, `:219-222`), os cortes `TEST_CODE_LEFT_OUT`, `ITEM_LIMIT` e `BYTE_BUDGET_LIMIT` (`:470-493`) e o `BEHAVIOR_NOT_EXTRACTED` (`:496`). O que ele não declara: as macros, o `getattr` e os selos de nó e de ligação.

## 3. Os nomes: cada identificador e selo no catálogo e no contrato v0 [verificado]

`catalog.rs` é `librarian-core/src/catalog.rs`; o contrato é `docs/plano/contrato/delivery-v0.schema.json` (`CatalogId` em `:64-98`, `Seal` em `:38-55`, `Notice` em `:103-140`).

| Identificador | Tipo | Catálogo | Contrato v0 |
|---|---|---|---|
| `MACRO_NOT_EXPANDED` | gap | `catalog.rs:81` | `:85` |
| `DYNAMIC_ACCESS` | gap | `catalog.rs:80` | `:75` |
| `FILE_TYPE_NOT_EXTRACTED` | gap | `catalog.rs:75` | `:82` |
| `NO_CANDIDATE_IN_PROJECT` | gap | `catalog.rs:67` | `:87` |
| `ABOVE_CANDIDATE_LIMIT` | gap | `catalog.rs:68` | `:67` |
| `NODE_LIMIT` | cut | `catalog.rs:91` | `:86` |

| Selo | `catalog.rs` (`Seal`) | Contrato v0 (`Seal`) |
|---|---|---|
| `INSIDE_LAMBDA` | `:349` | `:44` |
| `ORDER_DEPENDENT_IDENTITY` | `:350` | `:45` |
| `REVIEWED_BY_PERSON` (campo pronto, passo 6) | `:346` | `:41` |
| `VIA_DASHED_AGENT_CHOICE` (passo 7) | `:347` | `:42` |
| `VIA_DASHED_FOLLOW_ALL` (passo 7) | `:348` | `:43` |
| `WRITTEN_NAMES_ONLY` (o nome em texto, D3) | `:357` | `:52` |

**Nenhum identificador novo.** O aviso do catálogo (`Notice`, `catalog.rs:230-279`) sai como `{id, kind, message, details}` (`to_json`, `:270-280`). O do contrato tem também `at_node`, `at_link` e `continue_from` (`:113-123`), com ids de identidade (`SymbolId`, `OccurrenceId`); as rotas de hoje falam em ids do grafo. Como isso fica no 5b é parte da D1.

## 4. Quem lê as rotas e muda junto [verificado nos leitores; o efeito é leitura]

| Leitor | O que lê hoje | Muda com a recomendação (D1 = A)? | Verificações |
|---|---|---|---|
| portão, `tools/precisao/lib.js:144-171` | `unresolved[].reason` (os três identificadores, traduzidos por `REASON`, `:146`), `candidates`, `to`, `resolution`, `certainty`, `link_reason`; `links[]`; `out_of_project[]` | **não**: nenhum desses campos muda | o portão conta as mesmas coisas; as fixtures não mudam |
| portão, `portao.js:122-136`, `:171-215`, `:294-295` | os mesmos campos; `used-by` para o invariante (`:177`) | **não** | as mesmas contagens |
| bateria 2.2, `docs/reports/fase-2/dados/2.2/tela-22.js:152-156` | `reason === 'NO_CANDIDATE_IN_PROJECT'` e `candidates === 0` | **não** | 56, igual |
| bateria g3, `docs/reports/piloto-1b/dados/g3/tela-g3.js:85-87` | conta `unresolved` com `reason === 'NODE_LIMIT'` (11) e o resumo da página | **não**: as entradas `NODE_LIMIT` ficam | 14, igual |
| bateria 2.4d, `tela-24d.js:145-161` | `counts`, `truncated`, `use`, `certainty`, `reason` do `/api/used-by` | **não** | 71, igual |
| baterias 2.3, 2.3b, 2.4a, 2.4c, 2.4d-0, 2.1, `tela-estado` | o desenho e os campos de ligação de hoje | **não** | iguais |
| página, `crates/librarian-studio/web/index.html:1165-1181` | agrupa `unresolved` por `reason`; `truncated` | **não**, se ela não passar a mostrar os avisos novos (D1, "junto") | — |
| envelope, dono, Medir (`envelope.rs:240`, `owner.rs:412`, `instrument.rs:314`, `:326`) | campos um a um do `calls_from` e do `Graph::used_by` | **não**: campos novos não mudam o que eles leem | — |

Total das 10 baterias: 945 verificações, como no 5a (`tools/precisao/telas.js:15-26`), sem mudança prevista.

## 5. As contagens previstas nos dois projetos

Runs novos na cópia, com o binário de `aea77e7`: Healthchecks `20261203-112111` (grafo `9c57d735…`), ray tracer `20261203-112118` (grafo `fde886be…`). **[verificado]**, salvo a coluna das macros, que é uma varredura léxica [verificado o número; o método, abaixo].

### 5.1 No grafo

| | Healthchecks | ray tracer |
|---|---|---|
| símbolos | 4.732 | 819 |
| chamadas (ocorrências `call_observed` e `method_call_observed`) | 16.287 | 2.545 |
| chamadas com `ORDER_DEPENDENT_IDENTITY` | 3.885 (23,9 %) | 1.056 (41,5 %) |
| chamadas com `INSIDE_LAMBDA` | 3 | 95 |
| chamadas com algum dos dois | 3.888 | 1.130 |
| símbolos com `ORDER_DEPENDENT_IDENTITY` (selo de nó) | 3 | 2 |
| `getattr`, `hasattr`, `setattr`, `delattr` | 6, 4, 2, 0 (todas em produção) | 0 |
| `import_module` | 1 (produção) | 0 |
| arquivos do `git ls-files` que não viram fonte | 618 (html 198, png 143, less 71, css 46, js 42, md 41, `html-fragment` 35, txt 17, …) | 57 (png 13, `.rs` 13 em `caps/`, ppm 10, …); os 13 `.rs` de `caps/` estão fora das entradas da edition, não são de tipo não extraído |

### 5.2 As macros do ray tracer (`macros.js`)

Método: em cada `.rs` que é fonte do grafo, `nome!` seguido de `(`, `[` ou `{`, fora de comentário, string e char; `macro_rules!` não conta; macros dentro de macros contam. O dono é a declaração mais justa que contém a invocação (as arestas `declares`), e teste é o dono com a marca do passo 4. **O que o método não pega:** uma string crua com aspas dentro pode desalinhar a varredura (não achei nenhuma nas fontes); a contagem "do projeto" é pelo nome escrito, então homônimos (`new`, `from`) contam como do projeto.

| | produção | teste |
|---|---|---|
| invocações de macro dentro de um símbolo | 81 | 480 |
| fora de símbolo | 5 | |
| com uma chamada escrita dentro (`nome(` nos tokens) | 20 | 255 |
| com uma chamada a um nome do projeto dentro | 18 | 242 |
| chamadas a nomes do projeto escritas dentro (a medida da FM-6) | 47 | 318 |
| (FM-6, pelo rust-analyzer, para comparar) | 43 | 272 |

Por macro: `vec!` 46 e 34, `println!` 12 e 0, `format!` 8 e 8, `panic!` 7 e 1, `count!` 8 e 2 (do projeto, `src/count.rs:70`), `assert_eq!` 0 e 196, `assert_equivalent!` 0 e 201 (do projeto, `src/equivalent.rs:18`), `assert!` 0 e 36, `line!` 0 e 2. O Healthchecks não tem macro (Python).

### 5.3 Nas rotas, cada símbolo (`rotas.js`) [verificado]

Cada símbolo do run novo, `/api/calls` e `/api/used-by` com o teto de hoje (120 nós, `main.rs:228`). **As contagens somam respostas:** uma chamada aparece uma vez por pergunta que a alcança, então os totais não são o número de chamadas do projeto. Profundidade 6 só no ray tracer (no Healthchecks, 4.732 × 2 perguntas a 6 de profundidade passam do tempo de uma parada; fica para a Parada 2, se o usuário quiser).

| Rota, o que conta | HC, prof. 1 | RT, prof. 1 | RT, prof. 6 |
|---|---|---|---|
| `/api/calls`: `NO_CANDIDATE_IN_PROJECT` | 10.774 | 547 | 4.774 |
| `/api/calls`: `ABOVE_CANDIDATE_LIMIT` | 403 | 173 | 702 |
| `/api/calls`: `NODE_LIMIT` (ligações deixadas de fora) | 0 | 0 | 20 |
| `/api/calls`: respostas com `truncated` | 0 | 0 | 2 |
| `/api/calls`: ligações (`links`) | 12.482 | 1.919 | 14.012 |
| `/api/calls`: ligações com algum selo do passo 3 | 851 | 775 | 3.960 |
| `/api/calls`: entradas de `unresolved` com selo | 3.316 | 368 | 2.091 |
| `/api/calls`: `out_of_project` | 199 | 9 | 105 |
| `/api/calls`: `getattr`, `hasattr`, `setattr`, `import_module` | 6, 4, 2, 1, **todas como `NO_CANDIDATE_IN_PROJECT`** | 0 | 0 |
| `/api/used-by`: respostas com `truncated` (o `NODE_LIMIT` de hoje, sem dizer o quê) | 51 | 1 | 7 |
| `/api/used-by`: usos (`links`) | 52.447 | 6.332 | 11.431 |
| `/api/used-by`: usos com algum selo do passo 3 | 15.413 | 2.866 | 3.773 |
| `/api/used-by`: "acima do limite" (`above_limit`) | 11.193 | 1.862 | 1.862 |

**O que o 5b declararia, por projeto [leitura, sobre os números acima]:**
- `MACRO_NOT_EXPANDED`: Healthchecks 0; ray tracer, pela D2 recomendada, 20 invocações em produção e 255 em teste no `/api/calls` (cada uma quando o seu dono é percorrido) e, no `/api/used-by`, as invocações que escrevem uma chamada ao nome da semente (47 chamadas em produção e 318 em teste no projeto todo).
- `DYNAMIC_ACCESS`: Healthchecks 13 ocorrências (12 pela D3 recomendada, sem o `import_module`); ray tracer 0.
- `NO_CANDIDATE_IN_PROJECT` e `ABOVE_CANDIDATE_LIMIT`: um aviso para cada entrada de `unresolved` que já existe (os números da tabela); no `/api/used-by`, um para cada "acima do limite".
- `NODE_LIMIT`: no `/api/calls`, um por ligação deixada de fora (0 na profundidade 1; 20 no ray tracer a 6; o g3 conta 11 no caso dele); no `/api/used-by`, os nós não desenhados das respostas truncadas (51 respostas no Healthchecks, 1 e 7 no ray tracer).
- `FILE_TYPE_NOT_EXTRACTED`: 0 nas rotas (D4).
- Selos: os números das linhas "com selo".

## 6. O tamanho do 5b e a junção com o 5c [leitura]

**A spec dava ao 5b o "resto do A2 ao A5 e os selos".** O código mostra que o A2 saiu inteiro no 5a, o A4 está quase pronto desde o passo 2, o `NODE_LIMIT` do `/api/calls` já tem a entrada por ligação e os selos já estão no grafo. O que sobra de trabalho de verdade: ler as macros na carga (Rust), o aviso do `getattr`, os avisos e os selos nas duas structs de resposta, o `NODE_LIMIT` do `/api/used-by`, e os testes. Estimo 300 a 500 linhas em `librarian-ingest`, nenhuma fixture, nenhum outro crate, e nenhuma mudança no portão, nas baterias ou na página.

**É pequeno, mas não pequeno demais.** O 5c é de outro lugar (o portão de claims, em `librarian-llm-engine` e `librarian-studio/src/claims.rs`, e o `answer-v0.schema.json`) e de outra natureza (o que o agente devolve, não o que o Librarian declara). Juntar os dois põe na mesma Parada 2 o percurso e o portão de claims, que é o que a RD-147 quis evitar. Ver D8.

## 7. Decisões para o usuário

Cada uma com o que é, uma comparação, as opções e a minha recomendação.

### D1. A forma dos avisos nas rotas

**O que é.** Hoje o `/api/calls` diz o motivo de cada chamada sem ligação num campo `reason` com o identificador (`NO_CANDIDATE_IN_PROJECT`), e quem lê (o portão, três baterias, a página) depende desse campo. O 5b precisa acrescentar avisos novos (macro, `getattr`, o corte) e dar o aviso inteiro (identificador, tipo, frase fixa, detalhes).
**Comparação.** É como acrescentar um índice no fim de um livro, sem renumerar as páginas: quem já citava a página 42 continua achando o que procurava.
**Opções.**
- **A.** Uma lista nova `notices` no topo de cada resposta, com os avisos do catálogo como o `Notice` já sai (`{id, kind, message, details}`), sem tirar nem mudar nenhum campo de hoje. Os detalhes levam os ids do grafo (`occurrence`, `from`, `path`, `line`, a contagem, as candidatas; para o corte, `continue_from` com os nós de onde continuar). O `at_link`, o `at_node` e o `continue_from` de topo do contrato, que pedem os ids de identidade, ficam para a entrega do passo 7. **Junto:** a página não muda no 5b (o front é do passo 8).
- **B.** Trocar o `reason` de cada entrada pelo aviso inteiro. Muda o portão (`lib.js:146-171`), as baterias 2.2 e g3 e a página; o número de verificações pode mudar.
- **C.** Um aviso dentro de cada entrada (`notice`), ao lado do `reason`. Nada quebra, mas a macro e o corte do `/api/used-by` não têm entrada onde morar, e o aviso se repete em duas formas.
**Recomendo A.** Nada que funciona hoje muda, o portão e as baterias dão os mesmos números, e a lista tem a forma da lista de avisos da entrega do passo 7.

### D2. Que macros declarar

**O que é.** O Librarian não abre macro nenhuma. Toda macro pode esconder chamadas, mas a maioria das do ray tracer não esconde chamada a nada do projeto (`println!("{}", x)`).
**Comparação.** Um envelope fechado na mesa: dá para dizer "há um envelope que não abri" para todos, ou só para os que têm o nome do projeto escrito por fora.
**Opções.**
- **A.** Toda invocação dentro de um símbolo percorrido: 81 em produção e 480 em teste no ray tracer.
- **B.** Só as que têm uma chamada escrita nos tokens (`nome(`): 20 e 255. Mais as invocações de macro definida no próprio projeto (`count!`, `assert_equivalent!`), porque a definição pode chamar o projeto mesmo sem chamada escrita na invocação. E, no `/api/used-by`, as invocações cujos tokens escrevem uma chamada com o nome da semente, como "pode usar": é o uso que falta hoje (a medida da FM-6: 47 e 318 contra 43 e 272 do rust-analyzer).
- **C.** Só as que escrevem uma chamada a um nome do projeto: 18 e 242. Depende dos nomes do projeto, e um homônimo de fora (`new`) entra.
**Recomendo B.** Diz o que de fato pode faltar, sem afogar a resposta em `println!`, e ler os tokens não é expandir a macro. Os detalhes: o nome da macro, `path`, `line`, e no `/api/used-by` o nome escrito.

### D3. O acesso dinâmico

**O que é.** O `getattr(obj, "nome")` chama alguma coisa cujo nome só se sabe rodando. Hoje as 12 chamadas do Healthchecks saem como "sem candidato no projeto", o que é verdade e engana: o problema não é faltar candidato, é o nome não estar escrito.
**Comparação.** Uma carta endereçada "a quem estiver no quarto 3": o carteiro sabe que existe destinatário, só não sabe quem.
**Opções.**
- **A.** `DYNAMIC_ACCESS` em cada `getattr`, `setattr`, `hasattr` e `delattr` que a regra não liga a uma declaração do projeto, no `/api/calls`, ao lado do `NO_CANDIDATE_IN_PROJECT` de hoje (que fica, D1). O nome em texto fica no selo `WRITTEN_NAMES_ONLY`, que vai na entrega inteira (5a e passo 7), não nas rotas.
- **B.** A e também no `/api/used-by`, quando o segundo argumento é uma string igual ao nome da semente (lida das fontes na carga).
- **C.** A e também `import_module` e `__import__` (1 no Healthchecks).
**Recomendo A.** É o que a spec pede e o que o grafo já vê; B e C são ganhos pequenos (o Healthchecks não tem nenhum caso conferido) e podem ir para depois do passo 8, com o Ruff.

### D4. Os arquivos não extraídos

**O que é.** A spec pede declarar o template ou o `.css` "quando pedidos". As rotas de hoje só aceitam um símbolo do grafo: não há como pedir um arquivo.
**Comparação.** Pedir ao bibliotecário um livro que não está no catálogo: ele só pode dizer "este não catalogamos" se você chegar com o título; hoje o balcão só aceita número de ficha.
**Opções.**
- **A.** O item vai para o passo 7, onde o pedido da entrega nasce; uma linha na spec-05 ("Divisão") e na spec-07.
- **B.** Toda resposta do `/api/calls` leva um aviso com as extensões não extraídas do projeto (lidas da pasta na hora): sempre igual, e a pasta pode ter mudado desde a edition.
- **C.** Um parâmetro novo nas rotas para pedir um caminho.
**Recomendo A.**

### D5. O envelope (parei aqui)

**O que é.** A spec do 5b cita o `/api/envelope`. Mas a resposta do envelope é gravada inteira como registro da sugestão, e o H4 a refaz e compara (`store.rs:635`). Pôr nela as macros, o `getattr` ou os selos de nó muda o formato `envelope-2` e as 2 sugestões gravadas: a regra do 5b proíbe.
**Comparação.** É um recibo já impresso e arquivado: dá para escrever no recibo novo, mas não no arquivado sem trocar o modelo do recibo.
**Opções.**
- **A.** O envelope fica como o 5a o deixou (ele já declara os homônimos, as lacunas de campo e os cortes). As macros, o `getattr` e os selos de nó no envelope ficam para a próxima vez que o formato da sugestão mudar; uma linha no PLANO.
- **B.** Acrescentar à resposta da rota, depois de gravar (como o hash da sugestão, `store.rs:641`). O H4 não confere essa parte.
- **C.** Um formato `envelope-3` no 5b, contra a regra.
**Recomendo A.**

### D6. O corte por número de nós

**O que é.** Quando o desenho bate em 120 nós, o `/api/calls` já lista cada ligação deixada de fora; o `/api/used-by` só diz "truncado". A RD-2 pede o ponto de onde continuar.
**Comparação.** Um mapa que acaba na borda da folha: cada estrada cortada ganha uma seta "continua em…".
**Opções.**
- **A.** Um aviso `NODE_LIMIT` por resposta, com todos os nós de onde continuar.
- **B.** Um aviso por ligação deixada de fora (no `/api/calls`, incluindo o `__init__` da instanciação, que hoje some sem entrada) e, no `/api/used-by`, um por nó não desenhado; cada um com `continue_from` nos detalhes. É a forma do passo 7 (cada ligação cortada apontada por um aviso, spec-07, item 2).
**Recomendo B.**

### D7. O campo dos selos

**O que é.** Os selos de nó e de ligação ganham um campo nas respostas.
**Comparação.** Uma etiqueta em cada caixa: a caixa sem nada especial pode ter a etiqueta vazia ou não ter etiqueta.
**Opções.**
- **A.** `seals` sempre presente, lista vazia quando não há selo, em cada ligação, entrada (`unresolved`, `out_of_project`, `above_limit` e as outras listas do `/api/used-by`) e nó. Como o contrato (`seals` obrigatório em `Link` e `Node`, `delivery-v0.schema.json:182`, `:304`).
- **B.** Só quando há selo (menos bytes; o ray tracer tem selo em 41,5 % das chamadas).
**Recomendo A.**

### D8. O 5b como passo próprio

**O que é.** O 5b ficou menor que a spec previa (seção 6).
**Opções.**
- **A.** Manter o 5b como passo próprio, com o seu commit e o seu CI.
- **B.** Juntá-lo ao 5c numa sessão só.
**Recomendo A**, pela seção 6.

## 8. O que mudou em cada crate (RD-91)

Nada: esta parada é só leitura. Fora deste relatório, só `docs/plano/00-estado.md` (o 5a fechado com o CI verde).

## 9. Achados

- **Os runs da `.studio` não têm as marcas do passo 3** (são de 18/11): quem abrir a página sobre eles não verá selo nenhum. Só um run gerado de novo os tem. Não muda nada no 5b; vale saber para conferir na tela.
- **O `__init__` de uma instanciação que não cabe no teto some sem entrada** (`v2.rs:692-699`): só o `truncated` acusa. Entra no D6.
- **As 13 chamadas dinâmicas do Healthchecks saem como `NO_CANDIDATE_IN_PROJECT`**, porque nenhuma declaração do projeto se chama `getattr`. Entra no D3.

## 10. O que validar

- Seção 1.1: cada linha, o `ARQUIVO:linha` e "o que muda".
- Seção 2: que o envelope é o único ponto que mudaria formato gravado, e por quê (`store.rs:635`).
- Seção 3: os identificadores e selos (nenhum novo).
- Seção 4: que portão, baterias e página não mudam com a D1 = A.
- Seções 5 e 6: as contagens e o tamanho.
- Seção 7: as decisões D1 a D8.
