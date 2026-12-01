# Spec do passo 2: inglês e catálogo

**Estado:** Parada 3 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Relatório [09](../reports/mapeamento/09-inventario-mensagens.md) inteiro (é a lista de trabalho deste passo). Desenho: [desenho.md](desenho.md), seções 8 e 10.

## Objetivo

Passar para o inglês tudo o que o back-end produz para fora, inclusive o congelado, e trocar cada aviso, limite, recusa e erro por uma entrada do catálogo único: identificador fixo `UPPER_SNAKE`, tipo, frase curta em inglês e detalhes estruturados, com a lista de identificadores fechada no schema do contrato v0.

## RD que cumpre

RD-20 (back-end em inglês; identificador fixo), RD-26 (recusas com identificador), RD-38 (frases fixas, nunca texto montado na hora), RD-39 (os nomes no código: "Portão 1" e "Portão 2" viram conferências), RD-42 (nomes em inglês para o ciclo da lacuna), RD-54 (catálogo único e versionado), RD-60 (cinco tipos; cada lugar usa só os seus), RD-61 (traduz tudo o que fica, inclusive o congelado), RD-62 (o nome do `basis` da linha cheia para fora), RD-63 (13 selos), RD-64 (os textos da captura do graph-engine também), RD-74 (o aviso dos tipos de relação não calculados).

## O que muda

1. **O catálogo** (proposta de forma, a fechar na Parada 1):
   - um tipo no código com todas as entradas (identificador, tipo, frase), de onde saem as mensagens; nenhuma mensagem para fora fora dele;
   - o schema do contrato (`docs/plano/contrato/delivery-v0.schema.json`, feito na Parada 4 desta sessão) passa a listar os identificadores de `gap` e `cut` (o `CatalogId` vira `enum`) e o `basis` como lista fechada (desenho, seção 10, "Para depois");
   - um teste confere que o catálogo do código e o do schema são iguais;
   - **o tipo de relação** (RD-74): o `relation_kind` da ligação (`call`, `field_read`, `field_write`, `control_dependence`) e o `call_kind` (`calls`, `instantiates`, `decorates`) já estão no schema v0 (emenda da documentação 2). Este passo põe no catálogo o aviso `RELATION_KIND_NOT_COMPUTED` (tipo `cut`, com o tipo em `details.relation_kind`, sem `continue_from`, fora do ciclo da lacuna) e confere que o código produz os três `call_kind` com esses nomes (hoje o `relation` de `graph/v2.rs:393-402`). Também entra na lista o motivo das tracejadas de tipo só inferido do passo 4b (o nome, na Parada 1, junto dos outros);
   - **o prazo das correções do v0** (RD-74): neste passo, só são correções do v0 as duas que a RD-58 deixou abertas (`decisoes.md:809`): o `CatalogId` e o `basis` como listas fechadas. Qualquer outra mudança no contrato, neste passo ou depois, é versão nova; do fim deste passo em diante, o v0 não aceita mais correções.
2. **Os identificadores**, a partir das tabelas do relatório 09 (seções A a M), com os ajustes das RD-60 a RD-63:
   - **`gap` e `cut`** (a entrega): seções A, C, D, E e F do relatório 09;
   - **`refusal` e `adjustment`** (o resultado do portão de claims): seção J (os 40 códigos da conferência, só passados a `UPPER_SNAKE`; os 4 de permissão em `PERMISSION_NOT_GRANTED`; os 4 de `claims/resolve.rs:48-63` como `adjustment`); seções H e K;
   - **`error`** (a resposta de erro das rotas): seções C, F, G, H, I e L. Hoje toda rota que falha devolve `{"error": texto}` com 400 (`crates/librarian-studio/src/http.rs:43-44`, `main.rs:101`; MAP-O121): passa a devolver a entrada do catálogo;
   - **o `OUT_OF_PROJECT_DISCARDED`** deixa de ser lacuna: vira o `basis` (ou motivo) da linha cheia para fora (RD-62); a ligação em si muda no passo 4;
   - **os selos**: os 13 do v0 (RD-58, RD-63). Os textos de escopo que não viraram selo saem ou viram lacuna local, como nas seções E, F, I e J do relatório 09.
