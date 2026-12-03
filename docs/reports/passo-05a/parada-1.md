# Passo 5a, Parada 1: o mapa dos formatos gravados

**Data:** 02/12/2026. **Base:** `main` em `a12525f` (passo 4b). **Só leitura:** nenhum arquivo de `crates/`, `tools/`, das fixtures ou da `.studio` mudou. Spec: [spec-05](../../plano/spec-05-lacunas-e-selos.md). A divisão do passo 5 em 5a, 5b e 5c é decisão do usuário (02/12/2026), registrada como RD no fechamento.

**Como foi feito.** Leitura do código e `grep`; dois scripts de leitura no scratchpad da sessão (um que diz, para cada fixture versionada, o que cada subpasso muda nela; outro que lista as funções `#[test]` cujo corpo cita um padrão). A `.studio` só foi lida (`facts.jsonl`, `evidence.json`, `project.json`, `diagnostics.json`).

**Como ler:** [verificado] é o que li no código ou contei; [leitura] é interpretação minha. Caminhos relativos a `crates/` quando começam por `librarian-`. Os números de linha são de `a12525f`.

## 0. Resumo para decidir

- **A divisão regrava fixtures em mais de um subpasso, nos dois sentidos** (seção 1.3):
  - **5a e 5b:** 10 arquivos. O `accept_diagnostics` (A1) está nos pedidos gravados (`prepare-request*.json` e 5 arquivos do `evidence-v1`); a linha "Edition com N diagnósticos" (A1) está em 3 fixtures do `prepare-camera`; o corte do contexto do dono (A5) está numa fixture do `llm-engine`; os cortes do envelope (A5) estão nas 2 sugestões gravadas.
  - **5a e 5c:** 5 consultas de claims gravadas. O 5a tira as instruções delas; o 5c muda o `response_schema` que vai embutido nelas (o schema da resposta, C7, e a palavra `LACUNA`).
  - **Proposta (decisões D1 e D2):** o 5a leva a parte do 5b que escreve em formato gravado (o A1 inteiro e os cortes e códigos gravados do A2 e do A5); e a consulta de claims passa, no 5a, a citar o schema da resposta pelo identificador em vez de levá-lo embutido, para o 5c não mudar os bytes dela. Com isso, cada fixture é regravada uma vez só.
- **"As 8 fixtures" do item 8 são mais.** Instruções, `language` e instruções do projeto estão em 22 arquivos de fixture; com os textos de escopo, a medição e a autoria do fato, o 5a regrava **46 arquivos** (seção 2.1). Todo o `evidence-v1` é refeito, porque o pacote dele é do formato 1 com a medida, que sai pelo item 9 (D5).
- **Os 26 fatos** estão num arquivo só, `.studio/projects/healthchecks/facts.jsonl` (26 linhas, todas `promoted`, todas com a nota "Revisão do agente Claude"), mais 4 cópias de backup idênticas fora do repositório. Nenhuma fixture os tem. **Não há como marcá-los no dado sem tocar a `.studio` original** (RD-65 pede a marca no dado). Proposta (D7): uma linha de evento acrescentada por fato, aplicada por migração só no fechamento, depois do "validado", com backup e registro em `.studio/migracoes/`, como no passo 3. Até lá, tudo roda em cópias.
- **O manifesto da edition não muda** (seção 4): os textos de escopo do perfil só vão para o `manifest.json` e não saem para fora; os selos nascem no código que monta as saídas. Nada é reingerido; o portão roda como sempre.
- **Deixam de abrir:** o H1 a H3 das 14 perguntas do Healthchecks (pacotes do formato 2) e o H4 das 2 sugestões gravadas. **Nenhuma bateria, o portão nem a página dependem deles** [leitura, pelo `grep` das rotas; seção 5].
- **Decisões:** D1 a D8 (seção 7), uma por bloco.

## 1. O mapa do passo 5 inteiro

### 1.1 Por item: o código e o que está gravado [verificado, salvo onde marcado]

