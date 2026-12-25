# Documentação do passo 5i, Parada 2: a escrita

**Data:** 24/12/2026, com os ajustes de 25/12/2026. **Sessão:** de documentação, a mesma das Paradas 1a e 1b. **Estado:** validada pelo usuário em 25/12/2026, com as correções de texto da seção 3.4; commit local, sem push.

Nada mudou em `crates/`, em `tools/`, nas fixtures, na linha de base nem na `.studio` original. Nada foi instalado.

**Marcas:** [verificado] foi lido ou executado nesta sessão; [leitura] é interpretação minha; [previsão] é o que o passo deve mostrar.

## 1. Resumo

- **As RD-303 a RD-320 estão no `decisoes.md`**, 18 decisões, com o texto do usuário sem mudança.
- **A [spec-05i](../../plano/spec-05i-from-session.md) está escrita.** A P1 é a correção, a P2 é a regra e a P3 é o fechamento.
- **O plano ganhou um passo:** a medição do Python inteiro, entre o 5i e o segundo projeto Rust, que é o ripgrep.
- **O `del m` sob condição estava errado no protótipo** quando outra classe tem um método de mesmo nome: a lista trazia a classe alheia e, acima do limite de candidatas, saía lacuna. A spec e os testes foram corrigidos, e o ajuste foi medido (seção 3.1).
- **O limite da DEC-44 fica desatualizado em parte.** Nenhum teste muda o que espera; três textos vão para a P1, para você validar (seção 3.2).
- **As duas perguntas foram respondidas:** a metaclasse de uma biblioteca não conta (RD-320), e os READMEs mudam agora (seção 6).
- **O ajuste do `del m` conta como pequeno,** pela sua resposta (seção 3.1).
- **As correções da validação** estão na seção 3.4, com duas variantes do campo anotado que ficam como limite.

## 2. O que esta parada escreveu

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | As RD-303 a RD-320, antes de "Notas para as specs". O título e o "Estado" vão até a RD-320. Uma nota na RD-285 (a ordem e as 9 cheias), uma na RD-300 (as outras linhas falsas), uma na RD-210 (o projeto é o ripgrep) e uma na RD-318 (o ajuste conta como pequeno). A RD-283 não ficou desatualizada |
| `docs/plano/spec-05i-from-session.md` | Nova, no formato da spec-05h, com a tabela "RD → onde entrou" |
| `docs/plano/PLANO.md` | A faixa das decisões; a linha do 5i, com o nome, o link e os números certos; a linha nova da medição da RD-308, que também conta as cheias que dependem da RD-320; o ripgrep na linha do Rust, que passa a depender também do 5i e da medição; as dependências do 6 |
| `docs/plano/00-estado.md` | A data, as decisões (320), o bloco da documentação 5i, o próximo trabalho e a ordem dos passos. Em "Para acompanhar": as três contagens a refazer, as classes não lidas, a metaclasse de biblioteca (RD-320), o decorador desconhecido, o `cls(…)` e o `from_session`. Em "Dados fora do Git", a pasta da documentação 5i |
| `CLAUDE.md` | Só a faixa das decisões, de RD-302 para RD-320 |
| `README.md`, `README.pt-BR.md` | As duas linhas "a nomear" viram três (seção 6) |
| `docs/reports/documentacao-5i/` | Os três relatórios |

**O que mudou em cada crate (RD-91):** nada.

## 3. Os cinco itens de antes da Parada 2

### 3.1 O `del m`: o motivo e a lista [verificado]

**O motivo.** Saía `SINGLE_SAME_NAME_CANDIDATE`, "Only one declaration matches the written name; nothing else confirms it.", que é falsa: há duas declarações ou mais. Cabe `SAME_NAME_CANDIDATES`, "Several declarations of the project match the written name; the code does not decide which.". O custo é uma linha em `crates/librarian-ingest/src/graph/v2.rs:524`, sem motivo novo.

**A lista depende da condição:**

- **`del m` sem condição:** o apagado não aparece, porque nunca roda.
- **`del m` sob `if` ou `try`, com `m` na base:** o `m` da classe e o `Base.m` podem rodar, e a lista traz os dois.

**O que a spec dizia.** O item 1.5 já dizia "tracejada, com os dois", e o teste previsto também. Faltava dizer que outras classes não entram, e o que sai acima do limite. A frase "o apagado não aparece", deste relatório, não dizia que só vale sem condição.

