# Passo 5d, Parada 1: a previsão

**Data:** 09/12/2026. **Base:** `main` em `ed9325f` (a documentação 5d). Healthchecks em `6c05a7a`, ray tracer em `e38254b`. Lido: `CLAUDE.md`, [00-estado.md](../../plano/00-estado.md), a [spec-05d](../../plano/spec-05d-endurecer-a-certeza.md), as RD-188 a RD-193 e as seções 1 a 7 de [documentacao-5d/parada-1.md](../documentacao-5d/parada-1.md).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Cada busca por `grep` diz o que ela não pega.

## 0. Resumo

| O quê | Resultado |
|---|---|
| As mudanças 1 a 4 no código (numa cópia) | Escritas como vão entrar, cada uma atrás de uma chave só de medição. Desligadas, a medição sai idêntica byte a byte à do código de hoje |
| Contagens contra a documentação 5d | **Batem todas, chamada a chamada** (o mesmo conjunto de ocorrências em cada mudança). Nenhuma diferença a explicar nas contagens; duas diferenças de desenho, sem efeito medido (seção 2.5) |
| 202 contra 201 | **Explicado:** são 202 chamadas com o tipo pelo retorno que a regra liga; 201 são linhas cheias e 1 é tracejada (`mat3.submatrix(1, 0)`, `src/matrix.rs:523`, duas candidatas). O protótipo contou "ligada", o 4b contou "linha cheia". Nada mudou no código entre os dois |
| Previsão do portão | `tools/precisao/previsao-passo-05d.json`: as **mesmas 10** da documentação (8 para `fora_certa`, 2 de `correta` a `ambigua`), nenhuma no ray tracer. Portão com o código da cópia: **APROVADO**, saída 0, exatamente as 10; níveis e amostra de usos iguais à linha de base (seção 4) |
| Achado | O registro do executor (DEC-40, não reprova) passa a dizer "não mostra" em HC-95, HC-96 e HC-97, porque a conferência do portão não lê a lista "para fora". Decisão sua (seção 7, item 4) |
| Conferência fora da verdade (RD-193) | Semente **20261209**. 20 do Healthchecks e as 24 do ray tracer na seção 5, para você conferir uma a uma. Na minha leitura, nenhuma vai para o projeto |
| Baterias de tela | Nenhuma lê a lista "para fora"; as duas que olham `NO_CANDIDATE_IN_PROJECT` olham chamadas que não mudam. Previsão: as 10 passam sem mudança (seção 6) |

## 1. Como medi [verificado]

