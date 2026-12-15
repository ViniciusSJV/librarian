# Passo 5f, Parada 2: o lote 2 (E2 e E7)

**Sessão de validação, 14/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 1 a 3; RD-226, RD-231). Sem código em `crates/` e sem mexer em `tools/precisao/`.

## 1. O que foi entregue

- **[lote-2.md](lote-2.md):** as 40 chamadas do E2 (25) e do E7 (15), numa tabela com as colunas da spec e uma ficha por chamada.
  - Primeiro as 18 de "fonte obrigatório": as 15 do E7 (RD-231) e 3 do E2 em que o mypy não dá alvo (PL-034, PL-042, PL-044).
  - Depois as outras 22 do E2.
- **Os dados:** [dados/notas-lote-2.json](dados/notas-lote-2.json), a leitura do fonte. O lote é gerado pelo `monta-lote.js` com a relação da API (`api-201.json`, adendo da Parada 1, seção 7).
- **O lote 1:** a conferência do preenchimento ficou em [parada-1.md](parada-1.md), seção 8.
- **Fora do Git:** `lote-2-gerado.md` em `C:\Users\beatl\librarian-gabaritos\passo-05f\`, a cópia de antes do preenchimento, para o diff (anotado no `LEIAME.txt`).

## 2. As conferências

- **Na abertura e no fim desta parada** [verificado]:
  - o clone em `d15f7e7`, sem nenhuma mudança;
  - a `.studio` original: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`;
  - o recorte em `%TEMP%`: `polar-d2` `77d5301b…`, com 266 arquivos.
- **O E2, no fonte** [verificado]:
  - os 17 nomes importados vêm de bibliotecas: `decimal`, `datetime`, `sqlalchemy.orm`, `pydantic`, `pytest`, `time_machine` e `dataclasses`. O `server/` não tem módulo com nenhum desses nomes no nível de cima; existe o pacote `polar/kit/extensions/sqlalchemy`, mas o `from sqlalchemy …` é absoluto e vai à biblioteca (texto corrigido em 15/12/2026, seção 10);
  - os 8 builtins (`list`, `any`, `super`, `str`, `isinstance`, `len`, `set`, `int`) não têm nenhum vínculo no arquivo nem parâmetro com o mesmo nome no `def` em volta;
  - nenhum é o caso da RD-202 (um nome do projeto tomado como de fora).
- **O E7, no fonte** [verificado]:
  - **`actor`:** é a função do próprio Polar em `polar/worker/__init__.py:76`, que embrulha o `dramatiq.actor`. As 8 ocorrências estão escritas em `@actor(…)`, como decorador.
  - **`enqueue_job`:** `polar/worker/__init__.py:20-26` o reexporta de `polar/worker/_enqueue.py:388`, sem redefinir.
  - **`router`:** é um `APIRouter` do Polar (`polar/routing.py:23`), que é o `_CustomAPIRouter` de `polar/kit/routing.py:185`. Ele herda do `fastapi.APIRouter` e só redefine o `__init__` (`:186-190`), então o `.get` que roda é o do FastAPI.
- **A API** (`api-201.json`) [verificado]:
  - as 25 do E2 caem na lista `out_of_project`, com certeza `full`;
  - as 8 `@actor` saem `decorates`, as 5 `enqueue_job` saem `calls`, e as 2 `@router.get` são tracejadas com 5 candidatas (`decorates`).

## 3. As contagens do lote (se as propostas forem aceitas)

| Estrato | Chamadas | Categoria pela conta do portão |
|---|---:|---|
| E2 | 25 | `fora_certa` 25 |
| E7 | 15 | `correta` 13 (8 `actor` com `relacao: decora`, 5 `enqueue_job`); `candidatos_falsos` 2 (PL-136, PL-148) |

- **Nenhum `link_falso` proposto** (RD-232).
- **Nenhum artefato proposto.** As 2 das 47 do lote (PL-136 e PL-148, grupo G1) dão `candidatos_falsos` nos dois lados: no recorte, tracejada sem a verdade entre as candidatas; no inteiro, lacuna acima do limite com a verdade `externo` (`portao.js:74`).
- **O mypy concorda** com a proposta nas 35 em que dá alvo e não discorda do Librarian.
  - Nas 2 do `router.get`, ele discorda do Librarian, e o fonte lhe dá razão.
  - Nas 3 restantes, ele não dá alvo: PL-034 e PL-044 ("variável", os atributos do `pytest.mark`), e PL-042, que não tem registro, porque o mypy registra o `super().__init__` e não o `super()` em si.

## 4. As dúvidas

