# Passo 5i, Parada 3: o fechamento

**Data:** 29/12/2026. **Estado:** a 3a foi validada pelo usuário em 29/12/2026, com o "pode gravar" e um conserto na PL-174 (seção 9). A 3b está pronta: a linha de base foi gravada (`a66cc47f…`), e o portão está APROVADO contra ela. A 3b foi validada pelo usuário em 29/12/2026. O passo está fechado: commit `893ef5f`, com o CI verde (run 142).

**Escopo:** a P3 da [spec-05i](../../plano/spec-05i-from-session.md), sobre o `b024c37`. Legenda: **[verificado]** (lido ou executado nesta sessão), **[leitura]** (interpretação minha), **[previsão]** (escrito antes de medir). As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05i\p3\`.

# Parada 3a: até antes do `--gravar-base`

## 1. Resumo

- **O portão: saída 0, APROVADO,** só com as 6 mudanças previstas e 0 `link_falso` nos três projetos [verificado].
- **Antes dessa rodada, o portão parou duas vezes sem medir,** com `fetch failed` (seção 6). Não foi reprovação. A rodada que vale teve um observador ligado, que só registra os pedidos.
- **A linha de base candidata:** 42 diferenças contra a de hoje, todas explicadas (seção 7).
- **Os testes:** 772 passam, 0 falham, 1 ignorado, e nenhum aviso do compilador.
- **As marcas:** de 21 para 20, com o texto novo de três delas validado por você (seção 4).
- **Na 3b:** a linha de base gravada só difere da candidata nos três `run_novo`; o portão sem previsão não acha nenhuma mudança; as 10 baterias passam, com 945 verificações. O CI do commit passou em Ubuntu e em Windows (seção 15).

## 2. O ponto de partida [verificado]

`main` limpo, igual ao `origin/main`, no `b024c37`.

| | sha256 |
|---|---|
| `.studio`, Healthchecks (933 arquivos) | `cbf718d99cc6…` |
| `.studio`, ray tracer (43) | `44c30cc5b50d…` |
| `.studio`, `polar-d2` (266) | `77d5301bfc83…` |
| `facts.jsonl` | `57a5546d…` |
| linha de base | `fd3b4e17…` |

Depois do portão, os quatro da `.studio` e o da linha de base são os mesmos.

## 3. Os testes da RD-324 [verificado]

Dois testes novos em `crates/librarian-ingest/tests/from_session_5i.rs`. A regra foi desligada numa cópia do código, fora do repositório:

| Caso | Teste | Com a regra | Sem a regra |
|---|---|---|---|
| `Optional[Self]` | `self_in_an_optional_a_union_or_an_annotated` | cheia `X.m` | tracejada `Base.m`, `X.m`: falha |
| `Union[Self, None]` | o mesmo | cheia `X.m` | tracejada `Base.m`, `X.m`: falha |
| `Annotated[Self, …]` | o mesmo | cheia `X.m` | tracejada `Base.m`, `X.m`: falha |
| `Self` do `typing`, com `except` do `typing_extensions` | `guard_a_self_imported_from_two_places_is_as_before` | tracejada `Base.m`, `X.m` | igual (guarda) |

A guarda não é vazia: sem a conferência da origem do `Self`, esse caso vira cheia, e o teste cai.

- **A suíte:** `cargo test --workspace --locked`, em partes simultâneas com 12 threads somadas. As partes cobrem os 56 binários de teste, mais os testes de documentação: **772 passam, 0 falham, 1 ignorado** (os 770 da P2 e os 2 novos).
- **Os avisos:** nenhum do compilador, também no build de release. O log dos testes traz duas linhas `warning:` do Git, sobre fim de linha, que um teste provoca.
- **As fontes:** de `b732df37…` para **`866ce4bd2bbf23112cd093a810b7e5ab334bccecd9378848ddaef5e0f1600857`** (252 arquivos), só pelos testes. `crates/*/src` é igual ao `b024c37`, pelo `git diff`.

## 4. As marcas de artefato (validadas em 29/12/2026)

Em `tools/precisao/fixtures/amostra-polar.json`. A medição do inteiro é a da P2, feita com o mesmo `crates/*/src`.

| Chamada | | Recorte | Inteiro | Motivo |
|---|---|---|---|---|
| PL-111 | antes | `sem_candidato` | `ambigua` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas |
| | **depois** | `sem_candidato` | **`correta`** | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, **a regra do from_session (passo 5i) dá o tipo do objeto, e sai linha cheia para ele** |
| PL-174 | antes | `ambigua` | `lacuna_acima_do_limite_projeto` | o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241) |
| | **depois** | | | **sem marca** (`"artefato_do_recorte": null`): `correta` nos dois |
| PL-187 | antes | `candidatos_falsos` | `lacuna_acima_do_limite_projeto` | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro há mais candidatas que o limite, e sai lacuna acima do limite |
| | **depois** | `candidatos_falsos` | **`correta`** | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro **a regra do from_session (passo 5i) dá o tipo do objeto, e sai linha cheia para o alvo** |
| PL-197 | antes | `candidatos_falsos` | `ambigua` | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro a lista é maior e tem o alvo |
| | **depois** | `candidatos_falsos` | **`correta`** | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro **a regra do from_session (passo 5i) dá o tipo do objeto, e sai linha cheia para o alvo** |

**O que sustenta cada uma,** no Polar inteiro (`passo-05i\p2\cmp\amostra.json`):

| Chamada | A linha cheia no inteiro vai para | É a verdade validada? |
|---|---|---|
| PL-111 | `ReducerBucketRepository.get_window_totals` (`polar/reducer/bucket_repository.py:477`) | sim |
| PL-174 | `RepositorySoftDeletionIDMixin.get_by_id` (`polar/kit/repository/base.py:343`) | sim |
| PL-187 | `OrganizationRepository.get_by_id` (`polar/organization/repository.py:141`) | sim |
| PL-197 | `CustomerRepository.get_readable_by_id` (`polar/customer/repository.py:376`) | sim |

- **As outras 17 marcas não mudam.** Conferi as 201 chamadas contra a medição: as 20 marcadas são exatamente as que diferem entre o recorte e o inteiro, com as categorias certas.
- **O formato:** as 201 chamadas têm o campo `artefato_do_recorte`: 20 com marca e 181 `null`, inclusive a PL-174 (corrigido na 3b, seção 9).
- **A verdade, as `occKey` e o resto da fixture não mudam** (RD-57).
- **O campo `grupo` ficou como estava.** O da PL-187 é G1, "o limite de candidatas", que era a causa no sorteio e já não descreve o inteiro. Você pediu só o "inteiro" e o "motivo"; na PL-186, no 5g, o grupo também ficou.

**A frase do relatório do portão** (`tools/precisao/portao.js:499`) agora diz: "A marca vale para o código do passo 5i (a regra do `from_session`)". Nada mais mudou nesse arquivo.

## 5. A previsão [previsão]

`tools/precisao/previsao-passo-05i-p3.json`, gravada em 29/12/2026, 00:32:09 (-0300), antes da primeira tentativa do portão, e sem mudança depois: sha256 `675ce31402c03d4690a777ada55b06874a78042e22a1c21b8477a3cf6888444b`.

| | Previsto | Medido |
|---|---:|---:|
| Mudam de `ambigua` a `correta` | PL-153, 160, 162, 163, 166 e 169 | as mesmas 6 |
| PL-174 | entra na conta, não é comparada | igual |
| Contam no Polar | 181 | 181 |
| `correta` | 71 | 71 |
| `fora_certa` | 43 | 43 |
| `ambigua` | 7 | 7 |
| Cheias certas | 114 | 114 |
| `link_falso` | 0 | 0 |

## 6. O portão

**O resultado [verificado]:** contra a `fd3b4e17…`, com a previsão e sem `--gravar-base`: **saída 0, APROVADO, em 788 s.**

- **O Healthchecks (171 chamadas, 106 cheias certas) e o ray tracer (70, 57):** nenhuma chamada muda de categoria.
- **As 20 marcas** saem "igual à marca".
- **Os runs novos:** `20261229-034214`, `20261229-034613` e `20261229-034621`.

**As duas tentativas que não mediram [verificado]:**

| Tentativa | Início | Fim | Saída |
|---|---|---|---|
| 1 | 00:32:16 | 00:36:05 | 2, `fetch failed`, no Healthchecks |
| 2 | 00:38:05 | 00:41:48 | 2, `fetch failed`, no Healthchecks |
| 3, com o observador | 00:42 | 00:55 | 0, APROVADO |

- **Na tentativa 1,** o Windows registrou às 00:36:04 que as portas TCP temporárias tinham acabado (evento Tcpip 4231). Na 2 não há esse registro.
- **Onde é frágil:** aos 220 s, o portão faz quase 5.000 pedidos `used-by` em menos de 10 s, e o studio abre uma conexão nova para cada um. As duas falhas foram nesse momento.
- **A causa provável** é a falta de portas nessa rajada [leitura]. Na tentativa 2 não ficou provada: o portão só escreve `fetch failed`, sem o motivo.
- **O observador** (`p3\scripts\observa.js`) foi carregado por fora, com `node -r`. Ele conta os pedidos e anota as falhas; não muda pedido nem resposta. O `portao.js` e o binário são os do repositório.
- **O que isso não afeta:** fora os ids, a data, o binário, os textos das marcas e a previsão, o resultado é igual, campo a campo, ao da P2 com as 20 marcas.
- **Não mudei nada no portão nem no Windows.** Na 3b ele roda mais duas vezes, e a falha pode voltar. Se voltar, registro e repito.

## 7. A linha de base candidata [verificado]

`p3\linha-de-base-candidata.json`, sha256 `1aee57f136f111dec49968b7915b8580d5d5a5e4832282f352ddf2f434e066dd`. É o `resultado.json` sem `quando`, `binario` e `previsao`, como o portão grava.

**Todas as diferenças contra a `fd3b4e17…`: 42** (`p3\diff-linha-de-base-candidata.txt`).

| Onde (em `projetos.polar`, salvo indicação) | Hoje | Candidata | Quantas | Por quê |
|---|---|---|---:|---|
| `run_novo` dos três projetos | `20261223-…` | `20261229-…` | 3 | o run de cada rodada |
| `amostra`: PL-153, 160, 162, 163, 166 e 169 | tracejada, 1 candidata; `ambigua` | linha cheia para o mesmo alvo; `correta` | 12 | as 6 previstas; a categoria e a resposta de cada uma |
| `amostra`: a PL-174 entra, e a lista de ids muda | ausente | `correta` | 2 | deixou de ser artefato |
| `artefatos`: a PL-174 sai, e a lista de ids muda | `ambigua` | ausente | 2 | idem |
| `artefatos`: a marca das PL-111, 187 e 197 | seção 4 | seção 4 | 6 | o "inteiro" e o motivo de cada uma |
| `amostra_contagem` | `correta` 64, `ambigua` 13 | 71, 7 | 2 | as 6, mais a PL-174 em `correta` |
| `estimativa_populacao` | `correta` 4.040, `ambigua` 443 | 4.323, 160 | 2 | as mesmas, projetadas: 283 passam de uma à outra |
| `populacao`: `por_resolution` e `por_estrato` | `unique` 440, `homonym` 196, `type` 513 | 375, 124, 650 | 6 | 137 chamadas passam a se decidir pelo tipo: 65 de `unique` e 72 de `homonym` |
| `usos.invariante`: `links` e `usos_conferidos` | 2.928 | 2.853 | 2 | o `used_by`: 42 chamadas perdem 75 pontas tracejadas, e nenhuma entra (conta da P2, seção 5.6) |
| `niveis.CN-py-religada-objeto` (fora dos projetos) | linha cheia, falsa e conhecida | lacuna | 5 | vem da P1 (RD-300): `def m` e depois `m = outra` |

- **As 137 são menos que as 263 cheias novas do recorte** porque a `populacao` só conta `obj.metodo()` em código de produção, sem os testes.
- **Nenhuma diferença ficou sem explicação.**

## 8. O que você valida na 3a

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `crates/librarian-ingest/tests/from_session_5i.rs:897` | as três formas, com `full X.m` | a RD-324 tem teste |
| o mesmo, `:906` | o `try`/`except`, com `BY_WRITER` | o `Self` de dois lugares fica como antes da regra |
| `tools/precisao/fixtures/amostra-polar.json:5035`, `:8490` e `:8975` | `correta` e o motivo novo | as três marcas estão certas |
| o mesmo, `:7898` | `"artefato_do_recorte": null`, na PL-174 | ela passa a contar |
| `tools/precisao/portao.js:499` | "passo 5i (a regra do `from_session`)" | a frase está em dia |
| a tabela da seção 7 | nenhuma linha que você não reconheça | a linha de base pode ser gravada |

**O diff:** `C:\Users\beatl\librarian-gabaritos\passo-05i\p3\parada-3a.diff`, sobre o `b024c37`, com os arquivos novos. O sha256 está em `parada-3a.sha256`, ao lado, porque este relatório faz parte do diff.

# Parada 3b: depois do "pode gravar"

## 9. A autorização e o conserto da PL-174 [verificado]

- **O usuário validou a 3a em 29/12/2026:** os textos das três marcas, a saída da PL-174, o grupo G1 da PL-187 como registro do sorteio, e o "pode gravar".
- **O conserto, antes de gravar:** a PL-174 ficou com `"artefato_do_recorte": null`, no mesmo lugar do campo, como as outras sem marca. Na 3a eu tinha apagado o campo.
- **Conferido:** 201 chamadas com o campo, 20 com marca e 181 `null`; a ordem dos campos é a do `b024c37`; só mudam as PL-111, 174, 187 e 197, e só nesse campo.
- **O portão, nas duas rodadas:** 5 minutos parados antes de cada uma e o observador ligado, como você pediu. As duas passaram na primeira tentativa, sem nenhuma falha de pedido.

## 10. A linha de base gravada [verificado]

- **A rodada que gravou,** das 01:14:44 às 01:27:52 (788 s), com a previsão e `--gravar-base`: **saída 0, APROVADO.**
- **A gravada:** sha256 **`a66cc47f74ea37a73dfc04b65e0b89523d7a73dd1daa1d98662a5e8af3fc98af`**, com cópia em `p3\linha-de-base-gravada.json`.
- **Contra a candidata `1aee57f1…`, 3 diferenças,** todas em `run_novo`: `20261229-041446` (Healthchecks), `20261229-041843` (ray tracer) e `20261229-041852` (Polar).

## 11. O portão sem previsão, contra a linha de base nova [verificado]

Das 01:32:52 às 01:45:53 (781 s): **saída 0, APROVADO.** "Chamadas da amostra que mudaram de categoria: Nenhuma." 0 `link_falso` nos três projetos, e as 20 marcas iguais.

## 12. As 10 baterias de tela [verificado]

Uma por vez, depois do portão. **As 10 passam: 945 verificações, 0 falhas, 0 novas tentativas por CDN.**

| Bateria | Verificações | Falham | Novas tentativas | Tempo |
|---|---:|---:|---:|---:|
| 2.1 | 51 | 0 | 0 | 25 s |
| 2.2 | 56 | 0 | 0 | 32 s |
| 2.3 | 84 | 0 | 0 | 42 s |
| 2.3b | 102 | 0 | 0 | 56 s |
| 2.4a | 88 | 0 | 0 | 41 s |
| 2.4c | 193 | 0 | 0 | 259 s |
| 2.4d-0 | 240 | 0 | 0 | 272 s |
| 2.4d | 71 | 0 | 0 | 59 s |
| g3 | 14 | 0 | 0 | 5 s |
| tela-estado | 46 (a parte B pulada, como deve) | 0 | 0 | 8 s |

## 13. Os documentos

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | a RD-325, com o seu texto, e as faixas |
| `docs/plano/spec-05i-from-session.md` | o estado; a RD-312 já medida (`:166` e "Riscos"); os testes da RD-324; a RD-325 nos limites, nas contagens e na tabela; a frase do portão |
| `docs/plano/00-estado.md` | o CI da P2; o bloco da P3; o próximo trabalho; "Para acompanhar" (a RD-325 e o `fetch failed`); "Dados fora do Git" |
| `docs/plano/PLANO.md` | a linha do 5i e a da medição da RD-308, com a RD-325 |
| `CLAUDE.md` | as decisões, as fontes, as 20 marcas, o portão e os testes |
| `tools/precisao/README.md` | as 20 marcas, nas duas linhas que falavam em 26 e 21; a previsão; a linha de base |
| `README.md` e `README.pt-BR.md` | a linha do 5i, para `done` e `feito` |

**O CI da P2,** pela API pública: run 141, id `52440151942`, do `b024c37`, com `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`.

## 14. A tabela "RD → onde entrou", linha a linha

Um script achou cada teste e cada trecho pelo nome (`p3\scripts\tabela-rd.js`) e para se um faltar. Ele confere que existem; o que cada teste afirma, a suíte confere. As duas linhas da RD-325 são novas. "Testes" é o `tests/from_session_5i.rs`.

| RD | O que é | Conferido em |
|---|---|---|
| 303 | o ripgrep | `PLANO.md:39`; `00-estado.md:244`; spec `:35` |
| 304 | a lista fechada | spec `:49`; testes `:158`, `:165`; spec `:321` |
| 304, 1 | o próprio método | testes `:170` |
| 304, 2 | pela origem | testes `:177` |
| 305 | o campo anotado | testes `:276`, `:283`, `:290`; spec `:322` |
| 305, 1 | Generic, Protocol e ABC | testes `:397` |
| 305, 2 | a contagem | spec `:344`; `00-estado.md:278` |
| 306 e condição | a classe aninhada, os dois sentidos | spec `:82`; testes `:414` (os dois sentidos no mesmo teste) |
| 307 | os quatro casos | testes `:427`, `:432`, `:437`, `:449` |
| 307, 1 | sem `m` na base | testes `:495` |
| 307, 2 | nenhuma resposta muda | P1: `parada-1.md`, 0 respostas |
| 308 | a medição | `PLANO.md:38`; `00-estado.md:243` |
| 309 | o nome 5i | spec `:1`; `PLANO.md:37` |
| 310 | `X` ou subclasse | testes `:920`, `:926`; spec `:318` |
| 310, 1 | recontar o tipo exato | spec `:345`; `00-estado.md:279` |
| 310, 2 | a classe misturada | cumprida na documentação; virou a RD-319 |
| 311 | só `X.m(…)`, só `classmethod` | testes `:991`, `:1007`, `:1022`; spec `:317` |
| 312 | decorador ou metaclasse | testes `:963`; `resolve.rs:1660` |
| 312, 1 | o `ABC` não conta | testes `:950` |
| 312, 2 | as 263 e as 3.090 | P2: `parada-2.md`, seção 5.1; spec `:166` |
| 313 | o `cls(…)` fora | spec `:319`; `00-estado.md:292` |
| 314 | o `def m` sob condição | testes `:530`, `:542`; spec `:323` |
| 315 e condição | a corrotina, variável e direta | testes `:550` |
| 316 | o decorador desconhecido | spec `:304`; `00-estado.md:285`; `PLANO.md:38` |
| 317 | a classe do receptor | testes `:407` |
| 317, condição | medida na P1 | P1: `parada-1.md`, 0 respostas |
| 318 | cheia para o `Base.m` | testes `:449` |
| 318, condições | sob condição; a mesma conferência; sem `m` | testes `:458`, `:500`, `:495` |
| 318, 283 e 299 | a lista | testes `:458`, `:472`, `:486`, `:507`, `:513` |
| 318 | um ajuste pequeno | P1, validada |
| 319 | a busca continua | testes `:569`, `:574`, `:579`, `:584`, `:589`, `:594` |
| 319, 1 | o limite escrito | spec `:297`; testes `:606`, `:612`, `:617`, `:622`, `:1068` |
| 319, 2 | a contagem | spec `:346`; `00-estado.md:280` |
| 319, 3 | as classes não lidas | `PLANO.md:38`; `00-estado.md:283` |
| 320 | a metaclasse de uma biblioteca | testes `:957` |
| 320, 1 e 2 | o limite e a contagem | spec `:306`; `00-estado.md:284`; `PLANO.md:38` |
| 321 | o `InitVar` e a filha | testes `:323`, `:387` |
| 321, a ressalva | um teste por caso | testes `:330`, `:335`, `:340`, `:357`, `:362`, `:367`, `:372`, `:377`, `:382` |
| 321, 1 | as guardas | testes `:345`, `:352`, `:392` |
| 321, 2 | medida na P1 | P1: `parada-1.md`, 0 respostas |
| 322 | as três linhas falsas | testes `:633`, `:681`, `:703`, `:754`, `:653`, `:717`, `:778` |
| 322, 1 | as duas lacunas | testes `:793`, `:806` |
| 322, 2 e 3 | a lista fechada; nada muda | P1b: `parada-1b.md`, 0 respostas; spec `:311` |
| 324 | os quatro casos | testes `:974`, `:963`; spec `:160` |
| 324, condição | os testes antes do portão | testes `:897`, `:906` |
| 325 | dois são limite a corrigir | spec `:326` |
| 325, condição | as contagens | spec `:348`; `00-estado.md:282`; `PLANO.md:38` |

## 15. O critério de pronto da spec

| Critério | Situação |
|---|---|
| P1 e P1b: nenhuma resposta diferente | cumprido na P1 e na P1b |
| P2: 263 e 3.090 cheias novas; 0 perdidas, 0 de alvo trocado, 0 falsas; Healthchecks e ray tracer iguais | cumprido na P2; `crates/*/src` não mudou desde então |
| `link_falso` em 0; o portão só com as mudanças previstas | cumprido (seções 6, 10 e 11) |
| Cada linha da tabela "RD → onde entrou" conferida | cumprido (seção 14) |
| `cargo test --workspace --locked` e o build de release sem aviso | cumprido (seções 3 e 16) |
| Os quatro hashes iguais; o grafo, a edição, o catálogo e o contrato sem mudança | cumprido: os hashes na seção 16; o resto, porque `crates/*/src` e o contrato são os do `b024c37` |
| A linha de base gravada com a sua aprovação, e o portão contra ela | cumprido (seções 10 e 11) |
| As 10 baterias sem falha | cumprido (seção 12) |
| O CI sem falha | cumprido: commit `893ef5f`, run 142, id `52454582797`; `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, pela API pública, em 29/12/2026 (RD-120) |

