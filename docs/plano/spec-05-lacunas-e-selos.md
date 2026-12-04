# Spec do passo 5: lacunas declaradas e selos

**Estado:** Parada 4 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Relatório [09](../reports/mapeamento/09-inventario-mensagens.md) (o catálogo de partida, com os nomes fechados no passo 2). Classificação: [classificacao.md](classificacao.md), partes C (C-muda 2, CF1) e D (D-muda 1 a 9). Desenho: [desenho.md](desenho.md), seções 8 e 10. Relatórios citados: [06](../reports/mapeamento/06-extrator.md) seções A, F e "Ajuste 3", [07](../reports/mapeamento/07-envio.md) seções E e F, [08](../reports/mapeamento/08-percurso-envelope.md) seção H.

## Objetivo

Fazer o Librarian **declarar** o que não sabe e o que deixou de fora, com as entradas do catálogo (lacunas e cortes, com detalhes estruturados), pôr os selos onde valem, e fechar o lado da resposta do agente: o portão de claims com `refusal` e `adjustment`, as permissões no pedido, o modelo e a versão declarados, e o schema da resposta referenciado pelo contrato. Os 26 fatos de agente saem com o selo certo; o campo de quem revisou fica para depois do passo 8 (RD-65).

## Divisão (RD-147)

O passo 5 é feito em três subpassos, cada um com as suas paradas e o seu fechamento (CI verde, RD-120):
- **5a, os formatos gravados:** os itens 8, 9 e 10; o A1 inteiro; o que o A2 e o A5 escrevem na sugestão e no bundle; da seção B, os selos da evidência inteira, o `MECHANICAL_CHECK_ONLY`, a marca dos 26 fatos e o `FACTS_APPROVED_BY_AGENT` (os outros fatos saem sem selo de revisão; o `REVIEWED_BY_PERSON` fica para o visto, no passo 6, e para o fato com o campo de revisor); a consulta de claims passa a citar o schema da resposta pelo identificador e leva as permissões na forma do `answer_permissions` do contrato v0. Toda fixture de formato é regravada aqui, uma vez.
- **5b, as declarações nas rotas:** do A3 ao A5 e os selos de nó e de ligação, em `/api/calls` e `/api/used-by`. **Não muda formato gravado.** Os arquivos não extraídos (A3) e o que o envelope declara ficam para o passo 7 (spec-07, itens 3 e 4; RD-165, RD-166).
- **5c, o lado da resposta:** C1 a C7, o `answer-v0.schema.json` e a palavra `LACUNA`. Não muda os bytes da consulta de claims. **Fechado em 04/12/2026** (RD-172 a RD-186; relatórios em `docs/reports/passo-05c/`).

A Parada 1 de cada subpasso confere que ele não regrava o que outro regravou (`docs/reports/passo-05a/parada-1.md`, seção 1.3).

## RD que cumpre

RD-18 (o arquivo não lido vira lacuna; a pergunta segue), RD-20 (o contrato com o agente em claims; permissões no pedido; o portão confere; modelo e versão gravados; registro da pergunta imutável), RD-24 (só a parte de marcar os 26 fatos como aprovados por agente; o campo de quem revisou fica para depois do passo 8, RD-65), RD-26 (textos de escopo e selos no contrato; conferência na hora de entregar; ajuste declarado), RD-33 (até o Ruff, o arquivo que o leitor não entende é lacuna), RD-45 (a lacuna de campo diz o motivo verdadeiro), RD-54, RD-58, RD-60 (a entrega leva `gap` e `cut`; o portão de claims, `refusal` e `adjustment`), RD-63 (os selos de toda a evidência), RD-65 (os 26 fatos de agente: no passo 5, só a marca no dado e o selo certo na entrega).

## O que muda

### A. O que o Librarian declara (lacunas e cortes)

