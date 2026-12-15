# Passo 5f, Parada 4: o lote 4 (E8, E10 e E11)

**Sessão de validação, 15/12/2026** ([spec-05f](../../plano/spec-05f-verdade-do-polar.md), itens 1 a 3; RD-226, RD-227, RD-231). Sem código em `crates/` e sem mexer em `tools/precisao/`.

## 1. O que foi entregue

- **[lote-4.md](lote-4.md):** as 41 chamadas do E8 (25), do E10 (15) e do E11 (1), com uma ficha por chamada.
  - Primeiro as 28 de "fonte obrigatório": 22 das 47 e as 6 do arquivo não lido.
  - Depois as outras 13: 10 do E8 (PL-153, PL-154, PL-157, PL-160 a PL-163, PL-166, PL-169, PL-173) e 3 do E10 (PL-188, PL-190, PL-198).
  - **N** marca as 6 `order_service.…` (RD-227): PL-151, PL-158, PL-167, PL-170, PL-172 e PL-175.
- **Os dados:** [dados/notas-lote-4.json](dados/notas-lote-4.json), a leitura do fonte.
- **O lote 3:** as decisões, as correções e a conferência do preenchimento estão em [parada-3.md](parada-3.md), seções 7 e 8.
- **Fora do Git:** `lote-3-corrigido.md` e `lote-4-gerado.md` em `C:\Users\beatl\librarian-gabaritos\passo-05f\` (anotados no `LEIAME.txt`).

## 2. As conferências

- **Nesta parada** [verificado]:
  - o clone em `d15f7e7`, sem nenhuma mudança;
  - a `.studio` original: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`;
  - o recorte em `%TEMP%`: `polar-d2` `77d5301b…`, com 266 arquivos.
- **Por script, sobre o fonte** [verificado]:
  - a linha de cada alvo tem o `def` com o nome do método ou da função (ou o decorador logo acima);
  - a linha de cada import citado com o texto do import tem o nome;
  - nas chamadas em teste, nenhuma linha entre o `def` do teste e a chamada cita o nome do método entre aspas, a forma em que um mock aparece. O método não pega um mock vindo de um fixture de outro arquivo;
  - nenhuma das 13 classes dos receptores tem subclasse no `server/`, lendo também as bases em várias linhas. O método não pega uma classe criada em tempo de execução;
  - os 8 arquivos dos alvos e das classes fora do recorte não estão na edição do recorte (`sources.jsonl`).

## 3. As contagens do lote (se as propostas forem aceitas)

| Estrato | Chamadas | Categoria no recorte | Artefatos (RD-226) |
|---|---:|---|---|
| E8 | 25 | `ambigua` 19; `sem_candidato` 6 (as não lidas) | nenhum |
| E10 | 15 | `sem_candidato` 9; `fora_certa` 3; `candidatos_falsos` 2; `ambigua` 1 | 12 |
| E11 | 1 | `sem_candidato` 1 | 1 |

**Os 13 artefatos**, pela mudança de categoria do recorte para o inteiro:

| Recorte → inteiro | Chamadas |
|---|---|
| `sem_candidato` → `correta` | PL-189, PL-191, PL-193, PL-194, PL-195, PL-196, PL-199, PL-200 |
| `sem_candidato` → `ambigua` | PL-186, PL-201 |
| `candidatos_falsos` → `ambigua` | PL-187, PL-197 |
| `ambigua` → `correta` | PL-192 |

- **Nenhum `link_falso`**, no recorte nem no inteiro (RD-232).
- **Os artefatos até aqui:** 3 do lote 3 e 13 deste, 16 ao todo. Das 47, faltam 5, todas no lote 5 (PL-109 a PL-112 e PL-176). A previsão era cerca de 18.

## 4. As dúvidas

1. **O `@overload` (PL-174 e PL-187).** O `get_by_id` tem três declarações: duas `@overload`, só com a assinatura, e o corpo. Proponho o corpo, pelo critério da PL-078: a verdade é o que roda.
   - Na PL-174, o mypy aponta a primeira `@overload` (`polar/kit/repository/base.py:322`), e proponho `:343`. As duas estão entre as candidatas, então a conta dá `ambigua` com qualquer uma.
   - Na PL-187, proponho `polar/organization/repository.py:141`. Nenhuma das três declarações está no recorte, e a conta é a mesma com qualquer uma.
2. **As 6 `order_service.…` não são artefatos.** O arquivo não é lido nem no recorte nem no inteiro, então a conta dá `sem_candidato` nos dois. A causa é a RD-227, e não o recorte.
3. **Uma frase errada no lote 2, a corrigir se você quiser.** A seção 2 do `parada-2.md` diz que o `server/` "não tem módulo com nenhum desses nomes", e a lista inclui o `sqlalchemy.orm`. Existe o pacote `polar/kit/extensions/sqlalchemy` [verificado]. A verdade não muda: o import `from sqlalchemy…` é absoluto, e esse pacote só se alcança pelo caminho inteiro ou por import relativo, como em `polar/kit/db/postgres.py:16`. A mesma frase está em 4 fichas do `lote-2.md` (PL-032, PL-039, PL-040, PL-050) e no `dados/notas-lote-2.json`. Não mexi no texto do lote 2.

