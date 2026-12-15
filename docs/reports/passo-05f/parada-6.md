# Passo 5f, Parada 6: a fixture, os artefatos e as contagens

**Sessão de validação, 15/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 4 e 5; RD-226, RD-231, RD-232). Sem código em `crates/`. Em `tools/precisao/`, só a fixture nova. É a última parada desta sessão; falta a sessão de código (Parada 7 e fechamento).

## 1. O que foi entregue

- **[tools/precisao/fixtures/amostra-polar.json](../../../tools/precisao/fixtures/amostra-polar.json):** as 201 chamadas, de `PL-001` a `PL-201`, na ordem da `amostra-5f.json`, no formato da RD-231.
  - A verdade vem da coluna "verdade" dos lotes: `ok` em 199 e a correção do usuário em 2 (PL-181 e PL-183). **Desde a Parada 7a:** `ok` em 196 e a correção em 5 (mais as PL-103, 106 e 108; [parada-7.md](parada-7.md), seção 1).
  - O `verdade_validada_por` segue a RD-155: 183 conferidas no fonte e 18 sobre a tabela.
  - A certeza é `alta` nas 201.
  - Dois campos novos: `artefato_do_recorte` (`null`, ou o grupo, as duas categorias e o motivo) e `registro_5e` (o mypy e a resposta do inteiro, só registro).
