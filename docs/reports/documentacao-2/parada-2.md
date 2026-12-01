# Documentação 2, Parada 2: o que foi escrito e a validação do schema

**Data:** 01/12/2026. **Sobre:** `245e7ef`. **Base:** o que o usuário validou na Parada 1 ([parada-1.md](parada-1.md), seção 6).

**O que não mudou [verificado]:** código, fixtures, `crates/`, `tools/`, `.studio`, Healthchecks e ray tracer. `git status --short -- crates tools .studio` não lista nada; nenhum comando desta sessão abriu a `.studio` nem os projetos analisados. O portão, os testes e as baterias não rodaram: nada de código mudou.

## 1. Arquivos mudados

| Arquivo | O que entrou |
|---|---|
| `docs/plano/decisoes.md` | `:1` e `:3` (RD-1 a RD-76); `## RD-74` (`:1002`), `## RD-75` (`:1029`), `## RD-76` (`:1041`): o texto do anexo sem mudança, mais "Fechado na documentação 2, Parada 1" (na 74 e na 76) e "Onde entra no repositório" |
| `docs/plano/contrato/delivery-v0.schema.json` | `RelationKind` (`:56`) e `CallKind` (`:60`) em `$defs`; o aviso `RELATION_KIND_NOT_COMPUTED` (`:92-104`: `cut`, `details.relation_kind` obrigatório, sem `continue_from`, fora do ciclo da lacuna); `call_kind` na candidata (`:131`) e no veredito (`:169`); `relation_kind` obrigatório na ligação (`:151`); a condição do `call_kind` (`:184-203`) |
| `docs/plano/desenho.md` | "Ajuste da decisão 74" (`:109`), com a regra do prazo da emenda; a cópia do schema, idêntica ao arquivo (`diff`: sem diferença) |
| `docs/plano/contrato/exemplos/` (nova) | `hc-76.refeito-2026-12-01.json`, `vec-len.refeito-2026-12-01.json` e `LEIAME.md` ("refeitos em 01/12/2026; não são os exemplos conferidos na época"; o que é ilustrativo) |
| `docs/plano/PLANO.md` | `:5` (RD-1 a RD-76); passo 4b na tabela (`:26`); o passo 6 dependendo de "3, 4, 4b e 5"; as RD-66 a 74 nas linhas dos passos 0, 1, 2, 3, 6, 7 e 8; "As cinco classes de relação" (`:34`); a dependência de controle e a RD-75 em "Depois do passo 8" (`:64-65`) |
| `docs/plano/spec-01-remocao.md` | RD-73: `:5`, `:13`, a linha nova da `tela-estado` (`:46`), o critério (`:66`), o risco (`:80`) |
| `docs/plano/spec-02-ingles-e-catalogo.md` | RD-74: `:13`; o tipo de relação no catálogo (`:21`); o prazo da emenda (`:22`); o `relation` de hoje = `call_kind` (`:59`) |
| `docs/plano/spec-03-ids.md` | RD-66, 67, 69: `:5`, `:13`, os descritores por linguagem (`:29-31`), o trait do `impl` (`:34`), a lambda (`:35`), a unidade de coluna (`:36`), o critério (`:65`), o risco (`:76`) |
| `docs/plano/spec-04-marca-de-teste-e-unique.md` | `:5`; as 26 (a) vão para o 4b (`:41`) |
| `docs/plano/spec-04b-tipo-escrito.md` (nova) | o texto do apêndice A da Parada 1, com a linha "as 26 (a) não são os 26 fatos de agente" |
| `docs/plano/spec-06-ligacoes-guardadas.md` | `:5`, `:13`; o tipo de relação e o `call_kind` no veredito guardado (`:27`); os 40 pares (`:39`) |
| `docs/plano/spec-07-percurso-e-entrega.md` | `:13`; as ligações com o tipo de relação (`:37`); os avisos dos tipos não calculados (`:38`); o critério (exemplos e `relation_kind`); o prazo da emenda (`:75`) |
| `docs/plano/spec-08-front-simples.md` | `:13`; terceiros sem CDN (`:30`); o critério ("nem nada a um CDN") |
| `docs/plano/00-estado.md` | data; "Decisões: 76"; "Documentação 2: fechada" (`:22`); "Próximo trabalho": o passo 1 (`:28`); a seção "Registrado para as specs" saiu (tudo entrou) |
| `CLAUDE.md` | `:3` (RD-1 a RD-76) |

## 2. A validação do schema

**Validador [verificado]:**
- **Procurei um já instalado, sem achar.** `python3` e `python` são os atalhos da Microsoft Store, não um Python; `py` não existe; a virtualenv do gabarito (`C:\Users\beatl\librarian-gabaritos\venv-hc`) não tem o `jsonschema`; não há `ajv` global (`npm ls -g`) nem em `tools/precisao/node_modules`.
- **Instalei o `ajv-cli` 5.0.0** (com o `ajv` 8.20.0) e o `ajv-formats` 3.0.1 em `/tmp/doc2-ajv` (`C:\Users\beatl\AppData\Local\Temp\doc2-ajv`), nada global e nada no repositório:
  ```
  cd /tmp/doc2-ajv && echo '{"private":true}' > package.json && npm install --no-audit --no-fund ajv-cli@5.0.0 ajv-formats@3.0.1
  ```
