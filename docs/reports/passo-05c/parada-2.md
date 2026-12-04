# Passo 5c, Parada 2: o lado da resposta implementado

03/12/2026. Sobre `15d4a4a`, sem commit. As decisões D1 a D10 e os achados 1 a 3 da Parada 1 estão em [parada-1.md](parada-1.md), seção 11. Marcação: **[verificado]** = lido no código ou executado nesta sessão; **[leitura]** = interpretação minha.

## 0. Resumo

| Conferência | Resultado |
|---|---|
| `cargo test --workspace --locked` | saída 0; **552 passam, 0 falham, 1 ignorado** (eram 541 no 5b: entraram 11) [verificado] |
| Portão de precisão | saída 0, **APROVADO**, nenhuma chamada mudou de categoria, `.studio` original inalterada (seção 4) [verificado] |
| As 10 baterias, uma rodada isolada cada | as 10 com saída 0; **945 verificações passam, 0 falham**; 6 novas tentativas por CDN (seção 8) [verificado] |
| Sonda de tela das perguntas (o que as baterias não fazem) | saída 0; **17 passam, 0 falham**, sobre uma cópia da `.studio` (seção 8) [verificado] |
| ajv (D9) | compile no modo estrito: válido, o `$id` relativo passa; validate da resposta convertida: válida; 10 casos negativos: os 10 recusados, cada um pela palavra-chave esperada (seção 5) [verificado] |
| `lits.js` (português no back-end) | 625 textos antes e depois, 26 em português antes e depois; a frase com `LACUNA` saiu (1 → 0); só entraram identificadores (seção 6) [verificado] |
| Avisos do binário do studio | 79, **os mesmos do HEAD, linha a linha** (seção 7) [verificado] |
| `.studio` original | Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…` (pelo portão), `facts.jsonl` `57a5546d…` (`sha256sum`) [verificado] |

## 1. O que mudou em cada crate (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-core` | nada |
| `librarian-graph-engine` | nada |
| `librarian-ingest` | `src/envelope.rs:561`: saiu a frase "If you need it, answer with a LACUNA." (achado 1); a nota fica "Left out of the evidence for lack of room: {}, origin of a value of {}{place}." |
| `librarian-evidence` | só comentários: `LACUNA` → `GAP` em `src/check.rs`, `src/gap_cycle.rs` e `src/keeper.rs` (nenhum identificador, nenhum literal) |
| `librarian-llm-engine` | `src/claims.rs`: a resposta v0 (`Response` com `answer_schema`, `model`, `answer_permissions`; `Model`; `Kind::Gap`); `refusal()` dá a entrada do catálogo; `Report` com `refusals` e as permissões declaradas e usadas; `check()` confere o formato, o modelo e as permissões declaradas. `src/claims/resolve.rs`: cada ajuste vira entrada do catálogo (`Resolution::adjustment`, `adjustments`). `src/claims/text.rs`, `src/claims/compare.rs`: `Gap`. `src/bin/claims.rs`: o `check` roda o `resolve` e lista os ajustes (achado 2). Testes: `tests/claims.rs` |
| `librarian-studio` | `src/main.rs`: as três rotas de pergunta leem `answer_permissions` do pedido; rota nova `GET /api/query`. `src/store.rs`: o perfil perde `allow_*`; as perguntas recebem as permissões; os registros da pergunta e do envio escritos uma vez; `turn()` dá `has_query` em vez do texto; `query()` confere antes de dar; o envio grava `created` e `declared_model`. `src/claims.rs`: `context.json`, `query.json`, `check.json` e os diffs escritos uma vez; `declared_model` e `adjustments` no `check.json`. `src/gap_cycle.rs`, `src/execution.rs`: leem `report.refusals` e `GAP`. `web/index.html`: o modo é da página e vai em cada pergunta; a query vem de `/api/query`; recusas e ajustes na forma nova; `GAP` |
| `tools/precisao` | nada |

Fora dos crates: `docs/plano/contrato/answer-v0.schema.json` (novo, Parada 1), `docs/plano/00-estado.md` (o passo pequeno das baterias fechado) e `docs/reports/passo-05c/`.

