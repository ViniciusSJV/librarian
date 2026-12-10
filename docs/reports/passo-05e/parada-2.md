# Passo 5e, Parada 2: o código

**Data:** 10/12/2026. **Sessão:** a mesma das Paradas 0 e 1. **Spec:** [spec-05e-polar.md](../../plano/spec-05e-polar.md).

**Nada foi commitado.** A linha de base do portão não foi regravada. As fixtures não mudaram. A `.studio` original não foi escrita (seção 9). Os scripts e as saídas grandes ficam em `C:\Users\beatl\librarian-gabaritos\passo-05e\` (com `LEIAME.txt`); a amostra do 5f e o script que a sorteia ficam em `docs/reports/passo-05e/dados/`.

## 0. Resumo

- **A regra** (só o `librarian-ingest`, mais o campo nas `Settings` do studio):
  - a R1 e a R2 (RD-201): um módulo cuja raiz é a primeira pasta de um caminho analisado, ou uma raiz declarada em `package_roots`, é do projeto; a chamada a ele sai lacuna `NO_CANDIDATE_IN_PROJECT`, com `details.module_not_analysed`;
  - o "fim do caminho" só para uma raiz do projeto ou o layout `…/src/<módulo>/` (RD-202);
  - a D1-2: no Python, com a cadeia que não diz nada, a linha cheia "type" só para um método da própria classe do receptor;
  - o limite do Rust (D1-3) e o porquê dos 7 nomes fora da `PYTHON_BUILTINS` (D1-1), escritos no código.
- **O que foi medido bate com o previsto:** o código final responde igual ao protótipo da Parada 1 com as três mudanças, chamada a chamada, no Healthchecks, no ray tracer, no recorte do Polar e no workspace do Librarian (seção 5).
- `cargo test --workspace --locked`: **saída 0, 570 passam**, 0 falham, 1 ignorado (na rodada final, seção 14).
- **O portão: APROVADO**, sem nenhuma chamada da amostra mudando de categoria; sem `--previsao` (a previsão da Parada 1 era nenhuma mudança). Fontes finais `184761be…`, 245 arquivos; a linha de base não é regravada (seção 14.4).
- **As 10 baterias**, uma por vez: 945 verificações, 0 falhas, 0 novas tentativas.
- **O gabarito de tipos** no recorte final: os números da Parada 1 com as mudanças; 0 discordâncias reais nas linhas cheias.
- **A amostra do 5f:** 201 chamadas, semente `20261210`, os 11 estratos com os tamanhos da documentação 5e; 47 respondem diferente no Polar inteiro (a marca da RD-209 para o 5f).
- **Dois achados no Polar inteiro** (seções 6, 12 e 13): a D1-2 tirava 17 linhas cheias **certas** no inteiro, e a D2-1 (o ancestral conhecido, com a restrição) as devolve; as 4 `super()` da D1-6 saem lacuna no inteiro, como antes do 5e (D2-2). **E um na busca da cadeia** (seção 13.2): o losango saía linha cheia; a D2-3 o corrige (seção 14). Medido no fim: nada muda além das 17, nos quatro conjuntos e no Polar inteiro.
- **Para validar** (seção 12): um ajuste numa asserção antiga, a grafia `analysed`, e as correções da spec.

## 1. O que mudou em cada crate (RD-91) [verificado]

| Crate | Arquivos | O quê |
|---|---|---|
| `librarian-ingest` | `src/resolve.rs` | a regra (seção 1.1) |
| | `src/graph/v2.rs` | o campo `package_roots` do `CallSyntax` (`:299-300`); o detalhe `module_not_analysed` no aviso da lacuna (`:669-674`) |
| | `src/lib.rs` | o campo `package_roots` do `Config` (`:80-84`), opcional e ausente quando vazio; o `call_syntax` o lê da edição (`:571`) |
| | `tests/polar_5e.rs` (novo) | os 6 testes do passo (seção 3) |
| | `tests/certeza_5d.rs` | o comentário do limite da RD-188 cita a R1 e a R2 (`:341-349`) |
| | `tests/tipos_2_3a.rs` | uma asserção ajustada (seção 3.2) |
| | 29 testes | `package_roots: vec![]` nos literais `Config { … }` (e um `CallSyntax { … }` em `tests/calls.rs:160`), sem mudar asserção |
| `librarian-studio` | `src/store.rs` | o campo `package_roots` nas `Settings` (`:204-207`), gravado na configuração de cada edição (`:357`); o literal do teste (`:1462`) |
| `librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine` | — | nada |

O `deny_unknown_fields` do `Config` (`lib.rs:75`) fica. Com o campo ausente quando vazio, as edições sem raízes saem iguais byte a byte (os testes de regressão das fixtures `v1` passam) e as edições antigas continuam lidas. Uma edição nova com o campo não é lida por um binário antigo (o risco da spec).

**Como a pessoa declara as raízes:** pelo `PUT /api/project`, que já aceita as `Settings` inteiras (`crates/librarian-studio/src/main.rs:122-126`). A página não tem campo para editá-las, mas não as perde ao gravar: manda `{ ...fresh.settings, ...edits }` (`crates/librarian-studio/web/index.html:3223`) [verificado: lido].

### 1.1 `resolve.rs`, mudança por mudança

- **D1-1, os builtins** (`:125-129`): o comentário do inventário do 3.14.10, os 7 nomes deixados de fora e por quê, citando a RD-197. A lista não mudou.
- **Os campos** `top_folders` e `package_roots` do `Resolver` (`:548-551`), preenchidos no `new` (o `package_roots` vem do `CallSyntax`; o `top_folders`, da primeira pasta de cada fonte).
- **A RD-202,** `module_file` (`:1536-1554`): "a única fonte que termina assim" só vale com `known_root` ou com o caminho `src/<nome>` ou `…/src/<nome>`, com o módulo inteiro logo depois do `src/`.
- **A RD-201,** `project_module` (`:1557-1568`): passa a valer também com `known_root`. O comentário do limite da RD-188 diz o que fica: a raiz que não é pasta analisada nem declarada continua "de fora".
- **`known_root`** (`:1570-1576`): a primeira parte do módulo está em `top_folders` (R1) ou em `package_roots` (R2); `.` e `..` não contam.
- **`module_not_analysed`** (`:1578-1593`): o módulo do projeto fora das pastas analisadas que a chamada alcança pelo import, para o detalhe. Para `from p import n`, é `p`: com nada analisado, não se sabe se `n` é nome ou submódulo. (No protótipo era `p.n` quando a R1 aceitava; mudei, porque com a R1 todo `p.n` de uma raiz do projeto parecia módulo.)
- **A D1-2,** junto do `fits` (`:1107-1112`): o comentário em inglês que você pediu (no Python ele não confere a classe do alvo; com a cadeia conhecida, quem restringe é o `left_by_chain`). A checagem fica no `resolve` (`:2577-2585`): no Python, com `Chain::Unknown`, a linha cheia "type" só sai se a classe do alvo está entre os tipos do receptor; senão, cai na regra do nome (`unique`, tracejada, `SINGLE_SAME_NAME_CANDIDATE`).
- **A D1-3,** junto do `rust_module` (`:2435-2440`): o limite, com as 48 do workspace do Librarian e o passo do segundo projeto Rust.

A base de classe (`base`, `Base::Unknown`) e o `Search::Outside` não precisaram de mudança direta: recebem o `project_module` novo.

## 2. A medida da D1-2, antes da correção [verificado]

Pedida no chat: nos três projetos, as linhas cheias "type" do Python que saem só pelo `fits` com o `owner_of` dando `None`, com qualquer cadeia, e as em que a classe do alvo não está entre os tipos do receptor. Um campo a mais no medidor da cópia (`passo-05e\scripts\fits5e.js`; as saídas em `passo-05e\d12\`).

| Projeto | Código de hoje | Com as mudanças 1 e 2 | Classe do alvo fora dos tipos |
|---|---:|---:|---:|
| Healthchecks | 0 | 0 | — |
| Ray tracer | 0 | 0 | — |
| Recorte do Polar | 1 | 2 | as 2 |

- `polar/models/oauth2_token.py:84`, `self.is_expired()`: cadeia `Unknown`, receptor `OAuth2Token`, alvo `CustomerOAuthAccount.is_expired`. **Falsa.** Só aparece com a R1.
- `polar/models/order_item.py:84`, `price.get_unit_noun(units)`: cadeia `Only`, tipo escrito `ProductPrice`, alvo `ProductPriceUnit.get_unit_noun` (`polar/models/product_price.py:467`). **Certa:** o `isinstance` da linha 83 estreita o tipo, e o mypy dá o mesmo alvo.

Parei e mostrei. A decisão foi a opção (a): a correção só com a cadeia `Unknown`. Com o código final, o `oauth2_token.py:84` sai tracejada e o `order_item.py:84` fica linha cheia (os dois testes da seção 3).

## 3. Os testes [verificado]

`cargo test --workspace --locked`: **saída 0; 567 passam, 0 falham, 1 ignorado** (eram 561 no 5d; entraram os 6 de `polar_5e.rs`). O log em `passo-05e\cargo-test-p2.log`.

### 3.1 Os 6 de `crates/librarian-ingest/tests/polar_5e.rs`

O projeto do teste tem `app/core/` e `lib/` analisados; `app/fora/` e `declarado/` ficam no disco, fora das `inputs`.

| Teste | O que mostra |
|---|---|
| `r1_a_module_under_the_first_folder_of_an_analysed_path_is_a_gap_with_the_module` | as três formas da spec: o nome simples e o receptor módulo saem `gap:NO_CANDIDATE_IN_PROJECT` com `module_not_analysed = app.fora.mod`; o `super().grava()` com a base em `app/fora/` sai lacuna |
| `r2_a_declared_root_with_no_analysed_folder_is_a_gap_and_without_it_the_limit_of_rd_188_stays` | sem declarar, `declarado.util` sai `out:import` (o limite da RD-188); declarado, lacuna com `module_not_analysed = declarado.util` |
| `rd_202_the_one_source_that_ends_so_only_for_a_root_of_the_project_or_the_src_layout` | `import jwt` com `app/core/jwt.py` sai para fora; `lib/src/pacote/` continua do projeto (linha cheia `import`); o `import fastapi` do SDK (`lib/src/sdk/integrations/fastapi/`) sai para fora |
| `python_with_the_chain_unknown_the_type_s_link_only_for_a_method_of_the_receiver_s_class` | o caso do `oauth2_token`: tracejada `unique` para `Conta.expirou` |
| `python_a_subclass_narrowed_by_isinstance_stays_full_by_the_chain` | o caso do `order_item`: linha cheia `type` para `PrecoUnidade.nome_da_unidade` |
| `limit_rd_209_dispatch_in_a_partial_analysis_one_implementation_means_one_in_the_analysed_folders` | o limite, sem consertar: a subclasse que sobrescreve está fora das `inputs`, e a chamada sai linha cheia |

**Que o teste da D1-2 pega o erro:** desligando a checagem (`(true || own_class())`, numa troca temporária, desfeita depois), o teste falha com `full:type:type Conta.expirou`, a linha cheia falsa.

O limite do 5d (`certeza_5d.rs:341`) continua `out:import`, com o comentário citando a R1 e a R2; o teste com `fora` declarado é o da R2 acima.

### 3.2 Uma asserção antiga ajustada (proposta, para validar)

- `crates/librarian-ingest/tests/tipos_2_3a.rs:403-405`, `n_getattr`: `d.herdado()` com `d: Dinamico`, uma classe sem base, com `__getattr__` (`:44-45`). O alvo `Base.herdado` é de outra classe, sem relação.
- **Antes:** linha cheia `type` para `Base.herdado`. Saía "type" só porque o `fits` do Python aceita qualquer alvo: é o mesmo erro do `oauth2_token`.
- **Agora:** `unique`, tracejada pela regra do nome. É o que o comentário do teste já dizia ("the unique stays").
- A medida da seção 2 não tem nenhum caso assim nos três projetos.

## 4. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`, sem `--previsao`: **saída 0, APROVADO**.
- Fontes `1b64d95e0d9bdea5b5486fb9ea75662c04a36eb4fd57ff706156666036d94a9a`, 245 arquivos (entrou o `tests/polar_5e.rs`).
- **Chamadas da amostra que mudaram de categoria: nenhuma.** A previsão da Parada 1 (seção 11) era essa: as 15 mudanças do Healthchecks não estão nas fixtures.
- `link_falso` 0 nos dois projetos; a invariante do `used_by` com 0 exceções nos dois; as `occKey` das fixtures com identidade; as edições antigas iguais.
- A `.studio` original inalterada (Healthchecks `cbf718d99cc6…`, 933 arquivos; ray tracer `44c30cc5b50d…`, 43).
- O relatório em `passo-05e\portao-p2\`. A linha de base não foi regravada.

## 5. O medido contra o previsto [verificado]

O mesmo medidor da Parada 1, sobre o código final (`passo-05e\scripts\medidor-final.sh`: uma cópia de `crates/` com só funções de leitura acrescentadas), comparado chamada a chamada (`compara5e.js`):

| População | Chamadas | Contra o protótipo da Parada 1 (mudanças 1, 2 e 3) | Contra o código de hoje |
|---|---:|---|---|
| Healthchecks (a edição original, copiada) | 16.239 | 0 diferenças | as 15 previstas, todas lacuna → "para fora" |
| Ray tracer (a edição original, copiada) | 2.545 | 0 diferenças | nenhuma |
| Recorte do Polar, **gerado de novo** com o binário do 5e e as 6 raízes na edição | 17.136 | 0 diferenças | as da Parada 1 (seções 3 e 4) |
| Workspace do Librarian (Rust) | 26.979 | — | 0 diferenças: as 48 ficam (D1-3) |

**A comparação com o protótipo não conta o detalhe `module_not_analysed`:** o `compara5e.js` compara só a resposta (`a`), e o detalhe vem à parte (`nm`). No protótipo, para `from p import n`, o detalhe era `p.n` quando a R1 aceitava; no código final, é `p` (seção 1.1).

O recorte novo: run `20261210-054244`, 24 s, com `package_roots` = `polar_currency`, `polar_sdk`, `event_mover`, `scripts`, `benchmarks`, `load_tests` na configuração da edição (D1-5). No protótipo, as raízes vinham de uma variável de ambiente; agora vêm da edição, e a resposta é a mesma.

## 6. O Polar inteiro gerado de novo [verificado]

Gerado com o binário do 5e e as 6 raízes (`passo-05e\scripts\gerar-polar.js`): run `20261210-060311`, 546 s, numa `.studio` nova (`%TEMP%\librarian-5e-08BJds`). Medido com o código final (582 s; `final\pt.jsonl`, 130.675 chamadas), comparado pela `occ` (as 32 chaves `path@início-fim` repetidas do inteiro, seção 5 da Parada 1).

**Contra o código de hoje** (`med\pt-hoje.jsonl`): 8.781 chamadas mudam.

| Transição | Chamadas | De onde |
|---|---:|---|
| lacuna → "para fora" | 7.533 | a RD-202 (Parada 1, seção 6) |
| tracejada → "para fora" | 1.132 | a RD-202 |
| "para fora" → lacuna | 76 | a R1 e a R2 |
| linha cheia → tracejada | 17 | **a D1-2** (abaixo) |
| linha cheia → "para fora" | 14 | a RD-202: as 9 do `jwt`, as 2 do `logfire`, as 3 do `operator` |
| tracejada → tracejada (só o motivo) | 9 | a RD-202 |

**Contra o protótipo da Parada 1 com as mudanças 1 e 2** (`med\pt-m12.jsonl`): só as 17 da D1-2.

### 6.1 A D1-2 no Polar inteiro: 17 linhas cheias certas viram tracejadas

A medida da D1-2 foi nos três projetos (seção 2); no inteiro ela não tinha rodado. As 17 são `self._get_properties(benefit)` nos serviços de `polar/benefit/strategies/*/service.py` (`downloadables/service.py:82`, `:144`; `discord/service.py:52`, `:161`, `:206`; `license_keys/service.py:110`; `meter_credit/service.py:38`, `:57`, `:77`; `github_repository/service.py:66`, `:196`, `:259`, `:386`; `slack_shared_channel/service.py:85`, `:123`, `:227`, `:297`).
- O alvo é `BenefitServiceProtocol._get_properties` (`polar/benefit/strategies/base/service.py:237`), e **o mypy dá o mesmo alvo nas 17** (`polar.benefit.strategies.base.service.BenefitServiceProtocol._get_properties`, `FuncDef`). Estavam certas.
- **Por que a cadeia não diz nada aqui** [leitura do código e do fonte]: a classe do receptor (`class BenefitDownloadablesService(BenefitServiceProtocol[…])`, `downloadables/service.py:66-70`) herda de uma classe do projeto, analisada, que herda de `typing.Protocol` (`base/service.py:74-76`), de fora. Com uma base de fora na linearização, a cadeia é `Unknown`. Então a cadeia `Unknown` não é só "base fora das pastas analisadas" (o caso do `oauth2_token`); é também "um ancestral de fora". E o alvo aqui é da classe-mãe do receptor, não da própria classe.
- Nenhuma no recorte nem no Healthchecks e no ray tracer: por isso a medida da seção 2 não as viu.

**O refino medido** (numa cópia, `scratchpad\5e\refino`; nada no repositório): aceitar também a classe do alvo quando ela é um ancestral da classe do receptor que a linearização alcança **antes de qualquer base de fora ou desconhecida**.
- Polar inteiro: as 17 voltam a linha cheia; contra o protótipo `m12`, **0 diferenças**.
- Recorte, Healthchecks e ray tracer: **0 diferenças** contra o código final. O `oauth2_token.py:84` continua tracejada (a base de `OAuth2Token` é desconhecida, e `CustomerOAuthAccount` não está na linearização).
- Os testes `polar_5e.rs` (6) e `tipos_2_3a.rs` (11) passam com ele; o `n_getattr` continua `unique` (`Dinamico` não tem base).
- A decisão é sua (seção 12, D2-1).

### 6.2 As 4 `super()` da D1-6 no Polar inteiro

Você pediu para conferir que as 4 (`polar/kit/routing.py:20`, `:59`, `:99`; `polar/kit/versioning.py:527`) saem "para fora" também no inteiro. **Não saem:** no inteiro, as 4 são lacuna `ABOVE_CANDIDATE_LIMIT`, com 880 `__init__` no projeto.
- Isso não é do 5e: no inteiro de hoje (`pt-hoje`) e no protótipo (`pt-m12`), a resposta é a mesma. O limite de candidatas decide antes da cadeia.
- No recorte (82 `__init__`), saem "para fora" (`basis: type`), hoje e com o 5e: certas, o pai é o `APIRoute` do `fastapi` (`polar/kit/routing.py:9`, `:17`).
- A lacuna do inteiro não é falsa (não afirma nada); é menos informação. Corrigi a minha frase da spec, que dizia "no recorte e no Polar inteiro".

## 7. O gabarito de tipos no recorte final [verificado]

O mypy (`tipos/tipos-polar-hoje.jsonl`, da Parada 1: o mypy não depende do código do Librarian) contra as respostas do código final no recorte novo (`tipos5e.js`; saída `tipos/cmp-final.json`). **Os mesmos números da Parada 1 com as mudanças** (seção 12):
- linhas cheias para o projeto 3.150: concordam 2.761, **discordam 7** (as 7 de `TypedDict`, que não são discordâncias), o mypy não dá alvo 366, sem gabarito 16;
- "para fora" 6.492: o mypy dá alvo do Polar em 6 (os 5 mixins da RD-209 e o apelido de `polar/kit/jwt.py:66`);
- o alcance perdido no recorte: 1.018 (E8 766).

### 7.1 As 345 linhas cheias sem alvo do mypy por "variável"

Pedidas no chat: das 345 da Parada 1 (seção 12.1, código de hoje), por forma, e quantas caíram na amostra (`passo-05e\scripts\variavel5e.js`).

| | Hoje | Com o código final |
|---|---:|---:|
| receptor, `basis type` | 343 | 343 |
| receptor, `basis receiver` | 1 | 1 |
| receptor módulo, `basis import` | 1 (`polar/kit/jwt.py:77`) | 0: sai "para fora" |
| **Total** | **345** | **344** |

- **O que são:** o mypy dá um alvo só, com `tipo: "Var"`, e o `tipos5e.js` descarta os `Var`. O `tipos_py.py` dá `Var` para um método com decorator (`tools/precisao/gabarito/tipos_py.py:68`); aqui, `@classmethod` (`RepositoryBase.from_session`, 204; `SubscriptionProductPrice.from_price`, 20; `EncryptedString.encrypt`, 11; os `*_statuses` dos enums…).
- **Nas 344, o `fullname` do `Var` termina no alvo do Librarian** (`Classe.metodo`): concordam. É um buraco da régua, não do Librarian. O método: o `fullname` dos registros do mypy de mesma linha e mesmo nome chamado; não pega um registro do mypy numa linha diferente da da chamada (nenhum faltou: 0 sem registro).
- **Na amostra do 5f:** 3 das 344 (`polar/subscription/service.py:935` e `tests/subscription/test_service.py:2984`, `RepositoryBase.from_session`; `polar/receipt/service.py:75`, `Receipt.from_order`). Na amostra, 18 chamadas têm o mypy sem alvo por "variável" (contando as que não são linha cheia).

## 8. A amostra do 5f (RD-207, RD-209) [verificado]

`docs/reports/passo-05e/dados/amostra-5f.js` sobre as respostas do código final no recorte gerado de novo (`tipos\por-chamada-final.jsonl`) e no inteiro gerado de novo (`final\pt.jsonl`); saída `docs/reports/passo-05e/dados/amostra-5f.json` (201 chamadas, 206 KB).
- **Semente `20261210`**; o gerador é o do sorteio do 5d (`mulberry32`, Fisher-Yates parcial sobre a população de cada estrato ordenada pela `occKey` em ordem de bytes), com os estratos na ordem E1 a E11.
- Cada chamada leva: a `occKey`, o `ARQUIVO:linha`, o texto, a forma; a resposta do Librarian (com os alvos e o `module_not_analysed`); a do mypy (os alvos, os `fullname`, o motivo); a do inteiro; `difere_do_inteiro` e `difere_em` (os campos); e `verdade: null`, para o 5f.

| Estrato | População no recorte | Sorteadas | Respostas do recorte | Diferem do inteiro |
|---|---:|---:|---|---:|
| E1 linha cheia para o projeto | 3.063 | 30 | `import` 12, `scope` 9, `type` 9 | 1 |
| E2 linha cheia para fora | 5.420 | 25 | "para fora" 25 | 0 |
| E3 tracejada `unique` | 494 | 20 | tracejada 20 | 2 |
| E4 homônimos e despacho | 389 | 20 | tracejada 20 | 15 |
| E5 lacunas | 3.000 | 25 | lacuna 25 | 4 |
| E6 injeção (`Depends`) | 32 | 15 | "para fora" 15 | 0 |
| E7 despacho do framework | 79 | 15 | linha cheia 13, tracejada 2 | 2 |
| E8 singletons e repositórios | 1.133 | 25 | tracejada 19, lacuna 6 | 9 |
| E9 encadeadas (RD-189) | 61 | 10 | lacuna 9, tracejada 1 | 1 |
| E10 o que o passo muda | 3.464 | 15 | lacuna 9, tracejada 3, "para fora" 3 | 12 |
| E11 a da RD-190 | 1 | 1 | lacuna 1 | 1 |
| **Total** | 17.136 | **201** | | **47** |

- **Diferem do inteiro: 47.** Em 45, a classe ou os alvos; em 2, só a base ou o motivo (ex.: `tests/billing_interval/test_service_usage_windows.py:256`, `self.usage(…)`: `type` no recorte, `receiver` no inteiro, o mesmo alvo). É o que o 5f usa para marcar o artefato do recorte (RD-209). Todas as 201 têm par no inteiro.
- **O mypy:** 180 com alvo, 18 sem alvo por "variável" (seção 7.1), 1 sem nó, 1 `any`, 1 sem gabarito.

**Uma correção minha nos estratos (a regra, não a definição).** O texto de uma chamada de nome simples é só o nome (`"Depends"`), sem os parênteses, e a regra do E6 (`tipos5e.js`, `estrato`) procurava `^Depends\(`: o E6 saía vazio, e o `enqueue_job`/`actor` de nome simples ficavam fora do E7. Agora o nome também conta (`^Depends(\(|$)`; o mesmo para `enqueue_job` e `actor`). O E6 passa a 32 (os `Depends`, que vinham do E2) e o E7 de 25 a 79 (vindos do E1). **O alcance perdido no recorte, por estrato, não muda** (E8 766, E3 174, E4 48, E10 30). A versão da Parada 1 do script ficou em `scripts\tipos5e-parada1.js`. O E6 tem só a chamada `Depends(…)`: "o primeiro uso do parâmetro injetado" da documentação 5e não tem regra mecânica aqui (o parâmetro não é uma chamada).

O 5e sorteia e entrega; a verdade é do 5f (RD-208).

## 9. A `.studio` original [verificado]

Conferida depois do portão e das baterias, pelo `hashProject` do portão: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`. Os runs do Polar estão em `.studio` novas em `%TEMP%` (seção 11), não em cópias da original.

## 10. As baterias de tela [verificado]

Uma por vez, `node tools/precisao/telas.js --so <nome>`, uma rodada cada:

| Bateria | Verificações | Falhas | Novas tentativas |
|---|---:|---:|---:|
| 2.1 | 51 | 0 | 0 |
| 2.2 | 56 | 0 | 0 |
| 2.3 | 84 | 0 | 0 |
| 2.3b | 102 | 0 | 0 |
| 2.4a | 88 | 0 | 0 |
| 2.4c | 193 | 0 | 0 |
| 2.4d-0 | 240 | 0 | 0 |
| 2.4d | 71 | 0 | 0 |
| g3 | 14 | 0 | 0 |
| tela-estado | 46 (a parte B pulada, como deve) | 0 | 0 |
| **Total** | **945** | **0** | **0** |

O risco da spec (as baterias que contam os motivos `NO_CANDIDATE_IN_PROJECT` no Healthchecks) não apareceu. Um tropeço meu antes: rodei `telas.js --help`, que não existe e começou o lote inteiro; parei na hora, sem resultado aproveitado.

## 11. Os dados desta parada

Em `C:\Users\beatl\librarian-gabaritos\passo-05e\` (o `LEIAME.txt` lista tudo):
- `d12\` e `scripts\fits5e.js`: a medida da D1-2;
- `scripts\medidor-final.sh`, `medidor5e-anexo.rs`, `medidor5e-anexo-v2.rs`, `medir5d-exemplo.rs`: o medidor do código final;
- `final\`: as medições do código final (`hco`, `rto`, `pd2`, `lws`, `pt`); `cmp\final-*`: as comparações;
- `tipos\cmp-final.json`, `tipos\por-chamada-final.jsonl`, `tipos\por-chamada-hoje.jsonl`; `scripts\variavel5e.js`;
- `scripts\gerar-polar.js`: gera o recorte e o inteiro numa `.studio` nova;
- `portao-p2\`, `baterias\`, `cargo-test-p2.log`;
- `refino\` e `cmp\refino-*`: o refino da D2-1 medido (a cópia em `scratchpad\5e\refino`, script `scratchpad\5e\refino.js`);
- `scripts\tipos5e-parada1.js`: o `tipos5e.js` antes da correção do E6/E7.

As `.studio` em `%TEMP%`:
- `librarian-5e-rtpiP9`: o recorte, `polar-d2`, run `20261210-054244`;
- `librarian-5e-08BJds`: o inteiro, `polar`, run `20261210-060311`;
- `librarian-5e-vjBMmq`: uma geração do inteiro cortada (o pedido passou de 300 s e o script parou o studio); run `20261210-054321` incompleto, não usado.

Em `docs/reports/passo-05e/dados/`: `amostra-5f.js` e `amostra-5f.json`.

## 12. Para validar

**D2-1. A D1-2 tira 17 linhas cheias certas no Polar inteiro: refinar?** (seção 6.1)
- *Em palavras simples:* a regra nova da D1-2 diz "quando a família da classe não está toda à vista, só confio no método se ele for da própria classe do receptor". No Polar inteiro, há serviços cujo método vem da classe-mãe, que é do projeto e está à vista; só a avó é de fora (`typing.Protocol`). A regra rebaixa esses 17 casos, que estavam certos, para tracejada.
- *Analogia:* a portaria passou a só aceitar a chave se ela estiver no nome do morador. Mas aqui a chave está no nome da mãe dele, que mora no mesmo apartamento e está no cadastro; só a avó é de outra cidade.
- *Opções:*
  - **(a)** Refinar: aceitar também uma classe-mãe (ou mais acima) do receptor que a linearização alcança antes de qualquer base de fora ou desconhecida. Medido: as 17 voltam; nada mais muda nos quatro conjuntos; o `oauth2_token` continua tracejada; os testes passam. Entra um teste do caso (uma classe-mãe do projeto com uma base de fora).
  - **(b)** Ficar como está: a regra da sua mensagem ("da própria classe do receptor"), com o custo de 17 linhas cheias certas que viram tracejadas no Polar inteiro (nenhuma no recorte, no Healthchecks ou no ray tracer).
- *Recomendação:* **(a)**. O alvo é de uma classe que a cadeia conhece e que vem antes de qualquer parte desconhecida; a linha cheia é tão segura quanto as do `Chain::Methods`. O refino está pronto numa cópia; com o seu ok, levo ao repositório, com o teste, e rodo de novo os testes, o portão e o medidor.

**D2-2. As 4 `super()` no Polar inteiro.** (seção 6.2)
- *Em palavras simples:* você pediu para conferir que as 4 saem "para fora" também no inteiro. No inteiro elas saem lacuna, porque há 880 métodos `__init__` no projeto, e acima do limite a regra nem olha a família da classe. Era assim antes do 5e.
- *Analogia:* no prédio pequeno (o recorte), o porteiro olha a ficha e diz "é de fora". No prédio grande (o inteiro), há tantos moradores com o mesmo nome que ele nem abre a ficha: diz "não sei".
- *Opções:*
  - **(a)** Registrar o critério como cumprido no recorte, com o comportamento do inteiro escrito (já está assim na spec que preparei), sem mudar código.
  - **(b)** Abrir um item para depois: olhar a cadeia antes do limite de candidatas quando o receptor é `super()`.
- *Recomendação:* **(a)**, com (b) anotado em "Para acompanhar": a lacuna do inteiro não é falsa, e mudar a ordem do limite mexe em outra regra, fora do que a spec deste passo pediu.

**12.3 A asserção de `tipos_2_3a.rs:404`** (seção 3.2): passa de linha cheia `type` a `unique`, tracejada. Proponho aceitar: é a mesma linha cheia falsa do `oauth2_token`, num teste sintético.

**12.4 A grafia `module_not_analysed`.** Você pediu a grafia que o código já usa. O código usa as duas: "analyzed" em 8 comentários (`librarian-evidence`, `evidence.rs`, `store.rs`, `execution.rs`), "analysed" em 5 comentários do `resolve.rs` e no único identificador, o teste `limit_a_package_of_the_project_outside_the_analysed_folders_is_from_outside` (`certeza_5d.rs:341`). Fiquei com **analysed**, a do identificador e a do arquivo da regra. Se preferir "analyzed", são o nome do campo, a função `module_not_analysed`, os comentários novos e o teste.

**12.5 As correções da spec**, que você pediu para o fechamento: já estão no arquivo, para você ver junto (`git diff docs/plano/spec-05e-polar.md`):
- o Python 3.14.10 e o inventário (`:26` e a seção dos limites);
- as 14 linhas cheias do Polar inteiro, com as 3 do `operator` (`:40` e o critério de pronto);
- as 15 do Healthchecks (`:43`);
- os nomes `module_not_analysed` e `package_roots` (`:57` e a R2);
- o limite do Rust com as 48, na seção dos limites (D1-3);
- o critério das 48 `super()`: 44 lacuna ou tracejada, as 4 do `APIRoute` "para fora", certas, no recorte; no inteiro, lacuna `ABOVE_CANDIDATE_LIMIT`, como antes do 5e (critério de pronto; D2-2).
- **Uma pergunta:** a D1-2 (a checagem da classe com a cadeia `Unknown`) não está na spec. Quer que entre em "O que muda", como item 4?

**12.6 Para o fechamento** (depois do seu "validado"): a linha de base: o portão aprovou sem mudança de categoria, e no 5b e no 5c, nesse caso, ela não foi regravada; regravar ou não é decisão sua, com o `--gravar-base`. Depois, atualizar o `00-estado.md` (o passo fechado; em "Para acompanhar", as 48 do Rust como linhas cheias falsas "para fora" e como o primeiro item do passo do segundo projeto Rust), o commit e, depois do push, o CI.

## 13. Depois da sua resposta de 10/12 (D2-1 com a restrição) [verificado]

**O que você decidiu:** D2-1 (a), com a restrição (o refino só vale sem base desconhecida na linearização); D2-2 (a); a asserção de `tipos_2_3a.rs:405`, a grafia `analysed` e as correções da spec validadas; a D1-2 entra na spec como item 4 de "O que muda"; a linha de base não é regravada.

**A linha de base não é regravada.** As fontes mudaram de `801faa6b…` (244 arquivos, o 5d) para `1b64d95e0d9bdea5b5486fb9ea75662c04a36eb4fd57ff706156666036d94a9a` (245 arquivos: entrou o `tests/polar_5e.rs`, e mudaram os fontes da regra e os testes). O portão aprovou contra a linha de base do 5d sem nenhuma chamada da amostra mudando de categoria: não há o que regravar, como no 5b e no 5c. (Com o refino, as fontes mudam de novo; o número novo vai na rodada final do portão.)

### 13.1 O refino com a restrição

- **O código** (`crates/librarian-ingest/src/resolve.rs`): `known_ancestor` (`:1120-1137`), com o comentário do porquê (a base desconhecida pode herdar do mesmo ancestral e, na ordem do Python, vem antes dele); a checagem no `resolve` aceita a própria classe ou um ancestral conhecido (`own_class`); o comentário do `fits` cita os dois. Um ancestral conhecido: uma classe do projeto que a linearização alcança antes de qualquer base de fora, numa linearização sem nenhuma `Base::Unknown`.
- **Medido** (o medidor reconstruído do repositório, `final2\`):

| Conjunto | Chamadas | Contra o código da seção 5 | Contra o refino sem a restrição |
|---|---:|---|---|
| Healthchecks | 16.239 | 0 diferenças | 0 |
| Ray tracer | 2.545 | 0 | 0 |
| Recorte do Polar | 17.136 | 0 | 0 |
| Workspace do Librarian | 26.979 | 0 | — |
| **Polar inteiro** | 130.675 | **as 17, de tracejada a linha cheia** | **0** |

- **As 17 voltam e nada mais muda.** O Polar inteiro fica igual ao protótipo da Parada 1 com as mudanças 1 e 2 (`pt-m12`): 0 diferenças. A restrição não tirou nenhuma das 17: a linearização dos serviços de `polar/benefit/strategies/` não tem base desconhecida (a avó `typing.Protocol` é uma base de fora, depois do alvo).
- **A spec:** o item 4 de "O que muda", com o refino e a restrição.

### 13.2 Os dois testes novos, e o losango que não passa

Em `crates/librarian-ingest/tests/polar_5e.rs` (`app/core/heranca.py` no projeto do teste; `app/fora/u.py` fora das `inputs`, com `class U(Y)` que sobrescreve `mm`):
- `python_with_the_chain_unknown_a_known_ancestor_before_a_base_from_outside_stays_full`: `Servico(Mae)`, `Mae(Protocol)`, `self._propriedades()` → linha cheia para `Mae._propriedades`. **Passa.** Sem o `known_ancestor` (desligado numa troca temporária, desfeita), sai tracejada: o teste pega o refino.
- `python_with_an_unknown_base_in_the_linearization_a_known_ancestor_stays_dashed`: `C(A, U)`, `A(Y)`, `self.mm()` → você pediu tracejada. **Não passa: sai linha cheia `type` para `Y.mm`.**

**Por quê** [verificado: lido e rodado]. Essa linha cheia não vem do `fits` nem do refino (com o `known_ancestor` desligado, sai igual). Vem da busca da cadeia do 2.4b:
- A linearização (`linearize`, `resolve.rs:1831-1862`) junta as listas `[A, Y]`, `[U]` e `[A, U]` e dá `C, A, Y, U`: uma base desconhecida conta como sem ancestrais, e o `Y` passa à frente dela.
- A busca (`search`, `:1871-1900`) acha `Y.mm` antes de chegar ao `U` e devolve `Found`; a cadeia diz `Methods`, e a linha cheia sai por ela (`:2605`).
- No Python, se `U` é um `Y`, a ordem é `C, A, U, Y`, e quem responde é `U.mm`. É a mesma falha que a sua restrição evita no refino, mas na regra da cadeia.
- **Não é do 5e:** antes do 5e, com o `U` "de fora" (`Base::Outside`), a ordem e a busca davam o mesmo: `Y.mm` linha cheia.
- **Quantas no real:** o medidor conta as linhas cheias "type" do Python cujo alvo é de uma classe que a linearização põe antes de uma `Base::Unknown` (campo `lz`): **0** no Healthchecks, no ray tracer, no recorte e no Polar inteiro.

Por isso parei: o teste pede uma mudança na regra da cadeia (2.4b), que a spec não previu. A decisão D2-3 está abaixo. O teste está no arquivo, falhando; o `cargo test`, o portão e as baterias rodam de novo uma vez, depois da sua decisão.

**D2-3. O losango na busca da cadeia: corrigir neste passo?**
- *Em palavras simples:* quando uma classe tem duas mães e uma delas é desconhecida (não analisada), a regra monta a fila de "onde procurar o método" pondo a avó conhecida antes da mãe desconhecida. No Python, se a mãe desconhecida também descende dessa avó, ela vem antes, e pode ter o próprio método. A regra afirma com certeza um método que talvez não seja o que roda.
- *Analogia:* para achar quem tem a chave, a portaria pergunta primeiro à avó, porque não conhece a outra mãe. Mas a outra mãe mora mais perto e pode ter uma cópia.
- *Opções:*
  - **(a)** Corrigir na busca da cadeia: com uma `Base::Unknown` na linearização, o método achado só vale se for da própria classe ou de uma base direta declarada antes da primeira base desconhecida (no Python, essa nunca fica atrás dela: `class C(A, U)` com `U(A)` é erro de ordem). Senão, a busca diz "indeciso", e a chamada segue a regra do nome (tracejada). Medido pelo `lz`: nenhuma chamada real tem o padrão, então o custo esperado é 0; eu meço de novo nos cinco conjuntos com o código. O teste do losango passa.
  - **(b)** Não corrigir agora: o teste do losango passa a mostrar o limite (linha cheia, com o comentário), como o da RD-209, e o item vai para "Para acompanhar" e para a spec, em "Os limites que ficam".
- *Recomendação:* **(a)**. É a mesma razão da sua restrição, aplicada no outro caminho da linha cheia. O custo medido é 0, e a correção é local à busca. Com (b), a regra fica com duas respostas para o mesmo losango (o caminho do `fits`, tracejado; o da cadeia, linha cheia).

## 14. A D2-3 e a rodada final [verificado]

**O que você decidiu:** D2-3 (a). Na busca da cadeia, com uma base desconhecida na linearização, o método achado só dá linha cheia se for da própria classe do receptor ou de uma base direta declarada antes da primeira base desconhecida; senão, tracejada.

### 14.1 O código (`crates/librarian-ingest/src/resolve.rs`)

- `direct_bases` (`:1832`): as bases que a classe declara, na ordem escrita; saiu do `linearize`, que passa a usá-la (sem mudar o que ele faz).
- `ahead_of_unknown` (`:1869-1881`), com o porquê em inglês: pela MRO do Python (C3), uma base direta declarada antes nunca fica atrás da desconhecida (`class C(A, U)` com `U(A)` é erro de ordem); um ancestral mais acima pode ficar, se a desconhecida herdar dele (`C(A, U)`, `A(Y)`, `U(Y)` roda `C, A, U, Y`); e a junção daqui, sem conhecer as bases de `U`, punha o `Y` à frente.
- `search` (`:1912`): o método achado vale só com `ahead_of_unknown`; senão, `Search::Undecided`, e a chamada segue para o `fits` (onde o `known_ancestor` também recusa, pela restrição da D2-1) e sai tracejada pelo nome.

### 14.2 Os testes

Em `crates/librarian-ingest/tests/polar_5e.rs`, agora 9:
- o losango (`:276`): `C(A, U)`, `A(Y)` com `Y.mm`, `U` em `app/fora/u.py` (R1, não analisado; no disco, `class U(Y)` que sobrescreve `mm`) → `dashed:unique:name:SINGLE_SAME_NAME_CANDIDATE Y.mm`. **Passa.**
- o controle (`:286`): `C2(A2, U)` com o método na própria `A2` → `full:type:type A2.nn`. **Passa.**
- o dos 17 (`:267`), da D2-1. **Passa.**
- **Com a correção desligada** (`(false && !self.ahead_of_unknown(…))`, numa troca temporária, desfeita): só o losango falha, com `full:type:type Y.mm`. O teste pega a correção.

`cargo test --workspace --locked`: **saída 0; 570 passam, 0 falham, 1 ignorado** (eram 567; entraram os 3 de `polar_5e.rs` desta rodada). O log em `passo-05e\cargo-test-p2b.log`.

### 14.3 Medido de novo (o medidor reconstruído do repositório, `final3\`)

| Conjunto | Chamadas | Contra a D2-1 com a restrição (`final2`) | Contra o código da seção 5 (`final`) |
|---|---:|---|---|
| Healthchecks | 16.239 | 0 diferenças | 0 |
| Ray tracer | 2.545 | 0 | 0 |
| Recorte do Polar | 17.136 | 0 | 0 |
| Workspace do Librarian | 26.979 | 0 | 0 |
| Polar inteiro | 130.675 | 0 | só as 17 da D2-1 (tracejada → linha cheia) |

- **Nada muda além das 17 da D2-1.** O Polar inteiro fica igual ao protótipo da Parada 1 com as mudanças 1 e 2 (`pt-m12`): 0 diferenças.
- **A amostra do 5f** sorteada de novo com o inteiro final (`final3\pt.jsonl`): igual byte a byte à da seção 8. As respostas do recorte não mudaram, e as 17 estão fora dos arquivos do recorte.
- O gabarito de tipos (seção 7) não muda: as respostas do recorte são as mesmas.

### 14.4 O portão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`, sem `--previsao`: **saída 0, APROVADO**.
- **Fontes `184761be772fa9b27a968c18515e9dfbe2add82dc4760ac492559fa25ac4d968`, 245 arquivos.** Mudaram de novo desde a seção 4 (`1b64d95e…`) pelo `resolve.rs` (o `known_ancestor`, o `direct_bases`, o `ahead_of_unknown`) e pelo `tests/polar_5e.rs`; o número de arquivos é o mesmo. **A linha de base não é regravada** (decisão sua): o portão aprovou contra a do 5d (fontes `801faa6b…`, 244 arquivos) sem nenhuma chamada mudando de categoria.
- **Chamadas da amostra que mudaram de categoria: nenhuma.** `link_falso` 0 nos dois projetos; a amostra com as mesmas contagens da seção 4 (Healthchecks: 87 corretas, 15 candidatos falsos, 17 ambíguas, 33 sem candidato, 19 fora certa; ray tracer: 52, 1, 2, 10, 5); a invariante do `used_by` com 0 exceções nos dois; as edições antigas iguais.
- A `.studio` original inalterada (Healthchecks `cbf718d99cc6…`, 933 arquivos; ray tracer `44c30cc5b50d…`, 43).
- O relatório em `passo-05e\portao-p2b\`.

### 14.5 As baterias de tela

Uma por vez, `node tools/precisao/telas.js --so <nome>`, uma rodada cada, com o binário final (`passo-05e\baterias-b\`): **as 10 passam, 945 verificações, 0 falhas, 0 novas tentativas por CDN**. Os números por bateria são os da seção 10 (2.1 51, 2.2 56, 2.3 84, 2.3b 102, 2.4a 88, 2.4c 193, 2.4d-0 240, 2.4d 71, g3 14, tela-estado 46, com a parte B pulada, como deve).

Depois do portão e das baterias, a `.studio` original continua igual (Healthchecks `cbf718d99cc6…`, 933 arquivos; ray tracer `44c30cc5b50d…`, 43; `facts.jsonl` `57a5546d…`).

### 14.6 A spec

O item 4 de "O que muda" ganhou a D2-3 (a busca da cadeia, o porquê pela C3 e os testes do losango e do controle).