**O que o protótipo fazia.** Nesse caso ele não montava a lista: devolvia todas as declarações do nome (`self.admit(…)`, no ramo `Some(false)` da conferência; `documentacao-5i\scripts\prototipo-r300.py:186`; a lista nova está em `scripts\prototipo-del.py:24`). O caso medido só tinha duas declarações, e por isso saía certo. Medi de novo, com outras classes que têm um método de mesmo nome, sem relação com a chamada:

| `del m` sob `if`, no `try` ou no `except` | Antes do ajuste | Depois |
|---|---|---|
| Nenhuma classe alheia | tracejada, os dois | tracejada, os dois |
| Uma classe alheia | tracejada, **os dois e a alheia** | tracejada, os dois |
| 40 classes alheias | **lacuna `ABOVE_CANDIDATE_LIMIT`** | tracejada, os dois |

**O mesmo erro estava em três casos vizinhos,** corrigidos pelo mesmo ajuste:

| Caso | Antes | Depois |
|---|---|---|
| O `def m` sob `if` (RD-314) | igual à tabela de cima | tracejada, os dois |
| O `del m` sem condição, e a `Base` o apaga sob `if` | só o `Base.m` | o da `Base` e o da mãe dela |
| Uma subclasse sobrescreve o `m`: o despacho | o da classe, mesmo apagado, e o da subclasse; faltava o `Base.m` | os que podem rodar |

Nenhum deles dava linha cheia falsa. O que estava errado era a lista, ou a lacuna no lugar da tracejada.

**O custo:** cerca de 35 linhas em `resolve.rs`, das quais 5 no caminho do despacho, contra as cerca de 6 que a RD-318 tinha pedido até aqui. A busca do passo 2.4b, o catálogo, o contrato, o grafo e o perfil v12 não mudam. **Medido com o ajuste:** nenhuma resposta muda no Healthchecks, no ray tracer, no recorte e no Polar inteiro (iguais, byte a byte, às da seção 5, só com a correção e com tudo), e os 395 testes do `librarian-ingest` passam nos dois modos.

**Sua resposta (25/12/2026):** conta como ajuste pequeno, e fica. Vale também para a RD-314 e para o despacho. Está numa nota na RD-318.

**O que continua com a lista de todos os homônimos** (escrito nos limites da spec): a troca possível que não é `del` nem `def` (`m = print` sob `if`, `self.m = …`, o campo anotado) e o `del m` sob `if` sem outro `m` que possa rodar depois dele. Acima do limite, sai lacuna. A primeira parte já estava no `parada-1a.md`, seção 4.3, mas não na spec.

**Onde ver:** `documentacao-5i\scripts\controle-del.py` (16 casos, com 0, 1 e 40 classes alheias, 48 arquivos, executados no Python com a condição verdadeira e falsa), `prototipo-del.py` e `controle-del\tabela.txt`.

### 3.2 A DEC-44 [verificado]

O texto dela: "uma base de fora antes de `T` numa subclasse não conta, e o link continua único".

- **Continua verdade** que a base de fora em si não conta.
- **Deixa de ser sempre verdade** que o link continua único: um `Mixin` do projeto depois dela entra na lista.
- **Nenhuma asserção antiga muda.** Com o protótipo, os 395 testes passam.
- **Três textos a trocar na P1,** com a proposta na spec, item 1.8: dois comentários no código e uma nota na `DECISOES.md:54`.

### 3.3 Os outros três

- **A resposta da decisão 11** está no `parada-1b.md`, seção 14.6; o "Estado" e o resumo, atualizados.
- **A frase "Nenhuma muda uma resposta"** foi corrigida: não vale para a opção (d), que não foi medida.
- **A sua conferência** de `resolve.rs:2477`, `:2488` e `python_types.rs:287` está na seção 14.7.

### 3.4 As correções da validação (25/12/2026) [verificado]

Todas batem com o protótipo. Conferi cada caso no projeto fabricado, com o Python ao lado:

- **Item 1.2 da spec:** o que continua linha cheia com o `self.m = …` e no campo anotado.
- **Item 4 da spec:** os casos das seções 5.1 a 5.4 da Parada 1a que faltavam. Um mudou pela RD-305: um `dataclass` do projeto é um decorador qualquer, e sai tracejada.
- **O despacho** muda nos itens 1.5 e 1.8, e a última linha da tabela do 1.5 diz "sem condição".
- **Uma contagem a mais** a cada projeto novo: a troca possível que lista classes alheias ou vira `ABOVE_CANDIDATE_LIMIT` (hoje, 0).

