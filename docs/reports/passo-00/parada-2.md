# Passo 0, Parada 2: conferências do desenho, tracejadas por causa, linha de base, baterias

**Estado:** validado pelo usuário em 30/11/2026 (RD-69 a RD-72).

**Base:** `main` em `a782e06` (Parada 1), fontes do portão `3aeb2fa7…` (250 arquivos). **Nada em `crates/` mudou**, e as fixtures não mudaram. A `.studio` original, o Healthchecks e o ray tracer foram só lidos. Nenhum LLM foi chamado.

**Regras de evidência:** **verificado** = lido no código ou executado nesta sessão (com o comando ou `ARQUIVO:linha`); *leitura minha* = interpretação.

**Dados:** todas as respostas do Librarian e das réguas vêm da rodada 2 do gabarito da Parada 1 (`C:\Users\beatl\librarian-gabaritos\passo-00\saida`). Os scripts e as saídas ficam em `docs/reports/passo-00/dados/`.

---

## 1. As conferências do desenho (item 4)

### RD-47: a convenção dos descritores

| Indexador | Resposta | Fonte |
|---|---|---|
| **rust-analyzer** (régua oficial do Rust) | **Caminho de módulo, como o desenho supõe, na biblioteca.** Um método de `impl` sai como `` patterns/impl#[Stripe][Default]default(). `` e `` matrix/impl#[`Matrix<4>`]submatrix(). ``. O primeiro descritor é o módulo (`patterns/`, `object/`, `tests_patterns/`), não o caminho do arquivo. **Mas há colisão fora da biblioteca:** os binários (`src/bin/*.rs`), as cenas (`caps/*.rs`) e o teste de integração (`tests/*.rs`) são alvos de compilação separados do mesmo pacote (`renderer 0.1.0`). O índice não os distingue: `main().` é o mesmo símbolo em **18 arquivos**, e `crate/` em 20 | verificado: `renderer.scip` da rodada 2, definições agrupadas por símbolo (seção 4 abaixo, comando) |
| **scip-python** | **Não conferido.** O `scip-python` não roda no Windows (Parada 1, seção 3). O caso HC-76 (`hc.api.models/Check#ping().`) fica sem resposta | — |

**Para decidir (RD-47):**
- no Rust, a convenção bate para a biblioteca, que é o que o grafo do Librarian cobre fora de `caps/`. Os símbolos de binário, cena e teste de integração colidem;
- a RD-47 diz que, se não bater, os descritores caem para o caminho do arquivo;
- proponho: manter os descritores do rust-analyzer na biblioteca e acrescentar o caminho do arquivo (ou o nome do alvo de compilação) só nos símbolos de fora dela. A decisão é sua;
- no Python, a convenção fica a confirmar quando houver o índice (o Docker, antes do passo 3, se você quiser).

### RD-49: lambda, closure e o trait do `impl`

