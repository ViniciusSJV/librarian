# Passo 0, Parada 1: backup, gabarito com um comando, indexadores SCIP

**Estado:** validado pelo usuário em 30/11/2026 (RD-66 a RD-68). Decisões e ajustes da primeira leitura já incorporados (seção 4).

**Base:** `main` em `57f53b8`, fontes do portão `3aeb2fa7…` (250 arquivos). **Nada em `crates/` mudou.** As fixtures não mudaram. A `.studio` original, o Healthchecks e o ray tracer foram só lidos (conferência no fim). Nenhum LLM foi chamado.

**Regras de evidência:** **verificado** = lido no código ou executado nesta sessão (com o comando ou `ARQUIVO:linha`); *leitura minha* = interpretação.

**Decisões do usuário nesta parada (30/11/2026):**
- backup em `C:\Users\beatl\librarian-backups`, cópia simples;
- `scip-python` instalado localmente, fora do repositório;
- Rust: índice e régua de execução só em cópias;
- depois da falha do `scip-python` no Windows (item 3), **o Python fica na reserva**;
- as decisões da seção 4.

---

## 1. Backup (item 1)

Em `C:\Users\beatl\librarian-backups\2026-11-30\`: `studio\`, `librarian-gabaritos\`, um manifesto de cada (`<nome>.manifesto.txt`, uma linha `sha256  caminho` por arquivo, ordenada por bytes) e um `LEIAME.txt`.

| Original | Arquivos | SHA-256 da lista | Conferência (verificado) |
|---|---:|---|---|
| `librarian/.studio` | 974 | `bc17afdd8bdc…` | as listas de antes e da cópia são idênticas (`cmp`). Pelo método do portão (`hashProject`, `tools/precisao/lib.js:23`), a cópia dá `healthchecks-25597e41` 932 arquivos `61cd25c10688…` e `renderer-9b78f3a9` 42 arquivos `612cdbf65e15…`, os mesmos da spec (`spec-00-preparacao.md:20`) |
| `C:\Users\beatl\librarian-gabaritos` | 12.499 | `0e8d36803b04…` | listas idênticas (`cmp`) |

O manifesto é feito por `docs/reports/passo-00/dados/manifesto.js` (`node manifesto.js <pasta> <saida.txt>`).

O backup do gabarito foi feito **antes** de a pasta `passo-00\` (seção 2) ser criada dentro de `librarian-gabaritos`.

## 2. O gabarito com um comando (item 2)

**Novos:**
- `tools/precisao/gabarito/gabarito.js` (190 linhas). Ele encadeia, na ordem do relatório 04 (J1): `librarian.js` → `execucao_py.py` → `tipos_py.py` → `rs-sonda` e drivers → `rust-analyzer scip` → `medir.js` → `tabelas.js`;
- `tools/precisao/gabarito/falhas_hc.js` (68 linhas), as falhas conhecidas da suíte do Healthchecks, do ajuste (a).

Nenhum dos scripts antigos mudou.

| O que a spec pede | Onde (verificado, por leitura) |
|---|---|
| Versões gravadas (MAP-O36) | `versoes.json`: node, git, cargo, rustc, rust-analyzer, Python, mypy, uv, o `pyvenv.cfg`, `pip-freeze.txt` (com hash) e django, django-stubs, django-stubs-ext e mypy lidos do freeze (`gabarito.js:97-117`) |
| Commit dos projetos antes de medir (MAP-O38) | recusa se o HEAD não for `6c05a7a`/`e38254b` ou se houver mudança fora das ignoradas (`:23`, `:91-96`) |
| Réguas do Python numa cópia (MAP-O39) | cópia do Healthchecks sem `.git` (`copyOf`, `:82`); as duas réguas rodam nela (`:129-145`) |
| `rs-sonda` com `CARGO_TARGET_DIR` fora do repositório (MAP-O40) | `:149`. Conferido depois: `tools/precisao/gabarito/rs-sonda/` só tem `Cargo.lock`, `Cargo.toml` e `src` |
| Drivers e comando do índice no código (MAP-O35) | drivers em `:154-159`, gravados em `versoes.json` (`drivers_rt`); índice em `:164` |
| Originais conferidos no fim | HEAD e `git status --porcelain --ignored` antes e depois (`:180`) |
| Saídas | pasta nova obrigatória, fora do repositório (`:42-44`); `comandos.json` (comando, cwd, env, segundos, código de saída por etapa), `logs/<etapa>.log`, `hashes.txt` (`:187`) |
| Refazer só a comparação | `--de <pasta> --etapas medir,tabelas` copia as 6 entradas guardadas (`:49-50`) |

### A suíte do Healthchecks sai com 1 no Windows

A rodada nova deu "FAILED (failures=1, errors=28)", igual à do 2.4e (verificado: `librarian-gabaritos\saida\execucao-hc.log`). O conjunto de falhas é o mesmo nas três rodadas: o 2.4e, a tentativa 1 e a rodada 2. A lista ordenada dos cabeçalhos `ERROR:`/`FAIL:` dá o mesmo hash nas três (`7d40caf633f3`).

| Falhas | Motivo (verificado, contando nos três logs) |
|---|---|
| 26 ERROR (`signal.tests.test_notify`, 23; `signal.tests.test_signal_captcha`, 3) | `AttributeError: module 'socket' has no attribute 'AF_UNIX'`, em `hc/integrations/signal/transport.py:130`. O Windows não tem `AF_UNIX` |
| 2 ERROR (`accounts.tests.test_senddeletionscheduled`: `test_it_notifies_channel`, `test_it_skips_email_channels_of_team_members`) | `ValueError: Invalid format string`, em `hc/accounts/management/commands/senddeletionscheduled.py:39`, `strftime("%B %-d, %Y")`. O Windows não aceita `%-d` |
| 1 FAIL `test_get_status_handles_autumn_dst_transition` | `AssertionError: 'down' != 'up'`, em `hc/api/tests/test_check_model.py:450` |

**Correção:** a versão anterior deste relatório dizia "os 28 erros são `socket.AF_UNIX`". Estava errado, porque generalizei a partir do fim do log. São 26 `AF_UNIX` e 2 de `strftime`.

**Ajuste (a):**
- `falhas_hc.js` guarda as 29 falhas por id do teste, cada uma com o motivo esperado. Para cada uma, o traceback tem de ter o arquivo e a linha, e a mensagem (`falhas_hc.js:13-33`).
- `check` (`:46-60`) acusa três coisas: falha nova, falha que sumiu e motivo diferente.
- A etapa aceita a saída 1 só com o JSONL gravado e as falhas exatamente as conhecidas (`gabarito.js:129-142`). Qualquer outra falha para a régua com erro.
- A lista de falhas, se é a conhecida e os problemas vão para `versoes.json` (`suite_hc`), mesmo quando a régua para.

Conferido:
- `node tools/precisao/gabarito/falhas_hc.js <log>` dá `ok` nos três logs reais.
- Três logs adulterados no scratchpad são recusados:
  - um id trocado: "nova" e "faltou";
  - o motivo de um `strftime` trocado: "motivo diferente";
  - o bloco do FAIL removido: "faltou".
- A etapa `--etapas execucao-hc`, rodada sozinha de ponta a ponta numa pasta do scratchpad, deu saída 0 e gravou `suite_hc.falhas` com 29 entradas e `falhas_conhecidas: true`. O Healthchecks ficou inalterado.

A tentativa 1 do gabarito inteiro parou nessa etapa, porque o script ainda exigia saída 0. Ela ficou guardada em `librarian-gabaritos\passo-00\tentativa-1-*`.

### Comandos rodados

```
# critério de pronto: comparação refeita sobre as saídas guardadas
node tools/precisao/gabarito/gabarito.js --saida <scratchpad>/j5 --de C:/Users/beatl/librarian-gabaritos/saida --etapas medir,tabelas

