# Passo 2, Parada 1: o catálogo (só leitura)

**Data:** 01/12/2026. **Base:** `main` em `4386792` (fim do passo 1). **Spec:** [spec-02-ingles-e-catalogo.md](../../plano/spec-02-ingles-e-catalogo.md).
**Só leitura:** nenhum código, teste, fixture, schema, `.studio`, Healthchecks ou ray tracer mudou. A `.studio` original foi só lida (`grep`, `node` lendo JSON); nada foi executado sobre ela. Nenhum LLM foi chamado.
**Marcas:** [verificado] = li ou rodei nesta parada; [leitura] = conclusão minha. Os caminhos são relativos à raiz; dentro das tabelas, relativos a `crates/` quando começam pelo crate.

---

## 0. Resumo

- **O passo 1 levou 73 textos e 81 códigos** do inventário (todos de peças que saíram) e trouxe 3 frases novas em português e 1 código. Sobram **815 literais de texto (660 distintos por arquivo)** e 850 códigos em `crates/` sem os testes [verificado, seção 1].
- **A lista proposta tem 132 identificadores:** 21 `gap`, 8 `cut`, 66 `refusal`, 4 `adjustment`, 33 `error` (seção 3). O `CatalogId` do schema passa a ser o enum dos 29 `gap` e `cut`; o `basis` passa a ser o enum `name`, `receiver`, `type`, `import`, `scope` (seção 5).
- **O achado que mais pesa (risco R1):** o motivo da RD-82 (não mudar bytes conferidos antes do passo 5) vale também para os outros textos que entram no query, no bundle, no pacote, na sugestão e no `facts.jsonl`: estão em 28 arquivos de fixture e em até 88 arquivos da `.studio`. Traduzi-los agora é regravar fixtures congeladas e tirar o H1 a H3 das 14 perguntas, o que a RD-82 empurrou para o passo 5. É a **decisão 1**.
- **Outros dois que a spec não previu:** os textos de escopo do perfil estão no manifesto de cada edition e uma edition só abre se forem iguais (`lib.rs:432-433`); mexer neles fecha as duas editions da `.studio` (R2). E o `store.rs:656` decide o H2 pelo começo da frase (`starts_with("H2:")`), então trocar a frase muda o comportamento se o código não mudar junto (R3).
- **Nenhuma bateria compara frase em português do back-end.** Elas comparam códigos que podem mudar: `basis` (6 baterias), `type_rule` (2), `reason` (2) [verificado, seção 7].
- **O portão:** se o `reason` do `/api/calls` passar a `UPPER_SNAKE`, o leitor do portão ganha uma tabela de volta aos nomes de hoje, num lugar só por arquivo; a prova é o relatório igual à linha de base, antes e depois (seção 8).
- **13 decisões** para o usuário, em lote, na seção 12.

---

## 1. O relatório 09 contra o código de hoje

### 1.1 O método, refeito [verificado]

O script do relatório 09 (`lits.js`) ficou só no scratchpad daquela sessão. Refiz pelo método descrito (`09-inventario-mensagens.md`, seção "Método", itens 1 a 3): os `.rs` versionados em `crates/` sem `tests/`, `examples/` e `build.rs`; cada arquivo cortado no primeiro `#[cfg(test)]` seguido de `mod … {`; literais `"…"`, `r"…"`, `r#"…"#`, pulando comentários; **texto** = tem espaço e ao menos duas palavras; **código** = `snake_case` ou `UPPER_SNAKE` com `_`.

| Base | Arquivos | Literais | Códigos | Textos | Textos distintos por arquivo |
|---|---|---|---|---|---|
| `22f81bf` (base do relatório 09) | 63 | 1.864 | 976 | 888 | 730 |
| `83a75fc` (antes do passo 1) | 63 | 1.864 | 976 | 888 | 730 |
| `4386792` (hoje) | 54 | 1.665 | 850 | 815 | 660 |

**Os códigos batem com o relatório 09 (976); os textos não (888 contra 864; 730 contra 706).** A diferença é da minha reconstrução do filtro de "texto" (o relatório não guarda o script); por isso comparo as três bases com o mesmo script, e não com os números do relatório. *O que o método não pega* é o mesmo do relatório 09 (texto montado de pedaços curtos, mensagem de biblioteca repassada por `e.to_string()`, código de uma palavra só, a página).

### 1.2 O que o passo 1 levou e trouxe [verificado]

Diferença entre `83a75fc` e hoje, por (arquivo, literal):

- **Saíram 73 textos e 81 códigos:** `llm-engine/src/transport.rs` (22), `models.rs` (14), `ollama/client.rs` (5), `ollama/mod.rs` (3), `cli/prepare_ollama.rs` (3), `cli/send_ollama.rs` (3); `studio/src/llm.rs` (5), `main.rs` (14), `facts.rs` (2), `store.rs` (2). É o que a seção M do relatório 09 dizia que sai, mais o Portão 3 (`facts.rs`) e as rotas do `main.rs`.
- **Entraram 3 textos em português e 1 código:**
  - `crates/librarian-studio/src/facts.rs:49`: "Fato de mudança: nenhum é aprovado até o passo 8 (o Portão 3 saiu com a Régua); a decisão não foi registrada";
  - `crates/librarian-studio/src/main.rs:206`: "O léxico só monta o pedido (manual): o envio a um modelo saiu do Librarian; nada foi enviado";
  - `crates/librarian-studio/src/store.rs:1078`: "Pergunta em prosa: a resposta em prosa saiu do Librarian, só claims são conferidos; nada foi enviado";
  - o código `claim_id` em `crates/librarian-studio/src/lacuna.rs:23` (nome de campo lido, não mensagem).

### 1.3 Onde as linhas andaram [verificado]

`git diff --stat 22f81bf HEAD` sobre `crates/librarian-ingest`, `crates/librarian-evidence`, `crates/librarian-graph-engine`, `crates/librarian-core`, `llm-engine/src/claims.rs`, `llm-engine/src/claims/` e, no studio, `claims.rs`, `http.rs`, `lexicon.rs`, `instrument.rs`, `execution.rs`, `questions.rs`: **vazio**. Nesses arquivos, as linhas do relatório 09 valem como estão. Mudaram só `studio/src/main.rs`, `store.rs`, `facts.rs`, `ladder.rs`, `lacuna.rs` (novo) e `llm-engine/src/lib.rs`, `bin/claims.rs`. As linhas de hoje, nas seções K e L do relatório 09:

| Relatório 09 | Hoje | Texto (início) |
|---|---|---|
| `facts.rs:55` | `facts.rs:53` | "Portão 1: FACT sem location" |
| `facts.rs:98` | `facts.rs:96` | "Revogado em {}: {}" |
| `facts.rs:139`, `:145` | **saíram** (passo 1, com o `change_fact`); no lugar, `facts.rs:49` (a recusa do fato de mudança) | |
| `facts.rs:197` | `facts.rs:161` | "Só FACT, ou HYPOTHESIS com mudança, vira fato…" |
| `facts.rs:202`, `:204`, `:206`, `:210`, `:213`, `:215`, `:217`, `:221` | `facts.rs:166`, `:168`, `:170`, `:174`, `:177`, `:179`, `:181`, `:185` | os Portões 2 e 1 |
| `facts.rs:232`, `:234`, `:243`, `:244`, `:250` | `facts.rs:196`, `:198`, `:207`, `:208`, `:214` | "Envio sem conferência de claims"… |
| `main.rs:141`, `:206`, `:275`, `:285`, `:299` | `main.rs:135`, `:190`, `:219`, `:229`, `:243` | "depth precisa…"; "decision deve…"; "Rota desconhecida"; os dois caches |
| `main.rs:326` | **saiu** (rota do envio) | "Informe key, run, turn e profile" |
| `store.rs:271`, `:278`, `:285`, `:329`, `:332` | `store.rs:258`, `:265`, `:272`, `:316`, `:319` | "Projeto desconhecido"… |
| `store.rs:365` | `store.rs:352` | o `verified` em texto |
| `store.rs:522`, `:528`, `:534`, `:542`, `:572`, `:576`, `:581` | `store.rs:509`, `:515`, `:521`, `:529`, `:559`, `:563`, `:568` | seleção e junção |
| `store.rs:665`, `:717`, `:745`, `:810`, `:843` | `store.rs:652`, `:699`, `:727`, `:792`, `:825` | |
| `store.rs:926` | `store.rs:909` | "claims recusado no teste" (só de teste) |
| `store.rs:969`, `:1034`, `:1039`, `:1043`, `:1054`, `:1068`, `:1087` | `store.rs:952`, `:1019`, `:1024`, `:1028`, `:1039`, `:1053`, `:1072` | |
| `store.rs:1079-1081` (prefixo "H3: ") | `store.rs:1065` | |
| `store.rs:1228`, `:1234`, `:1421`, `:1548`, `:1564`, `:1638` | `store.rs:1206`, `:1212`, `:1362`, `:1485`, `:1495`, `:1569` | |
| `store.rs:1660`, `:1661`, `:1663`, `:1736`, `:1757` | `store.rs:1591`, `:1592`, `:1594` e `:1596`, `:1702`, `:1723` | |
| `store.rs:481` (`/api/path-questions`) | `store.rs:468` | sem rota desde o passo 1 (RD-81) |

### 1.4 O que o relatório 09 não listava [verificado]