## 5. O que você valida

- Em [lote-4.md](lote-4.md), as duas últimas colunas de cada linha: **verdade** (`ok` ou a correção) e **como conferiu** (`fonte` ou `tabela`).
- As 28 primeiras são de fonte obrigatório.
- Para conferir no fonte:
  - **`subscription_service`:** `polar/subscription/service.py:636` e `:5482`;
  - **`order_service`:** `polar/order/service.py:396`, `:2775` (o `except` que o leitor não lê) e `:4028`;
  - **PL-174:** `polar/order/tasks.py:411` e `polar/kit/repository/base.py:322`, `:332` e `:343`;
  - **PL-186:** `polar/tax/calculation/__init__.py:83-86` e `:362`;
  - **PL-187:** `polar/subscription/service.py:3719` e `polar/organization/repository.py:118` e `:129` (os `@overload`) e `:141` (o corpo);
  - **PL-192:** `polar/payment/repository.py:28-33` e `polar/kit/repository/base.py:243-245`;
  - **PL-197:** `polar/subscription/service.py:892` e `polar/customer/repository.py:376`;
  - **PL-201:** `polar/subscription/service.py:2646-2648`, `polar/models/subscription_update.py:120` e `polar/enums.py:121`;
  - **as funções `create_…`:** `tests/fixtures/random_objects.py:562`, `:1125`, `:1308`, `:1454` e `:1494`.
- Quando terminar, avise "lote 4 preenchido".

## 6. O que mudou em cada crate (RD-91)

Nenhum crate mudou. Nesta parada, mudou só `docs/reports/passo-05f/`: entraram `lote-4.md`, `parada-4.md` e `dados/notas-lote-4.json`; o `lote-3.md` e o `dados/notas-lote-3.json` foram corrigidos, e o `lote-3.md`, preenchido; o `parada-3.md` ganhou as seções 7 e 8.

## 7. As decisões e as correções antes do preenchimento (15/12/2026)

O usuário conferiu o lote 4, com uma segunda opinião de outro agente (só leitura; concordou com as 41 e confirmou o preenchimento do lote 3).

**As decisões do usuário:**
1. **`@overload` (PL-174, PL-187; a dúvida 1 da seção 4).** A verdade é a definição com corpo; uma declaração `@overload`, só com a assinatura, não é alvo. Completa a decisão da Parada 3 (a verdade é o que roda) e vai junto com ela ao `decisoes.md`, como a RD-233, no fechamento. Entra em "Para acompanhar": o Librarian lista as `@overload` como candidatas separadas da mesma função.
2. **O texto do lote 2 (a dúvida 3):** corrigido ([parada-2.md](parada-2.md), seção 10).

**As correções de texto** (a verdade não muda) [verificado]:

| Chamada | O que mudou na ficha |
|---|---|
| PL-187 | Os `@overload` de `polar/organization/repository.py` estão em `:118` e `:129` (os `def` em `:119` e `:130`); o corpo, em `:141`. Corrigido também na seção 5 deste relatório |
| PL-192 | O alvo (`polar/kit/repository/base.py:243`) está no recorte; o que falta nele é a classe do receptor (`polar/payment/repository.py:28`). Na Parada 6, o motivo da marca de artefato diz isso |
| PL-174, PL-187 | A pergunta que decide registra a decisão sobre o `@overload` |

## 8. O lote 4 preenchido (15/12/2026)

**Como foi preenchido.** A pedido do usuário, com o `dados/preenche.js`: `ok` nas 41; `fonte` nas 28 obrigatórias; `tabela` nas outras 13. Desfazendo só as duas colunas, o arquivo fica idêntico ao de antes do preenchimento (`lote-4-corrigido.md`, fora do Git) [verificado].

**A conferência** [verificado]:
- **As duas colunas:** as 41 linhas têm as duas preenchidas, e nenhuma de fonte obrigatório está como `tabela`.
- **As correções:** nenhuma verdade mudou.
- **As categorias** (o `confere-categoria.js` dá 0 de 201 com leitura diferente da API) são as da seção 3.
- **Os casos de atenção:** nenhum `link_falso` (RD-232) e 13 artefatos do recorte.

**Somando os lotes 1 a 4** (166 chamadas): `correta` 43, `fora_certa` 43, `candidatos_falsos` 37, `ambigua` 27, `sem_candidato` 16.

## 9. A frase do `sqlalchemy`, completada (15/12/2026)

A pedido do usuário, como no lote 2: as fichas PL-188, PL-190 e PL-198, o `dados/notas-lote-4.json` e a dúvida 3 da seção 4 dizem agora que o pacote `polar/kit/extensions/sqlalchemy` também se alcança por import relativo, como em `polar/kit/db/postgres.py:16`. O `from sqlalchemy…` das três é absoluto e vai à biblioteca. A verdade, a fixture e as colunas do usuário não mudam [verificado]. O lote de antes está em `lote-4-antes-relativo.md`, fora do Git.
