# Passo 5f2, Parada 4: o fechamento

**Spec:** [spec-05f2-leitor-python.md](../../plano/spec-05f2-leitor-python.md), itens 6 e 8, a parada P4, o "Critério de pronto" e as "Conferências do usuário".

**Estado:** a 4a aprovada pelo usuário em 19/12/2026 (com as respostas da seção 8). A 4b feita em 19/12/2026 (seções 9 a 14): a linha de base gravada (`f520fce7…`), o portão APROVADO de novo, sem previsão, as 10 baterias sem falha, as RD-247 e RD-248, a documentação e o `cargo test`. "Validado" pelo usuário em 19/12/2026, com três ajustes antes do commit (seção 15).

**Convenção:** **[verificado]** é o que li no código ou nos dados, ou executei. **[leitura]** é a minha interpretação.

**Resumo da 4a.**
- **As marcas** na `amostra-polar.json`: saem PL-080, 084 e 092; entram PL-056, 059, 152, 155, 156, 159, 171 e 174; mudam de categoria PL-109 e PL-187. São 26. Fora de `artefato_do_recorte`, a fixture sai igual à do `HEAD` (seção 2).
- **A previsão da P4** `0d32057f…`, escrita às 03:10:50, antes da rodada, com o mesmo mapa das 20 da P3 (seção 3).
- **O portão saiu APROVADO** (saída 0, em 12 min): mudam só as 20; o Polar compara 172 chamadas; 86 cheias certas contra 86; 0 `link_falso` nos três projetos; Healthchecks e ray tracer sem mudança; o run novo do Polar com 0 diagnósticos e a edição guardada com exatamente os 7; os quatro hashes iguais (seção 4).
- **A linha de base candidata:** no Polar, amostra de 175, 46 `correta`, 89 cheias certas (seção 5). Bate com a projeção do `parada-3.md`, seção 20.6.
- **Nenhuma linha cheia falsa** (RD-232). Nada em `crates/` mudou.

## 1. O ponto de partida (item 0) [verificado]

- **O `git status`** no início: só `docs/reports/passo-05f2/parada-3.md` e `tools/precisao/previsao-passo-05f2-p3.json` sem rastreio, nada modificado. O `HEAD` é `09183e8`.
- **As fontes, recalculadas** (`tools/precisao/lib.js:224`, `sourceHash`): `4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, 249 arquivos. O portão as conferiu de novo com `--fontes` (`tools/precisao/portao.js:592`).
- **A linha de base:** `tools/precisao/linha-de-base.json`, sha256 `9db1036aadbfa15a9cb9e5fc02101d00b32bf21fe42a56b204ab6bb6e7b78f51`.
- **A `.studio` original**, por `hashProject` (`tools/precisao/lib.js:23`) e, o `facts.jsonl`, com `sha256sum`:

  | O que | Arquivos | sha256 |
  |---|---|---|
  | `healthchecks` | 933 | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` |
  | `raytracer` | 43 | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` |
  | `polar-d2` | 266 | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` |
  | `projects/healthchecks/facts.jsonl` | 1 | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

- **As raízes dos runs** (RD-243, item 4): o `root` do `run.json` de cada run de referência, cada uma num clone com o `.git` do projeto, no commit congelado:

  | Projeto | Raiz | `HEAD` | `git status` |
  |---|---|---|---|
  | Healthchecks | `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks` | `6c05a7a` | limpo (1.275 arquivos rastreados) |
  | ray tracer | `C:\Users\beatl\Documents\Projetos\renderer` | `e38254b` | só o `BRIEFING-AULAS.md` sem rastreio, de antes; o `git ls-files` não o conta |
  | Polar | `C:\Users\beatl\librarian-gabaritos\polar\server` | `d15f7e7` | limpo; o `.git` fica uma pasta acima, em `polar\` |

  O portão recusa um projeto fora do commit do run de referência (`tools/precisao/portao.js:608-612`).
- **Nada foi instalado.**

## 2. As marcas na `amostra-polar.json` (item 1) [verificado]

### 2.1. De onde vêm

- **A fixture foi montada por script no 5f:** `docs/reports/passo-05f/dados/monta-fixture.js`. A verdade vem das notas e dos lotes; **as marcas, não**: vêm da comparação entre a resposta do recorte e a do Polar inteiro do 5e (`monta-fixture.js:68-76`). Rodá-lo de novo agora pediria as fichas do 5e e voltaria às marcas do 5e.
- **A fonte nova das marcas** é a medição da P3: `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\marcas\marcas.json`, sha256 `eb42afd160d84572d5c5c8aa0c493533f37c443633cfc273e04f46bcf4cab0fe`, o mesmo do `hashes.txt` da P3.
- **O script novo:** `docs/reports/passo-05f2/dados/marca-fixture.js`. Ele:
  - recusa um `marcas.json` com outro hash;
  - confere, chamada a chamada, que a marca de hoje é a que a P3 leu;
  - muda só `artefato_do_recorte`, e confere que todo o resto sai igual;
  - recusa sem gravar se as listas não forem as validadas (saem 3, entram 8, mudam 2, ficam 26) ou se houver `link_falso`.
- **No `monta-fixture.js`**, duas linhas de comentário no cabeçalho dizem que as marcas vêm, desde a 4a, do script novo, e que rodá-lo de novo volta às do 5e. O código dele não mudou.

### 2.2. O grupo e o motivo de cada marca

- **O grupo:** o da marca de hoje; numa marca nova, o `grupo_47` da ficha do 5f (`C:\Users\beatl\librarian-gabaritos\passo-05f\fichas.json`), a mesma regra de `monta-fixture.js:73`. As 8 novas são todas `G1` nas fichas. O G1 é "o limite de candidatas: no inteiro, mais homônimos que o limite; no recorte, cabem" (`docs/reports/documentacao-5f/parada-1.md:30`), e a conta dele no 5f, "E3 2, E8 6", são exatamente estas 8.
- **O motivo:** o motivo do G1 escrito no 5f diz "o arquivo do alvo está fora do recorte" (`monta-fixture.js:56`), que não vale para as 8 novas. Escrevi o motivo pelo padrão:

  | Chamadas | Recorte / inteiro | Motivo |
  |---|---|---|
  | PL-152, 155, 156, 159, 171, 174 | `ambigua` / `lacuna_acima_do_limite_projeto` | o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241) |
  | PL-056, 059 e PL-109 | `candidatos_falsos` / `lacuna_acima_do_limite_fora` | a verdade é de fora do projeto; no recorte há um só homônimo, errado, e sai tracejada sem a verdade; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite (RD-241) |
  | PL-187 | `candidatos_falsos` / `lacuna_acima_do_limite_projeto` | o de hoje, que continua verdadeiro: só a categoria do inteiro mudou |

- **A PL-109 muda de motivo.** O de hoje dizia "no recorte sai lacuna sem candidata", e no v12 o recorte dá `homonym (1)`, tracejada (`parada-3.md`, seção 11.1). O grupo continua `G4`.
- **As justificativas das PL-080, 084 e 092** diziam "O arquivo não é lido (RD-227), e o alvo não está no grafo", o que deixou de valer no v12: o `_sqlalchemy.py` é lido, e as três saem `correta`. **Por decisão do usuário (19/12/2026), cada uma ganha uma nota ao fim, sem apagar nada** (seção 8.3, para a RD-248).

### 2.3. A conferência de que só as marcas mudaram

Fora do script, comparei a fixture nova com a do `HEAD`, tirando `artefato_do_recorte` de cada chamada:

| Conferência | Resultado |
|---|---|
| Tudo fora de `artefato_do_recorte` igual (`projeto`, `fonte`, `selecao` e as 201 chamadas, com a verdade, a `ocorrencia`, a justificativa, o `registro_5e`) | **igual** |
| Chamadas | 201 e 201 |
| Marcas que mudam | 13: PL-056, 059, 080, 084, 092, 109, 152, 155, 156, 159, 171, 174, 187 |
| Marcas | 21 → **26** |
| `occKey` no portão (seção 4) | 201 entradas, 201 distintas, 0 fora, 0 sem identidade, 0 colisões |

O arquivo continua `JSON.stringify(…, null, 2)` com LF, como o `monta-fixture.js` o grava (`:121`); o sha256 passa de `76cd8fe5…` a `eb801b237fa1238637729cef25aa310655918ea5258cc01241026877aeea0cb5` (só as marcas; foi a fixture da rodada do portão) e, com as três notas da seção 8.3, a `54226371f694c98f46a75762c4c1ac74f7aa425bb8d0c195f0da682897ea7ec0`.

### 2.4. O `git diff` da fixture

Copiado de `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\diff-amostra-polar.txt` (sha256 `43fa3d2a…`). É o diff só das marcas; o das três justificativas, que veio depois, está na seção 8.3, e o diff inteiro de agora em `…\p4\diff-amostra-polar-v2.txt` (sha256 `a8883fff…`).

```diff
diff --git a/tools/precisao/fixtures/amostra-polar.json b/tools/precisao/fixtures/amostra-polar.json
index 674e5b4..f69929a 100644
--- a/tools/precisao/fixtures/amostra-polar.json
+++ b/tools/precisao/fixtures/amostra-polar.json
@@ -2487,7 +2487,12 @@
       "certeza": "alta",
       "justificativa": "session: AsyncSession, NewType sobre o AsyncSession do SQLAlchemy (polar/kit/db/postgres.py:28); flush é do SQLAlchemy. A candidata JobQueueManager.flush não roda. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 3 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "candidatos_falsos",
