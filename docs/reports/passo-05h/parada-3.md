# Passo 5h, Parada 3: o fechamento

**Data:** 23/12/2026. **Estado:** a 3a foi validada pelo usuário em 23/12/2026, com o "pode gravar" e as respostas (a) e (a), RD-301 e RD-302. A 3b está feita: a linha de base foi gravada (`fd3b4e17…`) e o portão está APROVADO contra ela. A 3b foi validada pelo usuário em 23/12/2026, com quatro ajustes nos documentos antes do commit. Commit `f553a4e`, no remoto, com o CI verde em Ubuntu e Windows e sem avisos do compilador (seção 19). O passo está fechado.

**Escopo:** o fechamento do passo 5h ([spec-05h](../../plano/spec-05h-type-checking-overload.md), P3). A regra não mudou nesta parada. Nada foi instalado nem baixado; tudo compilado com `--locked --offline`.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** foi escrito antes de medir. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05h\p3\` (com `LEIAME.txt` e `hashes.txt`).

# Parada 3a: até antes do `--gravar-base`

## 1. Resumo

- **O portão:** saída 0, **APROVADO**, só com as 3 mudanças previstas e **0 `link_falso`** nos três projetos [verificado].
- **O Healthchecks e o ray tracer:** nenhuma chamada da amostra muda. As 21 marcas de artefato ficam iguais [verificado].
- **A linha de base candidata:** 28 diferenças contra a de hoje, todas explicadas na seção 5. As contagens do Polar são as da projeção [verificado].
- **Os testes:** 649 passam, 0 falham, 1 ignorado, e 0 avisos do compilador [verificado].
- **A P2b** foi commitada (`168a6b5`), sem push [verificado].
- **Na 3b:** a linha de base gravada só difere da candidata nos três `run_novo`; o portão sem previsão não acha nenhuma mudança; as 10 baterias passam, com 945 verificações [verificado].
- **Depois do commit:** o push, o CI verde e os logs sem avisos (seção 19), e a limpeza das pastas, que liberou 31,5 GB (seção 20).

## 2. O ponto de partida e o commit da P2b [verificado]

| O quê | Esperado | Achado |
|---|---|---|
| HEAD | `8bb5775`, local | igual; o remoto no `3df119d`, pela API pública |
| A P2b sem commit | os 4 arquivos da seção 11 do [parada-2b.md](parada-2b.md) | igual |
| As fontes | `3043fb35…`, 251 arquivos | igual |
| A linha de base | `4726e3e3…` | igual |
| A `.studio` original | `cbf718d9…`, `44c30cc5…`, `77d5301b…`, `57a5546d…` | iguais |

**O commit da P2b:** `168a6b5`, local, sem push, com os três ajustes pedidos. O terceiro mudou um comentário em `crates/librarian-ingest/tests/type_checking_overload_5h.rs:166`, e as fontes passaram de `3043fb35…` a `a12d4187…`. Antes do commit, `cargo test --workspace --locked --offline`: 649 passam, 0 falham, 1 ignorado, 0 avisos do compilador.

## 3. As decisões e a última mudança em `crates/` [verificado]

- **As RD-291 a RD-300** estão no `docs/plano/decisoes.md`, com o texto do pedido. Também: a nota datada na RD-288, o "(decidida depois: RD-294)" na RD-292 e a faixa no cabeçalho. O título dizia "RD-1 a RD-279"; agora diz "RD-1 a RD-300".
- **O comentário do `ladder.rs`:** `crates/librarian-studio/src/ladder.rs:14` diz agora `gap_cycle`, e não `lacuna`. Só o comentário, no mesmo número de linhas.
- **As fontes da P3:** `a12d4187…` → **`3c6d4bb0…`** (251 arquivos). Nada mais em `crates/` muda até o fim do passo.
- **Os testes e os avisos com essas fontes:** `cargo test --workspace --locked --offline`, saída 0: **649 passam, 0 falham, 1 ignorado**. Build de release, saída 0. **0 avisos do compilador** nos dois (RD-290). O log do teste traz duas linhas `warning:` do Git, sobre fim de linha, que um teste do studio provoca.

**As citações das decisões que não batem com o código de hoje.** Não corrigi nenhuma no `decisoes.md`:

| Decisão | O que ela cita | Hoje |
|---|---|---|
| RD-291 | o teste `guard_a_method_with_overload_stays_dashed`, `singletons_5g.rs:373-378` | esse era o nome e o lugar antes da P2; hoje é `a_method_with_overload_reaches_the_body`, `:373-382` |
| RD-294 | `known_ancestor`, `resolve.rs:1228` | `:1231`; a linha 1228 era a do `8bb5775` |
| RD-297 | o teste `limit_c_another_module_s_class_of_the_name_stays_dashed_never_full` | renomeado na P2b: `c_another_module_s_class_of_the_name_is_no_candidate_of_the_import`, `type_checking_overload_5h.rs:160` |

As outras batem: `app/svc.py:11`, `hc/settings.py:41`, `:45` e `:452`, e a linha 215 da spec.

## 4. A previsão e o portão

**[previsão]** `tools/precisao/previsao-passo-05h-p3.json`, gravada em 23/12/2026, 02:44:54 (-0300), antes do portão: sha256 `7c962f214fcca40f62abe6a7475647de4bb36647602deacd8430162e7d7bff03`, com cópia em `…\p3\previsao\`. As PL-057, 064 e 067, de `candidatos_falsos` a `sem_candidato`, e nenhuma outra.

**[verificado]** O portão, das 02:45:36 às 02:57:11 (695 s), sem `--gravar-base`:

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
  --previsao tools/precisao/previsao-passo-05h-p3.json \
  --fontes 3c6d4bb04c3c58fd09378681c06fdccb3b501107a52e1227be9887dc1939ce21 \
  --saida "C:/Users/beatl/librarian-gabaritos/passo-05h/p3/portao-3a"
```

