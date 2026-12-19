# Passo 5f2, Parada 2: o leitor de Python

**Spec:** [spec-05f2-leitor-python.md](../../plano/spec-05f2-leitor-python.md), itens 2 a 5, e a parada P2.

# Parada 2a: a documentação e a lista das crates

**Estado:** validada pelo usuário em 18/12/2026, com dois ajustes de texto (o título da RD-243 e a linha `:201` do `00-estado.md`), que estão no diff do apêndice. Na Parada 2a nenhuma crate foi baixada. Não rodei `cargo build`, `fetch`, `update`, `test` nem `check`. `crates/`, `tools/`, as fixtures, a linha de base e a `.studio` não mudaram.

## 1. O que esta parada fez

### 1.1. A P1 fechada no `00-estado.md`

**Conferido antes de escrever** [verificado, 18/12/2026]:
- **O CI:** o run 121 (id `49983187617`) é do commit `2c1ba95eb13f…`. Os dois jobs, `test (ubuntu-latest)` e `test (windows-latest)`, estão `completed`/`success`. Consultei pela API pública do GitHub com `curl`.
- **A linha de base:** o SHA-256 de `tools/precisao/linha-de-base.json` é `9db1036aadbfa15a9cb9e5fc02101d00b32bf21fe42a56b204ab6bb6e7b78f51`, o mesmo de `parada-1.md`, seção 11.1.

**O que mudou em `docs/plano/00-estado.md`:**
- `:3`: a data passa a 18/12/2026, com a P1 fechada.
- `:8`: decisões 243 (RD-1 a RD-243).
- `:175-178`: um item novo, "Passo 5f2: P1 fechada em 17/12/2026". Traz o commit `2c1ba95`, o run 121 (id `49983187617`), a linha de base `9db1036a…`, as duas rodadas (892 s e 921 s), os quatro hashes e o `testa-categorias.js`.
- `:182`: o item 1 do "Próximo trabalho" passa a ser a P2, o leitor. Traz a condição da RD-243, item 4: a raiz de cada run num clone com o `.git` do projeto.
- `:201`, "Para acompanhar": a lacuna acima do limite no portão passa de "o passo 5f2 resolve" para "A regra resolvida na P1 do 5f2 (`2c1ba95`)", com as 3 `SQLAlchemyMiddleware.get()` do Polar inteiro, fora do portão, medidas na P3 (ajuste do usuário na validação).

### 1.2. O `CLAUDE.md`

**Ele cita o portão, as categorias e a linha de base, e estava desatualizado. Corrigi.**
- `:48`, a linha do portão: dizia que a última rodada foi "contra a linha de base regravada no 5f", e não tinha as categorias novas. Entrou, antes do registro do 5f:
  - as duas categorias e a condição do `.git` (RD-241 e RD-243, item 4);
  - a rodada da P1: 892 s com `--previsao`, só a RT-25; depois, a linha de base `9db1036a…` e 921 s sem previsão, sem nenhuma mudança de categoria.
- `:3`: "RD-1 a RD-242" passa a "RD-1 a RD-243". Não estava no pedido, mas sem esta troca a linha ficaria falsa.
- **`:44` não muda:** as fontes continuam `184761be…` (245 arquivos), porque a P1 não tocou em `crates/`.
- **`:50` não muda:** a linha dos testes não cita o portão, e a P1 não rodou o `cargo test` localmente (só o CI o rodou).

### 1.3. A RD-243 no `decisoes.md`

- **O texto do usuário entrou sem mudança de palavras,** em `docs/plano/decisoes.md:2858-2869`, depois da RD-242.
- **Fiz três ajustes de forma,** para seguir as RDs vizinhas:
  - o título em negrito, numa linha própria;
  - os nomes de arquivo, de função e a forma `Nome (caminho:linha)` entre crases;
  - a linha "Onde entra no repositório", que o texto não trazia. A linha "Estado" (`:3`) diz que toda RD é transcrita com ela. **O conteúdo dessa linha é meu:** confira.
- O título (`:1`) e a linha do estado (`:3`) passam a RD-243. Nenhuma RD antiga mudou.

### 1.4. A lista das crates

**Método** [verificado]:
- Comparei o `Cargo.lock` da cópia da medição (`C:\Users\beatl\librarian-gabaritos\medicao-237\copia\Cargo.lock`, 108 pacotes) com o de hoje (72 pacotes), por nome e versão.
- Os metadados vêm da API do crates.io, só consulta: tamanho, licença, `rust_version`, retirada, checksum e a última versão estável. Fiz 80 pedidos, 1 por segundo, com um User-Agent genérico.
- Quem puxa cada crate veio das listas `dependencies` do `Cargo.lock` da cópia.
- Os scripts e as saídas ficam fora do repositório: `C:\Users\beatl\AppData\Local\Temp\claude\s\011024924142\scratchpad\` (`crates.js`, `crates.json`, `novas.txt`).

**A conta dá 40, como a spec diz** [verificado]:
- **Na cópia e não hoje:** 40 pacotes, todos do crates.io.
- **Hoje e não na cópia:** 4 pacotes, os locais `librarian-evidence`, `librarian-llm-engine`, `librarian-studio` e `maintenance-example`. A cópia tem só 3 crates do workspace.
- **Os pacotes que as duas têm** estão na mesma versão. Então nenhum pacote de hoje muda de versão: 72 + 40 = 112.

**As 40** [verificado no crates.io; "quem puxa" lido do `Cargo.lock` da cópia]:
- O checksum do crates.io é igual ao do `Cargo.lock` da cópia nas 40.
- Nenhuma foi retirada (`yanked`).
- Tamanho em KB (1 KB = 1.000 bytes), o do `.crate`.

| # | Crate | Versão | KB | Licença | Rust mín. | Quem puxa |
|---:|---|---|---:|---|---|---|
| 1 | **`ruff_python_parser`** | 0.0.24 | 582,1 | MIT | 1.98 | **direta** |
| 2 | **`ruff_python_ast`** | 0.0.24 | 148,4 | MIT | 1.98 | **direta**; `ruff_python_parser` |
| 3 | **`ruff_text_size`** | 0.0.24 | 11,6 | MIT | 1.98 | **direta**; as outras `ruff_*` |
| 4 | `ruff_python_trivia` | 0.0.24 | 19,1 | MIT | 1.98 | `ruff_python_ast`, `ruff_python_parser` |
| 5 | `ruff_source_file` | 0.0.24 | 15,5 | MIT | 1.98 | `ruff_python_ast`, `ruff_python_trivia` |
| 6 | `ruff_unicode_names2` | 0.0.24 | 331,3 | (MIT OR Apache-2.0) AND Unicode-DFS-2016 | 1.98 | `ruff_python_parser` |
| 7 | `ruff_unicode_names2_generator` | 0.0.24 | 15,2 | MIT OR Apache-2.0 | 1.98 | `ruff_unicode_names2` (build) |
| 8 | `aho-corasick` | 1.1.5 | 184,3 | Unlicense OR MIT | 1.60.0 | `ruff_python_ast` |
| 9 | `arrayvec` | 0.7.9 | 35,3 | MIT OR Apache-2.0 | 1.51 | `ruff_python_ast` |
| 10 | `bitflags` | 2.13.2 | 51,7 | MIT OR Apache-2.0 | 1.56.0 | `ruff_python_ast`, `ruff_python_parser` |
| 11 | `bstr` | 1.14.0 | 365,4 | MIT OR Apache-2.0 | 1.65 | `ruff_python_parser`, `ruff_python_trivia` |
| 12 | `castaway` | 0.2.4 | 12,5 | MIT | — | `char_str`, `compact_str` |
| 13 | `chacha20` | 0.10.2 | 38,2 | MIT OR Apache-2.0 | 1.85 | `rand` (build) |
| 14 | `char_str` | 0.0.5 | 71,3 | MIT | — | `ruff_python_ast` |
| 15 | `compact_str` | 0.10.0 | 104,3 | MIT | 1.71 | `get-size2`, `ruff_python_ast` |
| 16 | `cpufeatures` | 0.3.2 | 26,3 | MIT OR Apache-2.0 | 1.85 | `chacha20` (build) |
| 17 | `drop_bomb` | 0.1.5 | 6,9 | MIT OR Apache-2.0 | — | `ruff_python_parser` |
| 18 | `equivalent` | 1.0.3 | 7,5 | Apache-2.0 OR MIT | 1.6 | `indexmap` |
| 19 | `fastrand` | 2.5.0 | 20,8 | Apache-2.0 OR MIT | 1.63 | `phf_generator` (build) |
| 20 | `get-size-derive2` | 0.12.1 | 13,8 | MIT | 1.85 | `get-size2` |
| 21 | `get-size2` | 0.12.1 | 33,7 | MIT | 1.85 | `char_str` e as `ruff_*` |
| 22 | `hashbrown` | 0.17.2 | 156,3 | MIT OR Apache-2.0 | 1.85.0 | `get-size2`, `indexmap`, `ruff_python_parser` |
| 23 | `indexmap` | 2.15.0 | 105,6 | Apache-2.0 OR MIT | 1.85 | `ordermap` |
| 24 | `itertools` | 0.15.0 | 164,1 | MIT OR Apache-2.0 | 1.63.0 | `ruff_python_trivia` |
| 25 | `ordermap` | 1.3.0 | 72,9 | Apache-2.0 OR MIT | 1.85 | `get-size2` |
| 26 | `phf` | 0.14.0 | 27,4 | MIT | 1.85 | `ruff_unicode_names2` |
| 27 | `phf_codegen` | 0.14.0 | 17,4 | MIT | 1.85 | `ruff_unicode_names2_generator` (build) |
| 28 | `phf_generator` | 0.14.0 | 20,4 | MIT | 1.85 | `phf_codegen` (build) |
| 29 | `phf_shared` | 0.14.0 | 20,3 | MIT | 1.85 | `phf`, `phf_codegen`, `phf_generator` |
| 30 | `rand` | 0.10.5 | 108,1 | MIT OR Apache-2.0 | 1.85 | `ruff_unicode_names2_generator` (build) |
| 31 | `rand_core` | 0.10.1 | 22,8 | MIT OR Apache-2.0 | 1.85 | `chacha20`, `rand` (build) |
| 32 | `rustc-hash` | 2.1.5 | 16,2 | Apache-2.0 OR MIT | 1.77 | `ruff_python_ast`, `ruff_python_parser`, `ruff_python_trivia` |
| 33 | `rustversion` | 1.0.23 | 21,0 | MIT OR Apache-2.0 | 1.31 | `castaway` |
| 34 | `ryu` | 1.0.23 | 52,8 | Apache-2.0 OR BSL-1.0 | 1.71 | `char_str` |
| 35 | `smallvec` | 1.16.6 | 35,0 | MIT OR Apache-2.0 | — | `get-size2` |
| 36 | `thin-vec` | 0.2.21 | 40,5 | MIT OR Apache-2.0 | 1.85 | `get-size2`, `ruff_python_ast`, `ruff_python_parser` |
| 37 | `thiserror` | 2.0.21 | 29,0 | MIT OR Apache-2.0 | 1.77 | `ruff_python_ast` |
| 38 | `thiserror-impl` | 2.0.21 | 21,6 | MIT OR Apache-2.0 | 1.77 | `thiserror` |
| 39 | `tinyvec` | 1.13.3 | 60,3 | Zlib OR Apache-2.0 OR MIT | — | `unicode-normalization` |
| 40 | `unicode-normalization` | 0.1.26 | 130,1 | (MIT OR Apache-2.0) AND Unicode-3.0 | 1.36 | `ruff_python_parser`, `ruff_python_trivia` |

**Totais:** 3 diretas e 37 transitivas. As 40 somam 3.217 KB (3,22 MB).

**"(build)" quer dizer que a crate só entra na compilação, não no binário** [leitura]:
- São 8: `ruff_unicode_names2_generator`, `phf_codegen`, `phf_generator`, `rand`, `rand_core`, `chacha20`, `cpufeatures` e `fastrand`.
- **Verificado:** o `Cargo.toml` do `.crate` do `ruff_unicode_names2` declara o gerador em `[build-dependencies]`.
- **Leitura:** que as outras 7 só chegam por ele. Tirei isso das listas do `Cargo.lock`, que não separam dependência de build de dependência normal.

**Nove são uma segunda versão de uma crate que já existe hoje:**
- `cpufeatures` 0.3.2 (hoje 0.2.17);
- `itertools` 0.15.0 (hoje 0.11.0);
- `phf`, `phf_codegen`, `phf_generator` e `phf_shared` 0.14.0 (hoje 0.11.3);
- `rand` 0.10.5 (hoje 0.8.8) e `rand_core` 0.10.1 (hoje 0.6.4);
- `rustc-hash` 2.1.5 (hoje 1.1.0).

As versões de hoje continuam. Cada par vai ser compilado duas vezes.

**Scripts de build:** quatro crates têm `build.rs` na raiz do `.crate`: `cpufeatures`, `get-size2`, `ruff_unicode_names2` (gera a tabela de nomes Unicode com o gerador) e `thiserror`. Eles rodam ao compilar, como em qualquer `cargo build`. **O que o método não pega:** um script de build declarado com outro caminho no `Cargo.toml` (campo `build =`). Li a lista dos `.crate` do cache da medição, sem rede.

### 1.5. As licenças fora de MIT/Apache-2.0

**Duas exigem uma licença a mais.** Nelas a licença é um "AND", e não há escolha:

| Crate | Licença | O que pede a mais |
|---|---|---|
| `ruff_unicode_names2` | (MIT OR Apache-2.0) AND Unicode-DFS-2016 | a licença dos dados Unicode (permissiva, pede o aviso) |
| `unicode-normalization` | (MIT OR Apache-2.0) AND Unicode-3.0 | a licença Unicode 3.0 (permissiva, pede o aviso) |

**Três oferecem MIT ou Apache-2.0 como uma das opções:**
- `aho-corasick`: Unlicense OR MIT;
- `ryu`: Apache-2.0 OR BSL-1.0;
- `tinyvec`: Zlib OR Apache-2.0 OR MIT.

**Nenhuma família é nova no projeto** [verificado em `medicao-237\tamanhos.txt`, nas crates marcadas "H", as de hoje]:
- `unicode-ident` já é `(MIT OR Apache-2.0) AND Unicode-3.0`;
- o `unicode_names2` 1.3.0, do leitor de hoje, já é `(MIT OR Apache-2.0) AND Unicode-DFS-2016`;
- o `memchr` já é `Unlicense OR MIT`.

**O que entra de novo:** o `ryu` é a primeira a citar BSL-1.0 (como opção), e o `tinyvec` a primeira a citar Zlib (como opção).

### 1.6. O Rust mínimo

- **O mais alto das 40 é 1.98,** nas 7 crates `ruff_*`. Depois delas vem o 1.85. Cinco não declaram mínimo (`castaway`, `char_str`, `drop_bomb`, `smallvec` e `tinyvec`).
- **Esta máquina tem `rustc 1.98.1`** (48a229cea, 2026-09-01) e `cargo 1.98.1` [verificado]. Atende, sem folga de versão menor.
- **O CI usa o `dtolnay/rust-toolchain@stable`** (`.github/workflows/ci.yml`). Que o `stable` de hoje é o 1.98 ou mais novo é leitura minha, não conferida.

### 1.7. O que já está no cache

| Onde | Das 40 |
|---|---|
| `~/.cargo/registry/cache` (o cache global desta máquina) | **9:** `aho-corasick`, `bitflags`, `equivalent`, `fastrand`, `hashbrown`, `rustversion`, `smallvec`, `thiserror`, `thiserror-impl` |
| `medicao-237\cargo-home\` (o `CARGO_HOME` isolado da medição) | **as 40** |

- **As 31 que faltam no cache global somam 2.690 KB.** Um `cargo build` comum as baixaria do crates.io.
- [verificado: nome e versão de cada `.crate` nos dois caches.]

**Uma decisão para a P2b:**
- **(a) Baixar do crates.io** as 31 que faltam no cache global (2,69 MB), com o primeiro `cargo build`.
- **(b) Copiar os 31 `.crate`** do `cargo-home` da medição para o cache global. O `--locked` confere cada um pelo checksum do `Cargo.lock`, que é o mesmo do crates.io.
- **Recomendo (a).** É o caminho de qualquer clone, e o do CI. A (b) evita a rede, mas mexe à mão no cache global.

### 1.8. O que pode mudar entre a medição e a P2b

O crates.io tem versões mais novas, de 18/12/2026, que não entram:
- **A `ruff_*` 0.0.25 já existe.** Ela não entra, porque as três diretas ficam em `=0.0.24`.
- **O `itertools` 0.16.0 existe,** mas o `ruff_python_trivia` 0.0.24 pede `0.15.0` (verificado no `Cargo.toml` do `.crate`). Numa 0.x, a 0.16 não é compatível com esse pedido.

**Nas outras 38, a versão do `Cargo.lock` da cópia é a última estável.** Por isso, resolver hoje dá as mesmas 40 [leitura]: isso pode mudar se sair um patch até a P2b. **Se a lista resolvida na P2b for outra, eu paro e mostro.**

## 2. Os diffs

O diff completo de `CLAUDE.md`, `docs/plano/00-estado.md` e `docs/plano/decisoes.md` está no apêndice, no fim deste relatório. As linhas longas da tabela de comandos e do `00-estado.md` aparecem inteiras.

## 3. A mensagem do commit (itens 1 e 2)

```
docs: passo 5f2, P1 fechada no estado e a RD-243

