# Documentação do passo do leitor de Python, Parada 1: a conferência e a proposta

**Data:** 16/12/2026, sobre `f7befc4`. **Estado:** validado pelo usuário em 16/12/2026. As respostas: D1, duas categorias divididas pela verdade, fora das duas opções da seção 7; D2 (a), com uma condição; D3, um aviso que já exista ou, sem ele, a recusa do arquivo; D4 aprovada, com ajustes. O que vale está nas RD-238 a RD-242 e em [parada-2.md](parada-2.md); o texto abaixo é o da parada.

Só leitura e proposta. Nada mudou em código, fixtures, linha de base ou `.studio` original, nada foi instalado ou baixado, e o portão não rodou. O único arquivo criado no repositório é este.

**Resumo**

- **Quase todos os números das RD-238 a RD-241 batem.** Seis trechos precisam de ajuste antes da transcrição (seção 1.2).
- **O ajuste que muda uma decisão é o da RD-241.** Das 17 `get` que devem passar do limite, 14 têm a verdade fora do projeto. O portão já dá `candidatos_falsos` a uma lacuna acima do limite com verdade de fora. Elas não iriam para `ambigua`, e a categoria nova, como está escrita, não as alcança.
- **O critério de aprovação não usa a contagem de `ambigua`.** Hoje, só uma resposta que conta cai na categoria nova: a RT-25.
- **A categoria nova mexe nas marcas de artefato.** Pelo menos 6 chamadas do Polar virariam artefato, e 5 delas estão entre as 12 que medem o 5g.
- **Há quatro decisões para você** (seção 7).

Marcas: **[verificado]** foi lido no arquivo ou executado por mim; **[leitura]** é conclusão minha; **[estimativa]** não passou pela regra nem pelo portão.

## 1. A conferência dos fatos das RD

### 1.1 O que bate [verificado]

| Fato | Onde conferi |
|---|---|
| A lacuna acima do limite com verdade no projeto sai `ambigua` | `tools/precisao/portao.js:74` |
| A mesma lista de diagnósticos vale para o run novo e para a edição guardada | `portao.js:587` e `:592`; a lista é lida em `:579` |
| O `parse` do extrator, 2 linhas trocadas por 7 | `crates/librarian-ingest/src/extractors/python.rs:767-769`, e o `diff` com a cópia da medição |
| O prefixo `t` falta | `crates/librarian-ingest/src/identity.rs:183` (`"rRbBuUfF"`) |
| As 346 que passam do limite de 8, as 863 que mudam de número de candidatas e as 211 que saem de zero | refiz a conta com `risco.js`, gravando fora da pasta da medição: igual |
| As 28 da amostra e as 17 `get` entre elas | o mesmo |
| Os 40 crates a mais, de 72 para 112 | `Cargo.lock` do repositório (72 pacotes); refiz a conta com `deps.js`: 40 novos |
| As 385 `occKey` com 1 1 1 | `as385.tsv`: 184 do Healthchecks e 201 do Polar |
| 39 pelo `except A, B:` e 1 por outro erro | `saidas\inteiro-estado.tsv` (seção 4) |
| Os 7 do recorte passam a 0 diagnósticos | `extracao\polar-novo\diagnostics.json` está vazio |
| O `tradutor.rs`, 262 linhas | contado |
| `polar/kit/metadata.py:55` em CRLF, dentro de uma f-string de aspas triplas | o clone: 223 quebras de linha, todas CRLF |
| Os quatro hashes da `.studio` original | recalculados: `cbf718d99cc6…`, `44c30cc5b50d…`, `77d5301bfc83…`, `57a5546d7f89…` |
| O run 49917266961 do commit `f7befc4` | API pública do GitHub: `completed`/`success` |
| O item 6 da spec-06 (as verdades viram vistos) e o `to_review` | `docs/plano/spec-06-ligacoes-guardadas.md:36-39` |

### 1.2 O que não bate, com o ajuste que proponho