- **Saída 0, APROVADO** contra a `4726e3e3…`. Mudam só a PL-057, a PL-064 e a PL-067, como previsto.
- **0 `link_falso`** nos três projetos, e nenhuma cheia certa a menos.
- **As 21 marcas:** "igual à marca".
- **Os quatro hashes da `.studio` original** são os do começo, e a linha de base continua `4726e3e3…`.
- **Os runs novos:** `20261223-054539` (Healthchecks), `20261223-054907` (ray tracer) e `20261223-054915` (Polar).

## 5. A linha de base candidata [verificado]

`…\p3\linha-de-base-candidata.json`, sha256 `1cac09e98dbe31963eb910dc9dca48dc5d230603be69cd76c8228205e9cc048e`. É o `resultado.json` sem `quando`, `binario` e `previsao`, como o portão grava.

**As contagens do Polar batem com a projeção:**

| | correta | fora_certa | candidatos_falsos | ambigua | sem_candidato | acima do limite, fora | total | cheias certas |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Hoje | 64 | 43 | 17 | 13 | 29 | 14 | 180 | 107 |
| Candidata | 64 | 43 | **14** | 13 | **32** | 14 | 180 | 107 |

O Healthchecks (171 chamadas, 106 cheias certas) e o ray tracer (70 e 57) ficam iguais.

**Todas as diferenças contra a de hoje: 28** (`…\p3\diff-linha-de-base-candidata.txt`):