3. **O inglês**, além das mensagens:
   - os valores de campo em português que saem para fora: o `type_rule` (`parametro`, `anotacao`, `construtor`, `caminho`, `retorno`, `campo`, `item`, `variante`, `propriedade`, `super`, `cls`, `classe`; produtores em `rust.rs:724`, `:847-854`, `:1006`, `:1029`, `:1118-1123`, `python_types.rs:264`, `resolve.rs:1010-1044`; relatório 03, C); outros que a Parada 1 achar;
   - os prefixos "Portão 1", "Portão 2" (`facts.rs:55`, `:139`, `:202-221`) e "H1", "H2", "H3" (`check.rs:71`; `store.rs:1079-1081`): viram identificadores de conferência (RD-39; MAP-O124);
   - os logs e as saídas de início do processo (`main.rs:51-74`);
   - o módulo do ciclo da lacuna (vindo do `ladder` no passo 1) e o valor que o registro de evidência grava (`crates/librarian-ingest/src/evidence.rs:848`) (RD-42).
4. **Os testes que fixam texto** mudam junto, só nos textos fixados: a conferência byte a byte do query (`claims::verify`); as fixtures `legacy-v0.1` do graph-engine (`tests/fixtures/legacy-v0.1/`, lidas por `legacy_exports.rs:8-11`; relatório 02, MAP-O14); os testes que comparam mensagens.
5. **A página** (o front, que pode ficar em português, RD-20): passa a traduzir pelo identificador, de um lugar só (RD-60). Hoje ela já traduz os códigos da conferência por uma tabela (`index.html:5616-5746`), com dois códigos sem texto (MAP-O91).

## O que não muda

- **O texto de instruções da pergunta e o campo `language`** (RD-82): ficam fora da tradução deste passo (RD-61), para não mudar os bytes que o `claims::verify`, as fixtures congeladas e as 14 perguntas da `.studio` conferem antes do passo 5. São as instruções do `librarian-llm-engine/src/claims.rs` (com `claims/english.rs`, `edits.rs`, `location.rs`, `patch.rs`, `text.rs`) e as 4 padrão do `graph_engine.rs`.

- **As ligações.** Nenhuma regra, nenhum grafo: é tradução e troca de forma.
- **O que é dado** (RD-20): a pergunta na língua em que chegou; o código analisado; as fixtures e o gabarito (RD-57: as fixtures ficam intocadas, mesmo com chaves em português, como `ocorrencia` e `alvo`, porque são verdade validada lida por `tools/precisao/`, fora do back-end).
- **O que saiu no passo 1** não é traduzido (RD-61).
- **O congelado** (RD-27) só muda nos textos; nenhuma melhora. A Parada 1 lista os arquivos congelados que a tradução toca (condição da RD-61). Pelo relatório 09: `librarian-studio/src/lexicon.rs` (a conferência do léxico, `:125-197`), `librarian-ingest/src/search.rs` (a busca), `librarian-studio/src/facts.rs` (o acervo), `librarian-ingest/src/inventory.rs` (`:350-361`), a captura do graph-engine (`capture.rs`, `filesystem.rs`; RD-64).

## Paradas da sessão de implementação

- **Parada 1 (o catálogo, só documento):** conferir o relatório 09 contra o código depois do passo 1 (o que saiu, o que mudou de linha); propor a lista final de identificadores, com tipo, frase em inglês e campos de detalhe; listar os arquivos congelados tocados e os testes que fixam texto. O usuário valida os nomes (RD-54: "os nomes finais, para o passo 2").
- **Parada 2 (o código):** o catálogo no código e no schema; as mensagens trocadas; os valores de campo traduzidos; a página traduzindo pelo identificador; os testes ajustados; o portão; as baterias.

## Critério de pronto