## 16. O que mudou em cada crate e as conferências do fim (RD-91) [verificado]

| Crate | No passo inteiro | Na P3 |
|---|---|---|
| `librarian-ingest` | a correção (P1 e P1b), a regra (P2) e os 123 testes | 2 testes |
| os outros cinco | nada | nada |

- **Os testes, repetidos no fim,** em partes, com 12 threads somadas: 772 passam, 0 falham, 1 ignorado, 0 avisos do compilador.
- **As fontes:** `866ce4bd…` (252 arquivos), as mesmas da 3a.
- **A `.studio` original:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…` e `facts.jsonl` `57a5546d…`, iguais aos do começo.

## 17. As pastas que podem ser apagadas depois do CI, só a lista [verificado]

**A limpeza foi adiada pelo usuário em 29/12/2026, e nada foi apagado.** As pastas ficam até ele pedir. Em `C:\Users\beatl\librarian-gabaritos\`, salvo indicação.

**Só compilação, que se refaz a partir do código: 8,1 GB**

| Pasta | Tamanho |
|---|---:|
| `passo-05i\p1\medidor\target\` | 1.671 MB |
| `passo-05i\p1\medidor-antes\target\` | 1.640 MB |
| `passo-05i\p1b\target\` | 1.668 MB |
| `passo-05i\p2\target-testes\` | 1.454 MB |
| `passo-05i\p2\target\` | 350 MB |
| `passo-05i\p3\target-sem-regra\` | 1.323 MB |

**Cópias temporárias da `.studio`: 8,0 GB.** São 24 pastas `librarian-precisao-*` em `%TEMP%`, que as baterias deixam no Windows: 8 desta sessão e 16 de 22 e 23/12.

**Medições, a decidir:**

| Pasta | Tamanho | O que pesa a favor de guardar |
|---|---:|---|
| `documentacao-5i\` | 5,2 GB | os protótipos e os projetos fabricados; servia ao 5i |
| `documentacao-5h\` | 1,0 GB | ficava até o passo do `from_session` fechar |
| `passo-05i\p1\med\`, `p1b\med\` e `p2\med\` | 2,8 GB | as respostas chamada a chamada; as da `p2\` são o "antes" da medição da RD-308 |

**Recomendo guardar** a `passo-05h\p2b\` (3,6 GB): tem os runs do Polar inteiro, que a medição da RD-308 pode usar.

## 18. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plano/decisoes.md:3871` | a RD-325, com o seu texto | a transcrição está fiel |
| `tools/precisao/fixtures/amostra-polar.json:7898` | `"artefato_do_recorte": null`, na PL-174 | o formato é o das outras sem marca |
| `docs/plano/spec-05i-from-session.md:166` e `:485` | a RD-312 medida na P2 | a spec não fala mais em medição pendente |
| o mesmo, `:326` | `metaclass=ABCMeta` e o `Self` de dois lugares como limite a corrigir | a RD-325 está nos limites |
| `docs/plano/00-estado.md:242` | o CI do 5i e depois a medição do Python inteiro | a próxima sessão começa do lugar certo |
| o mesmo, `:250` | o `fetch failed` | a fragilidade do portão está registrada |
| `docs/plano/PLANO.md:37` e `:38` | o 5i pronto; o item (7) na medição | o plano está em dia |
| `tools/precisao/README.md:43` e `:135` | 20 marcas | as contagens antigas saíram |
| `README.md:186` e `README.pt-BR.md:189` | `done` e `feito` | só isso mudou neles |

