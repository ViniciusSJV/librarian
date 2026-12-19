# Spec do passo 5f2: o leitor de Python

**Estado:** validada pelo usuário em 16/12/2026 (documentação do leitor de Python, 16/12/2026; RD-238 a RD-242). **Passo fechado em 19/12/2026**, com as RD-243 a RD-248 (P1 `2c1ba95`, P2 `8fe7a60`, P4 no commit do fechamento); relatórios em [docs/reports/passo-05f2/](../reports/passo-05f2/).

**Lê junto:**
- `CLAUDE.md` e [00-estado.md](00-estado.md);
- as RD-238 a RD-242 em [decisoes.md](decisoes.md); também a RD-226, a RD-227, a RD-234 e a RD-236;
- a medição: [parada-1.md](../reports/medicao-237/parada-1.md), seção 2, e [parada-2.md](../reports/medicao-237/parada-2.md), seções 2, 3, 5 e 6;
- a conferência desta spec: [documentacao-leitor/parada-1.md](../reports/documentacao-leitor/parada-1.md), seções 1.3 e 2, e [parada-2.md](../reports/documentacao-leitor/parada-2.md), seção 2.

O material da medição está em `C:\Users\beatl\librarian-gabaritos\medicao-237\` (com `LEIAME.txt`): o `tradutor.rs`, as construções, os scripts e as saídas. **A pasta fica até o passo fechar.**

## Objetivo

Trocar o leitor de Python pela `ruff_python_parser` oficial (`=0.0.24`), por um módulo tradutor, com o leitor de hoje ao lado para os perfis antigos. Nenhuma regra nova. Antes da troca, o portão dá nome próprio à lacuna acima do limite.

## RD que cumpre

- **RD-238** (o passo e as seis condições), **RD-239** (o tradutor), **RD-240** (os dois leitores lado a lado), **RD-241** (as categorias do portão), **RD-242** (39 + 1).
- Também: RD-203 (nunca silêncio), RD-221 (medir o inteiro), RD-226 (a marca de artefato), RD-234 (a estimativa do Polar), RD-236 (os diagnósticos conhecidos). Reabre a RD-27 só para o parser e atualiza a RD-33.

## Dependências

Depende do 5f. Depois vêm o 5g (RD-229), o segundo projeto Rust (RD-210) e o 6. O 5g e o 6 passam a depender deste passo.

## O que muda

### 1. As categorias do portão (RD-241), com o grafo de hoje

- **Toda lacuna `ABOVE_CANDIDATE_LIMIT` deixa de sair `ambigua` ou `candidatos_falsos`** e ganha uma de duas categorias, pela verdade:

  | Categoria | Verdade | Quer dizer |
  |---|---|---|
  | `lacuna_acima_do_limite_projeto` | `alvo`, ou `ambigua` com pelo menos um corpo do projeto | não respondeu, mas a resposta estava ao alcance de uma regra |
  | `lacuna_acima_do_limite_fora` | `externo`, ou `ambigua` só com corpos de fora | não respondeu, e a resposta era de biblioteca |

- **No código:** `CATS` (`tools/precisao/portao.js:17`), `classify` (`:74`) e as tabelas do relatório (`:428-438`, `:449-453`), com as duas colunas.
- **Não mudam** `classifyBefore4` e `classifyBefore40` (`:34`, `:88`), que são regras congeladas. O relatório passa a listar a RT-25 como diferente da regra anterior, e isso é esperado.
- **O critério de aprovação não muda:** o `gate` compara o `link_falso` e as cheias certas (`:384-421`).
- **O efeito hoje é uma chamada:** a RT-25 (`src/groups.rs:68` do ray tracer), de `ambigua` para `lacuna_acima_do_limite_projeto`. Nenhuma no Healthchecks nem no recorte do Polar.
- **As marcas de artefato não mudam aqui** (item 6).
- **O `tools/precisao/README.md`:** `:71-72`, `:78` e `:112`.

**A verdade `ambigua`** [verificado em 16/12/2026]:
- **O que contém:** a lista dos corpos que podem rodar (`portao.js:30-33`). **Pode misturar corpo do projeto e corpo de fora.** O `classify` não separa os dois: na lacuna, só olha se a lista existe (`:74`); na tracejada, se algum dos corpos está entre as candidatas (`:76`).
- **Como se distinguem:** o corpo do projeto é escrito `Nome (caminho:linha)`; o de fora, com o nome da biblioteca, sem caminho.
- **Quantas há hoje:** 7 nas fixtures: HC-79, 140, 141, 142 e 144; PL-082; e a F23, linha 1173, nos fatos. **Uma é mista, a HC-79** (`self.stdout.write(result)`; `tools/precisao/fixtures/amostra-hc.json:1774-1796`): `NullSink.write (hc/api/tests/test_smtpd.py:43)` e `Django: OutputWrapper.write`. Nenhuma é toda de fora. **Nenhuma das 7 é lacuna acima do limite hoje,** e a regra não muda nenhuma categoria na P1.
- **A regra** (usuário, 16/12/2026; RD-241): com pelo menos um corpo do projeto na lista, `lacuna_acima_do_limite_projeto`; só com corpos de fora, `lacuna_acima_do_limite_fora`.
  - Por quê: a resposta certa do Librarian seria uma tracejada com o corpo do projeto e "fora do projeto" como opção (`out_of_project_possible`), ao alcance de uma regra.
  - O custo: numa mista, parte da resposta era de biblioteca, e a `_projeto` a conta como recuperável. **O relatório marca essas chamadas como "mista".**

**Como a estimativa da população trata as duas fatias** (RD-234):
- Elas entram na mesma conta das outras categorias, estrato a estrato.
- **O mínimo é de 5 chamadas da amostra por fatia** (usuário, 16/12/2026). Com menos, o relatório não projeta: escreve "poucas (N na amostra)". É o caso da RT-25, sozinha.
- **Regra 1: a projeção de uma fatia sempre sai com o N da amostra ao lado,** por exemplo "~300, de 5 na amostra". Sem margem de erro: **o portão não calcula nenhuma.** A estimativa é só a proporção da amostra vezes o tamanho do estrato (`portao.js:347-356`), impressa como `~N` (`:452`).
- **Regra 2: o total real das lacunas acima do limite sai sempre, com qualquer N.** É contagem, não estimativa: o portão já o tem (`above_candidate_limit`, `:465-468`). Hoje são 23 no Healthchecks, 3 no ray tracer e 0 no recorte do Polar. No Healthchecks nenhuma está na amostra, e a estimativa diria 0.
- **O total e a projeção não cobrem as mesmas chamadas no Polar:** o total é da população de `obj.metodo()` (2.501), e a projeção é dos estratos do sorteio, sobre todas as chamadas (`:358-363`). O relatório diz isso ao lado do total.
- As fatias não entram em nenhum critério de aprovação.

### 2. A dependência e o tradutor (RD-239)

- **A `ruff_python_parser` fixada em `=0.0.24`** em `crates/librarian-ingest/Cargo.toml`, com a `ruff_python_ast` e a `ruff_text_size` da mesma versão. São 40 crates a mais no `Cargo.lock` (de 72 para 112). O Rust mínimo é o 1.98; esta máquina tem o 1.98.1, e o CI usa o `stable`.
- **O `tradutor.rs`,** em `crates/librarian-ingest/src/extractors/`, a partir do da medição (262 linhas). Ele escreve a árvore do Ruff nas convenções da de hoje: `def` e `class` com decorador começam na palavra, não no `@`; o `elif` é um `if` dentro do `orelse`.
- **No extrator, a função `parse`** (`python.rs:767-769`) e os 4 lugares que a chamam (`:52`, `:86`, `:114`, `:183`): o leitor é escolhido pelo perfil, não por variável de ambiente, como na cópia da medição.
- **A anotação escrita como texto** (`"T"`, `python_types.rs:87`) continua no leitor de hoje, como na medição (RD-240). O que acontece quando ele não a entende está em "Os limites que ficam".

### 3. O perfil v12 (RD-240)

- **O perfil novo** em `lib.rs` (depois do `EXTRACTOR_V11`) e em `extractors/mod.rs:579-616` (o registro, `current`, `identities`, `marks_tests`, `schema_version`, `for_identity`). O nome cita **os dois leitores**, porque a anotação escrita como texto ainda passa pelo antigo.
- **O `load` de uma edição antiga** continua com o leitor do perfil dela (`lib.rs:462`, `:517`, `:527-531`).
- **O `graph-v2.json` grava o nome do perfil,** e por isso o hash do grafo muda em todo run novo, até no do ray tracer. A conferência compara os nós e as ligações.
- **O prefixo `t`** em `identity.rs:183`. Com o item 4, nenhum arquivo com t-string chega a ter identidades, e a mudança fica sem efeito até a t-string ser aceita: um teste da função basta.

### 4. O que o leitor novo lê e a árvore de hoje não guarda (RD-238, condição 5)

- **O arquivo com uma t-string, ou com qualquer default de parâmetro de tipo, é recusado inteiro,** como hoje. O default conta com chamada (`class C[T = f()]`) e sem chamada (`class C[T = Foo]`): sem a recusa, a citação de `Foo` sumiria em silêncio (RD-203). Sai um diagnóstico, e o `FILE_NOT_READ` diz a verdade: "A file could not be read; its declarations are missing."
- **Por quê:** nenhum aviso do catálogo diz "o arquivo foi lido; esta construção não foi extraída". O mais perto, o `BEHAVIOR_NOT_EXTRACTED`, fala de condições, caminhos alternativos e invariantes, e já sai em toda seleção do envelope (`envelope.rs:496`). Um aviso próprio pediria versão nova do contrato.
- **O diagnóstico ganha um código próprio,** `python_construct_not_supported`, com a construção e a linha na mensagem. O código do diagnóstico não é identificador do catálogo.
- **O `FILE_NOT_READ` leva o motivo nos detalhes,** para o agente saber que não foi erro de sintaxe: `details.code` com `python_construct_not_supported`, e `details.message` com a construção e a linha.
  - **O `prepare` não muda:** ele monta o aviso em `crates/librarian-ingest/src/prepare.rs:336-339`, e já copia o `code` e a `message` do diagnóstico para os detalhes (`:338`). É o único lugar que emite este aviso.
  - **O contrato não muda:** no `delivery-v0.schema.json`, o `details` do `Notice` é um objeto livre (`:115-118`). Só o `RELATION_KIND_NOT_COMPUTED` tem forma obrigatória.
  - **A construção e a linha vão na mensagem, não em chaves próprias.** Chaves próprias pediriam campos novos no `Diagnostic` (`lib.rs:176-182`), que é gravado no `diagnostics.json` e recusa campo desconhecido.
- **Um teste por construção:** a t-string, o default com chamada e o default sem chamada. Cada um confere o diagnóstico e os detalhes do `FILE_NOT_READ`. Nos três projetos do portão não há nenhum caso.

### 5. O portão com o leitor novo

- **A lista da RD-236 vira duas** em `tools/precisao/diagnosticos-conhecidos.json`: a edição guardada do Polar com os 7 (`portao.js:592`), o run novo com 0 (`:587`). O teste `docs/reports/passo-05f/dados/testa-run-novo.js` ganha uma versão para as duas listas, na pasta deste passo.
- **A estimativa da população do Polar** só sai hoje se o grafo tiver as 17.136 chamadas do sorteio (`portao.js:367-374`), e o run novo terá 18.203. Passa a contar só as chamadas fora dos 7 arquivos, que são as do sorteio. **O relatório do portão diz que as cerca de 1.067 chamadas novas ficam fora dela.**
- O `tools/precisao/README.md`: `:45` e `:127`.

### 6. As marcas de artefato (RD-226, RD-241)

- **Medidas uma vez só, na P3,** com o leitor novo e as categorias novas, no recorte e no Polar inteiro. As marcas de hoje valem para o código do 5e.
- **O ponto de partida** [leitura, com as respostas do 5e]:

  | Chamadas | O que deve acontecer |
  |---|---|
  | PL-152, 155, 156, 159 e 171 (`subscription_service.…`) e PL-174 (`repository.get_by_id`) | viram artefato: tracejada certa no recorte, acima do limite no inteiro |
  | PL-056 e PL-059 (`session.flush()`) | viram artefato: tracejada errada no recorte, acima do limite no inteiro |
  | PL-080, PL-084 e PL-092 (`SQLAlchemyMiddleware.get()`) | deixam de ser, se saírem acima do limite nos dois |
  | As outras 18 marcadas | medir |

- **O relatório da P3 lista à parte os artefatos novos que vieram das categorias,** e marca quais estão entre as 12 do E8 (RD-229). Pela leitura, são 5: PL-152, 155, 156, 159 e 171. **A lista vai para a spec do 5g,** que mede o inteiro para trazê-los de volta.
- **Também vai para a spec do 5g:** o ganho sobre a `lacuna_acima_do_limite_projeto` se mede pela tabela de transição e pelo total real das lacunas acima do limite, não pela projeção (usuário, 16/12/2026).
- **Na `amostra-polar.json` mudam só as marcas,** com a validação do usuário. A verdade e as `occKey`, não.

### 7. O `FILE_NOT_READ` e o `NO_CANDIDATE_IN_PROJECT` no Polar depois da troca

- **`FILE_NOT_READ`:** some do dossiê de um run novo do recorte, que não terá arquivo não lido. Na edição guardada continua, com os 7.
- **`NO_CANDIDATE_IN_PROJECT`:** 211 chamadas do recorte saem de zero candidatas [estimativa da medição, pelo grafo]. Nelas, o motivo deixa de sair: viram tracejada, linha cheia (por tipo, import ou escopo) ou lacuna acima do limite.
- **A RD-227 contou 267 lacunas** com o alvo num dos 7 arquivos, pelo mypy. As duas contas têm réguas diferentes; a P3 diz quantas das 267 continuam lacuna, e por quê.
- **O motivo do arquivo não lido continua no 5g** (RD-227, item 3). Um arquivo com erro de sintaxe, ou recusado pelo item 4, ainda faz a lacuna dizer que não há candidata no projeto.

### 8. Os READMEs

O código muda, e eles mudam junto. A lista veio de busca por texto, que não pega uma menção com outras palavras.

| Arquivo | Linha | O que corrigir |
|---|---|---|
| `README.md` e `README.pt-BR.md` | `:89` e `:92` | o diagrama dos leitores |
| | `:172` e `:175` | **já desatualizado:** o leitor novo "depois do passo 8" e a medição da RD-237 por fazer |
| | `:206` e `:209` | o limite do `except A, B:` e os 40 arquivos |
| | `:214` e `:217` | a extração com `rustpython-parser` |
| `crates/librarian-ingest/README.md` | `:25-36` | **já desatualizada:** a tabela dos perfis para no v8 e o chama de atual; faltam o v9, o v10, o v11 e o v12 |
| | `:100`, `:114-116` | o leitor e a sintaxe "até cerca do Python 3.12" |
| `tools/precisao/README.md` | `:45`, `:71-72`, `:78`, `:112`, `:127` | os diagnósticos conhecidos e as categorias |
| `CLAUDE.md` | `:44`, `:48`, `:50` | as fontes novas, o portão e os testes |

## O que não muda

- **A regra** (`resolve.rs`), e nenhuma regra nova. O que o ensaio pedir de regra vai para o 5g ou para um passo próprio (RD-238, condição 1).
- O resto do extrator de Python (os visitantes e os tipos) e o leitor de Rust.
- **A verdade e as `occKey` das fixtures** (RD-57).
- **A `.studio` original:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301bfc83…`, `facts.jsonl` `57a5546d7f89…`. Nenhum run de referência novo.
- Os 26 fatos e as edições antigas.
- **Os nós e as ligações do grafo do Healthchecks** e do ray tracer.
- O catálogo e o contrato v0.

