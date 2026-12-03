# Passo 5a, Parada 2: os formatos gravados, no código

03/12/2026. O que a Parada 1 mapeou e o usuário decidiu (D1 a D8, seção 11 da Parada 1), escrito. **Nada foi commitado; a `.studio` original não foi tocada** (a marca dos 26 fatos foi ensaiada numa cópia; seção 4).

## 0. Resumo

- **Testes:** `cargo test --workspace --locked`, saída 0: **532 passam, 0 falham, 1 ignorado** (557 no passo 4b; seção 6). [verificado]
- **Portão:** **APROVADO**, saída 0, sobre a cópia **marcada** da `.studio`; amostra igual à linha de base, nenhuma chamada mudou de categoria; fontes `b8dae864…` (240 arquivos) (seção 5). [verificado]
- **Baterias:** as 10, uma vez cada, isoladas (`--so`): **945 verificações passam, 0 falham**, 0 novas tentativas por CDN (seção 8). [verificado]
- **Literais (`lits.js`):** 1973 → **1810**; em português 79 → **27**; mistos 145 → **116** (seção 7). [verificado]
- **Formatos:** pacote **3** (`PackageFormat` só tem `V3`, `ingest/src/evidence.rs:33-39`); registro da seleção **3**; registro da sugestão **2**; regras do envelope `envelope-2` (`ingest/src/envelope.rs:19`). [verificado]
- **A `.studio` original** é igual antes e depois de tudo (Healthchecks `d9959019…`, ray tracer `44c30cc5…`, `facts.jsonl` `487d031a…`). [verificado]
- **Marca dos 26 fatos:** o script (`dados/marcar-fatos.js`) foi ensaiado numa cópia, duas vezes (a segunda não acrescenta nada), e os seus 2 casos passam. Aplicar na original só no fechamento. [verificado]

## 1. O que mudou em cada crate (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-core` | O catálogo ganha o selo `FACTS_APPROVED_BY_AGENT` (`catalog.rs:353`), e só ele (D8). As entradas do 11.1 da Parada 1 já estavam lá. `lib.rs`: o fato do contrato leva `seals` (`lib.rs:82`), sem `authorship`. |
| `librarian-evidence` | O pacote só tem o formato 3. `check.rs:108-113` recusa uma marca de formato 1 ou 2 como `mark_format_unknown`, e `:119` recusa um pacote de formato 2 sob marca de formato 3 como `package_unreadable`. O `keeper` não lê execução nem medida (`keeper.rs`). A reprodução da sugestão (H4) refaz a partir da edition apenas (`suggestion.rs`). Saiu o teste `a_function_missing_from_the_coverage_follows_the_kind_of_record`. |
| `librarian-graph-engine` | Os exports legados não têm mais `instructions`, `authorship`, `scope`, `metadata_scope` e `unknowns_scope`. Entram os selos `NO_RELEVANCE_SELECTION` (`evidence_seals`) e `SOURCE_DESCRIBES_CODE_NOT_EXECUTION` (`source.seals`). O `execution_scope` do `test_run` sai (D6). `nature.rs` perde o texto do escopo. |
| `librarian-ingest` | **`prepare.rs`:** o dossiê não tem `statement` nem `authorship`. Os motivos ficam em `composition.fichas[].reasons`, e os diagnósticos viram `FILE_NOT_READ` (D1). O pedido não tem `instructions` nem `accept_diagnostics`.<br>**`evidence.rs`:** a consulta de claims tem `answer_schema` e `answer_permissions` (D2) e não tem `instructions`, `response_schema`, `policy`, `project_instructions` (D3) nem a forma de prosa. Os limites da busca vão para `search_limits`, e o pacote é do formato 3.<br>**`envelope.rs`:** saem `measure`, `coverage` e `limits`; entram `notices` e `seals`; o registro da sugestão passa ao formato 2.<br>**`inventory.rs`:** as descrições das regras vão para o inglês (o `VERSION` fica; achado 5).<br>**`owner.rs`:** o corte do dono com detalhes. |
| `librarian-llm-engine` | `claims.rs`: o contexto leva `answer_permissions` {`edits`, `hypothesis`, `inference`} (`claims.rs:15`, `:48`). `language` sai do contexto de claims (D4 C: fica só no pedido do léxico). Saem `claims/english.rs` e os textos de `location.rs`, `patch.rs` e `text.rs`. |
| `librarian-studio` | **`store.rs`:** sem a medida, a prosa, o formato 1 e as instruções do projeto. Uma pergunta antiga em prosa dá `PROSE_QUESTION_NOT_CHECKED` (`store.rs:1086`).<br>**`facts.rs`:** o selo sai das marcas do acervo (`facts.rs:27`, `:168-172`), e o texto da autoria (antigo `:23`) sai.<br>**`claims.rs`:** as permissões.<br>**`web/index.html`:** saem os blocos da medida e da divergência na vista da evidência; a nota `noMeasure` fica (`index.html:4972`).<br>**`tests/evidence-v1`:** refeito (D5, seção 3.4). |
| `tools/precisao` | Não mudou. |

## 2. As fixtures regravadas, agrupadas como na seção 2.1 da Parada 1 [verificado]

A lista completa, caminho por caminho (HEAD contra a árvore), está em [dados/diff-fixtures.txt](dados/diff-fixtures.txt), feita por [dados/diff-fixtures.js](dados/diff-fixtures.js). Há 558 caminhos que saíram, 208 que entraram e 17 que mudaram de valor.

| # | Arquivo | Saiu | Entrou |
|---|---|---|---|
| 1 | `legacy-v0.1/query-all.json` | `instructions` (4), `evidence.scope`, por seleção `authorship`, `metadata_scope`, `scope`, `unknowns_scope` (3 cada), `source.execution_scope` (1) | `evidence_seals: ["NO_RELEVANCE_SELECTION"]` (3); `source.seals: ["SOURCE_DESCRIBES_CODE_NOT_EXECUTION"]` (1) |
| 2-4 | `selection-all`, `selection-capture`, `selection-code` | os mesmos escopos e a autoria | os mesmos selos; a captura (`test_run`) não tem o selo da fonte |
| — | `legacy-v0.1/dossier.json` | não muda | |
| 5-7 | `compacta.context` / `compacta.query` | `policy.allow_*`, `limits` (5), `name_gaps`, `language`; na consulta, `instructions` (15) e o `response_schema` inteiro | `answer_permissions` {edits false, hypothesis, inference}, `seals: ["NO_RELEVANCE_SELECTION"]`, `search_limits` (4), `answer_schema: "librarian/answer/v0"` |
| — | `compacta.request.json` | não muda | |
| 8 | `congelada.query.json` | `authorship`, `metadata_scope`, `scope`, `unknowns_scope`, `statement`, `source.execution_scope`, `context.numbering`, `instructions` (4); os 5 `evidence_unknowns` | `evidence_seals`, `evidence_search_limits` (4), `evidence_unknowns: []`, `source.seals` |
| 9-11 | `fatos.request` / `context` / `query` | `instructions` (pedido), `reviewed_facts[].authorship`, `project_instructions`, `allow_edits`, `limits` (10), `instructions` (18, entre elas "evidence.reviewed_facts são afirmações… revisadas e aprovadas por uma pessoa"), `response_schema` | `reviewed_facts[].seals: ["FACTS_APPROVED_BY_AGENT"]`; `answer_permissions` (edits true); `seals: ["NO_RELEVANCE_SELECTION", "WRITTEN_NAMES_ONLY"]`; `search_limits` (6); `unknowns: ["Uma nota."]` (achado 14) |
| 12-14 | `simples.context` / `query` | como o `compacta` | como o `compacta`; o 1º limite é o do passo da cadeia |
| 15 | `suggestion-record.golden.json` | `measure.read_status`, `output.measured`, `output.coverage`, `output.limits` (4) | `output.notices: [BEHAVIOR_NOT_EXTRACTED]`, `output.seals: ["WRITTEN_NAMES_ONLY"]`; **mudam** `format_version` 1→2, `rules_version` envelope-1→envelope-2, o `sha256` das regras e as 12 descrições (inglês) |
| 16-18 | `prepare-camera/dossier.json`, `prepare-camera/query.json`, `prepare-camera-numbered/query.json` | `facts[].authorship` e `statement` (2), `unknowns` (6), `instructions` (2), os escopos; `contexts[].numbering` (2, numerada) | `notices` `FILE_NOT_READ` ×2 com `details` {code, message, path} (D1); `search_limits` (4); `unknowns: []`; selos |
| 19-20 | `prepare-request.json`, `prepare-request-numbered.json` | `instructions` (2), `accept_diagnostics` | — |
| 21 | `camera-context.json` (achado 2: fora da 2.1) | `policy.allow_*` | `answer_permissions` |
| 22-23 | `camera-studio-context.json`, `world-chain-context.json` | `policy`, `limits` (5 / 10, com os 4 em português), `project_instructions` (10 / 17), `name_gaps` | `answer_permissions`, `seals`, `search_limits` (4 / 6); no mundo, `notices` com o corte do dono (`details.limit`) |
| 24-… | `studio/tests/evidence-v1/**` | o run `project-a7507800/runs/20261111-145426` (46 arquivos, com as 2 execuções) | o run `project-26292-0/runs/20261203-044252`, refeito pelo código do 5a (seção 3.4) |