# gabarito inteiro, pasta nova (rodada 2; 16:44 a 17:04 UTC, cerca de 20 min, 19 deles no librarian.js)
node tools/precisao/gabarito/gabarito.js --saida C:/Users/beatl/librarian-gabaritos/passo-00/saida \
  --trabalho C:/Users/beatl/librarian-gabaritos/passo-00/trabalho --venv C:/Users/beatl/librarian-gabaritos/venv-hc \
  --fontes 3aeb2fa77adc9ec44716bc113822faa14395b71cb7f7217deb46b4e2b87c4726
```

A rodada 2 foi feita **antes** do ajuste (a), quando a etapa só exigia o JSONL. Pelo `check`, o log dela tem exatamente as falhas conhecidas, e o ajuste a teria aceitado.

### Versões gravadas (`passo-00\saida\versoes.json`, verificado)

| Ferramenta | Versão |
|---|---|
| Node | v24.19.0 |
| cargo / rustc | 1.98.1 (`797e8a9bc 2026-08-05`) / 1.98.1 (`48a229cea 2026-09-01`) |
| rust-analyzer | 1.98.1 (`48a229ce 2026-09-01`) |
| CPython (venv-hc, uv 0.13.6) | 3.14.10 |
| mypy | 2.4.1 (compiled: yes) |
| Django / django-stubs / django-stubs-ext | 6.1.3 / 6.1.2 / 6.1.2 |
| `pip-freeze.txt` | 55 pacotes, `bfe0c9626f58…`, **igual ao do 2.4e** (MAP-Q13) |
| Librarian compilado | fontes `3aeb2fa7…` (250 arquivos), recompilado na hora |

### Resultado: a régua repete o 2.4e

| Saída | Contra o 2.4e (`librarian-gabaritos\saida`), verificado |
|---|---|
| `medicao.json` sobre as **saídas guardadas** | `bbfd436be53c…` nos dois: **idêntico byte a byte** (critério de pronto). `tabelas.md` `3b08acf134d1…`, idêntico ao `docs/reports/fase-2/dados/2.4e/tabelas.md` |
| `librarian-hc.json`, `librarian-rt.json` | iguais em todos os campos, exceto `run_novo` e `segundos`. `graph_sha256` igual |
| `tipos-hc.jsonl` | **idêntico byte a byte** (`403b8fd19cd1…`) |
| `execucao-hc.jsonl` | os mesmos 19.725 pares distintos (tipo, chamador, posição, alvo) e os mesmos 16.456 locais. Muda só o número de linhas repetidas com outro `fio` (22.168 → 22.217 linhas) |
| `execucao-rt.jsonl` | os mesmos 2.320 pares (chamador, chamado, binário); muda só o `fio` de 139 linhas. Testes: 212 passam; 474 funções com sonda, 1 `const fn` sem sonda (`src/count.rs:27`), como o 2.4e (MAP-Q14) |
| `renderer.scip` | ver item 3: mesmas ocorrências |
| `medicao.json` da rodada nova | 3 diferenças: `projetos.hc.so_do_gabarito.execucao` total 982 → 980 e projeto 71 → 69; e a ordem dos alvos de execução num exemplo da família FM-5 (`src/object.rs:31`). *Leitura minha, a partir de `medir.js:180-198`:* o `medir.js` conta "só do gabarito" por linha do JSONL, e não por par distinto, e a ordem das linhas depende dos testes em paralelo. Como os pares distintos são os mesmos, a diferença seria de contagem e de ordem, não de régua. **A conferir na Parada 2** (seção 4, item b) |

**Originais no fim** (verificado):
- `.studio`: `61cd25c10688…`, `612cdbf65e15…` (`librarian-resumo.json`, `studio_original_inalterado: true`; e o `hashProject` rodado de novo);
- Healthchecks `6c05a7ad`, `status --porcelain --ignored` vazio;
- ray tracer `e38254b`, só `ai/consultas/` e `target/` ignorados, como antes;
- `venv-hc`: igual ao manifesto do backup (`cmp`);
- `librarian-gabaritos\saida`: 34 arquivos, lista `3edfe3d2304a…` antes e depois.

## 3. Os indexadores SCIP (item 3)

### Python: `scip-python` não roda no Windows → reserva

- Instalei `@sourcegraph/scip-python@0.6.8` (a mais recente no npm, de 22/10/2026) em `C:\Users\beatl\librarian-ferramentas\scip-python` (`package-lock.json` `a34d5b46ba35…`).
- Ele quebra ao carregar: `dist/scip-python/src/virtualenv/PythonEnvironment.ts:4` faz `new RegExp(path.sep, 'g')`. Com `\`, isso é a regex inválida `/\/g` (verificado, `scip-python --version`).
- Só há a distribuição interna do Docker Desktop no WSL (`wsl -l -v`).
- **A régua do Python fica a de hoje (mypy + execução), agora com versões gravadas e um comando só.** A condição de RD-30 não foi testada no Python.
- A pasta do `scip-python` foi **apagada** por decisão do usuário (30/11/2026). `C:\Users\beatl\librarian-ferramentas` não existe mais.
- **Tentativa futura, se o usuário quiser, antes do passo 3:** o `scip-python` numa imagem Docker (Linux), sobre uma cópia do Healthchecks. Exige baixar a imagem e instalar as dependências do Healthchecks dentro do contêiner, porque o `venv-hc` é Windows. É instalação, então só com autorização.

### Rust: o índice do rust-analyzer passa na condição

| Pergunta | Resposta (verificado: `docs/reports/passo-00/dados/scip-rt.js`, saída em `scip-rt.json`) |
|---|---|
| O índice dá o que envolve cada ocorrência? | **Sim.** Todas as 2.911 definições têm `enclosing_range` (campo 7 da `Occurrence`, lido em `scip-rt.js:42`), as 500 de função inclusive. 2.116 de 2.985 `SymbolInformation` têm `enclosing_symbol` |
| O dono que sai do índice é o do Librarian? | Das 2.545 chamadas que o Librarian mede no ray tracer: **2.512 com o mesmo dono** (a função mais interna cujo `enclosing_range` contém a chamada, com o mesmo nome e a definição dentro da declaração do dono; `scip-rt.js:98-113`). **33 sem função envolvente**, todas num só teste, `tests_count::each_counted_line_reports_how_many_times_it_ran_and_for_how_long`, dentro de `#[cfg(all(test, feature = "librarian-count"))]` (`renderer/src/count.rs:116`). A feature vem desligada, e o rust-analyzer não indexa esse código. **Nenhum dono diferente** |
| O índice novo × o `renderer.scip` do 2.4e (o gabarito atual) | **As mesmas 21.230 ocorrências** (caminho, intervalo, símbolo, papéis): 0 só de um lado, os mesmos 45 documentos. Os arquivos diferem só no metadado `project_root`. Os bytes depois do metadado são idênticos (`dc21d78b3b36…` nos dois), e a ferramenta gravada é a mesma, `rust-analyzer 1.98.1 (48a229ce 2026-09-01)` |
| Unidade de coluna | `position_encoding` 1 (bytes UTF-8) nos 45 documentos (`node tools/precisao/gabarito/scip.js <índice>`). É também a resposta da RD-50 para o Rust (a Parada 2 a registra) |

