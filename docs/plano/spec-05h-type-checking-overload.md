# Spec do passo 5h: o `TYPE_CHECKING` e as `@overload`

**Estado:** validada pelo usuário em 22/12/2026 (documentação do 5h, Parada 2; RD-280 a RD-290).

**Lê junto:**
- `CLAUDE.md` e [00-estado.md](00-estado.md);
- as RD-280 a RD-290 em [decisoes.md](decisoes.md); também as RD-23, 42, 81, 155, 224, 226, 232, 233 (itens 1 e 3), 238 (condição 5), 241, 243 (item 4), 256 e 260;
- a medição: [documentacao-5h/parada-1.md](../reports/documentacao-5h/parada-1.md), seções 2 a 10 e 15, e [parada-2.md](../reports/documentacao-5h/parada-2.md), seção 1 (o contrato v0 fechado).

O material da medição está em `C:\Users\beatl\librarian-gabaritos\documentacao-5h\` (com `LEIAME.txt` e `hashes.txt`). São o medidor (uma cópia de `crates/` do `5e487c5` com funções só de leitura e o protótipo da regra, ligado por `H5`), os scripts da árvore do CPython, os runs v12 e as saídas. **A pasta fica até o passo fechar.**

## Objetivo

Duas regras da verdade, já decididas na RD-233:
- o nome que só existe em `if TYPE_CHECKING:` não é alvo de uma chamada (item 1);
- com `@overload`, o alvo é a `def` com corpo (item 3).

Antes delas, num commit próprio, a limpeza do código sem uso do studio (RD-280). Nenhuma outra regra. O `from_session` fica para o passo seguinte (RD-285).

## RD que cumpre

- **RD-280** (a limpeza), **RD-281** (os nomes), **RD-282** (onde a regra mora), **RD-283** (o `TYPE_CHECKING` e o detalhe), **RD-284** (as assinaturas sem corpo), **RD-286** (as sobras), **RD-287** (a marca nos guardados), **RD-288** (a origem do `overload` e os limites), **RD-289** (o motivo da lacuna), **RD-290** (a marca no `step`).
- Também: RD-256 (o passo), RD-233, itens 1 e 3, RD-221 (medir o inteiro), RD-224 (o teste que falha com a regra desligada), RD-226 (a marca de artefato), RD-232 (a linha cheia falsa para), RD-243, item 4. Os limites: RD-285, RD-288, RD-289.

## Dependências

Depende do 5g. Depois vêm, nesta ordem:
1. o passo do `from_session` (RD-285);
2. o segundo projeto Rust (RD-210);
3. o 6, que depende deste passo e do passo do `from_session`.

## O que muda

### 0. A limpeza do código sem uso do studio (RD-280, RD-286, RD-287, RD-290), num commit próprio, antes da regra

O inventário está na Parada 1, seção 10, corrigido na seção 15.3. São 79 avisos, todos do binário `librarian-studio`, os mesmos no rustc 1.98.1 desta máquina e no 1.100.1 do CI (run 129). O alvo de teste do mesmo binário dá 3 deles: o `step` e os dois do `criteria_sha256`.

- **Os guardados de propósito** (73 avisos, em quatro módulos; RD-23, RD-81; spec-01, "O que muda", linhas 26, 27, 31, 33 e 34). Eles não se apagam. Cada módulo ganha no topo `#![cfg_attr(not(test), expect(dead_code, reason = "…"))]`, com o `reason` citando as RD-23 e RD-81 e a linha da spec-01 (RD-287):
  - `crates/librarian-studio/src/execution.rs` (36): a Régua e o Medir tudo (ES3, ES6);
  - `crates/librarian-studio/src/questions.rs` (20): a pergunta de desempenho (ES3);
  - `crates/librarian-studio/src/ladder.rs` (12): a Escada e o portão de mudanças (ES6);
  - `crates/librarian-studio/src/instrument.rs` (5): o Medir tudo (ES3).