- **Os comandos**, na raiz do repositório, com `A=/tmp/doc2-ajv/node_modules/.bin/ajv` e `S=docs/plano/contrato/delivery-v0.schema.json`:
  ```
  $A compile  --spec=draft2020 -c ajv-formats -s $S
  $A validate --spec=draft2020 -c ajv-formats -s $S -d "docs/plano/contrato/exemplos/*.refeito-2026-12-01.json"
  $A validate --spec=draft2020 -c ajv-formats --errors=line -s $S -d <caso>
  ```

**Resultados [verificado]:**

| O quê | Esperado | Resultado |
|---|---|---|
| O schema | válido | `schema … is valid`, saída 0 |
| `hc-76.refeito-2026-12-01.json` | válido | `valid`, saída 0 |
| `vec-len.refeito-2026-12-01.json` | válido | `valid`, saída 0 |
| 1. `call` sem `call_kind` na candidata | falha | `invalid`, saída 1: `/links/0/verdict/candidates/0` "must have required property 'call_kind'" |
| 2. `field_read` com `call_kind` | falha | `invalid`, saída 1: `/links/0/verdict/candidates/0`, `#/else/…/items/not` "must NOT be valid" |
| 3. `RELATION_KIND_NOT_COMPUTED` com `continue_from` | falha | `invalid`, saída 1: `/notices/1`, `#/then/not` "must NOT be valid" |
| 4. o mesmo aviso sem `details.relation_kind` | falha | `invalid`, saída 1: `/notices/1/details` "must have required property 'relation_kind'" |

**Dois casos a mais (pedido do usuário, 01/12/2026):**

| O quê | Esperado | Resultado |
|---|---|---|
| 5. `call` com `target: "OUT_OF_PROJECT"` e sem `call_kind` (a partir da HC-76, com o veredito trocado) | passa | `valid`, saída 0 |
| 6. `call` com uma candidata sem `call_kind` (a partir do `vec-len`, com o veredito virado tracejada) | falha | `invalid`, saída 1: `/links/0/verdict/candidates/0` "must have required property 'call_kind'" |

O exemplo `vec-len.refeito-2026-12-01.json` não traz `call_kind` (`grep` sem resultado): é a linha cheia para fora, onde a falta quer dizer "não determinado".

Nos quatro primeiros casos, nenhum passou. Cada um derivou do exemplo da HC-76, com uma mudança só, e foi gravado em `/tmp/doc2-casos/` (fora do repositório).

**Um ajuste no caminho:** a primeira compilação passou, mas o `ajv`, em modo estrito, avisou (sem falhar) que faltava `type` nas subcondições novas. Acrescentei `"type": "object"` e `"type": "array"` nelas; a compilação ficou sem avisos, e o resultado dos exemplos e dos casos acima é o da versão final. As duas cópias, a do desenho e a do contrato, continuam idênticas (`diff`).

## 3. Achados desta parada (para você decidir; nada foi decidido)

1. **O passo 2 e o prazo da emenda.** A RD-74 diz que, a partir do primeiro código que ler ou gravar o contrato, qualquer mudança vira versão nova. O passo 2 já é esse primeiro: o teste "catálogo do código = catálogo do schema" (`spec-02`, item 1) lê o contrato. Mas o próprio passo 2 tem de mudar o schema: o `CatalogId` vira `enum` e o `basis` vira lista fechada (RD-58, "Para depois"). Pela regra, isso seria um v1. *Leitura minha:* essas mudanças já estavam previstas no v0 desde a RD-58, e a regra pode valer só depois delas ("a partir do fim do passo 2"); mas é você quem decide. Hoje a spec-02 (`:22`) só repete a regra, sem resolver o caso.
2. **O `traversal` não tem um valor para "fora do projeto".** A spec-07 diz que a linha cheia para fora "aparece como ponta 'fora do projeto'" (`spec-07:26`), mas a lista do `traversal` no schema não tem esse valor (`followed`, `not_followed`, `followed_by_agent_choice`, `followed_all_dashed`, `not_followed_discarded`). O exemplo `vec-len` usa `not_followed`, que a spec-07 reserva para a tracejada sem visto. Isso já estava assim antes desta sessão. Proposta: decidir na Parada 1 do passo 7, ou já, como emenda ao v0 enquanto a emenda vale.
3. **Os exemplos têm valores ilustrativos** (hashes, ids de prova, edição, o `reason` da tracejada, o descritor do binário do ray tracer), listados no `LEIAME.md`. Eles conferem a forma, não um run.