**Achado sobre o 2.4e (verificado, pelo metadado):** o `renderer.scip` do 2.4e foi gerado sobre o **ray tracer original** (`project_root` `file://C:\Users\beatl\Documents\Projetos\renderer`), e não sobre uma cópia. O README da pasta diz o mesmo ("no ray tracer", `tools/precisao/gabarito/README.md:25`). O de agora foi gerado numa cópia. Da mesma forma, os tracebacks do log de execução do 2.4e mostram a suíte rodando na pasta original do Healthchecks (`c:\users\beatl\documents\projetos\pilotos\healthchecks\…`), como o MAP-O39 previa.

### Divergências entre o SCIP e o gabarito atual (RD-21)

**Nenhuma.** No Rust, o índice novo é o mesmo do gabarito atual. No Python, o SCIP não rodou. *Leitura minha:* no Rust, a comparação é de índice contra índice da mesma ferramenta. O teste independente é o da condição: o dono no índice contra o dono do Librarian, com 0 diferentes.

## 4. Decisões do usuário (30/11/2026) e o que fica para a Parada 2

1. **Decisão do SCIP (critério de pronto):**
   - **Rust:** o índice SCIP do rust-analyzer 1.98.1 é a **régua oficial**, com o limite registrado de que o código fora de `cfg` ativo não é indexado (33 chamadas hoje, `renderer/src/count.rs:116`);
   - **Python:** fica na **reserva** (mypy 2.4.1 + execução), pelo motivo da seção 3. O Docker fica como tentativa futura, antes do passo 3, se o usuário quiser.
