# Passo 5f2, Parada 3: o ensaio numa cópia

**Spec:** [spec-05f2-leitor-python.md](../../plano/spec-05f2-leitor-python.md), itens 6 e 7, e a parada P3 (RD-238, condição 2).

**Estado:** validada pelo usuário em 19/12/2026, às 03:05, depois das respostas da seção 20. Sem commit: este relatório e a previsão entram no commit da P4. As pastas temporárias (seção 18 e seção 20) ficam até o CI verde da P4. A P3 só mede e propõe: sem commit, sem push, sem `--gravar-base`. A linha de base, as fixtures, as `occKey` e as marcas da `amostra-polar.json` não mudaram. O único arquivo novo no repositório, além deste relatório, é a previsão (`tools/precisao/previsao-passo-05f2-p3.json`).

**Convenção:** **[verificado]** é o que li no código ou nos dados, ou executei. **[leitura]** é a minha interpretação.

**Resumo.**
- O portão saiu **APROVADO** (saída 0), com exatamente as 20 mudanças previstas no Polar e nenhuma outra. No Healthchecks e no ray tracer, nenhuma chamada mudou de categoria.
- Nos três projetos: 0 `link_falso`.
- **Nenhuma linha cheia falsa** (RD-232). As 8 cheias entre as 346 continuam cheias e iguais. Conferi as 645 linhas cheias novas do recorte uma a uma, contra o mypy ou no fonte.
- As marcas de artefato passam de 21 a 26: saem 3, entram 8, e 2 mudam de categoria.

## 1. O ponto de partida (item 0) [verificado]

- **O git status estava limpo** no início da sessão. O commit `09183e8` ("docs: passo 5f2, a versao do rustc do CI na Parada 2") muda só `docs/reports/passo-05f2/parada-2.md`, com a linha do rustc 1.100.1 na seção 22.
- **As fontes, recalculadas:** `4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca`, 249 arquivos (`tools/precisao/lib.js:224`, `sourceHash`). Conferi de novo ao fim da parada: mesmo hash e mesmos 249 arquivos. A previsão nova não entra na conta das fontes.
- **Nada foi instalado.** O binário v11, usado para comparar (seção 6), saiu do código do `1bfd9d9` compilado com `cargo build --release --locked --offline -p librarian-ingest`, sem rede, numa pasta do scratchpad (seção 17). Em CPython, usei o 3.14.10 do venv do Polar, que já estava na máquina.

## 2. A previsão, escrita antes do portão [verificado]