| Item | O código que muda | O que está gravado e muda |
|---|---|---|
| **A1** arquivo não lido | `librarian-ingest/src/prepare.rs` (a recusa por diagnóstico e o `accept_diagnostics`, `:36` e a recusa citada na spec; o limite "Edition com {} diagnósticos", `:393-400`); `librarian-studio/src/store.rs` (o `Settings.accept_diagnostics`); a página | pedidos gravados com `"accept_diagnostics"`: `ingest/tests/fixtures/v1/prepare-request.json`, `prepare-request-numbered.json`; `studio/tests/evidence-v1/…/project.json`, `turns/0{1,2}/prepare-request.json`, `turns/0{1,2}/prepared/request.json`. A linha de diagnósticos: `ingest/tests/fixtures/v1/prepare-camera/dossier.json`, `prepare-camera/query.json`, `prepare-camera-numbered/query.json` (e o teste `llm-engine/tests/claims.rs`, que cita a frase). Na `.studio`: os 2 `project.json` e os `prepare-request.json` das 14 perguntas; `diagnostics.json` vazio nas duas editions |
| **A2** escrita de campo no Python | `librarian-ingest/src/envelope.rs:207` (código `field_without_writer`), `:542` (a nota) | o código `field_without_writer` só em 1 sugestão da `.studio` [passo-02/parada-1, seção 2.3]; em fixtures, só no teste `ingest/tests/agnostic.rs` |
| **A3** o que o extrator não vê | a decidir no 5b (ocorrência, `/api/calls` ou grafo) | **se for para o grafo** (`graph-v2.json`), muda o grafo gravado: `ingest/tests/fixtures/v1/graph-v2.json` e o do `evidence-v1` [leitura] |
| **A4** motivos de "sem ligação" | `librarian-ingest/src/graph/v2.rs` (motivo na resposta de `/api/calls`); `owner.rs:298` (a nota do dono, limite do bundle) | `/api/calls` não é gravado; a nota do `owner.rs:298` entra nos limites do bundle, mas 0 fixtures e 0 arquivos da `.studio` a têm |
| **A5** os cortes | `graph/v2.rs` (`NODE_LIMIT`); `envelope.rs:455-468` (`test`, `max_items`, `budget`, `origin_left_out`); `prepare.rs:373` (contexto do dono truncado) | `max_items` nas 2 sugestões gravadas (`ingest/tests/evidence-fixtures/suggestion-record.golden.json` e a do `evidence-v1`); "Contexto do dono truncado" em `llm-engine/tests/fixtures/world-chain-context.json` |
| **B** selos da evidência inteira | `graph-engine/src/graph_engine.rs:482`, `:536`, `:643`; `graph_engine/bundle.rs:67-73`; `envelope.rs:329-330`, `:476`, `:478`; o `/api/facts` | ver 2.1 (bundle, origem, sugestão) |
| **B** `MECHANICAL_CHECK_ONLY` | `librarian-studio/src/claims.rs:12` (`LIMITS`, gravado em `:273`, no `check.json`); `llm-engine/src/bin/claims.rs:26` | nenhuma fixture; na `.studio`, 28 arquivos (`check.json` e `send.json`) |
| **B** selos de nó e de ligação (`INSIDE_LAMBDA`, `ORDER_DEPENDENT_IDENTITY`, …) | `/api/calls`, `/api/used-by` [leitura] | **nenhum, se ficarem nas rotas.** Se entrarem nas fichas do bundle, mudam as consultas gravadas [leitura] |
| **B** `FACTS_APPROVED_BY_AGENT`, `REVIEWED_BY_PERSON` do fato | `librarian-studio/src/facts.rs:22` (`AUTHORSHIP`), `:23` (`LIMITS`, devolvido em `:116`); `prepare.rs:378-385` ("Fichas F são…"); `llm-engine/src/claims.rs` (`REVIEWED_INSTRUCTION`, sai com as instruções) | a autoria "revisão humana no Librarian Studio": `ingest/tests/evidence-fixtures/fatos.{request,context,query}.json`; "Fichas F são": `fatos.*` e o teste `ingest/tests/agnostic.rs`. Na `.studio`: o `facts.jsonl` (seção 3) |
| **C1** só claims | nada além do que o passo 1 deixou [leitura] | — |
| **C2** permissões no pedido | `llm-engine/src/claims.rs:366-388` (a conferência), `store.rs` (de onde vem a política) | **a consulta de claims leva `policy`**: se a forma não muda, nada gravado muda [leitura] |
| **C3** `adjustment` | `llm-engine/src/claims/resolve.rs:21-76`; o `check.json` (`resolutions`, `studio/src/claims.rs:276-278`) | nenhuma fixture; na `.studio`, os `check.json` com `resolutions` (21 arquivos, passo-02/parada-2, seção 6.2) |
| **C4** conferência na hora de entregar | `store.rs` (o que se mostra para copiar) | — |
| **C5** registro imutável | `store.rs` (`search.json`, `prepare-request.json`, `criteria-before.md`, `claims/*`, `question.json`, `send.json`) | o fluxo muda; os bytes, só se a forma mudar [leitura] |
| **C6** modelo, versão e hora | o registro da colagem (`store.rs`, `send.json`) | o `send.json` ganha campos; nenhuma fixture o tem [verificado: 0 `send.json` em `crates/`] |
| **C7** `answer-v0.schema.json` | `llm-engine/src/claims.rs:312` (`response_schema`), `claims/location.rs` (`schema`) | **o `response_schema` vai embutido em toda consulta de claims gravada**: `ingest/tests/evidence-fixtures/{compacta,fatos,simples}.query.json`, `studio/tests/evidence-v1/…/turns/0{1,2}/claims/query.json` |
| **8** instruções e `language` | `graph-engine/src/graph_engine.rs:229-264` (`DEFAULT_INSTRUCTIONS`, `query_json_with`), `:303-358`; `llm-engine/src/claims.rs:73-75`, `:236-292`, `:294-296`; `claims/english.rs`; `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8` [passo-02/parada-1, 2.1]; `studio/src/claims.rs:99`, `:198-199`, `:215`, `:223-225`, `:240`; `store.rs:203-205`, `:951`, `:1205-1213`, `:1702-1711`; `ingest/src/evidence.rs:1663` (`PROSE_QUERY`), `:1708-1711` (as linhas da consulta de claims) | seção 2.1, grupos 1 a 4 |
| **9** campo da medição e ganchos | `ingest/src/evidence.rs:31-63` (`PackageFormat`), `:684-800` (`MeasureAtQuestion` a `measure_divergence`), `:2352` (`SuggestionMeasure`), `:2387`; `store.rs:1668-1700` (`measure_for_new`, `MEASURE_FOR_TESTS`, `asks_claims`, `PROSE_FOR_TESTS`), `:1794-1801`; `librarian-evidence/src/suggestion.rs`, `package.rs` | `evidence-v1` inteiro (pacote do formato 1 com a medida divergente, as execuções, a seleção); a sugestão-modelo; 29 testes do `store.rs` (seção 2.3) |
| **10** o que o passo 2 deixou gravado | os produtores da tabela do `passo-02/parada-2.md`, seção 6.2 (seção 2.2 abaixo) | seção 2.1 |
| **`LACUNA`** | `llm-engine/src/claims.rs` (`Kind::Lacuna`, `:109`, e as instruções) | as 5 consultas de claims gravadas (no `response_schema` e nas instruções) e a resposta `llm-engine/tests/fixtures/world-chain-sonnet.txt`; na `.studio`, 49 arquivos [passo-02/parada-1, 9.2] |

*O que o método não pega:* o `grep` acha frases e chaves, não formatos derivados. Um arquivo gravado que muda só porque um hash de outro muda (ex.: `question.json` aponta o hash do pacote) não aparece nos padrões; no `evidence-v1` isso não importa, porque ele é refeito inteiro (D5).

### 1.2 As fixtures do portão

`tools/precisao/fixtures/` não muda em nenhum subpasso [verificado: nada no passo 5 escreve lá; o portão lê `/api/calls`, `/api/used-by`, `/api/generate` e o `facts.jsonl`, `tools/precisao/portao.js:122-184`, `:304-327`]. A RD-57 fala delas.

### 1.3 Onde a divisão regrava a mesma fixture duas vezes [verificado]

| Arquivo | No 5a | De novo | Quanto muda no segundo |
|---|---|---|---|
| `ingest/tests/fixtures/v1/prepare-request.json`, `prepare-request-numbered.json` | `instructions` (D3) | **5b** (A1): sai `accept_diagnostics` | uma chave |
| `ingest/tests/fixtures/v1/prepare-camera/dossier.json`, `prepare-camera/query.json`, `prepare-camera-numbered/query.json` | instruções, escopos, textos do `prepare` | **5b** (A1): "Edition com N diagnósticos" vira `FILE_NOT_READ` por arquivo | um item dos limites |
| `studio/tests/evidence-v1/…/project.json`, `turns/0{1,2}/prepare-request.json`, `turns/0{1,2}/prepared/request.json` (5) | refeitos (D5) | **5b** (A1): sai `accept_diagnostics`, e com ele mudam os hashes do pacote e o fixado no `store.rs` | o `evidence-v1` inteiro de novo |
| `llm-engine/tests/fixtures/world-chain-context.json` | textos do `prepare` nos limites | **5b** (A5): "Contexto do dono truncado" vira `OWNER_CONTEXT_LIMIT` com detalhes | um item dos limites |
| `ingest/tests/evidence-fixtures/suggestion-record.golden.json`, a sugestão do `evidence-v1` | medida, escopo do envelope | **5b** (A5): `max_items` vira `ITEM_LIMIT` com detalhes | um item; no `evidence-v1`, tudo de novo |
| `ingest/tests/evidence-fixtures/{compacta,fatos,simples}.query.json`, `evidence-v1/…/turns/0{1,2}/claims/query.json` | instruções | **5c** (C7 e `LACUNA`): muda o `response_schema` embutido | o `response_schema`; no `evidence-v1`, tudo de novo |

**Proposta de ajuste (D1 e D2, seção 7):**
- **O 5a leva a parte gravada do 5b:** o A1 inteiro (o `prepare` não recusa mais, cada arquivo não lido vira `FILE_NOT_READ` com o caminho e a mensagem, e o `accept_diagnostics` sai), e, do A2 e do A5, o que entra na sugestão e no bundle (o código do envelope pela linguagem; os cortes do envelope e do dono com os detalhes). **Regra para o 5b:** não muda formato gravado; o que ele declara sai nas rotas (`/api/calls`, `/api/used-by`, `/api/envelope`) e, no passo 7, na entrega. Com isso o A3 não vai para o grafo gravado.
- **A consulta de claims do 5a cita o schema da resposta pelo identificador** (`"answer_schema": "librarian/answer/v0"`, o `$id` que o 5c dá ao `answer-v0.schema.json`), sem embuti-lo. A consulta deixa de ter a palavra `LACUNA` (ela vinha das instruções e do `response_schema`), e o 5c muda o schema e a conferência, não os bytes da consulta.

## 2. O 5a

### 2.1 O que é regravado [verificado: lista do script, conferida à mão]

Com D1 a D5 como recomendados. **Grupo** é a razão; **o que muda** é o conteúdo.