**Resolvido (usuário, 01/12/2026), achado 1:** o prazo vale a partir do fim do passo 2. No passo 2, só são correções do v0 as que a RD-58 deixou abertas (`decisoes.md:809`): o catálogo e o `basis` como listas fechadas. Qualquer outra mudança no contrato, no passo 2 ou depois, é versão nova. Isso inclui identificar a pessoa do visto (`by`), que a mesma linha da RD-58 deixa para quando o Librarian for a uma empresa. Ajustados: a RD-74 ("A forma"), o "Ajuste da decisão 74" do desenho, a spec-02 (`:22`); para não contradizerem, também a spec-07 (`:75`) e o `00-estado.md`. 

**Resolvido (usuário, 01/12/2026), achado 2, como RD-77:** o `traversal` ganha `out_of_project`, exigido quando o alvo é `OUT_OF_PROJECT` e só aí; o `not_followed` fica só para a tracejada sem visto; emenda ao v0. O `vec-len` passou a usar `out_of_project`. Validação com o mesmo `ajv`:

| O quê | Esperado | Resultado |
|---|---|---|
| O schema | válido | válido, saída 0 |
| Os dois exemplos | passam | `valid`, saída 0 |
| 7. Alvo `OUT_OF_PROJECT` com `not_followed` (a partir do `vec-len`) | falha | `invalid`, saída 1: `/links/0/traversal` "must be equal to constant" (`out_of_project`) |
| 8. Tracejada com `out_of_project` (a partir da HC-76) | falha | `invalid`, saída 1: `/links/0/verdict` "must have required property target" |
| Casos 1 a 4 e 6, de novo | falham | saída 1 nos cinco |
| Caso 5 de novo | — | agora falha, e é o esperado: ele usava `not_followed` num alvo `OUT_OF_PROJECT`. Refeito com `out_of_project` (5b): `valid`, saída 0 |

**Ajuste da RD-77 e RD-78 (usuário, 01/12/2026, antes do commit):** os valores da tracejada (`not_followed`, `followed_by_agent_choice`, `followed_all_dashed`, `not_followed_discarded`) só com a certeza `dashed`; o `traversal` ganha `gap` para a lacuna (a proposta era `unresolved`; alinhado à certeza `gap`, `delivery-v0.schema.json:160`), exigido na lacuna e só nela. Não há exemplo de lacuna no repositório; os casos de lacuna ficaram só em `/tmp`. Todos de novo:

| Caso | Esperado | Resultado |
|---|---|---|
| Schema; os dois exemplos | válidos | válidos, saída 0 |
| 1 a 4, 6, 7, 8 | falham | saída 1 nos sete, pelos mesmos motivos de antes |
| 5 (`not_followed` em `OUT_OF_PROJECT`) | falha | saída 1 |
| 5b | passa | saída 0 |
| 9. Linha cheia com `not_followed` | falha | saída 1: `/links/0/verdict/certainty` deve ser `dashed` |
| 10. Lacuna com `not_followed` | falha | saída 1: `/links/0/verdict/certainty` deve ser `dashed` |
| 11. Lacuna com `gap` | passa | saída 0 |
| 12. Linha cheia com `gap` | falha | saída 1: `/links/0/verdict/certainty` deve ser `gap` |

**RD-79 (usuário, 01/12/2026, antes do commit):** o `traversal` ganha `cut` (a ligação em que o percurso parou por `DEPTH_LIMIT` ou `NODE_LIMIT` entra na entrega). Todos os casos de novo:

| Caso | Esperado | Resultado |
|---|---|---|
| Schema; os dois exemplos | válidos | válidos, saída 0 |
| 1 a 10 e 12 (sem o 5b e o 11) | falham | saída 1, pelos mesmos motivos de antes |
| 5b, 11 | passam | saída 0 |
| 13. Linha cheia para o projeto com `cut` | passa | saída 0 |
| 14. Tracejada com `cut` (a HC-76) | passa | saída 0 |
| 15. Lacuna com `cut` | falha | saída 1: `/links/0/traversal` deve ser `gap` (a regra da RD-78 dispara antes) |
| 16. Alvo `OUT_OF_PROJECT` com `cut` (o `vec-len`) | falha | saída 1: `/links/0/traversal` deve ser `out_of_project` (a regra da RD-77 dispara antes) |

O `ajv` para no primeiro erro de cada caso; nos casos 15 e 16, a regra própria do `cut` (o último item do `allOf`) também recusa, mas a mensagem mostrada é a da regra anterior.

## 4. O que validar

- O texto escrito em cada arquivo da seção 1 (`git diff` e os três arquivos novos: `spec-04b-tipo-escrito.md`, `contrato/exemplos/`, este relatório).
- A validação da seção 2.
- Os achados 1 e 2 da seção 3: decidir agora ou registrar para o passo 2 e o passo 7.

Commit único, só depois do "validado". Mensagem proposta (sem acentos, sem coautoria):

```
documentacao 2: RD-74 a RD-76, RD-66 a RD-73 nas specs, passo 4b e tipo de relacao no contrato v0
```