1. **O arquivo não lido** (RD-18, RD-33; C-muda 2): hoje um erro de sintaxe ou de UTF-8 deixa o arquivo inteiro sem símbolos (MAP-O61), e o `prepare` recusa a edition se há **qualquer** diagnóstico, sem dizer qual (`crates/librarian-ingest/src/prepare.rs:119-120`), com o `accept_diagnostics` liberando todos de uma vez. Passa a: a pergunta segue; cada arquivo não lido vira `FILE_NOT_READ`, com o caminho e a mensagem do diagnóstico nos detalhes (`Diagnostic.code` e `.message` hoje não são lidos por ninguém, relatório 06, F), entregue quando o percurso passa por ele. O `accept_diagnostics` sai.
2. **A escrita de campo no Python** (RD-45): a lacuna `field_without_writer` (`envelope.rs:204-209`; texto em `:542`) passa a dizer o motivo verdadeiro, `FIELD_WRITE_NOT_DISTINGUISHED` ("o leitor de Python não distingue escrita de campo"), nunca "não há quem escreva". Hoje o Python grava leitura e escrita como o mesmo `attribute_access` (`extractors/python.rs:645-656`, `:1111-1116`) e o laço de escritores do dono só pula (`owner.rs:174-226`): `Check.status` tem 8 escritas de produção e sai como "sem escritor" (MAP-O111). No Rust, que separa as escritas, a falta de escritor achado tem identificador próprio (relatório 09, seção A).
3. **O que o extrator não vê** (CF1; relatório 06, "Ajuste 3", MAP-O71), declarado com motivo:
   - o conteúdo de macro do Rust (`MACRO_NOT_EXPANDED`; FM-6: 43 chamadas em produção e 272 em teste, só um texto geral hoje);
   - o acesso dinâmico (`DYNAMIC_ACCESS`: `getattr`, nome em texto), na ocorrência onde aparece;
   - os arquivos que não são extraídos (templates, `.js`, `.css`, outras extensões; relatório 06, MAP-O59), como lacuna da entrega quando pedidos.
4. **Os motivos de "sem ligação"** que o passo 2 nomeou (`NO_CANDIDATE_IN_PROJECT`, `ABOVE_CANDIDATE_LIMIT`; hoje `graph/v2.rs:431-434`) passam a sair como avisos com detalhes (a contagem, as candidatas), não como texto.
5. **Os cortes** que existem hoje: `NODE_LIMIT` (`graph/v2.rs:549`), os do envelope (`envelope.rs:455-462`) e o do contexto do dono (`prepare.rs:377`), com o ponto de onde continuar quando houver (RD-2). O `DEPTH_LIMIT` e o `DASHED_NOT_FOLLOWED` nascem no passo 7, com o percurso novo.

### B. Os selos (RD-58, RD-63)

Os 13 selos do v0, cada um onde vale:
- **da evidência inteira:** `NOT_ATOMIC_SNAPSHOT`, `NOT_SIGNED`, `WRITTEN_NAMES_ONLY`, `WRITTEN_TYPES_ONLY`, `SOURCE_DESCRIBES_CODE_NOT_EXECUTION`, `NO_RELEVANCE_SELECTION` (hoje textos do perfil e do bundle, em `extractors/mod.rs:430-457` e `graph_engine.rs:509`, `:563`; relatório 09, seções B, E, I);
- **do resultado do portão de claims:** `MECHANICAL_CHECK_ONLY` (hoje `librarian-studio/src/claims.rs:11`, em português, e `llm-engine/src/bin/claims.rs:22`, em inglês; MAP-O122);
- **do nó ou da ligação**, ligados aqui e preenchidos nos passos seguintes: `INSIDE_LAMBDA` e `ORDER_DEPENDENT_IDENTITY` (do passo 3), `REVIEWED_BY_PERSON` (o visto, passo 6; o fato aprovado por pessoa), `VIA_DASHED_AGENT_CHOICE` e `VIA_DASHED_FOLLOW_ALL` (passo 7);
- **`FACTS_APPROVED_BY_AGENT`:** os 26 fatos do Healthchecks (laboratório, RD-24). Hoje eles saem com "revisado por uma pessoa" (`facts.rs:22`, `prepare.rs:383`; autoria fixa em `facts.rs:21`; MAP-O126). Pela RD-65: os 26 são **marcados como "aprovados por agente", só no dado** (marcar, não apagar), e a entrega sai com este selo, nunca com `REVIEWED_BY_PERSON` para eles (nota da MAP-O126 em `decisoes.md`, "Notas para as specs").

### C. O lado da resposta (o portão de claims)