**Não mudaram:** as fixtures de busca, `ingest/tests/fixtures/v1/graph-v2.json`, `world-chain-sonnet.txt`, `studio/src/fixtures/rodada*.json`, os `*.request.json` que não estão acima e **as fixtures do portão** (`tools/precisao/fixtures/`: `git status` não lista nada em `tools/`). [verificado]

## 3. Os testes do `store.rs`

### 3.1 Os 29 da seção 2.3: sai ou encolhe, e por quê [verificado: nomes do HEAD contra a árvore]

**Saem (13).** Só conferiam a medida, a prosa ou o formato 1. O 5a tira esses três dos formatos gravados, e não sobra asserção que valha:

| Teste (linha no HEAD) | Por quê |
|---|---|
| `a_suggestion_tells_counted_without_running_from_no_coverage_and_selects_the_same` (`:3312`) | a cobertura da medida saiu da sugestão (o item não tem `coverage_state`) |
| `a_record_says_the_measure_it_used_and_tells_none_from_unreadable` (`:4393`) | o registro não tem `measure` |
| `with_a_measure_the_record_names_the_execution_used_and_the_hash_of_its_bytes` (`:4417`) | idem |
| `the_hash_recorded_is_of_the_bytes_the_measure_was_read_from` (`:4611`) | idem |
| `a_measure_changed_after_it_was_read_is_never_answered_and_never_given_the_new_hash` (`:4633`) | idem |
| `with_two_measures_the_reading_is_the_one_the_current_rule_picks` (`:4701`) | a sugestão não escolhe medida |
| `the_measure_at_the_question_is_the_one_read_then_or_says_there_was_none_or_it_could_not_be_read` (`:5169`) | o pacote não tem `measure.at_question` |
| `the_projects_instructions_are_those_the_query_carries_or_there_are_none` (`:5212`) | as instruções do projeto saíram (D3) |
| `a_question_whose_selection_rested_on_an_earlier_measure_records_that_it_diverges_and_is_still_sent` (`:7497`) | a divergência é da medida |
| `each_state_of_the_comparison_comes_from_a_real_question_and_is_made_again_by_h3` (`:7523`) | idem |
| `a_format_2_divergence_changed_consistently_is_refused_and_one_changed_to_agree_is_made_again` (`:7566`) | idem; o formato 2 é recusado como `mark_format_unknown` (seção 3.2) |
| `a_format_1_package_written_before_format_2_passes_h1_to_h3_as_it_was_and_keeps_its_bytes` (`:7623`) | o `evidence-v1` refeito (D5); fica no seu lugar `the_recorded_store_passes_h1_to_h4_as_it_was_and_keeps_its_bytes` (`store.rs:7006`) |
| `a_format_1_package_is_made_again_by_its_own_rule_and_not_read_as_format_2` (`:7653`) | não há regra do formato 1 |

Saíram também 3 testes que **não** estavam na lista dos 29, porque só conferiam a leitura da medida: `a_measure_that_is_gone_or_unreadable_by_the_check_is_not_answered`, `the_states_of_a_reading_give_the_states_of_the_record` e `instructions_the_query_does_not_carry_are_not_taken_for_its_own`. Saíram com eles os auxiliares `two_versions`, `calls_of`, `later_measure` e `selected_question`. **Ao todo, o `store.rs` vai de 166 para 151 testes** (−16 +1).

**Encolhem (16).** Perdem só as asserções da medida, da prosa ou do formato 1; o resto fica:

| Teste (linha agora) | O que mudou |
|---|---|
| `open_generate_and_ask_light_the_graph_and_prepare_a_numbered_query` (`store.rs:2000`) | lê a consulta numerada do bundle; a pergunta agora confere, e um bundle editado é recusado |
| `claims_questions_derive_a_checked_context_and_pasted_answers_are_checked` (`:2064`) | sem o bloco de prosa; os limites vêm de `evidence.search_limits`; a edição do contexto usa `"hypothesis"` |
| `chain_steps_carry_checked_locations_and_current_reviewed_facts_never_the_text` (`:2274`) | o fato revisto não tem autoria nem selo; a consulta não tem instruções; sem a parte de prosa |
| `each_kind_of_zero_has_its_own_evidence` (`:3948`) | sem a parte da sugestão (a cobertura) |
| `with_a_hundred_measures_the_reading_names_the_one_that_started_last` (`:4515`) | renomeado; sem a parte da sugestão; a leitura da execução ainda é testada |
| `a_question_asked_gets_its_package_in_claims` (`:4659`) | renomeado; `V3`, `format_version` 3, sem medida |
| `a_gathered_question_tells_its_origin_and_names_its_checked_selection` (`:4730`) | `V3`; sem a base da medida da seleção |
| `a_stored_package_is_the_one_its_inputs_give_and_says_what_its_files_say` (`:4927`) | uma forma só; 12 alterações |
| `h1_a_package_agrees_with_its_mark_and_with_the_files_of_its_turn` (`:5147`) | só claims, mais os casos do formato 3 (seção 3.2) |
| `h1_an_older_question_keeps_its_checks_and_a_stripped_one_looks_older` (`:5244`) | mais uma pergunta antiga em prosa: `PROSE_QUESTION_NOT_CHECKED` (`:5268`) |
| `h2_units_come_again_from_the_editions_snapshots` (`:5276`) | só claims |
| `each_part_a_package_binds_is_checked_on_its_own` (`:5594`) | sem o caso de prosa |
| `the_selection_record_is_checked_before_a_send_and_made_again` (`:5942`) | sem a base da medida: seleção ausente dá `selection_record_not_named` |
| `h4_tells_each_reason_a_suggestion_cannot_be_made_again_and_never_simulates_one` (`:6626`) | sem os casos da execução; um registro de sugestão do formato 1 dá `RulesVersionDiffers` |
| `evidence_shows_what_was_recorded_with_each_question_and_what_is_checked_now` (`:6781`) | sem a medida e a divergência |
| `evidence_tells_each_h4_reason_and_never_as_a_failure_of_the_package` (`:6861`) | sem as razões da execução |