2. **Pasta do `scip-python`:** apagada.
3. **Linha 3 das specs:** sem a repetição. Fica "Parada 3 (ou 4) da sessão de documentação, validada pelo usuário em 30/11/2026." nas nove (`spec-00` a `spec-04`, Parada 3; `spec-05` a `spec-08`, Parada 4; conferido arquivo por arquivo).
4. **Ajuste (a):** feito (seção 2). O pedido falava em "28 erros de `socket.AF_UNIX`", a partir do erro deste relatório. O que o código aceita é o conjunto real: 26 `AF_UNIX`, 2 `strftime` e 1 DST. **A validar.**
5. **Ajuste (b), para a Parada 2:**
   - conferir **por pares distintos** que as duas rodadas de execução do Healthchecks dão o mesmo resultado. A explicação de 982 → 980 e 71 → 69 é leitura minha até lá;
   - acrescentar ao `medicao.json` a contagem por pares distintos ao lado da de hoje, **sem mudar a contagem antiga**, de modo que o `medicao.json` sobre as saídas guardadas continue a ter as mesmas contagens antigas.

## 5. O que validar

| Arquivo | O que deve aparecer |
|---|---|
| `tools/precisao/gabarito/gabarito.js:1-16` | o cabeçalho com o uso e as etapas |
| `tools/precisao/gabarito/gabarito.js:23`, `:91-96` | os commits fixos e a recusa se o projeto estiver em outro commit ou com mudança |
| `tools/precisao/gabarito/gabarito.js:126-142` | a saída 1 da suíte aceita só com as falhas conhecidas; a lista em `versoes.json` |
| `tools/precisao/gabarito/falhas_hc.js:1-33` | as 29 falhas, por id, e o motivo de cada grupo |
| `tools/precisao/gabarito/gabarito.js:146-165` | `rs-sonda` e cargo com `CARGO_TARGET_DIR` no trabalho; os 4 drivers; o índice numa cópia |
| `docs/reports/passo-00/dados/scip-rt.js:42`, `:98-113` | a leitura do `enclosing_range` e o casamento do dono |
| `docs/reports/passo-00/dados/scip-rt.json` | `condicao.por_resultado`: `mesmo_dono` 2512, `sem_funcao_envolvente` 33; `diff`: 0 e 0 |
| `docs/reports/passo-00/dados/manifesto.js` | o manifesto do backup |
| `docs/plano/spec-00` a `spec-08`, linha 3 | "validada pelo usuário em 30/11/2026." |
| `C:\Users\beatl\librarian-backups\2026-11-30\LEIAME.txt` | os hashes da seção 1 |
| `C:\Users\beatl\librarian-gabaritos\passo-00\saida\versoes.json`, `hashes.txt` | as versões e os hashes da seção 2 |

**Arquivos do repositório nesta parada:**
- **novos:** `tools/precisao/gabarito/gabarito.js`, `tools/precisao/gabarito/falhas_hc.js`, `docs/reports/passo-00/parada-1.md`, `docs/reports/passo-00/dados/scip-rt.js`, `scip-rt.json` e `manifesto.js`;
- **mudados:** a linha 3 de `docs/plano/spec-00` a `spec-08`.

**Fora do Git:** `C:\Users\beatl\librarian-backups\2026-11-30\` e `C:\Users\beatl\librarian-gabaritos\passo-00\` (rodada 2 e tentativa 1).

**Commit proposto** (depois do seu "validado"): `passo 0: backup, gabarito com um comando e indice SCIP do Rust (parada 1)`.