| # | Arquivo | Grupo | O que muda |
|---|---|---|---|
| 1 | `graph-engine/tests/fixtures/legacy-v0.1/query-all.json` | 8, 10 | sai `instructions` (as 4 de `graph_engine.rs:229-234`); `unknowns_scope` (3) vira o selo `NO_RELEVANCE_SELECTION`; `execution_scope` de código vira `SOURCE_DESCRIBES_CODE_NOT_EXECUTION`; o de `test_run` fica (D6); `metadata_scope` (3) e `scope` (4) saem |
| 2-4 | `legacy-v0.1/selection-all.json`, `selection-capture.json`, `selection-code.json` | 10 | os mesmos escopos, sem as instruções (são seleções) |
| — | `legacy-v0.1/dossier.json` | — | **não muda** (é a entrada; o "measure" do script é o `test_run`, a captura da RD-64) |
| 5-7 | `ingest/tests/evidence-fixtures/compacta.{request,context,query}.json` | 8, 10, D2 | `language` sai do contexto; `instructions` e `response_schema` saem da consulta (entra `answer_schema`); textos do `prepare` viram entradas e selos |
| 8 | `evidence-fixtures/congelada.query.json` | 8, 10 | instruções; escopos; textos do `prepare` |
| 9-11 | `evidence-fixtures/fatos.{request,context,query}.json` | 8, 10, D3, B | `instructions` do projeto (D3); a autoria do fato vira selo; "Fichas F são" sai (vira o selo do fato); `project_instructions` sai |
| 12-14 | `evidence-fixtures/simples.{request,context,query}.json` | 8, 10, D2 | como o `compacta` |
| 15 | `evidence-fixtures/suggestion-record.golden.json` | 9, 10, D1 | sai `measure`; `limits` do envelope viram selos ou saem; `max_items` vira `ITEM_LIMIT` com detalhes; as descrições das regras do inventário em inglês (2.2) |
| 16-18 | `ingest/tests/fixtures/v1/prepare-camera/dossier.json`, `prepare-camera/query.json`, `prepare-camera-numbered/query.json` | 8, 10, D1 | instruções; escopos; textos do `prepare`; diagnósticos viram `FILE_NOT_READ` |
| 19-20 | `ingest/tests/fixtures/v1/prepare-request.json`, `prepare-request-numbered.json` | D1, D3 | saem `instructions` e `accept_diagnostics` |
| 21-22 | `llm-engine/tests/fixtures/camera-studio-context.json`, `world-chain-context.json` | 10, D1, D3 | limites viram entradas; `project_instructions` sai; o corte do dono com detalhes |
| 23-46 | `studio/tests/evidence-v1/**` (24 arquivos: `manifest.json`, `project.json`, `commands.jsonl`, a edition, `graph-v2.json`, `run.json`, `last-turn.txt`, a sugestão, as 2 perguntas; as 2 execuções saem) | D5 | refeito inteiro pelo código do 5a: pacote do formato 3, sem medida, sem instruções, com os selos |
| — | `store.rs:7627` (hashes fixados), `librarian-evidence/tests/independence.rs` (`PINNED`) | D5 | os hashes novos |

**Não muda:** as fixtures de busca (`prepare-camera/search.json`, `search-*.json`: busca congelada, RD-27, RD-92), `ingest/tests/fixtures/v1/graph-v2.json`, `llm-engine/tests/fixtures/world-chain-sonnet.txt` (uma resposta; `LACUNA` é do 5c), `studio/src/fixtures/rodada*.json` (são da Escada; o "measure" ali é outro campo).

**Os testes que mudam** [verificado: funções `#[test]` cujo corpo cita o padrão; é um teto, não a conta final]:
- `llm-engine/tests/claims.rs`: os 4 da spec (`limits_and_project_instructions_are_added_only_when_present` `:395`, `strict_text_rejects_lines_and_code_the_claim_does_not_cite` `:437`, `precise_location_refuses_the_whole_function_as_the_operation` `:528`, `edits_are_checked_against_the_evidence_and_derive_a_diff` `:664`).
- `studio/src/store.rs`: 29 citam a medida, a prosa ou o formato 1 (lista na seção 2.3). Os 5 que usam `format_1_store()` e os de divergência de medida saem; os de prosa e de medida, também (item 9); os outros perdem só as asserções da medida.
- `ingest/tests/agnostic.rs` (até 43), `ingest/tests/envelope.rs` (até 6), `ingest/tests/prepare.rs` (até 4), `graph-engine/tests/legacy_exports.rs` (1), `graph-engine/tests/content.rs` (até 2), `librarian-evidence/tests/independence.rs` (3).

### 2.2 Texto gravado de hoje → entrada do catálogo ou selo [verificado nos produtores; o destino é proposta]

