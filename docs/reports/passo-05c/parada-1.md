# Passo 5c, Parada 1: o lado da resposta (só leitura e documento)

03/12/2026. Lidos: `CLAUDE.md`, `docs/plano/00-estado.md`, a spec-05 (seção "Divisão" e seção C) e as seções citadas dos relatórios do 5a, do passo 2, do relatório 09, do desenho (8 e 10) e as RD-20, RD-26 e RD-149. **Nenhum código mudou.** Escritos nesta parada: `docs/plano/contrato/answer-v0.schema.json` (proposta, para validar), `docs/reports/passo-05c/dados/conferir-answer-v0.js` e a saída dele, `dados/answer-world-chain.v0.json`. Também, como pedido antes de tudo, a linha do passo pequeno das baterias no `00-estado.md` (fechado com o CI verde, `15d4a4a`, run `47241391248`), para o commit do fechamento do 5c.

A `.studio` original não foi tocada: só lida (`find`, `grep`, `node` lendo JSON). [verificado]

## 0. Resumo para decidir

- **O 5c é menor do que a spec previa em três itens** (seção 1): o `PERMISSION_NOT_GRANTED` já é emitido desde o passo 2; os 4 identificadores de ajuste já estão no catálogo; e o `send.json` é gravado **uma** vez hoje (o envio que o gravava duas vezes saiu no passo 1).
- **O que falta de verdade:** as permissões virem do pedido (hoje vêm do `project.json`); os ajustes saírem como entradas do catálogo (hoje são códigos em minúsculas num campo `resolutions`); a query mostrada para copiar ser reconferida; os registros da pergunta gravados com "só cria, nunca sobrescreve"; o modelo, a versão e a hora no registro da colagem; o `answer-v0`; a palavra `LACUNA`.
- **Nada do portão de precisão nem das 10 baterias muda** (seção 6): o portão não lê claims; nenhuma bateria viva cria pergunta nem cola resposta. As 945 verificações ficam.
- **Os bytes das consultas de claims gravadas não mudam** (RD-149): as 5 consultas versionadas já têm `answer_schema` e `answer_permissions` e não têm `LACUNA` (seção 2.1). O `evidence-v1` não tem envios e não muda.
- **O schema está escrito e passa na conferência parcial** (10 de 10 casos), mas **não foi validado contra o meta-schema 2020-12**: não há validador nesta máquina e a regra manda parar antes de instalar (decisão D9).
- **9 decisões** (seção 7), uma delas com nome novo (o que substitui `LACUNA`).

## 1. O tamanho: "a spec diz N; o código mostra M"

Os números de linha da spec são de antes do 5a; os de baixo são os de hoje (`HEAD` `15d4a4a`). [verificado, salvo onde marcado]