- **O que essa marca faz de verdade** (RD-287): ela acusa quando nada mais no módulo estiver sem uso. Não acusa item a item, e cala também um item novo sem uso. Isso é aceito porque os módulos estão congelados. A marca é só fora dos testes, porque no alvo de teste o código é usado, e um `expect` sem nada para calar vira `unfulfilled_lint_expectations`.
- **O `step`** (`ladder.rs:241`), sem uso também no alvo de teste, ganha `#[expect(dead_code, reason = "…")]` no próprio item, sem condição, citando as RD-23 e RD-81 e a spec-01 (o laço da Escada, ES6) (RD-290):
  - no binário, cala o `step`, e a marca do módulo continua cumprida pelos outros 11;
  - nos testes, cala o `step`;
  - por ser de um item só, acusa se o `step` voltar a ser usado.
- **As sobras** (6 avisos, RD-286). Sair do binário por `#[cfg(test)]` conta como "a sobra sai". O relatório cita o commit em que cada uma deixou de ser usada:
  - `MAX_PATH_QUESTIONS` e `ask_path` (`crates/librarian-studio/src/store.rs:171`, `:497`) passam a `#[cfg(test)]`, como o `ask` e o `ask_gathered` (`store.rs:474`, `:522`). Deixaram de ser usados no `4386792` (passo 1: a rota `/api/path-questions` saiu; spec-01, linha 44, ES10). Os testes que os usam continuam: `store.rs:2527`, `:2542-2543`, `:4768` e `:6163`;
  - `Verified::criteria_sha256` sai: o campo (`store.rs:219`), o método (`:234`) e a linha que o preenche (`:1161`). Deixou de ser usado no `4386792` (o envio ao modelo saiu; DS3). O valor continua conferido e gravado por variáveis locais (`store.rs:1110-1111`, `:1153`);
  - a reexportação de `gap_names` e `resolve_gap_names` e o `gap_room` (`crates/librarian-studio/src/gap_cycle.rs:7`, `:11`) passam a `#[cfg(test)]`. O ciclo continua guardado no `crates/librarian-evidence/src/gap_cycle.rs` (RD-42). Deixaram de ser usados no `4386792` (o laço da Escada saiu) e foram renomeados no `b91f4a2` (passo 2).
- **O critério desse commit:**
  - `cargo test --workspace --locked` e o build de release sem nenhum aviso (RD-290);
  - o portão com "nenhuma mudança" (RD-280);
  - o CI verde em Ubuntu e Windows.

### 1. Os fatos do arquivo (lidos na carga; RD-282)

- **Um campo novo nos `CallFacts`** (`crates/librarian-ingest/src/resolve.rs`, junto do `singletons` do 5g), montado pelo extrator de Python. É o conjunto das `def` com o decorador `overload` **do `typing` ou do `typing_extensions`** (RD-288):
  - `@overload`, com `from typing import overload` ou `from typing_extensions import overload` no arquivo (com ou sem `as`);
  - `@typing.overload` ou `@typing_extensions.overload`, com o módulo importado (com ou sem `as`).
  
  Um `overload` de outra origem não entra.
- **O `TYPE_CHECKING` já está nos fatos:** o leitor marca as ligações sob `if TYPE_CHECKING:` e sob `if <algo>.TYPE_CHECKING:` (`crates/librarian-ingest/src/extractors/python.rs:608-620`; `Binding.type_checking`, `resolve.rs:341-342`).
- **Sem perfil novo e sem mudar o grafo:** as arestas `name_candidate` continuam no grafo, e o perfil v12, a edição e as edições guardadas não mudam (RD-282). Como as regras do 5d, do 5e e do 5g, a regra vale também ao abrir uma edição antiga.

### 2. A regra do `TYPE_CHECKING` (RD-233, item 1; RD-283)