- 00-estado.md: a P1 fechada (2c1ba95, run 49983187617, linha de base
  9db1036a), o proximo trabalho passa a ser a P2, o leitor
- decisoes.md: a RD-243, as escolhas da P1 (RD-1 a RD-243)
- CLAUDE.md: o portao com as categorias novas e a rodada da P1
- docs/reports/passo-05f2/parada-2.md: a Parada 2a (a lista das crates)
```

**Sobre o relatório no commit:** a mensagem inclui este relatório, porque a seção 1 é a prova da lista das crates. Se você preferir que ele entre só no commit da P2b, tiro a última linha.

## 4. O que o usuário confere

- `docs/plano/00-estado.md:175-178` e `:182`: a P1 e o próximo trabalho.
- `docs/plano/decisoes.md:2858-2869`: a RD-243, com a linha "Onde entra no repositório", que é minha.
- `CLAUDE.md:48`: o trecho novo, antes de "Passo 5f, fechamento".
- **A lista das 40** (seção 1.4), as licenças (seção 1.5) e a escolha entre (a) e (b) (seção 1.7), **para autorizar a P2b**.

# Parada 2b: o leitor

**Estado:** aguarda a validação do usuário. Nada foi commitado. O portão não rodou nos três projetos (isso é da P3). A numeração segue a da Parada 2a: as seções 1 a 4 são dela.

**Resultado:** `cargo test --workspace --locked` sai com 0: **581 passam, 0 falham, 1 ignorado**. Os scripts das listas, da estimativa e o da P1 saem com 0. A `.studio` original não mudou.

## 5. As crates baixadas

- **A resolução bate com a lista da seção 1.4** [verificado]. O `cargo update --workspace` só consulta o índice. Ele acrescentou 40 pacotes, e os 40 são iguais aos do `Cargo.lock` da cópia da medição em nome, versão e checksum. Nenhum pacote antigo mudou, e o total é 112.
- **O diff do `Cargo.lock`:** 399 linhas entram e 15 saem. As 15 são nomes que ganharam a versão ao lado (`"phf_shared"` passa a `"phf_shared 0.11.3"`), porque agora há duas versões da mesma crate.
- **O download:** o `cargo fetch --locked` baixou do crates.io as 31 que faltavam (opção a). As 40 estão agora no cache global, conferidas por nome e versão.
- **As diretas:** em `=0.0.24`, em `crates/librarian-ingest/Cargo.toml:16-18`.
- **O Rust do CI:** a P2b ainda não tem commit, então não há run dela para conferir.
  - **Até lá, o que se sabe:** o canal `stable` publicado em 27/11/2026 é o `rustc 1.100.1` (`static.rust-lang.org/dist/channel-rust-stable.toml`, consultado em 18/12/2026) [verificado]. O 1.98 é o mínimo das `ruff_*`.
  - **Que o run usa esse canal é leitura:** o CI instala o `dtolnay/rust-toolchain@stable`, e os logs do run pedem login.
  - **No commit da P2b,** confiro o run e, se você colar o log, a linha do `rustc`.

## 6. O que mudou, por arquivo e por crate

**`librarian-ingest`** é a única crate com mudança:

| Arquivo | O que mudou |
|---|---|
| `Cargo.toml:15-18` | As três crates do Ruff, em `=0.0.24` |
| `src/extractors/tradutor.rs` (novo, 313 linhas) | A árvore do Ruff escrita como a de hoje, a partir do da medição (seção 7) |
| `src/extractors/tradutor/tests.rs` (novo) | Os testes do tradutor, com as 30 construções (seção 8) |
| `src/extractors/python.rs:30`, `:33-40` | O sinal `v12` e o `PYTHON_V12`; os outros perfis com `v12: false` |
| `src/extractors/python.rs:771-795` | O `parse` vira um método do `Python`. O leitor vem do perfil, nunca de variável de ambiente: `rustpython-parser` até o v11, `ruff_python_parser` com o tradutor no v12 (`:789`). A construção recusada sai `python_construct_not_supported`, com "construção at line N" (`:791`) |
| `src/extractors/python.rs:57`, `:91`, `:119`, `:188` | Os 4 lugares que chamam o `parse` passam a `self.parse` |
| `src/extractors/mod.rs:8` | O módulo `tradutor` |
| `src/extractors/mod.rs:592-604` | O registro `V12` |
| `src/extractors/mod.rs:609`, `:614`, `:619`, `:629` | `current`, `identities`, `marks_tests` e `for_identity` com o v12 |
| `src/lib.rs:62-71` | O `EXTRACTOR_V12` e o comentário do v11, que deixa de ser o atual |
| `src/identity.rs:184` | O prefixo `t` (e `T`) |
| `src/identity.rs:335` | O teste da função `string_len` |
| `tests/leitor_5f2.rs` (novo) | As recusas, até o `FILE_NOT_READ` do `prepare` (seção 8) |
| `tests/perfis_5f2.rs` (novo) | Os perfis v1 a v11 com os registros de antes (seção 8) |

**O perfil v12** [verificado no código]:
- **O nome:** `librarian-ingest/0.12.0;syn/3.0.5;ruff_python_parser/0.0.24;rustpython-parser/0.4.0;rust-structural-v9;python-structural-v8`. Ele cita os dois leitores (`lib.rs:71`).
- **O Rust é o do v11** (`RUST_V10`, `rust-structural-v9`).
- **O formato da edição é o 3.**
- **O `load` de uma edição antiga** continua com o leitor do perfil dela, sem mudança em `lib.rs:462`, `:517` e `:527-531`. O `for_identity` acha o registro, e o registro traz o extrator.
- **A anotação escrita como texto** continua no leitor antigo: `python_types.rs:87` não mudou.

**O que não mudou:**
- **As outras crates:** `librarian-core`, `librarian-graph-engine`, `librarian-studio`, `librarian-llm-engine` e `librarian-evidence`. O `Cargo.lock` é do workspace.
- **No `librarian-ingest`:** `resolve.rs`, `prepare.rs`, o `Diagnostic` (`lib.rs:183`), `python_types.rs` e o resto do extrator. [verificado pelo `git status`]

**Fora de `crates/`:**

| Arquivo | O que mudou |
|---|---|
| `tools/precisao/diagnosticos-conhecidos.json` | Duas listas: `edicao_guardada` (o Polar com os 7) e `run_novo` (o Polar com 0) |
| `tools/precisao/portao.js:620-621` | Lê as duas listas e recusa o arquivo de lista única |
| `tools/precisao/portao.js:628`, `:633` | O run novo usa a lista do run novo; a edição guardada, a dela |
| `tools/precisao/portao.js:436-440`, `:573-574`, `:577` | Os textos do relatório e da regra dizem qual das duas listas |
| `tools/precisao/portao.js:372-399` | A estimativa do Polar conta só as chamadas fora dos 7 arquivos (`STRATA.polar.unread`, `:382`), e grava quantas ficaram dentro deles |
| `tools/precisao/portao.js:494-496` | O relatório diz que essas chamadas ficam fora da estimativa |
| `tools/precisao/portao.js:583` | O `estimateOf` entra nos exports, para o teste |
| `tools/precisao/README.md:44`, `:45-48`, `:136` | A estimativa, as duas listas e a tabela dos arquivos. A spec citava `:45` e `:127`, as linhas de antes da P1. Entrou também a `:44`, que descrevia a estimativa de antes |
| `docs/reports/passo-05f2/dados/testa-run-novo.js` (novo) | A versão do teste da RD-236 para as duas listas |
| `docs/reports/passo-05f2/dados/testa-estimativa.js` (novo) | A estimativa do Polar com o leitor novo |

**As fontes compiladas** (a trava do portão) passam a `550f0baa32bc45cff217c350f713e89b0212d47fa489481a89129457162dbc9b`, com 249 arquivos: os 245 de antes mais os 4 novos de `crates/`. É provisório até a P3.

## 7. O tradutor: onde saiu do da medição, e por quê

O ponto de partida foi o da medição: `C:\Users\beatl\librarian-gabaritos\medicao-237\copia\crates\librarian-ingest\src\extractors\tradutor.rs`, com 262 linhas. As convenções dele ficaram iguais: o decorador na palavra (`headed`, `tradutor.rs:97`) e o `elif` dentro do `orelse` (`:157`). As linhas que mudaram [verificado pelo `diff`]:

| Linhas de agora | O quê | Por quê |
|---|---|---|
| `tradutor.rs:1-8` | O cabeçalho em inglês. Ele diz o que recusa o arquivo e o que não é copiado | RD-20. O cabeçalho da medição dizia "a t-string vira f-string, o default some", que agora é falso |
| `:15-19`, `:22-29` | O `suite` devolve `Result`, com a construção e a linha (`Unsupported`) | RD-238, condição 5: recusar o arquivo, com diagnóstico |
| `:31-35` | A linha conta `\n`, `\r\n` e `\r` sozinho, como o Python | Para a mensagem do diagnóstico |
| `:37-41`, `:76-82` | Guarda a primeira construção pela posição no texto, não pela ordem da árvore | A mensagem aponta a mais acima, qualquer que seja a ordem da visita |
| `:130-142` | O default dos três parâmetros de tipo (`TypeVar`, `ParamSpec`, `TypeVarTuple`), com chamada ou sem, recusa o arquivo | Na medição, o default sumia em silêncio (RD-203) |
| `:260-265` | A t-string recusa o arquivo | Na medição, ela virava f-string. A forma de f-string fica só para preencher o lugar na árvore, que é descartada |
| `:312-313` | O módulo dos testes | — |

**O que não mudou e não é copiado:**
- o valor de um número ou de bytes;
- a conversão de um campo de f-string (`!r`);
- o valor de um singleton do `match`.

O extrator não lê nenhum deles. Que ele não lê é verificado em parte: o `same_extraction_where_both_read` dá os mesmos registros, ocorrências, fatos de chamada e lambdas nos dois leitores, nas 21 construções que os dois leem, inclusive `22-fstring` (com `!r`) e `29-match`.

## 8. Os testes

**`cargo test --workspace --locked`:** saída 0; **581 passam, 0 falham, 1 ignorado**. No 5f eram 570; entraram 11. O log está em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p2\cargo-test.log`. Os avisos são só os 79 do binário do studio, como antes; nenhum vem do `librarian-ingest`.