## Os limites que ficam (escritos aqui)

- **Os dois leitores lado a lado** até depois do passo 8 (RD-240), com a `rustpython-ast`, parada desde 2024, enquanto houver tradutor.
- **A t-string e qualquer default de parâmetro de tipo** ainda custam o arquivo inteiro (item 4).
- **A anotação escrita como texto que o leitor antigo não entende perde o tipo, sem aviso.** É o comportamento de hoje, e o passo não o muda.
  - No código: o erro de leitura do texto vira "sem tipo" (`python_types.rs:87`, o `.ok()?`). Não sai diagnóstico, e a chamada é decidida como se o parâmetro não tivesse anotação. No retorno, o tipo fica "não decidido" (`:653`).
  - Executado com o binário de hoje, num projeto de teste: o tipo some em `"Foo |"`, em `" Foo"` (com espaço antes), num texto de aspas triplas que começa com quebra de linha, numa f-string com aspas repetidas (Python 3.12) e numa t-string. A edição sai com 0 diagnósticos.
  - **Nos três projetos, nenhum caso.** O Healthchecks não tem anotação em texto; o recorte do Polar tem 370 e o Polar inteiro, 609, e o leitor de hoje lê todos os textos.
  - No v12, uma f-string nova ou uma t-string **dentro de um texto de anotação** segue este caminho, e não o do item 4: some só o tipo, e o arquivo é lido.