**O diff:** `C:\Users\beatl\librarian-gabaritos\passo-05i\p3\parada-3b.diff`, sobre o `b024c37`, com os arquivos novos. O sha256 está em `parada-3b.sha256`, ao lado, porque este relatório faz parte do diff.

## 19. Os arquivos e a mensagem do commit

São 14 arquivos: os 12 das seções 3, 4, 10 e 13, mais este relatório e a previsão.

```text
docs: passo 5i, o fechamento; a linha de base regravada e a RD-325

A linha de base passa a ser a do passo 5i, com a aprovacao do usuario: no
Polar, as PL-153, 160, 162, 163, 166 e 169 vao de ambigua a correta, como
previsto; nada muda no Healthchecks e no ray tracer. As marcas de artefato
vao de 21 a 20: sai a PL-174, e o inteiro das PL-111, 187 e 197 passa a
correta. Dois testes novos, os da RD-324. A RD-325: o metaclass=ABCMeta e
o Self importado de dois lugares sao limite a corrigir. A linha do 5i nos
READMEs passa a done e feito.

Conferido: portao APROVADO contra a linha de base do 5h, com a previsao, e
contra a nova, sem previsao e sem nenhuma mudanca; 0 link_falso e as 20
marcas iguais; cargo test --workspace --locked saida 0 (772 passam, 1
ignorado), sem avisos do compilador; as 10 baterias de tela sem falha (945
verificacoes).
Fontes 866ce4bd (252 arquivos); linha de base a66cc47f; .studio original
inalterada. Relatorio em docs/reports/passo-05i/parada-3.md.
```