Os outros testes do `store.rs` que mudaram fora dos 29, pelos formatos: `approved_facts_pass_every_gate…` (`:2165`, com a marca: seção 4), `profile_seeds_settings_and_criteria…` (`:2417`, sem instruções), `allow_patch_is_fixed…` (`:2371`, `answer_permissions.edits`), `with_no_measure_a_function_has_no_coverage…` (`:3198`, sem `coverage_state`), `every_field_of_every_claims_query…` (`:4680`), `since_step_1_a_new_question_and_a_new_suggestion_read_no_measure` (`:4798`), `h2_follows_lines_v1_in_claims` (`:5346`, era "in each representation"), `h3_the_current_code_makes_the_same_package_and_query_again` (`:5380`), `what_the_question_was_made_with_is_kept_and_not_read_again` (`:5634`, as permissões), os de seleção (`:5847-6042`, formato 3) e os de registro da sugestão.

### 3.2 O H1 a H3 no formato 3: onde está cada equivalente [verificado: teste e código]

| Antes (formato 1 ou 2) | Agora (formato 3) | Teste | Código |
|---|---|---|---|
| A marca diz o formato, e o pacote é desse formato | Uma marca do formato 1 ou 2 é `mark_format_unknown`; outro número também (`4`) | `store.rs:5198`, `:5202`, `:5203` | `evidence/src/check.rs:108-113` |
| Pacote do formato 2 lido como formato 2 | Pacote do formato 2 sob marca do formato 3: `package_unreadable` (o tipo só aceita `V3`) | `store.rs:5208` | `check.rs:119` |
| O campo `measure` era do pacote | O campo da medida de antes, num pacote marcado de novo: recusa `integrity: package_…` (o teste só fixa o prefixo) | `store.rs:5209` | `check.rs:119` |
| `mark_format_differs` | **Inalcançável**: só existe `V3` (achado 15) | — | `check.rs:125-127` |
| A representação (claims ou prosa) conferida | A representação trocada para `"prose"`: `integrity: representation` | `store.rs:5181` | `store.rs`, H1 |
| H1 de uma pergunta antiga em prosa | `PROSE_QUESTION_NOT_CHECKED` (recusa) | `store.rs:5268` | `store.rs:1086` |
| H2 pelas `lines-v1` em cada representação | Só em claims | `store.rs:5346` | — |
| H3 refaz o pacote e a consulta | A consulta religada com `SOURCE_DESCRIBES_CODE_NOT_EXECUTION` trocado por `OTHER_SEAL`: H1 e H2 passam, H3 recusa `rebuild:` | `store.rs:5414` | — |
| H1 a H3 do formato 1 gravado (`format_1_store`) | O `evidence-v1` refeito passa H1 a H4 como foi gravado e guarda os bytes (hashes fixados) | `store.rs:7006` (`recorded_store`, `:6986`) | — |

### 3.3 Os outros testes que saíram ou mudaram de nome [verificado]

- **`ingest/tests/agnostic.rs`, de 106 para 95.**
  - Saem os da prosa e da comparação das medidas: `a_field_of_the_prose_form…`, `a_package_names_a_selection_with_the_measure…`, `a_package_of_format_2_is_written…`, `each_field_of_the_prose_form…`, `h1_refuses_a_comparison…`, `in_prose_the_requests_own_instructions…`, `prose_keeps_the_lines…`, `prose_windows_are_the_lines…`, `the_comparison_is_written…`, `the_states_of_a_measure…`, `the_two_measures_compared…` e `what_varies_by_ficha_is_outside_the_hash_of_the_contract`.
  - Trocam de nome (o mesmo assunto, no formato novo):

    | Antes | Agora |
    |---|---|
    | `a4_…u1_to_u6_in_both_forms…` | `a4_…u1_to_u5_in_every_line_form…` |
    | `a_query_of_neither_shape_is_refused` | `a_query_without_its_evidence_is_refused` |
    | `an_edition_with_diagnostics_says_so_in_a_limit…` | `…_by_a_catalog_entry_and_no_limit` |
    | `each_of_the_fifteen_optional_fields…` | `…fourteen…` |
    | `the_fixed_contract_and_the_projects_instructions…` | `…_permissions…` |

  - Entra `the_catalog_entries_seals_and_limits_of_the_claims_form_have_their_class_and_origin`.
- **`ingest/tests/prepare.rs`:** `defaults_keep_graph_engine_instructions` vira `the_query_carries_no_instructions_and_names_its_whole_evidence_by_seals`.
- **`ingest/tests/python.rs`:** entra `every_field_a_python_method_reads_is_a_gap_its_reader_cannot_settle` (`python.rs:226`; D1, critério 2).
- **`llm-engine/tests/claims.rs`:** troca de nome em dois testes:
  - `limits_and_project_instructions…` vira `notices_seals_and_limits_are_added_only_when_present`;
  - `the_response_schema_follows_the_policy` vira `the_query_names_the_answer_schema_and_carries_the_permissions`.
- **`evidence/tests/independence.rs`:** o teste do H4 vira `h4_makes_the_suggestion_of_a_selection_again_from_the_edition_alone`, que espera `Reproduced`: a sugestão não lê medida.
- **`evidence/src/suggestion.rs`:** sai `a_function_missing_from_the_coverage_follows_the_kind_of_record`.
- **`studio/src/facts.rs`:** entra `a_mark_gives_one_seal_to_its_fact_and_none_to_an_id_never_promoted` (`facts.rs:285-296`).
- **Os que mudaram só as asserções:**
  - `ingest/tests/g6d.rs`: o dossiê sem frase. Ficam os motivos da ficha (`OwnerType` [20], `FieldWriter` ["transform"] [25], `Called` "impl Camera::ray" [33]) e o aviso `FIELD_WRITE_RECEIVER_UNKNOWN` com `count` 2.
  - `ingest/tests/dono_2_3b.rs`: a ligação pela busca (`owner_context.added`: relação, resolução, linha; achado 18).
  - Também mudaram `envelope.rs`, `legacy_exports.rs`, `content.rs` e `public_pipeline.rs`.

**Conta:** 557 − 16 + 1 (store) − 12 + 1 (agnostic) − 1 (suggestion.rs) + 1 (python) + 1 (facts) = **532**. [verificado: igual à soma do `cargo test`]

### 3.4 O `evidence-v1` (D5) [verificado]