- **O nome citado numa anotação em texto composta não vira citação,** mesmo quando o leitor a entende. Também é de hoje. O extrator só anota o texto que é um nome simples (`python.rs:1040-1045`): `"Foo"` dá a `type_reference`, `"Foo | None"` não dá, e nada avisa. São 104 das 370 no recorte do Polar e 159 das 609 no inteiro. O tipo do parâmetro é lido nos dois casos; o que falta é a citação da classe.
- **Outras tracejadas viram lacuna:** 346 chamadas do recorte passam do limite de 8 candidatas. Subir o limite, ou decidir pela classe antes dele, é regra, e fica para o 5g ou depois.
- **A estimativa da população do Polar não cobre as chamadas dos 7 arquivos** (item 5).

## Paradas

- **P1, as categorias do portão** (item 1), com o grafo de hoje.
  - A lista chamada a chamada, que é a RT-25, num arquivo de previsão.
  - O portão com `--previsao` contra a linha de base do 5f: APROVADO, com essa mudança e nenhuma outra.
  - **Pare.** Com a aprovação do usuário, a linha de base é regravada, e o portão roda de novo contra ela.
  - **Um commit próprio, depois do "validado":** o portão com as categorias, o README dele, a previsão, a linha de base regravada e o relatório da parada; nada de `crates/`. O push quando o usuário pedir.
  - **A P1 fecha nesta ordem:** primeiro, o portão local **APROVADO** com `--previsao`; depois, o CI do commit verde em Ubuntu e em Windows (RD-120). Só então começa a P2. O CI roda só o `cargo test` (`.github/workflows/ci.yml:12`), e não o portão: ele diz que nada quebrou em `crates/`; o que confere as categorias é a rodada local.
