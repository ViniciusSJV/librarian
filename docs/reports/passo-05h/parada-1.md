# Passo 5h, Parada 1: a limpeza do código sem uso do studio

**Data:** 22/12/2026. **Estado:** fechada: validada pelo usuário, commit `3df119d`, no remoto, com o CI verde e 0 avisos (seção 13).

**Escopo:** só a P1 da [spec-05h](../../plano/spec-05h-type-checking-overload.md) ("O que muda", item 0; RD-280, RD-286, RD-287, RD-290). A regra do `TYPE_CHECKING` e das `@overload` é da P2 e não começou. Nada foi instalado.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05h\p1\` (com `LEIAME.txt` e `hashes.txt`).

## 1. Resumo

- **Os avisos:** de 79 lugares para **0**, no `cargo test` e no build de release, em todos os alvos, com 0 `unfulfilled_lint_expectations` [verificado].
- **Os testes:** saída 0, **613 passam, 0 falham, 1 ignorado**, os mesmos do fim do 5g, nome a nome [verificado].
- **O portão:** saída 0, **APROVADO**, nenhuma chamada mudou de categoria, **0 `link_falso`** nos três projetos. As 421 respostas da amostra são iguais às da linha de base [verificado].
- **As fontes:** `5b7ce18d…` → **`62e9ad29…`**, 250 arquivos nos dois [verificado].
- **A `.studio` original e a linha de base:** os quatro hashes e o `4726e3e3…` iguais aos do começo [verificado].
- **Nenhum outro item ficou sem uso** depois das mudanças, e nenhum import precisou de `#[cfg(test)]` além da reexportação já prevista [verificado].

### O que mudou em cada crate (RD-91) [verificado]

| Crate | O que mudou |
|---|---|
| `librarian-studio` | 6 arquivos de `src/`, 10 linhas a mais e 5 a menos: `execution.rs`, `questions.rs`, `ladder.rs`, `instrument.rs`, `gap_cycle.rs`, `store.rs` |
| `librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-ingest`, `librarian-llm-engine` e o resto do workspace | nada |

Fora de `crates/`, só este relatório.

## 2. O ponto de partida [verificado]

| O quê | Esperado | Achado |
|---|---|---|
| HEAD e árvore | `1cd9afb`, limpa | `1cd9afbbd6535a19ce11b73744fce83ad5c3b66f`, limpa |
| Fontes (`sourceHash`) | `5b7ce18d…`, 250 | `5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190`, 250 |
| `tools/precisao/linha-de-base.json` | `4726e3e3…` | `4726e3e35cf1ec904e4fefd71ad8ee1923ce224c09a693bce2885a3989aa5074` |
| Os quatro hashes da `.studio` | seção 8 | iguais |
| Os avisos | 79 no binário, 3 no alvo de teste | 79 e 3, lugar por lugar os do inventário (`documentacao-5h\avisos\lista-test.json`) |

## 3. As marcas nos guardados (RD-287, RD-290) [verificado]

Todas ficam em `crates/librarian-studio/src/`. "RD-23, RD-81" está em todas.

| Lugar | O texto do `reason` | Avisos que cala |
|---|---|---:|
| `execution.rs:11` | `kept compiled without a route until the agents phase (RD-23, RD-81): the Ruler (ES6; spec-01, line 34) and Measure all (ES3; spec-01, line 26).` + o final comum | 36 |
| `questions.rs:5` | `kept compiled without a route until the agents phase (RD-23, RD-81): the performance question (ES3; spec-01, line 27).` + o final comum | 20 |
| `ladder.rs:15` | `kept compiled without a route until the agents phase (RD-23, RD-81): the ladder (ES6; spec-01, line 31) and the change gate (ES6; spec-01, line 33).` + o final comum | 11 |
| `instrument.rs:6` | `kept compiled without a route until the agents phase (RD-23, RD-81): Measure all (ES3; spec-01, line 26).` + o final comum | 5 |
| `ladder.rs:242` (o `step`, no item, sem condição) | `kept without a caller until the agents phase (RD-23, RD-81): a step of the ladder's loop (ES6; spec-01, line 31); no test calls it either` | 1 no binário, 1 no alvo de teste |
| **Total no binário** | | **73** |

- **O final comum** das quatro marcas de módulo diz o limite delas: `Module-wide: it warns only when no unused item is left here for it to silence, never item by item`.
- **O `ladder.rs` tinha 12 avisos:** 11 ficam com a marca do módulo e 1 com a do `step`.
- **Já havia marcas antigas:** 17 `#[allow(dead_code)]` em `instrument.rs` e 1 em `execution.rs`, por item. Não entravam nos 79 e não mudaram. Um item com `allow` próprio não conta para a marca do módulo [leitura].

## 4. As sobras (RD-286) [verificado]