- O antigo, guardado antes de trocar e conferido igual ao do repositório: `C:\Users\beatl\librarian-gabaritos\passo-05a\evidence-v1-antigo\`.
- O novo foi feito pelo código do 5a, num teste temporário que já saiu. É um run `20261203-044252` com:
  - os mesmos 4 snapshots da edition;
  - `origin.json` e `commands.jsonl`;
  - a pergunta 01 (com seleção) e a 02 (sem);
  - a sugestão `676aa7df…`;
  - **sem execuções**.
- Manifesto: saem `divergent` e `old_code.*` (as conferências e a medida de antes); entram `packages` {01 `e488d917…`, 02 `74933c15…`}, `selected: "01"`, `suggestion`, e mudam `key` e `run`.
- Os mesmos hashes estão fixados em `store.rs` (teste `:7006`) e em `evidence/tests/independence.rs` (`PINNED`).

## 4. Os 26 fatos: a marca (D7, D8) [verificado]

- **O script:** [dados/marcar-fatos.js](dados/marcar-fatos.js).
  - Acrescenta uma linha por fato, `{"format_version":1,"event":"approved_by_agent","id":"F…","basis":"RD-65","marked":"<carimbo>"}`, no fim do `facts.jsonl`; não reescreve nada. Ele confere isso: os bytes de antes são o começo dos de depois.
  - Recusa, sem escrever nada:
    - um id que não é fato promovido;
    - um id revogado;
    - a `.studio` do repositório sem `--original` (conferido: saída 2).
  - Grava `<.studio>/migracoes/<carimbo>-marcas.json` com o hash do `facts.jsonl` e o de cada projeto (o mesmo hash do portão), antes e depois, e os ids marcados e os já marcados.
- **Os 2 casos:** [dados/testar-marcar-fatos.js](dados/testar-marcar-fatos.js), numa `.studio` feita na hora. Saída 0:
  - um id inexistente (`F9`) e um revogado (`F2`) dão a saída 1, com o arquivo igual e sem registro;
  - marcar duas vezes acrescenta só na primeira.
- **O ensaio numa cópia da `.studio`** (`scratchpad/studio-marcada`):
  - Primeira vez: 26 marcados.
    - `facts.jsonl`: `487d031a67db…` → `0b2c4af5e5d6…` (26 → 52 linhas).
    - Healthchecks: `d9959019…` → `e4a12d61…` (933 arquivos).
    - Ray tracer igual (`44c30cc5…`).
  - Segunda vez: 0 marcados, 26 já marcados; os hashes não mudam.
  - **O hash de depois na original será outro**, porque o carimbo `marked` é a hora da marca. A referência nova para o `00-estado.md` e o `CLAUDE.md` é a que o registro da migração na original der, no fechamento.
- **Os 4 backups** (seção 3.1 da Parada 1) ficam sem a marca, anotados "antes da migração".
- **O lado do selo:**
  - `facts.rs:168-172` dá `FACTS_APPROVED_BY_AGENT` só a um fato que uma marca nomeia; uma marca repetida é um selo só (`facts.rs:295`).
  - O teste do acervo (`store.rs:2165`, asserção em `:2213`) marca F1 duas vezes e F9, que não existe. Sai 1 fato com o selo, e o acervo é restaurado no fim.
  - Sem a marca, o fato sai sem selo nenhum (D8). `REVIEWED_BY_PERSON` fica para o passo 6.
- **O portão continua achando a linha `promoted`**, que vem antes das marcas (`portao.js:310`): os fatos no portão sobre a cópia marcada, na seção 5.

## 5. O portão de precisão

`node tools/precisao/portao.js --studio <cópia marcada> --base tools/precisao/linha-de-base.json --saida <pasta>`, sobre `scratchpad/studio-marcada` (a cópia da seção 4, com as 26 marcas). O relatório inteiro está em [dados/portao-parada-2.txt](dados/portao-parada-2.txt). [verificado]

- **O binário** foi compilado agora. **Fontes `b8dae864afb9…`, com 240 arquivos** (eram `6b761a46…` e 245 no passo 4b): o 5a mudou fontes e tirou arquivos, entre eles `claims/english.rs`.
- **Saída 0, APROVADO** contra a linha de base, sem `--previsao`.
- **A amostra é igual à linha de base:**

  | Projeto | correta | link_falso | candidatos_falsos | ambígua | sem candidato | fora certa |
  |---|---|---|---|---|---|---|
  | Python | 89 | 0 | 16 | 15 | 40 | 11 |
  | Rust | 52 | 0 | 1 | 2 | 10 | 5 |

- **Nenhuma chamada da amostra mudou de categoria.** As listas "classificação do passo 4 contra a anterior" e "DEC-40 contra a anterior" são as seções fixas de comparação de regras, as mesmas do passo 4b.
- **A auditoria dos fatos F1 a F26 é igual à linha de base:** 15 não dependem, 7 corretos, 3 suspeitos, 1 errado, 0 não encontrados. O portão achou os 26 pela linha `promoted`, com as marcas depois.
- **A invariante do `used_by`:** 0 exceções nos dois projetos (2156/2156 no Healthchecks e 717/717 no ray tracer).
- **As `occKey`:** 0 colisões.
- **As editions antigas:** `verify-graph` ok, com os arquivos iguais.
- **A `.studio` medida** (a cópia marcada) não mudou durante a medição: Healthchecks `e4a12d6157a0…`, ray tracer `44c30cc5b50d…`.

**A linha de base não foi regravada.** As contagens não mudaram; mudariam só registros: o hash das fontes e o `studio_original`, que o portão só compara antes e depois da própria medição (`portao.js:388`, `:552-556`). Fica para o fechamento, com a sua aprovação.

## 6. Os testes [verificado]

`cargo test --workspace --locked`: **saída 0; 532 passam, 0 falham, 1 ignorado** (557 no passo 4b; a conta está na seção 3.3).

**Avisos do binário do studio: 79 no HEAD → 96 agora** (`cargo check --release`, dos dois lados) [verificado]. Os 17 novos são todos de código sem chamador:
- em `instrument.rs`: `LANGUAGE`, `NO_COVERAGE_LIMIT`, `NO_PASSES_LIMIT`, `SHARED_LINE`, `body_brace`, `by_calls`, `calls_by_symbol`, `count_kind`, `coverage`, `holder`, `hotspots`, `planned_lines`, `shared_series`, `zero_of`, `Tally` e `Tally::add`;
- em `execution.rs`: `ReadExecution`.

Eram a leitura da medida, que desde o passo 1 só a sugestão fazia (RD-81). Ficam compilados, como o Medir (RD-27); não os apaguei (achado 4).

## 7. Os literais em português (`docs/reports/passo-02/dados/lits.js`) [verificado]

| | Antes (passo 4b) | Agora |
|---|---|---|
| Literais | 1973 | **1810** |
| Texto | 719 | 625 |
| Em português | 79 | **27** |
| Mistos | 145 | **116** |

**Os 27 que ficam em português:**
- `studio/src/instrument.rs` (13), `execution.rs` (1) e `lexicon.rs` (8): código congelado ou sem rota (RD-27, RD-81).
- `studio/src/main.rs:263` e `:269`: duas funções `#[cfg(test)]`. O `lits.js` só corta um `mod` de teste, não uma função solta.
- `graph-engine/src/graph_engine.rs:372-374`: os prefixos do cabeçalho do relatório de execução (`Início UTC: `, `Código de término: `). São o formato lido de um arquivo, não uma mensagem [leitura].
- `graph-engine/src/graph_engine.rs:482`: o `basis` da `execution_validation` do export legado. Ainda é texto em português no back-end (**achado 21**).

**Os mistos que caíram:** `prepare.rs` (−6), `claims/english.rs` (−13, o arquivo saiu), `claims.rs` (−2) e um em cada um destes: `bundle.rs`, `envelope.rs`, `edits.rs`, `patch.rs`, `text.rs`, `studio/claims.rs`, `facts.rs`.

## 8. As baterias de tela

Rodei `node tools/precisao/telas.js --so <nome>`, uma bateria por vez, depois do binário de release do portão. A saída está em [dados/telas-parada-2.txt](dados/telas-parada-2.txt). [verificado]

| Bateria | Verificações | Passam | Tempo |
|---|---|---|---|
| 2.1 | 51 | 51 | 23 s |
| 2.2 | 56 | 56 | 29 s |
| 2.3 | 84 | 84 | 39 s |
| 2.3b | 102 | 102 | 55 s |
| 2.4a | 88 | 88 | 38 s |
| 2.4c | 193 | 193 | 260 s |
| 2.4d-0 | 240 | 240 | 277 s |
| 2.4d | 71 | 71 | 56 s |
| g3 | 14 | 14 | 5 s |
| tela-estado | 46 | 46 | 7 s |
| **Total** | **945** | **945** | |

- A linha "pulada" da `tela-estado` é a parte B, que a bateria exige pulada (`telas.js:26`).
- As baterias rodam sobre cópias da `.studio` **original**, sem as marcas: elas não usam os fatos.
- **Nenhuma bateria cita os blocos tirados da vista da evidência** [verificado por grep do nome das cadeias e das classes nos `tela-*.js`]. O método não pega uma verificação que leia o texto da tela sem citar a chave.