| Pergunta | Resposta | Fonte |
|---|---|---|
| O extrator de hoje gera símbolo para lambda (Python) ou closure (Rust)? | **Não.** Os tipos de declaração do Healthchecks são `class`, `method`, `variable`, `field` e `function`. Os do ray tracer são `function`, `method`, `impl`, `trait`, `trait_method`, `struct`, `enum`, `variant`, `field`, `module`, `type`, `const` e `static`. Nenhum é de lambda ou closure | verificado: `librarian-hc.json`, `librarian-rt.json`, contagem por `kind` |
| A chamada de dentro fica com o dono de fora? | **Sim.** Exemplos: `hc/front/views.py:245` (`key=lambda item: item[0].lower()`), dono a função `checks`; `views.py:1198` (`key=lambda s: s.lower()`), dono `badges`; `renderer/src/bin/cena_video.rs:112` (`.all(\|(ox, oz, or)\| … .powi(2) …)`), dono `main`; e as chamadas na closure de `src/count.rs` (`lines.iter().find(\|l\| l.starts_with(…))`), dono a função de teste. A contagem por texto na mesma linha deu 3 no HC e 37 no RT. *Leitura minha:* isso é um piso, porque o filtro só pega a lambda na mesma linha | verificado: os exemplos, lidos no fonte e no `dono` da ocorrência |
| Há a marca "dentro de lambda"? | **Não.** A ocorrência tem `id, chave, kind, texto, path, start_byte, end_byte, start_line, end_line, dono, dono_kind, dono_label, teste, resposta`. A marca é trabalho novo do passo 3 | verificado: chaves da ocorrência em `librarian-hc.json` |
| Como o rust-analyzer escreve o trait do `impl`? | Num segundo colchete, com os parâmetros genéricos entre crases: `` impl#[`Matrix<4>`][`Mul<Self>`]mul(). `` × `` impl#[`Matrix<4>`][`Mul<Tuple>`]mul(). `` (`src/matrix.rs:262`, `:279`); `` impl#[Patterns][`From<Stripe>`]from(). ``; `` impl#[Stripe][Default]default(). ``. O `impl` sem trait tem um colchete só, e o tipo leva os parâmetros: `` impl#[`Matrix<3>`]submatrix(). `` × `` impl#[`Matrix<4>`]submatrix(). `` (`src/matrix.rs:26`, `:91`). **O ray tracer não tem `Display` nem `Debug`** (`grep` de `impl … Display\|Debug` em `src/` vazio). O par `Mul<Self>`/`Mul<Tuple>` é o caso equivalente: o mesmo método, no mesmo tipo, separado pelo trait | verificado: definições do `renderer.scip` |
| O índice dá símbolo a closure? | Não: o que há dentro de uma closure é `local` (ignorado pela régua, `medir.js:266`) | verificado: os símbolos `local` do índice |

### RD-50: a unidade de coluna do SCIP

- **Rust: bytes UTF-8.** `position_encoding` 1 nos 45 documentos, e `text_document_encoding` 1 no metadado (`node tools/precisao/gabarito/scip.js <renderer.scip>`; Parada 1, seção 3). É a unidade da prova do Librarian (bytes): não há conversão.
- **Python: não conferido** (sem `scip-python`). A régua de reserva (mypy) dá colunas em bytes UTF-8 (`tools/precisao/gabarito/tipos_py.py:13`, diz ser).

### RD-55: os 40 `pares` são identificáveis?

**Sim, os 40.** A chamada cai numa só ocorrência, e a candidata, numa só declaração. A candidata está, hoje, entre os alvos da tracejada da chamada nos 40.

| | Pares | Identificáveis | Só pelo prefixo do texto | Candidata entre os alvos de hoje |
|---|---:|---:|---:|---:|
| "não pode rodar" | 36 | 36 | 2 | 36 |
| "pode rodar" | 4 | 4 | 0 | 4 |

- **Como** (verificado: `docs/reports/passo-00/dados/pares.js`, saída em `pares.json`):
  - a chamada: mesma linha e mesmo texto que a ocorrência do Librarian;
  - a candidata: mesmo rótulo, caminho e linha de começo que a declaração.
- **Os 2 "só pelo prefixo":** PH-28 (`src/patterns.rs:230`) e PH-33 (`src/patterns.rs:256`) são do ray tracer. A fixture guarda o texto cortado em 70 caracteres (`tools/precisao/fixtures/amostra-usos.json:925`, `:985`). Pelo texto exato não há ocorrência; pelo prefixo há uma só em cada linha, a tracejada `homonym/8`. **Para decidir:** aceitar o prefixo como identificação desses 2, ou deixá-los só na régua (RD-55).
- Todas as 40 chamadas são `homonym` hoje.

## 2. As tracejadas da verdade validada, por causa (item 5)

**População:** as chamadas das fixtures validadas cuja resposta de hoje é tracejada. As fixtures são `amostra-hc`, `amostra-rt`, `estrato-unique` e as chamadas dos 40 `pares` de `amostra-usos`. Tracejada é `homonym` ou uma ligação com dois alvos ou mais. "Por tipo" quando a resposta tem `basis: type`; "por nome", no resto. **68 chamadas.**