| Onde (em `projetos.polar`, salvo indicação) | Hoje | Candidata | Quantas | Por quê |
|---|---|---|---:|---|
| `run_novo` dos três projetos | `20261222-…` | `20261223-…` | 3 | o run de cada rodada |
| `amostra`: PL-057, 064 e 067 | tracejada para `polar/kit/address.py:49` | `no_candidate_in_project (0)` | 12 | as 3 previstas; 4 campos em cada: a resposta, a `categoria` e as duas categorias das regras antigas |
| `amostra_contagem` | `candidatos_falsos` 17, `sem_candidato` 29 | 14, 32 | 2 | as mesmas 3 |
| `estimativa_populacao` | 438 e 3.054 | 356 e 3.137 | 2 | as mesmas 3, projetadas |
| `populacao`: `por_resolution` e `por_estrato` | `type` 512, `homonym` 197 | 513, 196 | 4 | uma chamada: `polar/kit/versioning.py:492`, `APIVersion.from_scope(…)`, que passa a cheia para a `def` de corpo |
| `artefatos`: a resposta da PL-174 | 3 candidatas | 1 | 1 | as assinaturas `@overload` saíram; continua artefato |
| `artefatos`: a resposta da PL-187 | 6 candidatas | 2 | 1 | idem |
| `usos.invariante`: `links` e `usos_conferidos` | 3.154 | 2.928 | 2 | as pontas tracejadas que saíram; a P2 refez a conta ([parada-2.md](parada-2.md), linha 71) |
| `niveis.N0-py-overload` (fora dos projetos) | 3 candidatas | 1 | 1 | as duas assinaturas saíram; o alvo é o mesmo |

Contra a rodada da P2b, a candidata só difere nos três `run_novo`: as respostas são as mesmas que você já validou.

## 6. As duas perguntas

### Pergunta 1. O import que aponta para uma variável comum (RD-296)

**O caso.** `from app.a import valor`, e em `app/a.py` o `valor` é uma variável (`valor = make()`). Se `app/b.py` tem uma `def valor`, o Librarian responde "pode ser a de `app/b.py`" (tracejada). A regra não lê o valor da variável, e o nome igual não é evidência.

É como perguntar pelo ramal da Ana do financeiro, achar só uma caixa postal que não se consegue ouvir e receber: "talvez seja a Ana do RH".

**A contagem foi feita** na P2b ([parada-2b.md](parada-2b.md), seção 6), e ainda não havia resposta sua:

| | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Chamadas a uma variável importada | 0 | 0 | 143 |
| **Saem tracejadas para homônimas de outros arquivos** | 0 | 0 | **0** |

Das 143, 140 são lacunas, 2 são cheias certas e 1 é de fora do projeto. Como nenhuma sai errada, os exemplos reais são do que existe (lidos de novo hoje):

| Chamada | A variável | Sai |
|---|---|---|
| `polar/benefit/grant/endpoints.py:23`, `APIRouter(…)` | `polar/routing.py:23`, `= get_api_router_class(APIRoute)` | lacuna, certa |
| `polar/product/service.py:861`, `AccessibleOrganizationID(…)` | `polar/authz/types.py:11`, `= NewType(…)` | lacuna, certa |
| `polar/auth/helpers.py:62`, `validate_email_syntax(…)` | `polar/kit/email.py:20`, `= functools.partial(…)` | lacuna, certa |
| `polar/merchant_migration/importer.py:928`, `SubscriptionRecurringInterval(…)` | `polar/enums.py:101`, `= RecurringInterval` | cheia, certa |

A tracejada errada só aparece no projeto fabricado (`…\p2b\controle\proj\app\uso.py:5`, com a variável em `app/a.py` e a homônima em `app/b.py:1`). As lacunas reais saem certas porque nenhum outro arquivo do Polar tem uma função ou classe com esses nomes [leitura]. A contagem cobre `nome()`, e não `variavel.metodo()`.

- **(a)** Registrar como limite na spec e em "Para acompanhar", e contar de novo a cada projeto novo do portão. Um caso real pede a correção.
- **(b)** Corrigir no passo do `from_session`, num commit próprio, junto das três da RD-300. A resposta passaria a lacuna, como na RD-296. É coerente com a RD-283, mas alarga aquele passo.

**Recomendo (a).** São 0 casos reais, e a tracejada não afirma nada; mas, com uma candidata só, o percurso a segue até o passo 7 (RD-129). A favor da (b): no caso (c) você mandou corrigir com os mesmos 0 casos.

**Resposta do usuário (23/12/2026, RD-301):** opção (a). A diferença para o caso (c): lá o import aponta para uma declaração que não roda; aqui, para um valor que a regra não lê, e o `make()` poderia devolver a homônima.