"Antes" é a linha no `1cd9afb`; "depois", a de hoje. Os arquivos são de `crates/librarian-studio/src/`.

| Item | Antes | Depois | O que foi feito | Quem usa hoje | Deixou de ser usado em |
|---|---|---|---|---|---|
| `MAX_PATH_QUESTIONS` | `store.rs:171` | `store.rs:172` | `#[cfg(test)]` | só o `ask_path` | `4386792`, junto com o `ask_path` |
| `ask_path` | `store.rs:497` | `store.rs:495` | `#[cfg(test)]` | 7 chamadas em 5 testes: `store.rs:2525`, `:2540`, `:2541`, `:4766`, `:6161`, `:6485`, `:7002` | `4386792`: saiu a rota `/api/path-questions` do `main.rs` |
| `Verified::criteria_sha256`, o campo | `store.rs:219` | não existe | saiu | ninguém | `4386792`, junto com o método |
| `Verified::criteria_sha256`, o método | `store.rs:234` | não existe | saiu | ninguém | `4386792`: saiu o envio ao modelo (`llm.rs:47` do commit anterior) |
| A linha que preenche o campo | `store.rs:1161` | `store.rs:1159` | `Ok(Verified { query, context, link })` | — | — |
| `gap_names` e `resolve_gap_names` (a reexportação) | `gap_cycle.rs:7` | `gap_cycle.rs:8` | `#[cfg(test)]` | só os testes: `store.rs:4145`, `:6227`, `:6263`, `:6264` | `4386792`: saiu o laço da Escada do `main.rs`; renomeados no `b91f4a2` |
| `gap_room` | `gap_cycle.rs:11` | `gap_cycle.rs:13` | `#[cfg(test)]` | só os testes: `store.rs:6227`, `:6264` e o teste do próprio `gap_cycle.rs` | `4386792`, o mesmo laço (era `lacuna_room`); renomeado no `b91f4a2` |

- **O valor dos critérios continua conferido e gravado** por variáveis locais: `store.rs:1108-1109` e `:1151` (antes `:1110-1111` e `:1153`), sem mudança.
- **O `send_outcome`** (`gap_cycle.rs:19`) continua em uso no binário (`store.rs`, na leitura dos envios), e o ciclo do `librarian-evidence` não mudou (RD-42).

**Como conferi o commit.** `git log -S"<nome>" -- crates/librarian-studio/src`, e depois o `main.rs` e o `llm.rs` do `4386792^`, onde as chamadas ainda aparecem. O `git log -S` só mostra commits em que a contagem do texto muda: uma linha movida, com a mesma contagem, não aparece.

**De onde vem o "sem uso".** Do compilador (`dead_code` e `unused_imports` do binário). O "quem usa hoje" vem de `grep` em `crates/`, que não pega um nome montado por macro nem uso fora do repositório.

**Duas diferenças do inventário, sem efeito na mudança:**
- ele cita 4 lugares de teste do `ask_path`; são 5 testes, contando `store.rs:6485` e `:7002` (`:6487` e `:7004` no `1cd9afb`);
- ele diz que o `criteria_sha256()` era chamado no `main.rs`; era no `llm.rs:47`.

## 5. Os avisos, antes e depois [verificado]

`rustc 1.98.1 (48a229cea 2026-09-01)`, `cargo 1.98.1`. Contagem pelo mesmo `documentacao-5h\scripts\avisos.js` do inventário.

| Arquivo | Antes, `cargo test --no-run` | Antes, release | Depois, `cargo test --no-run` | Depois, release |
|---|---:|---:|---:|---:|
| `execution.rs` | 36 | 36 | 0 | 0 |
| `questions.rs` | 20 | 20 | 0 | 0 |
| `ladder.rs` | 12 | 12 | 0 | 0 |
| `instrument.rs` | 5 | 5 | 0 | 0 |
| `store.rs` | 4 | 4 | 0 | 0 |
| `gap_cycle.rs` | 2 | 2 | 0 | 0 |
| **Lugares** | **79** | **79** | **0** | **0** |
| Repetidos no alvo de teste do binário | 3 | não compila testes | 0 | — |
| `unfulfilled_lint_expectations` | 0 | 0 | 0 | 0 |

- **Os comandos:** `cargo test --workspace --locked --offline --no-run --message-format=json` e `cargo build --release --workspace --locked --offline --message-format=json`, os quatro com saída 0. No "depois", os dois rodaram ao mesmo tempo, cada um na sua pasta de `target/`.
- **Uma segunda contagem,** sem descartar nada (`avisos-bruto.js`): 82 mensagens antes no `cargo test` (79 + 3) e 79 no release; depois, nenhuma mensagem do compilador, de nível nenhum.
- **Os JSON:** `avisos\antes-test.json`, `antes-release.json`, `depois-test.json`, `depois-release.json`, e a lista de cada um em `*-lista.json`.