- **P2, o leitor** (itens 2 a 5).
  - **Pare antes de baixar qualquer crate,** com a lista (nome, versão, tamanho, licença) para autorização.
  - Depois: a dependência, o tradutor, o perfil v12, o prefixo `t`, as recusas do item 4, as duas listas da RD-236 e a estimativa.
  - **Os testes:** as 30 construções da medição; o CRLF com `construcoes\35-fstring-linhas-crlf.py`; as recusas, uma por construção, com o default sem chamada; os perfis antigos intactos, do v1 ao v11.
  - `cargo test --workspace --locked`. **Pare.**
- **P3, o ensaio numa cópia** (RD-238, condição 2). O relatório traz:
  - a regra e o portão no leitor novo, com a previsão;
  - **a tabela de transição,** uma linha por chamada da amostra que muda: antes, depois, motivo e tipo da verdade (projeto ou fora);
  - **as 346 contra o mypy:** quantas tinham o alvo certo na lista de hoje (perda de alcance), quantas não tinham (ganho de honestidade) e em quantas o mypy não dá alvo. A régua é o `passo-05e\tipos\tipos-polar-hoje.jsonl`; falta conferir se ela cobre as 346;
  - **as 8 linhas cheias entre as 346,** uma a uma;
  - as marcas medidas no Polar inteiro, com a lista à parte do item 6;
  - as contas do item 7.

  **Pare** para o usuário validar a tabela, as marcas e a previsão.