### Pergunta 2. O texto fixo do relatório do portão

O relatório do portão explica as marcas de artefato e diz para que versão do código elas valem. É como a etiqueta "conferido em" de um extintor: as marcas foram conferidas de novo no 5h (P2, seção 10: 21 antes e 21 depois), mas a etiqueta ainda diz 5g.

Em `tools/precisao/portao.js:499`:
- hoje: "A marca vale para o código do passo 5g (a regra do singleton)";
- proposta: "A marca vale para o código do passo 5h (a regra do `TYPE_CHECKING` e das `@overload`)".

A spec diz que o `tools/precisao/` não muda, fora a previsão e a linha de base. Por isso a decisão é sua.

- **(a)** Mudar, como na RD-278. É só texto: não muda a regra do portão, as fontes nem a linha de base.
- **(b)** Deixar. O relatório continua citando o 5g até o próximo passo que mexer nele.

**Recomendo (a).** Com o texto antigo, quem ler acha que as marcas não foram conferidas no 5h.

**Resposta do usuário (23/12/2026, RD-302):** opção (a), com a troca antes do `--gravar-base`.

## 7. O que você validou na 3a

**No editor:**

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plano/decisoes.md:3457` até a `:3555` (RD-291 a RD-300) | as dez decisões, com o seu texto | a transcrição está fiel |
| `docs/plano/decisoes.md:3427`, na RD-288 | a nota de 23/12/2026, sobre as 0 assinaturas no Healthchecks | a correção da RD-295 está ligada à decisão antiga |
| `crates/librarian-studio/src/ladder.rs:14` | `gap_cycle` | a última mudança em `crates/` é só o comentário |
| a tabela das 28 diferenças (seção 5) | nenhuma linha que você não reconheça | a linha de base pode ser gravada |

**De você, depois disso:**
1. o "pode gravar", para a 3b rodar o `--gravar-base`;
2. a resposta da pergunta 1 (a variável importada);
3. a resposta da pergunta 2 (o texto do `portao.js:499`).

**O que a sessão conferiu e você não precisa refazer:** os testes, os avisos, o portão, a contagem das diferenças, os quatro hashes, as citações das decisões e os exemplos da seção 6.

# Parada 3b: depois do "pode gravar"

## 8. A autorização e as duas respostas [verificado]

- **O usuário validou a 3a em 23/12/2026** e autorizou o `--gravar-base`. As RD-291 a RD-300 foram conferidas pelo Claude no chat, com o texto colado pelo usuário, e estão fiéis. As três citações antigas da seção 3 ficam como estão.
- **As respostas** viraram a RD-301 (o import de uma variável comum) e a RD-302 (o texto do portão), transcritas no `docs/plano/decisoes.md`.
- **Antes de gravar, nada tinha mudado:** HEAD `168a6b5`, fontes `3c6d4bb0…` (251 arquivos), linha de base `4726e3e3…` e os quatro hashes da `.studio`.
- **O texto do `tools/precisao/portao.js:499`** cita agora o passo 5h. Só essa frase mudou; o `node --check` passa e as fontes continuam `3c6d4bb0…`.

## 9. A linha de base gravada [verificado]

- **O portão que gravou**, das 14:22:40 às 14:35:25 (765 s): o comando da seção 4 com `--gravar-base tools/precisao/linha-de-base.json`. **Saída 0, APROVADO**, só as 3 previstas, 0 `link_falso`.
- **A gravada:** sha256 **`fd3b4e17e6add0adfeab48e4faa9b110447d593d1da31229b425cd95c3f1c2ef`**, com cópia em `…\p3\linha-de-base-gravada.json`.
- **Contra a candidata `1cac09e9…`, 3 diferenças**, todas em `run_novo`: `20261223-172245` (Healthchecks), `20261223-172655` (ray tracer) e `20261223-172704` (Polar).

## 10. O portão sem previsão, contra a linha de base nova [verificado]

Das 14:35:25 às 14:47:03 (698 s): **saída 0, APROVADO**. "Chamadas da amostra que mudaram de categoria: Nenhuma." 0 `link_falso` nos três projetos e as 21 marcas iguais. O relatório já traz a frase nova da RD-302.

## 11. As 10 baterias de tela [verificado]

Uma por vez, depois do portão, com `node tools/precisao/telas.js --so <nome>`. **As 10 passam: 945 verificações, 0 falhas**, o mesmo total do 5g.

**A diferença contra o 5g:** 11 novas tentativas por CDN, contra 0 lá. Em todas, a página não conseguiu buscar o ELK em `cdn.jsdelivr.net` e abriu de novo, como manda a RD-73. É a rede, não o código: as aberturas seguintes passaram, e nenhuma bateria parou.

| Bateria | Verificações | Falham | Novas tentativas | Tempo |
|---|---:|---:|---:|---:|
| 2.1 | 51 | 0 | 0 | 27 s |
| 2.2 | 56 | 0 | 2 | 42 s |
| 2.3 | 84 | 0 | 0 | 40 s |
| 2.3b | 102 | 0 | 1 | 59 s |
| 2.4a | 88 | 0 | 0 | 40 s |
| 2.4c | 193 | 0 | 3 | 276 s |
| 2.4d-0 | 240 | 0 | 4 | 286 s |
| 2.4d | 71 | 0 | 1 | 65 s |
| g3 | 14 | 0 | 0 | 5 s |
| tela-estado | 46 (a parte B pulada, como deve) | 0 | 0 | 7 s |

## 12. Os documentos

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | as RD-291 a RD-302, a nota na RD-288 e as faixas |
| `docs/plano/spec-05h-type-checking-overload.md` | o estado; o `overload` só sem `as`; o `import *`; o `runtime_bindings`; as RD-296 e RD-298 no item 2; a parada P2b; os limites das RD-295, 299, 300 e 301 e o do `a.C()`; as exceções da RD-302; as citações de linha |
| `docs/plano/00-estado.md` | o bloco do 5h, o próximo trabalho, "Para acompanhar" e "Dados fora do Git" |
| `docs/plano/PLANO.md` | a linha do 5h, a RD-300 na linha do `from_session` e as citações |
| `CLAUDE.md` | as fontes, as decisões, os 21 artefatos do Polar, o portão e os testes |
| `tools/precisao/README.md` | a linha de base e as previsões do 5h |
| `parada-2b.md` | o hash do commit |
| `README.md` e `README.pt-BR.md` | a linha do 5h, para `done` e `feito` (RD-90) |

**Sem mudança, e por quê:**
- `parada-1.md`: o cabeçalho e a seção 13 já dizem "fechada", com o run 131.
- `parada-2.md`: a seção 6 já diz que o exemplo é o da segunda lacuna, a da linha 392.
- `crates/librarian-ingest/README.md`: não cita a linha de base nem a regra que mudou.

**Uma diferença contra o pedido:** ele dizia que o `execution.rs:444` hoje é a `:445`. Conferi no código: a linha que usa a chave do projeto é a **`:447`**, e a função `copies` vai da `:605` à `:609`. O 444 valia no passo 2; a linha já tinha andado antes da P1. Escrevi as certas no `00-estado.md` e no `PLANO.md`.

**O que a P2 e a P2b deixaram para a P3:**

| De onde | Item | Situação |
|---|---|---|
| P2, seção 12 | a contradição do "com ou sem `as`" na spec | feito |
| | o número de assinaturas do Healthchecks na spec | feito: 0 (RD-295) |
| | a linha de base e o portão contra ela | feito (seções 9 e 10) |
| | as baterias e os documentos | feito, com os READMEs da raiz |
| | o tempo do portão | registrado: 695 s na 3a; 765 s e 698 s na 3b |
| | as pastas temporárias | só listadas (seção 17) |
| P2b, seção 9 | transcrever as decisões | feito |
| | as correções, os limites e as três situações na spec | feito |
| | as pastas temporárias | só listadas (seção 17) |

**Conferido por você no fonte** (RD-155, "fonte"; 23/12/2026):
- na P2: `polar/backoffice/components/_navigation.py:46`, `polar/checkout/service.py:267`, `polar/kit/address.py:47-55`, `polar/webhook/service.py:936` e `crates/librarian-ingest/tests/singletons_5g.rs:373-382`;
- na P2b: `polar/enums.py:101` e `crates/librarian-ingest/tests/type_checking_overload_5h.rs:160-168`.

## 13. As 18 marcas `#[allow(dead_code)]` antigas [verificado]