| # | RD | O que diz | O que conferi | Ajuste |
|---|---|---|---|---|
| 1 | 240 | o `load` em `lib.rs:486-502` | é a linha do mapeamento, antiga. Hoje o perfil é escolhido em `:462`, a extração é refeita em `:517` e a recusa está em `:527-531` | trocar a referência |
| 2 | 241 | as 17 `get` sairiam de `candidatos_falsos` para `ambigua` | só 3 (PL-080, PL-084 e PL-092) têm a verdade no projeto. As outras 14 são `externo` e continuariam `candidatos_falsos` (`portao.js:74`). As 3 são artefato e hoje não contam | reescrever o motivo, conforme a decisão D1 |
| 3 | 239 | "zero diferenças nos arquivos que os dois leitores leem" | vale para o Healthchecks inteiro e para as chamadas do recorte. O erro do CRLF muda 3 nomes no recorte e 7 chamadas no Polar inteiro (`medicao-237/parada-2.md`, seção 3) | "zero diferenças, fora o erro do CRLF do leitor de hoje (3 nomes no recorte, 7 chamadas no inteiro)" |
| 4 | 239 | "o passo muda só o que os 7 arquivos trazem" | mudam também os 3 nomes do `metadata.py` | acrescentar |
| 5 | 238 | "a verdade não muda e só a linha de base é regravada" | as marcas de artefato ficam dentro da `amostra-polar.json`. Se a medição nova mudar alguma, a fixture muda | "a verdade não muda; são regravadas a linha de base e, se a medição pedir, as marcas de artefato da `amostra-polar.json`, com a aprovação do usuário (RD-226, condição 1)" |
| 6 | 240 | "Não muda: […] as fixtures" | o mesmo caso | "a verdade e as `occKey` das fixtures" |

### 1.3 O que os documentos da medição não dizem e a spec precisa tratar

1. **O grafo do Healthchecks não sai idêntico byte a byte no passo.** [verificado] Na medição saiu, porque a cópia manteve o nome do perfil. O `graph-v2.json` grava o `profile`, e o v12 muda esse campo. O critério de pronto tem de comparar os nós e as ligações, não o hash do arquivo.
2. **A estimativa da população do Polar deixaria de sair.** [verificado] O portão só a calcula se o grafo tiver exatamente as chamadas do sorteio, 17.136 (`portao.js:367-374`). Com o leitor novo são 18.203. Proponho contar só as chamadas fora dos 7 arquivos, que são as do sorteio.
3. **Um diagnóstico hoje quer dizer "arquivo perdido".** [verificado] O `prepare` transforma cada um em `FILE_NOT_READ`, "A file could not be read; its declarations are missing" (`prepare.rs:336-339`; `catalog.rs:74`). Isso seria falso para uma t-string num arquivo lido. É a decisão D3.
4. **As 346 de hoje** [verificado, cruzando a medição da RD-237 com as respostas guardadas do 5e]: 329 são tracejadas para o projeto, 9 são tracejadas com "fora" entre as opções e 8 são linha cheia pelo tipo. As 8 devem continuar cheias, porque o tipo decide antes do limite [leitura].
5. **A régua do mypy para as 346 já existe** em `passo-05e\tipos\tipos-polar-hoje.jsonl` (131.343 chamadas). Não conferi se ela cobre as 346.

## 2. O portão e a categoria

### 2.1 O critério de aprovação usa a contagem de `ambigua`?

**Não.** [verificado] A função `gate` (`portao.js:384-421`) compara:

- o `link_falso`, que não pode subir (`:389`);
- as cheias certas, `correta` + `fora_certa`, que não podem cair (`:396-398`).

`ambigua` só é registrada com a variação (`tools/precisao/README.md:112`).

**A exceção é a rodada com `--previsao`:** aí qualquer mudança de categoria fora da lista reprova (`portao.js:392-395`). É o que torna a lista chamada a chamada conferível: a P1 roda com uma previsão que tem só a RT-25.

### 2.2 Quantas respostas de hoje são lacuna acima do limite com verdade no projeto?

Pela linha de base e pelas fixtures [verificado]:

| Projeto | Na amostra, acima do limite | Com verdade no projeto | Quais |
|---|---:|---:|---|
| Healthchecks | 0 de 171 | 0 | — |
| Ray tracer | 1 de 70 | **1** | RT-25 (`src/groups.rs:68`) |
| Polar, recorte | 0 de 201 | 0 | — |
| Polar inteiro | 27 de 201 | 10 | PL-080, 084, 092, 152, 155, 156, 159, 171, 174 e 187 |

- **Só a RT-25 muda na linha de base.** No ray tracer, `ambigua` vai de 2 para 1, e a categoria nova fica com 1. A estimativa da população vai de 3 ambíguas para 2, mais 1 na categoria nova.
- **O Polar inteiro não passa pelo portão.** As respostas dele estão no campo `registro_5e` da fixture e só servem às marcas.
- **Fora da amostra** há mais lacunas acima do limite (23 na população do Healthchecks e 3 na do ray tracer), mas sem verdade validada não têm categoria.

### 2.3 O motivo da RD-241

Pela estimativa da medição, as 17 `get` passam de 7 para 9 candidatas no grafo e viram lacuna acima do limite. O que o portão de hoje diria [leitura, sobre `portao.js:74`]:

| | Quantas | Hoje | Depois, sem a categoria nova | Com a categoria só para verdade no projeto | Com a categoria para toda lacuna acima do limite |
|---|---:|---|---|---|---|
| Verdade no projeto | 3 | `candidatos_falsos` (artefato) | `ambigua` | nova | nova |
| Verdade `externo` | 14 | `candidatos_falsos` | `candidatos_falsos` | `candidatos_falsos` | nova |

**Como está escrita, a RD-241 deixa as 14 com o nome de um erro que elas não cometem mais:** a resposta passa a não listar candidata nenhuma, e o portão continua dizendo "candidatos falsos". O ganho de honestidade que a condição 3 da RD-238 quer medir não apareceria. Por isso recomendo estender a categoria (decisão D1).

### 2.4 O efeito nas marcas de artefato

É artefato a chamada cuja categoria no recorte difere da categoria no inteiro (RD-226). Com um nome novo para a lacuna acima do limite, a comparação muda [leitura, com as respostas do 5e]:

| Grupo | Chamadas | Hoje | Com a categoria nova |
|---|---|---|---|
| Tracejada certa no recorte, acima do limite no inteiro | PL-152, 155, 156, 159, 171 e 174 | `ambigua` nos dois, contam | viram artefato |
| Tracejada errada no recorte, acima do limite no inteiro, verdade de fora | PL-056 e 059 (`session.flush()`) | `candidatos_falsos` nos dois, contam | viram artefato, só se a D1 for (b) |
| As `SQLAlchemyMiddleware.get()` | PL-080, 084 e 092 | artefato | com o leitor novo, a mesma categoria nos dois: voltam a contar |
| `organization_repository.get_by_id(` | PL-187 | artefato, com o mesmo par das três acima | continua artefato |

- **O custo:** PL-152, 155, 156, 159 e 171 são chamadas de `subscription_service`, e estão entre as 12 do E8 que medem o 5g (RD-229). Elas sairiam da conta logo antes do 5g.
- **Elas voltam no 5g**, se a regra nova as fizer linha cheia no recorte e no inteiro: aquele passo mede o inteiro e atualiza a marca (RD-226, condição 1). A spec do 5g precisa saber disso.
- **As marcas não devem mudar na P1.** Elas valem para o código do 5e, e a P3 mede tudo de novo. Refazer na P1 seria validar a mesma lista duas vezes (decisão D2).

### 2.5 O que muda no portão, na P1

- `portao.js:17` (`CATS`) e `:74` (`classify`);
- as tabelas do relatório (`:428-438` e `:449-453`), com uma coluna nova;
- `tools/precisao/README.md:71-72`, `:78` e `:112`;
- **não mudam** `classifyBefore4` e `classifyBefore40` (`:34` e `:88`), que são regras congeladas. O relatório vai listar a RT-25 como "diferente da regra anterior", e isso é esperado.

## 3. Os nomes

- **O passo:** "5f2, o leitor de Python".
- **A spec:** `docs/plano/spec-05f2-leitor-python.md`.
- **Os relatórios:** `docs/reports/passo-05f2/`.
- **A categoria:** `lacuna_acima_do_limite`, o nome que você propôs. Ele serve às duas saídas da D1 e repete o termo dos README ("acima do limite").

## 4. O texto da RD-242

Os 40 arquivos, um a um, em `medicao-237\saidas\inteiro-estado.tsv` [verificado]: 39 param numa vírgula, e o leitor novo aponta neles o `except` sem parênteses. O outro é `polar/backoffice/orders/endpoints.py`, com "EOL while scanning string literal".

Proposta:

> ## RD-242
>
> **A contagem dos arquivos não lidos no Polar inteiro é 39 + 1, não 37 + 3 (usuário, DD/12/2026: documentação do leitor de Python, Parada 1; corrige a RD-227).**
>
> - **O que corrige:** a RD-227 diz "40 no Polar inteiro (37 pelo `except`…)", e o relatório da documentação 5f diz "37 pelo `except A, B:` e 3 por outros erros" (`docs/reports/documentacao-5f/parada-1.md:128`).
> - **O certo:** dos 40, **39** falham pelo `except A, B:` do Python 3.14 (PEP 758). **1** falha por uma f-string com quebra de linha dentro das chaves, do Python 3.12 (PEP 701): `polar/backoffice/orders/endpoints.py`. Medido na RD-237, com o leitor de hoje, o novo e o Python 3.14 (`docs/reports/medicao-237/parada-2.md`, seção 2).
> - **Não muda:** os 40 no inteiro e os 7 no recorte (todos pelo `except`), os 1.198 `def`/`class`, as 8.872 chamadas e a decisão da RD-227.
> - O texto da RD-227 e o do relatório ficam como estão.
>
> **Onde entra no repositório:** `decisoes.md`; a spec do passo do leitor.