| Item | A spec diz | O código mostra | O que muda (ARQUIVO:linha) |
|---|---|---|---|
| **C1** só claims | a prosa saiu no passo 1 | igual: toda pergunta pede claims (`store.rs:922-923`, o comentário; `:934`); pergunta antiga em prosa dá `PROSE_QUESTION_NOT_CHECKED` (`store.rs:1086`) | nada |
| **C2** permissões no pedido | a instrução pede "pedido explícito" (`claims.rs:221`) e a conferência só olha a política (`:366-388`); a recusa é `PERMISSION_NOT_GRANTED` | **a instrução saiu no 5a** (RD-149); a conferência lê `context.answer_permissions` (`llm-engine/src/claims.rs:309`, `:317`) e **já recusa com `PERMISSION_NOT_GRANTED`** e `details.permission` (`claims.rs:155-166`; catálogo `catalog.rs:104`). **O que falta:** os valores vêm do projeto, `settings.allow_inference`, `allow_hypothesis`, `allow_patch` (`store.rs:928`; campos em `store.rs:201-209`), e nenhuma rota de pergunta os recebe (`main.rs:146-152` `/api/gathered-question`, `:174-178` `/api/ask`, `:184-188` `/api/continue`) | as três rotas e `ask`, `ask_gathered`, `ask_path`, `continue_turn` (`store.rs:478`, `:520`, `:495`, `:804`) passam a receber `answer_permissions`; `new_turn_with` (`store.rs:928`) deixa de ler o projeto; a página manda as permissões em cada pergunta (`index.html:4169-4173`, `:4224`, `:6386`) e as tira das configurações (`index.html:1813-1816`, `:3144`, `:3496-3503`). Mais o que a resposta declara (D3) |
| **C3** `refusal` e `adjustment` no resultado | cada correção do `resolve` vira `adjustment`; 78 ajustes nas 16 respostas | o `resolve` grava códigos em minúsculas (`resolve.rs:48`, `:52`, `:61`, `:63`; o tipo `Resolution`, `resolve.rs:7-19`) num campo `resolutions` do `check.json` (`studio/src/claims.rs:275-277`); **os 4 identificadores já estão no catálogo** como `adjustment` (`catalog.rs:175-178`). As recusas já saem com o id do catálogo em `report.issues[].code` (`llm-engine/src/claims.rs:142-150`, `:165`). **Na `.studio`: 78 ajustes, em 12 dos 14 `check.json`** (35 `citation_range_from_quote`, 7 `operation_range_from_quote`, 16 `declaration_citation_added`, 20 `operation_citation_added`); são 16 envios, 2 sem `check.json` (a pergunta 14, envios 01 e 02) | `resolve.rs` passa a dar o `Id` do catálogo; o `check.json` leva os ajustes como entradas `{id, kind, message, details}` (D6); o `bin/claims.rs:21-28` também; a página lê (`index.html:5813-5818`, `:1345-1351`, `issueKey` `:5718-5721`) |
| **C4** conferência na hora de entregar | `store.rs:439`, `:448` | hoje `store.rs:456` escolhe o arquivo e `:465` o lê com `fs::read_to_string(query).ok()`, **sem conferir**; a página copia esse texto (`index.html:5259-5261`) e o mostra (`:5313-5318`, `:6309`, `:6474`). Só a colagem reconfere (`store.rs:1027`, `verify_for_send`) | a query mostrada e copiada sai de uma reconferência (`verify_for_send`, `store.rs:1050`), ou não sai, com a recusa (D5) |
| **C5** registro imutável | `search.json`, `prepare-request.json`, `criteria-before.md`, `claims/*`, `question.json` e `send.json` regravados; "o `send.json` duas vezes num envio em claims" (`llm.rs:101`, `main.rs:346`) | **o `llm.rs` não existe mais** (saiu no passo 1) e **o `send.json` é gravado uma vez** (`store.rs:1042`). Cada registro é gravado **uma vez pelo fluxo**, numa pasta nova reservada (`reserve`, `store.rs:897`; `fs::create_dir` em `claims.rs:228` e `store.rs:1031`), mas com `fs::write`, que **sobrescreveria sem aviso** se chamado de novo (seção 3). Já gravam só uma vez: o `prepared/` (`ingest/src/prepare.rs:490-492`, `write_new` em `ingest/src/lib.rs:320-328`), o bundle (`graph_engine/bundle.rs:26-34`), o `evidence.json` e o `selection.json` (`publish_immutable`, `store.rs:1650-1683`) | `fs::write`/`fs::copy` → gravar uma vez nos 11 lugares da seção 3; a recusa é `WRITE_CONFLICT` (já no catálogo, `catalog.rs:203`) |
| **C6** modelo, versão e hora | `store.rs:1049-1056` não grava `created` nem `elapsed_ms` | hoje `store.rs:1035-1036`: o resumo da colagem tem `state`, `provider`, `text`, `directory`, `link`, `pasted`, `purpose` e `check`; **sem hora e sem modelo**. Os 16 envios antigos (Ollama) têm `created`, `elapsed_ms` e `model` (o apelido, ex.: `librarian-verificavel-qwen3coder`) | o resumo ganha `created` (a hora da colagem, `stamp()`, `store.rs:1524`) e o modelo declarado na resposta (D3); `elapsed_ms` não se aplica a uma colagem (ninguém mede) |
| **C7** `answer-v0.schema.json` | o formato de hoje mais modelo, versão e permissões | o formato de hoje: `Response {schema_version, claims}` (`llm-engine/src/claims.rs:135-140`), `Claim` (`:116-133`), `Kind` (`:107-114`), `Citation` (`:96-105`), `Location` (`claims/location.rs:16-25`), `Edit` (`claims/edits.rs:9-18`; `op` aceita `replace`, `rewrite`, `insert_before`, `insert_after`, `edits.rs:22`). O `patch` (`claims.rs:127-129`) é do CLI (`allow_patch`), e o studio nunca o liga (`studio/src/claims.rs:110`, `:225`) | o arquivo escrito (seção 5); `Response` e `Kind` mudam junto (D1, D2, D3) |
| **`LACUNA`** | vai com o answer-v0 (R5 do passo 2) | `Kind::Lacuna` (`claims.rs:113`, com `rename_all = "SCREAMING_SNAKE_CASE"`, `:108`); `compare.rs:48`; `text.rs:37`; `claims.rs:336`; a leitura do ciclo da lacuna, `studio/src/gap_cycle.rs:24` (`c["kind"] == "LACUNA"`); **e uma frase do envelope**, "If you need it, answer with a LACUNA." (`ingest/src/envelope.rs:561`; achado 1); a página, `index.html:1472`, `:2075`, `:5867`, `:6521` | o nome novo (D1) nesses lugares |

**Conta:** dos 7 itens C mais a palavra, 1 não muda (C1), 2 são menores que a spec (C2 já recusa; C5 não regrava hoje no fluxo), e o C3 tem os nomes prontos. Nenhum identificador do catálogo precisa nascer (seção 4).

## 2. O que está gravado e muda

### 2.1 Fixtures [verificado]