| Onde nasce | Texto ou código de hoje | Vai para | Por quê |
|---|---|---|---|
| `graph_engine.rs:229-234` | as 4 instruções padrão | sai | item 8 |
| `llm-engine/src/claims.rs:236-292`, `english.rs`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8` | as instruções de claims (pt e en) | sai | item 8 |
| `llm-engine/src/claims.rs` (`response_schema` na consulta) | o schema embutido | `answer_schema: "librarian/answer/v0"` | D2 |
| `graph_engine.rs:482` | `unknowns_scope` | selo `NO_RELEVANCE_SELECTION` | B |
| `graph_engine.rs:536` | `execution_scope` (código) | selo `SOURCE_DESCRIBES_CODE_NOT_EXECUTION` | B |
| `graph_engine.rs:529` | `execution_scope` (`test_run`) | fica | captura congelada (RD-64); D6 |
| `graph_engine.rs:486`, `nature.rs:48-54` | `metadata_scope` | sai | sem selo no v0 (RD-63) |
| `graph_engine.rs:503` | `scope` da janela | sai | sem selo no v0 (`WINDOW_MAY_CUT_DECLARATION` recusado, RD-63) |
| `graph_engine.rs:643` | `scope` da seleção | sai | descreve a forma (RD-38) |
| `bundle.rs:67` | `validation_scope` | sai | descreve a forma |
| `bundle.rs:69` | "Não autentica execução…" | selo `SOURCE_DESCRIBES_CODE_NOT_EXECUTION` | B |
| `bundle.rs:70` | "Não é snapshot atômico" | selo `NOT_ATOMIC_SNAPSHOT` | B |
| `bundle.rs:71` | "Não valida semanticamente…" | selo `MECHANICAL_CHECK_ONLY`? ou sai | D6 |
| `bundle.rs:72` | "Nenhum envio HTTP…" | sai | o transporte saiu (passo 1) |
| — (os hashes do `origin.json`) | — | selo `NOT_SIGNED` | B (o texto do perfil em `extractors/mod.rs` fica no manifesto) |
| `prepare.rs:345-350` | "Fichas descrevem onde…" | sai | descreve a forma |
| `prepare.rs:353-357` | "Contexto do dono: …" | selo `WRITTEN_NAMES_ONLY` | B |
| `prepare.rs:358-363` | "{n} escritas … não foram seguidas" | `FIELD_WRITE_RECEIVER_UNKNOWN` (`details.count`) | gap |
| `prepare.rs:364-370` | "Declarações chamadas pelo alvo…" | selo `WRITTEN_NAMES_ONLY` | B |
| `prepare.rs:372-374` | "Contexto do dono truncado em {n}" | `OWNER_CONTEXT_LIMIT` (`details.limit`) | cut (D1) |
| `owner.rs:298` (via `prepare.rs:375`) | a nota do dono | `ABOVE_CANDIDATE_LIMIT` (`details.what: "owner_type"`, `count`) | gap (D1) |
| `prepare.rs:377-385` | "Fichas F são…" | `FACTS_APPROVED_BY_AGENT` nos 26 marcados; os outros fatos sem selo de revisão | B; D8 (decidido) |
| `prepare.rs:386-393` | "Topos de arquivo são…" | sai | descreve a forma |
| `prepare.rs:394-401` | "Edition com {n} diagnósticos" | `FILE_NOT_READ` por arquivo (`details.path`, `code`, `message`) | A1 (D1) |
| `prepare.rs:403` | as notas do cliente | ficam como texto do cliente | já marcadas `UnverifiedClientText` |
| `prepare.rs:157`, `search.rs:349-351` e os limites do perfil de busca | os limites da busca | ficam, num campo próprio | busca congelada (RD-27, RD-92); D6 |
| `prepare.rs:203`, `:214`, `:219`, `:260-261` [passo-02/parada-1, 2.3] | a frase de cada ficha e a autoria "registro estrutural" | sai (os dados já estão na ficha) | D-muda 1, RD-38 |
| `prepare.rs:484-541` (`owner_statement`) | a frase das fichas acrescentadas ("Chamada por…", "Contexto do dono: …", "Decorador de…") | sai (o motivo já está em `FichaReason`) | RD-38; 0 fixtures JSON, só os testes `dono_2_3b.rs` e `g6d.rs` |
| `studio/src/claims.rs:12` | `LIMITS` da conferência | selo `MECHANICAL_CHECK_ONLY` | B |
| `llm-engine/src/bin/claims.rs:26` | "Mechanical checks only…" | selo `MECHANICAL_CHECK_ONLY` | B |
| `facts.rs:22` | `AUTHORSHIP` | sai das saídas; a linha gravada não muda | RD-65 |
| `facts.rs:23` | `LIMITS` dos fatos | sai; `FACTS_APPROVED_BY_AGENT` nos marcados | B; D8 (decidido) |
| `envelope.rs:329` | "Suggested envelope: written names only…" | selo `WRITTEN_NAMES_ONLY` | B |
| `envelope.rs:330` | "Callers and types are added only…" | sai | descreve o `used_by` por nome |
| `envelope.rs:476` | "Behavior covers loops…" | `BEHAVIOR_NOT_EXTRACTED` | gap |
| `envelope.rs:478` | "No measure of this edition…" | sai | medição (item 9) |
| `envelope.rs:201` | `write_not_followed` | `FIELD_WRITE_RECEIVER_UNKNOWN` | gap |
| `envelope.rs:207` | `field_without_writer` | `FIELD_WRITE_NOT_DISTINGUISHED` (Python) / `FIELD_WRITER_NOT_FOUND` (Rust) | A2 (D1) |
| `envelope.rs:269`, `:277` | `homonym_call` | `SAME_NAME_CANDIDATES` / `ABOVE_CANDIDATE_LIMIT` | gap |
| `envelope.rs:303` | `homonym_type` | `TYPE_REFERENCE_AMBIGUOUS` | gap |
| `envelope.rs:456`, `:460`, `:462` | `test`, `max_items`, `budget` | `TEST_CODE_LEFT_OUT`, `ITEM_LIMIT`, `BYTE_BUDGET_LIMIT` | cut (D1) |
| `envelope.rs:468` | `origin_left_out` | `BYTE_BUDGET_LIMIT` (`details.role: "origin"`) | cut (D1) |
| `inventory.rs:64-` | as descrições das regras embutidas (pt) | traduzidas para o inglês | são dado da regra, não mensagem; vão no registro da sugestão |
| `instrument.rs`, `execution.rs:39` | limites da medição | saem da sugestão com a medida | item 9 (o Medir fica compilado, RD-81) |
| `lexicon.rs:49-66` | as instruções do pedido do léxico | ficam | léxico congelado; D4 |
| `search.rs:289` | `no_lexical_evidence` | fica | saída da busca (RD-92) |

*Não entram:* os textos de escopo do perfil (`extractors/mod.rs`), que ficam no manifesto (seção 4); os códigos de ajuste e a palavra `LACUNA` (5c).

### 2.3 Os 29 testes do `store.rs` que citam a medida, a prosa ou o formato 1 [verificado]

`open_generate_and_ask_light_the_graph_and_prepare_a_numbered_query` (`:2119`), `claims_questions_derive_a_checked_context_and_pasted_answers_are_checked` (`:2185`), `chain_steps_carry_checked_locations_and_current_reviewed_facts_never_the_text` (`:2386`), `a_suggestion_tells_counted_without_running_from_no_coverage_and_selects_the_same` (`:3312`), `each_kind_of_zero_has_its_own_evidence` (`:4102`), `a_record_says_the_measure_it_used_and_tells_none_from_unreadable` (`:4393`), `with_a_measure_the_record_names_the_execution_used_and_the_hash_of_its_bytes` (`:4417`), `the_hash_recorded_is_of_the_bytes_the_measure_was_read_from` (`:4611`), `a_measure_changed_after_it_was_read_is_never_answered_and_never_given_the_new_hash` (`:4633`), `with_two_measures_the_reading_is_the_one_the_current_rule_picks` (`:4701`), `with_a_hundred_measures_the_suggestion_reads_and_names_the_one_that_started_last` (`:4862`), `a_question_asked_gets_its_package_in_claims_and_in_prose` (`:5024`), `a_gathered_question_tells_its_origin_and_names_its_checked_selection` (`:5103`), `the_measure_at_the_question_is_the_one_read_then_or_says_there_was_none_or_it_could_not_be_read` (`:5169`), `the_projects_instructions_are_those_the_query_carries_or_there_are_none` (`:5212`), `a_stored_package_is_the_one_its_inputs_give_and_says_what_its_files_say` (`:5347`), `h1_a_package_agrees_with_its_mark_and_with_the_files_of_its_turn` (`:5594`), `h1_an_older_question_keeps_its_checks_and_a_stripped_one_looks_older` (`:5706`), `h2_units_come_again_from_the_editions_snapshots` (`:5736`), `each_part_a_package_binds_is_checked_on_its_own` (`:6069`), `the_selection_record_is_checked_before_a_send_and_made_again` (`:6414`), `h4_tells_each_reason_a_suggestion_cannot_be_made_again_and_never_simulates_one` (`:7103`), `evidence_shows_what_was_recorded_with_each_question_and_what_is_checked_now` (`:7255`), `evidence_tells_each_h4_reason_and_never_as_a_failure_of_the_package` (`:7337`), `a_question_whose_selection_rested_on_an_earlier_measure_records_that_it_diverges_and_is_still_sent` (`:7497`), `each_state_of_the_comparison_comes_from_a_real_question_and_is_made_again_by_h3` (`:7523`), `a_format_2_divergence_changed_consistently_is_refused_and_one_changed_to_agree_is_made_again` (`:7566`), `a_format_1_package_written_before_format_2_passes_h1_to_h3_as_it_was_and_keeps_its_bytes` (`:7623`), `a_format_1_package_is_made_again_by_its_own_rule_and_not_read_as_format_2` (`:7653`).

Na Parada 2, cada um sai (o que só confere a medida, a prosa ou o formato 1) ou perde só essas asserções; o relatório da Parada 2 lista um por um, com o porquê.

## 3. Os 26 fatos

### 3.1 Onde estão [verificado]

| Cópia | Linhas | SHA-256 |
|---|---|---|
| `.studio/projects/healthchecks/facts.jsonl` (a original) | 26 | `487d031a67db…` |
| `C:\Users\beatl\librarian-backups\2026-11-30\studio\projects\healthchecks-25597e41\facts.jsonl` | 26 | o mesmo |
| `C:\Users\beatl\librarian-backups\2026-12-02\studio-chaves-antigas\projects\healthchecks-25597e41\facts.jsonl` | 26 | o mesmo |
| `C:\Users\beatl\librarian-gabaritos\passo-03\ensaio\.studio\projects\healthchecks\facts.jsonl` e `…\healthchecks-25597e41\facts.jsonl` | 26 | o mesmo |

- As 26 linhas são `event: "promoted"`, `F1` a `F26`, com `authorship: "revisão humana no Librarian Studio"` (fixa, `facts.rs:22`) e `gates` com `human_review`; **todas** têm a nota "Revisão do agente Claude no piloto Healthchecks (não é revisão humana; o contrato atual não tem campo para isso)". Não há `revoked`.
- **Nenhuma fixture de `crates/` tem esses fatos.** As fixtures `fatos.*` têm um fato inventado, com a mesma autoria fixa. O portão lê o `facts.jsonl` (`tools/precisao/portao.js:307`) e acha cada fato pelo primeiro registro com o `id` (`:310`); a verdade dele está em `tools/precisao/fixtures/fatos.json`, que não muda.
- Os fatos saem hoje por três caminhos: `/api/facts` (`facts.rs:87-116`, com o `LIMITS` de pessoa), o passo da cadeia que os leva para o bundle (`prepare.rs:377-385`, "Fichas F são… revisadas por uma pessoa") e o contexto de claims (`reviewed_facts`, com a `authorship`). O pacote guarda os bytes da linha `promoted` (`facts.rs:132-141`, `promotion_lines`).

### 3.2 A forma proposta da marca (acréscimo, RD-65)

Uma linha nova por fato, no fim do mesmo `facts.jsonl`, no padrão do `revoked` (`facts.rs:77`):

```json
{"format_version":1,"event":"approved_by_agent","id":"F1","basis":"RD-65","marked":"<data e hora>"}
```

- As 26 linhas `promoted` não mudam; o `append` (`facts.rs:256`) é o mesmo. O pacote de perguntas antigas guarda os bytes da linha `promoted`, que não mudam [leitura].
- Quem lê: `facts.rs` passa a ver se há um `approved_by_agent` para o `id`; havendo, o fato sai com `FACTS_APPROVED_BY_AGENT`. Sem ele, o fato sai sem selo de revisão (D8, decisão do usuário): a rota `/api/review` não distingue quem aprovou.
- **Por onde os 26 foram promovidos** [verificado]:
  - pela rota `POST /api/review` (`studio/src/main.rs:189-198`), que chama `Store::review` (`studio/src/facts.rs:27`);
  - com `approved`, ela grava a decisão no `reviews.jsonl` da resposta (`facts.rs:69`) e a linha `promoted` no `facts.jsonl` (`facts.rs:70`), com a autoria fixa `AUTHORSHIP` (`facts.rs:22`, usada em `:57`) e `human_review` nos `gates` (`facts.rs:64`);
  - é o único código que escreve `event: "promoted"` [verificado: `grep` em `crates/` e `tools/`; o outro achado, `ingest/src/evidence.rs:2040`, só lê];
  - os 26 têm a forma dessa função e, cada um, a sua decisão `approved` no `reviews.jsonl` da própria resposta (`.studio/projects/healthchecks/runs/20261118-061046/turns/{01,02,06,08,09,11,13,14}/sends/*/reviews.jsonl`), com a mesma nota e a mesma hora do fato: 26 de 26, de `20261118-063752` a `20261118-064543` [verificado, script de leitura];
  - quem chamou a rota foi o agente do piloto [leitura de `docs/reports/PILOTO-1-HEALTHCHECKS.md:9` e `:246`, que é histórico; MAP-O94, `docs/reports/mapeamento/07-envio.md:665`].
  - *O método não pega* uma linha escrita à mão com a mesma forma; o `reviews.jsonl` de cada fato torna isso improvável, não impossível.
- O portão continua achando a linha `promoted`, que vem antes [leitura de `portao.js:310`].
- *Alternativa recusável:* um campo novo numa linha reescrita, que a RD-65 proíbe ("marcar, não apagar"; a spec, "nunca reescrita das linhas").

### 3.3 Sem tocar a `.studio` original?

**Não há jeito.** A RD-65 pede a marca **no dado**, e o dado é o `facts.jsonl` da `.studio`; uma lista dos 26 no código seria marca no código, não no dado. Por isso a decisão D7 (seção 7): **migração** como a do passo 3, com um script que acrescenta as 26 linhas, ensaiada em cópias na Parada 2 (portão, baterias e testes sobre cópia marcada) e **aplicada à original só no fechamento, depois do "validado"**, com o backup e o registro em `.studio/migracoes/`. Até lá a original fica inalterada e a conferência de sempre vale.

## 4. O manifesto da edition (risco R2 do passo 2)

- **Os textos de escopo do perfil só vão para o `manifest.json`** [verificado: `librarian-ingest/src/lib.rs:415` grava `registry.limits()`; o único leitor é `:458`, que abre a edition só se forem iguais; `grep` de `manifest.limits` e `registry.limits` em `crates/` não acha outro uso]. Eles não saem para o agente nem para a página. Os do perfil de busca (`search_limits`) entram no relatório da busca (`search.rs:291`, `:354`), que é congelada.
- **Proposta:** os textos do perfil não mudam; os selos nascem no código que monta cada saída (o bundle, a origem, o contexto e o resultado da conferência, a sugestão, os fatos). **Nada de perfil novo, nada reingerido**; as editions de hoje abrem como antes.
- **O portão** roda como sempre: gera runs novos com o binário (`portao.js:533`), confere `verify-graph` nas editions antigas (`:539`) e compara o grafo. As contagens não mudam, porque nenhuma regra de ligação muda. As fontes novas são registradas (`--fontes`).
- *Limite:* um uso dinâmico do manifesto (ler o JSON inteiro e mandar para fora) não aparece no `grep` por campo; procurei também `"limits"` nas rotas do studio e não achei saída do manifesto [verificado: `studio/src/*.rs`].

## 5. O que deixa de abrir

- **As 14 perguntas** do Healthchecks (`.studio/projects/healthchecks/runs/20261118-061046/turns/01` a `14`): pacotes do formato 2 [verificado: `format_version` 2 nas 14]. Com o formato 3 (sem a medida), o H1 recusa o formato antigo; o H2 e o H3 não rodam. As 2 sugestões gravadas (`suggestions/9884da78…`, `a9009006…`) deixam de ser refeitas no H4.
- **Os registros com prosa:** 0 na `.studio` [verificado: nenhuma `question.json` com `prose`]. **Com medida:** as 14 perguntas e as 2 sugestões gravam `read_status`; nenhuma pergunta nova grava medida desde o passo 1 (RD-88).
- **O raytracer** não tem pergunta gravada [verificado].
- **Quem depende deles** [leitura, pelo `grep` das rotas usadas]:
  - **As 10 baterias:** usam `/api/calls`, `/api/used-by`, `/api/project`, `/api/generate`, `/api/status`, `/api/views`, `/api/tests`, `/api/turns`, `/api/models`, `/api/transports` e `/api/envelope/suggest` (só a 2.3b, que lê os itens e os motivos da sugestão, não a medida). Nenhuma abre `/api/evidence` nem `/api/facts`. O `/api/turns` só lista (`main.rs:171`). *O método não pega* uma bateria que leia o H1 a H3 pela tela sem chamar a rota pelo nome; a Parada 2 roda todas.
  - **O portão:** não lê pacote nem sugestão; lê o `facts.jsonl` (seção 3).
  - **A página:** mostra o H1 a H3 de uma pergunta antiga como recusa (já traduz recusas pelo identificador, passo 2) e os limites do `/api/facts` como texto (`index.html:5924`): passa a mostrar o selo de cada fato.

## 6. Propostas de texto (não aplicadas)

### 6.1 PLANO, tabela dos passos (troca a linha do passo 5 por três)

> | **5a. Os formatos gravados** | Refazer de uma vez os formatos que o Librarian grava (a consulta, o bundle, o pacote, a sugestão, o contexto e o resultado da conferência): saem as instruções ao modelo, o `language`, as instruções do projeto e a medição; os textos e códigos gravados viram entradas do catálogo e selos; o arquivo não lido vira `FILE_NOT_READ` (o `accept_diagnostics` sai); os 26 fatos de agente ganham a marca no dado e saem com `FACTS_APPROVED_BY_AGENT`. As fixtures de formato são regravadas uma vez só. | RD-18, RD-20 (instruções), RD-24 (a marca), RD-33, RD-38, RD-63, RD-65, RD-82, RD-88, RD-92; o que o passo decidir: RD-148 em diante | 2 e 4b |
> | **5b. As declarações nas rotas** | Declarar nas rotas, sem mudar formato gravado, o que o Librarian não vê e o que deixou de fora: a escrita de campo no Python, o conteúdo de macro, o acesso dinâmico, os arquivos não extraídos, os motivos de "sem ligação" e o `NODE_LIMIT`; os selos de nó e de ligação ligados aqui. | RD-45, RD-54, RD-58, RD-60 (`gap` e `cut`) | 5a |
> | **5c. O lado da resposta** | O portão de claims com `refusal` e `adjustment`, as permissões no pedido, a conferência na hora de entregar, o registro imutável, o modelo e a versão declarados, o `answer-v0.schema.json` e a palavra `LACUNA`. | RD-20, RD-26, RD-60 (`refusal` e `adjustment`) | 5a |

E na linha do passo 6, "Depende de": `3, 4, 4b e 5c` (o 5c fecha o passo 5; o 5b vem antes dele ou junto, conforme a ordem que o usuário escolher: proposta `5a → 5b → 5c`). A frase "Ordem dos passos" do `00-estado.md` passa a `1, 2, 3, 4, 4b, 5a, 5b, 5c, 6, 7, 8`.

### 6.2 spec-05, seção nova "Divisão" (depois de "Objetivo")

> ## Divisão (RD-147)
>
> O passo 5 é feito em três subpassos, cada um com as suas paradas e o seu fechamento (CI verde, RD-120):
> - **5a, os formatos gravados:** os itens 8, 9 e 10; o A1 inteiro; o que o A2 e o A5 escrevem na sugestão e no bundle; da seção B, os selos da evidência inteira, o `MECHANICAL_CHECK_ONLY`, a marca dos 26 fatos e o `FACTS_APPROVED_BY_AGENT` (os outros fatos saem sem selo de revisão; o `REVIEWED_BY_PERSON` fica para o visto, no passo 6, e para o fato com o campo de revisor); a consulta de claims passa a citar o schema da resposta pelo identificador e leva as permissões na forma do `answer_permissions` do contrato v0. Toda fixture de formato é regravada aqui, uma vez.
> - **5b, as declarações nas rotas:** o resto do A2 ao A5 e os selos de nó e de ligação. **Não muda formato gravado.**
> - **5c, o lado da resposta:** C1 a C7, o `answer-v0.schema.json` e a palavra `LACUNA`. Não muda os bytes da consulta de claims.
>
> A Parada 1 de cada subpasso confere que ele não regrava o que outro regravou (`docs/reports/passo-05a/parada-1.md`, seção 1.3).

## 7. Decisões para o usuário

Uma por bloco. Cada uma diz o que é, uma comparação, as opções e a minha recomendação.

### D1. O que o 5b grava junto com o 5a

**O que é.** Algumas coisas do 5b (o "arquivo não lido" e os cortes do envelope e do dono) moram nos mesmos arquivos gravados que o 5a vai refazer. Se ficarem no 5b, esses 10 arquivos são refeitos duas vezes, e o `evidence-v1` inteiro também.
**Comparação.** É como pintar uma parede e, na semana seguinte, abrir nela o buraco da tomada: melhor abrir o buraco antes de pintar.
**Opções.**
- **A.** O 5a leva o A1 inteiro e, do A2 e do A5, o que vai para a sugestão e para o bundle. O 5b fica com o que sai só nas rotas e passa a ter a regra "não muda formato gravado".
- **B.** Manter a divisão e regravar os 10 arquivos (e o `evidence-v1`) de novo no 5b.
- **C.** O 5b antes do 5a. Não resolve: o 5a refaria os mesmos arquivos depois.
**Recomendo A.** Cada fixture muda uma vez, e o 5b fica só com o que se confere pelas rotas.

### D2. A consulta de claims e o 5c

**O que é.** A consulta de claims leva dentro dela o formato da resposta (`response_schema`), com a palavra `LACUNA`. O 5c vai mudar esse formato. Se ele continuar dentro da consulta, as 5 consultas gravadas mudam no 5a e de novo no 5c.
**Comparação.** Em vez de colar o regulamento inteiro em cada formulário, o formulário diz "siga o regulamento nº X". Quando o regulamento muda, os formulários já impressos não precisam mudar.
**Opções.**
- **A.** No 5a, a consulta passa a citar o schema pelo identificador (`answer_schema: "librarian/answer/v0"`), sem embuti-lo; o 5c escreve o arquivo com esse identificador.
- **B.** Manter embutido e regravar as 5 consultas no 5c.
- **C.** Escrever o `answer-v0` já no 5a (contraria a divisão que você decidiu).
**Recomendo A.** É o que o contrato v0 já prevê ("a referência ao schema da resposta", `desenho.md`, seção 10), e o schema embutido era a outra metade das instruções.

### D3. As instruções do projeto

**O que é.** Além das instruções fixas do Librarian, cada projeto pode ter as suas (`instructions` na configuração), que vão para a consulta como `project_instructions`. A RD-82 fala das instruções e do `language`; não diz destas.
**Comparação.** Tirar o roteiro da peça, mas deixar o bilhete do diretor colado no figurino.
**Opções.**
- **A.** Saem também: a consulta não leva nenhum texto para o modelo (RD-38: o prompt é do agente). O campo sai da configuração; projetos antigos com ele continuam abrindo (o campo é ignorado).
- **B.** Ficam até o passo 8, como texto do cliente marcado.
**Recomendo A.** O que elas fazem hoje [verificado]: o Healthchecks não tem (`"instructions": null`, `.studio/projects/healthchecks/project.json:16`); o **ray tracer tem 10** (`.studio/projects/raytracer/project.json:426`), todas regras de resposta para o modelo ("Responda em portugues…", "FACT: somente…", "Informacao necessaria ausente deve resultar em LACUNA…"), ou seja, prompt. O dado fica no `project.json` (não reescrevo a `.studio`); só deixa de ser lido e de ir para a consulta. Na página, o campo sai das configurações.

### D4. O `language` e o pedido do léxico

**O que é.** O `language` do projeto escolhe a língua das instruções (que saem) e também a língua do pedido manual do léxico (`lexicon.rs:20-27`, chamado em `store.rs:1209-1213`). O léxico está congelado (RD-27).
**Comparação.** O seletor de idioma do carro também liga o rádio: tirando o seletor, o rádio precisa de outro botão.
**Opções.**
- **A.** O pedido do léxico recebe a língua no próprio pedido (a página manda a língua da tela), e o `language` sai da configuração.
- **B.** O pedido do léxico fica só em inglês. Muda o congelado: perguntas em português passariam a receber palavras em inglês.
- **C.** O `language` fica só para o léxico até o passo 8.
**Recomendo A.** Tira o `language` do projeto, como a RD-82 pede, sem mudar o que o léxico faz.

### D5. O `evidence-v1` e os formatos antigos

**O que é.** O `evidence-v1` é uma loja gravada pelo código antigo, com pacotes do formato 1 e uma medida que diverge; serve para conferir que o formato antigo abre e que o crate `librarian-evidence` lê sem o studio. Com a medida fora (item 9), o pacote passa a um formato novo (3), e os formatos 1 e 2 deixam de abrir.
**Comparação.** Um disco de vinil guardado para testar a vitrola. Se a vitrola não toca mais vinil, ou se troca o disco, ou se tira o teste.
**Opções.**
- **A.** Refazer a loja inteira com o código do 5a (as 2 perguntas e a sugestão, sem as execuções), com os hashes novos fixados; saem os testes do formato 1 e da divergência de medida; os de independência ficam, com o disco novo.
- **B.** Refazer só os 4 arquivos de consulta que a spec cita. Não fecha: o pacote guarda o hash da consulta, e o formato 1 com a medida não abre mais.
- **C.** Apagar a loja e os testes. O crate `librarian-evidence` perde a conferência de que lê o que o studio grava.
**Recomendo A.** E, com ela: pacote formato 3, sugestão formato 2 e seleção formato 3, sem medida; os registros antigos recusados com o identificador do catálogo (`EVIDENCE_RECORD_INVALID`, `details.check: "format"`).

### D6. O que fica como texto

**O que é.** Três textos gravados não têm selo no v0 e não são do 5a mudar: os limites da busca (congelada; RD-92 diz "quando ela mudar"), o `execution_scope` do `test_run` (a captura, congelada, RD-64) e "Não valida semanticamente fichas ou respostas" (`bundle.rs:71`).
**Comparação.** Na mudança de casa, as caixas lacradas vão como estão; abrem-se na casa nova.
**Opções.**
- **A.** Os limites da busca vão para um campo próprio (`search_limits`), como texto marcado da busca; o `test_run` fica como está; o "não valida semanticamente" vira o selo `MECHANICAL_CHECK_ONLY` no bundle.
- **B.** Os três ficam como estão, misturados aos limites.
- **C.** O "não valida semanticamente" sai, sem selo.
**Recomendo A.** O `grep` de português continua achando esses textos, justificados.

### D7. Como marcar os 26 fatos na `.studio`

**O que é.** A marca tem de ir no dado (`facts.jsonl`), e a regra desta sessão é terminar com a `.studio` original inalterada. As duas coisas não cabem juntas.
**Comparação.** Corrigir um livro de registros: não se apaga a linha antiga; acrescenta-se uma nota no fim, com data, e só depois que o responsável assina.
**Opções.**
- **A.** Uma linha `approved_by_agent` por fato (seção 3.2), acrescentada por um script de migração. Na Parada 2, o script roda em cópias (testes, portão, baterias sobre a cópia marcada). No fechamento, depois do "validado", ele roda na original, com backup antes e registro em `.studio/migracoes/`, como no passo 3.
- **B.** Marcar já na Parada 2, na original.
- **C.** Não marcar no dado: o código reconhece os 26 por uma lista. Contraria a RD-65.
**Recomendo A.**

### D8. O selo dos fatos aprovados por pessoa

**O que é.** A divisão deu ao 5a o `FACTS_APPROVED_BY_AGENT`. O texto que ele substitui (`facts.rs:23`, "A fact reviewed by a person…") é o do `REVIEWED_BY_PERSON`, que a spec põe entre os selos "de nó e de ligação" (5b).
**Comparação.** Trocar a etiqueta "conferido pelo gerente" por "conferido pelo sistema" só nas caixas que o sistema conferiu: as outras ainda precisam da etiqueta certa.
**Opções.**
- **A.** O 5a põe os dois nos fatos: `FACTS_APPROVED_BY_AGENT` nos marcados e `REVIEWED_BY_PERSON` nos aprovados pela rota `/api/review`. O `REVIEWED_BY_PERSON` do visto da ligação fica para o passo 6.
- **B.** Só o `FACTS_APPROVED_BY_AGENT` no 5a; os outros fatos saem sem selo até o 5b.
**Recomendo A.** Hoje não há fato aprovado por pessoa na `.studio`, mas a rota existe.

## 8. O que mudou em cada crate (RD-91)

Nada: esta parada é só leitura. Arquivo novo: este relatório.

## 9. Achados

- `docs/plano/00-estado.md`, "Dados fora do Git": o caminho das rodadas do passo 4b está sem as barras (`C:Userseatllibrarian-gabaritospasso-04b`). Corrijo no fechamento do 5a.
- O `passo-02/parada-1.md`, seção 2.3, dizia que as notas do envelope não estão gravadas; as frases de escopo do envelope (`envelope.rs:329-330`, `:476`, `:478`) estão, nas 2 sugestões gravadas e nas 2 fixtures de sugestão [verificado]. Entram no item 10 (tabela 2.2).

## 10. O que validar

1. A seção 1.3 e as propostas D1 e D2 (a divisão sem regravação dupla).
2. A lista da seção 2.1 e a tabela da seção 2.2.
3. A forma da marca (seção 3.2) e o D7.
4. A seção 4 (o manifesto não muda) e a 5 (ninguém depende das 14 perguntas).
5. Os textos da seção 6.
6. As decisões D1 a D8.

## 11. Acréscimo (03/12/2026): os identificadores, as permissões e as correções

### 11.1 Cada identificador e selo no catálogo e no contrato v0 [verificado]

`catalog.rs` é `librarian-core/src/catalog.rs`; o contrato é `docs/plano/contrato/delivery-v0.schema.json`, com a lista `CatalogId` (gap e cut, `:65-98`) e a lista `Seal` (`:38-54`).

| Identificador | Tipo | Catálogo do passo 2 | Contrato v0 |
|---|---|---|---|
| `ABOVE_CANDIDATE_LIMIT` | gap | `catalog.rs:68` | `:67` |
| `SAME_NAME_CANDIDATES` | gap | `catalog.rs:69` | `:92` |
| `FILE_NOT_READ` | gap | `catalog.rs:74` | `:81` |
| `FIELD_WRITE_NOT_DISTINGUISHED` | gap | `catalog.rs:76` | `:78` |
| `FIELD_WRITER_NOT_FOUND` | gap | `catalog.rs:77` | `:80` |
| `FIELD_WRITE_RECEIVER_UNKNOWN` | gap | `catalog.rs:78` | `:79` |
| `TYPE_REFERENCE_AMBIGUOUS` | gap | `catalog.rs:79` | `:96` |
| `BEHAVIOR_NOT_EXTRACTED` | gap | `catalog.rs:85` | `:68` |
| `BYTE_BUDGET_LIMIT` | cut | `catalog.rs:94` | `:69` |
| `ITEM_LIMIT` | cut | `catalog.rs:95` | `:83` |
| `TEST_CODE_LEFT_OUT` | cut | `catalog.rs:96` | `:94` |
| `OWNER_CONTEXT_LIMIT` | cut | `catalog.rs:97` | `:89` |
| `EVIDENCE_RECORD_INVALID` | error | `catalog.rs:190` | não está, e não deve estar: a entrega leva só gap e cut; o error vai na resposta de erro da rota (`delivery-v0.schema.json:109`, RD-60) |
| `TEST_LEFT_OUT` | — | **não existe** | **não existe** |

| Selo | `catalog.rs` (lista fechada `Seal`) | Contrato v0 (`Seal`) |
|---|---|---|
| `REVIEWED_BY_PERSON` | `:342` | `:41` |
| `SOURCE_DESCRIBES_CODE_NOT_EXECUTION` | `:347` | `:46` |
| `NO_RELEVANCE_SELECTION` | `:348` | `:47` |
| `FACTS_APPROVED_BY_AGENT` | `:349` | `:48` |
| `NOT_ATOMIC_SNAPSHOT` | `:350` | `:49` |
| `NOT_SIGNED` | `:351` | `:50` |
| `MECHANICAL_CHECK_ONLY` | `:352` | `:51` |
| `WRITTEN_NAMES_ONLY` | `:353` | `:52` |

**`TEST_LEFT_OUT` ou `TEST_CODE_LEFT_OUT`:** vale `TEST_CODE_LEFT_OUT`. O relatório 09 propôs `TEST_LEFT_OUT` (`docs/reports/mapeamento/09-inventario-mensagens.md:99`); a RD-98 juntou `TEST_LEFT_OUT` e `TESTS_EXCLUDED` num só, `TEST_CODE_LEFT_OUT` (`docs/plano/decisoes.md:1283`), que é o do catálogo e do contrato.

**Nenhum identificador novo.** Por isso sigo para a Parada 2.

### 11.2 Correção do D5: como os formatos antigos são recusados [verificado]

O `EVIDENCE_RECORD_INVALID` está no catálogo, mas **nenhum código o emite** (`grep` em `crates/`). *O método não pega* um uso pelo texto `"EVIDENCE_RECORD_INVALID"` montado em tempo de execução; também procurei essa string e não achei. Os três registros já têm o seu caminho de recusa para um formato desconhecido. O 5a só deixa de conhecer os formatos antigos; não cria código novo de recusa:

- **O pacote** (formatos 1 e 2): `PACKAGE_CHECK_FAILED` com `level: "integrity"` e `check: "mark_format_unknown"` (`librarian-evidence/src/check.rs:108-112`; a função `refuse`, `:91-93`). É o que um formato desconhecido já recebe hoje.
- **A seleção** enviada por um cliente com o formato antigo: `SELECTION_REFUSED` com `check: "selection_shape"` (`studio/src/store.rs:608`; a forma, `ingest/src/evidence.rs:2653-2655`). A seleção gravada de uma pergunta antiga nem chega a ser lida, porque o pacote é recusado antes.
- **A sugestão** no H4: hoje um registro que não abre sai como `suggestion_missing` (`librarian-evidence/src/suggestion.rs:119`). Para uma sugestão do formato 1, que está lá, isso seria falso. **Proposta (sem identificador novo):** o 5a muda as regras da seleção, porque os motivos `write_not_followed`, `homonym_call` etc. viram identificadores do catálogo. Por isso `envelope::RULES_VERSION` passa de `envelope-1` para `envelope-2` (`ingest/src/envelope.rs:18`). O H4 lê o `rules_version` do registro antes de abri-lo inteiro e diz `rules_version_differs` (`ingest/src/evidence.rs:3077`), que é verdade para as 2 sugestões gravadas.

### 11.3 A `policy` na forma do `answer_permissions` (correção 2) [verificado o de hoje; o resto é proposta]

- **Hoje** a consulta grava `"policy": {"allow_inference", "allow_hypothesis"}` (`llm-engine/src/claims.rs:233`, `struct Policy` em `:18-21`) e, à parte, `"allow_edits": true` só quando a mudança é pedida (`:275-276`). O `context.json` grava o mesmo: `policy` (`:43`) e `allow_edits` (`:69`).
- **O contrato v0** tem `answer_permissions: {inference, hypothesis, edits}`, três booleanos com padrão `false`, sem outro campo (`delivery-v0.schema.json:367-376`; `desenho.md:493`).
- **No 5a:**
  - a consulta e o contexto passam a gravar `"answer_permissions": {"inference": …, "hypothesis": …, "edits": …}` no lugar de `policy` e `allow_edits`, sempre com os três campos;
  - `struct Policy` vira `AnswerPermissions`, e a conferência (`claims.rs:382`, `:390`; a das edições em `claims/edits.rs:72`) lê dela;
  - o `allow_patch` (o diff unificado do CLI, fora do contrato) fica onde está; o studio nunca o liga.
- **O que não decido (é do 5c):**
  - **De onde vêm os valores.** Hoje vêm da configuração do projeto (`studio/src/store.rs:949`; o `edits` vem de `settings.allow_patch`, `:951`). O C2 do 5c os traz pergunta a pergunta, com a recusa `PERMISSION_NOT_GRANTED`. As perguntas gravadas guardam os valores que tiveram, e a forma não muda de novo.
  - **O que a resposta pode ter.** Com o D2, a consulta deixa de embutir o schema estreitado pela `policy` (`claims.rs:312-320`: sem `INFERENCE` ou `HYPOTHESIS` no `enum` quando não permitidos) e passa a citar `librarian/answer/v0`. Até o 5c, quem barra uma categoria não permitida é só a conferência (`claims.rs:382-391`, `inference_not_allowed` e `hypothesis_not_allowed`), como já faz hoje.

Nada disso pede uma decisão do 5c para fixar a forma: os bytes que o 5a grava são os que o C2 vai gravar.

### 11.4 As decisões do usuário (03/12/2026)

| | Decisão |
|---|---|
| D1 | **A.** Entram no 5a os dois critérios de pronto. A cópia sintética com erro de sintaxe deixa a pergunta seguir e sai `FILE_NOT_READ`, com o caminho e a mensagem. O `Check.ping` sai com `FIELD_WRITE_NOT_DISTINGUISHED` para `status` e os outros 9 campos. |
| D2 | **A,** com a forma do `answer_permissions` (11.3). |
| D3 | **A.** |
| D4 | **C.** O `language` sai da consulta e fica na configuração só para o pedido do léxico (congelado, RD-27) até o passo 8. Nada muda no léxico nem na página. Recusadas: A (muda a interface do congelado) e B. |
| D5 | **A,** com a recusa corrigida (11.2). Antes de refazer, o `evidence-v1` antigo é copiado para `C:\Users\beatl\librarian-gabaritos\passo-05a\evidence-v1-antigo\`. |
| D6 | **A.** |
| D7 | **A,** com estas condições: o script não acrescenta duas vezes a mesma marca; os hashes do `facts.jsonl` e da `.studio`, antes e depois, ficam registrados, e o novo vira a referência dos próximos fechamentos (no `00-estado.md` e no `CLAUDE.md`); os 4 backups ficam sem marca, anotados como "antes da migração"; há um teste para a marca de id inexistente e para a marca repetida. |
| D8 | **Nem A nem B.** O 5a põe só o `FACTS_APPROVED_BY_AGENT`, nos 26 marcados. Os outros fatos saem sem selo de revisão até existir o campo de quem revisou (depois do passo 8, RD-65), e o texto de `facts.rs:23` sai. O `REVIEWED_BY_PERSON` fica para o visto (passo 6) e para o fato com o campo de revisor. Motivo: a rota não distingue quem aprovou (MAP-O126). Recusadas: A (o selo de pessoa pela rota) e B. |

As correções 1 e 3 do usuário estão aplicadas: a numeração (seção 6: RD-147 e RD-148 em diante) e a seção 3.2.