- **P4, o fechamento:** a linha de base e as marcas gravadas com a aprovação do usuário; o portão de novo, contra ela; as baterias de tela; os READMEs, o `CLAUDE.md` e o `00-estado.md`; o segundo commit, depois do "validado"; o push quando o usuário pedir; o CI verde em Ubuntu e Windows (RD-120).

**Uma linha cheia falsa é parada obrigatória** em qualquer parada, como na RD-232.

## Critério de pronto

- `link_falso` em 0 nos três projetos, e nenhuma cheia certa a menos fora da previsão aprovada.
- **Toda chamada da amostra que muda está na tabela de transição,** com o motivo e o tipo da verdade.
- **As 8 linhas cheias entre as 346 continuam cheias,** conferido na P3.
- O run novo do Polar com 0 diagnósticos, e a edição guardada com exatamente os 7.
- Os nós e as ligações do Healthchecks e do ray tracer iguais aos do código de hoje.
- Os três nomes do `polar/kit/metadata.py` (`:55`, `:58`, `:63`) no lugar certo.
- As edições antigas abrem, e os quatro hashes da `.studio` original não mudam.
- O catálogo e o `delivery-v0.schema.json` sem mudança.
- As marcas de artefato validadas pelo usuário, e a lista para o 5g escrita.
- A linha de base regravada com a aprovação do usuário, na P1 e na P4, e o portão APROVADO contra ela nas duas.
- A P1 fechada antes da P2, nesta ordem: o portão local APROVADO com `--previsao`, o commit sozinho e o CI verde.
- `cargo test --workspace --locked`, as 10 baterias e o CI sem falha.