## 2. Um teste por comportamento novo [verificado: todos passam]

| Comportamento | Teste |
|---|---|
| A recusa sem permissão: o claim que usa uma permissão que o pedido não deu (`PERMISSION_NOT_GRANTED`, com `claim_id` e `permission`), e a mesma resposta passando quando o pedido dá | `crates/librarian-studio/src/store.rs:7215` (`a_hypothesis_is_checked_against_the_permissions_its_request_gave`); o campo antigo `allow_hypothesis` gravado no projeto não concede nada |
| A permissão que a resposta declara e o pedido não deu é recusada (`declared: true`, sem `claim_id`) | `crates/librarian-llm-engine/tests/claims.rs:862` |
| **D3: a diferença entre declaradas e usadas** é gravada e não recusada: declara nada e usa inferência (passa); declara inferência e não usa (passa); usa sem o pedido dar (recusa, como antes) | `crates/librarian-llm-engine/tests/claims.rs:878`; no studio, `store.rs:7234-7235` (`answer_permissions_declared.hypothesis` falso, `answer_permissions_used.hypothesis` verdadeiro, `passed`) |
| As permissões vêm no pedido: ausente ou `null` é nenhuma; outro campo, valor não booleano ou outro tipo é `INVALID_REQUEST` com `check: answer_permissions_invalid` | `crates/librarian-studio/src/main.rs:302` |
| Cada tipo de ajuste: `DECLARATION_CITATION_ADDED`, `OPERATION_CITATION_ADDED`, `CITATION_RANGE_FROM_QUOTE`, `OPERATION_RANGE_FROM_QUOTE`, todos `kind: adjustment`, com `claim_id`, `evidence_id`, as linhas e `original` quando moveu | `crates/librarian-llm-engine/tests/claims.rs:904` |
| **O CLI com uma resposta que só passa depois do `resolve`**: a citação com a linha errada e o trecho certo; `check` direto recusa; o binário `claims check` dá `passed` e lista `CITATION_RANGE_FROM_QUOTE` e `OPERATION_RANGE_FROM_QUOTE` | `crates/librarian-llm-engine/tests/claims.rs:926` |
| A conferência na entrega: `/api/turns` não leva a query; `query()` dá os bytes gravados e o hash; mudado o arquivo depois de preparar, recusa (entrada `refusal`); desfeita a mudança, volta a dar | `crates/librarian-studio/src/store.rs:7240` |
| A recusa a reescrever um registro: o `check.json` conferido de novo com outra resposta dá `WRITE_CONFLICT` e fica igual; cada um dos 8 registros (`question.json`, `search.json`, `prepare-request.json`, `claims/query.json`, `claims/context.json`, `send.json`, `response.txt`, a cópia `query.json` do envio) recusa outros bytes e aceita os mesmos | `crates/librarian-studio/src/store.rs:7262` |
| O modelo e a versão gravados: `declared_model` no `send.json` e no `check.json`, como a resposta disse (não conferido); `created` gravado; nenhum `elapsed_ms` numa colagem; resposta que não é v0 grava `declared_model: null` | `crates/librarian-studio/src/store.rs:7287` |
| A resposta diz o seu formato e o seu modelo: `answer_schema` errado, `model.name` vazio, `model.version` só com espaço, sem `model` → `INVALID_RESPONSE_SCHEMA` com `field` | `crates/librarian-llm-engine/tests/claims.rs:846` |
| D7: a conversão em memória reproduz `dados/answer-world-chain.v0.json` byte a byte; as 3 respostas reais como gravadas são recusadas só com `INVALID_RESPONSE_SCHEMA`; `LACUNA` é recusada | `crates/librarian-llm-engine/tests/claims.rs:821` |

Os testes antigos que gravavam `allow_*` no projeto passaram a perguntar com `ask_with` e as permissões; as respostas dos testes passaram ao v0 (`tests/claims.rs`, o cabeçalho com `answer_schema`, `model` e `answer_permissions`). O `facts.jsonl` continua gravando `resolutions` como antes (códigos em minúsculas, `facts.rs:72`; asserção em `store.rs`, `fact["resolutions"][0]["code"] == "declaration_citation_added"`): o acervo não muda de forma.