## 6. Os testes [verificado]

`cargo test --workspace --locked --offline`, das 19:44:15 às 19:44:52: saída 0, **613 passam, 0 falham, 1 ignorado** (`cargo-test.log`). As 614 linhas de teste são iguais às do log final do 5g, em nome e resultado. Nenhum teste entrou, saiu ou mudou.

O log ainda tem **duas linhas `warning:`, que são do Git e não do compilador:** `in the working copy of 'Cargo.toml', LF will be replaced by CRLF` e a mesma para `src/lib.rs`. Saem durante os testes do studio, de repositórios Git que eles criam, e já estavam no log do 5g.

## 7. O portão de precisão

O comando, sem `--previsao` e sem `--gravar-base` [verificado]:

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
  --fontes 62e9ad291097de06e4d14324c820719489c5e874296ed6692c341c8d36f9cc96 \
  --saida "C:/Users/beatl/librarian-gabaritos/passo-05h/p1/portao"
```

Das 19:45:05 às 19:57:31 (**746 s**): saída 0, **APROVADO** contra a `4726e3e3…`. "Chamadas da amostra que mudaram de categoria: Nenhuma."

| Projeto | Run novo | Amostra | Respostas iguais à linha de base | `link_falso` | Por categoria |
|---|---|---:|---:|---:|---|
| Healthchecks | `20261222-224508` | 171 | 171 | 0 | `correta` 87, `sem_candidato` 33, `fora_certa` 19, `ambigua` 17, `candidatos_falsos` 15 |
| Ray tracer | `20261222-224851` | 70 | 70 | 0 | `correta` 52, `sem_candidato` 10, `fora_certa` 5, `ambigua` 1, `candidatos_falsos` 1, `lacuna_acima_do_limite_projeto` 1 |
| Polar (`polar-d2`) | `20261222-224901` | 180 | 180 | 0 | `correta` 64, `fora_certa` 43, `sem_candidato` 29, `candidatos_falsos` 17, `lacuna_acima_do_limite_fora` 14, `ambigua` 13 |

- **A comparação da resposta de cada chamada** (`compara-respostas.js`, saída em `compara-respostas.json`): o resultado inteiro contra a linha de base, campo a campo. As únicas diferenças são os 3 ids dos runs, mais o `binario` e a data, que a linha de base não guarda. Isso cobre também a população, os usos, os fatos e os níveis.
- **As 21 marcas de artefato do Polar:** todas "igual à marca". As três edições guardadas passam no `verify-graph`; a do Polar, com os 7 diagnósticos conhecidos.
- **A raiz de cada run** é um clone com o `.git` do próprio projeto (RD-243, item 4), conferido com `git rev-parse --show-toplevel` e `git ls-files`; o portão também confere o commit dela.
- O build de release feito pelo portão usou as mesmas fontes, `62e9ad29…`.

## 8. Os hashes

Iguais no começo e no fim [verificado]; os três primeiros pelo `hashProject` do portão, o `facts.jsonl` também à mão, com `sha256sum`.

| O quê | sha256, antes e depois |
|---|---|
| Healthchecks (933 arquivos) | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` |
| Ray tracer (43) | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` |
| `polar-d2` (266) | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` |
| `facts.jsonl` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |
| `tools/precisao/linha-de-base.json` | `4726e3e35cf1ec904e4fefd71ad8ee1923ce224c09a693bce2885a3989aa5074` |

**As fontes** (`sourceHash`) mudaram, como esperado: de `5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190` para `62e9ad291097de06e4d14324c820719489c5e874296ed6692c341c8d36f9cc96`, 250 arquivos nos dois.

## 9. O que o CI ainda pode mostrar de diferente [leitura]

- **A versão:** aqui é o rustc 1.98.1; no run 129 era o 1.100.1. O CI usa o `stable` do dia (`.github/workflows/ci.yml`), que pode ser mais novo e ter um lint novo.
- **Um aviso novo de código sem uso** dentro dos quatro módulos não apareceria: a marca do módulo o cala. Fora deles, apareceria.
- **As marcas** só dariam `unfulfilled_lint_expectations` se o módulo inteiro passasse a não ter item sem uso, ou se o `step` passasse a ser usado. No run 129, os 79 lugares do Ubuntu eram os mesmos daqui.
- **As duas linhas do Git** da seção 6 podem aparecer no job do Windows, conforme o `core.autocrlf` do runner. Não são do compilador e não contam contra o critério da RD-290.
- **O CI não faz o build de release:** esse lado fica conferido só aqui.

## 10. Para o fechamento (P3), só registrado

