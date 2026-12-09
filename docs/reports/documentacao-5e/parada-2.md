# Documentação 5e, Parada 2: a escrita

**Data:** 09/12/2026. **Base:** `main` em `01f6dcb` (o passo 5d fechado). **Decisões:** RD-199 a RD-209, com o texto do usuário, e a RD-210, do chat (seção 5).

## 1. Antes da escrita: as duas conferências pedidas

### 1.1 O recorte escolhido (RD-200) [verificado]

O recorte D mais `polar/receipt` e `polar/credit_note` foi gerado numa cópia da `.studio` em `%TEMP%` (`librarian-precisao-Zq2qKH`, run `20261209-212519`). A tabela está em [parada-1.md](parada-1.md), seção 12.6.
- Os módulos acrescentados são os das classes `ReceiptGenerator` (`polar/receipt/generator.py:173`) e `CreditNoteGenerator` (`polar/credit_note/generator.py:136`): 10 arquivos, 888 linhas.
- **(a)** O grafo tem 223 MB (o D tinha 220 MB), e o `loadGraph` lê em 0,7 s.
- **(b)** As 3 linhas cheias falsas (`polar/invoice/generator.py:620`, `:658`, `:660`) saem tracejadas (`homonym`, `DISPATCH_BODIES`), com as mesmas candidatas do Polar inteiro.
- **(c)** As 23 linhas cheias de `repository.update`/`create` não mudam. Entram 3 do mesmo tipo, vindas dos módulos novos (`polar/credit_note/service.py:87`, `:123`; `polar/receipt/service.py:111`). Nenhuma das 26 é falsa.

### 1.2 A função citada como valor e as 47 do receptor [verificado no código; a R1, por leitura]

Os detalhes estão em [parada-1.md](parada-1.md), seções 12.7 e 12.8.
- **O grafo já guarda "função citada como valor"**, como ocorrência ligada pelo nome.
  - É um nó `name_reference` (`crates/librarian-ingest/src/extractors/python.rs:811-816`), ligado por arestas `name_candidate` (`crates/librarian-ingest/src/graph.rs:392-401`) e mostrado no "quem usa" como uso pelo nome (`crates/librarian-ingest/src/graph/uses.rs:51-52`, `:276-281`).
  - Não passa pelo import nem pela regra. Só é guardado quando o nome tem declaração nas pastas analisadas, e não diz quem recebe o valor.
  - No recorte há 187 ocorrências que vão para funções. O `Depends(get_db_read_session)` de `polar/subscription/endpoints.py:88` não está entre elas: `get_db_read_session` mora fora do recorte.
- **A R1, sozinha no import, não pega as 48 `super().x(…)`.** No recorte escolhido as 47 viraram 53: 48 `super()` e 5 dos mixins.
  - Para pegar as `super()`, a R1 precisa chegar à base de classe: `base`, `crates/librarian-ingest/src/resolve.rs:1730`, hoje junta "nada" e "de fora" em `Base::Outside`.
  - As 5 dos mixins não passam por import: ficam com o limite da RD-209.
  - A spec escreve os dois casos (item 1 de "O que muda").

## 2. O que foi escrito

| Arquivo | O quê | O que validar |
|---|---|---|
| [docs/plano/spec-05e-polar.md](../../plano/spec-05e-polar.md) (novo) | A spec, no formato da spec-05d | O recorte (seção "O projeto e o recorte"); a R1 e a R2 com os lugares do código e a base de classe (item 1 de "O que muda"); a regra do `src/` (item 2); os testes (item 3); os limites (RD-188, RD-203, RD-204, RD-209); as paradas, com o `venv-polar` no começo da Parada 1; a amostra; o critério de pronto |
| [docs/plano/decisoes.md](../../plano/decisoes.md) | As RD-199 a RD-209 (`:2323-2446`); o título (`:1`) e a linha do estado (`:3`) | Que o texto é o seu, só com a forma das anteriores. Os nomes de código ganharam crases; "Onde entra" virou "Onde entra no repositório"; os três itens da decisão da RD-209 viraram lista |
| [docs/plano/PLANO.md](../../plano/PLANO.md) | O intervalo (`:5`); a linha do 5e com o link da spec (`:32`); a linha nova do 5f (`:33`); o 6 depende do 5f (`:34`); no passo 7, os três avisos (`:35`); a nota dos singletons (`:40`); o custo medido nas duas ideias da RD-189 e RD-190 (`:90-91`) | As linhas 32 a 35 e 40 |
| [docs/plano/00-estado.md](../../plano/00-estado.md) | O cabeçalho (`:3`); as decisões (`:8`); a documentação 5e (`:135-145`); o próximo trabalho e a ordem (`:147-152`); "Para acompanhar" sem o item do 5d (RD-205) e com o porte do Polar (`:154-157`); "Dados fora do Git" (`:173`) | O próximo trabalho e a ordem 5e → 5f → 6 → 7 → 8 |
| `CLAUDE.md` | O intervalo, `RD-1 a RD-209` (`:3`) | — |
| `README.md`, `README.pt-BR.md` | A linha do 5f na tabela dos passos (`README.md:126`, `README.pt-BR.md:130`) | A frase e a analogia do 5f |
| [parada-1.md](parada-1.md) | As seções 12.6 a 12.8; a seção 11, com a cópia nova | — |
| este relatório (novo) | | |

## 3. Pontos para você decidir