- **A regra:** a declaração cuja ligação está sob `TYPE_CHECKING` sai das candidatas por nome de uma **chamada**, e das listas por nome que a cadeia usa (`methods_by_name`, `classes_by_name`).
- **Sem candidata, lacuna `NO_CANDIDATE_IN_PROJECT`** (RD-289), pelo caminho de hoje (`resolve.rs:2950-2953`; `crates/librarian-ingest/src/graph/v2.rs:524-527`).
  - **O que a frase quer dizer de fato:** "nenhuma classe, função ou método do projeto pode ser ligada à chamada".
  - A frase fixa ("No declaration of the project matches the call.", `crates/librarian-core/src/catalog.rs:67`) exagera, porque a variável do `else` é uma declaração do projeto com o mesmo nome. O exagero já existe em 420 lacunas de hoje. Está em "Para acompanhar", e a correção vai com a próxima versão do contrato (RD-289).
- **O detalhe da lacuna** (RD-283), no `details` do aviso, como o `module_not_analysed` e o `module_not_read` (`graph/v2.rs:671-677`):
  - `type_checking_only`: a declaração que saiu, só para o verificador, que não roda (ex.: `polar/kit/address.py:49`);
  - quando existir, a ligação do nome que roda, um valor que a regra não lê (ex.: `polar/kit/address.py:55`, `CountryAlpha2 = Annotated[...]` no `else`).
  
  O catálogo e o contrato não mudam: o `details` é objeto livre.
- **Não é tracejada:** o código decide (`TYPE_CHECKING` é `False` em execução), e listar a `:49` seria link falso. A resposta é tracejada só quando as duas ligações podem rodar (ex.: `if sys.platform`).
- **Só nas chamadas:** as referências de tipo (o envelope, `crates/librarian-ingest/src/envelope.rs:312-321`, `:360`) continuam vendo a classe do `TYPE_CHECKING`, que ali é certa (RD-282).
- **A classe do `else`:** se o `else` declarar uma classe de mesmo nome, ela continua candidata e pode dar linha cheia. Hoje, 1 caso (`polar/models/benefit_grant.py:60`), com 0 chamadas.

### 3. A regra das `@overload` (RD-233, item 3; RD-284, RD-288)

- **Com `def` de corpo:** o stub `@overload` com uma `def` irmã (mesmo contêiner, mesmo nome, mesmo tipo, sem `@overload`, com qualquer outro decorador) sai das candidatas por nome e das listas por nome. Fica a irmã.
  - Com uma `def` só na cadeia (`Chain::Methods`, `resolve.rs:2903-2905`), a resposta sai `type`, cheia, inclusive acima do limite, porque a cadeia decide antes do limite.
  - No `m.f()` de um módulo do projeto, sobra uma candidata, e a resposta sai `import`.
- **Sem `def` de corpo** (RD-284): as assinaturas saem também. A chamada vira lacuna `NO_CANDIDATE_IN_PROJECT` (RD-289), com o detalhe `overload_only`: as linhas das assinaturas, "só assinaturas, sem implementação no projeto". Hoje, 0 casos nos três projetos.
- **O Protocol** continua pela regra dele (RD-233, item 2; `resolve.rs:2144`). Em `TaxServiceProtocol.revert` (`polar/tax/calculation/base.py:218-230`), a irmã tem `...` e é a `def` de corpo. As 2 chamadas continuam tracejadas, de 8 para 6 candidatas.
- **O decorador pela origem** (RD-288): só o `overload` do `typing` ou do `typing_extensions` ativa a regra. Um decorador do projeto chamado `overload` (um despachante, por exemplo) não ativa, porque tiraria funções que rodam e daria linha cheia falsa (RD-232).

### 4. As marcas de artefato

- O passo mede o Polar inteiro com a regra, pelo medidor fora do repositório.
- **A previsão:** nenhuma marca muda. Continuam 21, e no inteiro as PL-174 e PL-187 continuam acima do limite.
- Se a medição pedir mudança, o usuário valida antes de gravar, como na RD-259.

### 5. Os testes