| Onde | Texto | O que é |
|---|---|---|
| `crates/librarian-studio/src/store.rs:1182` | "Pedido de léxico desconhecido: {id}" | erro de rota (léxico, congelado) |
| `crates/librarian-studio/src/store.rs:1305`, `:1306` | "Ponto desconhecido: {id}"; "Ponto sem trecho" | erro de rota (`target_of`) |
| `crates/librarian-studio/src/store.rs:1547` | "Medição sem execução identificada: sugestão não registrada" | só lê registro antigo com medida (RD-88) |
| `crates/librarian-studio/src/store.rs:1652` | "Idioma do projeto desconhecido: {other}" | erro do `language_of`; o `language` fica até o passo 5 (RD-82), a frase do erro não é instrução |
| `crates/librarian-studio/src/store.rs:286`, `:1505` | `"projeto"` | nome padrão da chave de um projeto novo (sai para fora como parte da chave) |
| `crates/librarian-studio/src/main.rs:259`, `:265` | " Propostas anteriores recusadas pelo portão…"; " Uma resposta anterior foi recusada…" | `#[cfg(test)]` (`main.rs:257`, `:263`): só testes, refazem o sufixo de perguntas antigas da Escada. O método do relatório 09 não corta `#[cfg(test)]` sem `mod` |
| `crates/librarian-graph-engine/src/graph_engine/metrics.rs:14`, `:35` | `BIBLIOTECARIO_METRICS` | nome em português de uma variável de ambiente e do rótulo no stderr |
| `crates/librarian-core/src/lib.rs:274` | `BibliotecarioFact` | apelido de tipo em português, sem uso (relatório 02, `02-core-graph-engine.md:66`) |

### 1.5 O que sobra, por destino

Contagem de literais de texto por arquivo [verificado, pelo script]; o destino de cada grupo é proposta [leitura], com a regra na seção 2.