## 3. Como ficou, por item

- **C2, as permissões no pedido (D4).** `main.rs:232` lê `answer_permissions` (`main.rs:153`, `:178`, `:190` para `/api/gathered-question`, `/api/ask`, `/api/continue`). O `Store` ganhou `ask_with` (`store.rs:476`), `ask_gathered_with` (`:525`), `ask_gathered_parts_with` (`:545`) e `continue_turn_with` (`:823`); as antigas (`ask`, `ask_gathered`, `ask_gathered_parts`, `continue_turn`) ficam só para os testes (`#[cfg(test)]`, `store.rs:470`, `:518`, `:537`, `:817`) e perguntam sem permissão. `ask_path` (sem rota desde antes do 5c, aviso já no HEAD) pergunta sem permissão. O perfil do projeto não tem mais `allow_*` (nem ao criar, nem ao importar, nem ao exportar). `AnswerPermissions` é `deny_unknown_fields` (`claims.rs:19`).
- **C3, recusas e ajustes no resultado (D6).** `claims.rs:171` (`refusal`), `:194` (`Report`), `:306` (`check`); `resolve.rs:22-50`. O `check.json` do studio grava `adjustments` em vez de `resolutions` e `declared_model` (`studio/src/claims.rs:270-291`).
- **C4, a conferência na entrega (D5).** `store.rs:1030` (`query`, que passa por `verify_for_send`, `:1079`) e a rota `main.rs:181`; `turn()` dá só `has_query` (`store.rs:447`, `:456`).
- **C5, os registros escritos uma vez.** `publish_immutable` (`store.rs:1673`, agora `pub(crate)`) nos registros da pergunta (`store.rs:923-985`), do envio (`:1060-1071`) e do claims (`studio/src/claims.rs:231-232`, `:286`, `:291`).
- **C6, modelo, versão e hora da colagem.** `store.rs:1064-1066` (`created`, `declared_model`), `studio/src/claims.rs:270-275`.
- **C7, o schema.** `docs/plano/contrato/answer-v0.schema.json` (Parada 1), conferido pelo ajv (seção 5).
- **`LACUNA` → `GAP`.** `Kind::Gap` (`claims.rs`); a página (`index.html:2065`, `:5742`, `:5885`, `:6539`).

**A página** (`crates/librarian-studio/web/index.html`):

- O modo é estado da página, só em memória: `index.html:3513` (`answerPermissions`: Localizar, tudo falso; Melhorar, hipótese e edições), `:3538` (`syncMode`: abrir outro projeto volta a Localizar), `:3556` (`changePolicy` não grava nada).
- As 5 chamadas de pergunta mandam `answer_permissions: answerPermissions(mode)` (`:4172`, `:4174`, `:4176`, `:4227`, `:6404`).
- A query vem de `GET /api/query` (`:2880`, `loadQuery`), e copiar lê de novo na hora (`:2896`, `copyQuery`; botão em `:5264`).
- As recusas são lidas em `refusals`, e um `check.json` de antes do 5c ainda mostra as suas `issues` (`:5743`).
- Os ajustes vêm em `adjustments` (`:5831`): um `check.json` antigo não mostra ajuste (D6).
- A caixa "permitir INFERENCE" saiu das configurações.

## 4. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --saida <scratchpad>`, sobre as fontes finais: **saída 0, APROVADO**. Não medi o tempo desta rodada. A primeira, sobre as fontes `ec3aa0a8…` (seção 9, achado 5), levou cerca de 8,5 min de relógio, com 27 s de compilação, e deu o mesmo resultado.

| | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato | Fora certa |
|---|---|---|---|---|---|---|
| Healthchecks (171) | 89 | 0 | 16 | 15 | 40 | 11 |
| ray tracer (70) | 52 | 0 | 1 | 2 | 10 | 5 |

Os resultados:

- **"Chamadas da amostra que mudaram de categoria: Nenhuma."**
- As mesmas contagens do 5b.
- A invariante do `used_by` com 0 exceções nos dois projetos.
- As `occKey` sem colisão.
- As editions antigas com o `verify-graph` ok.
- A `.studio` original inalterada (933 arquivos, `cbf718d99cc6…`; 43 arquivos, `44c30cc5b50d…`).

**As fontes são `3f5d1db3…`, 243 arquivos (eram 242).** Entrou `docs/reports/passo-05c/dados/answer-world-chain.v0.json`. O portão conta o que um `.rs` embute de fora de `crates/`, e o teste da D7 o embute com `include_str!` (`tests/claims.rs:826`).

Não precisa regravar a linha de base [leitura]: nenhuma contagem mudou, e o portão não lê nada do lado da resposta. Saída completa em [dados/portao-parada-2.txt](dados/portao-parada-2.txt).

Houve mais duas rodadas antes desta. A primeira parei no meio, antes do veredito, porque o binário dela tinha um erro de sintaxe na página (seção 9, achado 1). A segunda foi sobre as fontes `ec3aa0a8…` e deu APROVADO. Depois dela corrigi as frases do achado 5. A rodada acima é sobre o código final, e as fontes de agora são essas (`sourceHash()` dá `3f5d1db3…`).

## 5. O ajv (D9) [verificado]

ajv-cli 5.0.0, ajv 8.20.0, ajv-formats 3.0.1, instalados em `%TEMP%\passo05c-ajv` (nada global, nada no repositório). Saída completa em [dados/ajv.txt](dados/ajv.txt).

- `ajv compile --spec=draft2020 --strict=true -c ajv-formats -s docs/plano/contrato/answer-v0.schema.json` → `is valid`, saída 0. **O `$id` relativo `librarian/answer/v0` passa no modo estrito**; o ajv não reclamou de nada.
- `ajv validate … -d docs/reports/passo-05c/dados/answer-world-chain.v0.json` → `valid`, saída 0.
- Os 10 casos negativos, todos com saída 1, cada um pela palavra-chave esperada:

| Caso | Onde | Palavra-chave |
|---|---|---|
| a resposta original (formato de hoje) | raiz | `required` `answer_schema` |
| `answer_schema` errado | `/answer_schema` | `const` |
| sem `model` | raiz | `required` `model` |
| `model` sem `version` | `/model` | `required` `version` |
| sem `answer_permissions` | raiz | `required` `answer_permissions` |
| campo a mais no topo | raiz | `additionalProperties` `conclusion` |
| `claims` vazio | `/claims` | `minItems` |
| `LACUNA` | `/claims/7/kind` | `enum` |
| `patch` num claim | `/claims/0` | `additionalProperties` `patch` |
| `op` desconhecida | `/claims/0/edits/0/op` | `enum` |

O `conferir-answer-v0.js` (só Node) continua com `10 de 10 casos como esperado; 0 falha(s)`, saída 0.

Uma nota sobre o "byte a byte" (D7). O `answer-world-chain.v0.json` é gravado com as chaves em ordem alfabética. Isso porque o `serde_json` do Rust, sem `preserve_order`, as escreve assim, e o teste compara o texto. A regra da conversão é a mesma nos dois lados (`conferir-answer-v0.js:60-65` e `tests/claims.rs:800-819`). A ordem não muda o que a resposta diz [leitura].

## 6. O português no back-end (`lits.js`) [verificado]

`node docs/reports/passo-02/dados/lits.js . <saída> HEAD` contra o mesmo sem `HEAD`:

| | Total | Código | Texto | pt | en | mix | ? |
|---|---|---|---|---|---|---|---|
| HEAD (`15d4a4a`) | 1814 | 1189 | 625 | 26 | 377 | 116 | 106 |
| agora | 1830 | 1205 | 625 | 26 | 377 | 116 | 106 |