**Os 11 novos** [verificado, executados]:

| Teste | O que confere |
|---|---|
| `tradutor/tests.rs:57` `who_reads_each_construction` | As 30 construções da medição, byte a byte (as tabelas de `:163` e `:196` foram geradas das pastas da medição). Quem lê cada uma, no v11 e no v12: 21 os dois; 5 só o v12; 2 recusadas no v12 (a t-string e o default); 2 nenhum (`except A, B as e:` e `print "a"`) |
| `:68` `same_extraction_where_both_read` | Nas 21 que os dois leem, menos a do CRLF: os mesmos símbolos, trechos, ocorrências (tipo, posição, nome, rótulo, regra), fatos de chamada e lambdas |
| `:93` `calls_and_declarations_as_cpython` | Nas 26 que o v12 lê: as chamadas iguais às do CPython 3.14.10 da medição (`saidas\construcoes-py.tsv`). Nas declarações: o mesmo fim e o início na palavra ou no `@` |
| `:122` `crlf_inside_an_fstring` | `construcoes\35-fstring-linhas-crlf.py`: o v11 em 13-14 e 23-24 (o erro de hoje, um byte por linha); o v12 em 14-15 e 26-27, onde estão o `f` e o `g`. A `36-fstring-linhas-lf.py` (LF) sai igual nos dois |
| `:135` `refusals_name_the_construction_and_the_line` | A mensagem: "t-string at line 1" e "type parameter default at line 1"; arquivo recusado sem nenhum registro; a mais acima no texto; linhas com `\r\n` e `\r`; `**P` e `*Ts` com default; t-string num decorador e dentro de f-string; com BOM. O `bound` (`T: Foo`) não recusa |
| `identity.rs:335` `t_string_prefix` | `t'…'`, `T"…"`, `rt'…'`, `Tr"""…"""` abrem string; `tx'…'` não abre; no Rust, nada muda |
| `leitor_5f2.rs:100` `a_t_string_refuses_the_file` | Pela edição inteira (perfil v12, formato 3): o diagnóstico `python_construct_not_supported` com "t-string at line 5", nenhum símbolo do arquivo, e no `prepare` um `FILE_NOT_READ` com `kind` `gap`, a frase fixa e `details` = `{path, code, message}`. O v11 dá `python_parse_error` no mesmo arquivo |
| `:105` `…default_with_a_call…` | O mesmo, com `class Box[T = make()]`: "type parameter default at line 1" |
| `:111` `…default_without_a_call…` | O mesmo, com `def pick[T = Foo]`: "type parameter default at line 5" |
| `:118` `the_new_reader_reads_what_the_old_one_did_not` | `except ValueError, KeyError:` lido no v12, sem `FILE_NOT_READ`; no v11, `FILE_NOT_READ` com `python_parse_error` |
| `perfis_5f2.rs:65` `old_profiles_give_the_records_of_before` | Os perfis v1 a v11, sobre o mesmo projeto (com `except A, B:`, t-string, default, a f-string CRLF e um erro de sintaxe). Os hashes de `sources`, `symbols`, `chunks` e `diagnostics`, e o número de diagnósticos, iguais aos do código de antes (`perfis_5f2.rs:50-62`) |

**Como os hashes dos perfis antigos foram tirados** [verificado]: rodei o mesmo teste no commit `1bfd9d9`, antes do leitor novo, numa worktree em `%TEMP%`, já removida. Ele imprimiu a tabela, e o código novo dá a mesma.