## 9. Achados (acumulados desde a Parada 1)

1. **`NUMBERING_SCOPE`** saiu, mas não estava na tabela 2.2.
2. **`camera-context.json`** mudou (`answer_permissions`) e não estava na lista 2.1.
3. **`ITEM_LIMIT`** não leva detalhes.
4. **Os avisos de código sem uso do studio** sobem de 79 para 96 (seção 6).
5. **`inventory::VERSION`** ficou `operation-inventory-v1`, embora as descrições das regras tenham mudado. A mudança aparece no `sha256` das regras e no `rules_version` do envelope.
6. **As perguntas antigas da `.studio`:**
   - H1 recusa as perguntas antigas (formato 1 ou 2): `mark_format_unknown`.
   - As 2 sugestões dão `RulesVersionDiffers`.
   - É o que o D5 escolheu; a tela mostra a recusa.
7. **`selection_sent`** saiu da origem.
8. **As fixtures do `llm-engine`** foram convertidas à mão.
9. **"Python" no texto:**
   - O texto do envelope citava o Python e foi corrigido (cerca B11).
   - Ainda citam o Python a mensagem `FIELD_WRITE_NOT_DISTINGUISHED` (`catalog.rs:76`, "The Python reader…") e a cadeia de `index.html`.
10. **A proveniência** é só de claims.
11. **`ExcerptHashForm`** não é alcançável pelo `check`.
12. **A conferência da base da seleção** saiu: uma seleção ausente dá `selection_record_not_named`.
13. **`evidence_unknowns: []`** aparece na consulta preparada.
14. **"Uma nota."** fica em português no `unknowns` do contexto dos fatos (fixture `fatos.*`). É dado da fixture, não texto do núcleo.
15. **`mark_format_differs`** ficou inalcançável (`check.rs:125`).
16. **A vista da evidência** lia `p.measure` (quebraria no formato 3) e foi corrigida.
17. **A resposta da sugestão:**
    - mantém `measured` (sempre `false`), porque a página o usa para a nota `noMeasure`;
    - não tem mais `coverage_state`.
18. **As asserções de frase** do `g6d` e do `dono_2_3b` viraram dados. A frase antiga do dono juntava a resolução `scope` em "única na edition"; o dado diz `scope`.
19. **`english.rs`** já estava no índice como apagado, de antes desta sessão; ficou assim.
20. **Os testes** vão de 557 para 532 (seção 3.3).
21. **(novo)** `graph_engine.rs:482`: o `basis` em português no export legado (seção 7).
22. **(novo) As quebras de linha das fixtures `evidence-fixtures/*.json`:**
    - Foram regravadas com LF.
    - O `git` avisa "LF will be replaced by CRLF" (o `core.autocrlf` desta máquina).
    - Os testes passam com LF, que é como estão agora; com CRLF não conferi.
23. **(novo) A fixture `fatos.request.json`** leva o selo `FACTS_APPROVED_BY_AGENT` no fato inventado: a entrada do `prepare` já vem com o selo que o studio daria a um fato marcado.

## 10. O que validar

1. **Os formatos:**
   - `ingest/src/evidence.rs:33-39`: só `V3`.
   - `evidence/src/check.rs:108-119`: as duas recusas.
   - `ingest/src/envelope.rs:19`: `envelope-2`.
2. **A consulta de claims (D2):**
   - `ingest/src/evidence.rs:1451-1459`: `answer_permissions` e `answer_schema` classificados;
   - fixture `compacta.query.json`, sem `instructions` e sem `response_schema`.
3. **D1:**
   - `FILE_NOT_READ` em `prepare-camera/dossier.json` (`notices`);
   - o teste `python.rs:226`;
   - o Check.ping real, 10 lacunas `FIELD_WRITE_NOT_DISTINGUISHED` com `status`, conferido numa cópia da edition do Healthchecks.
4. **D8** (corrigido na seção 11):
   - `studio/src/facts.rs:168-172` e o teste `:285-296`;
   - `store.rs:2213`: o caminho da `/api/facts` (`store.facts()`), não o do contexto de claims;
   - o caminho da cadeia e do contexto de claims: `store.rs:788-797` (`reviewed_about` lê o mesmo `facts()` e copia o `seals`) e `studio/src/claims.rs:92`; o teste do fato marcado está em `store.rs:2334` (consulta) e `:2336` (contexto).
5. **D7:** o script e o teste dele (seção 4). Leia o `marcar-fatos.js` antes do fechamento: é ele que vai rodar na original.
6. **D5:** o manifesto e os hashes novos (seção 3.4) e o teste `store.rs:7006`.
7. **A tabela 3.1:** se algum dos que saíram devia ter ficado.
8. **Os achados 4, 5, 21 e 22** pedem decisão:
   - os avisos sem uso;
   - o `VERSION` do inventário;
   - o `basis` em português;
   - as quebras de linha.

**O fechamento**, só depois do "validado":
1. Rodar o script na `.studio` original, com o backup e o registro em `.studio/migracoes/`.
2. Gravar a referência nova do hash.
3. Atualizar o `00-estado.md`.
4. Fazer o commit.

## 11. Adendo (03/12/2026): D9 a D12, os aceitos e os pedidos 1 a 6

Nada foi commitado; a `.studio` original continua igual (Healthchecks `d9959019…`, ray tracer `44c30cc5…`, `facts.jsonl` `487d031a…`, conferido depois de tudo). [verificado]

### 11.1 As contagens

| O quê | Resultado |
|---|---|
| `cargo test --workspace --locked` no repositório | saída 0; **532 passam, 0 falham, 1 ignorado** (o teste novo do fato marcado entrou dentro de um teste que já existia) [verificado] |
| O mesmo num checkout limpo com `core.autocrlf=true` (D9) | saída 0; **532 / 0 / 1** [verificado] |
| Portão sobre a cópia marcada com o carimbo do fechamento | saída 0, **APROVADO**; fontes `1759215682124e81…` (240 arquivos); amostra igual à linha de base (Python 89/0/16/15/40/11, Rust 52/0/1/2/10/5); nenhuma chamada mudou de categoria; fatos 15/7/3/1/0; `used_by` 0 exceções; a `.studio` medida não mudou (Healthchecks `cbf718d99cc6…`, o hash previsto). Relatório: [dados/portao-parada-2-adendo.txt](dados/portao-parada-2-adendo.txt) [verificado] |
| As 10 baterias, uma vez cada | **944 de 945**: a **2.4a falhou 1 verificação** ("tema claro: o detalhe aparece com o texto do escopo", "linha não desenhada"); as outras 9, sem falha. A 2.4a, rodada mais **5 vezes isolada, passou as 5 (88/88)**. Saída: [dados/telas-parada-2-adendo.txt](dados/telas-parada-2-adendo.txt) [verificado] |
| Avisos do binário do studio | **79**, o mesmo conjunto do HEAD (D10) [verificado] |
| Literais em português (`lits.js`) | 27 → **26** (saiu o `basis`); total 1810 [verificado] |

**A falha da 2.4a** [verificado a falha e as 5 rodadas; a causa é leitura]:
- A verificação procura a linha da ligação no SVG da vista Caminho e não a achou (`tela-24a.js:89`).
- A mesma verificação passou no tema escuro, na mesma abertura, e passou na rodada da Parada 2 e nas 5 seguintes.
- A 2.4a não lê a sugestão nem o inventário: o grep só acha as chaves de texto `inventory.step.*` (`tela-24a.js:154`).
- Leio como instabilidade de desenho (o ELK ainda vem do CDN ao abrir a vista Caminho), não como efeito deste adendo. Não mexi na bateria.

