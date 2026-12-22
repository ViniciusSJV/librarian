# Passo 5g, Parada 3: o fechamento

**Data:** 21 e 22/12/2026. **Estado:** a Parada 3a foi validada pelo usuário em 22/12/2026 ("pode gravar", com as decisões 277 e 278). A 3b foi validada em 22/12/2026, e o passo fechou no commit `8f04fd1`, com o CI verde em Ubuntu e Windows (run 128, id `50978242363`; seção 21). A limpeza da RD-276 na seção 22.

**Escopo da 3a:** a correção do nome relativo no `module_not_read` (RD-272), as 21 marcas na `amostra-polar.json` (RD-275), a previsão da P3 e o portão. Sem `--gravar-base`, sem commit, sem push; nada instalado nem baixado; compilei com `--locked --offline`. As saídas novas estão em `C:\Users\beatl\librarian-gabaritos\passo-05g\p3\` (com `LEIAME.txt` e `hashes.txt`).

Legenda: **[verificado]** foi lido no código ou executado; **[leitura]** é interpretação minha.

# Parada 3a: a correção, as marcas, a previsão e o portão

## Resumo da 3a

- **O ponto de partida bateu** (seção 0): HEAD `c9cc009`, fontes `557fb6bb…`, previsão da P1, linha de base `f520fce7…`, os quatro hashes da `.studio` e os 9 arquivos da árvore iguais à cópia da P2.
- **A correção do nome relativo (RD-272):** o `module_not_read` passa a dar o nome absoluto do módulo, resolvido contra o arquivo que chama (`resolve.rs:1659-1662`). O teste novo falhou antes com os quatro relativos (`.svc`, `.svc`, `..tx`, `..tx`) e passa depois; com a correção desligada, só ele falha. `cargo test --workspace --locked`: saída 0, **613 passam**, 0 falham, 1 ignorado. Fontes provisórias **`5b7ce18d…`**, 250 arquivos.
- **Na edição guardada `polar-d2`:** os mesmos **280** detalhes, **0 relativos**; só os 37 de antes mudam, e só no detalhe (o `.export` vira `polar.order.export` ou `polar.subscription.export`, conforme o arquivo). **Nenhuma resposta muda:** no recorte v12, as 18.203 saem idênticas byte a byte.
- **As marcas (RD-275),** por `docs/reports/passo-05g/dados/marca-fixture.js`: saem as das PL-152, 155, 156, 159 e 171; a PL-186 muda só o `inteiro` (`ambigua` → `correta`); nenhuma entra; **21** marcas. Fora de `artefato_do_recorte`, a fixture é a do HEAD. Sha256 `ad22f817…`.
- **A previsão da P3:** `tools/precisao/previsao-passo-05g-p3.json`, `d85335a9…`, às 18:42:46, antes do portão: as mesmas 13 da P1.
- **O portão: APROVADO** (saída 0, 688 s), contra a `f520fce7…`, com a previsão e `--fontes 5b7ce18d…`. **Só as 13**, de `ambigua` a `correta`; **175** comparadas no Polar; **0 `link_falso`** nos três; as 21 marcas "igual à marca"; a população do Polar como na P2 (`type` 512, `unique` 440, `homonym` 197, acima do limite 191). O Healthchecks e o ray tracer sem mudança.
- **A linha de base candidata** (`…\p3\linha-de-base-candidata.json`, `a953629a…`) bate com a projeção: no Polar, **180** que contam, `correta` **64**, `fora_certa` 43, `ambigua` **13**, **107** cheias certas.
- **Duas perguntas pequenas** (seção 8): o motivo da marca da PL-186, que deixou de descrever o inteiro, e um texto fixo do relatório do portão que ainda diz "5f2". **E o "pode gravar".**

## 0. O ponto de partida [verificado]

Por volta das 18:33 de 21/12/2026, antes de qualquer mudança:

| O quê | Esperado | Achado |
|---|---|---|
| HEAD | `c9cc009` | `c9cc0090f1b31e427b5558fb2a099018d524a574` |
| Fontes (`sourceHash`, `tools/precisao/lib.js:224`) | `557fb6bb…`, 250 | `557fb6bb12f13bd72a5fd74780af86f8e68c9b2db69efba813485dc637946b7b`, 250 |
| Previsão da P1 | `367db4c1…` | `367db4c146be50c704c0fdbad93a24c9753e321d82c800d37f969a3665a5010e` |
| Linha de base | `f520fce7…` | `f520fce74e8122aaf7be60e89d43bce6b4479461b82c39cabb9291606e4e4d8d` |
| `.studio` original: Healthchecks, ray tracer, `polar-d2` (`hashProject`) | `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…` | os três iguais (933, 43 e 266 arquivos) |
| `facts.jsonl` (`.studio/projects/healthchecks/facts.jsonl`) | `57a5546d7f89…` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |
| Os arquivos da árvore contra a cópia de segurança da P2 (`…\p2\copia-da-arvore\hashes.txt`) | iguais | `sha256sum -c`: 9 de 9 OK |
| `git status` | o do fim da P2 | o mesmo: os 5 `M` de `crates/`, o `M` do `docs/reports/documentacao-5g/parada-2.md` e os 3 `??` (`singletons_5g.rs`, `docs/reports/passo-05g/`, a previsão da P1) |

Tudo bateu; segui.

## 1. A correção do nome relativo (RD-272) [verificado]

### 1.1 O teste, antes da correção

O teste novo, `a_relative_import_to_a_file_not_read_names_the_module_absolutely` (`crates/librarian-ingest/tests/singletons_5g.rs:448-476`), monta um projeto com dois arquivos que o leitor recusa (uma t-string, RD-238), `app/svc.py` e `app/tx.py`, e quatro chamadas por import relativo:

| Chamada | Import | Esperado |
|---|---|---|
| `s.g()` em `app/uso.py` | `from .svc import s` | `module_not_read=app.svc` |
| `svc.s.g()` em `app/uso.py` | `from . import svc` | `module_not_read=app.svc` |
| `tx.h()` em `app/sub/uso.py` | `from .. import tx` | `module_not_read=app.tx` |
| `h()` em `app/sub/uso.py` | `from ..tx import h` | `module_not_read=app.tx` |

Rodei-o antes de mexer no `resolve.rs`. **Falhou, com os quatro relativos** (`…\p3\teste-antes-da-correcao.txt`):

```
left:  [".svc", ".svc", "..tx", "..tx"]   (cada um como gap:NO_CANDIDATE_IN_PROJECT[module_not_read=…])
right: ["app.svc", "app.svc", "app.tx", "app.tx"]
```

### 1.2 A correção

Em `crates/librarian-ingest/src/resolve.rs:1659-1662`, no fim do `module_not_read`: quando o import achado é relativo, o detalhe leva o nome absoluto, resolvido contra o arquivo que chama pelo mesmo `module_base` (`resolve.rs:2982`) que o `module_file` usa para achar o arquivo. O import absoluto sai como antes.

```rust
// Step 5g, P3 (RD-272): a relative import is named by its absolute name, resolved against the calling
// file (`.svc` in `app/uso.py` is `app.svc`), as `module_not_analysed` names its module.
let named = if dotted.starts_with('.') { module_base(&evidence.path, &dotted)?.replace('/', ".") } else { dotted };
self.file_facts(&file)?.unread.then_some(named)
```

- **Não mudaram:** o `module_not_analysed` (`resolve.rs:1621-1634`), a regra do singleton e o resto do `module_not_read` (as tentativas e a escolha do arquivo).
- **As linhas do `resolve.rs` citadas na P1 e na P2 depois da `:1662` andaram 3.** Por exemplo: o passo do singleton no `python_receiver`, `:1787-1791` na P1, está agora em `:1790-1794`; as funções novas, `:1808-1995`, em `:1811-1998` (o `singleton_class` em `:1811`, o `rebound` em `:1966`). As de antes da `:1659` não mudaram. Não reescrevi os relatórios validados; as RD-262 a RD-278 citam as linhas de agora.

### 1.3 O desliga-e-religa [verificado]

O `toggles.js` da P1, copiado para `…\p3\toggles\`, com duas mudanças: o interruptor novo, "nome absoluto no `module_not_read` desligado (RD-272)", que troca a linha da correção por `let named = dotted;`; e o `--offline` no `cargo test` (o da P1 não o tinha). As cópias de antes ficam em `…\p3\toggles\bak\`, iguais à árvore. Resultado em `…\p3\toggles\toggles.json`:

| Interruptor | Falham (de 31) | Contra a P1 |
|---|---:|---|
| tudo ligado | 0 | igual |
| regra desligada | 26 | os mesmos 26 (o teste novo passa: é uma lacuna) |
| cada uma das 12 guardas (G-…), o A, o A-estrela e o B | 1 a 3 cada | os mesmos testes de antes, um a um |
| **nome absoluto desligado (RD-272)** | **1** | só o teste novo |
| detalhe `module_not_read` desligado | 4 | os 3 de antes e o teste novo |

Depois da tabela, os três arquivos da árvore iguais às cópias (`cmp`).

### 1.4 Os testes e as fontes [verificado]

- **`cargo test --workspace --locked --offline`** (21/12/2026, 18:38 a 18:39, 48 s): saída 0; **613 passam, 0 falham, 1 ignorado** (59 binários). A conta: 612 da P1 + o teste novo. Log em `…\p3\cargo-test-1.log`.
- **As fontes (provisórias):** `sourceHash` **`5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190`**, 250 arquivos.

### 1.5 A edição guardada `polar-d2` e o recorte, medidos de novo [verificado]

- **Como:** o medidor da P2 copiado para `…\p3\medidor\`, com a mesma correção no `resolve.rs` dele; fora o anexo do fim (as funções só de leitura), o `resolve.rs`, o `graph/v2.rs`, o `python.rs`, o `extractors/mod.rs` e o `lib.rs` dele são os da árvore (conferido com `diff` e `cmp`). Rodei-o sobre cópias próprias da edição guardada (`…\p3\edicoes\d2-guardada\`, run `20261210-054244`, igual à original: o sha256 da lista dos arquivos, `03e8ca07…`, é o mesmo nos dois) e do run v12 do recorte da P2 (`…\p3\edicoes\recorte-v12\`, run `20261221-200555`).
- **Os detalhes da edição guardada** (`…\p3\guarda\d2-detalhes.json`, pelo `detalhe-d2.js` da P2): **os mesmos 280**, **0 relativos**.

| Detalhe | P2 | P3 |
|---|---:|---:|
| `polar.order.service` | 242 | **270** |
| `.service` | 28 | 0 |
| `polar.order.export` | — | **2** |
| `polar.subscription.export` | — | **2** |
| `.export` | 4 | 0 |
| `polar.worker._sqlalchemy` | — | **3** |
| `._sqlalchemy` | 3 | 0 |
| `polar.kit.http` | 1 | **2** |
| `.http` | 1 | 0 |
| `polar.worker._asyncio` | — | **1** |
| `._asyncio` | 1 | 0 |
| **Total** | **280** | **280** |

- **Registro a registro contra a P2** (`…\p3\guarda\compara-p2.json`, `…\p3\scripts\compara-p2.js`):
  - **Edição guardada:** das 17.136, 17.099 iguais byte a byte e **37 que mudam só no detalhe**, todas de relativo para absoluto, cada uma para o módulo do arquivo da chamada (o `.export` de `polar/order/endpoints.py` vai a `polar.order.export`; o de `polar/subscription/endpoints.py`, a `polar.subscription.export`). Nenhuma outra diferença; **nenhuma resposta muda** (o campo da resposta, `a`, igual nas 17.136).
  - **Recorte v12:** das 18.203, **18.203 iguais byte a byte**. No v12 não há arquivo não lido (RD-257), e o detalhe não sai: **nenhuma resposta muda de categoria no recorte por causa da correção.**
  - As 31 `SQLAlchemyMiddleware.get()` pela reexportação continuam tracejadas na edição guardada e cheias no v12, como na P2.

### 1.6 A cópia de segurança [verificado]

Em `…\p3\copia-da-arvore\`: os 10 arquivos mudados e novos da árvore nesse momento (os 9 da P2 mais o `docs/reports/passo-05g/parada-2.md`), com `lista.txt`, `HEAD.txt` e `hashes.txt` (`sha256sum -c`: 10 de 10 OK). Feita depois da correção e antes das marcas.

## 2. As marcas (RD-275) [verificado]

### 2.1 O script

`docs/reports/passo-05g/dados/marca-fixture.js`, no modelo do `docs/reports/passo-05f2/dados/marca-fixture.js`:

- **A fonte** é o `…\p2\transicao\amostra.json`, conferido pelo sha256 `cdf15f6482c08adcf46282a79305d051ea7bab3d3893771b71ebd4e4bb0d834e` (o do `…\p2\hashes.txt`). Com outro arquivo, recusa.
- **Confere, chamada a chamada,** que a marca de hoje é a que a P2 leu, que não há `link_falso` (RD-232) e que a marca nova é "recorte ≠ inteiro".
- **Muda só `artefato_do_recorte`:** tira a marca das que deixam de ser artefato; na PL-186, muda só o campo `inteiro` (o grupo, o recorte e o motivo ficam).
- **Recusa sem gravar** se as listas não forem as validadas (saem PL-152, 155, 156, 159 e 171; muda só o `inteiro` da PL-186; nenhuma entra; 21 no fim, 20 sem mudar), se a fixture da árvore não for a do HEAD, ou se, fora de `artefato_do_recorte`, a fixture nova não sair igual à do HEAD (`git show HEAD:…`).
- **As recusas conferidas:** com outro arquivo de fonte (a linha de base no lugar do `amostra.json`), "recusado", saída 1; depois de gravar, rodá-lo de novo dá "recusado: a fixture da árvore não é a do HEAD", saída 1. A recusa pelas listas não foi exercitada à parte: a conferência do hash vem antes e impede uma fonte mexida; o caminho que grava passou por ela com as listas certas.

### 2.2 O resultado

```
saem:  PL-152, PL-155, PL-156, PL-159, PL-171
entram: nenhuma
mudam: PL-186: inteiro ambigua -> correta
ficam sem mudar: 20;  marcas: 21;  falhas: nenhuma
gravado ad22f81720b7de933694c499c210b2a23ee09d6f6ac82773861b134cbc9b91e8
```

A `amostra-polar.json` passa de `54226371…` (a do HEAD) a **`ad22f81720b7de933694c499c210b2a23ee09d6f6ac82773861b134cbc9b91e8`**, no mesmo formato (`JSON.stringify(…, null, 2)` com LF; o script confere que a de antes já estava assim).

### 2.3 O diff da `amostra-polar.json`

`git diff --stat`: 6 inserções, 31 remoções, só em `artefato_do_recorte`. Copiado de `…\p3\diff-amostra-polar.txt` (sha256 `dc22733b…`):

```diff
diff --git a/tools/precisao/fixtures/amostra-polar.json b/tools/precisao/fixtures/amostra-polar.json
index f30e3d0..643d5e5 100644
--- a/tools/precisao/fixtures/amostra-polar.json
+++ b/tools/precisao/fixtures/amostra-polar.json
@@ -6877,12 +6877,7 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; update em polar/subscription/service.py:2156, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "ambigua",
-        "inteiro": "lacuna_acima_do_limite_projeto",
-        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7021,12 +7016,7 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "ambigua",
-        "inteiro": "lacuna_acima_do_limite_projeto",
-        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7073,12 +7063,7 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; create em polar/subscription/service.py:783, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "ambigua",
-        "inteiro": "lacuna_acima_do_limite_projeto",
-        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7213,12 +7198,7 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "ambigua",
-        "inteiro": "lacuna_acima_do_limite_projeto",
-        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7778,12 +7758,7 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em polar/subscription/tasks.py:29; cycle em polar/subscription/service.py:1359, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "ambigua",
-        "inteiro": "lacuna_acima_do_limite_projeto",
-        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -8456,7 +8431,7 @@
       "artefato_do_recorte": {
         "grupo": "G2a",
         "recorte": "sem_candidato",
-        "inteiro": "ambigua",
+        "inteiro": "correta",
         "motivo": "o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas"
       },
       "registro_5e": {
```

### 2.4 Um ponto para você: o motivo da PL-186

A marca da PL-186 continua com o motivo de antes: "o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas". **A segunda metade deixou de valer:** no inteiro, agora sai linha cheia (`type (1) singleton`, `correta`), não tracejada. Segui a instrução ("muda só o campo 'inteiro'"), e o portão não lê o motivo. Pergunta 1 (seção 8).

## 3. A previsão da P3 [verificado]

- **O arquivo:** `tools/precisao/previsao-passo-05g-p3.json`.
- **O sha256:** **`d85335a9b8404ad9d20fc4e699a59d0de5c684fad1032c75c7509b62f9ce8e5f`**.
- **Quando:** 21/12/2026, às **18:42:46** (-03:00), depois das marcas e antes da rodada do portão.
- **A cópia:** `…\p3\previsao\` (o arquivo e o `hash.txt`, com o hash e a hora).
- **O conteúdo:** contra a `f520fce7…`, no mapa `polar` as mesmas 13 da P1 (PL-151, 154, 157, 158, 161, 164, 165, 167, 168, 170, 172, 173, 175), todas `correta`; `hc` e `rt` vazios. As 5 que deixam de ser artefato não entram no mapa: estão entre os artefatos da `f520fce7…`, não na amostra dela, e o portão compara só as chamadas comuns às duas contagens (`tools/precisao/portao.js:415-418`). A chave `fora_do_portao` (que o portão não lê) diz o que fica de fora e o esperado.
- **Não mexi nela depois do resultado.** O hash conferido ao fim é o mesmo (seção 6).

## 4. O portão [verificado]

**O comando** (na raiz do repositório, no Git Bash), depois de um `cargo build --release --locked --offline -p librarian-studio -p librarian-ingest` (o `cargo build` que o portão chama, sem `--offline`, `tools/precisao/lib.js:201`, achou tudo compilado, em 0,10 s):

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
  --previsao tools/precisao/previsao-passo-05g-p3.json \
  --fontes 5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190 \
  --saida "C:/Users/beatl/librarian-gabaritos/passo-05g/p3/portao-3a"
```

- **Saída 0, APROVADO** contra a linha de base (`…\p3\portao-3a\relatorio.md`, no fim; `saida.log`). Das **18:43:28 às 18:54:56** (-03:00), **688 s**.
- **O binário:** o `target/release` da árvore, fontes `5b7ce18d…`, 250 arquivos; a identidade gravada é `recorded:c9cc0090…:true` (o HEAD com a árvore suja). Runs novos, na cópia que o portão faz e apaga: Healthchecks `20261221-214330`, ray tracer `20261221-214657`, Polar `20261221-214705`.

### 4.1 Esperado e medido

| Esperado | Saiu |
|---|---|
| APROVADO | **APROVADO**, saída 0 |
| Só as 13 | as 13 da previsão (PL-151, 154, 157, 158, 161, 164, 165, 167, 168, 170, 172, 173, 175), todas de `ambigua` a `correta`, `type (1)`, com os alvos da P2 (`parada-2.md`, seção 4.1); nenhuma outra |
| 175 comparadas no Polar | **175** (a linha "Python (Polar, recorte) (175)": 59 + 17 + 13 + 29 + 43 + 14) |
| 0 `link_falso` nos três | 0, 0 e 0, na amostra e nos 21 artefatos |
| As 21 marcas "igual à marca" | as 21, "igual à marca", inclusive a PL-186 (`sem_candidato`, a marca com o inteiro `correta`) e as PL-174 e 187 |
| A população `obj.metodo()` do Polar como na P2 | `type` **512**, `unique` **440**, `homonym` **197**, `above_candidate_limit` **191**; as outras (`no_candidate_in_project` 1.270, `out_of_project` 355, `import` 6) iguais; 2.971 no total |
| Healthchecks e ray tracer sem mudança | as 171 e as 70 com as categorias da `f520fce7…`; a população igual |
| A edição guardada com exatamente os 7; o run novo com 0 | o `verify-graph` da `polar-d2/20261210-054244` com o código 2, pelos 7 da lista, e só por eles; os três runs novos sem diagnóstico |
| As `occKey` | 0 colisões, 0 fora de uma chamada só, 0 sem identidade |
| Os quatro hashes da `.studio` | o portão: `inalterado` (`cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…`); à mão, depois: `facts.jsonl` `57a5546d7f89…` |

- **As 5 sem marca** aparecem na tabela "a amostra inteira, com os estratos novos" como "estrato novo E8 (5): correta 5": não estão na `f520fce7…` (lá são artefatos), e o portão não as compara. Com elas, a amostra inteira do Polar é 180: `correta` 64, `fora_certa` 43, `candidatos_falsos` 17, `ambigua` 13, `sem_candidato` 29, `lacuna_acima_do_limite_fora` 14.
- **O número entre parênteses na resposta das 5** (`type (4) → SubscriptionService.update`, `type (2)`, `type (3)`) é o `candidates` da resposta (as homônimas pelo nome, antes de o tipo decidir; `tools/precisao/portao.js:303`), não o número de alvos: cada uma tem **um alvo só**, o da verdade. Nas 13, ele é 1. [verificado no `resultado.json`]
- **As 34 linhas "link_falso pela regra anterior"** são a comparação de sempre com as regras congeladas do passo 4 e da DEC-40 (`portao.js:521`, `:532`); não são `link_falso` de agora.
- **O texto fixo do relatório sobre as marcas** diz "A marca vale para o código do passo 5f2 (o perfil v12 e as categorias da RD-241)" (`tools/precisao/portao.js:499`). Desde esta parada, as marcas são as do código do 5g. Não mexi: pergunta 2 (seção 8).

## 5. A linha de base candidata [verificado]

Como o portão grava (o `resultado.json` sem `quando`, `binario` e `previsao`, `tools/precisao/portao.js:657`), fora do repositório e sem `--gravar-base`: `…\p3\linha-de-base-candidata.json`, sha256 **`a953629af5cf15f351b0e75da8f1e31c2cd546373402e43aef0133dc8ca9d9e6`**.

### 5.1 As contagens

| Polar | correta | link_falso | candidatos_falsos | ambigua | sem_candidato | fora_certa | lacuna_projeto | lacuna_fora | total | cheias certas |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| `f520fce7…` (amostra de 175) | 46 | 0 | 17 | 26 | 29 | 43 | 0 | 14 | 175 | 89 |
| Comparado (as 175 comuns) | 59 | 0 | 17 | 13 | 29 | 43 | 0 | 14 | 175 | 102 |
| **Candidata (amostra de 180)** | **64** | 0 | 17 | **13** | 29 | 43 | 0 | 14 | **180** | **107** |

**Igual à projeção** do pedido e da P2 (`parada-2.md`, seção 13): 180 que contam, `correta` 64, `fora_certa` 43, `ambigua` 13, 107 cheias certas. Os artefatos: 21.

O Healthchecks (171: 87 `correta`, 19 `fora_certa`, 15 `candidatos_falsos`, 17 `ambigua`, 33 `sem_candidato`; 106 cheias certas) e o ray tracer (70: 52, 5, 1, 1, 10 e 1 `lacuna_acima_do_limite_projeto`, a RT-25; 57 cheias certas) ficam iguais.

### 5.2 O diff contra a `f520fce7…`

132 diferenças de chave (`…\p3\diff-linha-de-base-candidata.txt`, sha256 `e16ea5e2…`; as amostras e os artefatos indexados pelo id):

| Chave | `f520fce7…` | Candidata | Por quê |
|---|---|---|---|
| `projetos.hc.run_novo`, `rt.run_novo`, `polar.run_novo` | `20261219-175058`, `-175436`, `-175445` | `20261221-214330`, `-214657`, `-214705` | o run de cada rodada |
| `projetos.polar.amostra_contagem` | `correta` 46, `ambigua` 26 | 64, 13 | seção 5.1 |
| `projetos.polar.amostra` (74 chaves) | — | — | as 13 que mudam (`categoria`, `categoria_antes_do_passo4`, `categoria_regra_anterior` e `resposta`, de `homonym (1) [tracejada, …]` a `type (1) → …`) e as 5 que entram (PL-152, 155, 156, 159 e 171, `correta`) |
| `projetos.polar.artefatos` (41 chaves) | — | — | as 5 que saem e o `marca.inteiro` da PL-186, de `ambigua` a `correta` |
| `projetos.polar.populacao.por_resolution` (e `por_estrato`) | `type` 413, `unique` 508, `homonym` 216, `above_candidate_limit` 203 | 512, 440, 197, 191 | as 99 da regra do singleton na população (`parada-2.md`, seção 4.2) |
| `projetos.polar.estimativa_populacao` | `correta` 3.190, `ambigua` 1.293 | 4.040, 443 | a estimativa por estrato (RD-234), com as 13 e as 5 do E8 |
| `projetos.polar.usos.invariante` | `links` 3.178, `usos_conferidos` 3.178 | 3.154, 3.154 | as ligações de ida dos 951 símbolos com `/api/calls` pedido; ida e volta iguais, **0 exceções** |

- **A invariante do `used_by`** [leitura]: a tracejada leva uma ligação por candidata, e a linha cheia do singleton leva uma só; por isso a ida perde 24, e a volta acompanha. Não contei, chamada a chamada, de onde vêm as 24; a regra da invariante (ida = volta, 0 exceções) passa.
- **Nenhuma outra chave difere** (a amostra de usos, os estratos, os diagnósticos, as edições e o registro da `.studio`).

## 6. As conferências do fim da 3a [verificado]

| O quê | Esperado | Achado |
|---|---|---|
| Fontes | `5b7ce18d…`, 250 | iguais, antes e depois do portão |
| Previsão da P3 | `d85335a9…` | igual |
| Linha de base | `f520fce7…` (não gravada) | igual |
| `amostra-polar.json` | `ad22f817…` | igual |
| `.studio` original | `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…` | os quatro iguais |
| `git status` | o da P2, mais as mudanças desta parada | os mesmos, mais ` M tools/precisao/fixtures/amostra-polar.json` e `?? tools/precisao/previsao-passo-05g-p3.json`; o `docs/reports/passo-05g/` tem agora `parada-3.md` e `dados/marca-fixture.js` |
| `…\p3\hashes.txt` | — | 17 saídas |

## 7. O que mudou em cada crate (RD-91) [verificado]

- **`librarian-ingest`:** `src/resolve.rs:1659-1662` (a correção da RD-272) e o teste novo em `tests/singletons_5g.rs:448-476`. O resto como a P1 deixou.
- **Nenhum outro crate** (`librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine`, `librarian-studio`): nada.
- **Fora de `crates/`:** a `amostra-polar.json` (só as marcas), a previsão da P3 e o script das marcas.

## 8. Perguntas ao usuário

### Pergunta 1. O motivo da marca da PL-186 (seção 2.4)

O motivo diz "no inteiro o alvo existe, e sai tracejada com ele entre as candidatas", e no inteiro agora sai linha cheia, `correta`.

- **(a) Acrescentar uma nota ao fim do motivo,** sem apagar nada, como as notas da RD-248 nas justificativas das PL-080, 084 e 092: por exemplo, "(21/12/2026, 5g: desde a regra do singleton, no inteiro sai linha cheia, correta.)". O script das marcas passa a escrevê-la e a conferi-la; a fixture muda de novo antes da 3b, e o portão, que não lê o motivo, não precisa rodar de novo para isso.
- (b) Deixar como está: a instrução foi mudar só o campo `inteiro`.

**Recomendo (a):** o motivo deixa de descrever o que acontece, e a nota mantém a história.

### Pergunta 2. O texto fixo "A marca vale para o código do passo 5f2" (seção 4)

- **(a) Trocar por "do passo 5g (a regra do singleton)"** em `tools/precisao/portao.js:499`, na 3b, antes do `--gravar-base`. O `tools/` não entra no `sourceHash`, e é texto do relatório, não da regra do portão.
- (b) Deixar.

**Recomendo (a).**

### O "pode gravar"

Com a linha de base candidata da seção 5, eu gravo na 3b com `--gravar-base tools/precisao/linha-de-base.json`, com a mesma previsão; se a gravada não bater com a candidata, fora os ids dos runs, desfaço e paro.

## 9. O que você valida na 3a

1. **A correção:** `crates/librarian-ingest/src/resolve.rs:1659-1662` e o teste `crates/librarian-ingest/tests/singletons_5g.rs:448-476` (as quatro formas relativas, `app.svc` e `app.tx`). O teste falhando antes: `…\p3\teste-antes-da-correcao.txt`. O desliga-e-religa: `…\p3\toggles\toggles.json` (o interruptor da RD-272 derruba só o teste novo).
2. **A edição guardada:** `…\p3\guarda\d2-detalhes.json` (`"module_not_read_total": 280`, `"relativos": 0`) e `…\p3\guarda\compara-p2.json` (edição guardada: `"so_o_detalhe": 37`, `"categoria_mudou": 0`; recorte: `"iguais": 18203`).
3. **As marcas:** `docs/reports/passo-05g/dados/marca-fixture.js` e o diff da seção 2.3 (5 marcas saem; a PL-186 só com o `inteiro` em `correta`). E a pergunta 1.
4. **A previsão:** `tools/precisao/previsao-passo-05g-p3.json`, sha256 `d85335a9…`, 18:42:46, antes do portão (18:43:28).
5. **O portão:** `…\p3\portao-3a\relatorio.md` (APROVADO; só as 13; 175 comparadas; 0 `link_falso`; as 21 "igual à marca"; a população da seção 4.1).
6. **A linha de base candidata:** a seção 5 (180, 64, 43, 13, 107) e o diff da 5.2. E a pergunta 2.

**Para seguir à 3b, preciso do seu "pode gravar".** Nenhum commit, nenhuma linha de base gravada.

# Parada 3b: a linha de base, o portão de novo, as baterias e a documentação

O usuário deu o "pode gravar" em 22/12/2026, com as opções (a) nas duas perguntas da seção 8: a nota no motivo da PL-186 (**RD-277**) e o texto fixo do portão (**RD-278**), as duas antes do `--gravar-base`.

## 10. A nota da PL-186 (RD-277) [verificado]

- **O script:** `docs/reports/passo-05g/dados/marca-fixture.js` ganhou o modo `--nota`. Ele parte da fixture com as marcas gravadas, conferida pelo sha256 (`ad22f817…`; com outra, recusa), acrescenta ao fim do motivo da marca da PL-186 a nota " (22/12/2026, 5g: desde a regra do singleton, no inteiro sai linha cheia, correta.)" e confere que só esse motivo mudou (com o motivo de antes no lugar, a fixture sai igual à de partida), que a nota está só na PL-186 e que a marca é `sem_candidato`/`correta`.
- **Rodado:** sem `--gravar`, sem falhas; com `--gravar`, gravado; de novo, "recusado: a fixture não é a das marcas gravadas", saída 1.
- **A fixture:** de `ad22f817…` a **`bfd1aa8c0a83569e36f2b03e00fd3a836382abaf22835332c430fc005db5141a`**.
- **O diff desta mudança,** sobre o da seção 2.3 (o diff inteiro contra o HEAD em `…\p3\diff-amostra-polar-v2.txt`, sha256 `a8c677e6…`):

```diff
       "artefato_do_recorte": {
         "grupo": "G2a",
         "recorte": "sem_candidato",
-        "inteiro": "ambigua",
-        "motivo": "o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas"
+        "inteiro": "correta",
+        "motivo": "o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas (22/12/2026, 5g: desde a regra do singleton, no inteiro sai linha cheia, correta.)"
       },
```

## 11. O texto fixo do portão (RD-278) [verificado]

`tools/precisao/portao.js:499`: "A marca vale para o código do passo 5f2 (o perfil v12 e as categorias da RD-241)" passou a "A marca vale para o código do passo 5g (a regra do singleton)". `node --check` sem erro; as fontes continuam `5b7ce18d…` (o `tools/` não entra no `sourceHash`). Diff em `…\p3\diff-portao.txt`.

## 12. A rodada que gravou, e por que desfiz [verificado]

- **O comando**, das 00:48:42 às 01:00:20 de 22/12/2026 (698 s), depois do `cargo build --release --locked --offline`:

  ```
  node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json \
    --previsao tools/precisao/previsao-passo-05g-p3.json \
    --fontes 5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190 \
    --gravar-base tools/precisao/linha-de-base.json \
    --saida "C:/Users/beatl/librarian-gabaritos/passo-05g/p3/portao-3b-gravar"
  ```

- **Saída 0, APROVADO** contra a `f520fce7…`, com a previsão: as mesmas 13, e nenhuma outra. Runs novos: Healthchecks `20261222-034844`, ray tracer `20261222-035217`, Polar `20261222-035225`. Os quatro hashes da `.studio` iguais (o portão, `inalterado`; à mão, `facts.jsonl` `57a5546d…`).
- **A linha de base gravada:** sha256 `4726e3e35cf1ec904e4fefd71ad8ee1923ce224c09a693bce2885a3989aa5074`, guardada em `…\p3\linha-de-base-gravada.json`.
- **Contra a candidata `a953629a…` (seção 5), 4 diferenças** (`…\p3\diff-gravada-candidata.txt`):

  ```
  .projetos.hc.run_novo:    "20261221-214330" -> "20261222-034844"
  .projetos.rt.run_novo:    "20261221-214657" -> "20261222-035217"
  .projetos.polar.run_novo: "20261221-214705" -> "20261222-035225"
  .projetos.polar.artefatos[8].marca.motivo: "… e sai tracejada com ele entre as candidatas"
                                          -> "… e sai tracejada com ele entre as candidatas (22/12/2026, 5g: desde a regra do singleton, no inteiro sai linha cheia, correta.)"
  ```

- **Por que a nota aparece:** a regra do portão não lê o motivo, mas o portão **copia a marca inteira** de cada artefato para o resultado, e com ela o motivo (`tools/precisao/portao.js:307`, o `mark` com o `artefato_do_recorte` inteiro; `:309`, `marca: mark.get(s.id)`), e a linha de base é esse resultado. A candidata foi tirada da rodada da 3a, de antes da nota. **Nenhuma contagem, categoria ou resposta difere.**
- **Desfeito,** pela regra do pedido ("se não bater, fora os ids dos runs, desfaça e pare"): `tools/precisao/linha-de-base.json` voltou ao do HEAD (`git show HEAD:… >`, sem `checkout`), sha256 **`f520fce7…`** conferido; o `git status` não o lista. A gravada fica em `…\p3\` para não precisar de outra rodada.

**Pergunta 3.** A diferença é só a nota da RD-277 no motivo, que a linha de base registra.

- **(a) Aceitar a gravada como está:** copio `…\p3\linha-de-base-gravada.json` (`4726e3e3…`) para `tools/precisao/linha-de-base.json`, confiro o hash, e sigo a 3b (o portão sem previsão contra ela, as baterias, a documentação). Sem outra rodada do `--gravar-base`.
- (b) Rodar o `--gravar-base` de novo (cerca de 12 min) e comparar com a gravada `4726e3e3…`: devem diferir só os ids dos runs.

**Recomendo (a):** a gravada já é o resultado da regra com a fixture final; a única diferença com a candidata é a nota que você decidiu.

## 13. A decisão 279 e a linha de base [verificado]

- **A resposta à pergunta 3** (22/12/2026): (a), a **RD-279**. A gravada `…\p3\linha-de-base-gravada.json` foi copiada para `tools/precisao/linha-de-base.json`; o sha256 conferido é **`4726e3e35cf1ec904e4fefd71ad8ee1923ce224c09a693bce2885a3989aa5074`**. Não houve outra rodada do `--gravar-base`.
- **A previsão do usuário não se confirmou.** Ela dizia que a nota da PL-186 não mudaria nada na linha de base, "porque o portão não lê o motivo". A primeira metade é verdade para a **regra**: nenhuma conta, categoria ou resposta depende do motivo. Mas o portão **registra** a marca inteira de cada artefato no resultado, com o motivo (`tools/precisao/portao.js:307`, o `mark` com o `artefato_do_recorte` inteiro; `:309`, `marca: mark.get(s.id)`), e a linha de base é esse resultado sem `quando`, `binario` e `previsao` (`:657`). Por isso a nota aparece na linha de base, no `projetos.polar.artefatos[…PL-186].marca.motivo`, e a candidata da 3a, tirada antes da nota, não a tinha.

## 14. Os três ajustes do `decisoes.md` (conferidos pelo usuário contra a caixa) [verificado]

| RD | O que estava | O que ficou | Conferido |
|---|---|---|---|
| RD-271 | "junto do custo de reler os fatos por pedido; o passo 6 (guardar as ligações) tira esse custo." | "junto do custo de reler os fatos por pedido." | a frase do passo 6 não está na decisão do usuário |
| RD-270 | `resolve.rs:1894-1932` | **`resolve.rs:1888-1932`** | o `:1894` era a linha do `fn class_bound_once`, sem o comentário de documentação, que começa na `:1888`; o `module_binds_once` termina na `:1932`. É a faixa `:1885-1929` da P1 andada 3 |
| RD-269 | `attribute_writes`, `:110` | **`:113`** | a `:110` é a linha do comentário que cita o `delattr`; o campo `pub attribute_writes` está na `:113`, como diz a P1 |

- **Uma citação que não mexi:** a RD-274 diz `python_types.rs:154`, como o seu texto e a P2. A `:154` é o `ast::Stmt::Assign(a) =>`; a condição do `Call` direto (`if let ast::Expr::Call(c) = a.value.as_ref()`) está na `:156`. Não estava entre os ajustes pedidos; no `00-estado.md` escrevi `:154-156`.
- **A RD-279** entrou depois da RD-278, e o título e a linha do estado dizem "RD-1 a RD-279".
- **A spec está no Git:** `git ls-files docs/plano/spec-05g-singletons.md` a lista.

## 15. O portão sem previsão, contra a base nova [verificado]

- **O comando**, das 01:34:46 às 01:46:51 de 22/12/2026 (**725 s**): `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --fontes 5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190 --saida …\p3\portao-3b-sem-previsao`.
- **Saída 0, APROVADO.** "Chamadas da amostra que mudaram de categoria: Nenhuma." 0 `link_falso` nos três projetos. No Polar, as 180: `correta` 64, `fora_certa` 43, `candidatos_falsos` 17, `ambigua` 13, `sem_candidato` 29, `lacuna_acima_do_limite_fora` 14; as 21 marcas "igual à marca". Runs novos: `20261222-043449`, `20261222-043829`, `20261222-043837`.
- Os quatro hashes iguais (o portão, `inalterado`; à mão, `facts.jsonl` `57a5546d…`). A linha de base continua `4726e3e3…`.

## 16. As 10 baterias de tela [verificado]

Uma por vez, `node tools/precisao/telas.js --so <nome> --saida …\p3\baterias\<nome>`, das 01:47:02 às 02:00:29, depois do portão (sem sobrepor), com o binário de `target/release` das fontes `5b7ce18d…`. **As 10 passam: 945 verificações, 0 falhas, 0 novas tentativas por CDN**, o mesmo total da P4 do 5f2.

| Bateria | Verificações | Falham | Novas tentativas | Tempo |
|---|---:|---:|---:|---:|
| 2.1 | 51 | 0 | 0 | 26 s |
| 2.2 | 56 | 0 | 0 | 32 s |
| 2.3 | 84 | 0 | 0 | 40 s |
| 2.3b | 102 | 0 | 0 | 54 s |
| 2.4a | 88 | 0 | 0 | 37 s |
| 2.4c | 193 | 0 | 0 | 255 s |
| 2.4d-0 | 240 | 0 | 0 | 271 s |
| 2.4d | 71 | 0 | 0 | 58 s |
| g3 | 14 | 0 | 0 | 5 s |
| tela-estado | 46 (a parte B pulada, como deve) | 0 | 0 | 7 s |

- **O `cargo build` da primeira** (o `telas.js` o chama sem `--offline`, como o portão) compilou por 14 s; as outras, 0,1 s. As fontes eram as mesmas (`5b7ce18d…`, no cabeçalho de cada uma). [leitura] Foi o `build.rs` do `librarian-evidence`, que grava o commit e o `dirty` do Git no binário e volta a rodar quando o índice do Git muda; nada foi baixado.
- **No `%TEMP%`**, nenhuma pasta `librarian-precisao-*` sobrou desta vez.
- Saídas e logs em `…\p3\baterias\` (com `resumo.txt`).

## 17. A documentação [verificado]

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | as RD-262 a RD-279 (`:3137-3323`), antes do "Notas para as specs"; o título e a linha do estado ("RD-1 a RD-279"); os três ajustes da seção 14 |
| `docs/plano/spec-05g-singletons.md` | o "Estado" com o passo fechado (`:3`); a nota da RD-264 no item 2 (`:37`); os limites novos (RD-262, 266, 267, 270, 273 e o `__init__` que reexporta de um não lido, `:114-119`) |
| `docs/plano/00-estado.md` | o "Atualizado em" (`:3`); "Decisões: 279"; o bloco do passo 5g fechado (`:191-198`); "Próximo trabalho" com o passo da RD-256 em primeiro (`:200`); "Para acompanhar": o tempo da guarda (RD-271, `:212`), o tipo escrito que lê o último import (RD-270), os limites da guarda (RD-266, 267), o singleton anotado (RD-262), o `__init__` que reexporta de um não lido e o `await` (RD-274) (`:231-235`); "Dados fora do Git" com a `passo-05g\` (`:261`) e a nota do clone do Polar e do `venv-polar` |
| `docs/plano/PLANO.md` | a linha do 5g (`:35`): "Feito em 22/12/2026", os números e "o que o passo decidiu: RD-262 a RD-279" |
| `CLAUDE.md` | o intervalo das RD (`:3`); as fontes `5b7ce18d…`, 250 arquivos (`:44`); a rodada do portão do 5g (`:48`) e o `cargo test` (`:50`) |
| `tools/precisao/README.md` | a descrição da `linha-de-base.json` (`:143`), como nos passos anteriores. **Não estava na lista do pedido**: se preferir, sai do commit |
| `docs/reports/documentacao-5g/parada-2.md` | a seção 12 (o push e o CI da documentação), que estava sem commit; não mexi nela |

- **Os READMEs da raiz:** a linha do 5g diz "planned" (`README.md:167`) e "planejado" (`README.pt-BR.md:170`). Com o passo fechado, mudaria para "done"/"feito", como a do 5f2. **Não mexi:** pergunta 4.

## 18. O fim [verificado]

- **`cargo test --workspace --locked --offline`** (22/12/2026, às 02:01, 44 s): saída 0; **613 passam, 0 falham, 1 ignorado** (59 binários). Log em `…\p3\cargo-test-final.log`.
- **As fontes finais:** `sourceHash` **`5b7ce18d3b737dd66ad0d3c8cf0463814de5b93d6f2600e837a46b09c3c6e190`**, 250 arquivos (iguais às da 3a: a nota, o `portao.js` e os documentos não entram no hash).
- **A `.studio` original:** Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933), ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43), `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (266), `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`. Iguais aos do começo.
- **Os arquivos de `tools/precisao/`:** linha de base `4726e3e3…`, `amostra-polar.json` `bfd1aa8c…`, previsão da P1 `367db4c1…`, previsão da P3 `d85335a9…`.
- **Sem diff** no catálogo (`crates/librarian-core`) e no contrato (`docs/plano/contrato/`).
- **O diff do `decisoes.md`** para anexar, sem paginador e em UTF-8: `…\p3\diff-decisoes.txt` (`git --no-pager diff docs/plano/decisoes.md`; 190 linhas novas, 2 trocadas).

### 18.1 O que mudou em cada crate (RD-91), no passo inteiro

- **`librarian-ingest`:** `src/resolve.rs` (os 3 campos dos `CallFacts`; a regra do singleton no `python_receiver`; as guardas; o `module_not_read`, com o nome absoluto desde a P3); `src/extractors/python.rs` (os fatos `singletons`, `attribute_writes` e `unread`); `src/extractors/mod.rs`; `src/graph/v2.rs` (o detalhe `module_not_read` no aviso); `src/extractors/tradutor/tests.rs` (uma asserção, pela RD-257); `tests/singletons_5g.rs` (novo, 31 testes).
- **`librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine`, `librarian-studio`:** nada.

### 18.2 O `git status`

```
 M CLAUDE.md
 M crates/librarian-ingest/src/extractors/mod.rs
 M crates/librarian-ingest/src/extractors/python.rs
 M crates/librarian-ingest/src/extractors/tradutor/tests.rs
 M crates/librarian-ingest/src/graph/v2.rs
 M crates/librarian-ingest/src/resolve.rs
 M docs/plano/00-estado.md
 M docs/plano/PLANO.md
 M docs/plano/decisoes.md
 M docs/plano/spec-05g-singletons.md
 M docs/reports/documentacao-5g/parada-2.md
 M tools/precisao/README.md
 M tools/precisao/fixtures/amostra-polar.json
 M tools/precisao/linha-de-base.json
 M tools/precisao/portao.js
?? crates/librarian-ingest/tests/singletons_5g.rs
?? docs/reports/passo-05g/
?? tools/precisao/previsao-passo-05g-p1.json
?? tools/precisao/previsao-passo-05g-p3.json
```

### 18.3 A proposta de commit

**Os arquivos (22; com os dois READMEs da pergunta 4, 24):** os 15 `M` acima; `crates/librarian-ingest/tests/singletons_5g.rs`; `docs/reports/passo-05g/parada-1.md`, `parada-2.md`, `parada-3.md` e `dados/marca-fixture.js`; `tools/precisao/previsao-passo-05g-p1.json` e `previsao-passo-05g-p3.json`. Mais nada: as saídas ficam fora do Git, em `C:\Users\beatl\librarian-gabaritos\passo-05g\`.

**A mensagem** (português, sem acentos, sem coautoria):

```
ingest: passo 5g, os singletons de servico

O tipo de um singleton de modulo do projeto (um nome ligado uma vez por
Classe(...)) da linha cheia type ao metodo da classe, pela C3, sem
despacho, pelo proprio arquivo, por import (com as, no modulo ou numa
funcao), por ate 3 reexportacoes e por mod.nome.m(). A guarda do "final":
uma escrita de fora do modulo em producao tira o nome; a de teste nao.
A lacuna do arquivo nao lido ganha o detalhe module_not_read, com o nome
absoluto do modulo. Os fatos sao lidos na carga: o grafo nao muda.

Medido: 854 cheias novas no recorte e 5.807 no Polar inteiro, nenhuma
falsa. No portao, so as 13 previstas, de ambigua a correta; as marcas de
26 a 21 e a linha de base regravada com a aprovacao do usuario (no Polar,
180 que contam, 107 cheias certas). RD-262 a RD-279.
```

## 19. Pergunta ao usuário

### Pergunta 4. Os READMEs da raiz

A linha do 5g diz "planned" (`README.md:167`) e "planejado" (`README.pt-BR.md:170`).

- **(a) Mudar para "done" e "feito"** neste commit, como a do 5f2 (`README.md:166`, `README.pt-BR.md:169`). Só essa palavra, nas duas.
- (b) Deixar para depois do CI.

**Recomendo (a):** o passo fecha neste commit, e o CI confere o resto (RD-120).

## 20. O que você valida na 3b

1. **A linha de base:** `tools/precisao/linha-de-base.json`, sha256 `4726e3e3…`, e a seção 12 (contra a candidata, só os ids dos runs e o motivo da PL-186) e a 13 (por que a nota aparece).
2. **O portão sem previsão:** `…\p3\portao-3b-sem-previsao\relatorio.md`, "Chamadas da amostra que mudaram de categoria: Nenhuma.", e APROVADO no fim (seção 15).
3. **As baterias:** `…\p3\baterias\resumo.txt` (as 10 com saída 0) e a tabela da seção 16 (945, 0, 0).
4. **O `decisoes.md`:** as RD-262 a RD-279 em `docs/plano/decisoes.md:3137-3323`, uma a uma contra a caixa; o diff em `…\p3\diff-decisoes.txt`; os três ajustes da seção 14 (RD-271 sem a frase do passo 6, `:3236` e seguintes; RD-270 com `:1888-1932`; RD-269 com `:113`).
5. **Os documentos:** a tabela da seção 17, com as linhas. Em especial o bloco do 5g no `docs/plano/00-estado.md:191-198` e "Para acompanhar" (`:212`, `:231-235`); a nota da RD-264 em `docs/plano/spec-05g-singletons.md:37`; a linha do 5g em `docs/plano/PLANO.md:35`; as fontes em `CLAUDE.md:44`.
6. **O `tools/precisao/README.md:143`**, que não estava na lista: fica ou sai do commit?
7. **A seção 12 do `docs/reports/documentacao-5g/parada-2.md`**, que entra no commit sem mudança.
8. **A pergunta 4** (os READMEs) e **a lista e a mensagem do commit** (seção 18.3).

Depois do "validado": o commit; o push só quando você pedir; o CI em Ubuntu e Windows (RD-120), com o run neste relatório; com o CI verde, a lista das pastas da RD-276 com o tamanho, e apago só com a sua confirmação.

## 21. O commit, o push e o CI (22/12/2026) [verificado]

- **A validação:** o usuário escreveu "validado" em 22/12/2026, com a pergunta 4 em (a) (a linha do 5g dos READMEs da raiz com "done" e "feito", só essa palavra) e o `tools/precisao/README.md:143` no commit.
- **O commit:** `8f04fd1e292abf2c4b87a5a4ed817ec7089e6221`, "ingest: passo 5g, os singletons de servico", com a mensagem da seção 18.3, sem coautoria. **24 arquivos** (3.275 linhas novas, 171 tiradas): os 22 da seção 18.3 e os dois READMEs. O pedido dizia 25; a conta errada era minha (a seção 18.3 dizia 23, e a lista tinha 22); nenhum arquivo ficou de fora, e o `git status` ficou limpo. O "(23)" da seção 18.3 foi corrigido antes do commit, a única mudança depois do "validado".
- **As fontes depois do commit:** `5b7ce18d…`, 250 arquivos, as mesmas.
- **O push:** `c9cc009..8f04fd1  main -> main`, a pedido do usuário.
- **O CI** (RD-120), pela API pública: o run **128**, id **`50978242363`**, do commit `8f04fd1`, `completed`/`success`:

  | Job | Estado | Início (UTC) | Fim (UTC) |
  |---|---|---|---|
  | `test (ubuntu-latest)` | `completed`/`success` | 2026-12-22 05:09:02 | 05:10:25 |
  | `test (windows-latest)` | `completed`/`success` | 2026-12-22 05:08:50 | 05:12:38 |

  **O passo 5g está fechado.**

## 22. A limpeza da RD-276 (22/12/2026) [verificado]

- **Com o CI verde e a confirmação do usuário,** saíram de `C:\Users\beatl\librarian-gabaritos\passo-05g\p2\`: `wt-target\` (380 MB), `medidor-tempo\` (353 MB) e `studio-recorte\` (861 MB), cerca de 1,6 GB. Conferido depois: as três não existem mais.
- **A `p2\` ficou com 592 MB:** `medidor\` (367 MB), `med\` (204 MB), `cmp\` (6,8 MB), `api\` (5,5 MB), `cheias\` (3,2 MB), `guarda\` (3,0 MB), `controle\` (1,4 MB), e, com menos de 1 MB cada, `copia-da-arvore\`, `portao\`, `patches\`, `transicao\`, `scripts\`, `risco\`, `tempo\`, `segunda\`, `religa\`, `runs-recorte.json`, `hashes.txt` e `LEIAME.txt` (com uma nota da limpeza ao fim; as linhas de antes ainda citam as três pastas).
- **A `p3\` (445 MB) não mudou:** a P3 tem cópias próprias das duas edições que mediu (`p3\edicoes\`).