Cada caso perigoso tem uma asserção. **"Falha com a regra desligada"** quer dizer: o teste falha se a regra do passo for tirada (RD-224). Os de guarda conferem que a regra não se aplica. Os testes da limpeza são o próprio `cargo test` sem aviso.

| Caso | O que o teste confere | Falha com a regra desligada? |
|---|---|---|
| `class C` sob `if TYPE_CHECKING:`, atribuição `C = …` no `else`, `C()` em outro módulo (a forma do `CountryAlpha2`) | lacuna `NO_CANDIDATE_IN_PROJECT`, com o detalhe das duas linhas | sim (hoje: tracejada `unique`) |
| O mesmo, sob `if typing.TYPE_CHECKING:` | idem | sim |
| `class C` no `if TYPE_CHECKING:` e outra `class C` no `else:`; `C()` em outro módulo | linha cheia para a do `else` | sim (hoje: tracejada com duas) |
| Uma anotação `x: C` com o `C` do `TYPE_CHECKING` | a referência de tipo continua com a classe | não (guarda) |
| `from typing import TYPE_CHECKING as TC` e `if TC:` | como hoje (RD-288) | não (guarda) |
| `if not TYPE_CHECKING:` | como hoje (RD-288) | não (guarda) |
| Duas `@overload` e a `def` de corpo; `f()` no mesmo módulo e `m.f()` de outro | linha cheia para a de corpo | sim (hoje: tracejada com 3) |
| `@overload @classmethod` duas vezes e `@classmethod` com corpo; `C.f()` (a forma do `APIVersion.from_scope`) | linha cheia para a de corpo | sim |
| `class Base` com 2 `@overload` e a de corpo; `class Sub(Base)`; `Sub().m()` | linha cheia para a de corpo da `Base` | sim |
| O método com `@overload` chamado por um singleton (a forma do 5g; `handle_on_session_payment`) | linha cheia, também acima do limite | sim (hoje: tracejada ou acima do limite) |
| `@typing.overload` com `import typing as t` (`@t.overload`) | linha cheia para a de corpo | sim |
| Só assinaturas `@overload` num módulo, sem `def` de corpo; a chamada | lacuna `NO_CANDIDATE_IN_PROJECT`, com o detalhe `overload_only` (RD-284) | sim (hoje: tracejada) |
| Protocol com 2 `@overload` e a irmã `...`, e uma classe que o implementa | sem linha pelo Protocol; a lista perde os stubs | sim (a lista) |
| Um decorador `overload` do projeto, com duas `def` decoradas e uma sem; a chamada | continua tracejada (RD-288) | não (guarda) |
| `from typing import overload as ov` e `@ov` | como hoje (RD-288) | não (guarda) |

## O que não muda