1. **O `relacao: decora` nas 8 `@actor`** [verificado]. Sem ele, a conta dá `link_falso`, porque a API diz `decorates` e a regra exige as duas coisas juntas (`portao.js:49`, DEC-40). Se você corrigir uma delas, mantenha o `relacao`.
2. **O `relacao: decora` nas 3 de fora escritas como decorador** (PL-044, PL-136 e PL-148). Pus por coerência com a DEC-40. A conta não o lê: numa linha cheia para fora ou numa tracejada, a relação não conta. Se preferir só `externo`, a categoria não muda.
3. **O nome do alvo de fora** é texto livre, como no Healthchecks (`Django: Form.is_valid`). Escrevi `biblioteca: nome`, com o caminho do mypy encurtado (ex.: `sqlalchemy: orm.mapped_column`). A conta só olha se é `externo`.

## 5. O que você valida

- Em [lote-2.md](lote-2.md), as duas últimas colunas de cada linha: **verdade** (`ok` ou a correção) e **como conferiu** (`fonte` ou `tabela`).
- As 18 primeiras são de fonte obrigatório: as 15 do E7 e PL-034, PL-042 e PL-044.
- Para conferir no fonte:
  - **`@actor`:** `polar/worker/__init__.py:76`;
  - **`enqueue_job`:** `polar/worker/__init__.py:20-26` e `polar/worker/_enqueue.py:388`;
  - **`router.get`:** `polar/subscription/endpoints.py:64`, `polar/routing.py:23` e `polar/kit/routing.py:185-192`.
- Quando terminar, avise "lote 2 preenchido".

## 6. O que mudou em cada crate (RD-91)

Nenhum crate mudou. Nesta parada, mudou só `docs/reports/passo-05f/`: entraram `lote-2.md`, `parada-2.md` e `dados/notas-lote-2.json`, e o `parada-1.md` ganhou a seção 8.

## 7. As correções antes do preenchimento (14/12/2026, pedidas pelo usuário)

O usuário conferiu o lote 2 no fonte, com uma segunda conferência feita por outro agente, e pediu três correções nas fichas.

1. **O `enqueue_job`** (PL-138, PL-139, PL-140, PL-141, PL-144). A ficha dizia "o único do `server/`", e estava errado: há também o método `JobQueueManager.enqueue_job` (`polar/worker/_enqueue.py:86`, na classe de `:71`) [verificado]. Agora a ficha diz: "o único no nível do módulo; há um método homônimo em `JobQueueManager` (`:86`), que o import de `polar.worker` não alcança". A pergunta que decide registra a conta: a API dá 1 candidata, e o medidor 2. A verdade não muda.
2. **A linha do nome nos imports de várias linhas.** O `vinculo.js` citava a linha em que o import abre; agora cita a linha do nome, com a de abertura entre parênteses [verificado]. As citações corrigidas no lote 2:

   | Chamadas | Antes | Agora |
   |---|---|---|
   | PL-035 (`Field`) | `polar/subscription/schemas.py:7` | `:14` |
   | `actor`: PL-137, PL-143, PL-146, PL-147, PL-150 | `polar/order/tasks.py:24` | `:29` |
   | `actor`: PL-142, PL-149 | `polar/subscription/tasks.py:16` | `:21` |
   | `actor`: PL-145 | `polar/receipt/tasks.py:11` | `:16` |
   | `enqueue_job`: PL-139 | `polar/subscription/tasks.py:16` | `:22` |
   | `enqueue_job`: PL-141 | `polar/receipt/tasks.py:11` | `:17` |

   Os outros imports do lote são de uma linha só e já citavam a linha certa. **O lote 3** será escrito com o `vinculo.js` corrigido, que dá a linha do nome.

   **No lote 1, já validado, o mesmo erro está em 4 citações**, sem efeito na verdade. Não as mudei:
   - PL-002: `tests/subscription/test_service.py:107`, que deveria ser `:124`;
   - PL-004: `polar/receipt/generator.py:9`, que deveria ser `:12`;
   - PL-011: `tests/subscription/test_service.py:100`, que deveria ser `:101`;
   - PL-029: `tests/subscription/test_service.py:100`, que deveria ser `:103`.

   A justificativa vai para a fixture; a decisão de corrigir é do usuário.
3. **Os `candidates` do PL-136 e do PL-148** (a ficha dizia 7 e listava 5). Para responder, a API foi pedida de novo para as 201, como no adendo da Parada 1, agora guardando o `candidates`.
   - **A rodada:** uma cópia nova (`%TEMP%\librarian-precisao-za6okK`, só a chave `polar-d2`, 266 arquivos, 235 MB), o binário das fontes `184761be…` e 115 s. A saída está em `api-201-v2.json`; as listas, as relações e a leitura do `classify` saem iguais às da primeira rodada nas 201. A cópia foi listada e apagada no fim; o recorte original ficou `77d5301b…` antes e depois [verificado].
   - **O que cada número conta:**
     - A API dá **5**, as 5 da lista. É o número que o portão lê (`tools/precisao/lib.js:164`) e o que vai para a fixture (`linha_de_base.candidates`).
     - O medidor dá **7**: todas as declarações chamadas `get` no grafo do recorte (`crates/librarian-ingest/src/graph/v2.rs:202`, "how many declarations the written name matched").
     - As 2 a mais são as funções de endpoint `get (polar/subscription/endpoints.py:151)` e `get (polar/order/endpoints.py:159)`. Cada linha é um `@router.get("/{id}", …)` sobre um `async def get(` (`:158` e `:166`), e uma chamada com receptor não as alcança.
   - **Não falta candidata na lista**, e nenhuma das 7 é o `get` do FastAPI: o grafo só tem declarações do projeto [verificado].
   - **Em toda a amostra:** em 36 das 201, o número do medidor é maior que o da API. Em toda tracejada, o `candidates` da API é igual ao número de alvos.
   - **A ficha** agora mostra os dois números quando diferem: "`candidates` 5 na API (o que o portão lê) e 7 no medidor (todas as declarações com o nome)".