**Causa** (pela régua de tipos: mypy no Healthchecks, o índice SCIP no ray tracer; critério no cabeçalho de `docs/reports/passo-00/dados/tracejadas.js`):
- **(a)** a régua dá um alvo do projeto: o tipo está lá para o verificador, e a regra não o leu;
- **(a') despacho:** (a), mas o alvo da régua não é o corpo que roda. No Rust, o alvo é o método do trait (descritor sem `impl#`, `tracejadas.js:132`). No Python, a verdade validada é ambígua e lista o alvo do mypy ou uma subclasse da classe dele, lida nos cabeçalhos `class X(Base):` da cópia do Healthchecks (`tracejadas.js:108-119`, `:133-142`). Também (a'), com a nota "despacho por Protocol", quando a classe do alvo do mypy é um `Protocol` (`tracejadas.js:141`; HC-79, decisão sua);
- **(a≠)** (a), mas a verdade validada é ambígua e não lista nem o alvo do mypy nem uma subclasse dele: régua e verdade discordam. Hoje, nenhuma;
- **(b)** a régua dá só alvos de fora: o tipo é de fora, mas conhecido;
- **(c)** a régua não tem tipo: `any`/`sem_tipo` no mypy; sem referência no índice;
- **(–)** a régua não diz.

| | Por | (a) | (a') | (a≠) | (b) | (c) | (–) | Total |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| Healthchecks | nome | 4 | 1 | 0 | 32 | 1 | 0 | 38 |
| Healthchecks | tipo | 0 | 3 | 0 | 0 | 0 | 1 | 4 |
| Ray tracer | nome | 22 | 3 | 0 | 1 | 0 | 0 | 26 |
| **Total** | | **26** | **7** | **0** | **33** | **1** | **1** | **68** |

*Ajustes depois da sua revisão da Parada 2:* (a') e (a≠) entraram; o HC-79 passou de (a≠) a (a') "despacho por Protocol" (decisão sua, na validação); a coluna "Execução" passou a dar `<frozen …>` como de fora (achado abaixo). Antes, eram (a) 33, (b) 33, (c) 1, (–) 1.

A tabela chamada por chamada, com a régua de tipos, a execução (HC) e a verdade validada ao lado, está em [dados/tracejadas.md](dados/tracejadas.md). **Validada por você em 30/11/2026 (RD-72).**

**O que observar** (*leitura minha*, a partir da tabela):
- **No Healthchecks, a maior parte é (b):** 32 de 38 por nome. São `get`, `post`, `write`, `render` e `login` de Django, de `dict` e de `Mapping`, e a verdade validada concorda com a régua em todos: "fora", ou o par "não pode rodar".
- **9 dos 32 (b) vêm de um `Var` do mypy:** `Client.get`/`Client.post` e `OutputWrapper.write`, declarados como atributo nos stubs do Django. O `medir.js` descarta `Var` na comparação (`medir.js:207-208`). Aqui eles contam como (b), marcados "(Var)", porque o mypy dá o nome completo de fora. **Ficam em (b)** (decisão sua).
- **No ray tracer, quase tudo é (a):** 22 de 26. São `f64.equivalent(…)`, que o índice liga a `` impl#[f64][`Equivalence<Self>`]equivalent() ``, `Object.material()`, `Matrix<4>.submatrix`, `Intersections.hit`. O tipo existe para o rust-analyzer, e a regra só tem o nome.
- **(a') despacho, 7:**
  - no HC, HC-141 e HC-142 (`self.transport.notify`, `.is_noop`) e HC-144 (`self.fix_asterisks`). O mypy dá a base, e a verdade validada é ambígua, com vários corpos. No HC-141, a base `Transport.notify` (`hc/api/transports.py:66`) só faz `raise NotImplementedError()` (`:74`), e a verdade lista os 30 corpos das subclasses, sem a base (verificado);
  - no ray tracer, PH-24 (`src/object.rs:32`), PH-22 (`src/object.rs:37`) e PH-34 (`src/patterns.rs:16`). O índice dá o método do trait (`object/Intersectable#local_intersect().`, `object/Intersectable#local_normal_at().`, `patterns/Incuse#color_at().`), não o de uma implementação.

  "O tipo existe" vale, mas ler o tipo não acaba com a tracejada.
- **HC-79, (a') despacho por Protocol** (`hc/api/management/commands/smtpd.py:122`, `self.stdout.write(result)`): o mypy dá `LogSink.write`, e a verdade validada diz `NullSink.write` ou `OutputWrapper.write` (Django), sem o `LogSink`. O código, no Healthchecks (verificado, lido):
  - `smtpd.py:28-29`: `class LogSink(Protocol):` com `def write(self, msg: str) -> None: ...`. É um `Protocol`, e o corpo é `...`: ele nunca roda;
  - `smtpd.py:105-107`: `Server.__init__(self, server_address, stdout: LogSink)` grava `self.stdout = stdout`. Esse é o tipo de `self.stdout` na linha 122;
  - `smtpd.py:140`: em produção, `Command.handle` cria `Server((host, port), self.stdout)`, e o `self.stdout` de um `BaseCommand` do Django é um `OutputWrapper`;
  - `hc/api/tests/test_smtpd.py:42-49`: nos testes, `TestServer` põe `self.stdout = NullSink()`, e `NullSink.write` (`:43`) é o corpo que a execução viu.

  *Leitura minha:* as duas estão certas, cada uma numa coisa. O mypy dá o tipo declarado, que é o `Protocol`. A verdade dá os corpos que rodam, ligados ao `Protocol` só pela forma, sem herança. É despacho por `Protocol`, que a regra de (a') não pega, porque ela segue só a herança escrita. **Decidido por você:** HC-79 passa a (a'), com a nota "despacho por Protocol"; a verdade validada não muda.
- **Achado: `<frozen _collections_abc>` como "projeto" (PH-3, HC-40).** Corrijo a origem que eu tinha dado: **o rótulo era do meu script, não da régua** (verificado).
  - A régua de execução grava o arquivo do código Python que rodou, como está (`tools/precisao/gabarito/execucao_py.py:61`): `{"arquivo": "<frozen _collections_abc>", "linha": 792, "nome": "Mapping.get"}`. Ela não diz "projeto" nem "fora".
  - O `medir.js:113` lê todo arquivo que começa com `<` como externo, então a medição já tratava esses casos certo.
  - O erro estava na coluna "Execução" do `tracejadas.js`, que só olhava `site-packages`. Agora `<…>` também conta como de fora (`tracejadas.js:103-104`), e PH-3 e HC-40 aparecem como `fora:Mapping.get`.
  - Fica registrado, sem mudar a régua: ela grava um arquivo `<frozen …>` da biblioteca padrão com `arquivo`, e não com `externo`. Quem lê a régua precisa tratar esse caso, como o `medir.js:113` trata.
- **O (c):** HC-46, `doc.get(…)` numa migração (`hc/api/migrations/0044_auto_20181120_2004.py:17`). Ali o mypy dá `any`, e a verdade é `dict.get`.
- **O (–):** HC-140, `cls.raise_for_response(r)` (`hc/api/transports.py:162`), com mypy `sem_no`.
- **O que o método não separa:** "tipo escrito" de "tipo inferido". As réguas dizem que o tipo existe, não onde ele está escrito. A RD-36 fala em "o tipo está escrito"; aqui (a) é "o tipo está disponível".

## 3. A linha de base do portão (item 6)

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
  --fontes 3aeb2fa77adc9ec44716bc113822faa14395b71cb7f7217deb46b4e2b87c4726 --saida <scratchpad>/portao
```

- **APROVADO**, saída 0, fontes `3aeb2fa7…` (250 arquivos), binário compilado na hora (identidade `recorded:a782e06…`).
- **Igual à linha de base:** a comparação campo a campo do `resultado.json` com `tools/precisao/linha-de-base.json` só acha `projetos.hc.run_novo`, `projetos.rt.run_novo`, `binario` e `quando`. A seção "Chamadas da amostra que mudaram de categoria" diz "Nenhuma" (verificado).
- `.studio` original inalterada (`61cd25c10688…`, `612cdbf65e15…`), e as editions antigas passam no `verify-graph`.
- **`--gravar-base` não foi usado.** Como o resultado é igual, proponho não regravar a linha de base.

## 4. O ajuste (b) da Parada 1: execução do Healthchecks por pares distintos

- **Feito** em `tools/precisao/gabarito/medir.js`:
  - a contagem, por (chamador, posição, alvo): `:180`, `:199-212`;
  - o arquivo à parte, `medicao-distintos.json`, ao lado do `medicao.json`: `:500`, `:505`, `:657`.

  O `medicao.json` não muda. Na primeira versão desta parada, a contagem entrava no `medicao.json` (`so_do_gabarito.execucao.pares_distintos`). Pela sua decisão (5), ela saiu para o arquivo à parte.
- **Conferido**, rodando `medir.js` e depois `tabelas.js` sobre cópias das duas saídas (a do 2.4e copiada do backup `C:\Users\beatl\librarian-backups\2026-11-30\librarian-gabaritos\saida`). Comparado com `cmp`, o `medicao.json` e o `tabelas.md` saem **idênticos byte a byte** aos guardados, nas duas rodadas:
  - 2.4e: `medicao.json` `bbfd436be53c7038…`;
  - passo 0: `cfb79754587817e6…`.

  O `medicao-distintos.json` de cada rodada está em `dados/medicao-distintos-2.4e.json` e `dados/medicao-distintos-passo-00.json`:

  | Rodada | Por linha (`total` / `projeto`) | Por pares distintos (`total` / `projeto`) |
  |---|---|---|
  | 2.4e (`librarian-gabaritos\saida`) | 982 / 71 | **943 / 32** |
  | passo 0, rodada 2 | 980 / 69 | **943 / 32** |

  **Pelos pares distintos, as duas rodadas dão o mesmo resultado.** A diferença de 982 → 980 era só de linhas repetidas (verificado).
- **Critério de pronto:** "o mesmo `medicao.json` byte a byte" continua valendo sem exceção (verificado acima).

## 5. As baterias de tela (item 7)

**A espera ajustada:** a espera da página (`window.__t && __t.studio.status`) passou de **60.000 ms para 180.000 ms** nas 9 baterias vivas que a têm, só nessa linha:
- `tela-21.js:24`, `tela-22.js:25`, `tela-23.js:25`, `tela-23b.js:26`, `tela-24a.js:27`, `tela-24c.js:23`, `tela-24d0.js:23` e `tela-24d.js:21`, em `docs/reports/fase-2/dados/`;
- `tela-g3.js:36`, em `docs/reports/piloto-1b/dados/g3/`.

As baterias de `crates/librarian-studio/tests/tela/` **não mudaram**, porque não falharam. O hash das fontes do portão continua `3aeb2fa7…` (verificado, `sourceHash()`).

**Como rodou:** `bash docs/reports/passo-00/dados/baterias.sh <pasta>`, que é `node tools/precisao/telas.js --so <nome>` três vezes por bateria. Depois, mais três rodadas da 2.4c e da 2.4d-0, porque cada uma teve uma rodada ruim. Saídas em `C:\Users\beatl\librarian-gabaritos\passo-00\baterias\` e `…\baterias-extra\` (`resumo.txt` e uma pasta por rodada).

| Bateria | Verificações | Rodadas | Resultado | Tempo por rodada |
|---|---:|---|---|---:|
| 2.1 | 51 | 1–3 | 3 de 3 inteiras | 33 s |
| 2.2 | 56 | 1–3 | 3 de 3 | 41 s |
| 2.3 | 84 | 1–3 | 3 de 3 | 46–49 s |
| 2.3b | 102 | 1–3 | 3 de 3 | 66–68 s |
| 2.4a | 88 | 1–3 | 3 de 3 | 47–51 s |
| **2.4c** | 193 | 1–6 | **rodada 1: 1 falha e parou em 168/193**; rodadas 2 a 6 inteiras (5 seguidas) | 270 s |
| **2.4d-0** | 240 | 1–6 | **rodada 2: parou em 106/240**, porque a página não ficou pronta em 180 s; rodadas 3 a 6 inteiras (4 seguidas) | 291 s |
| 2.4d | 71 | 1–3 | 3 de 3 | 60 s |
| g3 | 14 | 1–3 | 3 de 3 | 8 s |
| tela-estado | 46 | 1–3 | 3 de 3 (parte B pulada, como registrado) | 8 s |
| tela-simplificacao | 47 | 1–3 | 3 de 3 | 18 s |
| tela-passo6 | 36 | 1–3 | 3 de 3 | 22 s |

**Linha de base das baterias:**
- as 12, com três ou mais rodadas seguidas sem falha, com o número de verificações registrado em `tools/precisao/telas.js:15-29` (1.028 no total);
- a 2.4c e a 2.4d-0 só chegaram às três seguidas nas rodadas extras.

**Instáveis** (oscilaram: passaram numa rodada e falharam noutra; **não aprovam o passo 1**):

| O quê | Onde | Rodadas | Observação |
|---|---|---|---|
| A verificação "limpar as escolhas volta à caixa" da 2.4c | `docs/reports/fase-2/dados/2.4c/tela-24c.js:173` (repetida por caso: notify, is_noop, raise_for_response, em PT e EN) | "EN is_noop" falhou na rodada 1 e passou nas 5 seguintes. No lote de 30/11, falhou "EN notify (abstrato)", da mesma linha (`CLAUDE.md`, "Comandos") | Depois da falha, a bateria quebra com `TypeError` em `tela-24c.js:180`, porque o `r.link` chega vazio. *Leitura minha:* é efeito da escolha que não foi limpa, e não um defeito à parte. **Toda a 2.4c depois da linha 173 fica sem prova numa rodada em que ela falha** |
| A abertura da página | `tela-24d0.js:23` (a espera), chamada de `:106` | a rodada 2 da 2.4d-0 parou por `TimeoutError` de 180 s; as outras 5 passaram | **A leitura do `00-estado.md` ("tempo de espera, não defeito do código") não se sustenta:** com 180 s, a página ainda não ficou pronta uma vez. *Leitura minha, não conferida:* a espera aguarda o `__t`, que só existe se a rota que troca o HTML (`tela-24d0.js:21`) funcionar; se ela falha, nenhuma espera resolve. Atinge qualquer bateria que abre a página; no lote de 30/11, quatro pararam assim |

**O que isso quer dizer para o passo 1:**
- uma rodada com a falha da linha 173 da 2.4c, ou com a página que não abre, **não conta** como prova de que algo quebrou nem de que nada quebrou;
- nessa situação, a bateria roda de novo, isolada.

*Decidido por você (6b-c):* antes do passo 1, num passo pequeno que só mexe em baterias, investigar:
- a abertura da página (a rota que troca o HTML, `tela-24d0.js:21`);
- a verificação da linha 173 da 2.4c.

Fica como próximo trabalho no `00-estado.md`, antes do passo 1.

**Valor da espera:** fica em 180 s (decisão 6a).

---

## 6. Decisões desta parada (suas)

1. **RD-47 no Rust:** descritores do rust-analyzer na biblioteca; o caminho do arquivo ou o nome do alvo de compilação só nos binários, nas cenas e nos testes de integração. O detalhe fica para a Parada 1 do passo 3.
2. **RD-55:** aceito o prefixo do texto para PH-28 e PH-33.
3. **Tabela das tracejadas:** validada, depois dos ajustes: (a') também para PH-24, PH-22 e PH-34; HC-79 em (a'), com a nota "despacho por Protocol" (a verdade validada não muda); os 9 "(Var)" ficam em (b); o achado do `<frozen _collections_abc>` registrado (seção 2).
4. **Portão:** não regravar a linha de base.
5. **`medicao.json`:** sem exceção. A contagem por pares distintos sai para `medicao-distintos.json`, e o `medicao.json` volta a ser idêntico byte a byte ao do 2.4e (seção 4, conferido).
6. **Baterias:** (a) a espera fica em 180 s; (b-c) investigar a abertura da página e a linha 173 da 2.4c antes do passo 1, num passo pequeno só de baterias.

## 7. O que validar

| Arquivo | O que deve aparecer |
|---|---|
| `docs/reports/passo-00/dados/tracejadas.md:5-11` | a legenda e o resumo: HC nome 4 / 1 / 0 / 32 / 1 / 0; HC tipo 0 / 3 / 0 / 0 / 0 / 1; RT nome 22 / 3 / 0 / 1 / 0 / 0 (a, a', a≠, b, c, –) |
| `docs/reports/passo-00/dados/tracejadas.md` | as 68 tracejadas. HC-141, HC-142 e HC-144 e PH-24, PH-22 e PH-34 com (a'); HC-79 com (a') "despacho por Protocol"; PH-3 e HC-40 com `fora:Mapping.get` na coluna "Execução" |
| `docs/reports/passo-00/dados/tracejadas.js:1-19` | os critérios da população e das causas, com (a') e (a≠) |
| `docs/reports/passo-00/dados/tracejadas.js:103-104`, `:108-119`, `:132-142` | o `<frozen …>` como de fora; os cabeçalhos de classe; as regras de (a') e (a≠) |
| `docs/reports/passo-00/dados/pares.json` | `resumo`: 40 identificáveis, 2 só por prefixo, 40 com a candidata entre os alvos |
| `tools/precisao/gabarito/medir.js:180`, `:199-212`, `:500`, `:505`, `:657` | a contagem por pares distintos, gravada à parte em `medicao-distintos.json` |
| `docs/reports/passo-00/dados/medicao-distintos-2.4e.json`, `medicao-distintos-passo-00.json` | `por_linha` 982/71 e 980/69; `pares_distintos` 943/32 nas duas |
| as 9 baterias em `docs/reports/fase-2/dados/*/tela-*.js` e `docs/reports/piloto-1b/dados/g3/tela-g3.js` | só a linha da espera da página: `timeout: 60000` → `timeout: 180000` |
| `docs/reports/passo-00/dados/baterias.sh` | as três rodadas isoladas por bateria |

**Originais no fim** (verificado):
- `.studio`: `61cd25c10688…`, `612cdbf65e15…`;
- Healthchecks `6c05a7ad`, `status --porcelain --ignored` vazio;
- ray tracer `e38254b`, só `ai/consultas/` e `target/` ignorados;
- fontes do portão `3aeb2fa77adc…`.

**Arquivos do repositório nesta parada:**
- **novos:** `docs/reports/passo-00/parada-2.md`; em `docs/reports/passo-00/dados/`: `pares.js`, `pares.json`, `tracejadas.js`, `tracejadas.json`, `tracejadas.md`, `baterias.sh`, `medicao-distintos-2.4e.json`, `medicao-distintos-passo-00.json`;
- **mudados:** `tools/precisao/gabarito/medir.js` (ajuste b); a linha da espera das 9 baterias.

**Fora do Git:** `C:\Users\beatl\librarian-gabaritos\passo-00\baterias\` e `…\baterias-extra\`.

**Ao fechar o passo** (validado pelo usuário em 30/11/2026): no mesmo commit, `docs/plano/00-estado.md` (passo 0 fechado; o passo pequeno das baterias como próximo trabalho, antes do passo 1), a seção "Comandos" do `CLAUDE.md`, `parada-1.md` e esta parada como validadas, e as RD-66 a RD-72 em `docs/plano/decisoes.md`.