**Os scripts node** [verificado, executados; logs em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p2\`]:
- **`testa-run-novo.js`:** saída 0, os 6 casos como esperado.
  - O run novo do recorte, com o perfil v12, sai com **0 diagnósticos** em 269 fontes.
  - (1) As duas listas do repositório: aprova, e a edição guardada passa com os 7.
  - (2) A lista única antiga também para o run novo: reprova, com os 7 "a menos".
  - (3) A lista do run novo com um falso: reprova.
  - (4) A lista da edição guardada menos um: reprova a edição guardada.
  - (5) Uma t-string num arquivo lido: reprova, com "a mais: python_construct_not_supported polar/kit/utils.py".
  - (6) Um erro de sintaxe: reprova, com "a mais: python_parse_error".
  - Os casos 5 e 6 são runs novos de verdade, sobre uma cópia do clone (com o `.git`) em `p2\clone-run-novo\`. O clone original continua limpo, em `d15f7e7`.
- **`testa-estimativa.js`:** saída 0.
  - No grafo guardado (v11): 17.136 chamadas, 0 nos 7 arquivos.
  - **No run novo (v12): 18.203 chamadas no grafo, 17.136 fora dos 7 e 1.067 neles.**
  - A estimativa sai nos dois, igual à da rodada aprovada da P1, porque a amostra classificada é a mesma: só muda o grafo em que se contam as chamadas.
  - O relatório escreve: "as 1067 chamadas dos 7 arquivos que o leitor de Python não lia no sorteio ficam fora da estimativa".
  - As duas regras do item 1 continuam: o N ao lado da projeção e o total real sempre. O código delas não mudou.
- **`testa-categorias.js`** (o da P1): saída 0, com o `portao.js` mudado.
- **A RD-243, item 4:** nenhum dos três chama o `projectFiles` por fora do portão, a não ser o `testa-categorias.js`, sobre as raízes de referência, que são clones com o `.git`.

**A `.studio` original, depois de tudo** [verificado]: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`. O `withStudio` também conferiu, em cada script.

## 9. Escolhas minhas e achados, para o usuário

1. **A versão do grafo do v12 continua `rust-python-syntax-graph-v8`** (`mod.rs:599`). O formato do grafo não muda, e o precedente é o dos perfis v6 a v8, que mantiveram o `graph-v5`. O `graph-v2.json` grava o perfil, e por isso o hash do grafo muda mesmo assim (spec, item 3). Confira.
2. **Os limites do v12 são os do v11** (`mod.rs:598`), e não mudei nenhum texto. "Files that do not parse are diagnostics" continua verdade para o arquivo recusado. A spec não pede limite novo. Pergunta: quer um limite próprio do v12? Ele diria que um arquivo com t-string ou default de parâmetro de tipo é recusado inteiro, e que a anotação escrita como texto passa pelo leitor antigo e perde o tipo sem aviso quando ele não a entende. Seria uma linha nova no manifesto das edições v12.
3. **Achado: a chamada no default de um parâmetro de `lambda` não vira ocorrência** (`lambda a=f(1): …`, `construcoes\28-lambda-compreensao.py`, bytes 13-14).
   - É assim no v11 e no v12: é limite do extrator, não do leitor. A medição não o viu porque comparou as árvores, não o extrator.
   - Ficou escrito no teste (`tradutor/tests.rs:88`, `EXTRACTOR_GAPS`) e não foi tratado: o resto do extrator não muda neste passo.
   - Não medi quantas há nos três projetos. Quer que eu registre em "Para acompanhar", com a contagem na P3?
4. **O teste do 5f** (`docs/reports/passo-05f/dados/testa-run-novo.js`) lê a lista única (`.polar`). Contra o arquivo de duas listas, ele não roda mais. Ficou como está, porque é a prova do 5f; o README aponta a versão do 5f2.
5. **O `lib.js` não mudou.** A mensagem do `verifyGraph` ainda diz "fora da lista conhecida" (o caso 4 a mostra). Como ela só aparece na falha da edição guardada, quer dizer a lista dela.
6. **A mensagem do default não separa "com chamada" de "sem chamada":** as duas são "type parameter default at line N". A spec pede a construção e a linha; os testes cobrem as duas.
7. **Os READMEs:**
   - **Nesta parada:** só o `tools/precisao/README.md`, porque o item 5 da spec o pede junto do código, como na P1 (`:44`, `:45-48`, `:136`).
   - **Na P4, pela spec:** `README.md`, `README.pt-BR.md`, `crates/librarian-ingest/README.md` e o `CLAUDE.md`.

## 10. O que não mudou [verificado]

- **No código:** `resolve.rs` (nenhuma regra nova), o resto do extrator, o `prepare`, o `Diagnostic`, o catálogo e o contrato v0. Nenhum aparece no `git status`.
- **No portão e nos dados:** as fixtures e as `occKey`, a linha de base `9db1036a…` e os quatro hashes da `.studio` original.
- **Nenhum run de referência novo:** os runs novos dos scripts foram gerados sobre cópias da `.studio`, apagadas pelo `withStudio`.

## 11. Lembretes para a P3

- **A raiz de cada run num clone com o `.git` do projeto** (RD-243, item 4). Numa cópia sem `.git` dentro de outro repositório, o `projectFiles` devolve uma lista vazia, sem aviso.
- **O portão com as fontes novas** (`--fontes`, hoje `4c04ae7b…`, as do commit da P2, se nada mudar até lá) e com a previsão.
- **O run novo do Polar deve sair com 0 diagnósticos,** e a edição guardada com exatamente os 7. O `testa-run-novo.js` já mostrou isso no recorte.
- **A estimativa do Polar:** 1.067 chamadas fora dela no recorte.
- **O Polar inteiro, gerado de novo,** para as marcas (item 6 da spec).
- **A chamada no default de um parâmetro de lambda** (RD-246, acrescentado na Parada 2c): contar quantas há no Healthchecks, no ray tracer e no Polar inteiro, com o método escrito e o que ele não pega. Com a contagem, o usuário decide se vira passo próprio e se entra nos limites do manifesto do v12.

## 12. O que o usuário confere

- **O tradutor:** `crates/librarian-ingest/src/extractors/tradutor.rs:22-35`, `:76-82`, `:130-142`, `:260-265` (seção 7).
- **O leitor pelo perfil:** `crates/librarian-ingest/src/extractors/python.rs:771-795`.
- **O perfil v12:** `crates/librarian-ingest/src/lib.rs:71` e `src/extractors/mod.rs:592-629`.
- **As recusas com os detalhes do `FILE_NOT_READ`:** `crates/librarian-ingest/tests/leitor_5f2.rs:78-115`.
- **Os perfis antigos:** `crates/librarian-ingest/tests/perfis_5f2.rs:50-62`.
- **As duas listas:** `tools/precisao/diagnosticos-conhecidos.json` e `tools/precisao/portao.js:620-633`.
- **A estimativa:** `tools/precisao/portao.js:382-399` e `:494-496`.
- **As perguntas da seção 9:** itens 1, 2 e 3.

# Parada 2c: as RD-244 a RD-246 (18/12/2026)

As escolhas da Parada 2b (seção 9) viraram as RD-244, RD-245 e RD-246. Esta parada as escreve no repositório, ajusta o teste das declarações e roda os testes. Nada foi commitado.

## 13. As RD-244 a RD-246 no `decisoes.md`

- **As três decisões entram depois da RD-243,** antes de "Notas para as specs": `docs/plano/decisoes.md`, seções "RD-244", "RD-245" e "RD-246". O texto é o do usuário, palavra por palavra, no formato das vizinhas: o título em negrito com "usuário, data", as listas, as recusadas e a linha "Onde entra no repositório". Só acrescentei crases nos nomes de código, como nas vizinhas [verificado: `git diff docs/plano/decisoes.md`, 37 linhas acrescentadas e o título trocado].
- **A contagem passa a "RD-1 a RD-246"** em três lugares: o título do `decisoes.md` (`:1`), a linha do estado (`docs/plano/00-estado.md:8`, "Decisões: 246") e o `CLAUDE.md:3`. O `CLAUDE.md` não estava no pedido, mas repete a mesma contagem; ficaria desatualizado. Nenhuma RD antiga mudou [verificado: no diff, as únicas linhas removidas do `decisoes.md` são a do título].
- **Os números de linha citados nas RD são os da Parada 2b.** Ficaram como o usuário escreveu. Com o `V12_LIMITS` inserido no `mod.rs`, as linhas andaram [verificado]:

| Citado na RD | Onde está agora |
|---|---|
| RD-244: `mod.rs:599` (a versão do grafo do V12) | `crates/librarian-ingest/src/extractors/mod.rs:628` |
| RD-245: `mod.rs:598` (os limites do V12) | `mod.rs:627` (`limits: V12_LIMITS`); a lista em `:549-575` |
| RD-245: `python.rs:1040-1045` (a citação da anotação em texto) | `crates/librarian-ingest/src/extractors/python.rs:1064-1070`. Os `1040-1045` são do `1bfd9d9`; o código andou na 2b |
| RD-246: `tradutor/tests.rs:88` (`EXTRACTOR_GAPS`) | `crates/librarian-ingest/src/extractors/tradutor/tests.rs:122`; andou com o item da seção 16 |
| RD-244: `lib.rs:71` e RD-245: `python_types.rs:87` | iguais |

## 14. A condição da RD-245: os limites do manifesto não estão no contrato nem no catálogo

- **No contrato v0, não** [verificado: `grep` de `limits` em `docs/plano/contrato/`]. O único `limits` do `delivery-v0.schema.json` (`:337-344`) é o do pedido: `depth` (1 a 6) e `max_nodes` (1 a 120). O manifesto da edição não aparece no contrato.
- **No catálogo, não** [verificado: `grep -i limit` em `crates/librarian-core/src/catalog.rs`]. As 9 ocorrências são avisos de corte e de lacuna (`ABOVE_CANDIDATE_LIMIT` em `:68`, `NODE_LIMIT` em `:91`, `DEPTH_LIMIT` em `:92`, e outros), nenhum texto de limite de perfil.
- **Onde eles vivem** [verificado, lido]: no `Registry.limits` de cada perfil (`crates/librarian-ingest/src/extractors/mod.rs`, as constantes `*_LIMITS`). São gravados no manifesto da edição (`crates/librarian-ingest/src/lib.rs:425`, `limits: registry.limits()`). Quando a edição é carregada, são conferidos contra os do perfil (`lib.rs:468-469`); se não baterem, sai `EDITION_INTEGRITY_FAILED` com `check` `schema_extractor_or_limits`.
- **O que o método não pega:** um texto de limite montado em outro lugar, ou um consumidor que leia o manifesto fora do repositório. Leitura da sessão: a conferência do `load` é justamente o motivo de os limites do v1 ao v11 não poderem mudar. Uma edição guardada seria recusada se o texto do seu perfil mudasse. Por isso o teste da seção 15 trava os onze.
- **A condição não se cumpre, e vale a escrita.** Os três limites foram escritos no registro V12.

## 15. Os três limites escritos no V12

**O código.** Uma constante nova, `V12_LIMITS`, em `crates/librarian-ingest/src/extractors/mod.rs:549-575`, com o comentário em `:547-548`. Ela é a lista do `V11_LIMITS`, linha por linha, com três linhas inseridas logo depois de "Parse failures preserve bytes and diagnostics…" (`:569`). As três estão em `:570-572`. O registro `V12` passa a usar `limits: V12_LIMITS` (`:627`). O comentário do registro cita a RD-244 e a RD-245 (`:620-621`). Nenhuma constante antiga mudou [verificado: no `git diff` do `mod.rs`, as únicas linhas removidas são as quatro de `current`, `identities`, `marks_tests` e `for_identity`, da 2b].

**Os textos, como ficaram** (em inglês; RD-20):

1. `Python (v12): files are read by ruff_python_parser 0.0.24; a file with a t-string or a type parameter default (with or without a call) is refused whole, as a python_construct_not_supported diagnostic.`
2. `Python: an annotation written as a string is read by rustpython-parser 0.4.0; when that parser does not read it, its type is dropped without a diagnostic.`
3. `Python: an annotation written as a string gives a type reference only when it is a plain name ("Foo"); any other string ("Foo | None", "m.Foo") gives none, without a diagnostic.` (com o fim acrescentado depois da validação, seção 21)

**Como cada um bate com o código** [verificado, lido]:

- O 1 bate com as recusas do tradutor (`tradutor.rs:139`, `"type parameter default"`; `:263`, `"t-string"`) e com o código do diagnóstico (`python.rs`, no `parse` do v12).
- O 2 bate com o `.ok()?` de `python_types.rs:87`.
- O 3 bate com `python.rs:1064-1070`: só o texto não vazio, todo alfanumérico ou `_`, vira `type_reference`.

Os itens 2 e 3 dizem "Python:" sem "(v12)", porque já valiam no v11. Mesmo assim, só as edições v12 os levam: as antigas não mudam (RD-245).

**O teste.** `limits_of_each_profile` em `crates/librarian-ingest/tests/perfis_5f2.rs:115-131`:

- **Do v1 ao v11:** gera uma edição de cada perfil e tira os 16 primeiros dígitos do SHA-256 dos limites do manifesto. Confere os onze contra `LIMITS_BEFORE` (`:94-106`).
- **De onde vêm os onze:** foram tirados do código do `1bfd9d9`, antes do `V12_LIMITS`. O v9 e o v10 dão o mesmo valor, porque têm a mesma constante.
- **No v12:** confere que os limites são os do v11 com os três textos de `V12_ADDS` (`:109-113`) logo depois de "Parse failures preserve", e nada mais.

Os limites ficam ditos duas vezes, no `mod.rs` e no teste, de propósito: mudar um texto quebra o teste.

## 16. O teste das declarações exige o início "na palavra"

- **O que mudou.** Na 2b, o `calls_and_declarations_as_cpython` aceitava que o início de uma declaração fosse a palavra do CPython ou um `@` antes dela.
- **Por que o trecho não serve.** Exigir a palavra sobre o trecho (o símbolo `function`/`method`/`class` que o extrator grava) falharia no `20-decorador`, nos dois leitores. O trecho de um `def` decorado começa no primeiro `@` por convenção do extrator, igual no v11. Essa convenção não é do leitor, e o passo não a muda.
- **O que o teste compara agora.** Os intervalos de `def`/`class` da **árvore traduzida**, que é onde o tradutor aplica a regra de começar na palavra (`headed`, `tradutor.rs:97`; RD-239). Exigir a palavra ali confere a tradução, que é o que este passo mudou.
- **O código** (`crates/librarian-ingest/src/extractors/tradutor/tests.rs`):
  - `Declarations` (`:39-56`) é um `Visitor` da `rustpython-ast`. Para cada `def`, `async def` e `class`, em qualquer profundidade, guarda o `range` do nó.
  - `declarations` (`:58-70`) lê o arquivo com o `ruff_python_parser`, passa a árvore pelo `super::suite` e devolve os intervalos em bytes do arquivo. Tira o BOM antes e soma 3 depois, como o `Python::parse`.
  - O teste (`:139-142`) exige os intervalos (início e fim) iguais, um a um, às linhas `d` do CPython 3.14.
  - Do trecho, o teste ainda confere o fim e o número de declarações (`:143-148`).
  - As chamadas continuam como na 2b: iguais às do CPython, menos a do `EXTRACTOR_GAPS` (RD-246).
- **O resultado.** As 26 construções que o v12 lê batem byte a byte, início e fim, inclusive o `20-decorador`. Nenhuma ficou de fora [verificado: `cargo test --locked -p librarian-ingest --lib tradutor`, 5 passam].
- **Um ajuste depois da primeira rodada:** as linhas `d` do CPython passaram a ser ordenadas antes da comparação (`:141`), para o teste não depender da ordem da tabela. O resultado não mudou.

## 17. "Para acompanhar" e os lembretes da P3

No `docs/plano/00-estado.md`, em "Para acompanhar":

- **Os itens 2 e 3 da RD-245 já estavam lá** ("O tipo que some sem diagnóstico…" e "A citação que não sai…"). Conferi os textos e acrescentei aos dois a frase "Desde a P2 do 5f2, está escrito nos limites do manifesto do v12 (RD-245); o limite escrito não o resolve." No item 3, a linha passa a "`python.rs:1040-1045` no `1bfd9d9`; `:1064-1070` depois da P2 do 5f2".
- **O item 1 da RD-245 não estava, e entrou:** "O arquivo com t-string ou com default de parâmetro de tipo é recusado inteiro". Cita `tradutor.rs:139` e `:263`, diz que nos três projetos não há caso e diz o que pediria para aceitar a construção.
- **A RD-246 entrou:** "A chamada no default de um parâmetro de lambda", com `tradutor/tests.rs:122` e a contagem da P3.

Na seção 11 deste relatório, os lembretes da P3 ganharam a contagem da RD-246: Healthchecks, ray tracer e Polar inteiro, com o método e o que ele não pega. Também atualizei as fontes do lembrete do portão, de `550f0baa…` para as da seção 18.

## 18. Os testes e as fontes

- **`cargo test --workspace --locked`:** saída 0; **582 passam, 0 falham, 1 ignorado** [verificado, rodado sobre as fontes finais desta parada]. Na 2b eram 581; entrou um teste, o `limits_of_each_profile`. O ajuste da seção 16 mudou um teste que já existia. Os avisos do compilador são só do studio (79, como antes).
- **As fontes:** `1e98ef2a612fed3226d623076bd660dc9a4a15485e25226bbc90491748000dbf`, **249 arquivos** (`node -e "…L.sourceHash()"`). Na 2b eram `550f0baa…`, também com 249: nenhum arquivo entrou ou saiu, e mudaram o `mod.rs`, o `perfis_5f2.rs` e o `tradutor/tests.rs`.
- **O que não rodou nesta parada:**
  - o portão;
  - os scripts `testa-*.js`. O `portao.js` não mudou na 2c, e o código do leitor só ganhou o texto dos limites;
  - as baterias de tela.
- **A `.studio` original:** nada da 2c a escreve. Os testes criam projetos em pastas temporárias. A conferência dos quatro hashes fica para a próxima rodada do portão.

## 19. O que mudou em cada crate na P2 (RD-91)

- **`librarian-ingest`:**
  - o leitor novo, `tradutor.rs` com os testes em `tradutor/tests.rs`;
  - o perfil v12, em `python.rs`, `mod.rs` e `lib.rs`, com os limites da RD-245;
  - o prefixo `t` em `identity.rs`;
  - os testes `leitor_5f2.rs` e `perfis_5f2.rs`;
  - as três dependências do Ruff no `Cargo.toml`.
- **O `Cargo.lock`:** 40 pacotes novos.
- **As outras crates:** nada mudou.
- **Fora de `crates/`:**
  - `tools/precisao/`: o `portao.js`, o `diagnosticos-conhecidos.json` e o README;
  - `docs/plano/`: o `decisoes.md` e o `00-estado.md`;
  - o `CLAUDE.md`, só a contagem das RD;
  - este relatório e os dois scripts em `docs/reports/passo-05f2/dados/`.

## 20. O que o usuário confere

- **As RD:** `docs/plano/decisoes.md`, seções RD-244 a RD-246 e o título.
- **Os limites:** `crates/librarian-ingest/src/extractors/mod.rs:547-575` e `:627`.
- **O teste dos limites:** `crates/librarian-ingest/tests/perfis_5f2.rs:94-131`.
- **O teste das declarações:** `crates/librarian-ingest/src/extractors/tradutor/tests.rs:39-70` e `:139-148`.
- **"Para acompanhar":** `docs/plano/00-estado.md`, os quatro itens do leitor de Python (os dois de antes, completados, e os dois novos).
- **A seção 11:** o lembrete novo da RD-246.
- **A mensagem do commit:** abaixo, na resposta da sessão.

## 21. O ajuste depois da validação (18/12/2026)

A Parada 2c foi validada com um ajuste no terceiro limite, feito antes do commit.

- **O terceiro limite ganhou o fim** "; the receiver type is still read as above." (`crates/librarian-ingest/src/extractors/mod.rs:572`). Assim a linha não dá a entender que nada é lido. O "above" é o limite do tipo do receptor em Python, mais acima na mesma lista (`mod.rs:562`), que já cita `"T"`. O texto conferido no teste mudou junto (`crates/librarian-ingest/tests/perfis_5f2.rs:112`). O texto final:
  - `Python: an annotation written as a string gives a type reference only when it is a plain name ("Foo"); any other string ("Foo | None", "m.Foo") gives none, without a diagnostic; the receiver type is still read as above.`
- **O exemplo `"m.Foo"` se confirma pelo código** [verificado, lido]. Em `crates/librarian-ingest/src/extractors/python.rs:1065-1069`, um texto de anotação só vira `type_reference` se não for vazio e se todos os seus caracteres forem alfanuméricos ou `_` (`:1067`). O `.` de `"m.Foo"` não passa. As outras duas fontes de `type_reference` (`:1052` e `:1053`) são da anotação escrita como nome ou atributo, não como texto. O exemplo ficou.
- **`tools/` não mudou depois da 2b** [verificado pelas datas]. Não há commit entre a 2b e agora, e por isso não há `git diff` da 2b para cá; a conferência foi pela data de gravação dos arquivos. O `portao.js`, o `README.md` e o `diagnosticos-conhecidos.json` são de 19:30 a 19:34 do dia 18, e nada da 2c os tocou. Mas o `portao.js` foi gravado (19:34:27) depois do log do `testa-run-novo.js` da 2b (19:34:11). Por isso rodei os três de novo, sobre os arquivos finais (logs em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p2c\`):
  - `testa-categorias.js`: saída 0;
  - `testa-estimativa.js`: saída 0; o run novo com 18.203 chamadas, 17.136 fora dos 7 e 1.067 neles; a estimativa igual à da rodada aprovada;
  - `testa-run-novo.js`: saída 0, os 6 casos como esperado; o run novo com 0 diagnósticos em 269 fontes. A cópia do clone ficou em `p2c\clone-run-novo\`; o clone original continua limpo, em `d15f7e7`;
  - nos três, o `withStudio` conferiu que a `.studio` original não mudou.
- **`cargo test --workspace --locked`:** saída 0; **582 passam, 0 falham, 1 ignorado** [verificado].
- **As fontes finais da P2:** `4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, **249 arquivos**. Os `1e98ef2a…` da seção 18 são de antes deste ajuste.

## 22. O commit da P2 e o CI (18/12/2026)

- **O commit:** `8fe7a601cdf0dd22b49e00b48f65eb9a04e9ac59` (`ingest: passo 5f2, P2: o leitor de Python pelo parser do Ruff (perfil v12)`), sem coautoria. Push em `main`, de `1bfd9d9` a `8fe7a60`.
- **As fontes do commit:** `4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, 249 arquivos. Conferi depois do commit: são as mesmas da seção 21.
- **O CI:** o run 123 (id `50411255905`, workflow "Rust") terminou `completed`/`success` [verificado pela API pública, com `curl`]:
  - `test (ubuntu-latest)`, job `155537983101`: `completed`/`success`, de 23:34:17Z a 23:35:39Z;
  - `test (windows-latest)`, job `155537983561`: `completed`/`success`, de 23:33:58Z a 23:38:37Z;
  - nos dois, o passo `cargo test --workspace --locked` com `success`.
- **A versão do rustc no CI:** `rustc 1.100.1 (20ddd0171 2026-11-25)`, `commit-hash: 20ddd01716a87c0fcf06ae4752d85a4abc15bcdf`, `LLVM version: 23.1.5` [verificado pelo usuário no log do job `test (ubuntu-latest)`, no passo `dtolnay/rust-toolchain@stable`; a API pública dá HTTP 403 nos logs]. O do job `test (windows-latest)` não foi conferido.
- **A P2 passou em duas versões do Rust:** no `rustc 1.98.1` local (seção 1.6), o mínimo das `ruff_*`, e no `rustc 1.100.1` do CI.
- Esta seção foi escrita depois do commit `8fe7a60` e vai num commit próprio, só deste relatório.

## Apêndice: o diff da Parada 2a

```diff
diff --git a/CLAUDE.md b/CLAUDE.md
index 2de5ba9..ce32abe 100644
--- a/CLAUDE.md
+++ b/CLAUDE.md
@@ -1,6 +1,6 @@
 # Librarian
 
-**Comece por [docs/plano/00-estado.md](docs/plano/00-estado.md)**: onde estamos, o próximo passo e o que está congelado. O plano é [docs/plano/PLANO.md](docs/plano/PLANO.md); as decisões, [docs/plano/decisoes.md](docs/plano/decisoes.md) (RD-1 a RD-242).
+**Comece por [docs/plano/00-estado.md](docs/plano/00-estado.md)**: onde estamos, o próximo passo e o que está congelado. O plano é [docs/plano/PLANO.md](docs/plano/PLANO.md); as decisões, [docs/plano/decisoes.md](docs/plano/decisoes.md) (RD-1 a RD-243).
 
 ## O que o Librarian é
 
@@ -45,7 +45,7 @@ Na raiz do repositório, no Git Bash. Fontes `184761be…` (245 arquivos), desde
 
 | Para quê | Comando | Conferido |
 |---|---|---|
-| Portão de precisão | `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json` | **São três projetos desde o passo 5f:** o Healthchecks, o ray tracer e um recorte do Polar (a chave `polar-d2`; o clone em `C:\Users\beatl\librarian-gabaritos\polar\`, `d15f7e7`). **Cerca de 15 min por rodada.** A cada rodada, quatro conferências da `.studio` original: os hashes do Healthchecks `cbf718d99cc6…`, do ray tracer `44c30cc5b50d…` e do `polar-d2` `77d5301b…`, pelo portão; o do `facts.jsonl` `57a5546d…`, à mão. No Polar, 21 artefatos do recorte não contam (RD-226), e o código 2 do `verify-graph` só passa com exatamente os 7 diagnósticos de `tools/precisao/diagnosticos-conhecidos.json`, a mesma lista que vale para o run novo (RD-236). Passo 5f, fechamento (15/12/2026, fontes `184761be…`, 245 arquivos): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base regravada no 5f com a aprovação do usuário, sem nenhuma chamada mudando de categoria, em 907 s; antes de gravar, aprovado contra a do 5d; o Polar com (43 `correta`, 43 `fora_certa`, 26 `ambigua`, 33 `candidatos_falsos`, 35 `sem_candidato`, 0 `link_falso`) (`docs/reports/passo-05f/parada-7.md`, seção 19). No passo 5d (09/12/2026, fontes `801faa6b…`, 244 arquivos: entrou o `tests/certeza_5d.rs`): saída 0, **APROVADO** sobre a `.studio` original, antes de gravar, contra a linha de base do 5a, com `--previsao tools/precisao/previsao-passo-05d.json`: as 10 mudanças previstas (8 para `fora_certa`, 2 de `correta` a `ambigua`, todas do Healthchecks) e nenhuma outra; depois, a linha de base regravada com a aprovação do usuário (`docs/reports/passo-05d/parada-2.md`, seções 4 e 13). No passo 5c (04/12/2026, fontes `3f5d1db3…`, 243 arquivos: entrou o `docs/reports/passo-05c/dados/answer-world-chain.v0.json`, que um teste embute): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5a, não regravada, sem nenhuma chamada mudando de categoria; o portão não lê nada do lado da resposta (`docs/reports/passo-05c/parada-2.md`, seção 4). No passo 5b (03/12/2026, fontes `031f5d0d…`): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5a, não regravada, sem nenhuma chamada mudando de categoria; cerca de 5 a 6 min (343 s com a compilação; 307 s sem; o binário do 5a, 295 s; `docs/reports/passo-05b/parada-2.md`, seções 4 e 10.4). No passo 5a (03/12/2026, fontes `17592156…`): saída 0, **APROVADO** sobre a `.studio` original já com as marcas dos 26 fatos, contra a linha de base regravada no passo 5a, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4b; o diff da linha de base só muda os ids dos runs e o registro da `.studio` (`studio_original`), nenhuma contagem (`docs/reports/passo-05a/parada-2.md`, seção 12). No passo 4b (02/12/2026, fontes `6b761a46…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4b, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4 com `--previsao tools/precisao/previsao-passo-04b.json`, as 8 mudanças previstas (de `ambigua` a `correta`, todas do ray tracer) e nenhuma outra; 0 `link_falso` nos dois projetos (`docs/reports/passo-04b/parada-2.md`). No passo 4 (fontes `ca8cf3dc…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4 (a régua da RD-130: cheias certas e `fora_certa`; 0 `link_falso` nos dois projetos), sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 3 com `--previsao tools/precisao/previsao-passo-04.json`, as 24 mudanças previstas e nenhuma outra (`docs/reports/passo-04/parada-2.md`). No passo 3 (fontes `cd9908f0…`, `.studio` com as chaves `healthchecks` e `raytracer`): saída 0, **APROVADO**, igual à linha de base, mais a conferência nova das `occKey` (0 colisões; RD-115), como no passo 2 (fontes `5ac2085f…`; só mudam os ids dos runs, o binário e a data; RD-70), como no passo 1 (fontes `1d715027…`) e no passo 0 (`a782e06`, fontes `3aeb2fa7…`); cerca de 4 min. Compila o `target/release` antes, roda sobre uma cópia da `.studio` e confere que a original não mudou. Relatório em `%TEMP%\librarian-precisao-relatorio` (ou `--saida <pasta>`). `--fontes <hash>` trava as fontes medidas; `--gravar-base` só com aprovação do usuário. Detalhe: `tools/precisao/README.md` |
+| Portão de precisão | `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json` | **São três projetos desde o passo 5f:** o Healthchecks, o ray tracer e um recorte do Polar (a chave `polar-d2`; o clone em `C:\Users\beatl\librarian-gabaritos\polar\`, `d15f7e7`). **Cerca de 15 min por rodada.** A cada rodada, quatro conferências da `.studio` original: os hashes do Healthchecks `cbf718d99cc6…`, do ray tracer `44c30cc5b50d…` e do `polar-d2` `77d5301b…`, pelo portão; o do `facts.jsonl` `57a5546d…`, à mão. No Polar, 21 artefatos do recorte não contam (RD-226), e o código 2 do `verify-graph` só passa com exatamente os 7 diagnósticos de `tools/precisao/diagnosticos-conhecidos.json`, a mesma lista que vale para o run novo (RD-236). **Desde a P1 do passo 5f2, a lacuna acima do limite tem duas categorias próprias, `lacuna_acima_do_limite_projeto` e `lacuna_acima_do_limite_fora`, pela verdade** (RD-241); um corpo é do projeto pelo `git ls-files` da raiz, e por isso a raiz de cada run tem de ser um clone com o `.git` do projeto (RD-243, item 4). Passo 5f2, P1 (17/12/2026, fontes `184761be…`, 245 arquivos): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5f, com `--previsao tools/precisao/previsao-passo-05f2-p1.json`: só a RT-25, de `ambigua` a `lacuna_acima_do_limite_projeto`, em 892 s; depois, a linha de base regravada com a aprovação do usuário (`9db1036a…`) e, contra ela, sem previsão, **APROVADO**, sem nenhuma chamada mudando de categoria, em 921 s; 0 `link_falso` nos três projetos (`docs/reports/passo-05f2/parada-1.md`, seções 8 e 11). Passo 5f, fechamento (15/12/2026, fontes `184761be…`, 245 arquivos): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base regravada no 5f com a aprovação do usuário, sem nenhuma chamada mudando de categoria, em 907 s; antes de gravar, aprovado contra a do 5d; o Polar com (43 `correta`, 43 `fora_certa`, 26 `ambigua`, 33 `candidatos_falsos`, 35 `sem_candidato`, 0 `link_falso`) (`docs/reports/passo-05f/parada-7.md`, seção 19). No passo 5d (09/12/2026, fontes `801faa6b…`, 244 arquivos: entrou o `tests/certeza_5d.rs`): saída 0, **APROVADO** sobre a `.studio` original, antes de gravar, contra a linha de base do 5a, com `--previsao tools/precisao/previsao-passo-05d.json`: as 10 mudanças previstas (8 para `fora_certa`, 2 de `correta` a `ambigua`, todas do Healthchecks) e nenhuma outra; depois, a linha de base regravada com a aprovação do usuário (`docs/reports/passo-05d/parada-2.md`, seções 4 e 13). No passo 5c (04/12/2026, fontes `3f5d1db3…`, 243 arquivos: entrou o `docs/reports/passo-05c/dados/answer-world-chain.v0.json`, que um teste embute): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5a, não regravada, sem nenhuma chamada mudando de categoria; o portão não lê nada do lado da resposta (`docs/reports/passo-05c/parada-2.md`, seção 4). No passo 5b (03/12/2026, fontes `031f5d0d…`): saída 0, **APROVADO** sobre a `.studio` original, contra a linha de base do 5a, não regravada, sem nenhuma chamada mudando de categoria; cerca de 5 a 6 min (343 s com a compilação; 307 s sem; o binário do 5a, 295 s; `docs/reports/passo-05b/parada-2.md`, seções 4 e 10.4). No passo 5a (03/12/2026, fontes `17592156…`): saída 0, **APROVADO** sobre a `.studio` original já com as marcas dos 26 fatos, contra a linha de base regravada no passo 5a, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4b; o diff da linha de base só muda os ids dos runs e o registro da `.studio` (`studio_original`), nenhuma contagem (`docs/reports/passo-05a/parada-2.md`, seção 12). No passo 4b (02/12/2026, fontes `6b761a46…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4b, sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 4 com `--previsao tools/precisao/previsao-passo-04b.json`, as 8 mudanças previstas (de `ambigua` a `correta`, todas do ray tracer) e nenhuma outra; 0 `link_falso` nos dois projetos (`docs/reports/passo-04b/parada-2.md`). No passo 4 (fontes `ca8cf3dc…`): saída 0, **APROVADO** contra a linha de base regravada no passo 4 (a régua da RD-130: cheias certas e `fora_certa`; 0 `link_falso` nos dois projetos), sem nenhuma chamada mudando de categoria; antes de gravar, aprovado contra a do passo 3 com `--previsao tools/precisao/previsao-passo-04.json`, as 24 mudanças previstas e nenhuma outra (`docs/reports/passo-04/parada-2.md`). No passo 3 (fontes `cd9908f0…`, `.studio` com as chaves `healthchecks` e `raytracer`): saída 0, **APROVADO**, igual à linha de base, mais a conferência nova das `occKey` (0 colisões; RD-115), como no passo 2 (fontes `5ac2085f…`; só mudam os ids dos runs, o binário e a data; RD-70), como no passo 1 (fontes `1d715027…`) e no passo 0 (`a782e06`, fontes `3aeb2fa7…`); cerca de 4 min. Compila o `target/release` antes, roda sobre uma cópia da `.studio` e confere que a original não mudou. Relatório em `%TEMP%\librarian-precisao-relatorio` (ou `--saida <pasta>`). `--fontes <hash>` trava as fontes medidas; `--gravar-base` só com aprovação do usuário. Detalhe: `tools/precisao/README.md` |
 | Gabarito, um comando (RD-30, RD-66 a RD-68) | `node tools/precisao/gabarito/gabarito.js --saida <pasta nova, fora do repositório> --venv <virtualenv do Healthchecks>`; só a comparação sobre saídas guardadas: `--de <saída> --etapas medir,tabelas` | passo 0: cerca de 20 min (19 no `librarian.js`). Grava `versoes.json`, `comandos.json` e `hashes.txt`; as réguas rodam em cópias. Python: mypy + execução (reserva, RD-66); Rust: execução + índice SCIP do rust-analyzer 1.98.1 (RD-67). A suíte do Healthchecks sai 1 no Windows: aceita só com as 29 falhas conhecidas (`gabarito/falhas_hc.js`, RD-68). O `medicao.json` sobre as saídas do 2.4e sai idêntico byte a byte; a contagem por pares distintos vai para `medicao-distintos.json` (RD-70) |
 | Testes | `cargo test --workspace --locked` | passo 5f (15/12/2026; `crates/` como no 5e): saída 0; 570 passam, 0 falham, 1 ignorado. No passo 5d (09/12/2026): saída 0; 561 passam, 0 falham, 1 ignorado (entraram os 9 de `tests/certeza_5d.rs`; 13 asserções antigas ajustadas pelas RD-188 a RD-191 e RD-196 a RD-198; `docs/reports/passo-05d/parada-2.md`, seção 3). No passo 5c (04/12/2026): saída 0; 552 passam, 0 falham, 1 ignorado (entraram 6 em `llm-engine/tests/claims.rs`, 4 no `store.rs` e 1 no `main.rs` do studio; `docs/reports/passo-05c/parada-2.md`, seção 2). No passo 5b (03/12/2026): saída 0; 541 passam, 0 falham, 1 ignorado (entraram os 9 de `tests/declaracoes_5b.rs`). No passo 5a (03/12/2026): saída 0; 532 passam, 0 falham, 1 ignorado (saíram os testes do texto gravado e da medição; a conta na seção 3.3 de `docs/reports/passo-05a/parada-2.md`); também num checkout limpo com `core.autocrlf=true`. No passo 4b: saída 0; 557 passam, 0 falham, 1 ignorado (entraram os 10 de `tests/tipo_escrito_4b.rs`). No passo 4: saída 0; 547 passam, 0 falham, 1 ignorado (entraram os 6 de `tests/marca_4.rs`; no passo 3, com a correção do CI, 541). No passo 3: 540 passam, 0 falham, 1 ignorado (no passo 2, 530; entraram os 10 dos ids e da chave; `docs/reports/passo-03/parada-2.md`, seção 4) |
 | Baterias de tela vivas (DEC-47) | uma por vez: `node tools/precisao/telas.js --so <nome>` (antes, uma vez: `npm ci --prefix tools/precisao`); N rodadas isoladas de cada: `bash docs/reports/baterias/dados/rodadas.sh <pasta> <N> <nomes…>` | passo 0 (RD-71): espera da página em 180 s; as 12 com três ou mais rodadas seguidas sem falha (1.028 verificações; cerca de 15 min por rodada das 12). Passo pequeno das baterias (RD-73, 01/12/2026): as duas instáveis corrigidas nas baterias; 2.4c e 2.4d-0 com 10 rodadas isoladas seguidas sem falha, as outras 7 de `docs/reports/` com uma. **Nova tentativa só por falha do CDN**, nas 9 de `docs/reports/`: se **todas** as falhas de uma abertura são pedidos a `cdn.jsdelivr.net` (a página importa o three.js de lá), a bateria abre a página de novo, até 3 vezes (4 aberturas no total), e escreve `NOVA TENTATIVA` na saída, com as falhas; o `telas.js` mostra no resumo ("N nova(s) tentativa(s) por CDN"), e isso não é falha. Havendo qualquer outra falha na mesma abertura (`/api/status`, erro de script, outro pedido), a bateria para na hora. **Desde o passo 1 são 10 baterias** (saíram a `tela-simplificacao` e a `tela-passo6`, RD-44), todas com uma rodada isolada sem falha em 01/12/2026, e **a abertura da página não pede nada ao CDN** (o three.js saiu com a cidade, RD-80; conferido, RD-87): a nova tentativa das 9 não dispara mais na abertura, e a `tela-estado` não a tem. O ELK ainda vem do CDN (até o passo 8), mas desde o passo pequeno das baterias da vista Caminho (03/12/2026, RD-171) as 9 o pedem **na abertura**: uma falha dele é uma `NOVA TENTATIVA` como as outras do CDN; e, se a vista Caminho mostrar a nota do ELK depois, a bateria para com `PARA  o ELK não carregou: …` (na saída e no fim do stderr). Nas rodadas do passo, 8 novas tentativas pelo ELK, todas resolvidas na 2ª abertura. O lote inteiro (sem `--so`) não é a linha de base |
diff --git a/docs/plano/00-estado.md b/docs/plano/00-estado.md
index 4747316..950830c 100644
--- a/docs/plano/00-estado.md
+++ b/docs/plano/00-estado.md
@@ -1,11 +1,11 @@
 # Estado em uma página
 
-**Atualizado em:** 16/12/2026 (a documentação do leitor de Python: o usuário decidiu adiantar a troca, no passo 5f2, antes do 5g; RD-238 a RD-242. Em 15/12/2026: o passo 5f: validação dos 5 lotes feita pelo usuário (201 chamadas; 0 `link_falso`); Parada 6 (a fixture, as 21 marcas e as contagens) validada; a sessão de código, Parada 7: o Polar no portão como terceiro projeto e a linha de base regravada com a aprovação do usuário; RD-233 a RD-236; o passo fechado, com o CI verde; a RD-237, do chat; a limpeza de disco da RD-235 feita; a medição da RD-237 feita).
+**Atualizado em:** 18/12/2026 (o passo 5f2, P1 fechada: as categorias da lacuna acima do limite no portão, `2c1ba95`, com o CI verde; a linha de base regravada; RD-243; o próximo trabalho é a P2, o leitor. Em 16/12/2026: a documentação do leitor de Python: o usuário decidiu adiantar a troca, no passo 5f2, antes do 5g; RD-238 a RD-242. Em 15/12/2026: o passo 5f: validação dos 5 lotes feita pelo usuário (201 chamadas; 0 `link_falso`); Parada 6 (a fixture, as 21 marcas e as contagens) validada; a sessão de código, Parada 7: o Polar no portão como terceiro projeto e a linha de base regravada com a aprovação do usuário; RD-233 a RD-236; o passo fechado, com o CI verde; a RD-237, do chat; a limpeza de disco da RD-235 feita; a medição da RD-237 feita).
 
 ## Onde estamos
 
 - **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
-- **Decisões: 242**, em [decisoes.md](decisoes.md) (RD-1 a RD-242; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
+- **Decisões: 243**, em [decisoes.md](decisoes.md) (RD-1 a RD-243; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
 - **Sessão de documentação: fechada em 30/11/2026.** Plano, decisões, specs dos passos 0 a 8 e o contrato v0 nesta pasta.
 - **Passo 0, preparação: fechado em 30/11/2026** ([spec-00-preparacao.md](spec-00-preparacao.md)). Relatórios [parada-1.md](../reports/passo-00/parada-1.md) e [parada-2.md](../reports/passo-00/parada-2.md), validados; decisões RD-66 a RD-72. `crates/` não mudou (fontes `3aeb2fa7…`).
 
@@ -172,10 +172,14 @@
     - A troca do leitor adiantada, num passo próprio entre o 5f e o 5g (RD-238); por um módulo tradutor (RD-239); com os dois leitores lado a lado, sem gerar de novo as edições guardadas (RD-240).
     - Antes da troca, duas categorias no portão para a lacuna acima do limite, pela verdade: `lacuna_acima_do_limite_projeto` e `lacuna_acima_do_limite_fora` (RD-241). Hoje só a RT-25 muda.
     - Os arquivos não lidos do Polar inteiro são 39 pelo `except` e 1 por uma f-string (RD-242).
+- **Passo 5f2, o leitor de Python: P1 fechada em 17/12/2026** (as categorias do portão, item 1 da [spec-05f2](spec-05f2-leitor-python.md); RD-241), com o CI verde em Ubuntu e Windows (`2c1ba95`, run 121, id `49983187617`: os jobs `test (ubuntu-latest)` e `test (windows-latest)` `completed`/`success`, conferidos pela API pública em 18/12/2026 [verificado]; RD-120). Relatório [parada-1.md](../reports/passo-05f2/parada-1.md); as escolhas da parada na RD-243. Só o `tools/precisao/` mudou; nada em `crates/` (fontes `184761be…`, 245 arquivos), nas fixtures nem na `.studio` original.
+  - **As duas categorias novas:** toda lacuna `ABOVE_CANDIDATE_LIMIT` sai `lacuna_acima_do_limite_projeto` ou `lacuna_acima_do_limite_fora`, pela verdade; a `ambigua` mista entra na primeira, com a marca "mista". Um corpo é do projeto quando o caminho escrito nele é um arquivo que o Git rastreia na raiz do projeto (`tools/precisao/lib.js`, `projectFiles`; RD-243, item 4). A estimativa dá cada fatia só com 5 ou mais da amostra, com o N ao lado, e o total real das lacunas acima do limite sempre.
+  - **O portão:** com `--previsao tools/precisao/previsao-passo-05f2-p1.json`, contra a linha de base do 5f, **APROVADO**, só a RT-25 (`src/groups.rs:68` do ray tracer, de `ambigua` a `lacuna_acima_do_limite_projeto`), em 892 s; a **linha de base regravada** com a aprovação do usuário (`9db1036a…`); contra ela, sem previsão, **APROVADO**, sem nenhuma mudança de categoria, em 921 s. 0 `link_falso` nos três projetos.
+  - **Conferido:** os quatro hashes da `.studio` original iguais (Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d…`); o teste da regra, `docs/reports/passo-05f2/dados/testa-categorias.js`, com saída 0 (não roda no CI).
 
 ## Próximo trabalho
 
-1. **O passo 5f2, o leitor de Python** (RD-238 a RD-242; [spec-05f2](spec-05f2-leitor-python.md)), numa sessão de código, com a spec validada em 16/12/2026. A primeira parada é a das categorias do portão, com o grafo de hoje, e fecha antes do leitor: o portão local APROVADO com `--previsao`, o commit próprio e o CI verde, nessa ordem; nenhuma crate é baixada sem autorização.
+1. **O passo 5f2, P2: o leitor** (itens 2 a 5 da [spec-05f2](spec-05f2-leitor-python.md); RD-238 a RD-240, RD-243). Primeiro a lista das crates novas, para autorização, sem baixar nada; depois a dependência, o tradutor, o perfil v12, o prefixo `t`, as recusas, as duas listas da RD-236 e a estimativa do Polar; `cargo test --workspace --locked`. O portão não roda nos três projetos nesta parada (é da P3). Depois, a P3 (o ensaio numa cópia) e a P4 (o fechamento). **Condição da P2 e da P3** (RD-243, item 4): a raiz de cada run num clone com o `.git` do projeto; numa cópia sem `.git` dentro de outro repositório, o `projectFiles` devolve uma lista vazia, sem aviso.
 2. **O passo 5g, os singletons de serviço** (RD-229), com a spec numa sessão própria, depois do 5f2. Ela recebe da P3 do 5f2 a lista dos artefatos que vieram das categorias (RD-241), e mede o ganho sobre a `lacuna_acima_do_limite_projeto` pela tabela de transição e pelo total real, não pela projeção.
 3. **O segundo projeto Rust** (RD-210): a documentação que o mede, o passo que corrige e o passo de verdade; o projeto e os nomes a fechar.
 
@@ -194,7 +198,7 @@ Ordem dos passos: 1, 2, 3, 4, 4b, 5a, 5b, o passo pequeno das baterias, 5c, 5d,
 - **A posição errada do leitor de hoje com CRLF** (achado da RD-237; parada-2, seção 3): depois de uma quebra de linha dentro de uma f-string de aspas triplas, num arquivo com CRLF, a posição sai deslocada 1 byte por linha. São 7 chamadas no Polar inteiro; no recorte, nenhuma chamada e 3 nomes (`polar/kit/metadata.py:55`, `:58` e `:63`); no Healthchecks, nada. O leitor novo não tem o erro: **o passo 5f2 o resolve** (RD-238).
 - **O tipo que some sem diagnóstico numa anotação escrita como texto** (achado da documentação do leitor; [parada-2.md](../reports/documentacao-leitor/parada-2.md), seção 6.1): quando o leitor antigo não entende o texto, o tipo some e nada avisa (`crates/librarian-ingest/src/extractors/python_types.rs:87`). 0 casos nos três projetos. É de hoje, continua depois do 5f2 (o perfil v12 ainda lê essas anotações com o leitor antigo) e precisa de um passo que o trate; qual, não foi decidido.
 - **A citação que não sai numa anotação em texto composta** (a mesma seção): `"Foo"` gera a citação da classe, `"Foo | None"` não gera, e nada avisa (`crates/librarian-ingest/src/extractors/python.rs:1040-1045`). São 104 no recorte do Polar e 159 no inteiro. O tipo é lido; falta só a citação. É de hoje, continua depois do 5f2 e precisa de um passo que o trate; qual, não foi decidido.
-- **A lacuna acima do limite no portão** (passo 5f, `docs/reports/passo-05f/parada-6.md`, seção 6): o `classify` dá `ambigua` a uma lacuna `ABOVE_CANDIDATE_LIMIT` cuja verdade é do projeto, mesmo que a verdade nem esteja no grafo (`tools/precisao/portao.js:74`). São as 3 `SQLAlchemyMiddleware.get()` no Polar inteiro. **O passo 5f2 resolve,** na primeira parada, com duas categorias próprias (RD-241).
+- **A lacuna acima do limite no portão** (passo 5f, `docs/reports/passo-05f/parada-6.md`, seção 6): o `classify` dá `ambigua` a uma lacuna `ABOVE_CANDIDATE_LIMIT` cuja verdade é do projeto, mesmo que a verdade nem esteja no grafo (`tools/precisao/portao.js:74`). São as 3 `SQLAlchemyMiddleware.get()` no Polar inteiro. **A regra resolvida na P1 do 5f2** (`2c1ba95`), com duas categorias próprias (RD-241); na P1, só a RT-25 mudou. As 3 `SQLAlchemyMiddleware.get()` são do Polar inteiro, fora do portão (no recorte, as três são tracejadas hoje; `docs/reports/passo-05f2/parada-1.md`, seção 7.2), e o efeito delas com as categorias novas é medido na P3 (spec-05f2, item 6).
 - **As `@overload` como candidatas separadas** (passo 5f): o Librarian lista cada declaração `@overload` e a definição com corpo como candidatas distintas da mesma função (PL-174, o `get_by_id` de `polar/kit/repository/base.py`).
 - **O `cls(…)` de um `@classmethod`** (passo 5f): o Librarian não o liga à classe em volta, e sai lacuna (`polar/models/billing_entry.py:151`; PL-117).
 - **Os diagnósticos conhecidos do portão** (RD-236): quando um passo mudar o que o leitor de Python lê (o 5g, o parser do Ruff), a lista muda junto, com previsão; no 5f2, a lista vira duas: a edição guardada com os 7, o run novo com 0 (RD-240).
diff --git a/docs/plano/decisoes.md b/docs/plano/decisoes.md
index 9d05e08..c9ba4a0 100644
--- a/docs/plano/decisoes.md
+++ b/docs/plano/decisoes.md
@@ -1,6 +1,6 @@
-# Decisões da reestruturação (RD-1 a RD-242)
+# Decisões da reestruturação (RD-1 a RD-243)
 
-**Estado:** validado pelo usuário em 30/11/2026 (RD-1 a RD-58 em `6eb0bde`; RD-59 a RD-64 em `75952f8`; RD-65 no ajuste da Parada 4; RD-66 a RD-72 no fechamento do passo 0; RD-73 no fechamento do passo pequeno das baterias; RD-74 a RD-79 na documentação 2, 01/12/2026, com o que foi fechado nas paradas dela; RD-80 a RD-91 no passo 1; RD-92 a RD-104 no passo 2, decisões 1 a 13 da Parada 1, e RD-105 na Parada 2, 01/12/2026; RD-106 a RD-119 no passo 3, decisões D1 a D14 da Parada 1, 01/12/2026; RD-120 na correção do CI do passo 3, 02/12/2026, transcrita no fechamento do passo 4; RD-121 a RD-131 no passo 4, decisões D1 a D11 da Parada 1, 02/12/2026; RD-132 e RD-133, ideias do chat para depois do passo 8, e RD-134 a RD-144 no passo 4b, decisões D1 a D11 das Paradas 1 e 2, 02/12/2026; RD-145 e RD-146, ideias do chat para depois do passo 8, RD-147, a divisão do passo 5, e RD-156, o passo 5d, 02 e 03/12/2026; RD-148 a RD-155 e RD-157 a RD-161 no passo 5a, decisões D1 a D12 das Paradas 1 e 2 e a dos prefixos, 03/12/2026; RD-162 a RD-169 no passo 5b, decisões D1 a D8 da Parada 1, e RD-170, o passo pequeno das baterias, na Parada 2, 03/12/2026; RD-171 no passo pequeno das baterias (a vista Caminho), decisão D1 da Parada 1, 03/12/2026; RD-172 a RD-186 no passo 5c: RD-172, o checkout do CI, adendo ao fechamento, RD-173 a RD-182, decisões D1 a D10 da Parada 1, RD-183 e RD-184, achados 1 e 2 da Parada 1, 03/12/2026, e RD-185 e RD-186, achados 2 e 3 da Parada 2, 04/12/2026; RD-187, o terceiro projeto de teste (o Polar), do chat de 04/12/2026, e RD-188 a RD-193 na documentação 5d, decisões D1 a D6 da Parada 1, 09/12/2026; RD-194 e RD-195 na Parada 1 e RD-196 a RD-198 na Parada 2 do passo 5d, 09/12/2026; RD-199 a RD-209 na documentação 5e, decisões D1 a D10 da Parada 1 e o achado da seção 12, 09/12/2026; RD-210, o segundo projeto Rust, do chat de 09/12/2026; RD-211 a RD-224 no passo 5e, decisões das Paradas 0, 1 e 2 e duas do chat, 09 e 10/12/2026; RD-225, a nota para a spec do 6, do chat de 10/12/2026, e RD-226 a RD-231 na documentação 5f, decisões D1 a D6 da Parada 1, 10/12/2026; RD-232 na mesma sessão, antes do commit, 10/12/2026; RD-233 no passo 5f, Paradas 3 a 6, RD-234 na Parada 7a, RD-235, a limpeza de disco, do chat, e RD-236 na Parada 7b, 15/12/2026; RD-237, a medição da troca do leitor de Python, do chat de 15/12/2026; RD-238 a RD-241, a troca do leitor de Python, do chat de 16/12/2026, com os ajustes da Parada 1 da documentação do leitor (a RD-241 com o texto refeito), e RD-242 na mesma parada, 16/12/2026; transcritas sem mudança do texto do usuário, com a linha "Onde entra no repositório").
+**Estado:** validado pelo usuário em 30/11/2026 (RD-1 a RD-58 em `6eb0bde`; RD-59 a RD-64 em `75952f8`; RD-65 no ajuste da Parada 4; RD-66 a RD-72 no fechamento do passo 0; RD-73 no fechamento do passo pequeno das baterias; RD-74 a RD-79 na documentação 2, 01/12/2026, com o que foi fechado nas paradas dela; RD-80 a RD-91 no passo 1; RD-92 a RD-104 no passo 2, decisões 1 a 13 da Parada 1, e RD-105 na Parada 2, 01/12/2026; RD-106 a RD-119 no passo 3, decisões D1 a D14 da Parada 1, 01/12/2026; RD-120 na correção do CI do passo 3, 02/12/2026, transcrita no fechamento do passo 4; RD-121 a RD-131 no passo 4, decisões D1 a D11 da Parada 1, 02/12/2026; RD-132 e RD-133, ideias do chat para depois do passo 8, e RD-134 a RD-144 no passo 4b, decisões D1 a D11 das Paradas 1 e 2, 02/12/2026; RD-145 e RD-146, ideias do chat para depois do passo 8, RD-147, a divisão do passo 5, e RD-156, o passo 5d, 02 e 03/12/2026; RD-148 a RD-155 e RD-157 a RD-161 no passo 5a, decisões D1 a D12 das Paradas 1 e 2 e a dos prefixos, 03/12/2026; RD-162 a RD-169 no passo 5b, decisões D1 a D8 da Parada 1, e RD-170, o passo pequeno das baterias, na Parada 2, 03/12/2026; RD-171 no passo pequeno das baterias (a vista Caminho), decisão D1 da Parada 1, 03/12/2026; RD-172 a RD-186 no passo 5c: RD-172, o checkout do CI, adendo ao fechamento, RD-173 a RD-182, decisões D1 a D10 da Parada 1, RD-183 e RD-184, achados 1 e 2 da Parada 1, 03/12/2026, e RD-185 e RD-186, achados 2 e 3 da Parada 2, 04/12/2026; RD-187, o terceiro projeto de teste (o Polar), do chat de 04/12/2026, e RD-188 a RD-193 na documentação 5d, decisões D1 a D6 da Parada 1, 09/12/2026; RD-194 e RD-195 na Parada 1 e RD-196 a RD-198 na Parada 2 do passo 5d, 09/12/2026; RD-199 a RD-209 na documentação 5e, decisões D1 a D10 da Parada 1 e o achado da seção 12, 09/12/2026; RD-210, o segundo projeto Rust, do chat de 09/12/2026; RD-211 a RD-224 no passo 5e, decisões das Paradas 0, 1 e 2 e duas do chat, 09 e 10/12/2026; RD-225, a nota para a spec do 6, do chat de 10/12/2026, e RD-226 a RD-231 na documentação 5f, decisões D1 a D6 da Parada 1, 10/12/2026; RD-232 na mesma sessão, antes do commit, 10/12/2026; RD-233 no passo 5f, Paradas 3 a 6, RD-234 na Parada 7a, RD-235, a limpeza de disco, do chat, e RD-236 na Parada 7b, 15/12/2026; RD-237, a medição da troca do leitor de Python, do chat de 15/12/2026; RD-238 a RD-241, a troca do leitor de Python, do chat de 16/12/2026, com os ajustes da Parada 1 da documentação do leitor (a RD-241 com o texto refeito), e RD-242 na mesma parada, 16/12/2026; RD-243, as escolhas da P1 do passo 5f2, validadas na Parada 1a e no fechamento da P1, 17/12/2026, transcrita na Parada 2a, 18/12/2026; transcritas sem mudança do texto do usuário, com a linha "Onde entra no repositório").
 
 **O que é.** As 65 decisões do usuário tomadas de 26/11/2026 a 30/11/2026, na caixa de entrada do Project (`decisoes-a-registrar.md`), transcritas aqui com o prefixo **RD-** ("decisão da reestruturação"). O número é o da caixa: a decisão 35 é a RD-35.
 
@@ -2855,6 +2855,19 @@ Na verdade validada, o alvo é o corpo que roda, não o tipo declarado:
 
 **Onde entra no repositório:** `decisoes.md`; spec-05f2; `00-estado.md`, "Para acompanhar".
 
+## RD-243
+
+**As escolhas da P1 do 5f2 (usuário, 17/12/2026: passo 5f2, Parada 1a e fechamento da P1).**
+
+Validadas pelo usuário na Parada 1a e no fechamento da P1 (`docs/reports/passo-05f2/parada-1.md`, seções 4, 7 e 11):
+
+1. No relatório do portão, "pela do passo 4" e "pela DEC-40" passam a "pela de agora" (`portao.js`), para não atribuir a categoria nova da RT-25 às regras antigas.
+2. O teste da regra (`docs/reports/passo-05f2/dados/testa-categorias.js`) vai no commit como prova da parada; não roda no CI (o CI roda só `cargo test`), e o relatório diz como rodá-lo na P3.
+3. O N de cada fatia da estimativa conta só as chamadas que pesam na estimativa (uma de estrato fora da conta, como o E10 do Polar, não entra).
+4. Um corpo é do projeto quando o caminho escrito nele é um arquivo que o Git rastreia na raiz do projeto (`lib.js`, `projectFiles`), e não pela lista do grafo (no recorte, um arquivo do projeto fora dele contaria como "de fora") nem só pela forma `Nome (caminho:linha)`. Condição para a P2 e a P3: a raiz de cada run num clone com o `.git` do projeto (numa cópia sem `.git` dentro de outro repositório, a lista vem vazia e tudo conta como "de fora", sem aviso; o `portao.js` recusa antes pelo commit da raiz, quem chama as funções por fora não). Limites escritos: arquivo não rastreado e caminho com parênteses contam como "de fora".
+
+**Onde entra no repositório:** `decisoes.md`; `tools/precisao/` (o portão, o `lib.js` e o README, no commit `2c1ba95`); `docs/reports/passo-05f2/`; `00-estado.md`.
+
 ## Notas para as specs
 
 Achados do relatório 09 que as specs das Paradas 3 e 4 tratam. Só registro: nada decidido aqui.
```