- **[dados/monta-fixture.js](dados/monta-fixture.js):** monta e confere a fixture. Se alguma conferência falha, não grava.
- **O lote 5:** as decisões, as correções e a conferência do preenchimento estão em [parada-5.md](parada-5.md), seções 7 e 8.
- **[docs/plano/00-estado.md](../../plano/00-estado.md):** a validação feita, o que falta e os itens novos de "Para acompanhar".
- **Fora do Git:** `parada-6-resumo.json`, `lote-2-antes-relativo.md`, `lote-5-corrigido.md` e `lote-4-antes-relativo.md` em `C:\Users\beatl\librarian-gabaritos\passo-05f\` (anotados no `LEIAME.txt`).

## 2. As contagens previstas do Polar no portão

Sem os artefatos, que não contam (RD-226):

| Estrato | Na amostra | Artefatos | Contam | `correta` | `fora_certa` | `ambigua` | `candidatos_falsos` | `sem_candidato` | `link_falso` |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| E1 | 30 | 0 | 30 | 30 | 0 | 0 | 0 | 0 | 0 |
| E2 | 25 | 0 | 25 | 0 | 25 | 0 | 0 | 0 | 0 |
| E3 | 20 | 0 | 20 | 0 | 0 | 3 | 17 | 0 | 0 |
| E4 | 20 | 3 | 17 | 0 | 0 | 4 | 13 | 0 | 0 |
| E5 | 25 | 4 | 21 | 0 | 0 | 0 | 0 | 21 | 0 |
| E6 | 15 | 0 | 15 | 0 | 15 | 0 | 0 | 0 | 0 |
| E7 | 15 | 0 | 15 | 13 | 0 | 0 | 2 | 0 | 0 |
| E8 | 25 | 0 | 25 | 0 | 0 | 19 | 0 | 6 | 0 |
| E9 | 10 | 1 | 9 | 0 | 0 | 0 | 1 | 8 | 0 |
| E10 | 15 | 12 | 3 | 0 | 3 | 0 | 0 | 0 | 0 |
| E11 | 1 | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| **Total** | **201** | **21** | **180** | **43** | **43** | **26** | **33** | **35** | **0** |

- **Nenhum `link_falso`**, no recorte nem no inteiro: não há decisão da RD-232 a tomar.
- **As cheias certas** são 86 (`correta` 43 e `fora_certa` 43).
- É previsão: o portão ainda não rodou com o Polar. A Parada 7 compara com a primeira rodada.

## 3. Os artefatos do recorte

São **21 das 47**, contra a previsão de cerca de 18 (`docs/reports/documentacao-5f/parada-1.md:67`). A diferença são as 3 `SQLAlchemyMiddleware.get()`, que a previsão dava como `candidatos_falsos` nos dois. As outras 26 das 47 dão a mesma categoria nos dois lados e contam.

| Chamada | Estrato | Grupo | Onde | Recorte | Inteiro | Motivo (o da fixture) |
|---|---|---|---|---|---|---|
| PL-080 | E4 | G1 | `polar/order/tasks.py:146` | `candidatos_falsos` | `ambigua` | duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro |
| PL-084 | E4 | G1 | `polar/subscription/tasks.py:318` | `candidatos_falsos` | `ambigua` | duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro |
| PL-092 | E4 | G1 | `polar/order/tasks.py:531` | `candidatos_falsos` | `ambigua` | duas causas: o limite de candidatas (no recorte as homônimas cabem, e sai tracejada; no inteiro passam do limite, e sai lacuna acima do limite) e o arquivo do alvo não lido pelo leitor de Python (RD-227): a verdade não está entre as candidatas do recorte, nem no grafo do inteiro |
| PL-109 | E5 | G4 | `polar/worker/_health.py:225` | `sem_candidato` | `candidatos_falsos` | a verdade é de fora do projeto; no recorte sai lacuna sem candidata; no inteiro há mais homônimos que o limite, e sai lacuna acima do limite |
| PL-110 | E5 | G2b | `tests/subscription/test_service.py:13070` | `sem_candidato` | `candidatos_falsos` | a verdade é de fora do projeto; no recorte não há nenhum homônimo, e sai lacuna; no inteiro há um homônimo errado, e sai tracejada sem a verdade |
| PL-111 | E5 | G2a | `polar/billing_interval/service.py:195` | `sem_candidato` | `ambigua` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas |
| PL-112 | E5 | G2b | `polar/worker/_httpx.py:19` | `sem_candidato` | `candidatos_falsos` | a verdade é de fora do projeto; no recorte não há nenhum homônimo, e sai lacuna; no inteiro há um homônimo errado, e sai tracejada sem a verdade |
| PL-176 | E9 | G2b | `polar/invoice/_renderer_bootstrap.py:12` | `sem_candidato` | `candidatos_falsos` | a verdade é de fora do projeto; no recorte não há nenhum homônimo, e sai lacuna; no inteiro há homônimos errados, e sai tracejada sem a verdade |
| PL-186 | E10 | G2a | `polar/order/amounts.py:70` | `sem_candidato` | `ambigua` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas |
| PL-187 | E10 | G1 | `polar/subscription/service.py:3720` | `candidatos_falsos` | `ambigua` | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro há mais candidatas que o limite, e sai lacuna acima do limite |
| PL-189 | E10 | G2a | `polar/worker/aws_lambda.py:31` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-191 | E10 | G2a | `tests/order/test_endpoints.py:350` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-192 | E10 | G2a | `polar/receipt/service.py:43` | `ambigua` | `correta` | a classe do receptor (PaymentRepository, polar/payment/repository.py:28) está fora do recorte, e sai tracejada; no inteiro, linha cheia pelo tipo. O alvo (polar/kit/repository/base.py:243) está nos dois |
| PL-193 | E10 | G2a | `tests/subscription/test_service.py:3664` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-194 | E10 | G2a | `tests/order/test_service.py:476` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-195 | E10 | G2a | `tests/subscription/test_endpoints.py:478` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-196 | E10 | G2a | `tests/subscription/test_endpoints.py:377` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-197 | E10 | G3 | `polar/subscription/service.py:900` | `candidatos_falsos` | `ambigua` | o arquivo do alvo está fora do recorte: no recorte a tracejada só tem homônimos errados; no inteiro a lista é maior e tem o alvo |
| PL-199 | E10 | G2a | `polar/subscription/service.py:2556` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-200 | E10 | G2a | `tests/subscription/test_endpoints.py:3117` | `sem_candidato` | `correta` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai linha cheia |
| PL-201 | E11 | G2a | `polar/subscription/service.py:2678` | `sem_candidato` | `ambigua` | o arquivo do alvo está fora do recorte: lá sai lacuna; no inteiro o alvo existe, e sai tracejada com ele entre as candidatas |

## 4. As conferências

Todas pelo `monta-fixture.js`, com 0 falhas [verificado]:
- **A ordem:** a `occKey` de cada `PL-NNN` é a da mesma posição na `amostra-5f.json`.
- **A validação:** toda linha dos 5 lotes tem as duas colunas; nenhuma de fonte obrigatório está como `tabela`; cada correção da tabela é a da nota.
- **As ocorrências:** as 201 `occKey` são distintas, e cada uma cai numa chamada só do grafo do recorte, com identidade e sem colisão. É a função do próprio portão (`occKeyIdentities`, `tools/precisao/lib.js`).
- **O dono** de cada chamada é o do grafo do recorte.
- **Os alvos do projeto:** os 73 distintos foram procurados na edição do inteiro, pelo rótulo e pela linha. 68 existem; os outros 5 estão em `polar/worker/_sqlalchemy.py` e `polar/order/service.py`, que o leitor de Python não lê (RD-227), e foram conferidos no fonte nos lotes 3 e 4.
- **A conta** é o `classify` tirado do texto do `portao.js`, não uma cópia. O alvo do inteiro é comparado pelo local que vem do id (RD-226).

No fim da parada [verificado]:
- a `.studio` original: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`;
- o recorte em `%TEMP%`: `polar-d2` `77d5301b…`, 266 arquivos;
- o clone em `d15f7e7`, sem mudança.