1. **Só claims** (RD-20): a prosa saiu no passo 1.
2. **As permissões vêm no pedido** (`inference`, `hypothesis`, `edits`; o `answer_permissions` do contrato v0), pergunta a pergunta, e não da configuração do projeto. Hoje a instrução pede "pedido explícito na pergunta" (`llm-engine/src/claims.rs:221`) e a conferência só olha a política (`:366-388`; MAP-O82): passam a dizer o mesmo. A recusa é `PERMISSION_NOT_GRANTED`.
3. **O resultado do portão** leva `refusal` e `adjustment` (RD-60): cada correção que o `resolve` faz antes de conferir (mover a citação para a única faixa com a quote, acrescentar a citação da declaração ou da operação; `llm-engine/src/claims/resolve.rs:21-76`, chamado antes do `check` em `claims.rs:243-254`; MAP-O90) vira um `adjustment` registrado no resultado (RD-26). Nas 16 respostas gravadas foram 78 ajustes (MAP-O90).
4. **A conferência na hora de entregar** (RD-26; D-muda 2): hoje o que se mostra para copiar não é reconferido (`store.rs:439`, `:448`; MAP-O78); passa a ser.
5. **O registro da pergunta imutável** (RD-20; D-muda 4): hoje `search.json`, `prepare-request.json`, `criteria-before.md`, `claims/*`, `question.json` e `send.json` são regravados (`store.rs:904-913`, `:967`; `claims.rs:223-224`; `llm.rs:101`, `main.rs:346`; MAP-O81). Passam a ser gravados uma vez (`create_new`, como o bundle, `bundle.rs:25-34`).
6. **Modelo e versão** declarados pelo agente na resposta e gravados (RD-20; MAP-O80); a hora da colagem também (`store.rs:1049-1056` não grava `created` nem `elapsed_ms`).
7. **O schema da resposta** (o `answer_schema` do contrato v0, "defined in the step 5 spec"): o formato de claims de hoje (`schema_version`, `claims` com `id`, `kind`, `text`, `citations`, `location`, `premises`, `verification_plan`, `edits`), mais o modelo, a versão e as permissões usadas, em inglês, em `docs/plano/contrato/answer-v0.schema.json`, escrito na Parada 1 deste passo e validado pelo usuário. **Feito no 5c:** o schema está em [contrato/answer-v0.schema.json](contrato/answer-v0.schema.json), com `$id` `librarian/answer/v0`; o `schema_version` deu lugar a `answer_schema` (RD-174), `LACUNA` a `GAP` (RD-173), e o `patch` ficou fora (RD-182). Conferido pelo ajv no modo estrito (RD-181; `docs/reports/passo-05c/parada-2.md`, seção 5).

8. **O texto de instruções e o campo `language` saem** (RD-82): o query passa a não levar instruções ao modelo (o prompt é do agente, RD-38), e o `language` sai com elas. Vão junto: a regravação das 8 fixtures congeladas que guardam esses bytes (`graph-engine/tests/fixtures/legacy-v0.1/query-all.json`; `ingest/tests/evidence-fixtures/congelada.query.json`, `fatos.query.json`, `simples.query.json`; os 2 `prepared/bundle/query.json` e os 2 `claims/query.json` do `studio/tests/evidence-v1`), com o hash fixado do `evidence-v1` (`store.rs`) e o `librarian-evidence/tests/independence.rs`; os testes que fixam esses bytes (os 4 do `llm-engine/tests/claims.rs` que conferem as instruções); e o H1 a H3 das 14 perguntas da `.studio`, que passam a ser recusados (laboratório, RD-21). Pela RD-57, este é o passo próprio para regravar as fixtures.
9. **O campo da medição sai do formato do pacote** (RD-88): `measure` (`at_question`, `selection_basis`, a divergência) e a medida da sugestão (`SuggestionMeasure`); desde o passo 1 eles só gravam "sem medida" para perguntas novas. **Os ganchos só de teste do passo 1** (`PROSE_FOR_TESTS`, `MEASURE_FOR_TESTS`, `#[cfg(test)]` em `crates/librarian-studio/src/store.rs`; o build normal não os tem, provado no `docs/reports/passo-01/parada-2.md`, seção 4.1) **saem neste passo, junto do formato antigo** (a prosa e a medida dos registros antigos), e com eles os testes que gravam registros desse formato.
10. **O que o passo 2 deixou gravado passa ao catálogo** (RD-92): os textos e códigos que entram no query, no bundle, no pacote, na sugestão e no `facts.jsonl` ficaram como estavam no passo 2 (a lista está no `docs/reports/passo-02/parada-2.md`, seção 6). Este passo, ao refazer esses formatos, os troca pelas entradas do catálogo e pelos selos (os identificadores já existem), junto da regravação das fixtures do item 8.