## 5. O esboço da spec

No formato da spec-05f:

1. **Objetivo:** trocar o leitor de Python pela `ruff_python_parser` `=0.0.24`, por um módulo tradutor, sem regra nova.
2. **RD que cumpre:** RD-238 a RD-242; RD-203, RD-221, RD-226, RD-227, RD-236.
3. **Dependências:** depende do 5f; depois vem o 5g, e o 6 passa a depender deste também.
4. **O que muda:**
   1. a categoria do portão, com o grafo de hoje;
   2. a dependência, o `tradutor.rs` e o perfil v12; o prefixo `t` na identidade;
   3. o que o leitor novo lê e a árvore de hoje não representa (t-string; chamada no default de parâmetro de tipo), declarado conforme a D3;
   4. as duas listas da RD-236 e a estimativa do Polar (seção 1.3, item 2);
   5. as marcas de artefato e a linha de base.
5. **O que não muda:** `resolve.rs`; o extrator fora de `python.rs:767-769`; a anotação escrita como texto, que continua no leitor de hoje (`python_types.rs:87`); a verdade e as `occKey` das fixtures; a `.studio` original; o run de referência; os 26 fatos; os nós e as ligações do Healthchecks e do ray tracer.
6. **Os limites que ficam:** os dois leitores lado a lado; a `rustpython-ast` parada; a t-string lida como f-string.
7. **Paradas:**
   - **P1, a categoria:** a previsão com a RT-25 só; a linha de base aprovada e regravada.
   - **P2, o leitor:** para antes de baixar, com a lista das crates (nome, versão, tamanho, licença). Depois da autorização, o código e os testes: as construções da medição, o `35-fstring-linhas-crlf.py`, os perfis antigos intactos e um teste por construção declarada.
   - **P3, o ensaio numa cópia:** a regra e o portão no leitor novo; as 346 contra o mypy; a tabela de transição (antes, depois, motivo) para toda chamada que muda; as 21 marcas e as chamadas da seção 2.4 medidas no Polar inteiro; o arquivo de previsão. Para antes de gravar.
   - **P4, o fechamento:** a linha de base, as marcas, o commit, o push quando você pedir e o CI.
8. **Critério de pronto:**
   - nenhum `link_falso` novo, e cheias certas sem queda fora da previsão;
   - 100% das mudanças na tabela de transição, cada uma com o motivo;
   - 0 diagnósticos no run novo do Polar e 7 na edição guardada;
   - os quatro hashes da `.studio` iguais;
   - os nós e as ligações do Healthchecks iguais;
   - testes, baterias e CI verdes.
9. **O que o portão mede, com o ponto de partida da previsão** [estimativa]: as 28 da medição.
10. **Riscos:**
    - as 28 são piso: herança, import e tipo de retorno ficam fora da conta;
    - a API do Ruff é instável, e a `rustpython-ast` está parada desde 2024;
    - entram 40 crates;
    - cinco das 12 chamadas que medem o 5g podem virar artefato (seção 2.4);
    - o Polar inteiro tem de ser gerado de novo (520 s no código do 5e);
    - o grafo do recorte cresce de 234 para 243 MB, ainda abaixo do limite de cerca de 512 MB do portão.
11. **Conferências do usuário:** a lista das crates, a RT-25, a tabela de transição, as marcas e a linha de base.

### O que muda em cada documento, na Parada 2

| Documento | O quê |
|---|---|
| `decisoes.md` | RD-238 a RD-242 antes de "Notas para as specs"; o título (`:1`) e a linha do estado (`:3`) |
| `spec-05f2-leitor-python.md` | nova |
| `PLANO.md` | as fontes (`:5`); a nota das specs (`:17`); a linha nova entre o 5f e o 5g; o 5g (`:34`) depende do passo novo; o 6 (`:36`) também; as classes de relação (`:61`), onde "com o parser do Ruff" vira "com a reescrita do extrator"; o congelado (`:67`), com a exceção; a linha do parser em "Depois do passo 8" (`:76`) |
| `00-estado.md` | a data (`:3`); as decisões (`:8`); uma entrada desta sessão; "Próximo trabalho" e a ordem (`:171-177`); em "Para acompanhar", a nota nos itens dos arquivos não lidos, do CRLF, do `portao.js:74` e dos diagnósticos conhecidos; o congelado (`:196-198`) |
| `CLAUDE.md` | a faixa das RD (`:3`) e o congelado (`:61`). A tabela de comandos só muda no passo de código |
| `docs/reports/documentacao-leitor/parada-2.md` | novo |