- **Saiu** o texto `"… If you need it, answer with a LACUNA."` (`envelope.rs`). **Entrou** o mesmo texto sem essa frase, também em inglês. Literais com `LACUNA`: 1 → 0.
- **Saíram** 6 identificadores: `allow_inference`, `allow_hypothesis` e `allow_patch`, dois de cada, em `store.rs`.
- **Entraram** 22 identificadores, nenhum texto: `answer_schema`, `invalid_response_schema`, `refusal_not_in_catalog`, `claim_id`, os 3 códigos de ajuste e os campos dos detalhes (`evidence_id`, `start_line`, `end_line`), `declared_model`, `answer_permissions`, `answer_permissions_invalid`, `has_query` e `query_sha256`.

O que o método não pega: comentários (de propósito), texto montado fora de literal e os `.md`. `LACUNA` ainda aparece:

- em comentários do `ladder.rs` (congelado, RD-27) e do `gap_cycle.rs` do studio ("LACUNA before step 5c");
- nos nomes em português `lacunas`, `names_a_lacuna_asks_for` e afins (`evidence/src/gap_cycle.rs:131`, `keeper.rs:12`), que são identificadores, não a palavra da resposta;
- em `crates/librarian-evidence/README.md` e `crates/librarian-llm-engine/CLAIMS.md`. Os `.md` ficam para depois do passo 8.

**Exceção justificada (RD-186, no fechamento):** "LACUNA" na Escada (`ladder.lacuna` em `index.html:1470` e os comentários de `ladder.rs`) fica até o passo 8, porque é código congelado (RD-27). Os prefixos da RD-161 são a mesma espécie de exceção.

## 7. Os avisos do binário do studio [verificado]

`cargo build --locked -p librarian-studio --bin librarian_studio`: **79 avisos**, agora e no HEAD (compilado num worktree à parte, já removido). As linhas `warning:` ordenadas saem **idênticas**.

No meio do caminho, a contagem também dava 79, mas com um aviso trocado. As rotas passaram a usar as variantes `_with`, e por isso `ask`, `ask_gathered`, `ask_gathered_parts` e `continue_turn` ficaram sem uso fora dos testes. O aviso do HEAD, "method `ask_path` is never used", virou "methods `ask`, `ask_path`, … are never used". Marquei os quatro com `#[cfg(test)]`, e o aviso voltou a ser o do HEAD.

## 8. As baterias de tela

Uma rodada isolada de cada, com `node tools/precisao/telas.js --so <nome>`, em sequência, depois do portão, sobre o mesmo binário (fontes `3f5d1db3…`) [verificado]:

| Bateria | Verificações | Tempo | Novas tentativas por CDN |
|---|---|---|---|
| 2.1 | 51 | 30 s | 1 |
| 2.2 | 56 | 38 s | 2 |
| 2.3 | 84 | 40 s | 0 |
| 2.3b | 102 | 68 s | 1 |
| 2.4a | 88 | 41 s | 0 |
| 2.4c | 193 | 269 s | 1 |
| 2.4d-0 | 240 | 286 s | 1 |
| 2.4d | 71 | 59 s | 0 |
| g3 | 14 | 5 s | 0 |
| tela-estado | 46 | 7 s | 0 (a linha "pulada" é a esperada: `-- parte B pulada: sem servidor em 8841`) |

**Total: 945 verificações, todas passando, 0 falhas.** As 6 novas tentativas são as do CDN, resolvidas na abertura seguinte, como prevê a RD-171. Na primeira rodada, sobre as fontes `ec3aa0a8…` (seção 9, achado 5), também foram 945 de 945, com 3 novas tentativas. Saída em [dados/telas-parada-2.txt](dados/telas-parada-2.txt).

Nenhuma bateria cria pergunta, cola resposta ou troca o modo. Elas conferem que a página abre sem erro de script e que as vistas do grafo não mudaram, mas não exercitam o que o 5c mudou na página [leitura]. Para isso escrevi a sonda [dados/sonda-perguntas.js](dados/sonda-perguntas.js). Ela trabalha numa cópia da `.studio`, só com o ray tracer e um run novo, como as baterias fazem (`tela-24c.js:144-153`), e usa o mesmo binário. A `withStudio` confere ao fim que a original não mudou. Resultado: **saída 0, 17 passam, 0 falham** [verificado]; saída em [dados/sonda-perguntas.txt](dados/sonda-perguntas.txt).

