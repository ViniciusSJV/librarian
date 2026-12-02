# Spec do passo 4: marca de teste e `unique` tracejada (o 2.4f)

**Estado:** Parada 3 da sessão de documentação, validada pelo usuário em 30/11/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md). Classificação: [classificacao.md](classificacao.md), parte A (A-muda 1, 2, 7, 9; F1, F3) e C (C-muda 1). Relatórios citados: [03](../reports/mapeamento/03-ligacoes.md) seções C, E e H, [04](../reports/mapeamento/04-gabarito-2.4e.md) J5, [06](../reports/mapeamento/06-extrator.md) D1; [docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 2 (as tracejadas por causa, RD-72).

## Objetivo

Marcar o código de teste também pelo lugar, guardando o critério; fazer a regra ler a marca; tirar o `unique` da linha cheia, que vira tracejada com "fora do projeto" como opção; e fazer o descarte por regra virar linha cheia para fora.

## RD que cumpre

RD-8 (o `unique` vira tracejada; dublê de teste não é alvo de produção), RD-16 (a marca de teste pelo lugar, com o critério), RD-62 (o descarte "fora do projeto, por regra" é linha cheia com o alvo `OUT_OF_PROJECT`). Também a A-muda 2 da classificação (a tracejada por homônimo ganha "fora do projeto", RD-9).

## Por que (as medições)

- **O `unique` é a origem de todos os links falsos de linha cheia de hoje:** 4 de 4 nas amostras validadas; 42 de 42 candidatos do gabarito do 2.4e, fora de testes; os 18 usos ligados falsos da amostra de usos (classificação A, "Duas medições"; relatórios 03, E, e 04, J5). Ficam linha cheia `import`, `scope`, `receiver`, `type` e `trait_default`: nenhum falso nas duas medições (RD-8).
- **FM-1 (dublê de teste):** 17 dos 42, no Healthchecks; o `FakeCurl` (`hc/lib/tests/test_curl.py:13-43`) sai com `is_test: false` e a regra liga a ele as chamadas de `hc/lib/curl.py` (relatório 06, D1). O Healthchecks tem 469 símbolos de teste sem marca.
- **FM-2 (método de biblioteca com o nome de um do projeto):** 13 no Healthchecks, 12 no ray tracer (`Vec::len` → `Groups::len`, `f64::clamp` → `Color::clamp`).

## O que muda

1. **A marca de teste** (RD-16):
   - hoje: Rust, só o atributo `#[test]` (`crates/librarian-ingest/src/extractors/rust.rs:245`); Python, só o nome `test*`/`Test*` ou uma classe em volta `Test*` (`extractors/python.rs:794-795`); o lugar nunca conta (relatório 06, D1);
   - passa a contar o lugar: pastas `tests/`, arquivos `test_*.py`, `*_test.py`, `*_tests.py` e `conftest.py`; no Rust, o que está dentro de `#[cfg(test)]`;
   - cada símbolo marcado guarda o critério (`name`, `attribute`, `folder`, `file`; o `is_test.criterion` do contrato v0), porque um projeto pode ter código de produção numa pasta `tests/`;
   - a edition grava `is_test` em `symbols.jsonl` (`lib.rs:120-131`, `deny_unknown_fields`): o critério é campo novo (versão nova do formato, como no passo 3).
2. **A regra lê a marca** (RD-8, MAP-Q11): uma chamada de código de produção não pode ser ligada com certeza a um símbolo que só existe nos testes; o motivo é `TEST_ONLY_CANDIDATE` (RD-98). Hoje a regra não lê `is_test` (`resolve.rs` não aparece entre os leitores; relatório 06, D1, MAP-O64).
3. **O `unique` pelo nome vira tracejada** (RD-8; **corrigido pela RD-121** no passo 4, Parada 1: só o `unique` em que nada além do nome escrito decide; o que o import, o escopo, o módulo ou o tipo do receptor confirmam continua linha cheia, com o rótulo e o `basis` de quem confirmou; a prova está na RD-121): a resolução `unique` (`resolve.rs:226-227`, "o nome escrito só combina com esta declaração") deixa de ser linha cheia; a ligação é tracejada, com a candidata, `out_of_project_possible` (RD-9) e o motivo `SINGLE_SAME_NAME_CANDIDATE` (RD-98). Hoje o `unique` está em `SETTLED` (`resolve.rs:30`), lido pelo envelope (`envelope.rs:226`) e pelo dono (`owner.rs:405`), e é seguido pelo percurso (`graph/v2.rs:567`: só o `homonym` não é seguido).
4. **A tracejada por homônimo** (`homonym` com `basis: "graph_edge"`) ganha também a opção "fora do projeto" (A-muda 2; RD-9).
5. **O descarte por regra vira linha cheia para fora** (RD-62; a lista exata na RD-123: também o receptor importado de fora; a variável local fica lacuna): quando o escopo (`resolve.rs:2061`), o tipo (`:2077`) ou a cadeia (`:2051`) descartam as candidatas, a ligação é `full` com `target: "OUT_OF_PROJECT"`, o `basis` e a evidência dizendo por quê. Hoje sai como `no_candidate_in_project`, o mesmo motivo de "nenhum nome igual" (`graph/v2.rs:423`, `:431-434`; MAP-O18). "Não achei nada" continua lacuna (`NO_CANDIDATE_IN_PROJECT`). O percurso não segue a linha para fora.
6. **Os 3 testes que fixam um resultado falso** como esperado (só o terceiro é corrigido neste passo, RD-127): `tests/resolve.rs:324`, `usos_2_4d.rs:304-305`, `retorno_2_3c.rs:515` (relatório 03, F; A-muda 9; a linha corrigida pela RD-127). São reescritos junto com a mudança, não antes.
7. **O leitor do portão** (ver abaixo): a classificação muda neste passo.
8. **As chamadas no nível do módulo entram no grafo** (RD-58, RD-113; a forma na RD-126: um símbolo `module` só nos arquivos com ocorrência sem dono, fora dos `contains`; entram todas as ocorrências sem dono): hoje a ocorrência sem declaração em volta não entra (`crates/librarian-ingest/src/graph.rs:321`; ex.: `register_converter(…)` em `hc/api/urls.py:30`). Entram com o módulo como dono, pela regra que o passo 3 escreveu e testou (`` `hc.api.urls`/ ``). A chamada dentro de uma variável do módulo continua com a variável como dono. A contagem delas, nos dois projetos, entra na previsão da Parada 1.

## O que não muda

- As outras origens de linha cheia (`import`, `scope`, `receiver`, `type`, `trait_default`).
- As fixtures (RD-57): a verdade não muda; muda como o portão compara a resposta com ela.
- O percurso não ganha visto (é do passo 6) nem ponta "não seguida" declarada (passo 7).
- FM-2 sem tipo escrito (o receptor de biblioteca, A-falta F2) não é resolvida aqui: com o `unique` tracejado, ela deixa de ser linha cheia falsa; reconhecer o tipo de fora fica para depois.
- **As 26 tracejadas (a)** (RD-72: o tipo está disponível para a régua e a regra não o lê): continuam tracejadas aqui. São do [passo 4b](spec-04b-tipo-escrito.md) (RD-76), que vem logo depois e usa a classificação nova do portão deste passo.

## Paradas da sessão de implementação

- **Parada 1 (a previsão, só leitura):** contar, nos dois projetos, quantas ligações mudam de estado (o `unique` que vira tracejada, por linguagem e fora de testes; os descartes que viram linha cheia para fora; os símbolos que ganham marca de teste, por critério; as chamadas no nível do módulo que entram no grafo, item 8, por projeto); listar as chamadas da amostra que mudam de categoria no portão, uma a uma, com a categoria nova prevista; propor a regra nova de classificação do portão (abaixo) e a forma da marca na edition; **rodar o portão com a classificação nova sobre o código de hoje, sem mudar a regra**, e mostrar que dá o mesmo veredito e as mesmas contagens da linha de base. Pare para o usuário validar a previsão e a classificação.
- **Parada 2 (o código):** a marca, a regra, o `unique`, o descarte, os 3 testes; o portão com a classificação nova; as baterias; o relatório comparando o medido com o previsto (toda diferença explicada).

## Critério de pronto

- Nenhuma linha cheia vinda de `unique` pelo nome (RD-121). Na amostra validada, os 4 links falsos de linha cheia somem; os 18 usos ligados falsos deixam de ser ligados.
- O `FakeCurl` e os 469 símbolos de teste sem marca do Healthchecks marcados, com o critério; nenhuma chamada de produção ligada com certeza a símbolo de teste.
- As chamadas da verdade `externo` que a regra descarta saem como linha cheia para fora.
- Toda mudança de categoria no portão está na previsão da Parada 1.
- `cargo test --workspace --locked` passa; as baterias passam ou a mudança delas está explicada.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

**Este é o primeiro passo que muda as ligações de propósito**, e a regra de hoje do portão o reprovaria:
- o portão classifica pela `resolution` (`tools/precisao/portao.js:34-56`) e trata o `unique` como ligado (`:20`, `LINKED`); um `unique` certo que vira tracejada cai, pela regra de hoje, em `ambigua` (`:46`), e "corretas diminuírem" reprova (a regra está no relatório do portão, "Regra do portão");
- o estrato da amostra também usa o `unique` (`portao.js:27`).

Por isso, na Parada 1, a proposta de uma **classificação nova**, validada pelo usuário antes do código (exceção da DEC-34, caso a caso). **Antes de qualquer mudança na regra**, a classificação nova roda sobre o código de hoje (as fontes do fim do passo 3) e tem de dar **o mesmo veredito e as mesmas contagens da linha de base**; se não der, a classificação está errada, não a regra. Só depois disso a regra muda. A classificação proposta pode, por exemplo, separar "linha cheia certa", "tracejada com o alvo certo entre as candidatas", "linha cheia para fora certa" (contra a verdade `externo`) e "link falso de linha cheia". Com ela, o portão mede: `link_falso` de linha cheia cai (os 4 de hoje vêm do `unique`); nenhuma chamada some; a verdade `externo` é comparada com a linha cheia para fora (RD-62). O veredito antigo e o novo saem lado a lado no relatório, como o portão já fez na DEC-40 (`portao.js:61-77`, `classifyBefore40`; `:395-401`).

## Riscos

- **O percurso para em todo `unique`** se a tracejada deixar de ser seguida já aqui (hoje só o `homonym` não é seguido, `graph/v2.rs:567`). Até o passo 6 não há visto; até o 7, não há ponta declarada. Uma queda grande no que o `/api/calls` alcança muda a página e as baterias. Decisão na Parada 1 (ver "Conferências do usuário").
- **O envelope e o dono usam o `SETTLED`** (`envelope.rs:226`, `owner.rs:405`): sem o `unique`, o envelope perde ligações até ler as ligações guardadas (passo 7, RD-40).
- **A marca por pasta erra** num projeto com produção dentro de `tests/`: por isso o critério fica gravado, para conferência.
- **O gabarito do 2.4e** classifica pelo `unique` (`gabarito/medir.js:169`, `:402`): refazer a comparação depois deste passo pede ajustar o `medir.js`.

**Decidido na Parada 1 (02/12/2026):** RD-121 a RD-131 (relatório `docs/reports/passo-04/parada-1.md`). O percurso segue a tracejada pelo nome até o passo 7 e nunca a `TEST_ONLY_CANDIDATE` (RD-129); a régua do portão na RD-130; a marca na edition, perfil v11 (RD-131).

## Conferências do usuário

- A previsão da Parada 1 (as chamadas da amostra que mudam de categoria).
- A classificação nova do portão (exceção da DEC-34).
- Se, até o passo 7, o percurso continua seguindo o `unique` tracejado (para não encolher o que a página mostra) ou passa a parar nele já aqui.
- A lista dos símbolos marcados como teste por pasta ou arquivo no Healthchecks (amostra), para conferir o critério.