| Arquivo | O que muda | Deixa de abrir? |
|---|---|---|
| As 5 consultas de claims versionadas: `ingest/tests/evidence-fixtures/{compacta,fatos,simples}.query.json`, `studio/tests/evidence-v1/…/turns/0{1,2}/claims/query.json` | **nada** (RD-149): já têm `answer_schema` e `answer_permissions`; 0 `LACUNA`, 0 `response_schema` | — |
| O `evidence-v1` inteiro (`studio/tests/evidence-v1/`) | **nada**: não tem `sends/` (0 arquivos), e o C5 grava os mesmos bytes, só sem sobrescrever | — |
| As fixtures do portão (`tools/precisao/fixtures/`) | **nada** (o portão não lê claims; seção 6) | — |
| `llm-engine/tests/fixtures/world-chain-sonnet.txt` (resposta real, 3 `LACUNA`), `camera-studio-sonnet.txt` (resposta real, sem `LACUNA`), `experiments/claims-camera-20260928-04/attempt-1/response.txt` (lido por `tests/claims.rs:249`) | **o formato:** sem `answer_schema`, `model` e `answer_permissions`, e com `LACUNA` | **sim, para a conferência nova**: dão `INVALID_RESPONSE_SCHEMA`. Proposta (D7): os arquivos ficam como gravados (é o que o modelo escreveu), e os testes os convertem em memória, por uma função explícita, mais um teste de que o original é recusado |
| `camera-legacy-01.txt`, `camera-legacy-02.txt` | nada: são prosa e já são recusados (`tests/claims.rs:37`, `:365-366`) | já não abriam |
| `camera-context.json`, `camera-studio-context.json`, `world-chain-context.json` | nada (contexto, não resposta; já com `answer_permissions`) | — |
| Respostas montadas nos testes com `schema_version: 1`: `llm-engine/src/claims/compare.rs` (5), `llm-engine/tests/claims.rs` (7), `studio/src/store.rs` (16) | o formato novo | é código de teste, muda junto |

*O que o método não pega:* procurei respostas pelo texto `schema_version` junto de `claims`; uma resposta montada de outro jeito (ex.: por `json!` em várias linhas) pode escapar da contagem dos testes; o compilador acha o resto na Parada 2.

### 2.2 A `.studio` (laboratório, RD-21) [verificado]

Só o Healthchecks tem perguntas (14, na run `20261118-061046`); o ray tracer não tem `turns/`.

| Registro | Quantos | O que muda | Deixa de abrir? |
|---|---|---|---|
| `check.json` | 14 | o código novo grava ajustes como entradas; os antigos ficam com `resolutions` em minúsculas | a página passa a ler o formato novo; **para os antigos, proposta:** a página mostra também o `resolutions` antigo (leitura de laboratório, só exibição) ou deixa de mostrar os ajustes deles. Nada no servidor os relê para decidir: o `facts.rs` reconfere a resposta preservada (`facts.rs:203-204`), não o `check.json` |
| `send.json` | 16 | nenhum é regravado; os novos ganham `created` e o modelo declarado | não |
| `claims/query.json` | 14 | nada | as 14 perguntas **já não abrem para envio desde o 5a**: o pacote é do formato 2 (`question.json` → `evidence.format_version: 2`) e é recusado com `mark_format_unknown` (`evidence/src/check.rs:108-113`; RD-159). O 5c não muda isso |
| Respostas gravadas (`attempt/response.txt` e `.bin`) | 16 | nada no arquivo | já não reconferem (a pergunta não abre, acima); com o formato novo também não passariam (`LACUNA`, sem `model`) |
| `LACUNA` | 67 arquivos | nada | 14 `claims/query.json`, 16 `Modelfile.requested`, 16 `attempt/query.json`, 16 `attempt/request.json` (as instruções antigas); 1 resposta (`turns/12`, nos 4 arquivos dela) e o `raytracer/project.json` (as instruções do projeto, que o 5a deixou de ler, RD-150). O passo 2 contou 49 (`passo-02/parada-1.md`, 9.2); a diferença são os 16 `Modelfile.requested` e o `project.json`, que aquele `grep` não olhou [leitura] |
| `project.json` | 2 | os campos `allow_inference`, `allow_hypothesis`, `allow_patch` deixam de ser lidos (C2) | não: o `Settings` não recusa campo desconhecido (`store.rs:176-177`, sem `deny_unknown_fields`); ao salvar pela página, os campos somem do arquivo |

