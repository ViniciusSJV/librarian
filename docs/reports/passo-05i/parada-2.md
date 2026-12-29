# Passo 5i, Parada 2: a regra do `from_session`

**Data:** 28/12/2026. **Estado:** validada pelo usuário em 28/12/2026, com três ajustes só em documentos (a RD-323, a RD-324 e o limite da troca escrita fora da classe). A P3 não começou.

**Escopo:** o item 2 da [spec-05i](../../plano/spec-05i-from-session.md) (RD-285, RD-310 a RD-313 e RD-320), sobre o `2958fea`. Legenda: **[verificado]** (lido ou executado), **[leitura]** (minha interpretação), **[previsão]**. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05i\p2`, com `LEIAME.txt`. `resolve.rs` e `python_types.rs` são os de `crates/librarian-ingest/src/`.

## 1. Resumo

**O que você precisa saber:**

- **Quatro casos que a spec não descrevia** ficam como a P2 os fez (seção 7; RD-324). Nenhum muda uma resposta nos projetos. Os testes que faltam entram na P3.
- **A regra piora respostas em dois tipos de caso:** a tracejada vira cheia, e a cheia pode ser falsa (seção 6). Não há caso real no Polar, com o alcance de cada busca dito na seção 6.
  - as quatro variantes da classe misturada que o Librarian não lê, como a spec avisava;
  - a troca escrita fora da classe, `X.make = Outra.make`, achada na revisão.

**O que deu certo:**

- **263 cheias novas no recorte e 3.090 no Polar inteiro,** com a RD-312 ligada: 0 perdidas, 0 de alvo trocado [verificado]. São as mesmas da documentação, uma a uma, com os mesmos alvos.
- **O mypy** concorda em 263 e em 3.081, e não nega nenhuma. As 9 sem ele são as mesmas 9 que você conferiu no fonte.
- **O Healthchecks e o ray tracer:** nenhuma resposta diferente, em nenhum campo.
- **O portão:** **APROVADO** com as 21 marcas e, numa cópia, com as 20. Mudaram só as chamadas previstas, e nenhum `link_falso` nos três projetos (seção 5.6).
- **Os testes:** 770 passam, 0 falham, 1 ignorado. O build de release não dá nenhum aviso.

## 2. O que mudou

| Crate | Arquivo | O que mudou |
|---|---|---|
| `librarian-ingest` | `resolve.rs` (+33/−1) | `self_of_the_class` (`:1660`), a regra com todas as condições; a chamada dela no tipo pelo retorno (`:1623`) |
| | `extractors/python_types.rs` (+1) | o fato `only_classmethod` (`:942`): `@classmethod`, e nenhum outro decorador |
| | `tests/from_session_5i.rs` (+215) | 20 testes novos, a partir da `:853` |
| os outros cinco | — | nada |

Fora de `crates/`: as RD-323 e RD-324 em `decisoes.md`, com as contagens (de 322 a 324) no `CLAUDE.md`, no `PLANO.md` e no `00-estado.md`; a linha dos agentes do `PLANO.md`; o CI da P1, da P1b e dos commits de README no `00-estado.md`; a RD-324 e o limite da troca fora da classe na spec; e a previsão, em `tools/precisao/`. O grafo, a edição, o catálogo, o contrato, as fixtures, a linha de base e os READMEs não mudaram.

**Como a regra funciona:** quando `x = X.m(…)` se liga por linha cheia a um `classmethod` que devolve `Self`, o tipo do `x` passa a ser `X`, e não a classe que escreve o `m`. O resto (o despacho nas subclasses, a conferência da P1) é o código que já existia. Se faltar uma condição, a função não responde, e vale a resposta de hoje.

## 3. A previsão [previsão]

`tools/precisao/previsao-passo-05i-p2.json`, escrita às 15:12:00 de 28/12/2026, antes de escrever a regra; sha256 `9c12ac9138966cb12f77a76cea772c904fb67fd88894f2482e4835a5ee4acd0c`. O arquivo não mudou depois.

O mapa que o portão lê tem 6 chamadas, e não 7. Com as marcas de hoje, a PL-174 é artefato, e o portão não a compara: ela está em `fora_do_portao`, como se fez no 5g.

## 4. Os testes [verificado]

**A suíte:** rodei `cargo test --locked` em partes simultâneas, com 12 threads no total, e não num comando só. As partes cobrem os 56 binários de teste do workspace, mais os testes de documentação. Somam 770, os 750 da P1b e os 20 novos.

**Os da regra,** cada caso com a regra desligada e ligada numa cópia (`med/casos-*.txt`):

| Teste (linha) | Desligada | Ligada | Falha sem a regra? |
|---|---|---|---|
| `a_classmethod_that_returns_self_…` (876) | tracejada `Base`, `X` | cheia `X.m` | sim |
| `the_direct_call_a_field_and_an_alias_…` (881), 3 casos | tracejada `Base`, `X` | cheia `X.m` | sim, os 3 |
| `self_in_each_way_to_write_it` (889), 5 formas | tracejada `Base`, `X` | cheia `X.m` | sim, as 5 |
| `the_overload_signatures_do_not_count` (896) | tracejada `Base`, `X` | cheia `X.m` | sim |
| `a_subclass_that_overrides_the_method_…` (903) | tracejada `Base`, `X`, `Y` | tracejada `X`, `Y` | sim |
| `a_body_that_only_builds_the_class_…` (909) | tracejada `Base`, `X`, `Y` | tracejada `X`, `Y` | sim |
| `two_classes_of_the_same_name_…` (916) | tracejada com as três | cheia, cada uma no seu arquivo | sim |
| `an_abc_is_no_metaclass` (933), 2 casos | tracejada `Base`, `X` | cheia `X.m` | sim, os 2 |
| `a_class_of_a_library_as_a_base_…` (940) | tracejada `Base`, `X` | cheia `X.m` | sim |
| os 8 `guard_…` (946 a 1013) | a de hoje | igual | não (guarda) |

**As guardas não são vazias.** Desliguei as condições da regra uma a uma, e cada uma derruba ao menos um teste: só `classmethod`, a corrotina, a origem do `Self`, a origem do `classmethod`, o nome da classe, o decorador, a metaclasse, a base sem nome e a base de fora (`med/mutantes/`).

## 5. As medições, contra a P1b [verificado]

O "antes" é o código da P1b: as respostas dele no Polar inteiro saíram iguais, byte a byte, às guardadas na P1b.

### 5.1 As respostas, chamada a chamada

| | Healthchecks | Ray tracer | Recorte | Inteiro |
|---|---:|---:|---:|---:|
| Chamadas | 16.287 | 2.545 | 18.203 | 139.062 |
| Mudam | 0 | 0 | 263 | 3.091 |
| Cheias novas | 0 | 0 | 263 | 3.090 |
| Perdidas, ou com o alvo trocado | 0 | 0 | 0 | 0 |
| O mypy concorda | | | 263 | 3.081 |
| O mypy não resolve | | | 0 | 9 |
| O mypy nega | | | 0 | 0 |

De onde vêm as 3.091 do inteiro: 800 de lacuna acima do limite, 1.408 de tracejada com 1 candidata e 882 de tracejada com 2 ou mais viram cheia; 1 continua tracejada.

- **A que continua tracejada** é a prevista, `polar/transaction/export.py:176`, de 8 candidatas para 7: sai a `RepositoryBase.get_base_statement`, que não roda. No recorte, nenhuma.
- **As 9 sem o mypy,** as mesmas da documentação: `polar/customer_meter/service.py:482`, `:506`, `:510` e `:514`; `services/event-mover/src/event_mover/__init__.py:74`; `tests/customer_meter/test_service.py:1821`; `tests/declarative_config/test_service.py:5568`; `tests/organization_review/test_tasks.py:224` e `:230`.
- **"0 falsas"** quer dizer: o mypy não nega nenhuma, e as 9 restantes você conferiu.

### 5.2 Contra os casos da correção (P1 e P1b)

Toda cheia nova passa pela conferência da P1 no próprio código. Conferi também por fora, pela árvore do Python, nos 2.444 arquivos do Polar inteiro, com os 527 nomes de método das cheias novas:

- **0 classes** gravam um desses nomes por `self.m = …` ou `cls.m = …`, o religam no corpo, o apagam, ou têm o `def` sob condição ou um slot com ele.
- **6 classes anotam** um desses nomes (`revoke`, `is_open`), e nenhuma é dona de uma cheia nova: são esquemas, formulários e `TypedDict`.
- **0 classes** que o Librarian não lê (em função, sob `if`, por `type(…)`) herdam das donas.

A conferência não pega `setattr`, `K.m = …` fora da classe nem classes de fora do repositório.

**O decorador desconhecido (RD-316):** 4 das cheias novas do inteiro (2 no recorte) vão para um método com `@asynccontextmanager`: `BillingIntervalRepository.local_lock_timeout` e `local_statement_timeout`, uma cada, e `CustomerRepository.create_context`, duas. É o limite já aceito, e esse decorador chama o método. Elas se somam às 222 e 22 da RD-316; não refiz o total.

### 5.3 A segunda ordem (RD-190)

0, como na documentação. As mudanças são as mesmas de lá, e lá cada uma foi ligada à própria chamada da regra: 3.090 pelo `RepositoryBase.from_session` e 1 pelo `BaseForm.model_validate_form`. O código também não permite uma segunda ordem: o tipo pelo retorno vai um nível só [leitura].

### 5.4 A amostra, no recorte e no inteiro

| Chamada | Recorte | Inteiro | Artefato |
|---|---|---|---|
| PL-153, 160, 162, 163, 166, 169 | `ambigua` → `correta` | igual | não |
| PL-174 | `ambigua` → `correta` | `lacuna_acima_do_limite_projeto` → `correta` | deixa de ser |
| PL-111 | `sem_candidato`, não muda | `ambigua` → `correta` | continua |
| PL-187 | `candidatos_falsos`, não muda | `lacuna_acima_do_limite_projeto` → `correta` | continua |
| PL-197 | `candidatos_falsos`, não muda | `ambigua` → `correta` | continua |

Nenhuma outra das 201 muda. São 20 marcas, contra 21, como na spec.

### 5.5 O tempo no Polar inteiro

Só a resolução das 139.062 chamadas, com 12 fios, em três pares intercalados:

| Código | Rodadas | Mediana |
|---|---|---:|
| P1b | 35,2, 35,7 e 36,4 s | 35,7 s |
| P2 | 30,6, 31,3 e 31,1 s | **31,1 s (−13 %)** |

As seis rodadas são do mesmo processo, com a regra ligada e desligada por um interruptor que só existe no medidor: uma carga de 274 s em vez de seis. No recorte, as respostas desse medidor são iguais às dos dois códigos sem o interruptor. O ganho deve vir das chamadas que agora se decidem pelo tipo, sem passar pelas homônimas [leitura].

### 5.6 O portão

Duas rodadas, uma de cada vez, contra a linha de base `fd3b4e17…` e com a previsão da seção 3. As fontes são `b732df378a969432b14928b53d60818547048a9ceb1fdc7473c9afc4bd666047` (252 arquivos).

| | 21 marcas (repositório) | 20 marcas (cópia) |
|---|---|---|
| Resultado | saída 0, **APROVADO**, 768 s | saída 0, **APROVADO**, 755 s |
| Polar: chamadas que contam | 180 | 181 |
| `correta` | 70 (eram 64) | 71 |
| `fora_certa` | 43 | 43 |
| `ambigua` | 7 (eram 13) | 7 |
| Cheias certas | 113 (eram 107) | 114 |
| `link_falso` | 0 | 0 |
| Mudaram de categoria | PL-153, PL-160, PL-162, PL-163, PL-166 e PL-169, de `ambigua` a `correta` | as mesmas 6; a PL-174 entra na conta como `correta` |

- **A PL-174:** na primeira rodada o portão a mostra como `MUDOU`, porque a marca dela diz `ambigua` e hoje ela é `correta`. As outras 20 marcas estão iguais. Na segunda, ela conta, mas não é comparada: a linha de base não a tem. As marcas do repositório não mudaram; isso é da P3.
- **A segunda rodada** usa o mesmo binário da primeira (`--bin`), e por isso o relatório dela diz "fontes desconhecidas".
- **O Healthchecks (171 chamadas, 106 cheias certas) e o ray tracer (70, 57):** nenhuma chamada muda de categoria, e os usos são iguais aos da P1b. A auditoria dos fatos também.
- **Os 162 níveis sintéticos:** iguais aos da P1b. Contra a linha de base muda um só, o `CN-py-religada-objeto`, que já mudava na P1b.
- **O `used_by` do Polar:** 0 exceções. As ligações conferidas caem de 2.928 para 2.853. Refiz a conta com o medidor nos mesmos 951 símbolos: 42 chamadas perdem 75 pontas tracejadas, e nenhuma ponta entra. O total do medidor fica 1 abaixo do portão, antes e depois (2.927 e 2.852); não procurei a causa dessa diferença de 1.

### 5.7 No fim

Conferido depois das duas rodadas, e igual ao começo:

| | sha256 |
|---|---|
| `.studio`, Healthchecks (933 arquivos) | `cbf718d99cc6…` |
| `.studio`, ray tracer (43) | `44c30cc5b50d…` |
| `.studio`, `polar-d2` (266) | `77d5301bfc83…` |
| `facts.jsonl` | `57a5546d…` |
| linha de base | `fd3b4e17…` |
| previsão | `9c12ac91…` |

O `--gravar-base` não foi usado.

## 6. Os limites

### As variantes da RD-319, com `x = X.make()` e o `make` numa classe-mãe [verificado]

As que a P1 corrigiu respondem certo também aqui (`:1029`, `:1044`): com a regra, saem os corpos que podem rodar. As quatro que ficam como limite (`:1051`):

| A subclasse que o Librarian não lê | Antes da regra | Depois |
|---|---|---|
| a classe de fora com o próprio `m` | tracejada, só `X` | cheia `X`, que pode ser falsa |
| a classe escrita dentro de uma função | tracejada, só `X` | cheia `X`, que pode ser falsa |
| a classe nos dois ramos de um `if` | tracejada, só `X` | cheia `X`, que pode ser falsa |
| a classe feita por `type(…)` | tracejada, só `X` | cheia `X`, que pode ser falsa |

Antes, a tracejada já não mostrava o método do `Mixin`; o que se perde é o aviso de que há dúvida. É o que a spec aceita na RD-319, condição 1.

### A troca escrita fora da classe

Com `X.make = Outra.make` fora da classe, o `x.m()` de `x = X.make()` passa, com esta regra, de tracejada a cheia, e a cheia pode ser falsa. O Librarian não vê a troca escrita fora da classe: isso já era limite da P1. O que muda é que a resposta fica pior.

Achado do Claude na revisão, com um teste em cópia. São 0 casos no Polar para o `from_session` e o `model_validate_form`, por busca de texto no `d15f7e7`; refiz a busca e deu o mesmo. A busca não pega o `setattr` com o nome montado nem a troca por outro nome da classe em tempo de execução.

### Os outros

Os da spec valem sem mudança: a anotação que mente, a classe que uma biblioteca troca, o `cls(…)` (RD-313) e o tipo exato (RD-310). Fora a troca escrita fora da classe, nenhuma forma nova de linha cheia falsa apareceu nesta parada.

## 7. O que a spec não dizia (RD-324)

**Decidido pelo usuário em 28/12/2026: os quatro ficam como estão** (RD-324). Os testes dos dois últimos entram na P3, antes do portão. Nos quatro casos, 0 respostas mudam nos projetos: as 263 e as 3.090 saem inteiras.

| Caso | O que o código faz | Por quê |
|---|---|---|
| Uma base que o Librarian não sabe nomear (`class X(Base, faz())`) | a resposta de hoje (teste na `:957`) | ela pode ter um decorador ou uma metaclasse, e a RD-312 não pode ser conferida |
| `metaclass=ABCMeta`, escrito no projeto | a resposta de hoje (teste na `:946`) | a RD-312 só abre exceção para herdar de `ABC` |
| `Optional[Self]`, `Union[Self, None]` e `Annotated[Self, …]` | a regra vale, sem teste próprio | o leitor já os lê como o tipo de dentro; a spec só cita `Self \| None`. 0 `Optional[Self]` e `Annotated[Self` no Polar, por busca de texto |
| `Self` importado de dois lugares (`try` do `typing`, `except` do `typing_extensions`) | a resposta de hoje, sem teste próprio [leitura] | a origem não é uma só |

## 8. O que você valida

| Onde | O que deve aparecer | O que significa |
|---|---|---|
| `docs/plano/decisoes.md`, RD-323 | o seu texto | transcrito sem mudança |
| `docs/plano/PLANO.md:87` | o ciclo da lacuna, com o LangGraph, no Hiro | a RD-323 aplicada |
| `docs/plano/00-estado.md:223` | o CI verde (run 136) e os avisos do log não conferidos | o registro da P1 e da P1b |
| `resolve.rs:1660` | `self_of_the_class`, com as condições da spec | é a regra inteira |
| `tests/from_session_5i.rs:853` em diante | os 20 testes | um por linha da tabela da spec, mais os da RD-319 |
| a mesma, `:1051` | `limit_a_mixed_subclass_…` | a piora aceita, escrita como limite |
| `tools/precisao/previsao-passo-05i-p2.json` | 6 chamadas no mapa e a PL-174 fora dele | a previsão, com o hash da seção 3 |
| seção 7 | os quatro casos | a sua decisão, na RD-324 |

**O diff,** como foi para a sua validação, antes dos três ajustes: `C:\Users\beatl\librarian-gabaritos\passo-05i\p2\parada-2.diff`, sobre o `2958fea`, com os arquivos novos. Este relatório faz parte dele, e um arquivo não pode conter o próprio hash; por isso o sha256 dele está em `parada-2.sha256`, ao lado, e na mensagem de entrega. O que dá para conferir por aqui é o mesmo diff sem este relatório, `parada-2-sem-relatorio.diff`: sha256 `6890d83a0e9a7d421e25b0c0b796376829920ad0702efed1dd2f5907f05bdafa`.

## 9. A mensagem de commit proposta

```
ingest: passo 5i, P2, a regra do from_session

Em x = X.from_session(session), o Self que o classmethod devolve e um X
ou uma subclasse de X, e nao a classe que escreve o metodo (RD-285,
RD-310 a RD-312, RD-320). Se faltar uma condicao, vale a resposta de
antes.

263 linhas cheias novas no recorte do Polar e 3.090 no inteiro, nenhuma
perdida e nenhuma negada pelo mypy. O Healthchecks e o ray tracer nao
mudam. 20 testes novos. O portao de precisao aprovado contra a fd3b4e17,
so com as 6 mudancas previstas.

Documentos: a RD-323, o ciclo da lacuna no Hiro Protagonist; a RD-324,
os quatro casos que a spec nao descrevia; e o CI da P1 e da P1b.
```