**Não mudam:** a `spec-05f` (passo fechado), a `classificacao.md` (cópia, RD-59) e os textos antigos das RD-27, RD-33 e RD-227.

## 6. Onde os READMEs e o CLAUDE.md citam o leitor

Por busca de texto (`rustpython`, `Ruff`, `leitor de Python`, `parser`, `congelado`, `3.14`). Ela não pega uma menção com outras palavras. Os READMEs não mudam nesta sessão; a lista vai para a spec.

| Arquivo | Linha | O que diz |
|---|---|---|
| `README.md` e `README.pt-BR.md` | `:89` e `:92` | o diagrama: `syn` e `rustpython-parser` |
| | `:172` e `:175` | o leitor novo "depois do passo 8", e a medição da RD-237 ainda por fazer. **Já está desatualizado** |
| | `:206` e `:209` | o limite do `except A, B:`, com os 40 arquivos |
| | `:214` e `:217` | a extração com `rustpython-parser` |
| `crates/librarian-ingest/README.md` | `:100` | `rustpython-parser` 0.4.0 |
| | `:114-116` | a sintaxe "até cerca do Python 3.12" |
| | `:25-36` | a tabela dos perfis. **Já está desatualizada:** diz que são oito e que o v8 é o atual, e o atual é o v11 (`extractors/mod.rs:593-595`) |
| `tools/precisao/README.md` | `:45` e `:127` | os 7 diagnósticos conhecidos, e o que fazer quando o parser do Ruff entrar |
| | `:71-72`, `:78` e `:112` | as categorias (P1) |
| `CLAUDE.md` | `:3` | a faixa das RD |
| | `:48` | os 7 diagnósticos conhecidos, no comando do portão |
| | `:61` | o congelado, com o parser do Ruff |

## 7. Para você decidir

**D1. Que lacunas entram na categoria nova?**
- (a) Só as que têm a verdade no projeto, como a RD-241 está escrita. As 14 `get` com verdade de fora continuam `candidatos_falsos`.
- (b) Toda lacuna acima do limite, seja qual for a verdade.
- **Recomendo a (b):** uma lacuna não lista candidata, então não pode ter candidata falsa. Nas contagens de hoje as duas dão o mesmo: só a RT-25 muda.

**D2. As marcas de artefato com a categoria nova.**
- (a) Ficam como estão na P1 e são medidas uma vez só, na P3, já com a categoria nova. Pelo menos 6 chamadas entram e 3 saem; com a D1 (b), entram 8 [leitura].
- (b) A comparação das marcas ignora o nome novo e usa a regra antiga. Nenhuma das 6 entra, e as 12 do 5g ficam inteiras.
- **Recomendo a (a):** ela segue a RD-226, em que nenhuma contagem depende do recorte. O custo são as 5 chamadas do 5g fora da conta até aquele passo medir o inteiro.

**D3. Como declarar a t-string e a chamada no default de parâmetro de tipo?**
- (a) Um código de diagnóstico próprio, com o arquivo lido normalmente, e um aviso próprio no catálogo, porque o `FILE_NOT_READ` afirmaria algo falso. Isso acrescenta um identificador ao `delivery-v0.schema.json`.
- (b) Recusar o arquivo inteiro, como hoje. Não mexe no catálogo, mas perde o arquivo por uma construção.
- **Recomendo a (a).** Nos três projetos do portão não há nenhum caso, pela busca de texto no Polar e porque o leitor de hoje recusaria o arquivo. O nome do identificador fecha na spec.

**D4. Os textos e os nomes:** os seis ajustes da seção 1.2, os nomes da seção 3 e a RD-242 da seção 4.

## Para validar

- `tools/precisao/portao.js:74`: com a verdade `externo`, a lacuna acima do limite sai `candidatos_falsos`.
- `tools/precisao/fixtures/amostra-polar.json`: a PL-076 e a PL-077 (`get`) têm a verdade `externo`; a PL-080, `alvo`.
- `tools/precisao/linha-de-base.json:2531`: a RT-25, `above_candidate_limit (9)`, categoria `ambigua`.
- `crates/librarian-ingest/src/lib.rs:462`, `:517` e `:527-531`: o `load` com o perfil da edição.
- `crates/librarian-ingest/src/prepare.rs:336-339`: todo diagnóstico vira `FILE_NOT_READ`.