Só a lista; nada mudou nelas. Todas estão em módulos guardados (RD-23, RD-81). As linhas são as da marca.

| Onde (`crates/librarian-studio/src/`) | O que ela cala |
|---|---|
| `execution.rs:34` | a struct `ReadExecution`, sem uso desde o passo 5a |
| `instrument.rs:25` | o campo `protect`, do perfil |
| `instrument.rs:55` | a constante `LANGUAGE` |
| `instrument.rs:60` | a constante `SHARED_LINE` |
| `instrument.rs:64` | a constante `NO_COVERAGE_LIMIT` |
| `instrument.rs:67` | a constante `NO_PASSES_LIMIT` |
| `instrument.rs:79` | a função `body_brace` |
| `instrument.rs:209` | a função `holder` |
| `instrument.rs:222` | a função `by_calls` |
| `instrument.rs:236` | a função `count_kind` |
| `instrument.rs:253` | a função `planned_lines` |
| `instrument.rs:267` | a função `calls_by_symbol` |
| `instrument.rs:282` | a função `hotspots` |
| `instrument.rs:369` | a struct `Tally` |
| `instrument.rs:380` | o método `Tally::add` |
| `instrument.rs:393` | a função `zero_of` |
| `instrument.rs:406` | a função `shared_series` |
| `instrument.rs:420` | a função `coverage` |