**Quais baterias o D11 e o ITEM_LIMIT podem tocar:** pelo grep de `suggest|envelope|inventory|inventário|ITEM_LIMIT` nos 10 arquivos, a 2.2, a 2.3b, a 2.4a, a 2.4d e a `tela-estado`. O grep não pega uma página que peça a sugestão sem que a bateria cite a palavra. Por isso rodei as 10.

### 11.2 D9: as fixtures em LF [verificado]

- **A regra que já existia:** `-text` por pasta, em `.gitattributes:2` (`llm-engine/tests/fixtures/**`), `:8` (`ingest/tests/fixtures/**`) e `:9` (`graph-engine/tests/fixtures/**`). Com `-text`, o git guarda e devolve os bytes como estão.
- **Entraram, do mesmo jeito,** `.gitattributes:11` (`crates/librarian-ingest/tests/evidence-fixtures/** -text`) e `:12` (`crates/librarian-studio/tests/evidence-v1/** -text`). Antes, as duas pastas não tinham regra: num checkout com `core.autocrlf=true` elas vinham em CRLF.
  - Os testes passavam assim mesmo porque normalizam o CRLF: `agnostic.rs:2131` e `recorded_store` (`store.rs`).
- **Os bytes:** 104 arquivos nas 5 pastas `-text`. Só 3 têm CR, e os 3 já tinham no HEAD:
  - `llm-engine/tests/fixtures/camera-context.json`, CRLF no HEAD (15 CR), que a conversão do 5a manteve;
  - `ingest/tests/fixtures/v1/project/src/unicode.rs` e um snapshot dele na edition, iguais ao HEAD.
  - Conferi contando o byte 13 com node. O `grep $'\r'` do Git Bash não acha CR nem em arquivo CRLF, então não serve para isto.
- **O checkout limpo:**
  1. Montei um commit solto (`d29bdee`) a partir da árvore de trabalho, por um índice temporário. Nenhum ramo e nenhum índice do repositório mudaram, e o commit não está em ramo nenhum.
  2. Abri uma worktree dele com `git -c core.autocrlf=true worktree add --detach`, e lá:
     - os `.rs` vieram em CRLF;
     - as fixtures das 5 pastas vieram com os bytes do índice (`git ls-files --eol`: `i/lf w/lf attr/-text`);
     - `cargo test --workspace --locked` deu 532/0/1.
  3. A worktree foi tirada depois.

### 11.3 D10: os 17 sem chamador [verificado]

- **Onde:** os 16 de `instrument.rs` e o 1 de `execution.rs` ganharam `#[allow(dead_code)]` e o comentário "No caller since step 5a: only the suggestion read the measure, and it reads none now. Kept compiled, not removed (RD-81)" (ex.: `execution.rs:32-33`). Nada foi apagado.
- **A conferência:** `cargo check --release -p librarian-studio --bin librarian_studio`, com a lista de avisos comparada à do HEAD: **79, a mesma lista**.

### 11.4 D11: `operation-inventory-v2` [verificado]

- `inventory.rs:16` passa a `operation-inventory-v2`.
- O H4 compara a versão do registro com a do código (`evidence/src/suggestion.rs:82`): com a versão nova, o registro antigo dá `RulesVersionDiffers`.
- **O que mudou por causa disso:**
  - `ingest/tests/evidence-fixtures/suggestion-record.golden.json`: só `inventory_rules.version`. O hash do golden em `agnostic.rs:2105` passa a `a4d921e4…`.
  - `studio/tests/evidence-v1/**` refeito outra vez, pelo mesmo teste temporário, que saiu depois:
    - `project-11748-0/runs/20261203-095447`;
    - pacote 01 `353d592e…`, 02 `bebc0b79…`;
    - sugestão `9a86e1f3…`, com `operation-inventory-v2`.
  - Os hashes novos ficaram fixados no teste `the_recorded_store_passes_h1_to_h4…` (`store.rs`) e em `evidence/tests/independence.rs:28-30`.
  - As asserções da versão: `ingest/tests/inventory.rs:148` e `store.rs:2714`.
- O manifesto, comparado ao HEAD, está em `dados/diff-fixtures.txt`, regerado.
- **As sugestões antigas da `.studio`** já davam `RulesVersionDiffers` (achado 6) e continuam dando.

### 11.5 D12: o `basis` e os prefixos [verificado]

- **O `basis`** de `graph_engine.rs:482` vai para o inglês: "source.lines: the header before the first empty line; exact text comparison."
  - Mudam com ele as 2 fixtures legadas que o têm: `legacy-v0.1/query-all.json:93` e `selection-all.json:102`.
  - O `legacy_exports.rs:41` compara byte a byte; passa.
- **Os prefixos `Comando: `, `Início UTC: `, `Fim UTC: ` e `Código de término: `** (`graph_engine.rs:371-374`): **nenhum código do repositório escreve esse cabeçalho.**
  - O grep em `crates/`, `tools/`, `examples/` e no resto do repositório (fora `target`, `node_modules` e `.git`) só acha:
    - a leitura em `graph_engine.rs:371-374`;
    - a fixture de entrada `legacy-v0.1/dossier.json:17`;
    - o teste `graph-engine/tests/content.rs:43`;
    - o relatório 09 do mapeamento.
  - O graph-engine só lê as linhas que o **cliente** põe na fonte `test_run` do dossiê e confere que o cabeçalho bate com o registro `execution`. O único exemplo, `examples/maintenance`, não manda registro de execução (`execution: None`, `main.rs:18`).
  - **Ficam como estão.** Motivo: o Librarian lê um texto que vem de fora, e a única instância é a entrada legada congelada (`dossier.json`, que "não muda", seção 2.1 da Parada 1). Trocar os prefixos mudaria o formato que o cliente tem de escrever e essa fixture.
  - **Um ponto para você decidir:** o formato do cabeçalho foi definido pelo próprio Librarian em `1654bea`, mesmo sem nada que o escreva. Se você o vê como contrato do Librarian e não como texto de fora, a troca é um passo à parte, com a fixture de entrada.

### 11.6 Os aceitos [verificado]

- **O fato marcado no contexto de claims:** no `chain_steps_carry…` (`store.rs:2274`), depois do caso sem marca, o teste acrescenta a marca do F1 ao acervo e continua a cadeia. Confere:
  - `FACTS_APPROVED_BY_AGENT` em `query["evidence"]["reviewed_facts"][0]["seals"]` (`store.rs:2334`);
  - o mesmo no `claims/context.json` do turno (`:2336`), sem `authorship`;
  - que a pergunta passa no `verify_for_send`.
  - Depois, restaura o acervo. Passa.
- **`python.rs:250`:** agora é `assert!(!candidates.gaps.iter().any(|g| g.code == "FIELD_WRITER_NOT_FOUND"))`. Passa.
- **A seção 10, item 4:** corrigida. `store.rs:2213` é o caminho da `/api/facts`. O da cadeia e do contexto de claims é `store.rs:788-797` mais `studio/src/claims.rs:92`, com o teste em `:2334-2336`.

### 11.7 Pedido 1: o script da marca com carimbo [verificado]

- **[dados/marcar-fatos.js](dados/marcar-fatos.js):**
  - `--carimbo` obrigatório, em UTC `AAAA-MM-DDTHH:MM:SSZ`, conferido como data válida. Ele é o `marked` de cada linha e o nome do registro (`migracoes/<carimbo>-marcas.json`; com o nome já usado, `-2`, `-3`…). O script não usa hora local.
  - `--ids` obrigatório.
  - **Recusa, sem escrever:**
    - um id repetido;
    - um id não promovido ou revogado;
    - uma lista marcada em parte;
    - a `.studio` do repositório sem `--original`.
  - **Quando nenhum está marcado,** acrescenta e confere que vieram **exatamente** as linhas pedidas, na ordem, com o carimbo; um número diferente é falha.
  - **Quando todos já estão marcados,** não acrescenta nada.