- **O grafo, o perfil v12, a edição e as edições guardadas dos três projetos** (RD-282).
- **O catálogo e o contrato v0** (`delivery-v0.schema.json`; RD-289). O detalhe vai no `details`, objeto livre.
- **O portão** (`tools/precisao/`; RD-289).
- **As referências de tipo:** o envelope e as anotações.
- **O Healthchecks e o ray tracer:** todas as respostas iguais. As 16 chamadas a `envsecret` (`hc/settings.py:41-49`) já saem cheias pelo escopo.
- **A verdade e as `occKey` das fixtures** (RD-57).
- **A `.studio` original:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d…`. Nenhum run de referência novo.
- O resto da regra, o leitor de Python e o congelado (RD-27).

## Os limites que ficam (escritos aqui)

- **O `from_session`** (RD-285): `x = X.from_session(session)`, com o `Self` de um `classmethod` (`polar/kit/repository/base.py:243-245`), fica como hoje.
  - As 78 `get_by_id` do recorte continuam tracejadas, com menos candidatas (de 3 para 1, ou de 6 para 2). 39 delas ficam com um alvo só e o motivo `SAME_NAME_CANDIDATES`, uma forma que já existe ("Para acompanhar").
  - A PL-174 continua artefato.
  - O passo seguinte trata esses casos, com documentação própria.
- **Os casos que o leitor não reconhece** (RD-288): o apelido do `TYPE_CHECKING` (`as TC`), o `if not TYPE_CHECKING:` e o apelido do `overload` (`overload as ov`).
  - Eles só deixam a tracejada de hoje, nunca uma cheia.
  - Hoje, 0 casos nos três projetos.
  - Cada um tem um teste de guarda, e a recontagem é feita a cada projeto novo do portão.
- **A frase do `NO_CANDIDATE_IN_PROJECT`** (RD-289): ela diz "nenhuma declaração do projeto bate com a chamada", e o que quer dizer é "nenhuma classe, função ou método do projeto pode ser ligada à chamada". O exagero vale para:
  - 157 lacunas no Polar inteiro com este passo (76 no recorte);
  - mais as 420 de hoje, de 22.638.
  
  A correção vai com a próxima versão do catálogo e do contrato, num passo próprio.
- **O que o método não pega:** um `.pyi` (o leitor não lê), código montado em execução e um `overload` reexportado por um módulo do projeto (fica como hoje).

## Paradas

- **P1, a limpeza (RD-280), num commit próprio.**
  - A marca nos quatro módulos e no `step`.
  - O `#[cfg(test)]` no `ask_path`, no `MAX_PATH_QUESTIONS`, na reexportação e no `gap_room`.
  - A saída do `criteria_sha256`.
  - Conferências: `cargo test --workspace --locked` e o build de release sem nenhum aviso (o JSON do cargo no relatório); o portão contra a `4726e3e3…`, sem previsão, com **nenhuma mudança**.
  - O relatório diz, para cada sobra, o commit em que deixou de ser usada. **Pare.**
  - O commit depois do "validado", e o push quando o usuário pedir. O CI verde em Ubuntu e Windows, sem aviso, antes da P2.
- **P2, a regra e o ensaio.**
  - **Antes de rodar a regra,** a previsão escrita em `tools/precisao/previsao-passo-05h-p2.json`: as PL-057, 064 e 067, de `candidatos_falsos` a `sem_candidato`, e nenhuma outra. O sha256 vai ao relatório, e uma cópia fica fora do repositório.
  - Depois: os fatos, as duas regras, os detalhes e os testes do item 5; `cargo test --workspace --locked`.
  - O relatório traz:
    - o portão com `--previsao` contra a `4726e3e3…`: APROVADO, só as 3;
    - **a tabela de transição**, uma linha por chamada da amostra que muda, no recorte e no inteiro: antes, depois, motivo, tipo da verdade e marca de artefato;
    - **pelo medidor fora do repositório, contra a medição da documentação:** 76 e 157 lacunas novas; 11 e 122 cheias novas; 78 e 9 tracejadas com menos candidatas; as 56 por singleton;
    - **as linhas cheias novas conferidas uma a uma** contra o mypy (11 de 11 e 119 de 122 na documentação). As que ele não confirma vão ao fonte. As 3 da documentação já são fonte (RD-155): `polar/backoffice/components/_datatable.py:295` e `packages/sdk/src/polar_sdk/actor.py:60`, `:65`;
    - o Healthchecks e o ray tracer com todas as respostas iguais;
    - as marcas de artefato medidas no inteiro (item 4).
  
  **Pare** para o usuário validar a tabela, as lacunas novas e as cheias novas.
- **P3, o fechamento.**
  - A previsão da P3 escrita antes, com o hash; o portão de novo, contra a `4726e3e3…`. **Pare antes do `--gravar-base`.**
  - Com a aprovação do usuário: a linha de base gravada, e o portão sem previsão contra ela, APROVADO.
  - Depois:
    - as 10 baterias de tela;
    - o `CLAUDE.md` e o `00-estado.md`;
    - os READMEs, se a linha do passo mudar (perguntando antes);
    - o commit depois do "validado";
    - o push quando o usuário pedir;
    - o CI verde em Ubuntu e Windows (RD-120).

**Uma linha cheia falsa (`link_falso`) é parada obrigatória** em qualquer parada, como na RD-232.