## O que o portão de precisão mede

- **Na P1:** o mesmo grafo, com uma chamada mudando de categoria.
- **Na P3, o ponto de partida da previsão** [estimativa por nome, sem a regra; `medicao-237/parada-2.md`, seção 6]:

  | Grupo | Quantas | O que deve acontecer |
  |---|---:|---|
  | `order_service.…` (PL-151, 158, 167, 170, 172, 175) | 6 | de `sem_candidato` a `ambigua` |
  | `SQLAlchemyMiddleware.get()` (PL-080, 084, 092), hoje artefato | 3 | a `lacuna_acima_do_limite_projeto` |
  | Outras `get`, com verdade de fora | 14 | de `candidatos_falsos` a `lacuna_acima_do_limite_fora` |
  | Tracejada com mais uma candidata (PL-152, 155, 159) | 3 | continuam `ambigua` no recorte, e podem virar artefato |
  | PL-109 (`run`), hoje artefato | 1 | lacuna ou tracejada errada |
  | PL-037 (`list`) | 1 | continua `fora_certa` |

- **No Healthchecks e no ray tracer:** nenhuma mudança de categoria depois da P1.

## Riscos

- **As 28 são piso.** A estimativa é por nome: não pega o que muda por herança, por import que passa a achar o módulo nem por tipo de retorno. Só o ensaio mede isso.
- **A API do Ruff é instável.** Fixada com `=`, o risco só aparece ao atualizar.
- **A `rustpython-ast` está parada desde 2024,** e o tradutor depende dela.
- **São 40 crates a mais,** para compilar e para acompanhar.
- **As categorias novas mudam as marcas de artefato.** Cinco das 12 chamadas que medem o 5g podem sair da conta até aquele passo medir o inteiro.
- **O Polar inteiro tem de ser gerado de novo** (520 s no código do 5e). O grafo dele, de 1,8 GB, não passa pelo portão: a medição é a do 5e, fora dele.
- **O grafo do recorte cresce** de 234 para 243 MB, ainda abaixo do limite de cerca de 512 MB do `loadGraph`.
- **Duas linhas de base num passo só** (P1 e P4). Cada uma tem a sua previsão, a sua aprovação e o seu commit. O da P1 não toca em `crates/` e fecha com o CI verde antes da P2: se o leitor novo falhar, as categorias ficam.

## Conferências do usuário

- P1: a RT-25 e o diff da linha de base; depois do portão local APROVADO, o commit próprio e o CI verde, antes da P2.
- P2: a lista das crates, antes de baixar; os testes das recusas, com os detalhes do `FILE_NOT_READ`.
- P3: a tabela de transição, as 8 linhas cheias, as contas das 346, as marcas que mudam e a lista para o 5g.
- P4: o diff da linha de base e o das marcas; os quatro hashes.