- **[dados/testar-marcar-fatos.js](dados/testar-marcar-fatos.js):** saída 0.
  - 8 recusas sem escrever nada (inexistente, revogado, repetido, sem `--ids`, sem carimbo, sem `Z`, hora local, data impossível);
  - a marca em parte é recusada;
  - a marca repetida não acrescenta;
  - duas cópias com o mesmo carimbo dão os mesmos bytes.
- **O ensaio:** `--carimbo 2026-12-03T12:00:00Z --ids F1,F2,…,F26` (os 26 por extenso), numa cópia nova da `.studio`, e de novo numa segunda cópia.
  - Primeira vez: 26 marcados, pedidos 26. Segunda vez na mesma cópia: 0 marcados, 26 já marcados.
  - A segunda cópia deu os mesmos hashes.
- **Os hashes previstos para o fechamento** (o carimbo é `2026-12-03T12:00:00Z`):

  | | Antes | Depois (previsto) |
  |---|---|---|
  | `projects/healthchecks/facts.jsonl` | `487d031a67db3912664e805967e2bc0f46f74c85053bab481ad46bb04817f538` (26 linhas) | **`57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`** (52 linhas) |
  | projeto `healthchecks` (hash do portão, 933 arquivos) | `d9959019027911653e0f4cb4d49502a1ea4a11f76581afc3fc5f2dd3bff2ea1c` | **`cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3`** |
  | projeto `raytracer` | `44c30cc5…` | `44c30cc5…` (não muda) |

  **No fechamento, se a original não der esses dois hashes, eu paro.**

### 11.8 Pedido 2: o ITEM_LIMIT com `details.limit` [verificado]

- `envelope.rs:491-494`: quando algo ficou de fora pelo limite de itens, a seleção leva **um** aviso `ITEM_LIMIT` com `details.limit` (o `max_items`), como o corte do dono (`prepare.rs:329`). O `left_out` de cada item continua com o código.
- O teste está em `ingest/tests/envelope.rs:313`:
  - com limite 2: um aviso só, `{"id":"ITEM_LIMIT","kind":"cut",…,"details":{"limit":2}}` (`:328`);
  - um corte por orçamento não o põe.
- **Nenhuma fixture mudou por isso:** nenhuma das gravadas tem um corte pelo limite de itens (o `evidence-v1` mudou só pelo D11).

### 11.9 Pedido 3: a sonda do Check.ping real [verificado]

- **Os arquivos:**
  - [dados/sonda-check-ping.rs](dados/sonda-check-ping.rs), a sonda;
  - [dados/sonda-check-ping.sh](dados/sonda-check-ping.sh), o comando;
  - [dados/sonda-check-ping.txt](dados/sonda-check-ping.txt), a saída.
- **O comando:** `bash docs/reports/passo-05a/dados/sonda-check-ping.sh > docs/reports/passo-05a/dados/sonda-check-ping.txt`, na raiz do repositório.
  - Ele copia a edition do Healthchecks de 18/11 (`runs/20261118-061046/edition`, só lida) e confere a cópia com `diff -r`.
  - Põe a sonda em `crates/librarian-ingest/tests/` só enquanto roda, e a tira no fim.
- **A saída:** `Check.ping` em `hc/api/models.py`, com **10 `FIELD_WRITE_NOT_DISTINGUISHED`**: `alert_after`, `code`, `has_confirmation_link`, `last_duration`, `last_ping`, `last_start`, `last_start_rid`, `manual_resume`, `n_pings` e **`status`**. Além disso, 1 `SAME_NAME_CANDIDATES` (`Check.objects.select_for_update().get(id=self.id)`, 7 candidatos).

### 11.10 Pedido 4: o FILE_NOT_READ com erro de sintaxe [verificado]

O teste já existe, em dois lugares, os dois com erro de sintaxe de verdade. Não escrevi outro.
- **`ingest/tests/python.rs:152`** (`python_methods_are_searched_and_prepared_like_rust`):
  - O projeto sintético tem `pkg/broken.py` com `def broken(:\n    pass\n` (`python.rs:55`), lido pelo parser de verdade (`generate`).
  - O `prepare` termina (`python.rs:185`, `unwrap`), e o dossiê traz um `FILE_NOT_READ` com `details.path = "pkg/broken.py"` e o `code` e a `message` do diagnóstico, que não é vazio (`:192-201`).
- **`ingest/tests/prepare.rs:125`** (`refuses_incomplete_editions…`):
  - A edition fixa tem 2 arquivos não lidos:
    - `project/src/broken.rs` = `fn broken( {` (`rust_parse_error`, "cannot parse string into token stream");
    - `src/invalid.rs`, com um byte inválido em UTF-8.
  - O `prepare` termina, e cada um vira um `FILE_NOT_READ` com o caminho, o código e a mensagem (`prepare.rs:128-139`).
  - Aqui o diagnóstico vem da edition gravada; no `python.rs` ele sai do parser na hora.

### 11.11 Pedido 5: a Parada 1 [verificado]

- **A numeração:**
  - a divisão é a RD-147 (`parada-1.md:225`, "## Divisão (RD-147)");
  - as do passo, "RD-148 em diante" (`parada-1.md:217`, na linha do 5a);
  - `parada-1.md:407` registra a correção.
  - RD-145 e RD-146 não aparecem em `docs/plano/` nem nos relatórios do passo (grep); a numeração é a que você deu.
- **A seção 3.2:**
  - não tem "(pessoa)" (o grep não acha nada nem na Parada 1 nem na 2);
  - descreve o caminho pelo qual os 26 foram promovidos: `POST /api/review` (`studio/src/main.rs:189-198`) → `Store::review` (`facts.rs:27`) → a decisão no `reviews.jsonl` e a linha `promoted` no `facts.jsonl`, 26 de 26 com a decisão `approved` no `reviews.jsonl` da resposta.
  - As linhas dessa seção são do HEAD de quando a Parada 1 foi escrita.

### 11.12 O que mudou por crate neste adendo (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-ingest` | `envelope.rs` (o aviso `ITEM_LIMIT` com o limite), `inventory.rs:16` (v2); testes `envelope.rs`, `inventory.rs`, `python.rs:250`, `agnostic.rs:2105`; fixture `suggestion-record.golden.json` |
| `librarian-graph-engine` | `graph_engine.rs:482` (`basis` em inglês); fixtures `query-all.json` e `selection-all.json` |
| `librarian-studio` | `instrument.rs` e `execution.rs` (`allow(dead_code)`, RD-81); `store.rs` (o teste do fato marcado, a versão do inventário, os hashes fixados); `tests/evidence-v1` refeito |
| `librarian-evidence` | `tests/independence.rs` (`RUN` e `PINNED`) |
| `librarian-core`, `librarian-llm-engine` | nada neste adendo |
| `examples/maintenance` | nada neste adendo; desde a Parada 2, `main.rs` leva os campos novos do contrato (`notices`, `seals`, `search_limits`), o que faltava na tabela da seção 1 |
| `.gitattributes` | as 2 regras `-text` (D9) |

### 11.13 O fechamento, com o que mudou

1. Backup da `.studio`.
2. `node docs/reports/passo-05a/dados/marcar-fatos.js --studio .studio --original --carimbo 2026-12-03T12:00:00Z --ids F1,…,F26`.
3. Conferir os hashes contra os previstos em 11.7; se não baterem, parar.
4. O diff da linha de base antes de regravar: as fontes e a `.studio` marcada.
5. O portão de novo contra a base nova.
6. Os 4 backups anotados "antes da migração".
7. O resto como no prompt do passo.