+        "inteiro": "lacuna_acima_do_limite_fora",
+        "motivo": "a verdade é de fora do projeto; no recorte há um só homônimo, errado, e sai tracejada sem a verdade; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -2626,7 +2631,12 @@
       "certeza": "alta",
       "justificativa": "session: AsyncSession, NewType sobre o AsyncSession do SQLAlchemy (polar/kit/db/postgres.py:28); flush é do SQLAlchemy. A candidata JobQueueManager.flush não roda. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 3 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "candidatos_falsos",
+        "inteiro": "lacuna_acima_do_limite_fora",
+        "motivo": "a verdade é de fora do projeto; no recorte há um só homônimo, errado, e sai tracejada sem a verdade; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -3617,12 +3627,7 @@
       "certeza": "alta",
       "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
       "verdade_validada_por": "usuário (15/12/2026, lote 3 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "candidatos_falsos",
-        "inteiro": "ambigua",
-        "motivo": "duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [],
@@ -3821,12 +3826,7 @@
       "certeza": "alta",
       "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/subscription/tasks.py:19), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
       "verdade_validada_por": "usuário (15/12/2026, lote 3 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "candidatos_falsos",
-        "inteiro": "ambigua",
-        "motivo": "duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [],
@@ -4214,12 +4214,7 @@
       "certeza": "alta",
       "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
       "verdade_validada_por": "usuário (15/12/2026, lote 3 do 5f; conferido no fonte)",