## 14. O critério de pronto da spec

| Critério | Situação |
|---|---|
| `link_falso` em 0 nos três projetos; nenhuma cheia certa a menos | cumprido (seções 4, 9 e 10) |
| Mudam só as 3 previstas; as marcas só com a sua aprovação | cumprido: as 3, e as 21 marcas iguais |
| As linhas cheias novas conferidas, com 0 falsas | cumprido na P2: 122, com 119 pelo mypy e 3 no fonte |
| O Healthchecks e o ray tracer sem resposta diferente | cumprido na P2 e na P2b, chamada a chamada; na P3, nas amostras |
| O grafo e a edição iguais; o catálogo e o contrato sem mudança | cumprido: os grafos na P2 e na P2b; o catálogo e o contrato pelo `git diff` contra o `5e487c5` |
| O `tools/precisao/` sem mudança, com as exceções da RD-302 | cumprido; o README de lá só registra a linha de base e as previsões |
| `cargo test` e build de release sem aviso | cumprido (seções 3 e 15) |
| Os quatro hashes da `.studio` iguais | cumprido (seção 15) |
| A linha de base gravada com a sua aprovação, e o portão contra ela | cumprido (seções 9 e 10) |
| As 10 baterias sem falha | cumprido: 945 verificações, 0 falhas (seção 11) |
| O CI verde depois de cada push | cumprido: a P1 no run 131; a P2, a P2b e o fechamento juntos, no run 132 (seção 19) |

## 15. O que mudou em cada crate e as conferências do fim (RD-91) [verificado]

| Crate | No passo inteiro | Na P3 |
|---|---|---|
| `librarian-ingest` | a regra, o detalhe da lacuna, as duas correções e os testes | nada |
| `librarian-studio` | a limpeza da P1 | um comentário, `src/ladder.rs:14` |
| os outros | nada | nada |