**Como li a RD-317** [leitura]. Ao pé da letra, "a classe do receptor tem decorador" pegaria também a `@dataclass(init=False)` e a dataclass cuja mãe comum só anota o campo. As duas são cheias certas, e a primeira você mandou manter. Li o "como na RD-305" assim: o `@dataclass` do Python é lido à parte. Medi as duas leituras no projeto fabricado, e só esta dá as respostas certas nos dois casos. Nos projetos, a RD-317 continua para a P1 medir.

**Duas variantes ficam com linha cheia falsa possível** [verificado]. Estão nos limites da spec, e nenhuma regra nova foi criada:

| Caso | O que roda | Resposta |
|---|---|---|
| `m: InitVar[T]` com o `@define` do attrs | o valor do campo | cheia para o `Base.m` |
| O campo numa `@dataclass(init=False)`, com o receptor numa filha `@dataclass` comum | o valor do campo, quando passado | cheia para o `Base.m` |

Casos reais: 0. Nem o Healthchecks nem o Polar inteiro usam `InitVar` ou `@dataclass(init=…)`, pela árvore do CPython, em 649 e 7.573 classes. A conta não pega apelidos nem decorador guardado em variável.

**Onde ver:** `documentacao-5i\controle\`, `controle-final\` (23 casos) e `controle-desc\` (4 casos); os scripts `controle-final.py`, `controle-desc.py`, `prototipo-317.py`, `tabela-final.js` e `conta-initvar.py`.

## 4. Conferido pelo usuário no fonte (RD-155)

- **Parada 1a, 23/12/2026:** `crates/librarian-ingest/src/resolve.rs:1265-1266` e o começo da `search` (`:2294-2298`); `documentacao-5i\minimos\proj\app\quatro.py`; `documentacao-5i\casos\roda-python.txt` inteiro.
- **Parada 1b, 23/12/2026:** `polar/kit/repository/base.py:243-245`; `polar/transaction/export.py:174-176`; `tests/organization_review/test_tasks.py:18-23` e `:222-230`. Do `resolve.rs:1558`, só o começo do trecho (`if name == "Self"`).
- **As 9 cheias novas sem o mypy, todas conferidas:**
  - em 23/12/2026: `tests/organization_review/test_tasks.py:224` e `:230`;
  - em 24/12/2026: `tests/declarative_config/test_service.py:5568`, `tests/customer_meter/test_service.py:1821`, `polar/customer_meter/service.py:482`, `:506`, `:510` e `:514`, e `services/event-mover/src/event_mover/__init__.py:74`.
- **Complemento da 1b, 24/12/2026:** `resolve.rs:2477` e `:2488`; `extractors/python_types.rs:287`.

## 5. A medição da forma final [verificado]

O protótipo com tudo ligado: a correção, a regra, a RD-318 com o motivo certo e a RD-319.

| Conjunto | Chamadas | Mudam só com a correção (a P1) | Mudam com tudo (a P2) | O mypy concorda |
|---|---|---|---|---|
| Healthchecks | 16.287 | 0 | 0 | — |
| Ray tracer | 2.545 | 0 | 0 | — |
| Polar, recorte | 18.203 | 0 | 263, todas cheias novas | 263 |
| Polar, inteiro | 139.062 | 0 | 3.091: 3.090 cheias novas e 1 tracejada, de 8 para 7 candidatas | 3.081; as outras 9 ele não julga |

Nenhuma cheia de hoje se perde nem troca de alvo.

- **As respostas são iguais, byte a byte,** às da mesma medição sem a RD-319 e com o motivo antigo.
- **Os testes do `librarian-ingest`,** na cópia, com a correção sozinha e com tudo: 395 passam, 0 falham, 1 ignorado. Os outros crates não rodaram.

**O que continua sem medição pela regra:**

- **RD-317:** a P1 mede.
- **RD-312:** a P2 mede. **Uma estimativa pela árvore do Python** não achou risco: as cheias novas usam 6 classes no recorte e 105 no Polar inteiro, e nenhuma delas, nem uma base do projeto, tem decorador ou metaclasse escritos na classe [verificado]. A conta segue as bases pelo último nome, sem apelidos.
- **A metaclasse que vem de uma biblioteca não conta** (sua resposta, RD-320). A cheia do `form.amount_in_smallest_unit()` fica, e o Polar inteiro continua com 3.090.

## 6. As linhas dos READMEs: mudadas agora

**Sua resposta (25/12/2026):** no mesmo commit, com um texto novo na segunda coluna da linha da medição. Os dois mudaram juntos, com a analogia nova, e nada mais neles mudou.

**`README.md`:**

```markdown
| 5i | The `Self` a class method returns: `X.from_session(session)` gives an `X` or a subclass, not the class that writes the method. Before it, possible false full lines are fixed | Whoever is born into a family takes its name, not the chronicler's | planned |
| (to name) | The whole Python measured, with no new rule: the full lines of the Polar and of Healthchecks compared with a type checker, and a sample of those it cannot judge checked by a person | Take stock of the whole collection before inking the catalog | planned |
| (to name) | A second, large Rust project, ripgrep: measured, fixed and with its truth validated | Try the catalog on a fourth collection, in another language | planned |
```

**`README.pt-BR.md`:**

```markdown
| 5i | O `Self` que um método de classe devolve: `X.from_session(session)` dá um `X` ou uma subclasse, não a classe que escreve o método. Antes, a correção de linhas cheias falsas possíveis | Quem nasce numa família leva o nome dela, não o do cronista | planejado |
| (a nomear) | O Python inteiro medido, sem regra nova: as linhas cheias do Polar e do Healthchecks comparadas com um verificador de tipos, e uma amostra das que ele não julga conferida por uma pessoa | Fazer o inventário da coleção inteira antes de passar o catálogo à tinta | planejado |
| (a nomear) | Um segundo projeto Rust, grande, o ripgrep: medido, corrigido e com a verdade validada | Testar o catálogo numa quarta coleção, de outra língua | planejado |
```

## 7. As conferências do fim [verificado]

- **A transcrição:** os blocos da RD-303 à RD-318 no `decisoes.md` são iguais, caractere por caractere, aos do `decisoes-303-a-318.md` (sha256 `13c521dc…`), que ficou fora do repositório e do commit. A RD-319 e a RD-320 vieram das suas mensagens.
- **A tabela "RD → onde entrou"** da spec: 39 linhas, uma por decisão ou condição. As condições só de documento apontam para o `PLANO.md` ou o `00-estado.md`.
- **Os quatro hashes da `.studio` original:** iguais aos do início (Healthchecks `cbf718d9…`, ray tracer `44c30cc5…`, `polar-d2` `77d5301b…`, `facts.jsonl` `57a5546d…`).
- **A linha de base:** `fd3b4e17…`, a mesma. O HEAD era `d8b08a6` antes do commit.
- **O `git status`:** só os quatro documentos e os dois READMEs mudados, a spec nova e a pasta dos relatórios. Nada em `crates/` nem em `tools/`.
- **As pastas:** `documentacao-5i\` tem 5,2 GB. Nada foi apagado.

## 8. O que você valida

Validado em 25/12/2026, com as correções da seção 3.4.

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `docs/plano/decisoes.md`, de `## RD-303` a `## RD-320` | os seus textos, na ordem | a transcrição está certa |
| `docs/plano/decisoes.md`, RD-210, RD-285, RD-300 e RD-318 | uma nota em cada, de 25/12/2026 na RD-210 e na RD-318 | o que ficou desatualizado está dito |
| `docs/plano/spec-05i-from-session.md`, "Tabela: RD → onde entrou" | cada condição sua com um lugar | nenhuma condição se perdeu |
| A mesma spec, item 1.8 | os três textos propostos da DEC-44 | o que a P1 vai trocar |
| A mesma spec, item 1.5, "A lista da tracejada" | só os que podem rodar, sem as classes alheias | a RD-318 e a RD-314 estão cumpridas |
| A mesma spec, item 2, o último parágrafo | a RD-320 | a metaclasse de biblioteca não conta |
| `README.md:173-175` e `README.pt-BR.md:176-178` | as três linhas | os READMEs acompanham o plano |
| A mesma spec, "Os limites que ficam" | o primeiro item, a classe misturada | a condição 1 da RD-319 |
| `docs/plano/PLANO.md`, linhas do 5i, da medição e do Rust | 263, 3.090 e 9; a RD-308; o ripgrep | o plano está atualizado |
| `docs/plano/00-estado.md`, "Próximo trabalho" e "Para acompanhar" | a ordem nova; as três contagens | a próxima sessão começa certo |

**O que a sessão já conferiu e você não precisa refazer:** a transcrição, a medição da forma final, os testes na cópia e os hashes.

## 9. A mensagem de commit

```
docs: documentacao do passo 5i, o from_session; RD-303 a RD-320

A spec do 5i, as RD-303 a RD-320, o PLANO com a linha do 5i, a linha nova
da medicao do Python inteiro e o ripgrep como segundo projeto Rust, o
estado, o CLAUDE.md e as linhas dos dois READMEs. Relatorios em
docs/reports/documentacao-5i/. Nada em crates/, tools/, fixtures ou linha
de base.
```