-      "artefato_do_recorte": {
-        "grupo": "G1",
-        "recorte": "candidatos_falsos",
-        "inteiro": "ambigua",
-        "motivo": "duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro"
-      },
+      "artefato_do_recorte": null,
       "registro_5e": {
         "mypy": {
           "alvos": [],
@@ -4942,9 +4937,9 @@
       "verdade_validada_por": "usuário (15/12/2026, lote 5 do 5f; conferido no fonte)",
       "artefato_do_recorte": {
         "grupo": "G4",
-        "recorte": "sem_candidato",
-        "inteiro": "candidatos_falsos",
-        "motivo": "a verdade é de fora do projeto; no recorte sai lacuna sem candidata; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite"
+        "recorte": "candidatos_falsos",
+        "inteiro": "lacuna_acima_do_limite_fora",
+        "motivo": "a verdade é de fora do projeto; no recorte há um só homônimo, errado, e sai tracejada sem a verdade; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite (RD-241)"
       },
       "registro_5e": {
         "mypy": {
@@ -6882,7 +6877,12 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; update em polar/subscription/service.py:2156, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7021,7 +7021,12 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7068,7 +7073,12 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; create em polar/subscription/service.py:783, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7203,7 +7213,12 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em tests/subscription/test_service.py:127; list em polar/subscription/service.py:637, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7763,7 +7778,12 @@
       "certeza": "alta",
       "justificativa": "subscription_service é SubscriptionService() (polar/subscription/service.py:5482), importado em polar/subscription/tasks.py:29; cycle em polar/subscription/service.py:1359, sem subclasses. O mypy concorda.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -7900,7 +7920,12 @@
       "certeza": "alta",
       "justificativa": "repository é um OrderRepository (polar/order/tasks.py:411), que herda get_by_id de RepositorySoftDeletionIDMixin; o corpo está em polar/kit/repository/base.py:343, e :322 e :332 são @overload, sem corpo. O mypy dá a primeira @overload.",
       "verdade_validada_por": "usuário (15/12/2026, lote 4 do 5f; conferido no fonte)",
-      "artefato_do_recorte": null,
+      "artefato_do_recorte": {
+        "grupo": "G1",
+        "recorte": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
+        "motivo": "o limite de candidatas: no recorte as homônimas cabem, e sai tracejada com o alvo entre as candidatas; no inteiro passam do limite, e sai lacuna acima do limite, com a verdade no projeto (RD-241)"
+      },
       "registro_5e": {
         "mypy": {
           "alvos": [
@@ -8492,7 +8517,7 @@
       "artefato_do_recorte": {
         "grupo": "G1",
         "recorte": "candidatos_falsos",
-        "inteiro": "ambigua",
+        "inteiro": "lacuna_acima_do_limite_projeto",
         "motivo": "o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro há mais candidatas que o limite, e sai lacuna acima do limite"
       },
       "registro_5e": {
```

## 3. A previsão da P4, escrita antes do portão (item 2) [verificado]

- **O arquivo:** `tools/precisao/previsao-passo-05f2-p4.json`.
- **O sha256:** `0d32057f699f49148e27b8c44155a2099c865d6382df9187621774782eb0d03f`.
- **Quando:** 19/12/2026, às 03:10:50 (-03:00). O portão começou às 03:10:56.
- **A cópia:** `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\previsao\` (o arquivo e o `hash.txt`).
- **O conteúdo:** as chaves `hc`, `rt` e `polar` são as da previsão da P3 (`tools/precisao/previsao-passo-05f2-p3.json`), contra `9db1036a…`: PL-151, 158, 167, 170, 172 e 175 para `ambigua`; PL-076, 077, 079, 081, 083, 085, 087, 088, 090, 091, 093, 094, 136 e 148 para `lacuna_acima_do_limite_fora`; nada no Healthchecks nem no ray tracer. A descrição é a da P4, e a chave `fora_do_portao` (que o portão não lê) diz o que não entra na comparação e o esperado.
- **Não mexi nela depois do resultado.** O hash conferido ao fim é o mesmo.

## 4. O portão (item 3) [verificado]

**O comando:**

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --fontes 4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca --previsao tools/precisao/previsao-passo-05f2-p4.json --saida C:/Users/beatl/librarian-gabaritos/passo-05f2/p4/portao-4a
```

Saída **0**, **APROVADO** contra a linha de base, de 03:10:56 a 03:22:55 (cerca de 12 min, com a compilação). Runs novos na cópia da `.studio` que o portão faz e apaga: Healthchecks `20261219-061100`, ray tracer `20261219-061438`, Polar `20261219-061446`.

### 4.1. O que se esperava e o que saiu

| Esperado (`parada-3.md`, 20.6) | Saiu |
|---|---|
| APROVADO | **APROVADO**, saída 0 |
| Mudam só as 20 | as 20 da previsão, e nenhuma outra (relatório do portão, "Chamadas da amostra que mudaram de categoria") |
| O Polar compara 172 chamadas | 172 (as 180 da `9db1036a…` menos as 8 marcas novas) |
| 86 cheias certas contra 86 | 86 contra 86 (43 `correta` + 43 `fora_certa` nas 172) |
| 0 `link_falso` nos três projetos | 0, 0 e 0, na amostra e nos 26 artefatos |
| Healthchecks e ray tracer sem mudança | nenhuma chamada muda; amostras iguais às da `9db1036a…` (171 e 70) |
| O run novo do Polar com 0 diagnósticos | 0 (a lista `run_novo.polar` de `tools/precisao/diagnosticos-conhecidos.json` é vazia) |
| A edição guardada com exatamente os 7 | `verify-graph` com o código 2, pelos 7 `python_parse_error` da lista, e só por eles |
| Os quatro hashes iguais | o portão: `healthchecks` `cbf718d99cc6…`, `raytracer` `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, inalterados; à mão, depois da rodada: `facts.jsonl` `57a5546d7f89…` |

**Os 26 artefatos:** todos com a categoria de agora igual à da marca no recorte ("igual à marca", na tabela do relatório do portão).

**As `occKey`:** 0 colisões, 0 fora de uma chamada só, 0 sem identidade em todas as fixtures (a repetida `src/world.rs@1163-1189`, RT-24 e RT-52, é a de sempre).

### 4.2. A tabela "Amostra" do relatório do portão

A linha do Polar mostra "(180)" e números que somam 172. [verificado] O número entre parênteses é o tamanho da amostra da linha de base (`tools/precisao/portao.js:455`), e as contagens são as das chamadas comuns aos dois lados (`comparable`, `:456`). É o comportamento de sempre do relatório.

### 4.3. As linhas "link_falso pela regra anterior"

O relatório lista, por exemplo, "PL-057: link_falso pela regra anterior → candidatos_falsos pela de agora". [verificado] É a comparação com as regras congeladas `classifyBefore4` e `classifyBefore40` (`tools/precisao/portao.js:34`, `:88`), que o portão faz desde o passo 4. Não é `link_falso` de agora: as contagens de agora têm 0.

### 4.4. A mesma medição da P3

Entre a P3 e esta rodada, só as marcas mudaram. Conferi contra o `resultado.json` da P3 (`…\p3\portao\resultado.json`):
- as 201 chamadas do Polar com a mesma categoria e a mesma resposta;
- as amostras do Healthchecks e do ray tracer iguais;
- a população, a invariante do `used_by` e os estratos da estimativa iguais nos três projetos.

## 5. A linha de base candidata [verificado]

O portão grava a linha de base como o `resultado.json` sem `quando`, `binario` e `previsao` (`tools/precisao/portao.js:654-657`). Fiz o mesmo, fora do repositório, sem `--gravar-base`: `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\linha-de-base-candidata.json`, sha256 `fefa20eeddd9c7864605603e175a42e58178ce262a951f423e526d7da12f3a14`.

### 5.1. As contagens do Polar

| Polar | correta | link_falso | candidatos_falsos | ambigua | sem_candidato | fora_certa | lacuna_projeto | lacuna_fora | total | cheias certas |
|---|---|---|---|---|---|---|---|---|---|---|
| `9db1036a…` (amostra de 180) | 43 | 0 | 33 | 26 | 35 | 43 | 0 | 0 | 180 | 86 |
| Comparado com a `9db1036a…` (as 172 comuns) | 43 | 0 | 17 | 26 | 29 | 43 | 0 | 14 | 172 | 86 |
| **Candidata (amostra de 175)** | **46** | 0 | **17** | **26** | **29** | 43 | 0 | **14** | **175** | **89** |

Igual, célula a célula, à projeção do `parada-3.md`, seção 20.6. Só na `9db1036a…`: PL-056, 059, 152, 155, 156, 159, 171, 174 (viraram artefato). Só na candidata: PL-080, 084, 092 (`correta`).

O Healthchecks (171: 87 `correta`, 19 `fora_certa`, 15 `candidatos_falsos`, 17 `ambigua`, 33 `sem_candidato`; 106 cheias certas) e o ray tracer (70: 52, 5, 1, 1, 10 e 1 `lacuna_acima_do_limite_projeto`, a RT-25; 57 cheias certas) ficam iguais.

### 5.2. O diff contra a `9db1036a…`

38 diferenças de chave (`C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\diff-linha-de-base.txt`, sha256 `a764b5ce…`). Fora da lista da amostra e dos artefatos do Polar:

| Chave | `9db1036a…` | Candidata | Por quê |
|---|---|---|---|
| `projetos.hc.run_novo` | `20261217-043126` | `20261219-061100` | o run de cada rodada |
| `projetos.rt.run_novo` | `20261217-043615` | `20261219-061438` | o mesmo |
| `projetos.polar.run_novo` | `20261217-043623` | `20261219-061446` | o mesmo |
| `projetos.polar.grafo_novo_igual_ao_de_referencia` e `editions[polar-d2].grafo_novo_igual` | `true` | `false` | o v12: o grafo do run novo não é o da edição guardada (no Healthchecks e no ray tracer já era `false` na `9db1036a…`) |
| `projetos.polar.populacao.total` | 2.501 | 2.971 | a população `obj.metodo()` com os 7 arquivos lidos |
| `…populacao.por_resolution` (e `por_estrato`) | `no_candidate_in_project` 1.066, `unique` 407, `out_of_project` 324, `type` 290, `homonym` 408 | 1.270, 508, 355, 413, 216, e `above_candidate_limit` **203** | o leitor novo (`parada-3.md`, seção 20.5) |
| `projetos.polar.amostra_contagem` | `correta` 43, `candidatos_falsos` 33, `sem_candidato` 35 | 46, 17, 29, e `lacuna_acima_do_limite_fora` 14 | seção 5.1 |
| `projetos.polar.estimativa_populacao` | `correta` 3.131, `candidatos_falsos` 735, `ambigua` 1.027, `sem_candidato` 3.326, `lacuna_fora` nula | 3.190, 438, 1.293, 3.054, 244 | a estimativa por estrato (RD-234), sobre as 17.136 do sorteio |
| `projetos.polar.estimativa_n_lacunas.lacuna_acima_do_limite_fora` | 0 | 14 | o N da amostra ao lado da projeção |
| `projetos.polar.estimativa_estratos` | `chamadas_do_grafo` 17.136 | 18.203; `chamadas_fora_dos_nao_lidos` 17.136; `chamadas_nos_nao_lidos` 1.067; a lista dos 7 | a estimativa só fora dos 7 arquivos (spec, item 5) |
| `projetos.polar.usos.invariante` | `simbolos` 6.637, `simbolos_com_calls` 856, `links` 3.770, `usos_conferidos` 3.770 | 7.067, 951, 3.178, 3.178 | o grafo do v12 (os 7 arquivos lidos; as tracejadas que viraram lacuna acima do limite); sem exceção na invariante |

## 6. O que mudou no repositório até aqui (RD-91) [verificado]

**Em `crates/`: nada.** As fontes continuam `4c04ae7b…`, 249 arquivos.

| Arquivo | Mudança |
|---|---|
| `tools/precisao/fixtures/amostra-polar.json` | as 13 marcas (seção 2) e a nota nas justificativas das PL-080, 084 e 092 (seção 8.3) |
| `tools/precisao/previsao-passo-05f2-p4.json` | novo (seção 3) |
| `tools/precisao/portao.js:499` | uma frase do relatório: "A marca vale para o código do passo 5e" passa a "…do passo 5f2 (o perfil v12 e as categorias da RD-241)". Nenhuma regra muda; a frase do relatório desta rodada já é a nova |
| `docs/reports/passo-05f2/dados/marca-fixture.js` | novo (seções 2.1 e 8.3) |
| `docs/reports/passo-05f/dados/monta-fixture.js` | duas linhas de comentário no cabeçalho (seção 2.1) |
| `docs/reports/passo-05f2/parada-4.md` | este relatório |

Continuam sem rastreio, para o commit desta parada: `docs/reports/passo-05f2/parada-3.md` e `tools/precisao/previsao-passo-05f2-p3.json`. A `linha-de-base.json` **não mudou** (`9db1036a…`).

**As saídas** ficam em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\` (778 KB), com `hashes.txt`:

| Saída | sha256 |
|---|---|
| `portao-4a\relatorio.md` | `5d33ccff…` |
| `portao-4a\resultado.json` | `fcce478c…` |
| `linha-de-base-candidata.json` | `fefa20ee…` |
| `diff-linha-de-base.txt` | `a764b5ce…` |
| `diff-amostra-polar.txt` | `43fa3d2a…` |
| `previsao\previsao-passo-05f2-p4.json` | `0d32057f…` |

## 7. O que o usuário aprova na 4a

1. **O diff das marcas** (seção 2.4), com os motivos novos (seção 2.2), inclusive o motivo da PL-109, e as duas linhas no `monta-fixture.js`.
2. **O diff da linha de base** (seção 5.2).
3. **As contagens** (seções 4.1 e 5.1): 172 comparadas, 86 contra 86, e a candidata com 175, 46 `correta` e 89 cheias certas.
4. **Os quatro hashes** (seções 1 e 4.1).
5. **A frase do `portao.js:499`** (seção 6).

Com a aprovação, a 4b grava a linha de base com `--gravar-base` (a rodada da 4a saiu APROVADO) e roda o portão de novo contra ela, sem previsão.

## 8. Antes da 4b: as perguntas do usuário e a decisão das justificativas

### 8.1. A PL-187: o motivo está certo [verificado]

- **A chamada:** `organization_repository.get_by_id(…)` em `polar/subscription/service.py:3720`, com `organization_repository = OrganizationRepository.from_session(session)` em `:3719`; o `OrganizationRepository` vem de `polar/organization/repository.py` (o import em `polar/subscription/service.py:130`).
- **O alvo:** `OrganizationRepository.get_by_id`, com o corpo em `polar/organization/repository.py:141` (a classe em `:110`; os `@typing.overload` em `:118` e `:129`). O `OrganizationRepository` sobrescreve o `get_by_id` dos mixins. A verdade validada da fixture diz o mesmo.
- **O arquivo do alvo está fora do recorte.** Os `inputs` do `polar-d2` (`.studio/projects/polar-d2/project.json`) são `polar/subscription`, `polar/billing_entry`, `polar/billing_interval`, `polar/order`, `polar/invoice` (com os testes de cada uma), `polar/models`, `polar/kit`, `polar/worker`, `polar/receipt` e `polar/credit_note`. **`polar/organization` não está.**
- **O que fica dentro:** as 6 candidatas do recorte são os `get_by_id` dos mixins, em `polar/kit/repository/base.py:283, 292, 302, 322, 332, 343` (o `linha_de_base.alvos` da fixture; `polar/kit` está no recorte). Nenhuma é a verdade, porque a classe as sobrescreve: tracejada só com homônimos errados, `candidatos_falsos`. No Polar inteiro, com `polar/organization` lido, são 20 candidatas, mais que o limite: `above_candidate_limit (20)` (`marcas.json` da P3), `lacuna_acima_do_limite_projeto`.
- **A diferença com a PL-174:** a verdade dela é `RepositorySoftDeletionIDMixin.get_by_id` em `polar/kit/repository/base.py:343`, dentro do recorte e entre as 3 candidatas dele, e por isso ela sai `ambigua` no recorte e tem o motivo do limite de candidatas, não o do arquivo fora. O motivo da PL-187, "o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro há mais candidatas que o limite, e sai lacuna acima do limite", **continua certo; não proponho mudança.**

### 8.2. A estimativa de `lacuna_acima_do_limite_fora`: ~285 na P3, ~244 na candidata [verificado]

A estimativa soma, por estrato, o tamanho do estrato no sorteio vezes a proporção na amostra, sem os artefatos (`tools/precisao/portao.js:364-373`; os tamanhos em `:381`; E10 e E11 fora). A `lacuna_acima_do_limite_fora` só aparece no E4 e no E7:

| Estrato | Tamanho | P3: contam | P3: `lacuna_fora` | P3: estimativa | Candidata: contam | Candidata: `lacuna_fora` | Candidata: estimativa |
|---|---|---|---|---|---|---|---|
| E4 | 389 | 17 | 12 | 389 × 12/17 = **274,6** | 20 | 12 | 389 × 12/20 = **233,4** |
| E7 | 79 | 15 | 2 | 79 × 2/15 = 10,5 | 15 | 2 | 10,5 |
| Os outros 7 (E1–E3, E5, E6, E8, E9) | | | 0 | 0 | | 0 | 0 |
| **Total** | | | 14 | **285,1 → 285** | | 14 | **243,9 → 244** |

- **A diferença é toda do E4, e vem das 3 que voltam, não das 8 que saem.** Na P3, as PL-080, 084 e 092 (E4) ainda eram artefato e ficavam fora: contavam 17 das 20 sorteadas. Agora voltam como `correta`, e as 12 `lacuna_fora` (PL-076, 077, 079, 081, 083, 085, 087, 088, 090, 091, 093, 094) pesam sobre 20, não sobre 17.
- **As 8 que saem** são do E3 (PL-056 e 059, `candidatos_falsos`; o E3 passa de 20 a 18) e do E8 (PL-152, 155, 156, 159, 171 e 174, `ambigua`; o E8 passa de 25 a 19). Nenhum dos dois estratos tem `lacuna_fora`, e por isso essa fatia não muda por elas; elas mexem em `candidatos_falsos` (450 → 438) e `ambigua` (1.299 → 1.293). As 3 que voltam explicam a `correta` (3.131 → 3.190).
- O N da fatia é 14 nos dois (12 + 2).

### 8.3. A decisão do usuário: a nota nas justificativas das PL-080, 084 e 092 (para a RD-248) [verificado]

**A decisão (usuário, 19/12/2026):** nas PL-080, 084 e 092, acrescentar ao fim da justificativa, sem apagar nada: "(19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)". A verdade, as `occKey` e o resto da fixture não mudam.

**Como foi feito:**
- O `marca-fixture.js` (sha256 `ae8c6445…`) faz isso junto com as marcas, e roda sobre a fixture do `09183e8`, a de antes da 4a (o cabeçalho diz como). Ele confere que, nas três, a P3 deu `correta`, que a justificativa nova é a de antes seguida de um espaço e da nota, e que nenhuma outra chamada tem a nota. Confere também que nada mudou fora das marcas e dessas três justificativas.
- Rodado sobre a fixture do `09183e8`: 0 falhas, as mesmas listas (saem 3, entram 8, mudam 2, 26 marcas). Gravado: sha256 `54226371…`.
- **Conferido por fora do script:** contra a fixture da rodada do portão (`eb801b23…`), só diferem `PL-080.justificativa`, `PL-084.justificativa` e `PL-092.justificativa`.
- Rodado de novo sobre a fixture gravada, ele recusa sem gravar (19 falhas: a marca de hoje não é mais a que a P3 leu, e a nota já está lá).
- **O portão não lê a justificativa nem guarda um hash da fixture** (nenhum uso de `justificativa` em `tools/precisao/*.js` fora do texto da regra): a rodada da 4a continua valendo. A rodada do `--gravar-base` na 4b roda sobre esta fixture.

**O diff das três justificativas:**

```diff
@@ -3618 +3628 @@ (PL-080)
-      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
+      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). (19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)",
@@ -3822 +3827 @@ (PL-084)
-      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/subscription/tasks.py:19), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
+      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/subscription/tasks.py:19), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). (19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)",
@@ -4215 +4215 @@ (PL-092)
-      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod).",
+      "justificativa": "`from polar.worker import SQLAlchemyMiddleware` (polar/order/tasks.py:26), reexportado de polar/worker/_sqlalchemy.py; o classmethod get em :106-107. O arquivo não é lido (RD-227), e o alvo não está no grafo. O mypy não dá alvo (classmethod). (19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)",
```

**Para a sessão transcrever como RD-248** (proposta de texto, no formato das vizinhas; a validação é do usuário):

> ## RD-248
>
> **As justificativas das PL-080, 084 e 092 da `amostra-polar.json` ganham uma nota datada ao fim, sem apagar nada (usuário, 19/12/2026: passo 5f2, Parada 4a).**
>
> - **A nota:** "(19/12/2026, 5f2: desde o perfil v12 o arquivo é lido, e a chamada sai correta.)".
> - **Por quê:** as três diziam "O arquivo não é lido (RD-227), e o alvo não está no grafo". No v12, o `polar/worker/_sqlalchemy.py` é lido, e as três saem `correta`; deixaram de ser artefato do recorte.
> - **A verdade, as `occKey`, as marcas e o resto da fixture não mudam.** O portão não lê a justificativa. A nota é escrita e conferida pelo `docs/reports/passo-05f2/dados/marca-fixture.js`.
>
> **Onde entra no repositório:** `tools/precisao/fixtures/amostra-polar.json`; `docs/reports/passo-05f2/dados/marca-fixture.js`; `docs/reports/passo-05f2/parada-4.md`, seção 8.3.

### 8.4. Para a 4b, item 7 (registrado)

A spec do 5g não existe. A lista para o 5g vai para a linha do 5g no `docs/plano/PLANO.md`, junto das notas "Para a spec", e o `00-estado.md` fica só com uma linha apontando para ela.

# Parada 4b: a linha de base, o portão de novo, as baterias, as RD e a documentação

Aprovação do usuário (19/12/2026), antes da 4b: as respostas 1 e 2 da seção 8, a nota nas três justificativas (fixture `54226371…`), o `marca-fixture.js` ajustado e o texto da RD-248, com a linha "Recusadas" que o usuário deu.

## 9. A linha de base gravada e o portão de novo (item 4) [verificado]

### 9.1. A primeira rodada do `--gravar-base` caiu sem gravar nada

- **O comando**, das 14:37:31 às 14:50:05: o da seção 4 com `--gravar-base` **sem o caminho do arquivo** (`… --previsao tools/precisao/previsao-passo-05f2-p4.json --gravar-base --saida …\p4\portao-4b-gravar`). O `portao.js` pede `--gravar-base <arquivo>` (`tools/precisao/portao.js:7`); sem ele, o valor fica `true`, e o `fs.writeFileSync(path.resolve(opt['gravar-base']), …)` (`:658`) cai com "The "paths[0]" argument must be of type string. Received type boolean (true)". Saída **2**. O erro foi meu, no comando.
- **Onde caiu:** depois de medir e de gravar o `resultado.json` e o `relatorio.md` (`:651-654`, às 14:50:04), e antes de escrever a linha de base. O relatório dessa rodada diz **APROVADO** contra a `9db1036a…`, e o `resultado.json` dela, sem `quando`, `binario` e `previsao`, só difere da candidata `fefa20ee…` nos três `run_novo` (Healthchecks `20261219-173749`, ray tracer `20261219-174130`, Polar `20261219-174139`).
- **A linha de base não mudou:** o sha256 de `tools/precisao/linha-de-base.json`, logo depois da rodada, era `9db1036aadbfa15a9cb9e5fc02101d00b32bf21fe42a56b204ab6bb6e7b78f51`, o de antes. Nada foi revertido, porque nada foi escrito.
- **A cópia da `.studio` no `%TEMP%`:** o portão copia os projetos para `%TEMP%\librarian-precisao-XXXXXX` (`tools/precisao/lib.js:74`) e apaga a pasta no `finally` do `withStudio` (`:181-189`), antes de voltar ao `main`. A queda foi depois disso. Em `%TEMP%`, **nenhuma pasta `librarian-precisao-*` é da janela das 14:37 às 14:50**: as seis que existem agora são de 15:15 em diante, das baterias (seção 10), que estavam rodando quando listei. O `find` de tudo o que mudou no topo do `%TEMP%` naquela janela só acha a pasta `librarian-copies`.
- **A pasta `librarian-copies`** ganhou 51 pastas `project-14284-*` às 14:42. [leitura] São do `cargo test`, que rodei em paralelo com essa rodada (seção 12): é a cópia de trabalho do Medir (`crates/librarian-studio/src/execution.rs:605`), que não tem rota desde o passo 1 (RD-81), e por isso o studio que o portão sobe não a cria. O padrão é o mesmo das `project-11360-*` de 18/12, do `cargo test` da P2. Ficam na lista das pastas temporárias, para a decisão do usuário depois do CI.
- **Os quatro hashes da `.studio`**, registrados pelo próprio portão antes e depois da medição (`studio_original` do `resultado.json` dessa rodada) e, o `facts.jsonl`, à mão, logo depois:

  | O que | Antes | Depois |
  |---|---|---|
  | `healthchecks` | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` | igual |
  | `raytracer` | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` | igual |
  | `polar-d2` | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` | igual |
  | `facts.jsonl` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` | igual |

- As saídas ficam em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\portao-4b-gravar\` e no `portao-4b-gravar.log`.

### 9.2. A rodada que gravou

- **O comando**, das 14:50:44 às 15:02:57 (cerca de 12 min):

  ```
  node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --fontes 4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca --previsao tools/precisao/previsao-passo-05f2-p4.json --gravar-base tools/precisao/linha-de-base.json --saida C:/Users/beatl/librarian-gabaritos/passo-05f2/p4/portao-4b-gravar-2
  ```

- Saída **0**, **APROVADO** contra a `9db1036a…`, com a previsão da P4: as mesmas 20, e nenhuma outra. Runs novos: Healthchecks `20261219-175058`, ray tracer `20261219-175436`, Polar `20261219-175445`.
- **A linha de base gravada:** `tools/precisao/linha-de-base.json`, sha256 **`f520fce74e8122aaf7be60e89d43bce6b4479461b82c39cabb9291606e4e4d8d`**.
- **Contra a candidata `fefa20ee…` (seção 5), só os ids dos runs:**

  ```
  .projetos.hc.run_novo:    "20261219-061100" -> "20261219-175058"
  .projetos.rt.run_novo:    "20261219-061438" -> "20261219-175436"
  .projetos.polar.run_novo: "20261219-061446" -> "20261219-175445"
  ```

  Nenhuma outra chave difere. O diff contra a `9db1036a…` é, por isso, o da seção 5.2 com esses três ids no lugar (o `git diff` em `…\p4\diff-linha-de-base-gravada.txt`).
- No Polar: amostra de 175, `correta` 46, `fora_certa` 43, `candidatos_falsos` 17, `ambigua` 26, `sem_candidato` 29, `lacuna_acima_do_limite_fora` 14; 89 cheias certas; 0 `link_falso`.
- Os quatro hashes iguais (o portão: `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…`, `inalterado: true`; à mão: `facts.jsonl` `57a5546d…`).

### 9.3. O portão contra a linha de base nova, sem previsão

- **O comando**, das 15:03:14 às 15:15:14 (**720 s**): `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --fontes 4c04ae7b… --saida …\p4\portao-4b-sem-previsao`.
- Saída **0**, **APROVADO**. "Chamadas da amostra que mudaram de categoria: Nenhuma." 0 `link_falso` nos três projetos. Runs novos: `20261219-180317`, `20261219-180654`, `20261219-180703`.
- Os quatro hashes iguais (o portão, `inalterado: true`; à mão, `facts.jsonl` `57a5546d…`). A linha de base continua `f520fce7…`.

## 10. As 10 baterias de tela (item 5) [verificado]

Uma por vez, `node tools/precisao/telas.js --so <nome> --saida …\p4\baterias\<nome>`, uma rodada cada, de 15:15 às 15:31, com o binário de `target/release` das fontes `4c04ae7b…`. **As 10 passam: 945 verificações, 0 falhas, 0 novas tentativas por CDN**, o mesmo total do 5e (`docs/reports/passo-05e/parada-2.md`, seção 10).

| Bateria | Verificações | Falham | Novas tentativas | Tempo |
|---|---|---|---|---|
| 2.1 | 51 | 0 | 0 | 24 s |
| 2.2 | 56 | 0 | 0 | 32 s |
| 2.3 | 84 | 0 | 0 | 38 s |
| 2.3b | 102 | 0 | 0 | 55 s |
| 2.4a | 88 | 0 | 0 | 38 s |
| 2.4c | 193 | 0 | 0 | 255 s |
| 2.4d-0 | 240 | 0 | 0 | 269 s |
| 2.4d | 71 | 0 | 0 | 54 s |
| g3 | 14 | 0 | 0 | 4 s |
| tela-estado | 46 (a parte B pulada, "sem servidor em 8841", como deve) | 0 | 0 | 7 s |

- **Os quatro hashes da `.studio` original**, depois das 10: `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…` (`hashProject`) e `facts.jsonl` `57a5546d…`.
- **As cópias que sobraram no `%TEMP%`:** 8 pastas `librarian-precisao-*`, de 15:15 a 15:27, cerca de 2,7 GB (duas de 183 MB, seis de 384 MB). O `withStudio` tenta apagar a cópia e engole a falha "the studio may still hold a file on Windows" (`tools/precisao/lib.js:188`). Não apaguei nada: entram na lista das pastas temporárias, para a decisão do usuário depois do CI.
- As saídas e os logs em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\baterias\`.

## 11. As RD-247 e RD-248 (item 6) [verificado]

- **Transcritas em `docs/plano/decisoes.md`**, depois da RD-246 e antes de "Notas para as specs", no formato das vizinhas: o título em negrito numa linha própria, a lista, "Recusadas" e "Onde entra no repositório". A RD-247 é o texto do usuário, sem mudança de palavras. A RD-248 é o texto da seção 8.3, com a linha "Recusadas" que o usuário deu na aprovação.
- **A contagem passa a "RD-1 a RD-248"** em três lugares: o título do `decisoes.md` (`:1`), o `00-estado.md` (`:8`, "Decisões: 248") e o `CLAUDE.md:3`.
- **A linha "Estado" do `decisoes.md` (`:3`)**, que lista de onde vem cada RD, parava na RD-243: a P2 do 5f2 não acrescentou as RD-244 a RD-246. Acrescentei "RD-244 a RD-246 na Parada 2b do passo 5f2, 18/12/2026; RD-247, da Parada 3, e RD-248, da Parada 4a, no fechamento do passo 5f2, 19/12/2026". Nenhuma RD antiga mudou: no diff do `decisoes.md`, as únicas linhas removidas são o título e essa linha "Estado".

## 12. A documentação e os testes (itens 7 e 8) [verificado]

### 12.1. O que mudou em cada arquivo

| Arquivo | O que mudou |
|---|---|
| `docs/plano/00-estado.md` | `:3`, a data e o 5f2 fechado; `:8`, decisões 248; um item novo, "Passo 5f2: fechado em 19/12/2026" (a P2 com o CI do run 123, a P3, a P4, as conferências e a RD-247); "Próximo trabalho": o 5g, com uma linha apontando para a entrada no PLANO; "Para acompanhar": os arquivos não lidos e o CRLF passam a "resolvido no passo 5f2"; o item do lambda com a contagem zero, o script e a RD-247; o item do `super()` com as 69 das 88 sem alvo, dito que a divisão é do mypy; "Congelado": o Ruff "entrou" no 5f2; "Dados fora do Git": as saídas da P3 e da P4 |
| `docs/plano/PLANO.md` | a linha do 5f2, "Feito em 19/12/2026"; **a linha do 5g, com a entrada do 5f2 para a spec** (os 8 artefatos novos, as duas que mudaram, a regra de medir o ganho pelo total real, 374, e não pela projeção, a divisão 14 / 272 / 88 dita como do mypy, e as propostas da seção 15 do `parada-3.md`); a nota do "Congelado": o Ruff "entrou" no 5f2 |
| `docs/plano/spec-05f2-leitor-python.md` | `:3`, "Passo fechado em 19/12/2026", como a spec-01 foi marcada |
| `README.md` e `README.pt-BR.md` | o diagrama dos leitores; uma linha do 5f2 na tabela dos passos, "done"/"feito"; "Depois do passo 8": sai o leitor novo, fica a reescrita do extrator; o limite da sintaxe do Python, reescrito para o v12 (o que o leitor do Ruff lê, a t-string e o default de parâmetro de tipo recusados, o motivo do arquivo não lido que continua até o 5g, os perfis v1 a v11 com o leitor antigo); "Tecnologias", os dois leitores |
| `crates/librarian-ingest/README.md` | "Há doze perfis", o v12 como atual; a tabela com o v9, o v10, o v11 e o v12; a descoberta "do v8 ao v12" (a lista de pastas é a mesma, `extractors/mod.rs:479-482` e `:517-520`); o leitor do Python e os limites da sintaxe |
| `tools/precisao/README.md` | `--previsao` com as previsões da P3 e da P4; o Polar com 175 que contam; os 26 artefatos; o grafo do run v12, 243 MB; a `amostra-polar.json` com as marcas do 5f2, o `marca-fixture.js` e a RD-248; a `linha-de-base.json` da P4 |
| `CLAUDE.md` | `:3`, RD-248; `:44`, as fontes `4c04ae7b…` (249 arquivos), desde a P2 do 5f2; `:48`, os 26 artefatos, as duas listas de diagnósticos e a rodada da P4; `:50`, os testes da P4 e da P2; `:61`, o Ruff "entrou" no 5f2 |

### 12.2. A busca por texto: o que mais achei e o que ela não pega

**A busca:** `git grep` nos `.md` fora de `docs/historico/`, `docs/reports/` e dos `.md` antigos que não são fonte, por `rustpython`, `perfil v11`, `perfil atual`, `Ruff`, `ruff_python`, `3.12`, `21 artefatos`, `180 do Polar` e `224 MB`.

**Achados além da lista do item 8, corrigidos:**
- `docs/plano/PLANO.md:68` e `docs/plano/00-estado.md:217`: o parser do Ruff "entra" no 5f2 passa a "entrou".
- `README.md` e `README.pt-BR.md`: não havia linha do 5f2 na tabela dos passos, e o "Depois do passo 8" ainda trazia o leitor novo e a medição da RD-237.
- `tools/precisao/README.md:22, :39, :43, :50, :135, :143`: as previsões, os 175 e os 26, o tamanho do grafo, a fixture e a linha de base. As linhas `:45, :71-72, :78, :112, :127` da spec já tinham sido atualizadas na P1 e na P2 (as categorias e as duas listas de diagnósticos); conferi e não mudei.

**Achados que não mudei, e por quê:**
- `STUDIO.md:1273` ("sintaxe acima de cerca do 3.12"): `.md` antigo, que não é fonte (RD-6); a limpeza é depois do passo 8 (RD-91).
- `docs/plano/classificacao.md:24, :220, :233` (o `rustpython-parser` como leitor e o que ele recusa): é a classificação copiada para `docs/plano/` (RD-59), um retrato de 30/11/2026, não um estado que se atualize.
- `docs/plano/spec-05f-verdade-do-polar.md:122, :127, :177`: spec de um passo fechado; o que ela diz era verdade no 5f.
- `crates/librarian-ingest/SEARCH.md:375` ("`type X = ...` do Python 3.12 não é lido"): o tradutor escreve o `type X = …` na árvore antiga (`crates/librarian-ingest/src/extractors/tradutor.rs:184`), mas **não conferi** se a regra ou o extrator passam a lê-lo; a frase fala da regra, que não mudou. Fica como estava. [leitura]

**O que a busca não pega:** uma menção com outras palavras ("o leitor de hoje", "o parser", "o Python novo", "o perfil mais recente"); números que mudaram escritos de outro jeito (por extenso, ou "cento e oitenta"); `.md` fora da busca (`docs/reports/`, `docs/historico/` e os antigos, que são histórico); comentários no código e textos de teste; e as páginas do front.

### 12.3. Os testes

`cargo test --workspace --locked`: saída 0; **582 passam, 0 falham, 1 ignorado**, como na P2 (o log em `…\p4\cargo-test.log`). Rodei em paralelo com a primeira rodada do `--gravar-base`, que não depende do `target/debug`.

### 12.4. As fontes

`4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, **249 arquivos**, recalculadas depois de todas as mudanças desta parada (o `crates/librarian-ingest/README.md` é `.md`, e o `sourceHash` não o conta).

## 13. O que mudou em cada crate (RD-91) [verificado]

- **Em `crates/`, nenhuma linha de código.** Só o `crates/librarian-ingest/README.md` (documentação). As fontes continuam `4c04ae7b…`.
- **Fora de `crates/`:** `tools/precisao/` (a fixture, a linha de base, a previsão da P4, a frase do `portao.js:499` e o README); `docs/plano/` (`decisoes.md`, `00-estado.md`, `PLANO.md` e a spec-05f2); os dois READMEs da raiz e o `CLAUDE.md`; em `docs/reports/`, este relatório, o `parada-3.md`, o `marca-fixture.js` e as duas linhas do `monta-fixture.js`; e a previsão da P3.

## 14. A proposta de commit (item 8)

**Os arquivos** (18):

- `tools/precisao/fixtures/amostra-polar.json`
- `tools/precisao/linha-de-base.json`
- `tools/precisao/portao.js`
- `tools/precisao/README.md`
- `tools/precisao/previsao-passo-05f2-p3.json` (novo)
- `tools/precisao/previsao-passo-05f2-p4.json` (novo)
- `docs/reports/passo-05f2/parada-3.md` (novo)
- `docs/reports/passo-05f2/parada-4.md` (novo)
- `docs/reports/passo-05f2/dados/marca-fixture.js` (novo)
- `docs/reports/passo-05f/dados/monta-fixture.js`
- `docs/plano/decisoes.md`
- `docs/plano/00-estado.md`
- `docs/plano/PLANO.md`
- `docs/plano/spec-05f2-leitor-python.md`
- `README.md`
- `README.pt-BR.md`
- `crates/librarian-ingest/README.md`
- `CLAUDE.md`

**A mensagem** (em português, sem acentos, sem coautoria):

```
tools: passo 5f2, P4: as marcas do v12, a linha de base regravada e o fechamento

- amostra-polar.json: 26 marcas de artefato (sairam PL-080, 084 e 092;
  entraram PL-056, 059, 152, 155, 156, 159, 171 e 174; mudaram PL-109 e
  PL-187) e a nota da RD-248 nas justificativas das PL-080, 084 e 092,
  pelo marca-fixture.js; a verdade e as occKey nao mudam
- linha-de-base.json regravada com a aprovacao do usuario (f520fce7...):
  portao APROVADO com a previsao da P4 (so as 20 do Polar) e depois sem
  previsao, sem mudanca de categoria; 0 link_falso nos tres projetos
- as previsoes da P3 e da P4 e os relatorios das Paradas 3 e 4
- RD-247 e RD-248; 00-estado, PLANO (a entrada do 5g), spec-05f2 fechada,
  READMEs, README do librarian-ingest e CLAUDE.md
- nenhuma linha de codigo em crates/ (fontes 4c04ae7b..., 249 arquivos)
```

Depois do "validado": o commit; o push só quando o usuário pedir; depois do push, o CI do commit em Ubuntu e em Windows (RD-120), com o run neste relatório; com o CI verde, a lista das pastas temporárias com o tamanho de cada uma, sem apagar nada sem a confirmação do usuário, pasta por pasta.

## 15. Os três ajustes do usuário antes do commit (19/12/2026)

"Validado" pelo usuário em 19/12/2026, com três ajustes antes do commit.

### 15.1. Os perfis v9, v10 e v11 no `crates/librarian-ingest/README.md`: a fonte de cada linha [verificado]

Cada descrição conferida contra o comentário da constante no `crates/librarian-ingest/src/lib.rs` e contra o registro do perfil no `crates/librarian-ingest/src/extractors/mod.rs`. **As quatro conferem; nenhuma linha saiu.** Na do v11 faltava a RD-16, que o comentário cita: acrescentei.

| Linha do README | O que diz | Fonte |
|---|---|---|
| `:37`, v9 | a regra que deu cada tipo do receptor (`type_rule`), nas duas linguagens; no Python, o tipo do receptor e a classe como candidata de uma chamada de método; passo 2.3a | `lib.rs:54-55` ("Step 2.3a: v8 plus the rule that gave each receiver_type (`type_rule`), in Rust and Python; Python records receiver_type and a class as a candidate of a method call"); Rust e Python em `extractors/mod.rs:581` |
| `:38`, v10 | a identidade de cada símbolo e de cada ocorrência; passo 3, RD-106 a RD-114; edition no formato 2 | `lib.rs:58-59` ("Step 3: v9 plus the identity of each symbol and occurrence (RD-106 to RD-114). Its editions are schema version 2"); `lib.rs:26-27` (o formato 2 é o do v10); Rust e Python em `extractors/mod.rs:596` |
| `:39`, v11 | a marca de teste pelo lugar, com o critério, e no Python o símbolo de módulo dono do que nenhuma declaração contém; passo 4, RD-16, RD-126, RD-131; edition no formato 3 | `lib.rs:62-64` ("Step 4: v10 plus the test mark by place, with the criterion that marked each symbol (RD-16, RD-131), and a Python module symbol owning what no declaration holds (RD-126). Its editions are schema version 3"); Rust e Python em `extractors/mod.rs:611` |
| `:40`, v12 | o Python pelo `ruff_python_parser` 0.0.24, por um tradutor que escreve a árvore de antes; a anotação em texto ainda pelo `rustpython-parser`; t-string e default de parâmetro de tipo recusados com diagnóstico; o Rust como no v11; formato 3; a versão do grafo do v11 | `lib.rs:67-71` (o comentário e a identidade, que cita os dois leitores); o diagnóstico `python_construct_not_supported` em `extractors/python.rs:791`; `graph_version: "rust-python-syntax-graph-v8"` no V11 e no V12 (`extractors/mod.rs:614` e `:628`; RD-244) |

O diff:

```diff
--- a/crates/librarian-ingest/README.md (antes da seção 15)
+++ b/crates/librarian-ingest/README.md
@@ -36,7 +36,7 @@
 | v8 | Rust e Python | Em Rust, o tipo escrito da base de um acesso ou de uma escrita de campo |
 | v9 | Rust e Python | A regra que deu cada tipo do receptor (`type_rule`), nas duas linguagens; no Python, o tipo do receptor e a classe como candidata de uma chamada de método (passo 2.3a) |
 | v10 | Rust e Python | A identidade de cada símbolo e de cada ocorrência (passo 3, RD-106 a RD-114); edition no formato 2 |
-| v11 | Rust e Python | A marca de teste pelo lugar, com o critério, e no Python o símbolo de módulo dono do que nenhuma declaração contém (passo 4, RD-126, RD-131); edition no formato 3 |
+| v11 | Rust e Python | A marca de teste pelo lugar, com o critério, e no Python o símbolo de módulo dono do que nenhuma declaração contém (passo 4, RD-16, RD-126, RD-131); edition no formato 3 |
 | v12 | Rust e Python | **Atual.** O Python lido pelo `ruff_python_parser` 0.0.24, por um tradutor que escreve a árvore de antes; a anotação escrita como texto ainda é lida pelo `rustpython-parser`; o arquivo com t-string ou com default num parâmetro de tipo é recusado com diagnóstico; o Rust como no v11 (passo 5f2, RD-238 a RD-240, RD-245); edition no formato 3 e a versão do grafo do v11 (RD-244) |
 
 Na descoberta, do v8 ao v12, o perfil ignora as pastas `.git`, `.hg`, `.svn`, `.venv`, `venv`, `.tox`, `.nox`, `__pycache__`, `.mypy_cache`, `.pytest_cache`, `.ruff_cache`, `site-packages`, `node_modules`, `target` e `.studio`.
```

### 15.2. "Para acompanhar" no `00-estado.md`

- **"A lacuna acima do limite no portão":** "o efeito delas com as categorias novas é medido na P3" passa ao resultado. No v12, as 3 `SQLAlchemyMiddleware.get()` (PL-080, 084 e 092) saem `correta` no recorte e no inteiro (`parada-3.md`, seção 11.1: `correta / correta`, "o leitor lê `_sqlalchemy.py`, e o tipo decide nos dois (`type (9)` e `type (232)`)").
- **"Os diagnósticos conhecidos do portão":** o parser do Ruff sai dos passos futuros; o texto diz que ele já entrou no 5f2.

### 15.3. "Dados fora do Git" no `00-estado.md`

- **A `medicao-237\`** deixa de ser "até o 5f2 fechar" e entra na lista das pastas temporárias.
- **As 8 `librarian-precisao-*`** que as baterias deixaram no `%TEMP%` entram na mesma lista, no item do passo 5f2.

O diff das seções 15.2 e 15.3:

```diff
--- a/docs/plano/00-estado.md (antes da seção 15)
+++ b/docs/plano/00-estado.md
@@ -205,10 +205,10 @@
 - **A citação que não sai numa anotação em texto composta** (a mesma seção): `"Foo"` gera a citação da classe, `"Foo | None"` não gera, e nada avisa (`crates/librarian-ingest/src/extractors/python.rs:1040-1045` no `1bfd9d9`; `:1064-1070` depois da P2 do 5f2). São 104 no recorte do Polar e 159 no inteiro. O tipo é lido; falta só a citação. É de hoje, continua depois do 5f2 e precisa de um passo que o trate; qual, não foi decidido. Desde a P2 do 5f2, está escrito nos limites do manifesto do v12 (RD-245); o limite escrito não o resolve.
 - **O arquivo com t-string ou com default de parâmetro de tipo é recusado inteiro** (passo 5f2, item 4 da spec; RD-245): com ou sem chamada no default, o perfil v12 não lê o arquivo, e sai o diagnóstico `python_construct_not_supported` com a construção e a linha (`crates/librarian-ingest/src/extractors/tradutor.rs:139` e `:263`). Nos três projetos do portão, nenhum caso. Está escrito nos limites do manifesto do v12 (RD-245); o limite escrito não o resolve: aceitar a construção pede guardá-la na árvore de hoje, ou um aviso novo no contrato.
 - **A chamada no default de um parâmetro de lambda** (RD-246, RD-247): em `lambda a=f(1): …`, a chamada `f(1)` não vira ocorrência, sem aviso, no v11 e no v12 (limite do extrator, não do leitor; `crates/librarian-ingest/src/extractors/tradutor/tests.rs:122`, `EXTRACTOR_GAPS`). **A contagem (19/12/2026, P3 do 5f2): 0 no Healthchecks (657 `.py`), 0 no Polar inteiro (2.444 `.py`) e 0 no ray tracer (sem `.py`)**, com o `ast.parse` do CPython 3.14.10 sobre o `git ls-files` da raiz (o script em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\scripts\lambda_default.py`; `docs/reports/passo-05f2/parada-3.md`, seção 13). O método não pega código em string, `exec` ou templates, arquivos não rastreados, `.pyi` nem outras extensões. Fica como limite acompanhado, sem passo próprio e sem linha nos limites do manifesto (RD-247). **A contagem é refeita sempre que um projeto novo entrar no portão;** se der casos, a decisão volta ao usuário.
-- **A lacuna acima do limite no portão** (passo 5f, `docs/reports/passo-05f/parada-6.md`, seção 6): o `classify` dá `ambigua` a uma lacuna `ABOVE_CANDIDATE_LIMIT` cuja verdade é do projeto, mesmo que a verdade nem esteja no grafo (`tools/precisao/portao.js:74`). São as 3 `SQLAlchemyMiddleware.get()` no Polar inteiro. **A regra resolvida na P1 do 5f2** (`2c1ba95`), com duas categorias próprias (RD-241); na P1, só a RT-25 mudou. As 3 `SQLAlchemyMiddleware.get()` são do Polar inteiro, fora do portão (no recorte, as três são tracejadas hoje; `docs/reports/passo-05f2/parada-1.md`, seção 7.2), e o efeito delas com as categorias novas é medido na P3 (spec-05f2, item 6).
+- **A lacuna acima do limite no portão** (passo 5f, `docs/reports/passo-05f/parada-6.md`, seção 6): o `classify` dá `ambigua` a uma lacuna `ABOVE_CANDIDATE_LIMIT` cuja verdade é do projeto, mesmo que a verdade nem esteja no grafo (`tools/precisao/portao.js:74`). São as 3 `SQLAlchemyMiddleware.get()` no Polar inteiro. **A regra resolvida na P1 do 5f2** (`2c1ba95`), com duas categorias próprias (RD-241); na P1, só a RT-25 mudou. As 3 `SQLAlchemyMiddleware.get()` (PL-080, 084 e 092): **no v12, saem `correta` no recorte e no inteiro** (o leitor lê o `polar/worker/_sqlalchemy.py`, e o tipo decide nos dois; `docs/reports/passo-05f2/parada-3.md`, seção 11.1); deixaram de ser artefato do recorte na P4.
 - **As `@overload` como candidatas separadas** (passo 5f): o Librarian lista cada declaração `@overload` e a definição com corpo como candidatas distintas da mesma função (PL-174, o `get_by_id` de `polar/kit/repository/base.py`).
 - **O `cls(…)` de um `@classmethod`** (passo 5f): o Librarian não o liga à classe em volta, e sai lacuna (`polar/models/billing_entry.py:151`; PL-117).
-- **Os diagnósticos conhecidos do portão** (RD-236): quando um passo mudar o que o leitor de Python lê (o 5g, o parser do Ruff), a lista muda junto, com previsão; no 5f2, a lista vira duas: a edição guardada com os 7, o run novo com 0 (RD-240).
+- **Os diagnósticos conhecidos do portão** (RD-236): quando um passo mudar o que o leitor de Python lê (o 5g, por exemplo), a lista muda junto, com previsão. O parser do Ruff já entrou, no 5f2, e com ele a lista virou duas: a edição guardada com os 7, o run novo com 0 (RD-240).
 - **O `super()` antes do limite de candidatas** (RD-222): no Polar inteiro, as 4 `super().__init__` de pai de fora (o `APIRoute`) saem lacuna `ABOVE_CANDIDATE_LIMIT` (880 `__init__`), porque o limite decide antes da cadeia; era assim antes do 5e, e a lacuna não afirma nada falso. Olhar a cadeia antes do limite quando o receptor é `super()`.
   - **No recorte, com o v12** (P3 do 5f2; `docs/reports/passo-05f2/parada-3.md`, seção 20.5): das 374 lacunas acima do limite, **88 ficam sem alvo pelo mypy, e 69 delas são `super().…(…)`** (47 fora dos 7 arquivos, 22 neles). O mypy as marca sem referência, e a régua não diz se o método da base é do projeto ou de fora. A divisão das 374 (14 do projeto, 272 de fora, 88 sem alvo) é do mypy, não da verdade validada.
 
@@ -234,8 +234,8 @@
 - Backup do passo 0 em `C:\Users\beatl\librarian-backups\2026-11-30\` (a `.studio` e o gabarito do 2.4e; manifestos e `LEIAME.txt` ao lado). **O `librarian-gabaritos.manifesto.txt` já não bate inteiro:** as três compilações (`rt-copia-target`, `rt-target`, `rs-sonda-target`) saíram na limpeza; as outras cinco pastas ficaram.
 - O gabarito do 2.4e em `C:\Users\beatl\librarian-gabaritos\saida`, com a cópia instrumentada (`rt-copia`), o `venv-hc` e as sondas ao lado; a saída da rodada do passo 0, com o índice SCIP, em `C:\Users\beatl\librarian-gabaritos\passo-00\saida\`.
 - **Documentação 5d e passo 5d:** as medições em `C:\Users\beatl\librarian-gabaritos\documentacao-5d\` (16 arquivos) e `C:\Users\beatl\librarian-gabaritos\passo-05d\` (18 arquivos), 0,16 GB cada, com `LEIAME.txt` e os hashes; movidas do `%TEMP%` na limpeza de disco. As cópias compiladas, os logs e os scripts ficaram em `C:\Users\beatl\AppData\Local\Temp\claude\s\` (`505502695141\scratchpad\5d\` e `671487535244\scratchpad\5d\`): uma limpeza do `%TEMP%` os perde.
-- **Passo 5f2:** as saídas da P3 (o ensaio: os portões, as marcas, as respostas da seção 20, os scripts, inclusive o da contagem da RD-247) em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\` e as da P4 (os portões, a previsão, a linha de base candidata e os diffs, com `hashes.txt`) em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\`. As cópias da `.studio` e as pastas grandes da P3 ficam até a decisão do usuário, pasta por pasta, depois do CI verde da P4 (`docs/reports/passo-05f2/parada-4.md`).
-- **A medição da RD-237:** o projeto de teste, a cópia do extrator com o tradutor, o `cargo-home` isolado, os scripts e as saídas em `C:\Users\beatl\librarian-gabaritos\medicao-237\` (1,9 GB, com `LEIAME.txt`). **Fica até o 5f2 fechar:** o `tradutor.rs` e as construções são o ponto de partida dele.
+- **Passo 5f2:** as saídas da P3 (o ensaio: os portões, as marcas, as respostas da seção 20, os scripts, inclusive o da contagem da RD-247) em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\` e as da P4 (os portões, a previsão, a linha de base candidata e os diffs, com `hashes.txt`) em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p4\`. As cópias da `.studio` e as pastas grandes da P3 ficam até a decisão do usuário, pasta por pasta, depois do CI verde da P4 (`docs/reports/passo-05f2/parada-4.md`). **Também na lista das pastas temporárias:** as 8 cópias `librarian-precisao-*` que as baterias da P4 deixaram em `%TEMP%` (19/12/2026, 15:15 a 15:27, cerca de 2,7 GB; o `withStudio` não consegue apagá-las no Windows, `tools/precisao/lib.js:188`).
+- **A medição da RD-237:** o projeto de teste, a cópia do extrator com o tradutor, o `cargo-home` isolado, os scripts e as saídas em `C:\Users\beatl\librarian-gabaritos\medicao-237\` (1,9 GB, com `LEIAME.txt`). Era o ponto de partida do `tradutor.rs` e das construções do 5f2; **com o 5f2 fechado, entra na lista das pastas temporárias** (`docs/reports/passo-05f2/parada-4.md`), e a decisão de apagar é do usuário, pasta por pasta.
 - Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, Polar em `d15f7e7`, congelados.
 
 ## Notas
```

## 16. O commit, o push e o CI (19/12/2026) [verificado]

- **O commit:** `fec90638cba370bec4011287913323587bbb06c3` (`tools: passo 5f2, P4: as marcas do v12, a linha de base regravada e o fechamento`), sem coautoria; os 18 arquivos da seção 14 (1.969 linhas acrescentadas, 260 removidas). Depois do commit, a árvore limpa e as fontes `4c04ae7b…` (249 arquivos).
- **O push:** `main`, de `09183e8` a `fec9063`, quando o usuário pediu.
- **O CI:** o run 125 (id `50524206692`, workflow "Rust") terminou `completed`/`success`, pela API pública do GitHub, com `curl`:
  - `test (ubuntu-latest)`, job `155896026495`: `completed`/`success`, de 18:33:24Z a 18:34:52Z;
  - `test (windows-latest)`, job `155896026271`: `completed`/`success`, de 18:33:19Z a 18:37:31Z;
  - nos dois, o passo `cargo test --workspace --locked` com `success`.
- **Com o CI verde, o passo 5f2 está fechado** (RD-120). Esta seção foi escrita depois do commit `fec9063` e não está nele.

## 17. As pastas temporárias (19/12/2026) [verificado nos tamanhos; leitura no uso pelo 5g]

Nada foi apagado. A decisão é do usuário, pasta por pasta.

| Pasta | Tamanho | O que é | O 5g ainda pode usar? [leitura] |
|---|---|---|---|
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-inteiro\` | 2,0 GB | a `.studio` do Polar inteiro, com o run do v12 | **Sim.** É o "antes" do Polar inteiro no código do 5f2: o 5g mede o inteiro (RD-221) para trazer de volta os 8 artefatos e precisa comparar. Gerar de novo leva cerca de 520 s (no código do 5e). Recomendo manter até o 5g |
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\secao20\` | 5,7 MB | as respostas das 18.203 chamadas do recorte no v12 e as 374 lacunas acima do limite (`respostas-novo.jsonl`, `lacunas.json`, `lacunas.jsonl`) | **Sim.** É o "total real, 374" que a linha do 5g no PLANO manda usar como régua do ganho. Recomendo manter |
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-recorte\` | 861 MB | a cópia da `.studio` com os runs novos do recorte (P3) | Pouco: o portão gera o run do recorte a cada rodada, e as respostas que importam estão na `secao20\` |
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\v11-v12\` | 881 MB | os grafos v11 e v12 pela CLI (a comparação da P3) | Não: é a comparação dos dois leitores, que o 5f2 fechou |
| `C:\Users\beatl\librarian-gabaritos\medicao-237\` | 1,9 GB | a medição da RD-237: o projeto de teste, a cópia do extrator com o tradutor, o `cargo-home` isolado | Não: o `tradutor.rs` e as construções estão no repositório desde a P2 |
| `C:\Users\beatl\AppData\Local\Temp\claude\s\636057229438\scratchpad\v11\` | 287 MB | fonte e `target` do `1bfd9d9` (antes da P2) | Não |
| `C:\Users\beatl\AppData\Local\Temp\claude\s\636057229438\scratchpad\rd246-teste\` | 66 KB | os casos de teste do contador da RD-246 | Talvez: a RD-247 manda refazer a contagem quando um projeto novo entrar no portão; o script está em `…\p3\scripts\lambda_default.py`, e estes são os casos que o testam |
| `%TEMP%\librarian-precisao-*` (8 pastas: `34WeEF`, `BTdO41`, 183 MB cada; `3CPMip`, `TcyYmf`, `WfgXfZ`, `fH7Nn4`, `oy3Jgv`, `tMsVLK`, 384 MB cada) | 2,7 GB | as cópias da `.studio` que as baterias da P4 deixaram (19/12, 15:15 a 15:27; `tools/precisao/lib.js:188`) | Não |
| `%TEMP%\librarian-copies\`, as de 17/12 | 2 pastas, 2 MB | cópias de trabalho do Medir (`execution.rs:605`), de testes | Não |
| `%TEMP%\librarian-copies\`, as de 18/12 | 196 pastas, 2 MB | o mesmo, do `cargo test` da P2 (`project-11360-*`) | Não |
| `%TEMP%\librarian-copies\`, as de 19/12 | 49 pastas, menos de 1 MB | o mesmo, do `cargo test` desta parada (`project-14284-*`) | Não |
| `%TEMP%\librarian-copies\`, as de 15/12 (fora do pedido, listadas por estarem na mesma pasta) | 49 pastas, menos de 1 MB | o mesmo, de antes do 5f2 | Não |

As saídas da P3 (`…\p3\`, fora das pastas acima) e da P4 (`…\p4\`, com os portões, os diffs, as baterias e os anexos) ficam: são o registro das rodadas, citado nos relatórios.

### 17.1. A limpeza feita (19/12/2026, decisão do usuário) [verificado]

**Ficam:**
- `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-inteiro\` (2,0 GB) e `…\p3\secao20\` (5,7 MB), para o 5g.
- **Movida:** `C:\Users\beatl\AppData\Local\Temp\claude\s\636057229438\scratchpad\rd246-teste\` (66 KB) foi para `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\rd246\teste\`, ao lado das saídas do contador (`healthchecks.txt`, `polar-inteiro.txt`, `raytracer.txt`), com o `.git` do `git init` que o `git ls-files` precisa. Registrada no `…\p3\LEIAME.txt`.
- **`medicao-237\`:** antes, 1,9 GB; `saidas\` tinha 31 MB, e o resto cerca de 1,87 GB (`extracao\` 1,1 GB, `copia\` 353 MB, `leitor\` 241 MB, `cargo-home\` 139 MB, `consultas\` 1,6 MB, `listas\` 512 KB, `scripts\` 56 KB, `construcoes\` 41 KB, `tamanhos.txt` 12 KB). Ficam `saidas\` e o `LEIAME.txt` e, por decisão do usuário depois de uma pergunta minha, também `construcoes\` e `scripts\`: o comentário do teste do tradutor (`crates/librarian-ingest/src/extractors/tradutor/tests.rs:2-3`) cita os dois como origem dos casos, embora o teste não os leia (os casos estão copiados nele). Agora: 31 MB. O `LEIAME.txt` dela diz o que saiu.

**Saíram**, uma por vez, com o tamanho antes:

| Pasta | Tamanho |
|---|---|
| `…\passo-05f2\p3\studio-recorte\` | 861 MB |
| `…\passo-05f2\p3\v11-v12\` | 881 MB |
| `…\scratchpad\v11\` (sessão `636057229438`) | 287 MB |
| `%TEMP%\librarian-precisao-34WeEF`, `-BTdO41` | 183 MB cada |
| `%TEMP%\librarian-precisao-3CPMip`, `-TcyYmf`, `-WfgXfZ`, `-fH7Nn4`, `-oy3Jgv`, `-tMsVLK` | 384 MB cada |
| `%TEMP%\librarian-copies\`, as de 15/12 | 49 pastas, 667 KB |
| `%TEMP%\librarian-copies\`, as de 17/12 | 2 pastas, 2,9 MB |
| `%TEMP%\librarian-copies\`, as de 18/12 | 196 pastas, 2,7 MB |
| `%TEMP%\librarian-copies\`, as de 19/12 | 49 pastas, 667 KB |
| `medicao-237\extracao\`, `copia\`, `leitor\`, `cargo-home\`, `consultas\`, `listas\`, `tamanhos.txt` | cerca de 1,87 GB |

Cerca de 6,6 GB no total. A pasta `%TEMP%\librarian-copies\` ficou vazia, e não foi apagada (não estava no pedido). Nenhuma `librarian-precisao-*` sobrou.

**Os quatro hashes da `.studio` original, depois da limpeza:** `healthchecks` `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3`, `raytracer` `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca`, `polar-d2` `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307` (`hashProject`) e `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`.

**No `00-estado.md`, "Dados fora do Git":** o item do passo 5f2 passa a dizer o que ficou e o que saiu, e o item da medição da RD-237, o que ficou nela.