- **Os testes no fim:** `cargo test --workspace --locked --offline`, saída 0: 649 passam, 0 falham, 1 ignorado, 0 avisos do compilador.
- **As fontes:** `3c6d4bb0…` (251 arquivos), as mesmas da 3a.
- **A `.studio` original, no fim:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…` e `facts.jsonl` `57a5546d…`, iguais aos do começo.

## 16. Os arquivos e a mensagem do commit

São 14 arquivos. O `git status`:

```
 M CLAUDE.md
 M README.md
 M README.pt-BR.md
 M crates/librarian-studio/src/ladder.rs
 M docs/plano/00-estado.md
 M docs/plano/PLANO.md
 M docs/plano/decisoes.md
 M docs/plano/spec-05h-type-checking-overload.md
 M docs/reports/passo-05h/parada-2b.md
 M tools/precisao/README.md
 M tools/precisao/linha-de-base.json
 M tools/precisao/portao.js
?? docs/reports/passo-05h/parada-3.md
?? tools/precisao/previsao-passo-05h-p3.json
```

A mensagem:

```text
docs: passo 5h, o fechamento; a linha de base regravada e as RD-291 a RD-302

A linha de base passa a ser a do passo 5h, com a aprovacao do usuario: no
Polar, a PL-057, a PL-064 e a PL-067 vao de candidatos_falsos a
sem_candidato, como previsto; nada muda no Healthchecks e no ray tracer.
O texto fixo das marcas no relatorio do portao cita o passo 5h (RD-302),
e um comentario do ladder.rs cita o gap_cycle. A linha do 5h nos READMEs
passa a done e feito.

Conferido: portao APROVADO contra a linha de base do 5g, com a previsao, e
contra a nova, sem previsao e sem nenhuma mudanca; 0 link_falso e as 21
marcas iguais; cargo test --workspace --locked saida 0 (649 passam, 1
ignorado), sem avisos do compilador; as 10 baterias de tela sem falha (945
verificacoes).
Fontes 3c6d4bb0 (251 arquivos); linha de base fd3b4e17; .studio original
inalterada. Relatorio em docs/reports/passo-05h/parada-3.md.
```

## 17. As pastas temporárias, só a lista [verificado]

Em `C:\Users\beatl\librarian-gabaritos\`. Os tamanhos são de antes da limpeza, que foi feita depois (seção 20).

| Pasta | Tamanho | O que pesa |
|---|---:|---|
| `passo-05h\p2\` | 29,7 GB | `overload-pelo-nome\` 8,7; `regra-desligada\` 8,7; `avisos\` 7,6; `studio-inteiro\` 2,0; `med\` 1,1 |
| `passo-05h\p2b\` | 3,6 GB | `studio-inteiro\` 2,0; `studio-recorte\` 0,9; `med\` 0,5 |
| `documentacao-5h\` | 3,9 GB | `studio-inteiro\` 2,0; `studio-recorte\` 0,9; `med\` 0,6 |

A `p2\` cresceu desde o relatório da P2 (cerca de 24 GB), porque a P2b refez builds nela.

## 18. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plano/decisoes.md:3568` e `:3581` | a RD-301 e a RD-302, com o seu texto | a transcrição está fiel |
| `docs/plano/spec-05h-type-checking-overload.md`, "Os limites que ficam" | os limites das RD-295, 299, 300 e 301 e o do `a.C()` | a spec diz o que a regra não faz |
| `docs/plano/00-estado.md`, "Próximo trabalho" e "Para acompanhar" | o `from_session` em primeiro, com a correção da RD-300 antes da regra; as contagens | a próxima sessão começa do lugar certo |
| `docs/plano/PLANO.md:37` | a RD-300 como primeiro commit do passo do `from_session` | a ordem que você decidiu está no plano |
| `tools/precisao/portao.js:499` | "passo 5h (a regra do `TYPE_CHECKING` e das `@overload`)" | a etiqueta das marcas está em dia |

**O que a sessão conferiu e você não precisa refazer:** o portão nas duas rodadas, a gravada contra a candidata, as baterias, os testes, os avisos, os hashes e as linhas citadas.

**Uma pergunta: a linha do 5h nos READMEs da raiz.** Em `README.md:168` ela diz `planned`, e em `README.pt-BR.md:171`, `planejado`. Passam a `done` e `feito` neste commit?
- **(a)** Sim, neste commit. O passo fica igual nos READMEs e no plano. Se o CI falhar, a linha fica errada até a correção.
- **(b)** Só depois do CI verde, num commit próprio.