- `docs/plano/00-estado.md:57` cita `execution.rs:444`; com a marca no topo, a linha passou a `:445`. O `docs/plano/PLANO.md:87` cita `execution.rs:444` e `:602-606`, que também andaram uma linha.
- A spec-05h cita linhas de antes desta parada (por exemplo `store.rs:497` e `ladder.rs:241`); as de hoje estão nas seções 3 e 4.
- O comentário do topo do `ladder.rs` (`:14`) ainda diz que o ciclo foi para o `lacuna`; desde o `b91f4a2` o módulo é o `gap_cycle`. Está fora da lista da P1, e não mexi.
- O `CLAUDE.md` traz as fontes `5b7ce18d…`; depois do commit desta parada, são `62e9ad29…`.
- As 18 marcas `#[allow(dead_code)]` antigas (17 no `instrument.rs`, 1 no `execution.rs`) ficaram fora do inventário da RD-280. Listar na P3, com `ARQUIVO:linha` e o que cada uma cala.
- O `CLAUDE.md`, na linha do portão, diz 26 artefatos do Polar; são 21 desde o 5g.

## 11. O que você valida

**No editor:**

| Onde | O que deve aparecer | O que significa se bater |
|---|---|---|
| `crates/librarian-studio/src/execution.rs:11`, `questions.rs:5`, `ladder.rs:15`, `instrument.rs:6` | uma linha `#![cfg_attr(not(test), expect(dead_code, reason = "…"))]` com a RD-23, a RD-81 e a linha da spec-01 | os guardados ficaram, com o motivo escrito (RD-287) |
| `docs/plano/spec-01-remocao.md:26`, `:27`, `:31`, `:33`, `:34` | Medir tudo, pergunta de desempenho, Escada, portão de mudanças, Régua | os `reason` citam as linhas certas |
| `crates/librarian-studio/src/ladder.rs:242` | `#[expect(dead_code, …)]` logo acima do `step`, sem `cfg_attr` | a marca vale também nos testes (RD-290) |
| `crates/librarian-studio/src/store.rs:171` e `:494`, `gap_cycle.rs:7` e `:12` | `#[cfg(test)]` | as sobras saíram do binário e ficaram para os testes |
| `crates/librarian-studio/src/store.rs:217-222` e `:1159` | o `Verified` só com `query`, `context` e `link` | o `criteria_sha256` saiu |
| `crates/librarian-studio/src/store.rs:1108-1113` e `:1151` | a conferência e a gravação do `criteria_sha256` | a proteção dos critérios continua |

**O que a sessão conferiu e você não precisa refazer:** os avisos, os testes, o portão, a comparação das respostas e os hashes (seções 5 a 8).

## 12. A proposta de commit

Arquivos:
- `crates/librarian-studio/src/execution.rs`
- `crates/librarian-studio/src/gap_cycle.rs`
- `crates/librarian-studio/src/instrument.rs`
- `crates/librarian-studio/src/ladder.rs`
- `crates/librarian-studio/src/questions.rs`
- `crates/librarian-studio/src/store.rs`
- `docs/reports/passo-05h/parada-1.md`

Mensagem:

```
studio: passo 5h, P1, a limpeza do codigo sem uso (RD-280)

Os quatro modulos guardados (execution, questions, ladder, instrument)
ganham a marca expect(dead_code) fora dos testes, e o step da Escada
ganha a sua no proprio item (RD-287, RD-290). As sobras saem do binario:
ask_path, MAX_PATH_QUESTIONS, gap_room e a reexportacao de gap_names e
resolve_gap_names ficam so nos testes; o criteria_sha256 do Verified sai
(RD-286).

Conferido: 0 avisos no cargo test e no build de release (eram 79);
cargo test --workspace --locked saida 0 (613 passam, 1 ignorado); portao
APROVADO, sem nenhuma resposta diferente da linha de base, com as fontes
62e9ad29; .studio original inalterada.
```

O commit espera o seu "validado"; o push, o seu pedido. Depois do push, a P1 só fecha com o CI verde em Ubuntu e em Windows e com as linhas `warning:` dos dois jobs conferidas.

## 13. O commit, o push e o CI (22/12/2026) [verificado]

- **O commit:** `3df119d`, "studio: passo 5h, P1, a limpeza do codigo sem uso (RD-280)", às 20:23:30 (-03:00).
- **O push:** às 20:29:23 (-03:00), a pedido do usuário.
- **O CI** (RD-120), pela API pública: o run **131**, id **`51198004364`**, do commit `3df119d`, `completed`/`success`:

  | Job | Estado | Início (UTC) | Fim (UTC) |
  |---|---|---|---|
  | `test (ubuntu-latest)`, id `158133628574` | `completed`/`success` | 2026-12-22 23:29:32 | 23:30:41 |
  | `test (windows-latest)`, id `158133628042` | `completed`/`success` | 2026-12-22 23:29:29 | 23:34:12 |

- **Os avisos nos logs dos dois jobs:** 0, conferidos pelo usuário (os logs pedem login).