## O que não muda

- **As ligações**: nenhuma regra muda. O que muda é o que se declara sobre elas.
- **O extrator de Python** (RD-45): separar leitura e escrita é depois do passo 8, com o parser do Ruff. Aqui só muda a frase da lacuna.
- **O acervo** (congelado, RD-27): só a marca dos 26 fatos no dado e o selo na entrega (RD-65). **Fica para depois do passo 8**, quando o acervo descongelar (RD-65): o campo obrigatório de quem revisou (pessoa ou agente, com modelo e versão; hoje `/api/review` não tem o campo, `main.rs:201-211`, e a autoria é fixa, `facts.rs:21`) e a recusa `REVIEWER_MISSING` do portão sem ele (RD-24). Também a entrada própria da pessoa (RD-25), o fato apontando para a identidade e o fato de mudança (RD-43).
- **A forma da entrega** (o JSON do contrato v0): é do passo 7. Aqui nascem os avisos e os selos que ela vai levar.

## Paradas da sessão de implementação

- **Parada 1 (só leitura e documento):** a lista de onde cada lacuna, corte e selo é produzido e onde aparece hoje (`/api/calls`, `/api/used-by`, o query de claims, o resultado da conferência); o `answer-v0.schema.json`; quantos `FILE_NOT_READ`, `FIELD_WRITE_NOT_DISTINGUISHED`, `MACRO_NOT_EXPANDED` e `DYNAMIC_ACCESS` cada projeto vai declarar (contagem nos runs de hoje: 0 diagnósticos, relatório 06, MAP-O61); a lista dos registros que passam a imutáveis. Pare para o usuário validar.
- **Parada 2 (o código):** as declarações, os selos, o lado da resposta; os testes; o portão; as baterias.

## Critério de pronto

- Um arquivo com erro de sintaxe (numa cópia sintética) não para a pergunta: sai `FILE_NOT_READ` com o caminho e a mensagem.
- O envelope de `Check.ping` sai com `FIELD_WRITE_NOT_DISTINGUISHED` para `status` (e os outros 9 campos), nunca "sem escritor".
- Toda saída que tinha texto de escopo leva os selos do catálogo; os 26 fatos estão marcados como "aprovados por agente" no dado e saem com `FACTS_APPROVED_BY_AGENT`, nenhum com `REVIEWED_BY_PERSON` (RD-65).
- Uma resposta com hipótese sem a permissão no pedido é recusada com `PERMISSION_NOT_GRANTED`; uma resposta que o `resolve` corrigiu traz os `adjustment`.
- O `answer-v0.schema.json` validado pelo usuário e conferido como JSON Schema válido.
- O portão de precisão: APROVADO, com as mesmas contagens.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam:** mesmas contagens da linha de base (com a classificação do passo 4). O passo só acrescenta declarações. Se o portão contar `no_candidate_in_project` e `above_candidate_limit` pelos nomes (`tools/precisao/portao.js:38-45`), o leitor acompanha os nomes novos do catálogo, com a prova de veredito igual.

## Riscos

- **Os bytes do query e dos registros mudam** (os selos e os avisos entram): os testes que fixam bytes mudam junto.
- **A imutabilidade do registro** muda o fluxo de hoje (o `send.json` é gravado duas vezes num envio em claims): os pontos que regravam têm de passar a gravar uma vez, ou gravar uma versão nova.
- **O acervo congelado** (RD-65): marcar os 26 fatos toca o dado do acervo (`facts.jsonl`, só de acréscimo; `facts.rs:296-301`): a marca é acréscimo, nunca reescrita das linhas; nada mais do acervo muda.
- **Declarar o acesso dinâmico** pede reconhecer `getattr` e nomes em texto como ocorrência: se o extrator não os vê, a declaração fica só como texto geral (selo `WRITTEN_NAMES_ONLY`) até o Ruff.

## Conferências do usuário

- A lista de lacunas, cortes e selos por lugar, e as contagens previstas (Parada 1).
- O `answer-v0.schema.json`.
- A forma da marca dos 26 fatos no dado (RD-65: marcar, não apagar).