- Ao abrir o projeto, o modo é Localizar, e o perfil não tem `allow_*`.
- Uma pergunta em Localizar manda `answer_permissions` todo falso. A resposta de `/api/ask` traz `has_query` e não traz a query.
- A query mostrada veio de `GET /api/query` e é o arquivo gravado, byte a byte.
- Trocar para Melhorar não chama `PUT /api/project` e não põe o modo no navegador. A pergunta seguinte manda hipótese e edições, e o `claims/query.json` dela grava as três permissões assim.
- Copiar faz um `GET /api/query` na hora, e o texto copiado é a query gravada.
- Com o `claims/query.json` da 1ª pergunta mudado na cópia depois de preparar, copiar não copia (a área de transferência fica como estava). A pergunta passa a dizer "A query gravada não passou na conferência e não é mostrada nem copiada: …".
- Ao abrir de novo, o modo volta a Localizar. Nenhum erro de script.

O que a sonda não faz: colar resposta, mandar a modelo, as perguntas da cadeia (`/api/continue`) e do lote (`/api/gathered-question`). Elas mandam `answerPermissions(mode)` pelo mesmo caminho (`index.html:4172`, `:4174`, `:4227`, `:6404`), mas não foram exercidas na tela [verificado no código, não na tela].

Duas coisas que a sonda mostrou:

- **A área de transferência do Windows grava LF como CRLF.** Copiada, a query tem 2.880 bytes, e o arquivo tem 2.782: são 98 CRLF, um por linha. Com as quebras normalizadas, o texto é o mesmo. A página copia pelo mesmo `navigator.clipboard.writeText` do HEAD, então isso já acontecia antes [leitura]. A colagem não depende disso: a resposta é conferida contra o `context.json`, não contra a query colada [leitura].
- **Uma pergunta com "Proponha uma mudança." no texto não achou nada na busca** (`FEWER_HITS_THAN_REQUESTED`, 0 de 1), enquanto a mesma pergunta sem essa frase achou. É a busca (congelada, RD-27), não o 5c [leitura]. Na sonda usei a mesma pergunta nos dois modos.

## 9. Achados desta parada

1. **Um erro de sintaxe meu na página, pego antes de qualquer rodada valer.** Ao trocar uma frase em inglês, o apóstrofo de `page's` perdeu o escape (script de edição em heredoc). `node --check` nos 3 scripts da página acusou, e corrigi. Desde então os 3 passam no `node --check` [verificado]. A rodada do portão que estava em curso foi parada e refeita (seção 4).
2. **As perguntas antigas em prosa não mostram mais a query.** No HEAD, `/api/turns` dava o texto de `prepared/bundle/query.json` numa pergunta em prosa (`git show HEAD:crates/librarian-studio/src/store.rs`, `:456`, `:465`). Agora `has_query` só vale para claims (`store.rs:447`). Assim, uma pergunta em prosa (só há na `.studio`; nenhuma rota cria) não mostra nem copia a query [verificado no código; não aberto na página]. A conferência da entrega (`verify_for_send`) é a do claims. Registro e pergunto: fica assim, ou a prosa antiga precisa de uma leitura própria?
3. **A palavra "LACUNA" ainda está na escada congelada.** A string `ladder.lacuna` da página (`index.html:1470`) e os comentários de `ladder.rs` são da Escada (sem rota desde o passo 1, RD-23, RD-81). Não mexi, por ser congelada. Ela não é a palavra da resposta [leitura].
4. **O modo deixa de ser do projeto.** Duas pessoas no mesmo projeto, ou duas abas, podem perguntar em modos diferentes. Cada pergunta grava o que pediu (`claims/query.json`), e a página mostra "O modo atual desta página é outro" quando difere (`usedView`). Antes, a política do projeto era uma só [leitura]. É o que a D4 decidiu; só registro o efeito.
5. **Duas frases visíveis ainda falavam da "política do projeto".** Eram `builder.modeDiffers` e `route.modeDiffers` (`index.html:1620`, `:1840`), e havia ainda seis comentários antigos (`:704`, `:2950`, `:3077`, `:3575`, `:4094`, `:7633`). Achei-os depois da primeira rodada do portão, das baterias e da sonda, e corrigi: as frases dizem agora "o modo desta página está em …". Como o `index.html` entra no hash das fontes, **rodei de novo o portão, as 10 baterias e a sonda sobre as fontes finais**. Os números das seções 4 e 8 são dessa segunda rodada. A primeira (fontes `ec3aa0a8…`) deu o mesmo: APROVADO, 945 de 945, 17 de 17.