## 12. Fechamento (03/12/2026)

Feito depois do "validado" e da decisão sobre os prefixos (RD-161), na ordem do fechamento (11.13).

### 12.1 O backup da `.studio` original [verificado]

- Em `C:\Users\beatl\librarian-backups\2026-12-03\studio-antes-marcas\`, copiado antes da migração; `diff -r` contra a original: idêntico.
- Hashes (o agregado do portão por projeto):
  - Healthchecks `d9959019027911653e0f4cb4d49502a1ea4a11f76581afc3fc5f2dd3bff2ea1c` (933 arquivos);
  - ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43);
  - `projects/healthchecks/facts.jsonl` `487d031a67db3912664e805967e2bc0f46f74c85053bab481ad46bb04817f538` (26 linhas).

### 12.2 A migração [verificado]

- Comando: `node docs/reports/passo-05a/dados/marcar-fatos.js --studio .studio --original --carimbo 2026-12-03T12:00:00Z --ids F1,F2,F3,F4,F5,F6,F7,F8,F9,F10,F11,F12,F13,F14,F15,F16,F17,F18,F19,F20,F21,F22,F23,F24,F25,F26`.
- Saída: "marcados 26, já marcados 0, pedidos 26".
- Hashes depois, **iguais aos previstos em 11.7**:

| | Previsto | Depois |
|---|---|---|
| `facts.jsonl` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` | o mesmo (52 linhas) |
| Healthchecks | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` | o mesmo (933 arquivos) |
| ray tracer | sem mudança | `44c30cc5b50d…` (igual) |

- O registro: `.studio/migracoes/2026-12-03T12-00-00Z-marcas.json` (os hashes antes e depois e os 26 ids).

### 12.3 Os 4 backups de antes [verificado: caminhos da seção 3.1 da Parada 1]

Ficam como estão e são **de antes da migração** (sem as 26 marcas; `facts.jsonl` `487d031a…`):
- `C:\Users\beatl\librarian-backups\2026-11-30\studio\projects\healthchecks-25597e41\`;
- `C:\Users\beatl\librarian-backups\2026-12-02\studio-chaves-antigas\projects\healthchecks-25597e41\`;
- as duas cópias do ensaio do passo 3, em `C:\Users\beatl\librarian-gabaritos\passo-03\ensaio\.studio\projects\` (`healthchecks` e `healthchecks-25597e41`).

Anotados também em `docs/plano/00-estado.md`, "Dados fora do Git". Para usar um deles como `.studio`, rode antes o `marcar-fatos.js` com o mesmo carimbo.

### 12.4 A linha de base [verificado]

- **Rodada 1**, sobre a `.studio` original marcada, contra a linha de base do passo 4b, gravando a candidata com `--gravar-base <arquivo>`:
  - saída 0, **APROVADO**;
  - fontes `1759215682124e81955e064b55a8bd061db89f3dcebc89a8108edb60311bd014` (240 arquivos);
  - mudanças de categoria: "Nenhuma";
  - `.studio original: inalterado (healthchecks: 933 arquivos, cbf718d99cc6…; raytracer: 43 arquivos, 44c30cc5b50d…)`.
- **O diff da candidata contra a linha de base do 4b:** 4 diferenças em 5.072 caminhos; nenhuma contagem mudou.

| Caminho | Antes (4b) | Agora |
|---|---|---|
| `projetos.hc.run_novo` | `20261202-232415` | `20261203-104049` |
| `projetos.rt.run_novo` | `20261202-232902` | `20261203-104532` |
| `studio_original.antes.healthchecks.sha256` | `d9959019…` | `cbf718d9…` |
| `studio_original.depois.healthchecks.sha256` | `d9959019…` | `cbf718d9…` |

- **As fontes não estão no diff:** a linha de base não guarda o hash das fontes (as chaves são `projetos`, `editions`, `fatos`, `niveis` e `studio_original`). O hash das fontes sai só no relatório do portão (`17592156…` acima).
- **Como foi gravada:** a candidata foi escrita pela `--gravar-base` num arquivo à parte, conferida pelo diff e copiada para `tools/precisao/linha-de-base.json`. Os bytes são os da `--gravar-base`.
- **Rodada 2**, contra a linha de base nova, sem `--previsao`, sobre a `.studio` original marcada (runs `20261203-104556` e `20261203-105054`): saída 0, **APROVADO**; as mesmas fontes `17592156…`; mudanças de categoria: "Nenhuma"; amostra Healthchecks 89 corretas, 0 `link_falso`, 16 `candidatos_falsos`, 15 ambíguas, 40 sem candidato, 11 fora certa; ray tracer 52, 0, 1, 2, 10, 5; `.studio original: inalterado (healthchecks: 933 arquivos, cbf718d99cc6…; raytracer: 43 arquivos, 44c30cc5b50d…)`.

### 12.5 O CI do passo 4b [verificado]

`a12525f`, run `46995866176`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` estão `completed`/`success`, conferidos pela API pública em 03/12/2026. O passo 4b está fechado (RD-120).

### 12.6 O registro do `grep` de português (`docs/reports/passo-02/dados/lits.js`) [verificado]

Sobre a árvore do fechamento: 1.810 literais, 625 de texto, **26 em português** e 116 mistos. Eram 27 na seção 7; saiu o `basis` de `graph_engine.rs:482` (D12).

| Arquivo | Linhas | Por que fica |
|---|---|---|
| `crates/librarian-studio/src/instrument.rs` | 13: `:64`, `:67`, `:149`, `:154`, `:163`, `:356-358`, `:361`, `:362`, `:461`, `:464`, `:467` | sem rota até a fase dos agentes (RD-81) |
| `crates/librarian-studio/src/lexicon.rs` | 8: `:58-60`, `:62-66` | léxico congelado (RD-27) |
| `crates/librarian-studio/src/execution.rs` | 1: `:41` | sem rota (RD-81) |
| `crates/librarian-studio/src/main.rs` | 2: `:263`, `:269` | duas funções `#[cfg(test)]` soltas; o `lits.js` só corta um `mod` de teste |
| `crates/librarian-graph-engine/src/graph_engine.rs` | 2: `:372`, `:374` | **a exceção nova** (RD-161) |

**A exceção dos prefixos (RD-161):**
- O que é: os prefixos do cabeçalho de execução (`graph_engine.rs:371-374`).
- O `lits.js` só conta como português os dois com acento, `Início UTC: ` e `Código de término: `. `Comando: ` e `Fim UTC: ` caem fora da contagem, mas ficam pela mesma exceção.
- Por que ficam em português: são o formato de entrada da captura congelada (RD-64), lido de fora, e a única instância é a fixture `legacy-v0.1/dossier.json:17`.
- Quando mudam: vão para o inglês quando a captura voltar a ser usada (RD-43).

**O que o método não pega:**
- O `lits.js` decide a língua pelas palavras do literal. Um literal curto ou sem acento pode cair em `?` ou em `en`.
- Os testes ficam fora da contagem.

### 12.7 Os dados guardados fora do Git

- `C:\Users\beatl\librarian-gabaritos\passo-05a\` (com `LEIAME.txt`):
  - o registro da migração;
  - os relatórios das duas rodadas do portão;
  - o diff da linha de base, a candidata e a linha de base do 4b;
  - o `evidence-v1` antigo.
- **As pastas `librarian-*` em `%TEMP%`:** 23 pastas, 7,5 GB no total.
  - 22 `librarian-precisao-*`, cópias das rodadas do portão, de 183 MB a 384 MB cada.
  - 1 `librarian-copies`, de 8,9 MB.
  - Nada foi apagado; isso fica para você decidir.