## Critério de pronto

- `link_falso` em 0 nos três projetos, e nenhuma cheia certa a menos fora da previsão aprovada.
- **Mudam só as 3 previstas;** as marcas mudam só com a aprovação do usuário.
- **As linhas cheias novas conferidas,** com 0 falsas; as sem alvo no mypy, conferidas no fonte.
- O Healthchecks e o ray tracer sem nenhuma resposta diferente.
- O grafo e a edição dos três projetos iguais aos de hoje; o catálogo, o `delivery-v0.schema.json` e o `tools/precisao/` sem mudança (exceto a previsão e a linha de base).
- **`cargo test --workspace --locked` e o build de release sem nenhum aviso,** desde a P1 (RD-290).
- Os quatro hashes da `.studio` original iguais.
- A linha de base gravada com a aprovação do usuário, e o portão APROVADO contra ela.
- `cargo test`, as 10 baterias e o CI sem falha, depois de cada push (RD-120).

## O que o portão de precisão mede

**Contra a linha de base `4726e3e3…`, com as 21 marcas** [previsão da documentação; `parada-1.md`, seção 8]:

| Chamada | Onde | De | Para |
|---|---|---|---|
| PL-057 | `tests/invoice/test_render.py:32`, `CountryAlpha2` | `candidatos_falsos` (`unique`, 1) | `sem_candidato` |
| PL-064 | `tests/order/test_service.py:2141` | idem | idem |
| PL-067 | `tests/order/test_service.py:1836` | idem | idem |

- **3 mudanças, no recorte e no inteiro iguais.** No Polar: `candidatos_falsos` de 17 para 14, `sem_candidato` de 29 para 32; `correta` 64, `fora_certa` 43, `ambigua` 13 e `lacuna_acima_do_limite_fora` 14 sem mudança; 180 chamadas que contam.
- **Mudam só a resposta, não a categoria:**
  - PL-174 (`polar/order/tasks.py:412`): no recorte, `ambigua` com 3 candidatas para `ambigua` com 1;
  - PL-187 (`polar/subscription/service.py:3720`): no recorte, `candidatos_falsos` com 6 para 2.
  
  As duas continuam artefato.
- **O ganho não aparece na amostra:** nenhuma das 133 cheias novas (11 + 122) está entre as 201. O relatório o mostra pelo medidor.
- **No Healthchecks e no ray tracer:** nenhuma mudança. O Polar não tem amostra do "quem usa".

## Riscos

- **A previsão é do protótipo, não da regra:** ele marca pelo `Resolver`, como a regra, mas é uma cópia. A P2 confere chamada a chamada contra a medição.
- **A origem do `overload`** foi conferida pela árvore do CPython, não pelo protótipo: as mesmas 590, 16 e 2 declarações (`parada-1.md`, seção 15.2). A P2 confere que a regra marca as mesmas.
- **A classe do `else` vira a única candidata e dá linha cheia** (item 2): hoje 0 chamadas. Um projeto novo pode ter.
- **A limpeza mexe no binário do studio:** os testes do `ask_path` e do ciclo continuam, sob `#[cfg(test)]`. As baterias de tela rodam na P3.
- **O Polar inteiro não passa pelo portão** (cerca de 2 GB; RD-230, RD-251): a medição do inteiro é pelo medidor fora do repositório.

## Conferências do usuário

- P1: a lista das marcas e das sobras contra o inventário; o `cargo test` e o build sem aviso; o portão sem mudança.
- P2: a previsão e o hash, antes de rodar; a tabela de transição, as lacunas novas e as cheias novas.
- P3: o diff da linha de base, antes de gravar; os quatro hashes.
- Em todas as paradas:
  - a RD-232 (a linha cheia falsa para);
  - a RD-155 (nenhum selo de revisão muda);
  - a RD-243, item 4 (a raiz de cada run num clone com o `.git` do projeto);
  - os quatro hashes da `.studio` original.