- O `grep` das marcas de português do relatório 09 (o script `lits.js` do método, sobre `crates/` sem os testes) não acha texto em português que saia para fora; o que sobrar está justificado (ex.: dado do projeto analisado).
- Toda mensagem para fora vem do catálogo; o teste "catálogo do código = catálogo do schema" passa.
- `cargo test --workspace --locked` passa; as baterias que ficam passam.
- O portão de precisão: APROVADO, com as mesmas contagens.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**As ligações não mudam** (RD-20: "o portão de precisão mostrando que as ligações não mudaram"). Mesmas contagens da linha de base. O portão lê o `/api/calls` pela `resolution`, pelo `relation` e pelo rótulo do alvo (`tools/precisao/portao.js:17-56`, `lib.js:87`, `:109-125`): se um desses nomes mudar, o leitor do portão muda no mesmo passo, com a prova de que o veredito é igual sobre a linha de base. Os valores do `relation` de hoje são os do `call_kind` do contrato, com os mesmos nomes (RD-74); o leitor do portão não muda por isso. Os valores de `type_rule` não entram no veredito do portão; quem lê o valor é o `estrato-unique.js:61` (e o gabarito só testa se existe, `gabarito/medir.js:169`, `:402`).

## Riscos

- **Volume:** o relatório 09 tem cerca de 700 textos distintos; a maior parte sai no passo 1 ou vira poucos identificadores com detalhes (`INVALID_REQUEST`, `EVIDENCE_RECORD_INVALID`).
- **A página e as baterias leem textos:** uma bateria que compara uma frase em português do back-end quebra. A Parada 1 lista essas comparações (`grep` nas baterias vivas).
- **Os bytes do query e dos registros mudam** (RD-20): os registros antigos da `.studio` podem deixar de abrir (RD-21 aceita); a `.studio` original não é tocada, só a cópia.
- **Tocar o congelado** sem melhorar: a regra é traduzir; qualquer correção achada vai para a lista de pendências, não para o código.

## Conferências do usuário

- A lista final de identificadores, tipos e frases (Parada 1).
- A lista dos arquivos congelados tocados (RD-61).
- Os valores de campo traduzidos (ex.: `type_rule`) e os nomes do módulo do ciclo da lacuna (RD-42).

## Fechamento (01/12/2026)

O que o passo fez diferente do que está acima, por decisão do usuário na Parada 1 ([parada-1.md](../reports/passo-02/parada-1.md), seção 12; [parada-2.md](../reports/passo-02/parada-2.md); RD-92 a RD-105):

- **O que está gravado ficou como estava** (RD-92): os textos e códigos que entram no query, no bundle, no pacote, na sugestão, no `facts.jsonl` e na saída da busca (as frases das fichas e os limites do `prepare`, os textos de escopo do graph-engine, o escopo do contexto de claims, a autoria do fato, os códigos do envelope, a nota do dono, as regras embutidas do inventário, os limites e motivos da medição) ficam até o passo 5, como as instruções (RD-82). Os identificadores deles já estão no catálogo. Os textos de escopo do perfil ficam sempre: estão no manifesto de cada edition (`crates/librarian-ingest/src/lib.rs:432-433`).
- **A resposta de erro de uma rota** é `{"error": {id, kind, message, details}}` (RD-93), com o tipo da própria entrada (RD-94).
- **O `basis` e o `CatalogId` fechados no schema** (RD-95, RD-97): as duas únicas correções do v0 neste passo; do fim deste passo em diante, o v0 não aceita mais correções (RD-74).
- **O catálogo tem 135 identificadores** (RD-98, RD-105): os 132 da Parada 1, o `TEST_ONLY_CANDIDATE`, para o passo 4, e os dois códigos de marca que faltavam (`PACKAGE_NOT_PERSISTED`, `SELECTION_NOT_PERSISTED`).
- **O `reason` do `/api/calls`** é o do catálogo (RD-96); o leitor do portão o traduz de volta num lugar só (`tools/precisao/lib.js`, `readCalls`).
- **O código sem rota** (RD-81) foi traduzido no lugar, sem identificador (RD-100).
- **Os nomes do ciclo da lacuna** (RD-101), **das conferências** (RD-102) e **do `type_rule`** (RD-103), e as pequenas (RD-104).