## 10. O que validar

No editor, cada ponto com o que deve aparecer e o que quer dizer se bater:

1. [crates/librarian-llm-engine/src/claims.rs:148-155](../../../crates/librarian-llm-engine/src/claims.rs#L148-L155): `Response` com `answer_schema`, `model`, `answer_permissions` e `claims`, e `deny_unknown_fields` (`:147`). Se bater, a resposta é o v0 da D2 e da D3, e um campo fora dele recusa a resposta inteira.
2. [claims.rs:326-342](../../../crates/librarian-llm-engine/src/claims.rs#L326-L342): o `answer_schema` e o modelo conferidos (`INVALID_RESPONSE_SCHEMA` com `field`); as permissões declaradas e as usadas gravadas; `PERMISSION_NOT_GRANTED` com `declared: true` para a declarada que o pedido não deu, e nenhuma recusa pela diferença. Se bater, é a D3 como você decidiu.
3. [claims.rs:171-189](../../../crates/librarian-llm-engine/src/claims.rs#L171-L189): `refusal` dá uma entrada do catálogo, com `claim_id` nos detalhes. Se bater, o `report.refusals` é a forma da D6.
4. [crates/librarian-llm-engine/src/claims/resolve.rs:22-50](../../../crates/librarian-llm-engine/src/claims/resolve.rs#L22-L50): cada ajuste vira `Notice` com `claim_id`, `evidence_id`, `start_line`, `end_line` e `original` quando moveu. A struct `Resolution` (`:8-20`) não mudou, então o `facts.jsonl` grava como antes.
5. [crates/librarian-llm-engine/src/bin/claims.rs:21-34](../../../crates/librarian-llm-engine/src/bin/claims.rs#L21-L34): o `check` do CLI roda o `resolve` antes e põe `adjustments` quando houver. Se bater, é o achado 2: o CLI e o studio conferem a mesma resposta do mesmo jeito.
6. [crates/librarian-studio/src/main.rs:232-245](../../../crates/librarian-studio/src/main.rs#L232-L245): ausente ou `null` é nenhuma permissão; outro campo ou valor não booleano é `INVALID_REQUEST`. Em `:153`, `:178` e `:190`, as três rotas usam essa leitura; em `:181`, a rota `GET /api/query`. Se bater, é a D4 e a D5 no servidor.
7. [crates/librarian-studio/src/store.rs:1030-1035](../../../crates/librarian-studio/src/store.rs#L1030-L1035): `query` passa por `verify_for_send` antes de ler o texto. Em `:447` e `:456`, `turn()` dá `has_query` e não o texto.
8. [store.rs:1060-1071](../../../crates/librarian-studio/src/store.rs#L1060-L1071): `query.json`, `response.txt` e `send.json` por `publish_immutable`, com `created` e `declared_model` no `send.json`. Se bater, C5 e C6 no envio. A pergunta: `:923-985`. O claims: [crates/librarian-studio/src/claims.rs:231-232 e :270-291](../../../crates/librarian-studio/src/claims.rs#L270-L291).
9. [crates/librarian-studio/web/index.html:3510-3514](../../../crates/librarian-studio/web/index.html#L3510-L3514): o modo é da página, e `answerPermissions` diz o que cada modo manda. Em `:3538-3543`, abrir outro projeto volta a Localizar; em `:3556-3574`, `changePolicy` não chama o servidor; em `:4172-4176`, `:4227` e `:6404`, cada pergunta manda `answer_permissions`. Se bater, é a página da D4.
10. [index.html:2876-2900](../../../crates/librarian-studio/web/index.html#L2876-L2900): `loadQuery` lê de `/api/query` e `copyQuery` lê de novo ao copiar (botão em `:5264-5270`). Se bater, é a página da D5.
11. [index.html:5741-5746 e :5831-5837](../../../crates/librarian-studio/web/index.html#L5831-L5837): as recusas lidas em `refusals`, ou em `issues` num `check.json` antigo; os ajustes lidos em `adjustments`, e o antigo sem ajuste (D6).
12. [crates/librarian-ingest/src/envelope.rs:561](../../../crates/librarian-ingest/src/envelope.rs#L561): a nota termina em `{place}.`, sem a frase para o modelo (achado 1).
13. [parada-1.md, seção 11](parada-1.md): as suas decisões registradas como você as disse.
14. Comandos que você pode repetir:
    - `cargo test --workspace --locked` deve dar saída 0 e 552 passam.
    - `node docs/reports/passo-05c/dados/sonda-perguntas.js` deve dar saída 0 e "17 passam, 0 falham". Ela compila o `target/release` e precisa do Chrome, como as baterias.
    - `node docs/reports/passo-05c/dados/conferir-answer-v0.js` deve dar "10 de 10".
15. Os achados 2 e 4 (seção 9): a prosa antiga sem query, e o modo que deixou de ser do projeto. O achado 2 pede a sua decisão.

Sem commit. Para fechar, espero o "validado".

## 11. O fechamento (04/12/2026)

A Parada 2 foi validada pelo usuário. As decisões do fechamento:

**O CI (RD-172).** Em `.github/workflows/ci.yml:10`:

- antes: `      - uses: actions/checkout@v4`
- depois: `      - uses: actions/checkout@v6`

Só essa linha mudou (`git diff .github/workflows/ci.yml`: 1 linha a menos, 1 a mais). Nada de clippy, fmt ou cache, e nada instalado. **Motivo:** os dois jobs do CI do `15d4a4a` terminaram com o aviso de que o Node.js 20 está aposentado e o `actions/checkout@v4` foi forçado a rodar no Node.js 24. O `@v6` é a versão mais nova e roda no Node.js 24.

**Os achados da seção 9:**

- **Achado 2 (RD-185):** as perguntas antigas em prosa ficam sem mostrar a query. **Recusada:** uma leitura própria para a prosa antiga.
- **Achado 3 (RD-186):** "LACUNA" fica na Escada até o passo 8 (código congelado, RD-27). É uma exceção justificada no `grep` de português da seção 6, como os prefixos da RD-161.
- **Achado 4:** só registrado (efeito da D4, RD-176).

**As decisões** entram como RD-172 a RD-186 em `docs/plano/decisoes.md`.

**A linha de base não é regravada:** nenhuma contagem mudou (seção 4).

**Os documentos do fechamento:**

- `docs/plano/00-estado.md`: o 5c concluído, o passo 5 inteiro concluído, e o próximo trabalho, a sessão de documentação da spec do 5d.
- `CLAUDE.md`, "Comandos": fontes, testes, a linha das perguntas pela API e o checkout do CI.
- `docs/plano/desenho.md`, seção 10, e a `spec-05`: o `answer_schema` definido.
- `docs/plano/PLANO.md`: o 5c feito, "o que o passo decidiu: RD-172 a RD-186", e a nota da RD-180 em "Depois do passo 8".
- Os READMEs não mudam: nenhum cita o que mudou (`grep` por `LACUNA`, `allow_`, `/api/turns`, `/api/query`, `schema_version`, `answer_permissions`, `claims check`).

**O que ficou guardado** em `C:\Users\beatl\librarian-gabaritos\passo-05c\` (com `LEIAME.txt`): os relatórios das duas rodadas do portão, as saídas das baterias, a sonda, o ajv e a lista dos `librarian-*` do `%TEMP%`.