- **Duas cópias de `HEAD`** (`git archive` de `crates/`, `examples/maintenance`, `Cargo.toml`, `Cargo.lock`) no scratchpad desta sessão: `base` (o código de hoje) e `novo` (com as mudanças).
- **As mudanças** foram escritas na `novo` por um script ([dados/parada-1/aplicar.js](dados/parada-1/aplicar.js)), como vão entrar no código, cada uma atrás de uma chave só de medição (`LIB5D_SEM=<dígitos>` desliga as listadas). As chaves não vão para o código da Parada 2.
- **O medidor** ([dados/parada-1/medidor.js](dados/parada-1/medidor.js)), só de leitura, acrescentado às duas cópias: para cada chamada que a regra responde, a resposta **como o `/api/calls` a dá** (a mesma função `answer` de `graph/v2.rs`: certeza, resolução, `basis`, motivo, alvos, "para fora") e os fatos de cada pergunta (a forma, o primeiro nome do receptor e o seu import, o escopo, o tipo do receptor, o tipo pelo retorno).
- **Runs novos**, gerados pelo studio da `novo` com as mudanças desligadas, numa cópia da `.studio` (`%TEMP%\librarian-precisao-ZBIwIe`; Healthchecks `20261209-133407`, ray tracer `20261209-133416`). **16.287 chamadas no Healthchecks e 2.545 no ray tracer**, as mesmas da documentação.
- **Sete medições por projeto:** a `base`; a `novo` toda desligada (sai **idêntica byte a byte** à `base`, nos dois projetos); cada mudança sozinha (m1 a m4); e todas juntas.
- **A análise** ([dados/parada-1/analise.js](dados/parada-1/analise.js)) compara chamada a chamada; a lista de **cada chamada que muda, por mudança**, está em [dados/parada-1/mudancas.json](dados/parada-1/mudancas.json) (agrupada por transição; em "todas", só o que difere da soma das mudanças sozinhas).
- **A `.studio` original não mudou:** antes e depois, Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…` (seção 8).

## 2. As mudanças, uma a uma [verificado]

### 2.1 Mudança 1, a opção C ampla (RD-188)

**No código:** `resolve.rs:2412` (`Scoped::Outside(basis)` passa a dar `RuledOut(basis)` sempre, sem pedir `same_named`) e `resolve.rs:2508` (`outside` sem pedir `!all.is_empty()`, o que também cobre o receptor de fora acima do teto).

| Transição | Healthchecks | Ray tracer |
|---|---:|---:|
| lacuna `NO_CANDIDATE_IN_PROJECT` → para fora, `basis: import` | **3.641** (2.356 nome importado + 1.285 receptor importado) | **8** (`use std::…`) |
| lacuna `NO_CANDIDATE_IN_PROJECT` → para fora, `basis: scope` | **705** (builtins) | **16** (prelúdio: `Some`, `Ok`, `Err`) |
| lacuna `ABOVE_CANDIDATE_LIMIT` → para fora, `basis: import` | **1** (`Thread.__init__(self)`, `hc/lib/emails.py:19`, HC-169) | 0 |
| **Total** | **4.347** | **24** |

Na amostra: HC-05, HC-91, HC-92, HC-93, HC-95, HC-96, HC-97, HC-11 (de `sem_candidato`) e HC-169 (de `candidatos_falsos`). **Igual à documentação** (seção 1.1 e 1.4 dela: 2.356 + 705 + 1.285 + 1 = 4.347; ray tracer 24).

### 2.2 Mudança 2, o receptor com chamada ou índice (RD-189)

**No código:** `module` (`resolve.rs:1072`) devolve `None` quando o receptor escrito tem `(` ou `[`, antes de olhar o primeiro nome (`:1076`); a chamada cai na regra do `x.m()`. O receptor com atributo (`os.path`, `User.objects`) continua pelo primeiro nome.

**Healthchecks: 21 mudanças** (ray tracer 0; a amostra não muda), as mesmas da documentação:

| Transição | Quantas | Chamadas |
|---|---:|---|
| para fora (`import`) → tracejada `unique`, `SINGLE_SAME_NAME_CANDIDATE` | 14 | `TimestampSigner().sign(…)` 9, `signing.TimestampSigner(salt="reports").sign("alice")` 3 (`hc/accounts/tests/test_unsubscribe_reports.py:20`, `:39`, `:61`), `TimestampSigner().unsign(…)` 2 (`hc/accounts/models.py:138`, `hc/accounts/decorators.py:21`). A candidata é `ShortHexTimestampSigner.sign` (ou `.unsign`) do projeto, `hc/lib/signing.py`: a errada, como a spec registrou no custo |
| para fora (`import`) → lacuna `NO_CANDIDATE_IN_PROJECT` | 7 | `now().replace(microsecond=0)` 3 (`hc/api/tests/test_list_checks.py:16`, `hc/api/tests/test_get_check.py:17`, `hc/front/templatetags/hc_extras.py:223`), `now().timestamp()` (`hc/front/tests/test_log_events.py:92`), `render_to_string(…).strip().replace(…)` (`hc/api/transports.py:122`), `naturaltime(…).replace(…)` (`hc/api/models.py:831`), `render(…).replace(…)` (`hc/lib/emails.py:46`) |

As 9 do `TimestampSigner().sign(…)`: `hc/accounts/tests/test_sudo_mode.py:35`, `:48`, `:61`; `hc/accounts/models.py:134`; `hc/test.py:76`; `hc/accounts/decorators.py:43`, `:48`; `hc/accounts/tests/test_change_email_verify.py:23`; `hc/accounts/tests/test_check_token.py:16`.

**Com a mudança 1:** as 49 chamadas que a C sozinha mandaria para fora e que, com a B1, continuam lacuna como hoje (48 com chamada no receptor, 1 com índice; entre elas HC-11). As cabeças: `now` 9, `json` 7, `User` 7, `hashlib` 6, `TimestampSigner` 4, `render_to_string` 2, `token_urlsafe` 2, `dedent` 2 e 1 de cada: `salted_hmac`, `urlparse`, `Path`, `os`, `mail` (o índice, `mail.outbox[1]…`), `hmac`, `F`, `render`, `settings`, `segno`. A lista está em `mudancas.json` (`hc.todas.voltam_a_hoje`).

### 2.3 Mudança 3, o tipo pelo retorno só de linha cheia (RD-190)

**No código:** a trava do 4b (`binding_targets`, `resolve.rs:1286`) vale para toda chamada que liga um receptor, nas duas linguagens: `Linked` com um alvo, que não seja `unique` nem `trait`, e não produção chegando a teste. Sem ela, `binding_return` não dá tipo, e a chamada cai na regra de sempre.

**Healthchecks: 5 mudanças, as 5 da documentação.** Ray tracer 0.

| Chamada | Hoje | Depois |
|---|---|---|
| `profile.send_instant_login_link(membership=m, …)`, `hc/accounts/models.py:491` | cheia, `type` | tracejada `unique`, `SINGLE_SAME_NAME_CANDIDATE` (`Profile.send_instant_login_link`) |
| `profile.send_instant_login_link(redirect_url=…)`, `hc/accounts/views.py:181` (**HC-107**) | cheia, `type` | tracejada `unique` (a mesma) |
| `profile.send_instant_login_link()`, `hc/accounts/views.py:239` | cheia, `type` | tracejada `unique` (a mesma) |
| `profile.send_transfer_request(project)`, `hc/accounts/views.py:494` | cheia, `type` | tracejada `unique` (`Profile.send_transfer_request`) |
| `tr.can_accept()`, `hc/accounts/views.py:512` (**HC-110**) | cheia, `type` | tracejada `homonym`, `SAME_NAME_CANDIDATES` (`Profile.can_accept`, `Member.can_accept`) |

Nenhum motivo novo no catálogo.

### 2.4 Mudança 4, o tipo escrito pelo escopo (RD-191)

**No código:**
- **`x.m()`, nas duas linguagens** (`receiver_types`, `resolve.rs:792`): os nomes que o grafo ligou ao tipo escrito são descartados quando o escopo não os deixa valer. Um método novo, `written_by_scope`: no **Python**, vale só quando `written_class` liga o nome à classe; no **Rust**, só não vale quando `rust_type_at` diz `Outside` (o que o escopo não decide fica, como hoje).
- **`T::f`, no Rust** (`:779`): o tipo `T` é descartado quando o escopo diz `Outside` **e** o projeto tem um tipo com esse nome (seção 2.5).

**Resposta: 0 mudanças nos dois projetos.** Por dentro, o tipo do receptor some em **exatamente as 4 chamadas do Python** que a documentação achou erradas pelo nome, e em nenhuma outra (Rust 0):

| Chamada | Tipo pelo nome hoje | Resposta (igual antes e depois) |
|---|---|---|
| `data.encode()`, `hc/lib/curl.py:172` | `Signal.Data` | lacuna `NO_CANDIDATE_IN_PROJECT` |
| `project.save()`, `hc/accounts/migrations/0018_auto_20190112_1426.py:21` | `Project` | lacuna `NO_CANDIDATE_IN_PROJECT` |
| `a.add(…)`, `hc/integrations/apprise/transport.py:28` | `Apprise` | lacuna `ABOVE_CANDIDATE_LIMIT` |
| `a.notify(…)`, `hc/integrations/apprise/transport.py:34` | `Apprise` | lacuna `ABOVE_CANDIDATE_LIMIT` |

### 2.5 Contra o protótipo da documentação [verificado]

- **As contagens:** comparei, por ocorrência (`ARQUIVO@início-fim`), as chamadas que mudam aqui e no protótipo (`documentacao-5d`, scratchpad da sessão anterior), em cada mudança e com todas ([dados/parada-1/contra-prototipo.js](dados/parada-1/contra-prototipo.js)): **o mesmo conjunto em todos os casos**, nenhuma só aqui, nenhuma só lá (Healthchecks m1 4.347, m2 21, m3 5, m4 0, todas 4.324; ray tracer m1 24, todas 24, o resto 0). **Não há diferença de contagem a explicar.**
- **Duas diferenças de desenho**, sem efeito medido nos dois projetos [leitura sobre o efeito fora deles]:
  1. **`T::f` no Rust:** o protótipo descartava o `T` sempre que o escopo dizia `Outside`; eu descarto só quando o projeto também tem um tipo com esse nome. Motivo: com um nome que não colide (`Vec::new()`, `String::from(…)`), o `T` não aponta para nada do projeto, e hoje ele serve para afastar um método do projeto que não lhe pertence (`fits`, `resolve.rs:1015`; `type_rules_out`, `:1037-1039`). Descartá-lo poderia transformar esse "para fora pelo tipo" numa tracejada `unique`. A documentação mediu 19 `T::f` com o escopo dizendo "de fora", nenhum com nome de tipo do projeto, e o protótipo não mudou nenhum: por isso as duas versões dão 0 aqui.
  2. **Python:** o protótipo perguntava `class_named` com as classes candidatas; eu pergunto `written_class`, que é o que a regra já usa para achar a classe do receptor (inclui o receptor `self` e as classes acima do teto). Mesmo resultado: as 4 chamadas.

## 3. O 202 contra 201 [verificado]

No ray tracer, **202 chamadas** têm o tipo do receptor vindo do retorno (2.3c/P5, `by_return` dá `Named`) e são ligadas pela regra (`Linked`). Pela resposta:
- **201 são linhas cheias** com um alvo: 168 `type` e 33 `trait_default`;
- **1 é tracejada:** `mat3.submatrix(1, 0)`, `src/matrix.rs:523`, com `let mat3 = Matrix::from([…])` (`:517`). O retorno de `from` dá `Matrix` sem o argumento constante, e os dois `submatrix` cabem: `impl Matrix<3>` (`:26`) e `impl Matrix<4>` (`:91`). A regra devolve `Linked(Type, [2 alvos])`, que a resposta mostra como `homonym`, `SAME_NAME_CANDIDATES`.

**A diferença é de definição, não de código:** o protótipo da documentação contou "`Linked`" (202, `res === 'linked'` no script `q345.js` dele); o 4b contou "linha cheia" (201; `passo-04b/parada-2.md`, seção 4, "linhas cheias cujo tipo do receptor vem do retorno"). O script de contagem do 4b não ficou salvo, só o resultado (`passo-04b/dados/parada-2/a1.json`); a reconstrução acima dá 201 pela leitura do 4b e 202 pela do protótipo, sobre os mesmos dados. No Healthchecks as duas leituras dão 16 (todas linhas cheias).

**Para o passo 6** [leitura]: a tracejada `mat3.submatrix` não se apoia em tracejada nenhuma (a chamada que liga `mat3` é `Matrix::from`, linha cheia); a mudança 3 não a toca, e ela já sai tracejada.

## 4. A previsão do portão

**O arquivo:** [`tools/precisao/previsao-passo-05d.json`](../../../tools/precisao/previsao-passo-05d.json), no formato do 4b. As mesmas 10 chamadas da documentação (seção 7 dela):

| Chamada | De | Para | Por quê |
|---|---|---|---|
| HC-05, HC-91, HC-92, HC-93, HC-95, HC-96, HC-97 | `sem_candidato` | `fora_certa` | mudança 1, `basis: import` |
| HC-169 | `candidatos_falsos` | `fora_certa` | mudança 1, o receptor de fora acima do teto |
| HC-107 | `correta` | `ambigua` | mudança 3, `unique` |
| HC-110 | `correta` | `ambigua` | mudança 3, `homonym` (2) |

HC-11 (`hashlib.sha1(…).hexdigest()`) mudaria com a 1 sozinha, e a 2 a deixa como hoje: fora da previsão, de propósito. Ray tracer: nenhuma.

**O portão com o código da cópia** [verificado]: `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --bin <cópia novo>\target\release --saida <scratchpad>\portao --previsao tools/precisao/previsao-passo-05d.json`, as quatro mudanças ligadas, 5 min 2 s:
- **Saída 0, APROVADO** contra a linha de base, que não foi regravada.
- **Amostra, Healthchecks (171):** `correta` 87 (−2), `link_falso` 0, `candidatos_falsos` 15 (−1), `ambigua` 17 (+2), `sem_candidato` 33 (−7), `fora_certa` 19 (+8). **Ray tracer (70): igual** (52 / 0 / 1 / 2 / 10 / 5). As cheias certas do Healthchecks sobem de 100 para 106.
- **Mudaram de categoria exatamente as 10 previstas, e nenhuma outra** (a lista do relatório do portão é a da tabela acima).
- **Contra a linha de base, item a item** ([dados/parada-1/portao-vs-base.js](dados/parada-1/portao-vs-base.js)): os **níveis sintéticos iguais**; a **amostra de usos igual** nos dois projetos; o ray tracer igual em tudo. No Healthchecks mudam, só como registro: a invariante do `used_by` (2.156 → 2.160 links, todos conferidos na volta, **0 exceções**); a população das chamadas `obj.metodo()` (`no_candidate_in_project` 1.286 → 1.101, `out_of_project` 27 → 213, `type` 178 → 173, `unique` 146 → 150, `homonym` 187 → 188, `above_candidate_limit` 24 → 23); a auditoria dos fatos, **F2, F3 e F26 de "não depende" a "correto"**, nenhum piora (como na documentação); e o executor (abaixo).
- **Achado: o registro do executor (DEC-40) passa de "sim" a "não" em HC-95, HC-96 e HC-97.** Não é perda: a conferência do portão procura a chamada só em `links` e `unresolved` da resposta do executor (`tools/precisao/portao.js:294`), e as três agora saem na lista `out_of_project`, que a resposta do executor também traz, com o `via` do campo (`crates/librarian-ingest/src/graph/v2.rs:648-661`) [verificado no código; não pedi a resposta à mão]. A conferência é "registrada, não reprova" (`portao.js:288-289`). **É uma decisão sua** (seção 7, item 4).
- **Editions antigas** passam no `verify-graph`, com os arquivos iguais; as `occKey` das fixtures, 0 colisões; a `.studio` original, inalterada.

## 5. A conferência fora da verdade validada (RD-193)

**O sorteio** [verificado]: [dados/parada-1/sorteio.js](dados/parada-1/sorteio.js), saída em [dados/parada-1/sorteio.json](dados/parada-1/sorteio.json).
- **Semente: 20261209.** Gerador `mulberry32`; Fisher-Yates parcial sobre cada população **ordenada por `ARQUIVO@início-fim`** (ordem de bytes); as classes sorteadas nesta ordem: nome importado (8), receptor importado (6), builtin (6). Rodar de novo com a mesma semente sobre o mesmo `mudancas` dá as mesmas 20.
- **As populações** (as chamadas que a regra nova manda para fora e hoje não mandava, com as quatro mudanças): nome importado de fora **2.356**, receptor importado de fora **1.237** (1.285 + 1 acima do teto − as 49 da mudança 2), builtin **705**.
- **O trecho do import** foi achado no fonte (Healthchecks em `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks`, ray tracer em `C:\Users\beatl\Documents\Projetos\renderer`): a última instrução de import antes da chamada que traz o nome que a regra leu. Nos builtins, procurei no arquivo qualquer ligação do nome (`def`, `class`, atribuição, `import`, `as`, `for`, `global`): **0 em todos os 6**. O que essa busca não pega: um nome posto por `globals()`, `exec` ou `builtins`, ou por um `import *` (este a regra já deixa sem decidir, `resolve.rs:2030`).

### 5.1 Healthchecks, as 20 do sorteio

| # | Classe | Local | Chamada | A regra diz | O import no fonte (linha: trecho) |
|---|---|---|---|---|---|
| S1 | nome importado | `hc/accounts/management/commands/sendflappingnotices.py:27` | `Count` | fora, `import` | `:9` `from django.db.models import Count` |
| S2 | nome importado | `hc/front/views.py:480` | `Http404` | fora, `import` | `:25` `from django.http import ( Http404, HttpRequest, … )` |
| S3 | nome importado | `hc/front/urls.py:28` | `path` | fora, `import` | `:3` `from django.urls import include, path` |
| S4 | nome importado | `hc/api/views.py:64` | `Field` | fora, `import` | `:35` `from pydantic import BaseModel, Field, ValidationError, field_validator, model_validator` |
| S5 | nome importado | `hc/integrations/slack/tests/test_notify.py:265` | `patch` | fora, `import` | `:5` `from unittest.mock import Mock, patch` |
| S6 | nome importado | `hc/front/tests/test_pause.py:71` | `now` | fora, `import` | `:5` `from django.utils.timezone import now` |
| S7 | nome importado | `hc/accounts/views.py:620` | `reverse` | fora, `import` | `:29` `from django.urls import Resolver404, resolve, reverse` |
| S8 | nome importado | `hc/front/urls.py:16` | `path` | fora, `import` | `:3` `from django.urls import include, path` |
| S9 | receptor importado | `hc/api/migrations/0042_auto_20181029_1522.py:10` | `migrations.AlterField(…)` | fora, `import` (cabeça `migrations`) | `:3` `from django.db import migrations, models` |
| S10 | receptor importado | `hc/integrations/telegram/tests/test_notify.py:113` | `json.dumps({"id": 123, "thread_id": 456})` | fora, `import` (cabeça `json`) | `:3` `import json` |
| S11 | receptor importado | `hc/accounts/migrations/0003_profile_token.py:10` | `migrations.AddField(…)` | fora, `import` (cabeça `migrations`) | `:3` `from django.db import migrations, models` |
| S12 | receptor importado | `hc/api/migrations/0117_fill_badge_key.py:22` | `migrations.RunPython(fill_badge_key, migrations.RunPython.noop)` | fora, `import` (cabeça `migrations`) | `:6` `from django.db import migrations` |
| S13 | receptor importado | `hc/accounts/models.py:499` | `User.objects.filter(id=self.owner_id)` | fora, `import` (cabeça `User`) | `:15` `from django.contrib.auth.models import User` |
| S14 | receptor importado | `hc/api/management/commands/sendreports.py:23` | `time.sleep(1)` | fora, `import` (cabeça `time`) | `:4` `import time` |
| S15 | builtin | `hc/api/models.py:1200` | `int` | fora, `scope` | nenhum import; 0 ligações do nome no arquivo |
| S16 | builtin | `hc/accounts/tests/test_senddeletionscheduled.py:28` | `super` | fora, `scope` | nenhum import; 0 ligações |
| S17 | builtin | `hc/front/templatetags/hc_extras.py:133` | `int` | fora, `scope` | nenhum import; 0 ligações |
| S18 | builtin | `hc/integrations/email/tests/test_edit.py:67` | `len` | fora, `scope` | nenhum import; 0 ligações |
| S19 | builtin | `hc/integrations/pushbullet/tests/test_add_complete.py:94` | `str` | fora, `scope` | nenhum import; 0 ligações |
| S20 | builtin | `hc/api/tests/test_ping.py:73` | `bytes` | fora, `scope` | nenhum import; 0 ligações |

**Minha leitura** [leitura]: as 14 com import vêm do Django (`django.db.models`, `django.http`, `django.urls`, `django.utils.timezone`, `django.db`, `django.contrib.auth.models`), do `pydantic`, do `unittest.mock` e da biblioteca padrão (`json`, `time`); nenhuma raiz é `hc`; nenhum import é relativo. As 6 builtins são builtins do Python. **Nenhuma vai para o projeto.** S13 (`User.objects.filter(…)`) é o `User` do Django; o Healthchecks não declara `User` (a regra diz "de fora" porque não acha `django/contrib/auth/models.py` nas pastas analisadas).

### 5.2 Ray tracer, as 24

| # | Local | Chamada | A regra diz | O `use` no fonte |
|---|---|---|---|---|
| R1 | `src/bin/cena_video.rs:91` | `Some` | fora, `scope` (prelúdio) | nenhum `use` |
| R2 | `src/bin/cena_video.rs:175` | `write` | fora, `import` | `:9` `use std::fs::write;` |
| R3 | `src/bin/librarian_measure.rs:73` | `write` | fora, `import` | `:8` `use std::fs::write;` |
| R4 | `src/bin/librarian_measure_mesh.rs:62` | `Some` | fora, `scope` (prelúdio) | nenhum `use` |
| R5 | `src/bin/librarian_measure_mesh.rs:87` | `write` | fora, `import` | `:9` `use std::fs::write;` |
| R6 | `src/cone.rs:87` | `swap` | fora, `import` | `:1` `use std::mem::swap;` |
| R7 | `src/cube.rs:38` | `swap` | fora, `import` | `:1` `use std::mem::swap;` |
| R8 | `src/cylinder.rs:80` | `swap` | fora, `import` | `:1` `use std::mem::swap;` |
| R9 | `src/intersection.rs:122` | `Some` | fora, `scope` (prelúdio) | nenhum `use` |
| R10 | `src/obj.rs:115` | `read_to_string` | fora, `import` | `:1` `use std::fs::read_to_string;` |
| R11 | `src/obj.rs:159` | `read_to_string` | fora, `import` | `:1` `use std::fs::read_to_string;` |
| R12 | `src/scene.rs:14` | `Err` | fora, `scope` (prelúdio) | nenhum `use` |
| R13 | `src/scene.rs:17` | `Err` | fora, `scope` | nenhum `use` |
| R14 | `src/scene.rs:19` | `Ok` | fora, `scope` | nenhum `use` |
| R15 | `src/scene.rs:35` | `Ok` | fora, `scope` | nenhum `use` |
| R16 | `src/scene.rs:37` | `Err` | fora, `scope` | nenhum `use` |
| R17 | `src/scene.rs:51` | `Err` | fora, `scope` | nenhum `use` |
| R18 | `src/scene.rs:68` | `Err` | fora, `scope` | nenhum `use` |
| R19 | `src/scene.rs:71` | `Err` | fora, `scope` | nenhum `use` |
| R20 | `src/scene.rs:73` | `Ok` | fora, `scope` | nenhum `use` |
| R21 | `src/scene.rs:130` | `Err` | fora, `scope` | nenhum `use` |
| R22 | `src/scene.rs:133` | `Err` | fora, `scope` | nenhum `use` |
| R23 | `src/scene.rs:141` | `Ok` | fora, `scope` | nenhum `use` |
| R24 | `src/triangle.rs:33` | `Some` | fora, `scope` | nenhum `use` |

**O prelúdio** [verificado por `grep` no `src/` do ray tracer]: nenhum item `fn`, `struct`, `enum`, `type`, `const`, `static`, `trait` ou `mod` chamado `Ok`, `Some` ou `Err`, e nenhuma variante com esses nomes (as linhas que o `grep` acha são usos: `Some("v") =>`, `Ok(())`, `Err(…)`). As 3 macros do projeto (`count!`, `assert_equivalent!`, `not_equivalent!`) não geram itens com esses nomes (li `src/count.rs:70-79`). O que o `grep` não pega: um item gerado por macro de outra crate.

**Minha leitura** [leitura]: 16 são os construtores de `Option` e `Result` da `std`, 8 vêm de `use std::…`. **Nenhuma vai para o projeto.**

**Conferida (09/12/2026):** as 44 linhas (S1 a S20, R1 a R24) foram **extraídas pelo agente**, com a linha da chamada e a do import lidas do fonte por [dados/parada-1/conferir.js](dados/parada-1/conferir.js) (mais as buscas: `class User` em `hc/`, 0; as definições de `Ok`, `Some` e `Err` em `src/`, 0; nenhum `use` no nível do módulo em `src/scene.rs`), e **conferidas pelo usuário sobre a tabela**. Nenhuma vai para o projeto: a opção C não reprova.

## 6. O que as baterias de tela devem sentir

**A busca** [verificado: [dados/parada-1/baterias-grep.js](dados/parada-1/baterias-grep.js) e [baterias-casos.js](dados/parada-1/baterias-casos.js), sobre os 10 arquivos que o `tools/precisao/telas.js` roda]:
- **A lista "para fora" do `/api/calls`** (`out_of_project`): **nenhuma bateria a lê** (0 ocorrências de `out_of_project`, `OUT_OF_PROJECT` ou "fora do projeto" nos 10 arquivos).
- **`NO_CANDIDATE_IN_PROJECT`, contado ou mostrado:**
  - **2.2** (`tela-22.js:167-171`): `check.save()` (HC-F14, `hc/api/views.py:418`) tem de sair `NO_CANDIDATE_IN_PROJECT`, e o texto do motivo tem de aparecer. **Não muda:** `check` é uma variável local, que nenhuma das mudanças toca.
  - **g3** (`tela-g3.js:99-108`): o grupo "Sem candidato no projeto" tem de conter `items[0]…` e dizer que não afirma "externa". **Não muda:** projeto sintético, `items` é parâmetro de `seed` (`synthetic/pkg/fan.py:1`), não import.
  - O resumo "Chamadas não apresentadas: N" da g3 compara a página com a própria resposta: muda junto.
- **As contagens do `used_by`** (2.4d, `tela-24d.js:122-189`): `Webhook.is_noop`, `Channel.notify` (aceita qualquer número), `Transport.notify`, `World::color_at` e `Patterns::from`. **Nenhuma chamada que muda tem esses nomes**, a não ser `migrations.RunPython(fill_last_notify, …)` (`hc/api/migrations/0082_fill_last_notify.py:28`), que não é chamada a `notify`.
- **Os 45 locais (`ARQUIVO:linha`) citados nas 10 baterias:** só 1 cai numa linha que muda, `hc/integrations/telegram/transport.py:15` (2.4c). O caso da bateria é `super().__init__(…)`, que **não muda**; quem muda é a chamada `super()` da mesma linha (lacuna → para fora, `scope`), que a bateria não conta.
- **O que a busca não pega:** verificações sobre textos da página por expressão genérica e as capturas de tela, que nenhuma bateria compara.

**Previsão** [leitura]: as 10 baterias passam sem mudança. A página da vista Caminho mostra mais chamadas "para fora" e menos "sem candidato" no Healthchecks; nenhuma verificação depende dessas contagens.

## 7. Riscos e achados

1. **O desenho do `T::f`** (seção 2.5, item 1): escolhi não descartar um nome de fora que não colide com um tipo do projeto. A spec diz "o tipo achado pelo nome é descartado quando o escopo diz que o nome é de fora" [leitura: um nome que não colide não acha nenhum tipo do projeto]. Sem efeito nos dois projetos. **Decidido (usuário, 09/12/2026): fica esta versão (RD-195)**, escrita na spec como a leitura da RD-191 para o `T::f`, com um teste de um tipo de fora que não colide (`Vec::new()`) mostrando que a resposta não muda.
2. **As 14 tracejadas `ShortHexTimestampSigner.sign`/`.unsign`** (mudança 2): a candidata é errada; a verdade é o `sign` do Django. É o custo registrado na spec (RD-189). Elas ficam com `out_of_project_possible`, como toda tracejada.
3. **O `used_by`** [leitura, pelas listas da seção 2]: a mudança 3 faz 5 usos ligados de `Profile.send_instant_login_link` (3), `Profile.send_transfer_request` e `Profile.can_accept` passarem a possíveis; a mudança 2 dá 14 usos possíveis novos a `ShortHexTimestampSigner.sign`/`.unsign`; a mudança 1 tira 1 chamada acima do teto da conta dos `__init__` (HC-169). A amostra de usos do portão não muda (seção 4).
4. **O registro do executor no portão (seção 4):** HC-95, HC-96 e HC-97 passam a sair na lista `out_of_project` da resposta do executor, que a conferência do portão não lê. **Decisão sua**, para a Parada 2: (A) deixar como está e escrever o motivo no relatório; (B) a conferência passar a ler também `out_of_project` (uma linha em `tools/precisao/portao.js:294`; só registro, não muda o veredito). Recomendo B: sem ela, o relatório do portão diz "não mostra" sobre uma chamada que a resposta mostra. **Decidido (usuário, 09/12/2026): B (RD-194), com uma condição:** rodar o portão antes e depois da mudança em `portao.js:294` e mostrar que só o registro do executor muda (HC-95, HC-96, HC-97 e qualquer outra que passe de "não mostra" a "mostra"), com o veredito, as categorias, os níveis e a auditoria dos fatos iguais.

**Validada pelo usuário em 09/12/2026.** Para a Parada 2, o usuário pediu também: acrescentar ao custo da RD-189 que as 14 tracejadas dão 14 usos possíveis novos a `ShortHexTimestampSigner.sign`/`.unsign` (a candidata errada), visíveis no "quem chama".

## 8. O que mudou em cada crate (RD-91) e os dados

- **Nenhuma crate mudou no repositório.** As mudanças e o medidor viveram só nas cópias do scratchpad (`C:\Users\beatl\AppData\Local\Temp\claude\s\671487535244\scratchpad\5d\`: `base\`, `novo\`, `med\`, `mudancas.json`, `portao\`).
- **Arquivos novos no repositório:** este relatório; `tools/precisao/previsao-passo-05d.json`; `docs/reports/passo-05d/dados/parada-1/` (os scripts, `mudancas.json` e `sorteio.json`).
- **Mudado:** `docs/plano/spec-05d-endurecer-a-certeza.md`, a linha do estado (validada em 09/12/2026, RD-188 a RD-193), para o commit do fechamento.
- **Os ajustes de documentação pedidos:** os intervalos "RD-1 a RD-…" (`CLAUDE.md:3`, `docs/plano/00-estado.md:8`, `docs/plano/decisoes.md:1`, `docs/plano/PLANO.md:5`) **já iam até RD-193**; nenhum atrasado. Os READMEs não têm intervalo de RD. A tabela dos passos dos READMEs (`README.md:113-125`, `README.pt-BR.md:117-129`) mostra a ordem do plano, e **já tem o 5d e o 5e** (`planned`/`planejado`): nada a mudar.
- **A `.studio` original:** antes, Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos), ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43), `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`; depois da medição e do portão, **os mesmos três** [verificado, [dados/parada-1/hash.js](dados/parada-1/hash.js)].
- **Fica em `%TEMP%`** a cópia da `.studio` com os runs da medição (`librarian-precisao-ZBIwIe`).