**A `.studio` original não muda no 5c** (referência: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`).

## 3. O fluxo que a imutabilidade quebra, e como fica

Hoje cada registro sai de uma chamada a `fs::write` ou `fs::copy`, numa pasta acabada de criar. **Nenhum ponto do fluxo grava o mesmo arquivo duas vezes** [verificado: todos os `fs::write`/`fs::copy` fora dos testes no `librarian-studio`, lista abaixo]. O risco é o que o `fs::write` permite: uma segunda chamada (outra aba, um processo de fora, um erro de código futuro) sobrescreve sem aviso.

| Registro | Hoje | Como fica |
|---|---|---|
| `criteria-before.md` | `fs::write`, `store.rs:903` | gravado uma vez |
| `search.json` | `fs::write`, `store.rs:909`, **ou** `fs::copy` de `prepared/search.json`, `:920` (quando a pergunta não veio da busca) | gravado uma vez (a cópia vira leitura + gravação uma vez) |
| `prepare-request.json` | `fs::write`, `store.rs:912` | gravado uma vez |
| `claims/context.json`, `claims/query.json` | `fs::create_dir` + `fs::write`, `studio/src/claims.rs:228-230` (a pasta nova já impede a segunda chamada) | gravado uma vez |
| `question.json` | `fs::write`, `store.rs:966`, **o último** da pergunta | gravado uma vez |
| `sends/NN/query.json` | `fs::copy`, `store.rs:1033` | gravado uma vez |
| `sends/NN/response.txt` | `fs::write`, `store.rs:1034` | gravado uma vez |
| `sends/NN/check.json`, `patch-*.diff` | `fs::write`, `studio/src/claims.rs:281`, `:286` | gravado uma vez |
| `sends/NN/send.json` | `fs::write`, `store.rs:1042`, **o último** do envio | gravado uma vez |

**Como:** a função que já existe, `publish_immutable` (`store.rs:1650`): cria um temporário com `create_new`, liga pelo nome com `hard_link`, que falha se o nome existe; bytes iguais já lá contam como o mesmo registro, bytes diferentes dão `WRITE_CONFLICT` e nada é sobrescrito. É o que o `selection.json` e o `evidence.json` já usam. Para o `studio/src/claims.rs` (outro módulo), a mesma função passa a `pub(crate)`.

**O que não é registro e continua regravado:** o contador `last-turn` (`store.rs:899`, o maior número já usado), o `project.json` (configuração, `:352`), o `graph-v2.json` e o `run.json` de uma geração (`:368`, `:384`, pasta nova por geração) e os arquivos do léxico (congelado, RD-27: `:1177`, `:1190`, `:1198`).

**A corrida da numeração dos envios:** `next_send` conta as entradas de `sends/` (`store.rs:1346-1351`) e o `fs::create_dir` (`:1031`) falha se duas colagens pegam o mesmo número. Hoje isso dá um erro de E/S cru; com o C5, continua falhando sem sobrescrever. Não proponho mudar.

**O que o C5 não cobre e é decisão:** `DELETE /api/turn` apaga a pergunta inteira (`store.rs:1272-1275`; botão da página com confirmação, `index.html:5403`). Ver D8.

## 4. Os nomes

`catalog.rs` é `crates/librarian-core/src/catalog.rs`; o contrato de entrega é `docs/plano/contrato/delivery-v0.schema.json`. [verificado]

| Nome que o 5c usa | Catálogo do passo 2 | Contrato v0 (entrega) |
|---|---|---|
| `PERMISSION_NOT_GRANTED` (refusal) | `catalog.rs:104` | não está, e não deve estar: a entrega leva só `gap` e `cut` (`delivery-v0.schema.json:109`, RD-60) |
| `CITATION_RANGE_FROM_QUOTE`, `OPERATION_RANGE_FROM_QUOTE`, `DECLARATION_CITATION_ADDED`, `OPERATION_CITATION_ADDED` (adjustment) | `catalog.rs:175`, `:176`, `:177`, `:178` | idem, não está |
| `INVALID_RESPONSE_SCHEMA` (a resposta sem `model`, com `LACUNA`, com campo a mais) | `catalog.rs:101` | idem |
| `WRITE_CONFLICT` (a recusa de regravar com outros bytes) | `catalog.rs:203` (error) | idem (vai na resposta de erro da rota) |
| `MECHANICAL_CHECK_ONLY` (selo do resultado) | `catalog.rs:356` | `Seal`, `delivery-v0.schema.json:51` |
| `answer_permissions` `{inference, hypothesis, edits}` | — (campo) | `delivery-v0.schema.json:367-376` |
| `answer_schema` | — (campo) | `delivery-v0.schema.json:421-424` ("defined in the step 5 spec") |
| `$id` `librarian/answer/v0` | `llm-engine/src/claims.rs:26` (`ANSWER_SCHEMA`) | citado como valor, não como `$id` |
| **o tipo de claim que substitui `LACUNA`** | **não existe** | **não existe** |
| **campos novos da resposta:** `model` `{name, version}` | **não existe** | **não existe** |
| **campo novo do resultado do portão:** `adjustments` (e, na D6 B, `refusals`) | não existe | não existe |
| **campo novo do `send.json`:** `created` (já existe nos envios antigos), `declared_model` | não existe | não existe |

**Nenhum identificador do catálogo é novo.** São novos: um valor de enum (o que substitui `LACUNA`, D1) e nomes de campo (D2, D3, D6, e o `declared_model` da seção 1, C6). Pela RD-54, trago o valor de enum como decisão (D1); os nomes de campo estão nas decisões em que aparecem.

## 5. O `answer-v0.schema.json`

Escrito em [docs/plano/contrato/answer-v0.schema.json](../../plano/contrato/answer-v0.schema.json), com as opções recomendadas de D1, D2, D3 e D10 já aplicadas (se você escolher outra, ajusto antes da Parada 2).

**O que ele diz:**
- **No topo, 4 campos obrigatórios e nada mais:** `answer_schema` (o valor fixo `librarian/answer/v0`, o que a consulta cita; D2), `model` `{name, version}` (strings não vazias; D3), `answer_permissions` `{inference, hypothesis, edits}` (as usadas, mesma forma e nomes do v0; D3) e `claims` (pelo menos 1).
- **Cada claim:** `id`, `kind` (`FACT`, `INFERENCE`, `HYPOTHESIS`, `GAP`; D1), `text`, `citations`, `premises` obrigatórios; `verification_plan` (texto ou nulo), `location` (objeto ou nulo), `edits` opcionais. Igual ao que o Rust aceita hoje (`Claim`, `claims.rs:116-133`: `verification_plan` e `location` são `Option`; `premises` e `citations` sem padrão), **sem o `patch`** (D10).
- **Só a forma.** As regras que dependem do tipo (premissas só na inferência, plano só na hipótese, citação fora da lacuna, `location` só no fato, `edits` só na hipótese) **não estão no schema**: ficam no portão, que recusa com o identificador próprio (`MISSING_PREMISES`, `UNEXPECTED_PREMISES` etc.). Escritas nas `description`, com o identificador. Motivo: duas fontes da mesma regra divergem, e o agente perderia o identificador do catálogo. O mesmo para as linhas: `minimum: 0`, porque o `0` já tem a recusa `CITATION_OUT_OF_RANGE`.
- Em inglês; draft 2020-12, como o `delivery-v0`.

**A conferência [verificado; parcial]:** `node docs/reports/passo-05c/dados/conferir-answer-v0.js`, saída 0, 10 de 10 casos:
- o arquivo é JSON; usa só estas palavras-chave do 2020-12: `$schema`, `$id`, `$defs`, `$ref`, `title`, `description`, `type`, `required`, `properties`, `additionalProperties`, `items`, `minItems`, `minLength`, `minimum`, `enum`, `const`, `oneOf`; todo `$ref` aponta para um `$defs` que existe;
- **uma resposta real gravada passa**: `world-chain-sonnet.txt` (Sonnet, passo de cadeia, 10 claims, 3 `LACUNA`), convertida pela regra do script (sai `schema_version`; entram `answer_schema`, `model` e as `answer_permissions` do `world-chain-context.json`, todas `false`; `LACUNA` → `GAP`), gravada em `dados/answer-world-chain.v0.json`. **O modelo:** a época gravou só o apelido; o exemplo diz `{"name": "sonnet", "version": "not-recorded"}`, e não inventa a versão;
- falham, como devem: a resposta como está gravada (faltam `answer_schema` e `model`), `LACUNA`, sem `model`, `model` sem `version`, sem `answer_permissions`, campo a mais, `claims` vazio, `patch` num claim, `op` desconhecida.

*O que a conferência não faz:* validar o schema contra o meta-schema 2020-12. O validador do script é meu e cobre só as palavras-chave acima. Para a validação inteira, como na documentação 2 (`docs/reports/documentacao-2/parada-2.md`, "Validador"), preciso instalar o `ajv-cli` numa pasta temporária (D9).

## 6. Quem lê o resultado do portão e o `send.json`, e muda junto

| Quem | O que lê | Muda? |
|---|---|---|
| **A página** | `check.report.issues` e `issueKey` (`index.html:5718-5721`, `:5813`, `:5139`); `check.resolutions` e os textos `resolution.*` (`:5814-5818`, `:1345-1351`); `turn.query` (`:5027`, `:5259-5261`, `:5313-5318`, `:6178`, `:6309`, `:6393`, `:6474`); o tipo `LACUNA` (`:1472`, `:2075`, `:5867`, `:6521`); as permissões do projeto (`:1813-1816`, `:3144`, `:3496-3503`, `:5176-5196`) | sim |
| **O `facts.rs`** (aprovar um fato) | `send.json` → `link` (`facts.rs:184-185`); reconfere a resposta preservada com `claims::check` (`:203-204`); o `check.json` só pelo `response_sha256` (`:216-219`) | só pelo formato da resposta (uma resposta no formato antigo deixa de passar; nenhuma pergunta antiga abre, seção 2.2) |
| **O ciclo da lacuna** | os claims do `check.json` com `kind == "LACUNA"` (`studio/src/gap_cycle.rs:24`), pelo `keeper` (`store.rs:69-72`) | sim, o nome |
| **O `continue_turn`** | reconfere as respostas (`store.rs:821-822`) | só pelo formato |
| **O `compare_sends`** | `s["model"]`, `s["check"]["claims"]` (`store.rs:1281-1300`) | lê `declared_model` quando houver |
| **O CLI `claims`** | `report` (`llm-engine/src/bin/claims.rs:21-28`) | sim, os ajustes entram no relatório (hoje o CLI nem roda o `resolve`; achado 2) |
| **O portão de precisão** | `/api/calls`, `/api/used-by`, `/api/generate` e o `facts.jsonl` (`tools/precisao/portao.js`; `passo-05a/parada-1.md`, 1.2) | **não** |
| **As 10 baterias vivas** | nenhuma cria pergunta nem cola resposta: as 9 de `docs/reports/` têm 0 referências a `/api/ask`, `/api/paste`, `check.json`, `send.json`, `LACUNA` ou permissões; a `tela-estado` aborta esses pedidos na parte B (`tests/tela/tela-estado.js:275`) e a parte B é pulada no `telas.js` (`telas.js:26`); a parte A só confere que `allow_patch` não vai para o navegador (`tela-estado.js:74`, `:83`) | **não; as 945 verificações ficam** [verificado por `grep`; *não pega* uma bateria que clique num botão cujo texto mude, o que só a rodada mostra] |
| As baterias aposentadas `tela-conversa.js` e `tela-revisao.js` | `LACUNA` | não rodam (`tests/tela/APOSENTADAS.md:19`); ficam como estão |

**Os testes Rust** que mudam (contagem por `grep`, seção 2.1): `llm-engine/tests/claims.rs` (os que montam respostas e os 3 que leem respostas reais), `llm-engine/src/claims/compare.rs` (2 testes), os de `store.rs` que colam respostas ou leem `resolutions` (16 respostas montadas). Os novos estão na lista da Parada 2 do pedido.

## 7. Decisões para o usuário

Uma por vez, com a recomendação primeiro.

### D1. Que palavra substitui `LACUNA` na resposta

**O que é:** o tipo de claim que diz "falta isto na evidência". É o único resto em português no formato da resposta (R5 do passo 2). Valor de enum novo, por isso decisão sua (RD-54).
**Analogia:** o carimbo "faltou documento" num processo: o nome do carimbo tem de ser o mesmo em todo o cartório.
- **A. `GAP` (recomendada).** É a palavra que o projeto já usa para lacuna: o tipo `gap` do catálogo (RD-60), o módulo `gap_cycle` (RD-42). Risco: confundir a lacuna que o agente declara com a lacuna que o Librarian declara; elas são parentes (as duas dizem "não sei"), e o campo onde aparecem as separa (`kind` do claim × `kind` da entrada do catálogo).
- B. `MISSING`: só "falta", sem o parentesco.
- C. `UNKNOWN`: mais largo; "não sei" também cobre o que a evidência tem e o modelo não entendeu.
Junto (proposta): a frase do envelope "answer with a LACUNA" (`envelope.rs:561`) troca a palavra (achado 1).

### D2. Como a resposta diz o seu formato

**O que é:** hoje a resposta começa com `"schema_version": 1`; a consulta cita `"answer_schema": "librarian/answer/v0"`.
**Analogia:** o formulário que a repartição manda tem o código "modelo v0"; a resposta deve trazer o mesmo código, não um número de outra série.
- **A. `"answer_schema": "librarian/answer/v0"` no lugar do `schema_version` (recomendada).** O agente copia o valor que recebeu; um nome para uma coisa. Uma resposta antiga (`schema_version: 1`) é recusada com `INVALID_RESPONSE_SCHEMA`; ela já seria, pelo `LACUNA` e pela falta de `model`.
- B. Manter `"schema_version": 1` (o texto da spec, C7): o "1" ao lado do "v0" confunde, e o formato mudou (o tipo, o modelo).
- C. `"schema_version": "0"`, como o `contract_version` da entrega.
O `INVALID_VERSION_OR_EMPTY_CLAIMS` fica para `claims` vazio (com A, a versão errada já cai no schema).

### D3. O que a resposta declara: o modelo e as permissões usadas

**O que é:** a spec pede o modelo, a versão e "as permissões usadas" na resposta. Falta dizer como o portão confere as permissões declaradas e onde o modelo fica gravado.
**Analogia:** quem entrega um laudo assina com nome e registro (o modelo e a versão) e marca quais exames fez (as permissões usadas); o protocolo confere que os exames marcados foram os autorizados no pedido.
- **A (recomendada).** A resposta tem `model {name, version}` e `answer_permissions {inference, hypothesis, edits}`, as usadas. O portão recusa com `PERMISSION_NOT_GRANTED` (`details.permission`, mais `details.declared: true`) cada permissão declarada que o pedido não deu, e continua recusando cada claim que usa permissão não dada (como hoje). O modelo **não é conferido** (ninguém tem como), só gravado: no `send.json` como `declared_model`, para não se confundir com o `model` dos envios antigos, que é o apelido do Ollama.
- B. A resposta repete as permissões do pedido, e o portão recusa se forem diferentes: o agente só copia; não diz nada sobre o que usou.
- C. As permissões não vão na resposta (só o modelo): contra o texto da spec.
Um claim de inferência com `inference: false` declarado e permitido pelo pedido: na A, **passa** (a declaração é do agente; quem decide é o pedido). Se você quiser que isso seja recusado, é um identificador novo.

### D4. De onde vêm as permissões do pedido

**O que é:** hoje vêm do `project.json` (`store.rs:928`). O C2 as traz pergunta a pergunta.
**Analogia:** a autorização vem escrita em cada pedido, não num cartaz na parede do setor.
- **A (recomendada).** As três rotas de pergunta (`/api/ask`, `/api/gathered-question`, `/api/continue`) recebem `answer_permissions`; **ausente, todas `false`** (o padrão do contrato v0, `delivery-v0.schema.json:371-373`); um campo desconhecido ou não booleano é `INVALID_REQUEST`. O servidor para de ler `allow_inference`, `allow_hypothesis` e `allow_patch` do projeto (saem do `Settings`), e a página manda, em cada pergunta, as do modo escolhido (Localizar: nada; Melhorar: hipótese e edits), sem guardá-las no projeto.
- B. Ausente é recusa (`INVALID_REQUEST`): obriga todo cliente a dizer; a página manda sempre, então só muda para outros clientes.
- C. Ausente cai no projeto: mantém duas fontes, o que a RD-20 tira.

### D5. A conferência na hora de entregar (C4)

**O que é:** a query que a página mostra e copia não é reconferida.
**Analogia:** o caixa confere a nota na hora de entregar, não só quando ela foi impressa.
- **A (recomendada).** Uma rota nova só de leitura, `GET /api/query?key&run&turn`, roda o `verify_for_send` e devolve a query conferida, ou a recusa (`{"error": …}`, a mesma da colagem). O `/api/turns` deixa de levar o texto da query (leva só se ela existe); a página pede a query à rota nova ao abrir a pergunta e ao copiar. Custo: uma reconferência por pergunta aberta.
- B. O `/api/turns` reconfere cada pergunta antes de mostrar: a lista inteira paga uma reconferência por pergunta (o `prepare::verify` refaz a preparação, e a edition é carregada para cada uma) a cada atualização da lista.
- C. Reconferir só no clique de "Copiar query": o texto mostrado na tela continua sem conferência.

### D6. A forma do resultado do portão

**O que é:** hoje o `check.json` tem `report.issues[]` (`{claim_id, code, details?}`, os ids do catálogo desde o passo 2) e `resolutions[]` (códigos em minúsculas).
**Analogia:** duas listas do mesmo relatório escritas no mesmo formulário, para quem lê não precisar de dois manuais.
- **A (recomendada).** As duas listas na forma das entradas do catálogo (`{id, kind, message, details}`, a de `Notice::to_json`, `catalog.rs:269-279`, a mesma das respostas de erro): `report.refusals` (no lugar de `report.issues`; `details.claim_id` e, na permissão, `details.permission`) e `adjustments` (no lugar de `resolutions`; `details` com `claim_id`, `evidence_id`, `start_line`, `end_line` e `original` quando a correção moveu as linhas). O CLI dá o mesmo relatório.
- B. Só os ajustes mudam (para `adjustments`, na forma do catálogo); `report.issues` fica como está: muda menos a página, mas o relatório fica com duas formas.
- C. Só os códigos passam a maiúsculas, nos campos de hoje.
Nos dois casos (A, B), os 14 `check.json` antigos da `.studio` ficam como estão; a página mostra os antigos pelo campo antigo, só para exibir (ou deixa de mostrá-los; diga se prefere).

### D7. As respostas reais gravadas nos testes

**O que é:** `world-chain-sonnet.txt`, `camera-studio-sonnet.txt` e a resposta de `experiments/` estão no formato de hoje.
**Analogia:** a carta antiga fica no arquivo como chegou; para usá-la no sistema novo, faz-se uma transcrição, anotando que é transcrição.
- **A (recomendada).** Os arquivos ficam como foram gravados (o que o modelo escreveu). Os testes os convertem em memória por uma função de teste com a mesma regra do `conferir-answer-v0.js` (`LACUNA` → o nome da D1; entram `answer_schema`, `model {name: "sonnet", version: "not-recorded"}` e as permissões do contexto), e um teste novo confere que o original é recusado com `INVALID_RESPONSE_SCHEMA`.
- B. Regravar os arquivos convertidos: perde o registro do que o modelo escreveu.

### D8. Apagar uma pergunta

**O que é:** "imutável" quer dizer "nunca sobrescrito". A página ainda tem "Apagar pergunta" (`DELETE /api/turn`, `store.rs:1272`), com confirmação.
**Analogia:** um livro de registro não deixa apagar uma linha e escrever outra por cima; mas o dono ainda pode jogar fora uma folha inteira, de propósito.
- **A (recomendada).** Fica como está: o C5 trata de sobrescrever; apagar a pergunta inteira é um ato explícito da pessoa, e não refaz nada com o mesmo número (o `last-turn` garante, `store.rs:891-899`).
- B. Apagar passa a mover para uma pasta de descartadas dentro da run.
- C. Apagar sai.

### D9. Instalar um validador para o meta-schema 2020-12

**O que é:** a conferência do item 5 do pedido pede um validador de JSON Schema; não há nenhum nesta máquina, e a regra manda parar antes de instalar.
- **A (recomendada).** O mesmo da documentação 2: `ajv-cli` 5.0.0 e `ajv-formats` 3.0.1 numa pasta temporária (`%TEMP%\passo05c-ajv`), nada global e nada no repositório; rodo `ajv compile` no schema e `ajv validate` com a resposta convertida e os casos negativos; apago a pasta depois.
- B. Fica a conferência parcial desta parada.

### D10. O `patch` (o diff do CLI) fica fora do v0

**O que é:** o `patch` só existe com `allow_patch`, que só o CLI liga; o studio nunca liga (`studio/src/claims.rs:110`, `:225`).
- **A (recomendada).** Fora do `answer-v0`: o contrato tem só `edits`. O Rust segue aceitando `patch` quando o contexto tem `allow_patch` (o CLI), como extensão fora do contrato.
- B. Dentro do v0, opcional.

## 8. O que muda em cada crate (RD-91), previsto

| Crate | Previsto |
|---|---|
| `librarian-core` | nada (os identificadores estão lá) |
| `librarian-llm-engine` | `Response` e `Kind` (D1 a D3); a conferência da permissão declarada; `resolve` com os ids do catálogo; o resultado (D6); o CLI; os testes |
| `librarian-studio` | as rotas de pergunta com `answer_permissions` (D4); `Settings` sem os `allow_*`; a gravação uma vez (C5); o `send.json` com `created` e `declared_model`; a rota da query conferida (D5); `gap_cycle.rs`; a página |
| `librarian-ingest` | a frase do envelope (`envelope.rs:561`), se D1 a levar |
| `librarian-evidence`, `librarian-graph-engine` | nada [leitura: o `keeper` passa os textos das lacunas sem ler o tipo, `evidence/src/keeper.rs:11`] |
| `tools/precisao` | nada |

## 9. Achados

1. **Uma frase para o modelo no núcleo:** `ingest/src/envelope.rs:561` diz "If you need it, answer with a LACUNA." dentro das notas da sugestão (`envelope::notes`, chamadas em `evidence/src/suggestion.rs:37`; vão na resposta da rota, não no registro, teste `store.rs:4205`). É texto para modelo produzido pelo núcleo (RD-38) e usa a palavra que muda. Proposta: no 5c só a palavra (D1); tirar as notas é de outro passo. Registro e pergunto: quer que entre na lista do passo 7 (a entrega)?
2. **O CLI `claims check` não roda o `resolve`** (`llm-engine/src/bin/claims.rs:21`): ele confere a resposta crua, e o studio confere a resposta corrigida (`studio/src/claims.rs:258-259`). A mesma resposta pode passar num e falhar no outro. Proposta: o CLI passa a rodar o `resolve` e a listar os ajustes (é o C3 no outro cliente). Se preferir que o CLI fique cru, digo no relatório da Parada 2.
3. **A RD-20 cita `store.rs:439`, `:448`, `main.rs:344-347` e `llm.rs:89-90`**: os dois últimos saíram no passo 1; os de hoje estão na seção 1. Não edito a RD (decisões registradas não mudam); só registro.

## 10. O que validar

- [docs/plano/contrato/answer-v0.schema.json](../../plano/contrato/answer-v0.schema.json): os 4 campos do topo (`:92-108`), o `kind` com `GAP` (`:79`), o `model` (`:23-32`), as permissões (`:12-22`), o claim sem `patch` (`:73-89`). Se bater com o que você quer, as D1, D2, D3 e D10 estão como recomendado.
- `node docs/reports/passo-05c/dados/conferir-answer-v0.js`: deve sair `10 de 10 casos como esperado; 0 falha(s)` e saída 0.
- [dados/answer-world-chain.v0.json](dados/answer-world-chain.v0.json): a resposta real convertida; os claims `C8` a `C10` com `"kind": "GAP"` e o `model` `"not-recorded"`.
- `docs/plano/00-estado.md:3` e a linha do passo pequeno das baterias: "fechado em 03/12/2026, com o CI verde … `15d4a4a`, run `47241391248`".
- As decisões D1 a D10 (seção 7) e os achados 1 a 3.

## 11. O que o usuário decidiu (03/12/2026)

Parada 1 avaliada pelo usuário. As decisões, como ditas, e o que foi recusado:

| | Decisão | Recusadas |
|---|---|---|
| D1 | A: `GAP` | B (`MISSING`), C (`UNKNOWN`) |
| D2 | A: `"answer_schema": "librarian/answer/v0"` no lugar de `schema_version` | B, C |
| D3 | A, com um acréscimo: o portão calcula as permissões usadas (dos tipos de claim e das edições) e grava as duas no `check.json` (`answer_permissions_declared`, `answer_permissions_used`), sem recusar nada pela diferença e sem identificador novo. Continua recusando com `PERMISSION_NOT_GRANTED` cada claim que usa uma permissão não concedida e cada permissão declarada que o pedido não concedeu. O modelo é gravado como `declared_model`, sem conferir | B, C |
| D4 | A: as três rotas de pergunta recebem `answer_permissions`; ausente é tudo falso; campo errado é `INVALID_REQUEST`; o projeto deixa de ser lido; a página manda as permissões com cada pergunta | B, C |
| D5 | A: `GET /api/query` confere antes de mostrar e de copiar; `/api/turns` deixa de levar o texto | B, C |
| D6 | A: `report.refusals` e `adjustments` na forma de entrada do catálogo; o CLI dá o mesmo relatório. Para os 14 `check.json` antigos da `.studio`, a página deixa de mostrar os ajustes | B, C |
| D7 | A, com uma condição: a conversão em memória usa a mesma regra do `conferir-answer-v0.js`; um teste confere que ela reproduz `dados/answer-world-chain.v0.json` byte a byte; e outro, que a original é recusada com `INVALID_RESPONSE_SCHEMA` | B |
| D8 | A: apagar uma pergunta continua. Nota para a fase dos agentes: rever, porque apagar sem rastro combina mal com auditoria | B, C |
| D9 | A: ajv-cli 5.0.0 e ajv-formats 3.0.1 em `%TEMP%\passo05c-ajv`, nada global e nada no repositório; apagar depois. Conferir também se o `$id` relativo passa no modo estrito; se o ajv reclamar, dizer antes de mudar o `$id` | B |
| D10 | A: o `patch` fica fora do v0; o Rust continua aceitando no CLI como extensão | B |

Achados:

1. A frase "If you need it, answer with a LACUNA." (`envelope.rs:561`) sai inteira; fica a parte da nota que diz o fato. Se estiver em algum arquivo gravado, parar e dizer.
2. O CLI `claims check` passa a rodar o `resolve` e a listar os ajustes, como o studio.
3. Só registrar.

Pedidos a mais para a Parada 2: um teste para a diferença entre as permissões declaradas e as usadas (D3); o resultado do ajv (compile e validate, com os casos negativos); o teste do CLI com uma resposta que só passa depois do `resolve`.