| Arquivos | Textos | Destino proposto |
|---|---|---|
| `ingest/src/extractors/mod.rs` | 165 | **não muda** (manifesto da edition, R2); já em inglês |
| instruções do claims (`llm-engine/src/claims.rs` em parte, `claims/english.rs`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8`) e as 4 padrão (`graph_engine.rs:245-248`) | cerca de 40 | **não muda** (RD-82) |
| `ingest/src/evidence.rs` | 84 | traduz (erros de registro; `EVIDENCE_RECORD_INVALID`, `SELECTION_RECORD_INVALID`) |
| `ingest/src/prepare.rs` | 51 | os erros traduzem; **as frases das fichas e os limites ficam** (gravados; decisão 1) |
| `studio/src/store.rs`, `main.rs`, `http.rs`, `facts.rs`, `claims.rs` | 48 + 18 + 12 + 21 + 10 | traduz (erros e recusas para o catálogo); o `AUTHORSHIP` (`facts.rs:21`) e o `claims.rs:11` ficam (gravados; decisão 1) |
| `graph-engine` (`graph_engine.rs`, `capture.rs`, `filesystem.rs`, `bundle.rs`, `nature.rs`, `metrics.rs`) | 37 + 13 + 13 + 5 + 4 + 2 | os erros traduzem (RD-64); os textos de escopo gravados ficam (decisão 1) |
| `studio/src/questions.rs`, `execution.rs`, `instrument.rs`, `ladder.rs` | 37 + 32 + 19 + 11 | traduz no lugar, sem identificador (sem rota, RD-81; decisão 9) |
| `studio/src/lexicon.rs` | 35 | a conferência (`:125-197`) traduz; as instruções do pedido manual ficam (a mesma razão da RD-82) |
| `evidence/src/check.rs`, `lacuna.rs`, `selection.rs`, `suggestion.rs` | 31 + 7 + 1 + 2 | traduz (recusas e erros) |
| `ingest/src/inventory.rs`, `envelope.rs` | 28 + 23 | os erros e as notas não gravadas traduzem; os códigos gravados na sugestão ficam (decisão 1) |
| `ingest/src/lib.rs`, `cli.rs`, `search.rs`, `graph.rs`, `graph/v2.rs`, `owner.rs`, `uses.rs` | 22 + 11 + 10 + 5 + 4 + 2 + 1 | já em inglês; viram entradas do catálogo |

---

## 2. O que fica fora da tradução, e por quê

### 2.1 O que a RD-82 já tirou [verificado]

O texto de instruções da pergunta e o `language` (`llm-engine/src/claims.rs:213-275`, `claims/english.rs:6-33`, `edits.rs:9`, `location.rs:27`, `patch.rs:7`, `text.rs:8`; `graph_engine.rs:245-248`; `store.rs:1648-1655`, `language_of`).

### 2.2 O manifesto da edition (R2) [verificado]

Os textos de escopo dos perfis V1 a V9 (`ingest/src/extractors/mod.rs:127-465`) são gravados no `manifest.json` de cada edition (campo `limits`; conferido no manifesto do run `renderer-9b78f3a9/20261118-020654`, só lido). Uma edition só abre se `manifest.limits == r.limits()` (`crates/librarian-ingest/src/lib.rs:432-433`). **Mudar um caractere desses textos fecha todas as editions gravadas**, inclusive as duas da `.studio`, e o portão reprova ("edition antiga alterada ou não verificada", `tools/precisao/portao.js:343`). Eles já estão em inglês. Proposta: **não mudam**; o que dizem vira lacuna ou selo no passo 5 (spec-05, B), como entradas do catálogo nomeadas agora.

### 2.3 Os textos e códigos gravados (decisão 1, R1) [verificado]

A RD-82 deixou as instruções para o passo 5 porque estão fixadas byte a byte em fixtures congeladas, no hash fixado do `evidence-v1` e nas 14 perguntas da `.studio`. **Os outros textos que entram nos mesmos registros estão na mesma situação:**

| O quê | Onde nasce | Em fixtures (arquivos) | Na `.studio` (arquivos) |
|---|---|---|---|
| "Fichas descrevem onde…" e os outros limites do bundle | `ingest/src/prepare.rs:350-407` | 20 | 88 |
| "Declarações do dossiê inteiro…" (`unknowns_scope`) | `graph-engine/src/graph_engine.rs:509` | 9 | 14 |
| "Esta fonte descreve código…" (`execution_scope`) | `graph_engine.rs:563` | 8 | 14 |
| a frase de cada ficha ("declarado em") e a autoria ("registro estrutural da edition") | `prepare.rs:203`, `:214`, `:219`, `:260-261` | 10 e 8 | 28 e 28 |
| "Contexto do dono…" | `prepare.rs:359` | 5 | 0 |
| "Conferência mecânica: …" (escopo do contexto de claims) | `studio/src/claims.rs:11` | 0 | 28 |
| a autoria do fato, "revisão humana no Librarian Studio" | `studio/src/facts.rs:21` (gravada em `facts.rs:56`) | 0 | 22 |
| os códigos do envelope na sugestão (`max_items`, `homonym_call`, `field_without_writer`, `origin_left_out`) | `ingest/src/envelope.rs:201-303`, `:455-468` | 2 (`max_items`) | 2, 2, 1, 1 |
| o código da busca `no_lexical_evidence` | `ingest/src/search.rs:289` | 1 (`tests/fixtures/v1/search-abstain.json`) | 0 |

Contagem por `git grep -l -F` nos testes e `grep -rl -F` na `.studio` (só leitura). No todo, os textos em português do prepare, do bundle e do claims estão em **28 arquivos de fixture** (`graph-engine/tests/fixtures/legacy-v0.1` 4; `ingest/tests` 4; `ingest/tests/evidence-fixtures` 7; `ingest/tests/fixtures/v1/prepare-camera*` 3; `llm-engine/tests/fixtures` 2; `studio/tests/evidence-v1` 8). O README das `legacy-v0.1` diz "Não regenere estes arquivos para fazer um teste passar" (`legacy-v0.1/README.md`), e o `store.rs:7456` fixa os bytes do `evidence-v1` ("these bytes, pinned here").

**Não estão gravados** [verificado: 0 arquivos em fixtures e na `.studio`]: as notas do envelope ("Papel de", "Os papéis abaixo", "Não resolvido:" só em 1 teste `.rs`), os textos do inventário ("Operações:"), o `LIMITS` dos fatos (`facts.rs:22`, só na resposta do `/api/facts`, `facts.rs:115`), os códigos `no_candidate_in_project`, `above_candidate_limit`, `node_limit`, `graph_edge`, os `type_rule` em português, `lacuna_name`, `server_lacuna` e `ladder::resolve`. Estes podem mudar agora sem regravar nada.

*O que o método não pega:* a busca por frase acha só os pedaços que escolhi; um texto gravado que não está na lista acima aparece na Parada 2 como teste de bytes que quebra. Proposta de regra para a Parada 2: **se um teste de bytes fixados quebra com a tradução de um texto, o texto é gravado; volta e entra na lista desta seção**, com o arquivo.

---

## 3. A lista proposta

**Regras:** identificador `UPPER_SNAKE` em inglês; frase curta e fixa em inglês, sem dado dentro; o dado vai em `details`. "Emitido desde" diz quando a entrada passa a sair; antes disso, só existe no catálogo e no schema (o v0 fecha neste passo, então tudo o que os passos 3 a 7 vão emitir precisa estar aqui; specs 03 a 08 conferidas por `grep` dos identificadores em crase) [verificado].
Os **13 selos** ficam fora do catálogo, como lista própria (RD-54: "os selos são outra coisa"), já fechada no schema (`$defs.Seal`).

### 3.1 `gap` (21)

| Id | Frase | `details` | Hoje | Emitido desde |
|---|---|---|---|---|
| `NO_CANDIDATE_IN_PROJECT` | No declaration of the project matches the call. | — | `ingest/src/graph/v2.rs:433` | passo 2 (`/api/calls`, decisão 5) |
| `ABOVE_CANDIDATE_LIMIT` | The written name matches more declarations than the limit; none was linked. | `count`, `limit` | `graph/v2.rs:432`; `graph/uses.rs:210`; `owner.rs:298`; `envelope.rs:269`, `:277` | passo 2 (`/api/calls`) |
| `SAME_NAME_CANDIDATES` | Several declarations of the project match the written name; the code does not decide which. | `candidates` | `graph/v2.rs:423`, `:428` (`homonym` com `graph_edge`) | passo 6 (o motivo da tracejada) |
| `DISPATCH_BODIES` | Several bodies of the project may run; the object's class decides which. | `candidates`, `abstract_method` | `graph/v2.rs:425-427` | passo 6 |
| `SINGLE_SAME_NAME_CANDIDATE` | Only one declaration matches the written name; nothing else confirms it. | — | o `unique` (`ingest/src/resolve.rs:226-227`) | passo 4 |
| `RECEIVER_TYPE_NOT_WRITTEN` | The receiver's type is not written in the code; it is not inferred. | — | — (RD-76; decisão 7) | passo 4b |
| `FILE_NOT_READ` | A file could not be read; its declarations are missing. | `path`, `code`, `message` | `prepare.rs:120`, `:401` | passo 5 |
| `FILE_TYPE_NOT_EXTRACTED` | Files of this type are not extracted. | `path` | — (spec-05, A.3, terceiro item; nome novo) | passo 5 |
| `FIELD_WRITE_NOT_DISTINGUISHED` | The Python reader does not tell a field write from a read. | `field` | `envelope.rs:207` (Python) | passo 5 |
| `FIELD_WRITER_NOT_FOUND` | No write of this field was found in the project. | `field` | `envelope.rs:207`, `:542` (Rust) | passo 5 |
| `FIELD_WRITE_RECEIVER_UNKNOWN` | The field is also written through receivers of unknown type. | `field`, `places`, `examples` | `envelope.rs:201`, `:541`; `prepare.rs:365` | passo 5 |
| `TYPE_REFERENCE_AMBIGUOUS` | The written type name matches several declarations. | `candidates` | `envelope.rs:303`, `:540` | passo 5 |
| `DYNAMIC_ACCESS` | The name is used dynamically (getattr, a string); it is not followed. | — | `extractors/mod.rs:436` | passo 5 |
| `MACRO_NOT_EXPANDED` | Macro contents are not expanded; calls inside them are not seen. | — | `extractors/mod.rs:431`, `:436` | passo 5 |
| `CFG_NOT_EVALUATED` | cfg conditions are not evaluated. | — | `extractors/mod.rs:431` | passo 5 |
| `DECORATOR_NOT_EVALUATED` | Decorators are not evaluated. | — | `extractors/mod.rs:432` | passo 5 |
| `LIST_NOT_RECOGNIZED` | A list not built by a literal is not recognized as a list. | — | `extractors/mod.rs:444` | passo 5 |
| `BEHAVIOR_NOT_EXTRACTED` | Conditions, alternative paths and invariants are not extracted. | — | `envelope.rs:476` | passo 5 |
| `DASHED_NOT_FOLLOWED` | The traversal stopped at a dashed link without a person's review. | — | nenhum (`graph/v2.rs:564-567`, `graph/uses.rs:337-349` param sem declarar) | passo 7 |
| `NO_LEXICAL_EVIDENCE` | The search found no lexical evidence for the question. | — | `search.rs:289` (busca congelada) | quando a saída da busca mudar (decisão 1) |
| `FEWER_HITS_THAN_REQUESTED` | The search returned fewer candidates than requested. | `found`, `requested` | `prepare.rs:174` (busca congelada) | idem |

**Sai da lista da RD-54:** `OUT_OF_PROJECT_DISCARDED` (RD-62: vira a linha cheia para fora; o porquê vai no `basis`, seção 5.2).

### 3.2 `cut` (8)

| Id | Frase | `details` | Hoje | Emitido desde |
|---|---|---|---|---|
| `NODE_LIMIT` | The node limit was reached; the traversal stopped here. | `max_nodes` (e `continue_from`) | `graph/v2.rs:549`; `truncated` em `graph/v2.rs:148`, `:289`, `graph/uses.rs:118` | passo 2 (`/api/calls`) |
| `DEPTH_LIMIT` | The depth limit was reached; the traversal stopped here. | `depth` (e `continue_from`) | nenhum (MAP-O120) | passo 7 |
| `RELATION_KIND_NOT_COMPUTED` | This kind of relation is not computed by this version. | `relation_kind` | — (RD-74) | passo 7 (em toda entrega) |
| `BYTE_BUDGET_LIMIT` | Left out: the byte budget was reached. | `role` | `envelope.rs:455-462` (`budget`), `:468` (`origin_left_out`) | passo 5 (decisão 1) |
| `ITEM_LIMIT` | Left out: the item limit was reached. | `max_items` | `envelope.rs:455-462` (`max_items`) | passo 5 |
| `TEST_CODE_LEFT_OUT` | Test code was left out. | — | `envelope.rs:455-462` (`test`); `search.rs:292` | passo 5 |
| `OWNER_CONTEXT_LIMIT` | The owner context was cut at its limit. | `limit` | `prepare.rs:377` | passo 5 |
| `EXCERPT_BYTE_LIMIT` | An excerpt was cut at its byte limit. | `limit_bytes` | `extractors/mod.rs:457` | passo 5 |

O relatório 09 tinha `TEST_LEFT_OUT` (envelope) e `TESTS_EXCLUDED` (busca) para a mesma coisa; proponho um só, `TEST_CODE_LEFT_OUT` [leitura].

### 3.3 `refusal` (66)

**A conferência de claims (41)**, só passados a `UPPER_SNAKE`, menos os 4 de permissão, que viram `PERMISSION_NOT_GRANTED` com `details.permission` (`inference`, `hypothesis`, `edits`, `patch`). Onde nascem: `llm-engine/src/claims.rs:344-432`, `claims/location.rs:89-140`, `claims/edits.rs:44-121`, `claims/patch.rs:21-69`, `claims/text.rs:20-53` (linhas do relatório 09, seção J; arquivos sem mudança desde `22f81bf`) [verificado]. Emitidos desde o passo 2 (o `code` do resultado da conferência).

| Id | Frase |
|---|---|
| `INVALID_RESPONSE_SCHEMA` | The answer is not in the requested format. |
| `INVALID_VERSION_OR_EMPTY_CLAIMS` | The answer has the wrong version or no claims. |
| `INVALID_OR_DUPLICATE_CLAIM` | A claim has no id or no text, or is repeated. |
| `PERMISSION_NOT_GRANTED` | The claim uses a permission the request did not grant. |
| `MISSING_PREMISES` | An inference without premises. |
| `MISSING_VERIFICATION_PLAN` | A hypothesis without a verification plan. |
| `UNEXPECTED_PREMISES` | Premises in a claim that is not an inference. |
| `UNEXPECTED_VERIFICATION_PLAN` | A verification plan in a claim that is not a hypothesis. |
| `MISSING_CITATION` | A claim without citations. |
| `UNKNOWN_EVIDENCE` | A citation names evidence that was not delivered. |
| `WRONG_PATH` | A citation names the wrong file. |
| `CITATION_OUT_OF_RANGE` | A citation is outside the delivered lines. |
| `QUOTE_MISMATCH` | The quoted text is not the code at those lines. |
| `MISSING_LOCATION` | A fact without a location. |
| `LOCATION_REQUIRES_FACT` | A location in a claim that is not a fact. |
| `LOCATION_UNKNOWN_EVIDENCE` | The location names evidence that was not delivered. |
| `LOCATION_WRONG_PATH` | The location names the wrong file. |
| `LOCATION_UNKNOWN_SYMBOL` | The location names a symbol that is not there. |
| `LOCATION_OPERATION_OUT_OF_RANGE` | The operation lines are outside the symbol. |
| `LOCATION_OPERATION_INCLUDES_DECLARATION` | The operation lines include the declaration line. |
| `LOCATION_OPERATION_IS_WHOLE_BODY` | The operation lines are the whole body. |
| `LOCATION_DECLARATION_NOT_CITED` | The declaration line is not cited. |
| `LOCATION_OPERATION_NOT_CITED` | The operation lines are not cited. |
| `EDITS_MALFORMED` | An edit does not have the requested shape. |
| `EDITS_OUTSIDE_EVIDENCE` | An edit is outside the delivered lines. |
| `EDITS_UNKNOWN_PATH` | An edit names a file that was not delivered. |
| `EDITS_REQUIRE_HYPOTHESIS` | Edits outside a hypothesis. |
| `EDITS_CHANGE_UNCITED_LINES` | An edit replaces lines the claim did not cite. |
| `EDITS_NO_CHANGE` | An edit changes nothing. |
| `EDITS_REWRITE_NOT_WHOLE_DECLARATION` | An edit rewrites only part of the declaration. |
| `EDITS_UNBALANCED` | An edit does not keep the delimiters it removes balanced. |
| `EDITS_OVERLAP` | Edits overlap. |
| `PATCH_REQUIRES_HYPOTHESIS` | A patch outside a hypothesis. |
| `PATCH_MALFORMED` | The patch is not a readable diff. |
| `PATCH_OUTSIDE_EVIDENCE` | The patch is outside the delivered lines. |
| `PATCH_UNKNOWN_PATH` | The patch names a file that was not delivered. |
| `PATCH_DOES_NOT_APPLY` | The patch does not apply to the code. |
| `PATCH_CHANGES_UNCITED_LINES` | The patch removes lines the claim did not cite. |
| `TEXT_CITES_UNCITED_LINE` | The text names a line the claim did not cite. |
| `TEXT_QUOTES_UNCITED_CODE` | The text quotes code outside the cited lines. |
| `TEXT_LINE_LACKS_NAMED_CODE` | A line the text names does not have the code it names. |

`EDITS_UNBALANCED` e `TEXT_LINE_LACKS_NAMED_CODE` não têm texto na página hoje (MAP-O91; conferido: a tabela `ISSUES` de `crates/librarian-studio/web/index.html:5445-5572` tem 42 dos 44 códigos) [verificado]. A frase do `EDITS_UNBALANCED` vem do que o código confere: "A replacement keeps the delimiters it removes; an insertion brings balanced ones" (`claims/edits.rs:112-115`) [verificado].

**A conferência do pacote e da pergunta (10)** (o H1 a H3 vira o `details.level`, decisão 11):

| Id | Frase | `details` | Hoje |
|---|---|---|---|
| `QUERY_MISMATCH` | The query is not the one bound to the package. | `level`, `part` | `evidence/src/check.rs:125`; `studio/src/claims.rs:236`; `facts.rs:170`, `:179` |
| `PACKAGE_MISSING` | The question has no evidence package. | `code` (um dos 9 de `package.rs`) | `check.rs:79`; `store.rs:652`, `:952` |
| `PACKAGE_CHECK_FAILED` | The evidence package does not check; nothing was sent. | `level`, `check` | `check.rs:71` e as 25 chamadas de `refuse` (`check.rs:81-253`); `check.rs:176` ("H2: " + erro); `store.rs:1065` ("H3: " + erro) |
| `PACKAGE_RECORD_MISMATCH` | A prepared record differs from the package. | `part` | `check.rs:125` (fora o query); `prepare.rs:596`, `:603`, `:635`, `:643` |
| `PREPARED_QUERY_MISSING` | The question has no prepared query; nothing was sent. | — | `store.rs:1053` |
| `CRITERIA_MISMATCH` | The prior criteria differ from the recorded ones; nothing was sent. | — | `store.rs:1072` |
| `PROSE_QUESTION_NOT_CHECKED` | The question was asked in prose; only claims are checked. | — | `store.rs:1078` (novo, passo 1) |
| `SELECTION_REFUSED` | The selection was refused; no question was created. | `check` | `store.rs:509`, `:521`, `:559` |
| `GAP_COMPLEMENT_INVALID` | What a gap round added is not what the question holds. | `check` | `evidence/src/lacuna.rs:108`, `:112`, `:118`, `:122` |
| `GAP_COMPLEMENT_NOT_REQUESTED` | A declaration was added that no gap asked for. | `id`, `gap` | `evidence/src/lacuna.rs:137` |

**A aprovação de fato (as conferências que eram "Portão 1" e "Portão 2"; RD-39) e o visto (14):**

| Id | Frase | `details` | Hoje |
|---|---|---|---|
| `FACT_ALREADY_PROMOTED` | The claim was already promoted. | `claim_id`, `fact_id` | `facts.rs:41` |
| `REVIEW_NOTE_MISSING` | The approval needs a note saying why the claim is true. | — | `facts.rs:44` |
| `CHANGE_FACT_NOT_ACCEPTED` | No change fact is approved until step 8. | — | `facts.rs:49` (novo, passo 1; RD-43) |
| `FACT_WITHOUT_LOCATION` | A fact needs a location to be approved. | — | `facts.rs:53` ("Portão 1") |
| `KIND_NOT_PROMOTABLE` | Only a fact can be approved. | `kind` | `facts.rs:161` |
| `SEND_LINK_MISMATCH` | The send is not bound to the checked question. | `check` | `facts.rs:166`, `:168`, `:174`, `:177` ("Portão 2") |
| `MECHANICAL_CHECK_FAILED` | The answer does not pass the mechanical check. | `check` | `facts.rs:181`, `:185` ("Portão 1"); `store.rs:825` não (é `error`, abaixo) |
| `CLAIMS_CHECK_MISSING` | The send has no claims check. | — | `facts.rs:196` |
| `RESPONSE_MISMATCH` | The preserved answer differs from the checked one. | — | `facts.rs:198` |
| `RESPONSE_UNREADABLE` | The answer is not readable claims JSON. | — | `facts.rs:207` |
| `CLAIM_NOT_FOUND` | No claim with this id in the answer. | `claim_id` | `facts.rs:208` |
| `RESPONSE_NOT_PRESERVED` | The send's answer was not preserved. | — | `facts.rs:214` |
| `REVIEWER_MISSING` | The review does not say who reviewed. | — | nenhum (`main.rs:185-195`, `/api/review`; MAP-O94) |
| `REVIEW_BY_AGENT` | A review is a person's; an agent cannot give it. | — | nenhum (RD-52) |

O `facts.rs:161` diz hoje "Só FACT, ou HYPOTHESIS com mudança, vira fato", mas desde o passo 1 a HYPOTHESIS é recusada antes, em `facts.rs:46-51` [verificado]; a frase nova diz só o que vale. É tradução que corrige o texto, não o comportamento.

**A conferência do léxico (1)**, congelada: `LEXICON_PROPOSAL_REFUSED`, "The lexicon proposal was refused.", `details.check` e `details.word`; hoje `studio/src/lexicon.rs:125-197` (11 frases).

### 3.4 `adjustment` (4)

Hoje `llm-engine/src/claims/resolve.rs:48`, `:52`, `:61`, `:63` [verificado, arquivo sem mudança]. O registro dos ajustes no resultado do portão é do passo 5 (spec-05, C.3); aqui, só o nome.

| Id | Frase |
|---|---|
| `CITATION_RANGE_FROM_QUOTE` | The citation lines were set from the only place the quote is found. |
| `OPERATION_RANGE_FROM_QUOTE` | The operation lines were set from the only place the quote is found. |
| `DECLARATION_CITATION_ADDED` | The citation of the declaration line was added. |
| `OPERATION_CITATION_ADDED` | The citation of the operation lines was added. |

### 3.5 `error` (33)

| Id | Frase | `details` | Hoje |
|---|---|---|---|
| `INVALID_REQUEST` | The request is malformed. | `field` ou `check`, e o limite quando houver | `studio/src/http.rs:28`, `:62`, `:65`, `:68`, `:86`, `:90`; `main.rs:107`, `:109`, `:135`, `:190`, `:206`; `store.rs:319`, `:468`, `:515`, `:529`, `:563`, `:568`, `:792`, `:1019`, `:1024`, `:1028`, `:1206`, `:1212`, `:1495`, `:1569`, `:1652`; `graph/v2.rs:188`, `:452`; `graph/uses.rs:312`; `graph.rs:168`; `envelope.rs:174`; `prepare.rs:126-599` (14) e `:626`; `search.rs:206`; `ingest/src/lib.rs:184-262`, `:400`, `:405`; `cli.rs:30`, `:100-110` |
| `NOT_FOUND` | Nothing with this name was found. | `what`, `id` | `store.rs:77`, `:258`, `:265`, `:272`, `:727`, `:1182`, `:1305` |
| `UNKNOWN_ROUTE` | No such route. | `method`, `path` | `main.rs:219` |
| `HOST_NOT_ALLOWED` | The request host is not this studio. | — | `main.rs:92` |
| `ORIGIN_NOT_ALLOWED` | The request origin is not this studio. | — | `main.rs:96` |
| `INTERNAL_ERROR` | Internal error. | `cause` | `main.rs:229`, `:243`; `search.rs:303`; `store.rs:1306`; e todo erro que não vier do catálogo (seção 4) |
| `GRAPH_MISMATCH` | The graph does not match the verified snapshots. | — | `graph.rs:236`; `graph/v2.rs:120` |
| `EDITION_PROFILE_UNKNOWN` | The edition's extractor profile is not known. | `profile` | `lib.rs:341` |
| `EDITION_INTEGRITY_FAILED` | The edition does not verify. | `check` | `lib.rs:434-514` (11) |
| `EVIDENCE_RECORD_INVALID` | An evidence record is invalid. | `check`, `what` | `ingest/src/evidence.rs` (seção H do relatório 09; 24 lugares, mais os `what` de `:3191-3274`) |
| `SELECTION_RECORD_INVALID` | A selection record is invalid. | `check` | `evidence.rs:2631-3034` (em português) |
| `DOSSIER_INVALID` | The dossier is invalid. | `check` | `graph_engine.rs:107-654` (19); `nature.rs:23`, `:38`, `:42` |
| `SOURCE_CHANGED` | A source differs from the recorded edition. | `check`, `path` | `graph_engine/filesystem.rs:103-143` |
| `CAPTURE_CHECK_FAILED` | The recorded capture does not check. | `check` | `graph_engine/capture.rs:50-179`; `filesystem.rs:18-87`; `graph_engine.rs:434-464` (RD-64, congelada; nome novo) |
| `CLAIMS_CONTEXT_INVALID` | The claims context is invalid. | `check` | `llm-engine/src/claims.rs:156`, `:168`, `:175`, `:187`; `claims/location.rs:40`, `:53`; `studio/src/claims.rs:21-171` (8) |
| `LEXICON_INVALID` | The lexicon is invalid. | `check`, `term` | `search.rs:133`, `:139` |
| `INVENTORY_RULES_INVALID` | The inventory rules are invalid. | `check`, `rule` | `inventory.rs:350`, `:353`, `:361`; `store.rs:699` |
| `RULES_VERSION_MISMATCH` | The record's rules are not this version's. | `rules` | `evidence/src/selection.rs:40` |
| `SUGGESTION_OTHER_EDITION` | The suggestion belongs to another edition. | `suggestion` | `evidence/src/suggestion.rs:103` |
| `PROJECT_ROOT_IMMUTABLE` | A project's folder does not change; open the other folder as another project. | — | `store.rs:316` |
| `WRITE_FAILED` | The record could not be written. | `what` | `store.rs:1039`, `:1485`, `:1723` |
| `WRITE_CONFLICT` | A record already exists with other bytes; nothing was overwritten. | `path` | `store.rs:1702` |
| `RECORD_UNREADABLE` | A stored record cannot be read. | `what` | `store.rs:1547`, `:1591`, `:1592`, `:1594`, `:1596` |
| `NOTHING_TO_CONTINUE` | No answer of that question passes the mechanical check with a location. | `from` | `store.rs:825` |
| os 9 de `evidence/src/package.rs` | `SERVER_ADDITIONS_UNREADABLE`, `ARTIFACT_UNREADABLE`, `SNAPSHOT_UNAVAILABLE`, `CLAIMS_CONTEXT_UNREADABLE`, `COMPOSITION_FAILED`, `FACTS_UNREADABLE` (hoje `acervo_unreadable`), `PROVENANCE_FAILED`, `EDITION_UNREADABLE`, `SERIALIZATION_FAILED` | — | `package.rs:144-258` |

O `store.rs:825` era "error / gap" no relatório 09; como sai pela resposta de erro de uma rota (`/api/continue`), proponho `error` [leitura]. O `store.rs:792` ("Só perguntas em claims continuam em cadeia") é `INVALID_REQUEST`.

### 3.6 O que não recebe identificador

- **Saídas de início do processo** (`main.rs:51`, `:53`, `:62`, `:71`, `:74`) e **o relatório da CLI** (`cli.rs:33-74`): passam ao inglês, como texto fixo de log (RD-20: "logs"), fora do catálogo.
- **Código sem rota** (RD-81: `questions.rs`, `execution.rs`, `instrument.rs`, `ladder.rs`): traduzido no lugar, sem identificador (decisão 9).
- **Só de teste:** `store.rs:909`; `main.rs:259`, `:265`.
- **Dado:** os rótulos `impl {} for {}`, os tipos de conteúdo e as frases de status HTTP (`http.rs:41`, `:47`, `:100-108`); o reconhecimento de "linha"/"line" na resposta do modelo (`claims/text.rs:189`, lê texto do modelo nas duas línguas).

---

## 4. A forma do catálogo no código e o teste

### 4.1 Onde mora [leitura, decisão 8]

Em `crates/librarian-core/src/catalog.rs`. É o único crate que todos alcançam sem ciclo: o `ingest` e o `graph-engine` já dependem dele; o `evidence` o alcança pelo `ingest`; o `llm-engine` (a conferência de claims) e o `studio` não dependem dele e ganhariam a dependência por caminho (`path = "../librarian-core"`) [verificado: os `Cargo.toml`]. O `core` hoje só depende do `serde`; o catálogo precisa do `serde_json` (os `details`), que já está no `Cargo.lock`. **Nada é baixado**, mas o `Cargo.lock` muda (dependências novas entre crates do próprio workspace), e o `cargo test --locked` recusa um lock desatualizado: o lock é atualizado uma vez, sem rede (risco R4).

### 4.2 A forma (proposta)

```rust
// crates/librarian-core/src/catalog.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind { Gap, Cut, Refusal, Error, Adjustment }

/// Every identifier of contract v0, closed: a new one is a new contract version (RD-54).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Id { NoCandidateInProject, AboveCandidateLimit, /* … os 132 … */ }

impl Id {
    pub const ALL: &'static [Id] = &[/* … */];
    pub fn kind(self) -> Kind { /* match */ }
    pub fn message(self) -> &'static str { /* match: a frase fixa */ }
    pub fn as_str(self) -> &'static str { /* "NO_CANDIDATE_IN_PROJECT" */ }
}

/// An entry as it goes out: id, kind, fixed message, structured details.
#[derive(Debug, Clone, Serialize)]
pub struct Notice {
    pub id: Id,
    pub kind: Kind,
    pub message: &'static str,
    #[serde(skip_serializing_if = "serde_json::Map::is_empty")]
    pub details: serde_json::Map<String, serde_json::Value>,
}
impl std::error::Error for Notice {}   // Display: "NO_CANDIDATE_IN_PROJECT: No declaration …"
```

Junto, no mesmo arquivo: `Seal` (os 13), `Basis` (seção 5.2) e `CallKind` (`calls`, `instantiates`, `decorates`), cada um com `ALL` e `as_str`.

- **Como o erro sai pela rota:** hoje a rota devolve `Response::error(400, e.to_string())` (`crates/librarian-studio/src/main.rs:101`; `http.rs:43-44`) [verificado]. Os erros continuam `Box<dyn Error>`; na saída, `main.rs` procura um `Notice` (`downcast_ref`) e devolve a entrada; o que não vier do catálogo (um erro de `std::io` ou do `serde_json`) sai como `INTERNAL_ERROR`, com o texto da biblioteca em `details.cause` (decisão 2). O status HTTP de cada rota fica o de hoje.
- **Mensagem montada:** nenhuma. O que hoje vai dentro da frase (o caminho, a contagem, o nome) passa a `details`.
- **O que lê a frase para decidir** passa a ler o `Id` e o `details`: hoje `store.rs:656` (`starts_with("H2:")`, risco R3) e os testes que comparam começo de frase.

### 4.3 Os testes (proposta)

Em `crates/librarian-core/tests/catalog.rs`, lendo `docs/plano/contrato/delivery-v0.schema.json` (pelo `CARGO_MANIFEST_DIR`, `../../docs/…`):

1. **Catálogo do código = catálogo do schema:** os `Id` de tipo `gap` e `cut` são, sem faltar nem sobrar, o `enum` de `$defs.CatalogId`;
2. `Seal::ALL` = `$defs.Seal.enum` (13); `Basis::ALL` = `$defs.Basis.enum` (5); `CallKind::ALL` = `$defs.CallKind.enum` (3);
3. todo `Id` tem frase não vazia, em uma linha, sem `{` (nada montado);
4. o `RELATION_KIND_NOT_COMPUTED` é `cut` (o schema o exige, `delivery-v0.schema.json`, o `if`/`then` do `Notice`).

E, no `ingest`, **o `call_kind` produzido:** o `Answer::relation` (`crates/librarian-ingest/src/graph/v2.rs:393-402`) passa a devolver `CallKind` (hoje devolve os textos `"decorates"`, `"instantiates"`, `"calls"`, `:395`, `:398`, `:400` [verificado]); assim, o teste 2 cobre "o código produz os três `call_kind` com esses nomes" (RD-74), e o `relation` do `/api/calls` sai com os mesmos bytes de hoje.

---

## 5. As duas listas fechadas do schema

Só estas duas mudam no contrato (RD-58, `decisoes.md:809`; RD-74). Nada mais no schema.

### 5.1 `CatalogId` [leitura, decisões 6 e 7]

Hoje `{"type": "string", "pattern": "^[A-Z][A-Z0-9_]*$"}`, com a descrição "Gap, cut or refusal identifier (decision 54); unknown ids must be read as an unknown gap". Passa a:

```json
"CatalogId": {
  "description": "Gap or cut identifier, closed list of contract v0 (decisions 54, 60). An agent that meets an id it does not know (a later contract version) reads it as an unknown gap",
  "enum": ["ABOVE_CANDIDATE_LIMIT", "BEHAVIOR_NOT_EXTRACTED", "BYTE_BUDGET_LIMIT", "CFG_NOT_EVALUATED", "DASHED_NOT_FOLLOWED", "DECORATOR_NOT_EVALUATED", "DEPTH_LIMIT", "DISPATCH_BODIES", "DYNAMIC_ACCESS", "EXCERPT_BYTE_LIMIT", "FEWER_HITS_THAN_REQUESTED", "FIELD_WRITE_NOT_DISTINGUISHED", "FIELD_WRITE_RECEIVER_UNKNOWN", "FIELD_WRITER_NOT_FOUND", "FILE_NOT_READ", "FILE_TYPE_NOT_EXTRACTED", "ITEM_LIMIT", "LIST_NOT_RECOGNIZED", "MACRO_NOT_EXPANDED", "NODE_LIMIT", "NO_CANDIDATE_IN_PROJECT", "NO_LEXICAL_EVIDENCE", "OWNER_CONTEXT_LIMIT", "RECEIVER_TYPE_NOT_WRITTEN", "RELATION_KIND_NOT_COMPUTED", "SAME_NAME_CANDIDATES", "SINGLE_SAME_NAME_CANDIDATE", "TEST_CODE_LEFT_OUT", "TYPE_REFERENCE_AMBIGUOUS"]
}
```

29 valores: os 21 `gap` e os 8 `cut` da seção 3. A palavra "refusal" sai da descrição (RD-60: a entrega não leva recusa). De onde vem cada valor no código: a coluna "Hoje" das tabelas 3.1 e 3.2.

### 5.2 `basis` [leitura, decisão 4]

Hoje `"basis": { "type": "string" }` no `verdict` [verificado]. O código tem 4 valores (`crates/librarian-ingest/src/resolve.rs:262-269`, `How::basis`) [verificado]:

| `How` (`resolve.rs:223-245`) | `basis` hoje | Proposta (`$defs.Basis`) | O que diz |
|---|---|---|---|
| `Unique`, `Trait`, `Chosen`, e o `homonym` por nome | `graph_edge` | `name` | o nome escrito, só |
| `Receiver` | `graph_edge` | `receiver` | `self.m()` e o contêiner de quem chama |
| `Type`, `TraitDefault`, e o despacho (`Overrides`, `graph/v2.rs:425-427`) | `type` | `type` | o tipo escrito do receptor (e a cadeia de classes) |
| `Import` | `import` | `import` | os imports do arquivo |
| `Scope` | `scope` | `scope` | a definição que o escopo de quem chama liga ao nome |

```json
"Basis": {
  "description": "Where the rule's verdict comes from (decisions 58, 62): the written name, the caller's receiver and container, the receiver's written type, the file's imports, or the definition the caller's scope binds the name to. A person's review is not a basis (review); observed execution is not computed (decision 19)",
  "enum": ["name", "receiver", "type", "import", "scope"]
}
```

e no `verdict`, `"basis": { "$ref": "#/$defs/Basis" }`.

- **A linha cheia para fora** (RD-62, passo 4) não precisa de valor novo: o descarte pelo escopo (`resolve.rs:2061`) é `scope`; pelo tipo (`:2077`) e pela cadeia (`:2051`), `type`; o `m.f()` de um import de fora (`Form::Outside`, `resolve.rs:295`) é `import` [leitura].
- **O passo 4b** usa `type` (spec-04b, item 2).
- **Os exemplos do contrato já usam `name` e `type`** (`contrato/exemplos/hc-76.refeito-2026-12-01.json:72`, `vec-len.refeito-2026-12-01.json:55`) [verificado]: continuam válidos.
- **O `/api/calls`** passa a dar estes nomes (o `graph_edge` some; o `receiver` aparece). O `chosen` fica `name`: a escolha da pessoa não é a origem da regra (A-muda 4; o visto, passo 6).
- **Fora da lista, de propósito:** `observed` (a execução observada, RD-19) é do agente de experimentos, depois do passo 8, e pediria versão nova do contrato de qualquer jeito.

---

## 6. Valores de campo traduzidos

### 6.1 `type_rule` [verificado: produtores e leitores]

| Hoje | Proposta | Produtores |
|---|---|---|
| `parametro` | `parameter` | `ingest/src/extractors/rust.rs:724`; `python_types.rs:264` |
| `anotacao` | `annotation` | `rust.rs:847`, `:854`, `:1118`, `:1123`; `python_types.rs:264` |
| `construtor` | `constructor` | `rust.rs:853`; `python_types.rs:273`, `:502` |
| `caminho` | `path` | `rust.rs:851`; `resolve.rs:1012` |
| `retorno` | `return` | `rust.rs:850`; `resolve.rs:1021` |
| `campo` | `field` | `rust.rs:848`; `python_types.rs:500`; `resolve.rs:1026` |
| `item` | `item` (igual) | `rust.rs:1029` |
| `variante` | `variant` | `rust.rs:1006` |
| `propriedade` | `property` | `resolve.rs:1030` |
| `classe` | `class` | `resolve.rs:1040` |
| `self`, `super`, `cls` | iguais (palavras da linguagem) | `rust.rs:846`; `python_types.rs:274`, `:484`; `resolve.rs:1033`, `:1036` |

- **Leitores no código:** `resolve.rs:840` (`== Some("self")`, não muda) e `resolve.rs:1255` (`== Some("construtor")`, muda junto) [verificado].
- **Onde o valor fica:** no nó do grafo (`graph.rs:20`, `:326`). As duas editions da `.studio` são de perfis antigos (`rust-structural-v6`, `python-structural-v4`) e o `graph-v2.json` delas não tem `type_rule` (0 ocorrências) [verificado, só leitura]: o `verify-graph` delas não muda. O run novo que o portão gera muda o hash do grafo; o portão só registra isso (`portao.js:479`), não reprova.
- **Fora do Librarian:** o portão não lê; o `estrato-unique.js:61` só imprime; o `gabarito/medir.js:169` só testa se existe [verificado]. A fixture `tools/precisao/fixtures/estrato-unique.json` guarda os valores antigos dentro de frases ("tipo do projeto (parametro)", 12 vezes): é verdade validada, não muda (RD-57), e o portão não a lê (`tools/precisao/README.md:104`).

### 6.2 Os outros valores de campo

| Campo | Hoje | Proposta | Onde |
|---|---|---|---|
| `basis` (`/api/calls`) | `graph_edge`, `type`, `import`, `scope` | `name`, `receiver`, `type`, `import`, `scope` | `resolve.rs:262-269`; seção 5.2 |
| `reason` (`/api/calls`, `unresolved[]`) | `no_candidate_in_project`, `above_candidate_limit`, `node_limit` | `NO_CANDIDATE_IN_PROJECT`, `ABOVE_CANDIDATE_LIMIT`, `NODE_LIMIT` | `graph/v2.rs:432-433`, `:549`; decisão 5 |
| `code` (resultado da conferência de claims) | os 44 em `snake_case` | os 41 da seção 3.3 | seção 3.3 |
| o valor gravado do ciclo da lacuna | `ladder::resolve`, `lacuna_name`, `server_lacuna` | seção 9.2 | `ingest/src/evidence.rs:204`, `:224-225`, `:842`, `:848` |
| chave padrão de projeto novo | `projeto` | `project` | `store.rs:286`, `:1505` |
| `resolution` (`unique`, `homonym`…) | — | **não muda** neste passo: mistura origem e certeza (A-muda 3) e é refeita nos passos 4, 6 e 7 | `resolve.rs:247-258`; `graph/v2.rs:419-428` |
| `relation` | `calls`, `instantiates`, `decorates` | **igual** (são os do `call_kind`, RD-74) | `graph/v2.rs:393-402` |

---

## 7. Baterias e testes que comparam texto do back-end

### 7.1 As 10 baterias vivas [verificado]

Cruzei cada pedaço fixo (12 caracteres ou mais) de todo texto do back-end e uma lista de códigos com os 10 arquivos (`tools/precisao/telas.js:16-26`). **Nenhuma compara frase em português do back-end.** Elas comparam códigos:

| Bateria | O que compara | Muda com |
|---|---|---|
| 2.1 (`docs/reports/fase-2/dados/2.1/tela-21.js:104`, `:128`) | `basis` (`graph_edge` 1, `type` 3) | decisão 4 |
| 2.2 (`tela-22.js:99-101`, `:142`, `:154-155`) | `basis` (`graph_edge` 3, `import` 1); `reason === 'no_candidate_in_project'`; a chave da página `path.unresolved.why.no_candidate_in_project` | decisões 4 e 5 |
| 2.3 (`tela-23.js:99-102`, `:150`) | `basis` (`graph_edge` 2, `type` 3) | decisão 4 |
| 2.3b (`tela-23b.js:101-104`, `:159`) | `basis` (`graph_edge` 4) | decisão 4 |
| 2.4a (`tela-24a.js:105`, `:141`) | `basis` (`graph_edge` 1, `import` 1, `scope` 3) | decisão 4 |
| 2.4c (`tela-24c.js:108-122`, `:160`, `:186`, `:217`) | `basis` (`type` 5); `type_rule` (`construtor` 1, `propriedade` 3, `cls` 2, `self` 1, `super` 1) | 6.1 |
| 2.4d-0 (`tela-24d0.js:112-120`, `:158`, `:181`, `:205`) | `basis` (`type` 8); `type_rule` (`classe` 5, `construtor` 1, `propriedade` 2, `cls` 2, `self` 1) | 6.1 |
| 2.4d (`tela-24d.js`) | nada | — |
| g3 (`docs/reports/piloto-1b/dados/g3/tela-g3.js:84-86`) | `reason === 'node_limit'` (contagem) | decisão 5 |
| `tela-estado` (`crates/librarian-studio/tests/tela/tela-estado.js:35`) | serve um erro falso `{"error":"sem servidor do Studio"}` (texto) à página | a página tem de continuar aceitando erro em texto (decisão 2) |

**O que muda em cada uma** é só o valor esperado (`'graph_edge'` → `'name'` ou `'receiver'`, conforme o caso; `'construtor'` → `'constructor'`; `'no_candidate_in_project'` → `'NO_CANDIDATE_IN_PROJECT'`), sem mudar o número de verificações. As frases em português que as baterias leem (ex.: `'instancia:'`, `'seguida pelo escopo'`) são da página, não do back-end. *O que o método não pega:* uma comparação montada em tempo de execução a partir de pedaços curtos.

### 7.2 Os testes Rust [verificado]

Mesmo cruzamento sobre `tests/` e os módulos `#[cfg(test)]` de `src/`. Pedaços de frases em português (ou misturadas) do back-end fixados em testes, por arquivo de teste e de onde vêm:

| Teste | Frases de | Muda? |
|---|---|---|
| `studio/src/store.rs` (`mod tests`) | `evidence/check.rs` 18, `questions.rs` 21, `store.rs` 10, `lacuna.rs` (evidence) 3, `lexicon.rs` 3, `main.rs` 3, `facts.rs` 2, `ladder.rs` 2, `ingest/evidence.rs` 2, `execution.rs` 1, `instrument.rs` 1, `suggestion.rs` 1; mais os começos "H1: " (71), "H2: " (18), "H3: " (19) e "Portão 1/2" (3) | sim: passam a comparar o `Id` e o `details` |
| `ingest/tests/agnostic.rs` | `ingest/evidence.rs` 23, `graph_engine.rs` 2, `facts.rs` 1, `main.rs` 1 | as do `evidence.rs` sim; as do `graph_engine.rs`, só se não forem gravadas (decisão 1) |
| `evidence/tests/independence.rs` | `check.rs` 5, `store.rs` 1; começos "H1"/"H2" | sim |
| `graph-engine/src/graph_engine.rs` (`mod tests`), `tests/content.rs` | `graph_engine.rs` 5 e 1 | os erros sim; os textos de escopo, não (decisão 1) |
| `ingest/tests/dono_2_3b.rs`, `g6d.rs`, `prepare.rs`, `python.rs` | `prepare.rs` 9, 6, 1, 1 | não, se a decisão 1 for A (são frases gravadas) |
| `ingest/tests/envelope.rs` | `envelope.rs` 5 | as notas não gravadas, sim |
| `ingest/tests/inventory.rs` | `inventory.rs` 2 | sim |
| `studio/src/ladder.rs` (`mod tests`) | `ladder.rs` 5 | sim (decisão 9) |
| `llm-engine/tests/claims.rs` | `claims/edits.rs` 1 (instrução, RD-82) | não |

**Códigos** fixados em testes (mudam com as decisões 4, 5 e 10 e a seção 6.1): `no_candidate_in_project` (7 arquivos: `escopo_2_4a.rs` 7, `escopo_visivel_2_4a.rs` 6, `g3.rs` 5, `resolve.rs` 1, `resolve_forma.rs` 14, `retorno_2_3c.rs` 5, `tipos_2_3a.rs` 2); `above_candidate_limit` (7 arquivos, 11); `node_limit` (`g3.rs` 3, `usos_2_4d.rs` 1); `graph_edge` (`calls.rs` 3, `resolve.rs` 4, `resolve_forma.rs` 1, `usos_2_4d.rs` 2); os `type_rule` (`tipos_2_3a.rs`, `retorno_2_3c.rs`, `heranca_2_4b.rs`, `despacho_2_4c.rs`, `classe_nome_2_4d0.rs`, `resolve_forma.rs`); os códigos de claims (`llm-engine/tests/claims.rs`: `quote_mismatch` 5 e os 4 de permissão; `store.rs` 3); `ladder::resolve`, `lacuna_name`, `server_lacuna` (`agnostic.rs` 4, 4, 8; `store.rs`). Os códigos do envelope (`max_items`, `homonym_call`, `origin_left_out`…) em `agnostic.rs`, `envelope.rs` e `store.rs` não mudam se a decisão 1 for A.

---

## 8. O portão de precisão

### 8.1 O que ele lê [verificado]

- **Do `/api/calls`:** `unresolved[].reason` (`no_candidate_in_project`, `above_candidate_limit`, `node_limit`; `tools/precisao/lib.js:115-119`; `portao.js:98-104`); `links[].resolution` (`portao.js:20`, `:38-56`, `:65-79`, `:85-88`); `relation` (`portao.js:51-53`; `lib.js:118-120`); `candidates`; o alvo pelo `label` do nó do grafo (`lib.js:117`).
- **No relatório:** a população por `resolution` (`portao.js:226-231`, `:377-378`) e o texto `resposta` de cada chamada da amostra (`portao.js:252`), que leva o nome do `resolution`/`reason`.
- **Também leem:** `estrato-unique.js:91` (`node_limit`), `gabarito/librarian.js:87-94` (`reason`, `node_limit`, `type_rule`, `basis`), `gabarito/medir.js:169` (`type_rule`, só se existe).
- **A linha de base** guarda os nomes de hoje: `no_candidate_in_project` 49 vezes, `above_candidate_limit` 30 (`tools/precisao/linha-de-base.json`).

### 8.2 O que muda [leitura, decisão 5]

- `resolution`, `relation`, `candidates` e o rótulo: **não mudam**.
- `reason`: passa a `UPPER_SNAKE`. O leitor ganha **uma tabela de volta aos nomes de hoje**, aplicada no ponto em que lê a resposta, uma vez por arquivo: `lib.js` (`answers`), `portao.js` (a função de `:93-105`), `estrato-unique.js:91` e `gabarito/librarian.js:87-88`:
  ```js
  const REASON = { NO_CANDIDATE_IN_PROJECT: 'no_candidate_in_project', ABOVE_CANDIDATE_LIMIT: 'above_candidate_limit', NODE_LIMIT: 'node_limit' };
  const reasonOf = r => REASON[r] ?? r;
  ```
  Daí em diante, tudo o que o portão faz é o que faz hoje; a linha de base e as fixtures não mudam.
- `basis` e `type_rule`: o portão não os lê; o gabarito os grava como vêm (`librarian.js:93-94`) e só testa se o `type_rule` existe.

### 8.3 A prova de que o veredito é igual [proposta para a Parada 2]

1. **Só o leitor:** o portão com o leitor novo, sobre o binário de hoje (antes de mudar o código), numa pasta de saída nova: APROVADO e o relatório igual à linha de base (só os ids dos runs, o binário e a data mudam, como no passo 1). Prova que a tabela não muda nada quando o nome é o antigo.
2. **O código novo:** o portão com o binário do passo 2: APROVADO, mesmas contagens, mesmo relatório. Prova que a tabela traduz cada nome novo para o antigo e que as ligações não mudaram.
3. O relatório da Parada 2 mostra o `diff` dos dois relatórios contra a linha de base.

---

## 9. Os congelados tocados e o ciclo da lacuna

### 9.1 Arquivos congelados que a tradução toca (RD-27, RD-61)

| Peça congelada | Arquivos e linhas | O que muda | O que não muda |
|---|---|---|---|
| O léxico | `studio/src/lexicon.rs:125-197`; `store.rs:1182`; `main.rs:201-214`; `ingest/src/search.rs:133`, `:139` (os aliases) | as frases da conferência do léxico (`LEXICON_PROPOSAL_REFUSED`) e os erros (`LEXICON_INVALID`, `NOT_FOUND`, `INVALID_REQUEST`) | as instruções do pedido manual (`lexicon.rs:28-65`, escolhidas pelo `language`; a mesma razão da RD-82) |
| A busca | `ingest/src/search.rs:206`, `:303`; `prepare.rs:174`; `store.rs:319` | os erros | a saída gravada da busca (`search.rs:289`, `:292`, `:345-351`, já em inglês; decisão 1) |
| O acervo | `studio/src/facts.rs` (todas as recusas, seção 3.3); `prepare.rs:294`, `:304`, `:574`, `:578` | as recusas e os erros | o `AUTHORSHIP` gravado (`facts.rs:21`) e os textos da ficha F (`prepare.rs:383`) (decisão 1) |
| O código guardado para os agentes (RD-81) | `studio/src/questions.rs`, `execution.rs`, `instrument.rs`, `ladder.rs` | tradução no lugar (decisão 9) | comportamento |
| A captura do graph-engine (RD-64) | `graph-engine/src/graph_engine/capture.rs:50-179`, `filesystem.rs:18-143`, `graph_engine.rs:434-464` | os erros (`CAPTURE_CHECK_FAILED`, `SOURCE_CHANGED`) | os textos de validação gravados no dossiê (`graph_engine.rs:552`, `:556`; a `execution_validation.basis` das `legacy-v0.1`) (decisão 1) |
| O inventário | `ingest/src/inventory.rs:350`, `:353`, `:361` | `INVENTORY_RULES_INVALID` | — |
| O perfil do Django e o parser do Ruff | — | nada: **não existem no código** [verificado: `git grep -i "django\|ruff"` em `crates/` só acha `.ruff_cache` na lista de pastas puladas, `extractors/mod.rs:175-461`] | — |

Regra: só texto; o que estiver errado vai para as pendências (seção 10.2), não para o código.

### 9.2 Os nomes em inglês do ciclo da lacuna (RD-42) [leitura, decisão 10]

Hoje [verificado]: `crates/librarian-studio/src/lacuna.rs` (`outcome` `:17`, `lacuna_room` `:11`, a reexportação de `lacuna_names` e `resolve` `:7`) e `crates/librarian-evidence/src/lacuna.rs` (`lacuna_names` `:9`, `resolve` `:41`, `check_additions` `:106`). Chamadores: `store.rs:78`, `:550`, `:4122`, `:6486`, `:6522-6523`; `check.rs:165`.

| Hoje | Proposta |
|---|---|
| módulo `lacuna` (studio e evidence) | `gap_cycle` |
| `lacuna_names` | `gap_names` |
| `resolve` | `resolve_gap_names` |
| `lacuna_room` | `gap_room` |
| `outcome` | `send_outcome` |
| `check_additions` | `check_gap_additions` |
| valor gravado `ladder::resolve` (`ingest/src/evidence.rs:848`) | `gap_cycle::resolve` |
| valor gravado `lacuna_name` (`AdditionReason::LacunaName`, `evidence.rs:842`) | `gap_name` |
| valor gravado `server_lacuna` (`ServerLacuna`, `evidence.rs:204`, `:225`) | `server_gap` |

- **Ninguém gravou esses valores:** 0 arquivos da `.studio` e 0 fixtures JSON têm `ladder::resolve`, `lacuna_name` ou `server_lacuna` [verificado]. Só `ingest/tests/agnostic.rs` e os testes do `store.rs` os escrevem. Proposta: trocar sem `alias` de leitura.
- **Não muda:** o tipo `LACUNA` das respostas em claims (`llm-engine/src/claims.rs:109`, `:217`, `:223`, `:273`, `:291`). É do formato da resposta, está nas instruções (RD-82) e em 49 arquivos da `.studio` [verificado]. Vai com o `answer-v0` do passo 5 (risco R5).

---

## 10. Riscos que a spec não previu

### 10.1 Riscos

- **R1. O que está gravado** (seção 2.3; decisão 1). Traduzir os textos e códigos que entram no query, no bundle, no pacote, na sugestão e no `facts.jsonl` regrava 28 arquivos de fixture (entre eles as `legacy-v0.1`, que dizem "não regenere") e o hash fixado do `evidence-v1`, e tira o H1 a H3 das 14 perguntas e o H4 das sugestões da `.studio`. É o mesmo custo que a RD-82 empurrou para o passo 5.
- **R2. O manifesto da edition** (seção 2.2). Os textos de escopo do perfil não podem mudar; se mudarem, nenhuma edition gravada abre e o portão reprova.
- **R3. Código que decide pelo texto.** `store.rs:656` decide o H2 por `e.to_string().starts_with("H2:")`; `store.rs:1065` monta o "H3: ". Com o catálogo, os dois passam a ler o `Id` e o `details.level`. Os testes que comparam começo de frase (`store.rs:5846`, `:5850` e outros, seção 7.2) mudam junto.
- **R4. O `Cargo.lock`.** O catálogo no `core` faz o `llm-engine`, o `evidence` e o `studio` dependerem dele por caminho, e o `core` passa a usar o `serde_json`. Nada é baixado, mas o lock muda; o `cargo test --locked` só passa depois de atualizado uma vez (sem rede). Pela regra "pare antes de instalar qualquer ferramenta", aviso antes; não é instalação.
- **R5. A palavra `LACUNA` no formato da resposta** (seção 9.2) fica em português até o passo 5. O critério de pronto ("o grep não acha português que saia") terá esse resto, justificado.
- **R6. O v0 fecha aqui.** Um identificador que os passos 3 a 7 precisarem e não estiver na lista pede versão nova do contrato (a spec-04b já diz isso, `spec-04b-tipo-escrito.md:57`). Conferi os identificadores citados nas specs 03 a 08; o que não conferi é se o passo 4 precisa de um motivo próprio para "candidata só nos testes" (spec-04, item 2): hoje, com o `unique` virando tracejada, ele cabe em `SINGLE_SAME_NAME_CANDIDATE` ou `SAME_NAME_CANDIDATES` [leitura].
- **R7. Registros antigos com os nomes antigos.** O `check.json` de 6 arquivos da `.studio` tem `quote_mismatch` em `snake_case`. A releitura só compara o `mechanical_status` (`facts.rs:183-186`), então nada quebra; a página precisa traduzir os dois (o nome antigo, passado a maiúsculas, é o `Id` novo).
- **R8. A página e a `tela-estado`.** O erro de rota passa a objeto; a página lê `data?.error` como texto (`index.html:2840`), e a `tela-estado` serve um erro em texto (`tela-estado.js:35`). A página tem de aceitar os dois.
- **R9. Texto de biblioteca.** Erros de `std::io` e `serde_json` vêm em inglês e com dados; não são do catálogo. Proposta: `INTERNAL_ERROR` (ou o erro do catálogo que os envolve), com o texto em `details.cause` (decisão 2).

### 10.2 Pendências achadas (não entram no código; só registro)

- `facts.rs:161` diz "ou HYPOTHESIS com mudança", o que não vale desde o passo 1 (seção 3.3). A frase nova só diz o que vale.
- `extractors/mod.rs:432` ("no import resolution") e `:434`, `:455` estão desatualizados desde o 2.1 e o 2.2 (relatório 09, seção E); não mudam (R2).
- `BibliotecarioFact` (`core/src/lib.rs:274`) é apelido em português sem uso; os nomes de arquivos de teste em português (`heranca_2_4b.rs`, `retorno_2_3c.rs`…) e as chaves das fixtures (`ocorrencia`, `alvo`) não saem para fora. Ficam (RD-57 para as fixtures; o resto, limpeza depois do passo 8, RD-91) [leitura].
- O status HTTP de cada erro (hoje quase tudo 400, MAP-O121) fica como está; um status por identificador é melhora, não tradução.

---

## 11. O que mudou em cada crate (RD-91)

Nada, em nenhum crate: esta parada é só leitura. Os arquivos novos são este relatório e, fora do repositório, os scripts e as saídas no scratchpad da sessão (`lits.js`, `cruza.js`, `issues.js` e os JSON de cada base).

---

## 12. Decisões para o usuário (em lote)

Cada uma com as opções e a recomendação. As 4 primeiras mudam o tamanho do passo; as outras são nomes e forma.

**1. O que está gravado: traduzir agora ou no passo 5?** Os textos e códigos que entram no query, no bundle, no pacote, na sugestão e no `facts.jsonl` estão fixados em 28 arquivos de teste e nas perguntas da `.studio` (seção 2.3).
- **A (recomendada): ficam como estão até o passo 5**, como as instruções (a mesma razão da RD-82). Os identificadores deles entram no catálogo agora; a troca acontece quando o passo 5 refaz esses formatos (e, na saída da busca, quando ela mudar, depois do passo 8). O passo 2 traduz o resto: erros, recusas, logs, valores calculados na hora. Custo: o `grep` do critério de pronto acha esses textos, justificados por esta decisão; vira uma RD nova e uma linha na spec-05.
- B: traduz tudo agora; regrava as 28 fixtures (contra o "não regenere" das `legacy-v0.1`) e o hash do `evidence-v1`; as 14 perguntas perdem o H1 a H3. Pede mudar a consequência da RD-82.

**2. A forma do erro das rotas.** Hoje `{"error": "texto"}`.
- **A (recomendada): `{"error": {"id", "kind", "message", "details"}}`.** A chave `error` continua; a página traduz pelo `id`, aceitando também texto (a `tela-estado`). Erro de biblioteca vira `INTERNAL_ERROR` com `details.cause`.
- B: a entrada solta no corpo (`{"id", "kind", …}`), sem a chave `error`. Muda mais a página.

**3. O tipo da recusa que volta por uma rota.** A RD-60 diz que a resposta de erro de rota usa `error`. Mas a aprovação de fato (`/api/review`), a colagem (`/api/paste`) e a conferência do pacote recusam por rota (ex.: `FACT_WITHOUT_LOCATION`, `PACKAGE_CHECK_FAILED`).
- **A (recomendada): a entrada vai com o próprio tipo.** `error` quando o pedido está malformado; `refusal` quando uma conferência recusou. O agente continua sabendo se corrige o pedido ou revê a resposta, que é o motivo da RD-60. Vira uma linha na RD nova.
- B: tudo o que volta por rota é `error`, e a recusa fica em `details`. Perde a separação.

**4. O `basis` fechado.**
- **A (recomendada): `name`, `receiver`, `type`, `import`, `scope`** (seção 5.2). O `graph_edge` de hoje se divide em `name` e `receiver`; os exemplos do contrato já usam `name`. O `/api/calls` e 6 baterias mudam o valor esperado.
- B: os 4 do código (`graph_edge`, `type`, `import`, `scope`). Menos mudança agora, mas o contrato fica com um nome interno ("aresta do grafo") que não diz a origem, e os exemplos do contrato mudam.

**5. O `reason` do `/api/calls` passa já ao catálogo?**
- **A (recomendada): sim** (`NO_CANDIDATE_IN_PROJECT`, `ABOVE_CANDIDATE_LIMIT`, `NODE_LIMIT`), com a tabela de volta no leitor do portão e a prova da seção 8.3. Mudam 2 baterias e cerca de 50 linhas de teste.
- B: fica em minúsculas até o passo 7, quando a entrega substitui o `/api/calls`. O portão não muda agora, mas o critério "toda mensagem para fora vem do catálogo" fica com essa exceção.

**6. O que entra no `CatalogId` do schema.**
- **A (recomendada): todos os `gap` e `cut` do catálogo** (29). Uma regra só, fácil de testar.
- B: só os que a entrega pode levar (tira os 2 da busca). O teste precisaria de uma lista de exceções.

**7. Os nomes novos.**
- O motivo das tracejadas de tipo só inferido (passo 4b, RD-76): **`RECEIVER_TYPE_NOT_WRITTEN` (recomendado)**, porque diz o que o Librarian vê (o tipo não está escrito) e casa com o selo `WRITTEN_TYPES_ONLY`; alternativa `TYPE_ONLY_INFERRED`.
- `OUT_OF_PROJECT_DISCARDED` **sai da lista** (RD-62: o porquê vai no `basis`).
- `TEST_LEFT_OUT` e `TESTS_EXCLUDED` viram **um só, `TEST_CODE_LEFT_OUT`**.
- Nomes novos que o relatório 09 não tinha: `FILE_TYPE_NOT_EXTRACTED`, `CAPTURE_CHECK_FAILED`, `CHANGE_FACT_NOT_ACCEPTED`, `PROSE_QUESTION_NOT_CHECKED`, `CLAIMS_CHECK_MISSING` (no lugar de `NOT_CHECKED`), `CLAIM_NOT_FOUND` (no lugar de `UNKNOWN_ITEM`).
- E as frases da seção 3, para validar.

**8. Onde mora o catálogo.**
- **A (recomendada): no `librarian-core`**, com o `llm-engine`, o `evidence` e o `studio` passando a depender dele, e o `Cargo.lock` atualizado uma vez, sem baixar nada (R4).
- B: um crate novo `librarian-catalog`. Mesmo efeito no lock, mais um crate.

**9. O código sem rota (RD-81: Medir, Régua, Escada, pergunta de desempenho).**
- **A (recomendada): traduz no lugar, sem identificador.** Nada disso sai para fora hoje; o identificador fica para quando um agente o usar.
- B: dá identificador a cada mensagem. Cerca de 100 entradas a mais num catálogo que fecha agora, para código que pode mudar na fase dos agentes.

**10. Os nomes do ciclo da lacuna** (seção 9.2): **módulo `gap_cycle`; `gap_names`, `resolve_gap_names`, `gap_room`, `send_outcome`, `check_gap_additions`; valores gravados `gap_cycle::resolve`, `gap_name`, `server_gap`, sem `alias` (ninguém gravou os antigos).** A palavra `LACUNA` da resposta fica até o passo 5.

**11. Os nomes das conferências** (RD-39). H1 `integrity`, H2 `sources`, H3 `rebuild`, H4 `suggestion_replay`; o "Portão 1" vira a conferência `mechanical` e o "Portão 2" a `send_link`, no `details.level` das recusas. **Recomendo que os campos `h1` a `h4` da resposta do `/api/evidence` (`store.rs:653-672`) fiquem como estão**: são lidos pela página (`index.html:1975-1988`) e pelos testes, e o front é trocado no passo 8.

**12. O `type_rule` em inglês** (seção 6.1): `parameter`, `annotation`, `constructor`, `path`, `return`, `field`, `item`, `variant`, `property`, `class`; `self`, `super`, `cls` iguais.

**13. Pequenas.**
- `BIBLIOTECARIO_METRICS` vira `LIBRARIAN_METRICS` (`metrics.rs:14`, `:35`; ninguém no repositório a liga, só o `WORKFLOW-V0.1.md`, que é histórico).
- A chave padrão de projeto novo `projeto` vira `project` (`store.rs:286`, `:1505`; os projetos já criados não mudam).
- `PERMISSION_NOT_GRANTED` já no passo 2, com `details.permission`: o item da conferência ganha um `details` opcional (o resultado da conferência não é o contrato de entrega).
- `BibliotecarioFact` fica (sem uso; não sai para fora; pendência).

---

## 13. O que validar

1. **A lista** (seção 3): os 132 identificadores, os tipos e as frases. Os que mais pedem olhar: os motivos das tracejadas (`SAME_NAME_CANDIDATES`, `DISPATCH_BODIES`, `SINGLE_SAME_NAME_CANDIDATE`, `RECEIVER_TYPE_NOT_WRITTEN`) e as frases novas da seção 3.3.
2. **As duas listas do schema** (seção 5): o `enum` do `CatalogId` e o do `basis`, com a descrição nova do `CatalogId`.
3. **O que fica fora** (seção 2): conferir em `crates/librarian-ingest/src/lib.rs:432-433` que a edition compara os `limits`, e a tabela 2.3.
4. **O código que decide pelo texto:** `crates/librarian-studio/src/store.rs:656`.
5. **Os congelados tocados** (seção 9.1) e os nomes do ciclo da lacuna (seção 9.2).
6. **As 13 decisões** (seção 12).

Nada a commitar nesta parada.