## 5. A decisão 233, para o `decisoes.md` no fechamento

> **Nota (15/12/2026):** o texto proposto abaixo **não foi o adotado**. Vale a RD-233 do [decisoes.md](../../plano/decisoes.md), com o texto do usuário: ela tem o protocolo sem corpo (item 2) e a recusa, que faltam aqui, e o item do `save_fixture` vale só para a fixture do pytest.

As decisões do usuário nas Paradas 3, 4 e 5, juntas. O texto abaixo é **proposta do agente**; não mexi no `decisoes.md`.

> **RD-233. A verdade de uma chamada é o corpo que roda (usuário, 15/12/2026: passo 5f, Paradas 3 a 5).**
> 1. Um nome que só existe para o verificador de tipos (`if TYPE_CHECKING:`) não é alvo (o `CountryAlpha2`: PL-057, PL-064, PL-067).
> 2. Com `@overload`, o alvo é a definição com corpo; a declaração só com a assinatura não é alvo (PL-174, PL-187).
> 3. Uma função devolvida por outra e chamada depois é o alvo, e não quem a devolveu (o `save_fixture`: PL-100, PL-107).
> 4. Construir um objeto, `Classe(…)` ou `cls(…)`, aponta para a classe, com `instancia` (DEC-39), mesmo sem `__init__` próprio (PL-117).
> 5. Quando a verdade é de fora, ela nomeia o corpo que roda, nunca um método abstrato da base (PL-181, PL-183).

## 6. Para acompanhar (já no `00-estado.md`)

1. **A lacuna acima do limite conta como `ambigua`** quando a verdade é do projeto, mesmo que ela nem esteja no grafo (`tools/precisao/portao.js:74`). São as 3 `SQLAlchemyMiddleware.get()` no inteiro.
2. **As `@overload` saem como candidatas separadas** da mesma função. Na PL-174, as 3 candidatas são as três declarações de um `get_by_id` só.
3. **O `cls(…)` de um `@classmethod` não é ligado** à classe em volta (PL-117, `polar/models/billing_entry.py:151`).
4. **O `polar/merchant_migration/adapters/lemon_squeezy.py`:** conferido. Não é lido, pelo `except` da `:139` (0 símbolos na edição do inteiro), mas **já era um dos 40** da RD-227 (`naolidos-inteiro.txt`, fora do Git). A conta da RD-227 não muda, e por isso não entrou no `00-estado.md` [verificado].

## 7. Para a sessão de código

- **A estimativa da população não deve usar o E10 nem o E11.** A spec (item 6) deixa adaptar a estimativa. No E10 sobram 3 das 15 chamadas, e as 3 são `fora_certa`: projetar isso diria que as 3.464 chamadas do E10 são todas certas, o que é falso, porque as 12 que saíram são justamente as que não saem certas no recorte. O E11 fica vazio. Recomendo deixar os dois fora da estimativa, com o porquê no relatório [leitura]. É decisão pendente do usuário, anotada no "Próximo trabalho" do `00-estado.md`. **Nota (15/12/2026):** decidida depois, como recomendado: RD-234.
- **A `librarian-5e-vjBMmq`** já não existe em `%TEMP%` (esta sessão não a apagou). Restam a `librarian-5e-rtpiP9` e a `librarian-5e-08BJds` para apagar depois do CI verde (RD-230).
- **O `CLAUDE.md:44`** continua para ela.

## 8. A frase do `sqlalchemy` no lote 4: corrigida

A pedido do usuário (15/12/2026), como no lote 2: PL-188, PL-190, PL-198, o `dados/notas-lote-4.json` e a dúvida 3 do `parada-4.md` (o registro está na seção 9 dele). A verdade, a fixture e as colunas do usuário não mudam [verificado]. Não há dúvida aberta.

## 9. O que você valida

- **A lista dos artefatos** (seção 3), com os motivos.
- **As contagens** (seção 2).
- **A fixture:** por exemplo, a PL-080 (artefato com as duas causas), a PL-181 (a sua correção) e a PL-192 (a classe do receptor fora do recorte).
- **O `00-estado.md`:** a linha "Passo 5f (15/12/2026)", o "Próximo trabalho" e os 3 itens novos de "Para acompanhar".
- **O texto da RD-233** (seção 5).

**Validada pelo usuário em 15/12/2026**, com as correções da Parada 7a ([parada-7.md](parada-7.md), seção 1). O commit e o push (`a2a5a39`) foram autorizados antes da validação, para o usuário ler pelo sync e validar numa conversa nova.

## 10. O que mudou em cada crate (RD-91)

Nenhum crate mudou. As fontes do portão continuam `184761be…` (245 arquivos). No passo inteiro até aqui, mudaram `docs/reports/passo-05f/`, a fixture nova e o `00-estado.md`.