1. **A linha do 5d nos READMEs** ainda dizia "planejado", com o 5d fechado. Mudei para "feito" (`README.md:124`, `README.pt-BR.md:128`), junto da linha do 5f. Se preferir não mexer, desfaço.
2. **O estado da spec:** escrevi "aguarda a validação do usuário" (`spec-05e-polar.md:3`). A spec-05d dizia "validada pelo usuário em 09/12/2026". Com o seu "validado", troco a linha antes do commit.
3. **Quem sorteia a amostra:** pus o sorteio na Parada 2 do 5e (a seção "A amostra para o 5f"), e a validação no 5f. A RD-207 diz "Onde entra: spec do 5e; o passo da verdade do Polar", e a RD-208 recusou a validação como última parada do 5e. O sorteio no 5e é leitura minha.
4. **A R1 e a R2 no Rust:** a spec deixa para a Parada 1 do 5e medir se há caso no ray tracer e dizer se entram no Rust ou ficam como limite escrito. As RD-201 e RD-202 só falam do Python.
5. **O nome do campo do detalhe** de "módulo do projeto fora das pastas analisadas" (RD-201) e o do campo das raízes nas `Settings` ficam para a Parada 1 do 5e (em inglês, RD-20).

## 4. O que mudou em cada crate (RD-91)

**Nenhuma crate mudou.** Nada de código, fixtures, linha de base ou `.studio` original. A `.studio` original tem os mesmos três hashes do começo da sessão: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…` (`documentacao-5e\hash-depois-parada2.json`). Nada foi instalado. O clone do Polar está limpo, em `d15f7e7`.

Os scripts novos da medição (`recorte5e.js`, `recorte5e-det.js`, `recorte5e-tab.js`) e as saídas ficaram em `C:\Users\beatl\librarian-gabaritos\documentacao-5e\`, com o `LEIAME.txt` atualizado.

## 5. As respostas do usuário e a RD-210 (09/12/2026)

**Os cinco pontos da seção 3:**
1. O 5d como "feito" nos READMEs fica.
2. A spec continua "aguarda a validação do usuário" até a validação.
3. O sorteio fica no 5e e a validação no 5f. **Condição:** o sorteio é feito depois das mudanças de código do 5e, sobre o binário e o recorte finais, e a comparação com o Polar inteiro (os artefatos do recorte, RD-209) também roda com o código novo. Escrito na spec, em "A amostra para o 5f" e na Parada 2.
4. A R1 e a R2 no Rust ficam para a Parada 1 do 5e. A spec anota que a RD-210 traz um workspace Rust com vários crates (item 1 de "O que muda").
5. Os nomes dos campos ficam para a Parada 1 do 5e.

**Também na spec:** a R1 até a base de classe (o `super()`, `resolve.rs:1730`) entra na previsão do portão do 5e (Parada 1 e "O que o portão de precisão mede"). **No passo 7 do PLANO:** junto do aviso da RD-203, a nota de que a "função citada como valor" hoje se liga só pelo nome, sem import (`extractors/python.rs:811-816`, `graph.rs:392-401`).

**A RD-210, decisão do usuário no chat:** um segundo projeto Rust, grande, depois do 5f e antes do 6, com a verdade validada. Onde entrou:
- `docs/plano/decisoes.md`: o texto, no formato das anteriores; o título e a linha do estado.
- `docs/plano/PLANO.md`: a linha "O segundo projeto Rust (a nomear)", depois do 5f; o 6 depende dela.
- `docs/plano/00-estado.md`: o item na documentação 5e, o próximo trabalho e a ordem 5e → 5f → o segundo projeto Rust → 6 → 7 → 8.
- Os READMEs: a linha correspondente na tabela dos passos.
- A dependência na spec do 5e.

Os intervalos passaram a "RD-1 a RD-210" (`CLAUDE.md`, `PLANO.md`, `00-estado.md`, `decisoes.md`).

## 6. As correções da spec pedidas antes do commit (09/12/2026)

1. **Critério de pronto:** as chamadas a um módulo do projeto com raiz conhecida não saem linha cheia, nem para fora nem para o projeto; saem lacuna `NO_CANDIDATE_IN_PROJECT` com o detalhe, ou tracejada pela regra do nome.
2. **O gabarito de tipos:** o mypy roda sobre o Polar inteiro, com as dependências do `venv-polar`, e é comparado só nas chamadas do recorte. Além das discordâncias das linhas cheias, conta o alcance perdido: as tracejadas e as lacunas em que o mypy dá um alvo só, por estrato (E1 a E11) e por motivo, com exemplos. O número do E8 decide os singletons antes ou depois do 6 (RD-204). Entrou também no critério de pronto, nas paradas e nas conferências do usuário.
3. **A amostra e os artefatos do recorte:** o sorteio vem depois das mudanças de código do 5e, sobre o binário e o recorte finais. O Polar inteiro da marca de artefato do recorte (RD-209) é gerado de novo com o código do 5e.
4. **O inventário dos builtins do 3.14:** se der diferente de `PYTHON_BUILTINS`, a sessão para (RD-197, decisão do usuário). Entrou na Parada 1 e nos riscos.
5. **A RD-210** está no `decisoes.md`, no PLANO (a linha depois do 5f; o 6 depende dela), no `00-estado.md` e nos dois READMEs. A ordem é 5e → 5f → o segundo projeto Rust → 6 → 7 → 8. A seção "Dependências" da spec diz que depois do 5f vem o segundo projeto Rust, e só depois o 6.