**Duas correções no gerador**, que não mudam nenhuma verdade nem categoria:
- o `{texto}` das notas sai numa linha só (no PL-045, o texto da chamada tinha várias linhas e quebrava a ficha);
- a célula da tabela tira o `\r`.

O `lote-1.md` não foi gerado de novo: gerado com o `api-201-v2.json`, só a redação da linha do `candidates` mudaria, com os mesmos números (`lote-1-v2.md`, fora do Git).

## 8. O lote 2 preenchido (14/12/2026)

**Como foi preenchido.** A pedido do usuário, `ok` e `fonte` nas 40 linhas da tabela do `lote-2.md` corrigido. Desfazendo só as duas colunas, o arquivo fica idêntico byte a byte à cópia de antes do preenchimento (`lote-2-gerado.md`, fora do Git). O diff tem 40 linhas a mais e 40 a menos, de PL-031 a PL-055 e de PL-136 a PL-150 [verificado].

**A conferência** [verificado]:
- **As duas colunas:** as 40 linhas têm as duas preenchidas.
- **O fonte obrigatório:** as 18 estão como `fonte`, nenhuma como `tabela`; as outras 22 também estão como `fonte`.
- **As correções:** nenhuma. As 40 estão `ok`, então nenhuma verdade ficou ambígua; vale a proposta de cada ficha, com as correções de texto da seção 7.
- **A categoria pela conta do portão** (sobre a resposta da API, `api-201-v2.json`; o `confere-categoria.js` dá 0 de 201 com leitura diferente da API):
  - E2: `fora_certa` 25;
  - E7: `correta` 13 e `candidatos_falsos` 2 (PL-136, PL-148).
- **Os casos de atenção:** nenhum `link_falso` (RD-232) e nenhum artefato do recorte.

**Somando os lotes 1 e 2** (85 chamadas): `correta` 43, `fora_certa` 40, `candidatos_falsos` 2.

## 9. A correção de texto no lote 1 (14/12/2026, pedida pelo usuário)

As 4 citações de import do lote 1 (seção 7, item 2) foram corrigidas para a linha do nome. A correção é só de texto, no "No fonte" e na justificativa da proposta de cada ficha, e no `dados/notas-lote-1.json`:

| Chamada | Antes | Agora |
|---|---|---|
| PL-002 | `tests/subscription/test_service.py:107` | `:124` |
| PL-004 | `polar/receipt/generator.py:9` | `:12` |
| PL-011 | `tests/subscription/test_service.py:100` | `:101` |
| PL-029 | `tests/subscription/test_service.py:100` | `:103` |

**O que não mudou** [verificado]:
- a verdade e a validação do usuário: as 45 linhas continuam `| ok | fonte |`;
- o resto do `lote-1.md`. O diff contra a cópia de antes (`lote-1-antes-linhas.md`, fora do Git) tem 8 linhas a mais e 8 a menos, duas por chamada, e só o número da linha muda.

## 10. A correção de texto no lote 2 (15/12/2026, pedida pelo usuário)

Uma frase dizia que o `server/` não tem módulo com o nome da biblioteca. Para o `sqlalchemy`, estava errada como escrita: existe o pacote `polar/kit/extensions/sqlalchemy` [verificado]. O `from sqlalchemy …` é absoluto e vai à biblioteca, então a verdade não muda.

- **O que mudou:** a frase nas fichas PL-032, PL-039, PL-040 e PL-050 do `lote-2.md`, no `dados/notas-lote-2.json` e na seção 2 deste relatório.
- **O que não mudou** [verificado]: a tabela do `lote-2.md`, com as duas colunas do usuário, está idêntica à de antes. O diff tem 4 linhas. A cópia de antes é `lote-2-antes-sqlalchemy.md`, fora do Git.

**Completada na Parada 6 (15/12/2026, pedida pelo usuário):** o pacote do projeto também se alcança por import relativo, como em `polar/kit/db/postgres.py:16`. As 4 fichas e o `dados/notas-lote-2.json` dizem isso agora. A conclusão e a tabela não mudam [verificado].