- **O arquivo:** `tools/precisao/previsao-passo-05f2-p3.json`.
- **O sha256:** `cb011f8273151c84966888061e364bc9fec15d08ddfb6d512f566eb620dfba7d`.
- **Quando foi escrita:** 18/12/2026, às 21:09:02 (-03:00), antes da primeira rodada.
- **Onde está a cópia:** em `C:\Users\beatl\librarian-gabaritos\passo-05f2\previsao\` (`previsao-passo-05f2-p3.json` e `hash.txt`).
- **Não mexi nela depois do resultado.** O hash conferido ao fim é o mesmo.

Escrevi a previsão a partir da tabela "Na P3, o ponto de partida da previsão" da spec, chamada a chamada:

| Projeto | Chamadas | Categoria prevista |
|---|---|---|
| Healthchecks, ray tracer | nenhuma | nenhuma mudança |
| Polar | PL-151, 158, 167, 170, 172, 175 (`order_service.…`) | `ambigua` |
| Polar | PL-076, 077, 079, 081, 083, 085, 087, 088, 090, 091, 093, 094, 136, 148 (`.get`) | `lacuna_acima_do_limite_fora` |

**Fora do portão.** O portão não lê a chave `fora_do_portao` da previsão. Os artefatos não contam (RD-226) e não podem estar no mapa:
- **PL-080, 084, 092:** previstas como `lacuna_acima_do_limite_projeto`.
- **PL-109: EM ABERTO**, lacuna ou tracejada errada.
- **PL-152, 155, 159: EM ABERTO**, continuam `ambigua` e podem virar artefato.
- **PL-037:** continua `fora_certa`.

## 3. As raízes e as cópias [verificado]

Todas as raízes são clones com o `.git` do projeto (RD-243, item 4). Os três clones estavam iguais antes e depois da parada.

| Projeto | Raiz | Commit | Observação |
|---|---|---|---|
| Healthchecks | `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks` | `6c05a7a` | limpo |
| ray tracer | `C:\Users\beatl\Documents\Projetos\renderer` | `e38254b` | um arquivo não rastreado, de antes (`BRIEFING-AULAS.md`); o `git ls-files` não o conta |
| Polar (recorte e inteiro) | `C:\Users\beatl\librarian-gabaritos\polar\server` | `d15f7e7` | o `.git` fica uma pasta acima, em `polar\` |

**As cópias da `.studio`:**
- **O portão** fez a sua própria cópia em `%TEMP%` e a apagou ao fim.
- **Recorte:** `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-recorte\.studio` é uma cópia da original com runs novos:

  | Projeto | Run | Tempo |
  |---|---|---|
  | `healthchecks` | `20261219-002207` | 7 s |
  | `raytracer` | `20261219-002214` | 1 s |
  | `polar-d2` | `20261219-002215` | 19 s |

- **Polar inteiro:** `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-inteiro\.studio` é uma `.studio` nova, só com a chave `polar`. Usa as 11 pastas e as 6 `package_roots` do inteiro do 5e. Run `20261219-002234`, em 563 s:
  - grafo de 2.008.473.025 bytes (sha256 `fb44318c…`);
  - 2.444 fontes, 59.930 símbolos e **0 diagnósticos**.

**A `.studio` original não mudou**: conferi pelo portão e, de novo, ao fim da parada, com `hashProject` (`tools/precisao/lib.js:23`).

| O que | Arquivos | sha256 |
|---|---|---|
| `healthchecks` | 933 | `cbf718d99cc6…` |
| `raytracer` | 43 | `44c30cc5b50d…` |
| `polar-d2` | 266 | `77d5301bfc83…` |
| `facts.jsonl` (à mão) | 1 | `57a5546d7f89…` |

## 4. O portão contra a previsão, projeto por projeto [verificado]

**O comando**, na raiz do repositório:

```
node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --fontes 4c04ae7b36d6005c492c8d9c6d04408e8f8796cec1bab87fc39794e60e3494ca --previsao tools/precisao/previsao-passo-05f2-p3.json --saida C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\portao
```

**O resultado:** saída 0, **APROVADO**, em 766 s (12 min 46 s), com o binário compilado na hora, identidade `recorded:09183e8…:false`. A saída completa está em `…\p3\portao\` (`relatorio.md`, `resultado.json`, `stdout.txt`, `stderr.txt`).

**Os runs novos do portão:**

| Projeto | Run |
|---|---|
| hc | `20261219-000949` |
| rt | `20261219-001334` |
| polar | `20261219-001342` |

As contagens por projeto:

| Projeto | correta | link_falso | candidatos_falsos | ambigua | sem_candidato | fora_certa | lacuna_projeto | lacuna_fora |
|---|---|---|---|---|---|---|---|---|
| Healthchecks | 87 | 0 | 15 | 17 | 33 | 19 | 0 | 0 |
| ray tracer | 52 | 0 | 1 | 1 | 10 | 5 | 1 | 0 |
| Polar, hoje | 43 | 0 | 33 | 26 | 35 | 43 | 0 | 0 |
| **Polar, P3** | 43 | 0 | **19** (−14) | **32** (+6) | **29** (−6) | 43 | 0 | **14** (+14) |

- **Healthchecks e ray tracer:** nenhuma chamada mudou de categoria, como na previsão.
- **Polar:** mudaram exatamente as 20 previstas, para as categorias previstas, e nenhuma outra.
- **Contra a previsão,** o portão não achou nenhuma divergência. As únicas divergências estão nos artefatos, que o portão não conta (seção 5.2).

**As outras conferências do portão:**
- F-audit: 12/10/3/1.
- `occKey`: 0 colisões.
- `used_by`: 0 exceções.
- As edições antigas estão ok.

**Os diagnósticos:**
- O run novo não tem nenhum diagnóstico nos três projetos.
- A edição guardada do `polar-d2` tem exatamente os 7 `python_parse_error`. O `verify-graph` sai com o código 2, aceito pela lista de `tools/precisao/diagnosticos-conhecidos.json`.

**A estimativa do Polar.** O relatório do portão diz: "as 1067 chamadas dos 7 arquivos … ficam fora da estimativa … conta só as 17136 … (o grafo tem 18203)". As 1.067 chamadas novas ficam fora, como a spec pede.

**Lacunas acima do limite.**
- **Na estimativa:** `lacuna_acima_do_limite_fora` ≈ 285 no Polar, a partir das 14 da amostra.
- **O total real no grafo:** Healthchecks 23; ray tracer 3; Polar 203 de 2.971. Pela spec (item 6), o ganho se mede por esse total real, não pela projeção.

## 5. A tabela de transição [verificado]

Toda chamada da amostra que mudou de categoria entre a linha de base e a P3, no recorte. Nenhuma chamada fora desta tabela mudou, no Healthchecks, no ray tracer nem no Polar. "Verdade" diz se o alvo validado é do projeto ou de fora.

### 5.1. As 20 que contam no portão (todas previstas)

| Chamada | Onde | Antes | Depois | Verdade | Motivo |
|---|---|---|---|---|---|
| PL-076 | `polar/worker/_sqs.py:197` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | `get` ganha `OrderService.get` e `SQLAlchemyMiddleware.get`, dos arquivos agora lidos, e passa do limite: `above_candidate_limit (9)` |
| PL-077 | `polar/models/user.py:273` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-079 | `polar/models/custom_field.py:217` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-081 | `polar/worker/aws_lambda.py:51` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-083 | `polar/models/organization.py:809` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-085 | `polar/models/dispute.py:181` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-087 | `polar/worker/sqs.py:52` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-088 | `tests/subscription/test_endpoints.py:210` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`httpx2 AsyncClient.get`) | o mesmo |
| PL-090 | `polar/models/merchant_migration.py:184` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-091 | `tests/order/test_endpoints.py:105` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`httpx2 AsyncClient.get`) | o mesmo |
| PL-093 | `polar/models/custom_field.py:191` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-094 | `polar/models/member.py:97` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`dict.get`) | o mesmo |
| PL-136 | `polar/subscription/endpoints.py:227` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`fastapi APIRouter.get`, decora) | o mesmo |
| PL-148 | `polar/subscription/endpoints.py:120` | candidatos_falsos | lacuna_acima_do_limite_fora | fora (`fastapi APIRouter.get`, decora) | o mesmo |
| PL-151 | `polar/order/tasks.py:583` | sem_candidato | ambigua | projeto (`OrderService.void_pending_orders_for_subscription`) | `polar/order/service.py` agora é lido: `homonym (1)`, tracejada com o alvo |
| PL-158 | `tests/order/test_service.py:5114` | sem_candidato | ambigua | projeto (`OrderService.handle_payment_failure`, `service.py:3664`) | o mesmo: `unique (1)`, tracejada com o alvo |
| PL-167 | `tests/order/test_service.py:6433` | sem_candidato | ambigua | projeto (`OrderService.trigger_payment`, `service.py:2135`) | o mesmo: `homonym (1)` |
| PL-170 | `tests/order/test_service.py:9616` | sem_candidato | ambigua | projeto (`OrderService._on_order_paid`, `service.py:3515`) | o mesmo: `unique (1)` |
| PL-172 | `tests/order/test_service.py:6920` | sem_candidato | ambigua | projeto (`OrderService.trigger_payment`) | o mesmo: `homonym (1)` |
| PL-175 | `tests/order/test_service.py:6463` | sem_candidato | ambigua | projeto (`OrderService.trigger_payment`) | o mesmo: `homonym (1)` |

### 5.2. Os 4 artefatos que mudaram (não contam no portão)

| Chamada | Onde | Antes | Depois (recorte) | Verdade | Motivo | Previsão |
|---|---|---|---|---|---|---|
| PL-080 | `polar/order/tasks.py:146` | candidatos_falsos | **correta** | projeto (`SQLAlchemyMiddleware.get`, `polar/worker/_sqlalchemy.py:106`) | com `_sqlalchemy.py` lido, o tipo decide: `type (9) → SQLAlchemyMiddleware.get` | **divergiu**: previ `lacuna_acima_do_limite_projeto` |
| PL-084 | `polar/subscription/tasks.py:318` | candidatos_falsos | **correta** | projeto (o mesmo) | o mesmo | **divergiu**: o mesmo |
| PL-092 | `polar/order/tasks.py:531` | candidatos_falsos | **correta** | projeto (o mesmo) | o mesmo | **divergiu**: o mesmo |
| PL-109 | `polar/worker/_health.py:225` | sem_candidato | candidatos_falsos | fora (`uvicorn Server.run`) | `run` ganha `_EventLoopWatchdog.run`, de `polar/worker/_asyncio.py`, agora lido: `homonym (1)`, tracejada sem a verdade, `RECEIVER_TYPE_NOT_WRITTEN` | estava em aberto; saiu tracejada errada |

**Por que PL-080, 084 e 092 divergiram.**
- [verificado] As três chamadas são `SQLAlchemyMiddleware.get()`, com a classe escrita no receptor. Ela é declarada uma vez só em `server/` (`polar/worker/_sqlalchemy.py:101`), com `@classmethod def get` em `:106-107`, e as tasks a importam pelo reexport de `polar/worker/__init__.py:30`.
- [leitura] Previ pelo nome e esqueci que o receptor é a própria classe. O tipo decide antes do limite. É a resposta certa: as três têm essa verdade validada.

**PL-037** continua `fora_certa`. **PL-152, 155 e 159** continuam `ambigua` no recorte. No inteiro, saem acima do limite e por isso viram artefato (seção 10).

## 6. Healthchecks e ray tracer: nós e ligações iguais [verificado]

**O método.**
- Os runs de referência guardados na `.studio` são de 18/11 (perfil v4, `0.8.0`), não os de hoje. Por isso comparei o v11 de hoje com o v12 pela CLI, com a mesma configuração do manifesto da edição.
- O v11 vem do binário do `1bfd9d9`, o último commit com o v11 atual. O v12, do binário de agora.
- Os scripts são `…\p3\scripts\v11-v12.sh` e `compara-v11-v12.js`; a saída fica em `…\p3\v11-v12\comparacao.jsonl`.

| Projeto | Nós | Ligações | O que muda |
|---|---|---|---|
| Healthchecks | 67.078 = 67.078 | 127.536 = 127.536 | só `profile` e `catalog_sha256`; mesma ordem |
| ray tracer | 8.707 = 8.707 | 16.123 = 16.123 | só `profile` e `catalog_sha256`; mesma ordem |

- **O que muda é esperado.** O `catalog_sha256` do grafo é o hash do manifesto da edição (`crates/librarian-ingest/src/graph.rs:99-101`), e o manifesto guarda o perfil. Os perfis:
  - de `librarian-ingest/0.11.0;…;rustpython-parser/0.4.0;…;python-structural-v7`
  - para `librarian-ingest/0.12.0;…;ruff_python_parser/0.0.24;rustpython-parser/0.4.0;…;python-structural-v8`.
- **O grafo v12 da CLI é idêntico ao do run novo da cópia** (`studio-recorte`), cabeçalho inclusive, nos dois projetos.
- **O `polar-d2` v11 da CLI é idêntico ao run de referência** da `.studio` (93.394 nós e 161.092 ligações). O v11 sai com o código 2 no Polar, pelos 7 diagnósticos.

## 7. Os três nomes de `polar/kit/metadata.py` [verificado]

O arquivo é CRLF. Os spans, em bytes, vêm de `…\p3\compara-grafos.json`.

| Linha | Run de referência (v11) | Run novo (v12) |
|---|---|---|
| `:55` | `**{_MAXIMUM_KEY_LEN` (1675-1694), errado | `_MAXIMUM_KEY_LENGTH` (1678-1697) |
| `:58` | `of **{_MAXIMUM_VALUE_` (1784-1805), errado | `_MAXIMUM_VALUE_LENGTH` (1790-1811) |
| `:63` | `e up to **{M` (1911-1923), errado | `MAXIMUM_KEYS` (1922-1934) |

Os três estão no lugar certo no v12.

## 8. Item 7: o `FILE_NOT_READ`, as 211 e as 267

### 8.1. O `FILE_NOT_READ`

- [verificado] O run novo do recorte tem `diagnostics.json` com 0 entradas (`manifest.diagnostic_count` 0). A edição guardada (`20261210-054244`) tem 7, todas `python_parse_error`.
- [verificado, pelo código] O aviso sai um por diagnóstico do catálogo (`crates/librarian-ingest/src/prepare.rs:335-339`).
- [leitura] Logo, o dossiê de uma pergunta ao run novo não terá `FILE_NOT_READ`, e o da edição guardada terá os 7.
- **O que não fiz:** não gerei um dossiê para conferir o aviso na saída. A conclusão vem da contagem dos diagnósticos e do código.

### 8.2. As 211 que saem de zero candidatas [verificado]

As 211 eram `lacuna sem candidata` no recorte de hoje. No run novo:
- **15** viram linha cheia por import;
- **196** viram tracejada, com a possibilidade de fora;
- nenhuma continua lacuna.

(`…\p3\recorte\as211.jsonl`.)

### 8.3. As 267 da RD-227 [verificado]

- **A régua** (`passo-05e\tipos\tipos-polar-hoje.jsonl`) dá 296 chamadas do recorte com o alvo num dos 7 arquivos: 267 eram lacuna sem candidata e 29 já eram tracejadas.
- **Das 267, nenhuma continua lacuna:**
  - 15 viram linha cheia por import;
  - 252 viram tracejada.
- **Nas 267, o alvo do mypy está entre as candidatas**, ou é o próprio alvo da linha cheia.

(`…\p3\recorte\as267.jsonl`.)

[leitura] O motivo do arquivo não lido continua para o 5g (RD-227, item 3): no Polar ele não aparece mais, porque o leitor novo lê os 7.

## 9. As 346 contra o mypy [verificado]

São as chamadas do recorte que passam de 8 candidatas. A régua é `C:\Users\beatl\librarian-gabaritos\passo-05e\tipos\tipos-polar-hoje.jsonl` (131.343 linhas), casada pelo byte de início (início da linha + coluna), como em `tipos5e.js`. **A régua cobre as 346: nenhuma fica sem régua.**

| | Hoje | P3 |
|---|---|---|
| tracejada com fora | 329 | — |
| lacuna acima do limite | — | 297 |
| linha cheia pelo tipo | 8 | 40 |
| linha cheia para fora | 9 | 9 |

**Pela régua, só as 329 que mudaram** (297 viram lacuna acima do limite e 32 viram linha cheia pelo tipo; corrigido na seção 20, item 1). As 17 que não mudaram ficam à parte: são as 8 linhas cheias pelo tipo e as 9 linhas cheias para fora, que continuam iguais (seção 10.1).

| Classe | Quantas | O que é |
|---|---|---|
| **Perda de alcance** | **9** | o alvo certo estava na lista de hoje, e a chamada vira lacuna acima do limite |
| **Ganho de honestidade** | **270** | o alvo certo não estava na lista de hoje: a tracejada não o tinha e a lacuna diz isso. São 265 com alvo só de fora e 5 com alvo do projeto ausente da lista |
| **mypy sem alvo** | **50** | 32 viram linha cheia pelo tipo (receptor numa variável); 18 viram lacuna acima do limite (14 `Any` e 4 receptores numa variável) |
| **Não mudaram** | **17** | 8 cheias pelo tipo (7 variável, 1 sem nó) e 9 cheias para fora (4 com o alvo de fora, 3 variável, 2 sem tipo) |

**As 9 perdas de alcance** (todas viram `lacuna_acima_do_limite`):
- 8 `subscription_service.get`, em `polar/subscription/endpoints.py:170, 205, 245, 270, 295, 324, 462, 526`;
- 1 `payment_transaction_service.get`, em `tests/order/test_service.py:3450`.

[leitura] São singletons de módulo (`subscription_service = SubscriptionService()`). Hoje a tracejada tinha a certa entre as candidatas; acima do limite, a lista some.

**As 5 com alvo do projeto ausente da lista:**
- `product_service.get`, em `polar/subscription/service.py:813`;
- `order_service.get`, em `polar/order/endpoints.py:172, 338, 364, 388`.

**O cruzamento** (hoje | régua | P3):

| Hoje | Régua | P3 | Quantas |
|---|---|---|---|
| tracejada com fora | alvo fora da lista | lacuna acima do limite | 270 |
| tracejada com fora | alvo na lista | lacuna acima do limite | 9 |
| tracejada com fora | sem alvo | lacuna acima do limite | 18 |
| tracejada com fora | sem alvo | cheia pelo tipo | 32 |
| cheia pelo tipo | sem alvo | cheia pelo tipo | 8 |
| cheia para fora | sem alvo | cheia para fora | 5 |
| cheia para fora | alvo fora da lista | cheia para fora | 4 |

A saída fica em `…\p3\recorte\as346.jsonl` e `resumo.json`.

## 10. As linhas cheias (RD-232)

### 10.1. As 8 linhas cheias entre as 346: todas continuam cheias, iguais [verificado]

| Onde | Chamada | Alvo (igual nos dois) |
|---|---|---|
| `polar/receipt/tasks.py:37` | `RedisMiddleware.get()` | `RedisMiddleware.get` (`polar/worker/_redis.py:33`) |
| `polar/subscription/tasks.py:210` | `RedisMiddleware.get()` | o mesmo |
| `polar/worker/__init__.py:105` | `RedisMiddleware.get()` | o mesmo |
| `polar/worker/_runner.py:249` | `RedisMiddleware.get()` | o mesmo |
| `polar/worker/_runner.py:275` | `RedisMiddleware.get()` | o mesmo |
| `polar/worker/_enqueue.py:364` | `cls.get()` | `JobQueueManager.get` (`polar/worker/_enqueue.py:380`) |
| `polar/worker/_enqueue.py:402` | `JobQueueManager.get()` | o mesmo |
| `polar/worker/_enqueue.py:408` | `JobQueueManager.get()` | o mesmo |

As 9 linhas cheias para fora entre as 346 também continuam cheias para fora:
- `polar/invoice/generator.py:132` e `:137`;
- `polar/models/benefit_grant.py:75` (2);
- `polar/models/organization.py:457`;
- `polar/kit/locale.py:10`;
- `polar/kit/address.py:330` e `:341`;
- `polar/worker/_memory.py:25`.

### 10.2. As 645 linhas cheias novas do recorte, conferidas uma a uma [verificado]

**O método.** `…\p3\scripts\todas.js` compara a resposta de **todas** as chamadas do recorte, v11 × v12. São 17.136 chamadas de referência e 18.203 novas, em 4.214 s. Ele separa as que viram linha cheia e confere cada uma contra o mypy. A saída fica em `…\p3\todas\` (`resumo.json`, `mudam.jsonl`, `cheias-novas.jsonl`).

**As linhas cheias novas:**
- **48 fora dos 7 arquivos:** 15 batem com o mypy; 33 o mypy não decide (variável). São as 32 `SQLAlchemyMiddleware.get()` e a `SQLAlchemyMiddleware.open()` de `polar/worker/__init__.py:107`.
- **597 nos 7 arquivos:**

  | Resultado | Quantas |
  |---|---|
  | batem com o mypy, para o projeto | 246 |
  | batem com o mypy, para fora | 263 |
  | o mypy não decide | 56 |
  | sem régua (os `super` builtin) | 27 |
  | discordam no script | 5 |

**As 5 "discordâncias" são do meu script, não do Librarian.** São as 5 construções de `UrlReachability` em `polar/kit/http.py:226, 231, 233, 235, 237`.
- O mypy dá `polar.kit.http.UrlReachability` na linha 203 (a do `class`).
- O Librarian dá o mesmo alvo na linha 202 (a do `@dataclass`).
- É a convenção dos alvos decorados, igual no v11 (`JobQueueManager.get` em `:380`, a linha do decorador). O script só aceitava `linha` ou `linha_def`, e numa classe o mypy deixa `linha_def` nulo.
- O alvo é o mesmo.

**As linhas cheias que o mypy não decide, conferidas no fonte:**
- **As 32 `SQLAlchemyMiddleware.get()`** (seção 5.2). É a mesma resposta que a verdade validada dá às PL-080, 084 e 092. A classe é única, com `@classmethod` em `polar/worker/_sqlalchemy.py:106-107`.
  - `polar/receipt/tasks.py:38`;
  - `polar/order/tasks.py`: 112, 124, 146, 181, 262, 300, 368, 394, 410, 426, 442, 459, 487, 501, 518, 531, 574;
  - `polar/subscription/tasks.py`: 63, 140, 160, 176, 197, 221, 234, 274, 291, 318, 335, 354, 383;
  - `polar/worker/__init__.py:112`.
- **As outras de `SQLAlchemyMiddleware`:** `open`, `transaction`, `get_async_session` e `get_async_read_session` (`polar/worker/_sqlalchemy.py:110, 120, 132, 138`; todas `@classmethod`).
- **34 `…Repository.from_session(session)`** → `RepositoryBase.from_session` (`polar/kit/repository/base.py:243-245`, `@classmethod`).
  - `OrderRepository` e `SubscriptionRepository` herdam de `RepositoryBase` (`polar/order/repository.py:88-92`, `polar/subscription/repository.py:104-108`).
  - O grep acha só duas sobrescritas de `from_session`: `polar/authz/repository.py:119` e `polar/user_organization/repository.py:25`. Nenhuma das duas está nas bases.
  - O que o grep não pega: um `from_session` atribuído sem `def`, ou vindo de fora do `server/`.
- **Os métodos de `OrderItem`:** `format_price_label`, `from_price`, `from_trial` e `from_wallet` (`polar/models/order_item.py:66, 87, 118, 133`; todos `@classmethod` da classe escrita no receptor).
- **`OrderBillingReasonInternal.to_public`** (`polar/models/order.py:76`, `@classmethod`).
- **`self.acquire_payment_lock`** → `OrderService.acquire_payment_lock` (`polar/order/service.py:397`, o `@asynccontextmanager`; a classe em `:396`).
- **As que apontam para fora:** saem de imports externos escritos no arquivo.
  - `super().__init__()` em `polar/kit/http.py:192` (base `httpx2.AsyncHTTPTransport`, `:176`);
  - `polar/worker/_asyncio.py:46` (base `threading.Thread`, `:25`);
  - `polar/worker/_asyncio.py:221, 227, 241` (base `AsyncIO`, de `dramatiq.middleware.asyncio`, `:12`, `:212`);
  - `sys.stderr.flush()` (`_asyncio.py:207`);
  - `datetime.now(UTC)` (`http.py:42`);
  - `url_has_allowed_host_and_scheme` (`http.py:261`, de `safe_redirect_url`);
  - `func.count()` (`polar/order/service.py:3196`, de `sqlalchemy`).

**Conclusão: nenhuma linha cheia falsa** entre as 645 novas. Nenhuma linha cheia de hoje deixou de ser cheia: `todas.js` não achou nenhuma transição que saísse de "full".

**As transições de todo o recorte** (fora dos 7 mudam 657; nos 7, todas são novas):

| De | Para | Quantas |
|---|---|---|
| tracejada (homônimos) | lacuna acima do limite | 297 |
| lacuna sem candidata | tracejada (única) | 186 |
| lacuna sem candidata | tracejada (homônimos) | 70 |
| tracejada (homônimos) | tracejada (homônimos), outra lista | 55 |
| tracejada (homônimos) | cheia pelo tipo | 32 |
| lacuna sem candidata | cheia por import | 15 |
| tracejada (única) | tracejada (homônimos) | 1 |
| tracejada (única) | cheia pelo tipo | 1 |

## 11. As marcas de artefato (item 6) [verificado]

**O método.** `…\p3\scripts\marcas.js` classifica as 201 chamadas da amostra no Polar inteiro: as perguntas ao run `20261219-002234`, em 878 s. Usa o `classify` do próprio portão (carregado sem mudá-lo, por `portao-funcs.js`) e o `git ls-files` da raiz. Compara com o recorte do `resultado.json` do portão. A saída fica em `…\p3\marcas\marcas.json`.

**O inteiro:**

| Categoria | Quantas |
|---|---|
| correta | 55 |
| fora_certa | 43 |
| lacuna_acima_do_limite_fora | 17 |
| candidatos_falsos | 20 |
| ambigua | 30 |
| sem_candidato | 29 |
| lacuna_acima_do_limite_projeto | 7 |

0 `link_falso` no inteiro. Todas as 201 foram achadas.

Um artefato é uma chamada cuja categoria muda entre o recorte e o inteiro (RD-226). **Hoje são 21 marcas; na P3, 26 artefatos.**

### 11.1. As 21 marcas de hoje, uma a uma

| Chamada | Marca de hoje (recorte / inteiro) | P3 (recorte / inteiro) | Situação |
|---|---|---|---|
| PL-080 | candidatos_falsos / ambigua | correta / correta | **sai**: o leitor lê `_sqlalchemy.py`, e o tipo decide nos dois (`type (9)` e `type (232)`) |
| PL-084 | candidatos_falsos / ambigua | correta / correta | **sai**: o mesmo |
| PL-092 | candidatos_falsos / ambigua | correta / correta | **sai**: o mesmo |
| PL-109 | sem_candidato / candidatos_falsos | candidatos_falsos / lacuna_acima_do_limite_fora | continua, **muda de categoria** (`homonym (1)`; no inteiro, `above_candidate_limit (27)`) |
| PL-110 | sem_candidato / candidatos_falsos | igual | continua |
| PL-111 | sem_candidato / ambigua | igual | continua |
| PL-112 | sem_candidato / candidatos_falsos | igual | continua |
| PL-176 | sem_candidato / candidatos_falsos | igual | continua |
| PL-186 | sem_candidato / ambigua | igual | continua |
| PL-187 | candidatos_falsos / ambigua | candidatos_falsos / lacuna_acima_do_limite_projeto | continua, **muda de categoria** (no inteiro, `above_candidate_limit (20)`) |
| PL-189 | sem_candidato / correta | igual | continua |
| PL-191 | sem_candidato / correta | igual | continua |
| PL-192 | ambigua / correta | igual | continua |
| PL-193 | sem_candidato / correta | igual | continua |
| PL-194 | sem_candidato / correta | igual | continua |
| PL-195 | sem_candidato / correta | igual | continua |
| PL-196 | sem_candidato / correta | igual | continua |
| PL-197 | candidatos_falsos / ambigua | igual | continua |
| PL-199 | sem_candidato / correta | igual | continua |
| PL-200 | sem_candidato / correta | igual | continua |
| PL-201 | sem_candidato / ambigua | igual | continua |

**PL-109 e PL-187 mudam de categoria pelas categorias da RD-241.** O que no 5e saía `candidatos_falsos` ou `ambigua` acima do limite tem agora a categoria própria. A PL-109 também muda no recorte, pelo leitor (seção 5.2).

### 11.2. As que entram

| Chamada | Estrato | P3 (recorte / inteiro) | Resposta no inteiro | Por quê |
|---|---|---|---|---|
| PL-056 | E3 | candidatos_falsos / lacuna_acima_do_limite_fora | `above_candidate_limit (9)` | categorias (RD-241): verdade de fora (`AsyncSession.flush`, do sqlalchemy); no recorte, tracejada errada (`JobQueueManager.flush`) |
| PL-059 | E3 | candidatos_falsos / lacuna_acima_do_limite_fora | `above_candidate_limit (9)` | o mesmo |
| PL-152 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (405)` | categorias: tracejada certa no recorte, acima do limite no inteiro |
| PL-155 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (253)` | o mesmo |
| PL-156 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (348)` | o mesmo |
| PL-159 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (253)` | o mesmo |
| PL-171 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (11)` | o mesmo |
| PL-174 | E8 | ambigua / lacuna_acima_do_limite_projeto | `above_candidate_limit (20)` | o mesmo (`repository.get_by_id`) |

- [verificado] As 8 já saíam `ABOVE_CANDIDATE_LIMIT` no inteiro do 5e (o `registro_5e` da fixture). Elas não entram pelo leitor: entram **pelas categorias** (RD-241), porque acima do limite deixou de ser `candidatos_falsos` ou `ambigua`.
- O resultado bate com o ponto de partida da spec (item 6) para PL-056, 059, 152, 155, 156, 159, 171 e 174.
- **A diferença está em PL-080, 084 e 092.** A spec dizia "deixam de ser, se saírem acima do limite nos dois". Saíram `correta` nos dois e deixam de ser por isso.

[leitura] **Um efeito para a P4.** As 8 que entram ainda contam no portão de hoje, porque as marcas da `amostra-polar.json` não mudaram na P3. Gravadas as marcas novas, as contagens do Polar no portão mudam, e a linha de base da P4 já sai com elas. As 3 que saem passam a contar como `correta`. A projeção sobre a linha de base está na seção 20, item 6.

## 12. A lista para a spec do 5g [verificado]

Artefatos novos que vieram das categorias (RD-241), com a marca das 12 do E8 (RD-229: PL-152, 154, 155, 156, 157, 159, 161, 164, 165, 168, 171, 173):

| Chamada | Estrato | Entre as 12 do E8 | Inteiro |
|---|---|---|---|
| PL-152 | E8 | **sim** | `above_candidate_limit (405)` |
| PL-155 | E8 | **sim** | `above_candidate_limit (253)` |
| PL-156 | E8 | **sim** | `above_candidate_limit (348)` |
| PL-159 | E8 | **sim** | `above_candidate_limit (253)` |
| PL-171 | E8 | **sim** | `above_candidate_limit (11)` |
| PL-174 | E8 | não | `above_candidate_limit (20)` |
| PL-056 | E3 | não | `above_candidate_limit (9)` |
| PL-059 | E3 | não | `above_candidate_limit (9)` |

**São 5 entre as 12 do E8, como a spec previa:** PL-152, 155, 156, 159 e 171. Também vão para o 5g:
- **As duas que mudam de categoria:** PL-109 e PL-187.
- **O que a spec já registra:** o ganho sobre a `lacuna_acima_do_limite_projeto` se mede pela tabela de transição e pelo total real das lacunas acima do limite (seção 4), não pela projeção.

## 13. A RD-246: a chamada no default de um parâmetro de lambda [verificado]

**O método** (`…\p3\scripts\lambda_default.py`):
- Pega os `.py` do `git ls-files` da raiz.
- Lê cada um com `ast.parse`, do CPython 3.14.10 (o do venv do Polar).
- Conta todo `ast.Call` dentro de `args.defaults` ou `args.kw_defaults` de um `ast.Lambda`, com as chamadas aninhadas.

**O teste do contador**, numa pasta temporária com `git init` (scratchpad, `rd246-teste`): acha `f(1)` em `lambda x=f(1): x` e as 2 chamadas aninhadas de um `kw_default`.

| Projeto | `.py` rastreados | lidos | lambdas com default | chamadas no default |
|---|---|---|---|---|
| Healthchecks | 657 | 657 | 0 | **0** |
| Polar inteiro | 2.444 | 2.444 | 0 | **0** |
| ray tracer | 0 | 0 | — | **0** (o projeto é Rust: 45 `.rs`; uma closure de Rust não tem default) |

**O que o método não pega:**
- um arquivo que o CPython não leia (nenhum, nos três);
- código em string, em `exec` ou em templates;
- arquivos não rastreados;
- `.pyi`;
- outras extensões.

A saída fica em `…\p3\rd246\`.

## 14. O tamanho do grafo do recorte [verificado]

O grafo vai de 233.939.074 bytes (run de referência) a **243.335.402 bytes (243 MB)**, como a spec previa, abaixo do limite de cerca de 512 MB. No recorte:
- **Fontes:** 269 nos dois runs. Os símbolos vão de 6.637 a 7.067, e os diagnósticos, de 7 a 0: os 7 arquivos agora são lidos.
- **Chamadas:** de 17.136 a 18.203. As 1.067 novas estão todas nos 7 arquivos. Nenhuma chamada sumiu, e nenhuma nova aparece fora deles.

O Polar inteiro: 2.008.473.025 bytes.

## 15. Propostas para o 5g (nenhuma regra nova aqui, RD-238, condição 1)

O ensaio não pediu regra para fechar a P3. Ficam como propostas, [leitura]:

1. **As 9 perdas de alcance dos singletons de módulo** (seção 9). `subscription_service = SubscriptionService()` dá o tipo do receptor pela atribuição no módulo. Decidir pela classe antes do limite traria as 9 de volta como tracejada, ou como linha cheia, e também as 5 de `order_service` e `product_service` com o alvo ausente. É regra: fica para o 5g ou para um passo próprio, como a spec já diz (`spec-05f2-leitor-python.md:149`).
2. **A lista da seção 12** entra na spec do 5g, que mede o inteiro para trazer os 5 do E8 de volta.
3. **Fora do Librarian, nas ferramentas de conferência:** um comparador com o mypy deve aceitar a linha do decorador como a da declaração. Numa classe, o mypy dá a linha do `class` e deixa `linha_def` nulo (seção 10.2). Não muda nada no portão; vale para scripts como `tipos5e.js` e o meu `todas.js`.

## 16. Uma decisão sua: a RD-246 vira passo próprio?

**Em linguagem fácil.** Na P2, o tradutor recusa `lambda x=f(): …`: perde a chamada `f()` que fica no valor padrão do parâmetro. A RD-246 pediu para contar quantas existem antes de decidir se isso merece um passo próprio e se entra nos limites escritos do manifesto do v12. A conta deu **zero** nos três projetos (seção 13).

**As opções:**
- **(a)** Deixar como está: o limite fica registrado em "Para acompanhar", com a contagem zero e a data, e sem passo próprio.
- **(b)** Além de (a), escrever o limite também nos limites do manifesto do v12. Isso é código no `librarian-ingest`, num passo com commit.
- **(c)** Abrir um passo próprio para cobrir o caso.

**Minha recomendação: (a).** Com zero casos nos três projetos, um passo próprio ou uma mudança no manifesto não muda nenhuma resposta hoje. Se um projeto novo trouxer casos, a contagem se refaz com o mesmo script.

## 17. O que mudou em cada crate (RD-91) [verificado]

**Nenhuma crate mudou.** `crates/` está igual ao commit `8fe7a60`.

No repositório, só dois arquivos são novos, ambos não rastreados:
- `tools/precisao/previsao-passo-05f2-p3.json`;
- este relatório.

`tools/precisao/portao.js` e `lib.js` não mudaram: o portão foi carregado sem edição, por `portao-funcs.js`, fora do repositório. As fixtures, a linha de base (`9db1036a…`), as `occKey` e a `amostra-polar.json` também não mudaram.

## 18. Onde ficaram as saídas, e as pastas temporárias

**As saídas** ficam em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\`, com `LEIAME.txt` e `hashes.txt` (o sha256 de 31 saídas):

| Saída | sha256 |
|---|---|
| `portao\relatorio.md` | `1bb452d0…` |
| `portao\resultado.json` | `ecf2f75a…` |

**As pastas temporárias que criei** (não apaguei nada):

| Pasta | Tamanho | O que é |
|---|---|---|
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-inteiro\` | 2,0 GB | `.studio` do Polar inteiro |
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\studio-recorte\` | 861 MB | cópia da `.studio` com os runs novos |
| `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\v11-v12\` | 881 MB | grafos v11 e v12 pela CLI |
| `C:\Users\beatl\AppData\Local\Temp\claude\s\636057229438\scratchpad\v11\` | 287 MB | fonte e `target` do `1bfd9d9` |
| `C:\Users\beatl\AppData\Local\Temp\claude\s\636057229438\scratchpad\rd246-teste\` | 66 KB | casos de teste do contador da RD-246 |

- O portão apagou a sua cópia em `%TEMP%` (não sobrou nenhuma `librarian-precisao-*`).
- Em `%TEMP%\librarian-copies\` há pastas de 17/12 e de 18/12 (20:03). Não são desta parada: são anteriores à primeira ação da P3.

## 19. O que o usuário valida

1. **A tabela de transição** (seção 5): as 20 que contam e os 4 artefatos, com as divergências da previsão em PL-080, 084 e 092.
2. **As 8 linhas cheias** (seção 10.1) e a conferência das 645 novas (seção 10.2).
3. **As contas das 346** (seção 9): das 329 que mudaram, 9 perdas de alcance, 270 ganhos de honestidade e 50 sem alvo no mypy (corrigido na seção 20, item 1).
4. **As marcas que mudam** (seção 11): saem PL-080, 084 e 092; entram PL-056, 059, 152, 155, 156, 159, 171 e 174; mudam de categoria PL-109 e PL-187. Gravá-las na `amostra-polar.json` fica para a P4.
5. **A lista para o 5g** (seção 12).
6. **A previsão** (seção 2): o hash `cb011f82…`, escrita às 21:09:02.
7. **A decisão da RD-246** (seção 16).

## 20. Respostas às perguntas do usuário antes da validação (19/12/2026)

Nada mudou no código, na previsão, na linha de base nem na amostra. As saídas novas ficam em `C:\Users\beatl\librarian-gabaritos\passo-05f2\p3\secao20\`, com os scripts em `…\p3\scripts\` (`secao20-listas.js`, `respostas-novo.js` e `secao20-lacunas.js`), no `LEIAME.txt` e no `hashes.txt`.

### 20.1. As classes das 346, só com as que mudaram [verificado]

**O erro.** A seção 9 dizia 274 ganhos de honestidade e 63 sem alvo, sobre as 346. Na primeira correção, escrevi 333 que mudaram e 13 que não mudaram. As duas contas estavam erradas:
- **As que não mudaram são 17:** as 8 linhas cheias pelo tipo e as 9 linhas cheias para fora (seção 10.1).
- **As que mudaram são 329** = 346 − 17: 297 viram lacuna acima do limite e 32 viram linha cheia pelo tipo.
- **As 4 a mais** eram as 4 linhas cheias para fora com o alvo de fora da lista, que não mudaram. Eu as tinha contado entre os ganhos (274) e deixado fora das que não mudaram (13).

| Das 329 que mudaram | Quantas | Para onde vão |
|---|---|---|
| Perda de alcance | 9 | lacuna acima do limite |
| Ganho de honestidade | 270 | lacuna acima do limite: 265 com alvo só de fora e 5 com alvo do projeto ausente da lista |
| mypy sem alvo | 50 | 32 viram linha cheia pelo tipo (variável); 18 viram lacuna acima do limite (14 `Any`, 4 variável) |
| **Total** | **329** | 297 lacunas + 32 linhas cheias |

| Das 17 que não mudaram | Quantas | Régua |
|---|---|---|
| Cheia pelo tipo | 8 | 7 variável, 1 sem nó |
| Cheia para fora | 9 | 4 com o alvo de fora, 3 variável, 2 sem tipo |

- **De onde vinha o "269":** `alvo_fora_da_lista_so_de_fora` (`…\p3\scripts\analise-recorte.js:96`) contava sobre as 346: as 265 que mudaram mais as 4 linhas cheias para fora que não mudaram.
- **As seções 9 e 19 estão corrigidas.**

### 20.2. As 56 listas que mudam, contra o mypy [verificado]

São as 55 "tracejada (homônimos) → outra lista" e a 1 "única → homônimos" da seção 10.2.

**O método.** `secao20-listas.js` casa a régua como o `todas.js`. Conta um alvo do projeto do mypy como presente na lista quando o arquivo é o mesmo e, além disso, a linha é a `linha` ou a `linha_def` do mypy, ou o rótulo do Librarian é o fim do `fullname`. Saída: `…\p3\secao20\listas.jsonl`.

| Classe | Quantas |
|---|---|
| O alvo certo estava na lista e continua | 25 |
| **O alvo certo estava e saiu (perda de alcance)** | **0** |
| **O alvo certo não estava e entrou (ganho de alcance)** | **25** |
| O alvo do mypy é só de fora | 5 |
| O mypy não dá alvo | 1 |

- **Nenhuma perde alcance.** Em nenhuma das 56 uma candidata saiu da lista: só entraram, sempre um método de `OrderService` (de `polar/order/service.py`, agora lido) ou o `Checkout.is_expired` (`polar/models/checkout.py:347`).
- **As 25 que continuam com o alvo:** 17 `subscription_service.update`, 6 `subscription_service.list` e 2 `subscription_service.update_product_benefits_grants`. Ganharam o homônimo de `OrderService`, e o alvo `SubscriptionService.…` continua.
- **As 5 com alvo só de fora** ganharam `OrderService.update`, que não é o alvo. São `polar/subscription/service.py:626` (`TypedDict.update`), `polar/kit/services.py:42` (`sqlalchemy update`), `polar/kit/versioning.py:415` (`set.update`) e `polar/kit/anonymization.py:7` e `:8` (`HASH.update`).
- **A sem alvo** é `polar/models/oauth2_token.py:84`, `self.is_expired()`. [leitura] O alvo real vem de `OAuth2TokenMixin`, do authlib (`polar/models/oauth2_token.py:4`, `:17`). Nunca esteve na lista, nem antes nem depois.

**Os 25 ganhos de alcance, um a um.** O alvo que entrou é o do mypy:

| Onde | Alvo que entrou |
|---|---|
| `polar/order/endpoints.py:106` | `OrderService.list` (`polar/order/service.py:421`) |
| `polar/order/endpoints.py:258` | `OrderService.update` (`polar/order/service.py:548`) |
| `polar/order/tasks.py:400` | `OrderService.update_product_benefits_grants` (`polar/order/service.py:3176`) |
| `tests/order/test_service.py:289` | `OrderService.list` |
| `tests/order/test_service.py:319` | `OrderService.list` |
| `tests/order/test_service.py:358` | `OrderService.list` |
| `tests/order/test_service.py:367` | `OrderService.list` |
| `tests/order/test_service.py:400` | `OrderService.list` |
| `tests/order/test_service.py:431` | `OrderService.list` |
| `tests/order/test_service.py:442` | `OrderService.list` |
| `tests/order/test_service.py:490` | `OrderService.list` |
| `tests/order/test_service.py:531` | `OrderService.list` |
| `tests/order/test_service.py:612` | `OrderService.update` |
| `tests/order/test_service.py:671` | `OrderService.update` |
| `tests/order/test_service.py:693` | `OrderService.update` |
| `tests/order/test_service.py:742` | `OrderService.update` |
| `tests/order/test_service.py:785` | `OrderService.update` |
| `tests/order/test_service.py:4554` | `OrderService.update` |
| `tests/order/test_service.py:7520` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7560` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7582` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7619` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7666` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7694` | `OrderService.update_product_benefits_grants` |
| `tests/order/test_service.py:7727` | `OrderService.update_product_benefits_grants` |

### 20.3. As 27 chamadas `super` sem régua [verificado]

**O que são.** Todas são a chamada interna `super()` de um `super().método(…)`. O Librarian a liga como linha cheia para fora, pelo escopo: `["out_of_project", "full", true, "scope"]`. O alvo é o `super` do Python (`builtins.super`). A chamada de fora, `super().método(…)`, é outra chamada.

**Como cada uma foi conferida:**
1. **No fonte, a linha de cada uma** tem `super()` como receptor (a lista abaixo).
2. **Nenhum `super` do projeto:** um grep em cada arquivo por `def super`, `super =`, `import … super`, `as super` e `global super` não acha nada. Um grep em todo o `server/` por `def super`, `super =` no início da linha e `builtins.super =` também não.
3. **A régua não tem essas chamadas:** o `tipos-polar-hoje.jsonl` não tem nenhuma linha com o texto `super` (0 de 131.343). A chamada de fora aparece como `__init__`, com o motivo `nao_ref` (a `SuperExpr` do mypy); por exemplo, `polar/order/service.py:180`.

**O que o grep não pega:**
- um `super` posto de forma dinâmica: `setattr(builtins, "super", …)`, `globals()["super"] = …`, `exec` ou `eval`;
- um `super` vindo de fora do `server/`: por exemplo, um `sitecustomize`, um plugin ou um pacote instalado que troque o builtin ao importar;
- um `from x import *` que traga um nome `super` (nenhum dos três arquivos tem import com `*`, mas o grep não segue o que um `*` traz de outro módulo).

[leitura] Nenhum desses casos aparece no código lido. A conferência vale para o código como está escrito.

| Onde | Linha no fonte | Alvo |
|---|---|---|
| `polar/kit/http.py:192` | `super().__init__()` (classe com base `httpx2.AsyncHTTPTransport`, `:176`) | `super` (builtin) |
| `polar/order/service.py:180` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:191` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:198` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:209` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:219` | `super().__init__(message, 422)` | `super` (builtin) |
| `polar/order/service.py:229` | `super().__init__(message, 409)` | `super` (builtin) |
| `polar/order/service.py:236` | `super().__init__(message, 404)` | `super` (builtin) |
| `polar/order/service.py:243` | `super().__init__(message, 404)` | `super` (builtin) |
| `polar/order/service.py:250` | `super().__init__(message, 409)` | `super` (builtin) |
| `polar/order/service.py:259` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:266` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:273` | `super().__init__(message)` | `super` (builtin) |
| `polar/order/service.py:280` | `super().__init__(message, 409)` | `super` (builtin) |
| `polar/order/service.py:294` | `super().__init__(message, 402)` | `super` (builtin) |
| `polar/order/service.py:306` | `super().__init__(message, 402)` | `super` (builtin) |
| `polar/order/service.py:323` | `super().__init__(message, 402)` | `super` (builtin) |
| `polar/order/service.py:331` | `super().__init__(` | `super` (builtin) |
| `polar/order/service.py:344` | `super().__init__(` | `super` (builtin) |
| `polar/order/service.py:356` | `super().__init__(` | `super` (builtin) |
| `polar/order/service.py:366` | `super().__init__("Payment method does not exist …")` | `super` (builtin) |
| `polar/order/service.py:379` | `super().__init__(message, 429)` | `super` (builtin) |
| `polar/order/service.py:386` | `super().__init__(message)` | `super` (builtin) |
| `polar/worker/_asyncio.py:46` | `super().__init__(daemon=True, name="event-loop-watchdog")` (base `threading.Thread`, `:25`) | `super` (builtin) |
| `polar/worker/_asyncio.py:221` | `super().__init__()` (base `AsyncIO`, de `dramatiq.middleware.asyncio`, `:12`, `:212`) | `super` (builtin) |
| `polar/worker/_asyncio.py:227` | `super().before_worker_boot(broker, worker)` | `super` (builtin) |
| `polar/worker/_asyncio.py:241` | `super().after_worker_shutdown(broker, worker)` | `super` (builtin) |

### 20.4. A conciliação de 211, 267 e 271, e de 196, 252 e 256 [verificado]

**O número real são as 271** chamadas fora dos 7 arquivos cuja resposta sai de "lacuna sem candidata" (`todas.js`, pela API): 15 viram linha cheia por import e **256** viram tracejada (186 únicas e 70 homônimos). As duas outras contas são subconjuntos dela.

| Conta | O que conta | Quantas | Dentro das 271 | Tracejadas |
|---|---|---|---|---|
| 211 (medição) | o grafo passa de 0 candidatas pelo nome a alguma (`analise-recorte.js:43`) | 211 | 211 | 196 = 211 − 15 |
| 267 (régua) | a lacuna sem candidata cujo alvo do mypy está num dos 7 arquivos | 267 | 267 | 252 = 267 − 15 |
| **271 (real)** | a resposta sai de lacuna sem candidata | **271** | 271 | **256** = 271 − 15 |

**Por que o 211 fica 60 abaixo:**
- **59** já tinham, no grafo de referência, 1 candidata pelo nome. Era uma função de mesmo nome, não um método: `create_subscription_order` (23 chamadas), `trigger_payment` (20), `process_dunning_order` (7), `generate_invoice` (4), `create_order_balance` (3) e `void_pending_orders_for_subscription` (2).
  - As funções estão em `polar/order/tasks.py:173, 295, 499, 364, 570`, e `generate_invoice` em `polar/order/endpoints.py:332`, entre outros.
  - Numa chamada `order_service.x()`, a resposta não as conta e saía lacuna sem candidata. No run novo, entra o método de `OrderService` e a chamada vira tracejada.
  - Pelo grafo, a conta de candidatas vai de 1 para 2, e por isso a medição não a pegou.
- **1** é `server.run()` (`polar/worker/_health.py:225`, a PL-109). No grafo já havia candidata pelo nome; a resposta não a contava.

**Por que o 267 fica 4 abaixo:**
- **3** `order_service.acquire_payment_lock` (`tests/order/test_service.py:6952, 6978, 6998`). O mypy dá o alvo com o tipo `Var`, porque o método é decorado por `@asynccontextmanager` (`polar/order/service.py:397`), e a régua descarta os `Var`.
- **1** é `server.run()`, cujo alvo pelo mypy é de fora (uvicorn), não um dos 7 arquivos.

**Fechando:**
- 271 = 208 (nas duas contas) + 3 (só no 211) + 59 (só no 267) + 1 (em nenhuma).
- 256 = 196 + 59 + 1 = 252 + 3 + 1.

### 20.5. As lacunas acima do limite no recorte: 203, 297 e o total real [verificado]

**O método.** `respostas-novo.js` pergunta à API do binário de hoje a resposta de todas as 18.203 chamadas do run novo do recorte (`20261219-002215`), em 1.911 s. `secao20-lacunas.js` conta as respostas `above_candidate_limit` e marca:
- se cada uma está na população do portão (`L.pool`, `tools/precisao/lib.js:131-139`);
- de que lado fica pelo mypy.

Saídas: `…\p3\secao20\respostas-novo.jsonl`, `lacunas.json` e `lacunas.jsonl`.

**O que cada número conta:**
- **203** (seção 4) são as lacunas acima do limite dentro da população do portão: as 2.971 chamadas `obj.metodo()` de produção, sem testes, sem `self.m()` e só com receptor de nome simples (`lib.js:136-138`). É a coluna `above_candidate_limit` da tabela da população do relatório do portão.
- **297** (seção 10.2) são as chamadas fora dos 7 arquivos que *passaram* de tracejada a lacuna acima do limite, testes inclusive. É uma transição, não um total.
- **O total real** são **374** lacunas acima do limite, entre as 18.203 chamadas do run novo:

| De onde vêm | Quantas |
|---|---|
| Passaram de tracejada a lacuna (as 297 das 346, fora dos 7) | 297 |
| Já eram acima do limite no run de referência (fora dos 7; todas `super().…(…)`) | 47 |
| Nos 7 arquivos, agora lidos (22 `super().…(…)` e 8 outras) | 30 |
| **Total** | **374** |

| Onde | Quantas |
|---|---|
| Produção, na população do portão | 203 (196 fora dos 7 e 7 nos 7) |
| Produção, fora da população (receptor `super()`, `x["k"].get`, `a.b.c.get`…) | 73 |
| Testes | 98 |

**A divisão em `_projeto` e `_fora`.** A RD-241 divide pela verdade validada (`aboveLimit`, `tools/precisao/portao.js:81-84`), e a verdade só existe na amostra. Fora dela, uso o mypy no lugar da verdade: o alvo num arquivo do `git ls-files` da raiz é do projeto. **É uma proposta, não a verdade validada.**

| Lado, pelo mypy | Recorte inteiro | Na população do portão (203) |
|---|---|---|
| `_projeto` | **14** | 13 |
| `_fora` | **272** | 172 |
| O mypy não diz | **88** | 18 |

- **As 14 do projeto** são as 9 perdas de alcance e as 5 de alvo do projeto ausente da lista (seção 9).
  - Na população ficam 13. A 14ª é `tests/order/test_service.py:3450`, de teste.
  - As 14: `polar/subscription/endpoints.py:170, 205, 245, 270, 295, 324, 462, 526`; `tests/order/test_service.py:3450`; `polar/subscription/service.py:813`; `polar/order/endpoints.py:172, 338, 364, 388`.
- **As 88 que o mypy não diz:**
  - **69** são `super().…(…)`: 47 fora dos 7 e 22 nos 7. O mypy as marca `nao_ref`. O alvo é o método da classe base, que pode ser do projeto ou de fora, e a régua não diz qual.
  - **15** têm o receptor `Any`.
  - **4** têm o receptor numa variável.
- **Na amostra** (seção 4), são 14 `lacuna_acima_do_limite_fora` e 0 `_projeto` no recorte.

### 20.6. A projeção das marcas novas sobre a linha de base `9db1036a…` [verificado nas contas, leitura no efeito]

**Como o portão compara.**
- A comparação com a linha de base usa só as chamadas que estão **na amostra dos dois lados** (`comparable`, `tools/precisao/portao.js:402-405`).
- Uma chamada muda de categoria só se está na amostra da linha de base e na de agora (`:416`).
- As cheias certas são `correta + fora_certa`, sobre essa mesma base comum (`:419-421`).

**O que acontece com as marcas novas gravadas, contra a `9db1036a…`:**
- **As 8 que viram artefato** (PL-056, 059, 152, 155, 156, 159, 171 e 174) saem da amostra de agora e deixam de entrar na comparação. Não contam como mudança, nem como chamada sumida: o teste de chamada sumida é a categoria `ocorrência não encontrada`, e elas continuam no run.
- **PL-080, 084 e 092** voltam à amostra como `correta`. Mas na `9db1036a…` são artefatos, e não estão na amostra dela. **Por isso a volta delas não entra na comparação contra a `9db1036a…`**: as cheias certas comparadas ficam em 86 contra 86.
- **A volta das três só aparece na linha de base regravada**, de 86 para **89** cheias certas (46 `correta` + 43 `fora_certa`).
- **As chamadas que mudam de categoria** contra a `9db1036a…` são as mesmas 20 da P3, para as mesmas categorias. A previsão da P4 contra a `9db1036a…` é, portanto, o mesmo mapa de `tools/precisao/previsao-passo-05f2-p3.json` (as chaves `polar`, `hc` e `rt`). Não mexi no arquivo.
- **PL-109 e PL-187** continuam artefatos, com as categorias novas na marca, e não contam dos dois lados.

**As contagens do Polar:**

| Polar | correta | link_falso | candidatos_falsos | ambigua | sem_candidato | fora_certa | lacuna_projeto | lacuna_fora | total | cheias certas |
|---|---|---|---|---|---|---|---|---|---|---|
| Linha de base `9db1036a…` (amostra de 180) | 43 | 0 | 33 | 26 | 35 | 43 | 0 | 0 | 180 | 86 |
| P3, com as marcas de hoje (amostra de 180) | 43 | 0 | 19 | 32 | 29 | 43 | 0 | 14 | 180 | 86 |
| P4, comparado com a `9db1036a…` (as 172 comuns) | 43 | 0 | 17 | 26 | 29 | 43 | 0 | 14 | 172 | 86 |
| P4, a linha de base regravada (amostra de 175) | **46** | 0 | **17** | **26** | **29** | 43 | 0 | **14** | **175** | **89** |

**Chamada a chamada,** da linha de base `9db1036a…` à linha de base regravada:

| Chamadas | Na `9db1036a…` | Na regravada | Por quê |
|---|---|---|---|
| PL-076, 077, 079, 081, 083, 085, 087, 088, 090, 091, 093, 094, 136, 148 (14) | candidatos_falsos | lacuna_acima_do_limite_fora | as 14 da seção 5.1 |
| PL-151, 158, 167, 170, 172, 175 (6) | sem_candidato | ambigua | as 6 da seção 5.1 |
| PL-056, 059 (2) | candidatos_falsos | artefato (não conta) | marca nova: candidatos_falsos no recorte / lacuna_acima_do_limite_fora no inteiro |
| PL-152, 155, 156, 159, 171, 174 (6) | ambigua | artefato (não conta) | marca nova: ambigua no recorte / lacuna_acima_do_limite_projeto no inteiro |
| PL-080, 084, 092 (3) | artefato (não conta) | correta | a marca sai: correta no recorte e no inteiro |
| PL-109, 187 (2) | artefato | artefato | a marca muda de categoria (seção 11.1) |

**Conferindo as contas:**
- `candidatos_falsos`: 33 − 14 − 2 = 17.
- `ambigua`: 26 + 6 − 6 = 26.
- `sem_candidato`: 35 − 6 = 29.
- `correta`: 43 + 3 = 46.
- `lacuna_fora`: 0 + 14 = 14.
- Total: 180 − 8 + 3 = 175.

[leitura] Contra a linha de base regravada, um portão sem previsão deve sair sem nenhuma chamada mudando de categoria, como no fecho da P1.