**Recomendo (a)**: a regra já está medida e aprovada, e a P1 passou no CI.

**Resposta do usuário (23/12/2026):** opção (a), neste commit (RD-90).

## 19. O commit, o push e o CI (23/12/2026)

- **O commit do fechamento:** `f553a4e`, com os 14 arquivos da seção 16 [verificado].
- **O push:** às 15:43 (-03:00), a pedido do usuário, sem `--force`. Levou os três commits, `8bb5775`, `168a6b5` e `f553a4e`; o remoto estava no `3df119d` e passou ao `f553a4e` [verificado].
- **O CI** (RD-120), pela API pública: o run **132**, id **`51409921593`**, do commit `f553a4e`, `completed`/`success` [verificado]:

  | Job | Estado | Início (UTC) | Fim (UTC) |
  |---|---|---|---|
  | `test (ubuntu-latest)`, id `158851111585` | `completed`/`success` | 2026-12-23 18:43:15 | 18:44:44 |
  | `test (windows-latest)`, id `158851112074` | `completed`/`success` | 2026-12-23 18:43:12 | 18:47:28 |

  O CI rodou só no `f553a4e`, a ponta do push. A `8bb5775` e a `168a6b5` não têm run próprio.
- **Os avisos do compilador nos logs dos dois jobs (RD-290): nenhum, conferido pelo usuário em 23/12/2026.** Os logs pedem login, e a sessão não os viu. Nesta máquina, também foram 0 (seção 15).

## 20. A limpeza das pastas (23/12/2026) [verificado]

Em `C:\Users\beatl\librarian-gabaritos\`, depois do CI verde e com a confirmação do usuário.

**A conferência antes de apagar:**
- **Os grafos das cópias são iguais aos da `passo-05h\p2b\`**, pelo sha256 de cada `graph-v2.json`: 1 em cada `studio-inteiro\` (`fb44318c…`) e 6 em cada `studio-recorte\`. Nenhum grafo existia só na cópia.
- **O que só existia nas cópias:** os registros de cada run (`run.json`) e o `origin.json` das cópias do inteiro. Estão guardados em `passo-05h\p3\limpeza\registros\`.
- Nenhuma das pastas era link nem tinha link dentro, e nenhum processo aberto as citava.

**O que saiu: 31,5 GB**

| Pasta | Tamanho |
|---|---:|
| `passo-05h\p2\overload-pelo-nome\target\` | 8,7 GB |
| `passo-05h\p2\regra-desligada\target\` | 8,7 GB |
| `passo-05h\p2\avisos\target-test\` e `target-release\` | 7,6 GB |
| `passo-05h\p2\medidor\target\` e `medidor-antes\target\` | 0,7 GB |
| `passo-05h\p2\studio-inteiro\` e `studio-recorte\` | 2,9 GB |
| `documentacao-5h\studio-inteiro\` e `studio-recorte\` | 2,9 GB |

**O que ficou:**

| Pasta | Tamanho | O que tem |
|---|---:|---|
| `passo-05h\p1\` | 2 MB | os registros da limpeza do código |
| `passo-05h\p2\` | 1,1 GB | as medições (`med\`, 1,1 GB), o código das árvores, os `.diff`, os `.log` e as listas dos avisos |
| `passo-05h\p2b\` | 3,6 GB | inteira, com as cópias da `.studio` do recorte e do inteiro |
| `passo-05h\p3\` | 22 MB | os portões, as linhas de base, as baterias e os registros da limpeza |
| `documentacao-5h\` | 1,0 GB | as medições (`med\`) e o medidor com o protótipo do `from_session`, até esse passo fechar |

**Depois da limpeza:** nada fora da lista saiu. Os quatro hashes da `.studio` original são os mesmos. Os `LEIAME.txt` da `p2\` e da `documentacao-5h\` dizem o que saiu.
