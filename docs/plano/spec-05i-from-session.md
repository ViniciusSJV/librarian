# Spec do passo 5i: o `from_session`

**Estado:** escrita em 24/12/2026 e ajustada em 25/12/2026 (documentação do 5i, Parada 2; RD-303 a RD-320). Validada pelo usuário em 25/12/2026 e, no mesmo dia, ajustada pela RD-321, na P1, e pela RD-322, na P1b. A P1 foi validada pelo usuário em 25/12/2026 ([parada-1.md](../reports/passo-05i/parada-1.md)); a P1b, no mesmo dia ([parada-1b.md](../reports/passo-05i/parada-1b.md)); a P2, validada pelo usuário em 28/12/2026 ([parada-2.md](../reports/passo-05i/parada-2.md)), com os quatro casos da RD-324. A P3, o fechamento, em 29/12/2026 ([parada-3.md](../reports/passo-05i/parada-3.md)), com a RD-325.

As citações de `crates/` são do código do `d8b08a6`, fontes `3c6d4bb0…` (251 arquivos).

**Lê junto:**
- `CLAUDE.md` e [00-estado.md](00-estado.md);
- as RD-300, RD-304 a RD-322, RD-324 e RD-325 em [decisoes.md](decisoes.md); também as RD-57, 155, 190, 224, 226, 227, 232, 243 (item 4), 254, 256, 259, 274, 283, 288, 295 e 299;
- a medição: [parada-1a.md](../reports/documentacao-5i/parada-1a.md) (a correção), seções 3 a 8 e 12, e [parada-1b.md](../reports/documentacao-5i/parada-1b.md) (a regra), seções 3 a 8 e 14.

O material está em `C:\Users\beatl\librarian-gabaritos\documentacao-5i\` (com `LEIAME.txt`): o medidor, os protótipos, os projetos fabricados e as medições. O "antes" são os runs de `C:\Users\beatl\librarian-gabaritos\passo-05h\p2b\`, só para leitura.

## Objetivo

Duas partes, em dois commits:

1. **A correção:** fechar as linhas cheias falsas possíveis que a documentação achou no código de hoje. Nenhuma tem caso real nos projetos.
2. **A regra:** em `x = X.from_session(session)`, ler o `Self` que o `classmethod` devolve como a classe chamada. O `x` é um `X` ou uma subclasse, e não a classe que escreve o método.

Nenhuma outra regra (RD-256).

## RD que cumpre

- **A correção:** RD-300 (as três primeiras), RD-304 (o embrulho), RD-305 (o campo anotado), RD-306 (a classe aninhada), RD-307 (as quatro lacunas), RD-314 (o `def m` sob condição), RD-315 (a corrotina), RD-317 (o campo e a classe do receptor), RD-318 (o `del m`), RD-319 (a classe misturada), RD-321 (o `InitVar` e a filha `@dataclass`) e, na P1b, RD-322 (o `__init__` herdado, o slot, a troca na subclasse e as duas lacunas).
- **A regra:** RD-285 (o passo), RD-310 (`X` ou subclasse), RD-311 (até onde vai), RD-312 (o decorador e a metaclasse), RD-320 (só os escritos no projeto), RD-324 (os quatro casos que esta spec não descrevia) e RD-325 (dois deles são limite a corrigir).
- **Só limite escrito:** RD-313 (o `cls(…)`) e RD-316 (o decorador desconhecido).
- **O nome e a ordem:** RD-303, RD-308 e RD-309.

## Dependências

Depende do 5h. Depois vêm, nesta ordem:

1. a medição do Python inteiro (RD-308);
2. o segundo projeto Rust, o ripgrep (RD-210, RD-303);
3. o 6, que depende dos três.

## O que muda

### 1. A correção (P1 e P1b, um commit próprio cada)

**Onde entra.** Uma conferência na saída do `resolve` (`crates/librarian-ingest/src/resolve.rs:3022`), para toda linha cheia de Python por tipo ou pelo receptor. Ela pergunta: "o nome ainda é esse método, no corpo da classe e no objeto?". A busca do passo 2.4b não muda. O despacho muda nos itens 1.5 e 1.8.

Os fatos novos são lidos na carga, em `crates/librarian-ingest/src/extractors/python_types.rs`. Nada vai para o grafo.

#### 1.1 A troca no corpo da classe e o embrulho (RD-300, RD-304)

- `def m` e depois `m = print`: lacuna quando a troca é certa, tracejada quando é possível (RD-299).
- **O embrulho mantém a linha cheia só por uma lista fechada:**
  - no corpo da classe: `property`, `staticmethod` e `classmethod` do Python; `cache`, `lru_cache` e `cached_property` do `functools`;
  - no `self.m = …`: só `cache` e `lru_cache`.
- Qualquer outra função (`m = troca(m)`) dá tracejada.
- **O embrulhado é o próprio método.** `m = property(outra, m)` e `m = lru_cache(outra)(m)` não contam. `m = lru_cache(maxsize=None)(m)` conta.
- **O nome vale pela origem.** Se o arquivo o redefine, se ele vem do projeto ou se um `import *` depois pode trocá-lo, tracejada.
- **As duas trocas em que o método ainda pode rodar** (RD-322, condição 1) dão tracejada, e não lacuna:
  - o `for m in …` no corpo da classe, que pode não rodar;
  - `_orig = m` e depois `m = f(_orig)`, também por mais de um nome no caminho.

#### 1.2 A troca no objeto e o campo anotado (RD-300, RD-305, RD-317, RD-321, RD-322)

- `self.m = …` na classe do alvo ou acima dela: tracejada, quando se chega pelo objeto. `cls.m = …`: tracejada em qualquer forma.
- **O campo anotado** (`m: T`) com o nome de um método da base dá tracejada quando a classe que o anota, **ou a classe do receptor**, tem decorador, metaclasse ou uma base de fora do projeto.
- `Generic`, `Protocol` e `ABC`, pela origem, não contam como base de fora.
- **O `@dataclass` do Python é lido à parte,** pela origem: vale o que ele faz, e não a regra do decorador desconhecido. Isso vale também quando a classe do receptor é a dataclass (RD-317, "como na RD-305"). Outro decorador, uma metaclasse ou uma base de fora, junto dele, contam como na RD-305 (RD-321, a ressalva).
- **A filha `@dataclass`** (RD-321): se a classe do receptor é uma `@dataclass` do Python que cria o próprio `__init__`, o campo anotado que vem de uma `@dataclass` acima dela dá tracejada, também quando a de cima é `@dataclass(init=False)`.
- **O `__init__` herdado** (RD-322): vale o `__init__` que roda para a classe do receptor. Se ele vem de uma `@dataclass` acima dela, o campo que essa `@dataclass` herda dá tracejada. Outro decorador numa classe entre a que anota e a do receptor conta como na RD-305.
- **O slot com o nome do método** (RD-322) dá tracejada por qualquer receptor, também quando o `m` da base é uma `property`: o campo de uma `@dataclass(slots=True)`, dela ou de uma `@dataclass` acima, e o nome no `__slots__` escrito à mão.
- **A classe que só anota o `m`, com uma subclasse que o troca** (RD-322): tracejada, pelo despacho (item 1.8). Conta também a subclasse que grava o campo, como uma `@dataclass` abaixo de uma `@dataclass(init=False)`.
- **O que continua linha cheia com o `self.m = …`:**
  - a chamada por `K.m()`, `cls.m()` e `super().m()`, que não passa pelo objeto. A conferência não mexe nela: a que hoje já sai tracejada fica tracejada;
  - o `m` que é `property`: a atribuição não o troca. Não vale com um slot de mesmo nome (RD-322);
  - o `self.m: T` só anotado, sem valor.
- **O que continua linha cheia no campo anotado:**
  - `m: ClassVar[T]`, também numa classe com base de fora, metaclasse ou decorador;
  - `m: InitVar[T]`, numa `@dataclass` do Python, pela origem;
  - a própria `@dataclass(init=False)` que anota o campo, e a filha comum dela;
  - a `@dataclass` cuja mãe comum só anota o campo.
- **A ressalva (RD-321):** os três últimos só continuam cheios sem base de fora, metaclasse ou outro decorador, na classe que anota o campo e na do receptor. Com um deles, tracejada. `Generic`, `Protocol` e `ABC`, pela origem, não contam.
- O núcleo não cita nenhuma biblioteca.
- **A classe do receptor (RD-317) e a RD-321 foram medidas na P1,** cada uma ligada sozinha: nenhuma resposta muda nos três projetos nem no Polar inteiro.

#### 1.3 A classe aninhada (RD-306)

O corpo da classe é achado pelo começo **e** pelo fim, em `resolve.rs:1265` e `:2145`. A `:2145` é por prevenção: nenhum erro foi reproduzido ali, e o relatório do passo diz isso.

#### 1.4 As lacunas em que o método da base pode rodar (RD-307)

Tracejada, com o `Base.m`, em três casos:

- a filha com `m = cache(Base.m)`;
- a dataclass com `m: T = field(init=False)`, sem padrão;
- a dataclass com `default_factory`, por `K.m()`, `cls.m()` e `super().m()`.

O quarto caso, o `del m`, é o item 1.5.

#### 1.5 O `del m` (RD-318)

| Caso | Resposta |
|---|---|
| `def m` e `del m`, sem condição, com `m` numa base do projeto | **linha cheia para o `Base.m`** |
| O `del` sob `if` ou `try`, com `m` na base | tracejada, com os dois: o `m` da classe e o `Base.m` |
| O `del` sem condição, sem `m` na base | lacuna |
| Uma base de fora entre a classe e a `Base`, ou a `Base` também apaga o `m` sem condição | tracejada, só com o próximo `m` que pode rodar |

- **O `Base.m` passa pela mesma conferência** das outras cheias (item 1.1 e 1.2).
- **A linha cheia exige** que o `Base.m` seja o próximo `m` também em cada subclasse do receptor. A `continues_to` (`resolve.rs:2529`) já responde a isso.
- **O motivo da última linha é `SAME_NAME_CANDIDATES`,** e não `SINGLE_SAME_NAME_CANDIDATE`, cuja frase ("Only one declaration matches the written name…") seria falsa (RD-227). O `answer` usa a lista que a regra dá (`crates/librarian-ingest/src/graph/v2.rs:524`), e não todas as candidatas do nome.
- **Se pedir mais do que um ajuste pequeno,** a sessão para e vale a opção (a) da RD-318, a tracejada. No protótipo, foram cerca de 6 linhas, mais as da lista, abaixo.

**A lista da tracejada é a dos métodos que podem rodar** (RD-283, RD-299), aqui e no item 1.6:

- começa no `m` da classe. Um `del m` sem condição o tira da lista; um `del m` sob condição o deixa;
- se há um `del m`, ou se a única `def m` está sob condição, segue para o próximo `m` na ordem de herança, e faz ali a mesma pergunta;
- **as outras classes com um `m` de mesmo nome não entram,** e o limite de candidatas não vale: com 40 classes alheias, a resposta é a mesma;
- **quando uma subclasse sobrescreve o `m`,** a resposta é a do despacho, `DISPATCH_BODIES`. A lista dele passa pela mesma pergunta: sai o apagado e entra o `Base.m`.

O custo no protótipo: cerca de 35 linhas em `resolve.rs`, numa função que os itens 1.5 e 1.6 usam. A busca do passo 2.4b não muda.

#### 1.6 O `def m` sob condição (RD-314)

Se a única `def m` da classe está sob `if` ou `try`, e há outro `m` depois dela na ordem de herança, tracejada com os dois, pela lista do item 1.5. Sem `m` na base, continua cheia. A origem está em `resolve.rs:2260-2262`, `:2294-2298` e `:2324-2328`.

#### 1.7 A corrotina sem `await` (RD-315)

A chamada a um `async def` sem `await` não dá o tipo escrito no retorno: o que se tem é uma corrotina, e `close`, `send` e `throw` são dela. A origem é o `returned_type` (`resolve.rs:1549`), que não olha se a função é `async`.

#### 1.8 A classe misturada (RD-319)

`class Y(Fora, Mixin, X)`, com `m` no `Mixin` e no `X`: num `Y`, roda o `Mixin.m`. O `dispatch` (`resolve.rs:2471`) muda em três pontos:

- **depois de uma base de fora ou sem nome conhecido, a busca continua** (hoje, o `break` da `:2488`). O `m` de um `Mixin` do projeto entra na lista;
- **uma base sem nome conhecido antes** tira a linha cheia;
- **o `self.m = …` gravado por uma subclasse** tira a linha cheia, também quando só uma classe declara o `m` como método (hoje, a saída da `:2477`).

**Na P1b (RD-322),** a conferência pergunta também ao despacho quando a classe do receptor só anota o `m`: a busca do 2.4b não decide ali, e o despacho não era perguntado.

A classe de fora em si continua sem contar, como na DEC-44. **Três textos ficam desatualizados, e o usuário valida a troca na P1:**

| Onde | Hoje | Proposta |
|---|---|---|
| `resolve.rs:2469-2470`, comentário | "A base from outside, before the class in a subclass, does not count." | "A base from outside, before the class in a subclass, does not count by itself; the search goes on past it (step 5i, RD-319)." |
| `tests/despacho_2_4c.rs:130`, comentário | "A base from outside before the class, in a subclass, does not count (a limit)." | "A base from outside before the class, in a subclass, does not count by itself (a limit); a mixin of the project after it does (step 5i)." |
| `DECISOES.md:54`, a DEC-44 | "uma base de fora antes de `T` numa subclasse não conta, e o link continua único" | uma nota no fim da linha: "desde o passo 5i (RD-319), a busca continua depois da base de fora: um `Mixin` do projeto com o método entra na lista, e o link deixa de ser único" |

Nenhuma asserção antiga muda: com o protótipo, os 395 testes do `librarian-ingest` passam.

### 2. A regra (P2, commit próprio)

**Em uma frase:** em `X.m(…)`, com `X` o nome de uma classe do projeto e `m` um `@classmethod` ligado por linha cheia que devolve `Self`, o objeto é um `X` ou uma subclasse de `X`.

Hoje, o `returned_type` responde com a classe que escreve o método (`resolve.rs:1558`).

**As condições:**

- **Só `X.m(…)`,** com `X` o nome da classe ou um apelido dela, e só `classmethod` (RD-311).
- **O `Self`** é o do `typing` ou do `typing_extensions`, pela origem, escrito `Self`, `typing.Self`, `"Self"` ou `Self | None`. Também `Optional[Self]`, `Union[Self, None]` e `Annotated[Self, …]` (RD-324). O `Self` importado de dois lugares, com `try` e `except`, não conta: vale a resposta de antes da regra (RD-324).
- **O `classmethod`** é o do Python, pela origem, e o único decorador do método que roda. As assinaturas `@overload` já saíram no 5h.
- **O método não é `async def`.**
- **Nem `X` nem uma base dela do projeto tem decorador ou metaclasse escritos no projeto** (RD-312, RD-320). Uma base de fora, como o `BaseModel` do Pydantic, não tira a regra. O `ABC` do Python, pela origem, não conta como metaclasse; `metaclass=ABCMeta` escrito no projeto conta (RD-324).
- **Toda base tem nome conhecido.** Com uma que o Librarian não sabe nomear (`class X(Base, faz())`), vale a resposta de antes da regra (RD-324).

**Se faltar uma condição, vale a resposta de hoje.**

**A resposta** (RD-310): se uma subclasse sobrescreve o método chamado, tracejada com os corpos que podem rodar. O corpo do `classmethod` não é lido, e o tipo exato não é usado.

**A RD-312 foi medida com a regra na P2:** as 263 e as 3.090 cheias novas continuam, e nenhuma caiu ([parada-2.md](../reports/passo-05i/parada-2.md), seção 5.1). Antes, uma estimativa pela árvore do Python não tinha achado nenhuma classe assim entre as que dão as cheias novas (6 no recorte, 105 no inteiro).

**A metaclasse que vem de uma biblioteca não conta** (RD-320). A construção `X()` já é tratada assim (`resolve.rs:2159-2167`, `python_types.rs:315`). O caso real é `form.amount_in_smallest_unit()` (`polar/backoffice/customers/endpoints.py:689`, com o método na `:121`): o `form` vem do `model_validate_form` (`polar/backoffice/forms.py:653`), e a classe herda do `BaseModel` do Pydantic. A linha cheia fica, e está certa.

### 3. As marcas de artefato

- **A previsão:** a PL-174 deixa de ser artefato; as outras 20 continuam. São 20 marcas, contra 21.
- As PL-111, 187 e 197 continuam artefato e mudam só o campo do inteiro.
- O usuário valida antes de gravar, como na RD-259.

### 4. Os testes

**"Falha com a regra desligada"** quer dizer: o teste falha se a mudança do passo for tirada (RD-224). Os de guarda conferem que a regra não se aplica.

**Os da correção:**

| Caso | RD | O que o teste confere | Falha com a regra desligada? |
|---|---|---|---|
| `def m` e `m = print`, sem e com `if` | 300 | lacuna; tracejada | sim |
| O mesmo, sem `if`, por `K.m()` | 300 | lacuna (hoje, tracejada) | sim |
| `def m` e `try: m = print` | 300 | tracejada | sim |
| `m = None` e depois `def m` | 300 | continua cheia | não (guarda) |
| `m = None` e depois `if …: def m` | 300 | tracejada | sim |
| `@property` com `@m.setter` | 300 | a resposta de hoje: tracejada com as duas `def` | não (guarda) |
| `m = property(m)`, `staticmethod(m)`, `classmethod(m)`, `cache(m)`, `lru_cache(maxsize=None)(m)`, `cached_property(m)` | 304 | continua cheia | não (guarda) |
| `m = troca(m)` | 304 | tracejada | sim |
| `m = property(outra, m)`, `m = lru_cache(outra)(m)` | 304, condição 1 | não sai cheia para o `m` | sim |
| Um `cache` redefinido no arquivo, um que vem do projeto, e um `import *` depois | 304, condição 2 | tracejada nos três | sim |
| `self.m = valor`, na classe do alvo e acima dela | 300 | tracejada | sim |
| `self.m = cache(self.m)` | 300, 304 | continua cheia | não (guarda) |
| `self.m = property(self.m)` | 304 | tracejada | sim |
| `self.m = valor`, por `K.m()`, `cls.m()` e `super().m()` | 300 | continua cheia | não (guarda) |
| `self.m = valor`, com `m` sendo `property` | 300 | continua cheia | não (guarda) |
| `self.m: T`, só anotado | 300 | continua cheia | não (guarda) |
| `self.m = valor`, com `m` sendo `cached_property`, `staticmethod` ou `classmethod` | 300 | tracejada, um teste por caso | sim |
| `self.m = valor`, com `m` sob outro descritor (`declared_attr`, `hybrid_property` ou um do projeto) | 300 | tracejada | sim |
| `cls.m = …`, na classe do alvo e acima dela | 300 | tracejada, também por `K.m()`, `cls.m()` e `super().m()` | sim |
| O campo anotado numa dataclass, numa classe com base de fora e numa com metaclasse | 305 | tracejada | sim |
| As três formas do decorador: `@dataclass`, `@dataclass(…)` e `@dataclasses.dataclass` | 300, 305 | tracejada | sim |
| Um `dataclass` do projeto, usado como decorador | 305 | tracejada: é um decorador qualquer | sim |
| O campo com valor (`m: T = valor`) ou com `default_factory`, por `x.m()` | 300 | a resposta de hoje: lacuna | não (guarda) |
| A filha comum de uma dataclass com o campo | 300 | tracejada | sim |
| `def m` na filha, com o campo na dataclass acima | 300 | tracejada | sim |
| `m: ClassVar[T]`, numa dataclass, numa classe com base de fora, numa com metaclasse e numa com decorador | 305 | continua cheia | não (guarda) |
| `m: InitVar[T]`, numa dataclass | 305, 321 | continua cheia | não (guarda) |
| `m: InitVar[T]`, com outro decorador (o `@define` do attrs), com metaclasse e com base de fora | 321 | tracejada, um teste por caso | sim |
| `@dataclass(init=False)`, sozinha | 305, 317, 321 | continua cheia | não (guarda) |
| A filha comum de uma `@dataclass(init=False)` com o campo | 321 | continua cheia | não (guarda) |
| `@dataclass(init=False)` com base de fora, com metaclasse e com outro decorador, na classe que anota o campo e na do receptor | 321, a ressalva | tracejada, um teste por caso | sim |
| A filha `@dataclass` de uma `@dataclass(init=False)` com o campo | 321 | tracejada | sim |
| A dataclass cuja mãe comum só anota o campo | 305, 317, 321 | continua cheia | não (guarda) |
| O mesmo, com `Generic`, `Protocol` ou `ABC` como única base a mais | 305, condição 1 | continua cheia | não (guarda) |
| O campo anotado numa classe comum, e só a filha herda de uma classe de fora | 317 | tracejada | sim |
| A classe aninhada que é a última coisa da de fora: a cheia falsa | 306 | some | sim |
| O sentido inverso: a cheia certa que virava lacuna | 306 | volta | sim |
| `m = cache(Base.m)`; `field(init=False)`; `default_factory` por `K.m()`, `cls.m()` e `super().m()` | 307, casos 1, 2 e 4 | tracejada com o `Base.m`, um teste por caso | sim |
| `def m` e `del m`, com `m` na base | 318 | cheia para o `Base.m` | sim |
| O `del m` sob `if`, no `try` e no `except`, com `m` na base | 318, 283, 299 | tracejada; a lista é o `K.m` e o `Base.m`, conferidos um a um | sim |
| O mesmo, com 1 e com 40 classes alheias que também têm `m` | 318 | a mesma lista: a classe alheia não entra, e não sai `ABOVE_CANDIDATE_LIMIT` | sim |
| O `del m` sob `if`, e a `Base` também o apaga sob `if`, com uma mãe que o tem | 318 | tracejada com os três | sim |
| O `del m` sem condição, e a `Base` o apaga sob `if`, com uma mãe que o tem | 318 | tracejada com o da `Base` e o da mãe | sim |
| O `del m`, sem e com `if`, e uma subclasse que sobrescreve o `m` | 318 | `DISPATCH_BODIES`: sem `if`, o `Base.m` e o da subclasse; com `if`, os três | sim |
| O `del m` sem condição, sem `m` na base | 307, condição 1; 318 | lacuna | sim |
| O `del m`, com o `m` da `Base` trocado por `print` | 318 | não sai cheia para o `Base.m` | sim |
| O `del m`, com uma base de fora antes da `Base` | 318 | tracejada, só o `Base.m`, `SAME_NAME_CANDIDATES` | sim |
| O `del m`, com uma subclasse misturada que traz outro `m` | 318, 319 | não sai cheia para o `Base.m` | sim |
| `def m` sob `if`, e sob `try`, com `m` na base; também com 1 e com 40 classes alheias, e com uma subclasse que sobrescreve o `m` | 314 | tracejada com os dois, e com o da subclasse no último caso | sim |
| `def m` sob `if`, sem `m` na base | 314 | continua cheia | não (guarda) |
| A `@dataclass` entre a `@dataclass(init=False)` e a classe do receptor; o mesmo com outro decorador no meio | 322, 1 | tracejada | sim |
| O mesmo, com um `__init__` escrito à mão que não chama o `super()` | 322, o custo | tracejada: a cheia certa se perde | sim |
| A `@dataclass` irmã, que não herda da classe que anota | 322 | continua cheia | não (guarda) |
| O slot do `@dataclass(slots=True)` e do `__slots__` à mão; a classe de slots no meio; o `m` da base sendo `property` | 322, 2 | tracejada, um teste por forma, também por `cls.m()` e `super().m()` | sim |
| `slots=True` sem campo com o nome do método, com `ClassVar`, com `InitVar` e com a mãe comum que só anota | 322 | continua cheia | não (guarda) |
| A classe que só anota, e a subclasse que troca o `m`: por valor, por `self.m`, pelo campo e pelo slot | 322, 3 | tracejada, `DISPATCH_BODIES` | sim |
| O mesmo, com a subclasse que não troca o `m` | 322 | continua cheia | não (guarda) |
| `for m in …` no corpo, com o `m` na classe e na base | 322, condição 1 | tracejada | sim |
| `_orig = m` e `m = f(_orig)`, também com `m = print` ou outro nome no meio | 322, condição 1 | tracejada | sim |
| `for m in …` e depois `def m`; `_orig = m` sem outra troca | 322 | continua cheia | não (guarda) |
| `x = cria(); x.close()`, com `async def cria() -> X` | 315 | não sai cheia para `X.close` | sim |
| `cria().close()`, a mesma, direta | 315 | não sai cheia para `X.close` | sim |
| `class Y(Fora, Mixin, X)` | 319 | tracejada com os dois | sim |
| `class Y(Mixin2, X)`, com `class Mixin2(Fora, Mixin)` | 319 | tracejada com os dois | sim |
| `class Y(G[int], Mixin, X)`, com `class G(Generic[T])` | 319 | tracejada com os dois | sim |
| `class Y(faz(), Mixin, X)` | 319 | tracejada com os dois | sim |
| `class Y(faz(), X)` | 319 | tracejada | sim |
| O `Mixin` que só grava `self.m = …` | 319 | tracejada | sim |
| `class Y(Mixin, X)`; `class Y(X, Mixin)` | 319 | tracejada com os dois; cheia para `X.m` | não (guarda) |
| As quatro variantes que sobram | 319, condição 1 | a resposta de hoje, com o nome `limit_…` | não (limite) |

Cada variante da RD-319 é testada com o parâmetro `x: X`. A P2 a testa de novo com `x = X.cria()`, com o `cria` numa classe-mãe.

**Os da regra:**

| Caso | RD | O que o teste confere | Falha com a regra desligada? |
|---|---|---|---|
| `x = X.cria(); x.m()`, com `m` em `X` e na base | 285 | cheia para `X.m` | sim |
| A chamada direta, `self.x = …` e o apelido `R = X` | 311 | cheia | sim |
| `typing.Self`, `"Self"`, `Self \| None` | 311 | cheia | sim |
| `@overload` com a `def` de corpo | 311 | cheia | sim |
| Uma subclasse que sobrescreve `m` | 310 | tracejada, só `X` e a subclasse | sim |
| O corpo que só faz `return cls(…)`, com uma subclasse que sobrescreve `m` | 310 | tracejada: o tipo exato não é usado | sim |
| Duas classes homônimas, importadas com apelidos | 155 | cada chamada na sua | sim |
| `X` herda de `ABC` | 312, condição 1 | cheia | sim |
| Um decorador, ou uma metaclasse, em `X` e numa base dela | 312 | a resposta de hoje | não (guarda) |
| `X` herda de uma classe de biblioteca, sem decorador nem metaclasse escritos | 320 | cheia | sim |
| A filha sobrescreve o `cria` e devolve outro tipo | 285 | cheia para o outro tipo | não (guarda) |
| O `cria` trocado no caminho | 300 | tracejada | não (guarda) |
| `cls.m()`, `super().m()`, `self.m()`, `objeto.m()`, e o método comum com `Self` | 311 | a resposta de hoje | não (guarda) |
| Um `Self` ou um `classmethod` do projeto; outro decorador; `staticmethod` | 311 | a resposta de hoje | não (guarda) |
| `list[Self]`, `Iterator[Self]`, `async def` | 311, 315 | a resposta de hoje | não (guarda) |
| A variável ligada a duas classes | 285 | tracejada | não (guarda) |
| Uma base sem nome conhecido (`class X(Base, faz())`) | 324 | a resposta de antes da regra | não (guarda) |
| `metaclass=ABCMeta` escrito em `X` e numa base dela | 324 | a resposta de antes da regra | não (guarda) |
| `Optional[Self]`, `Union[Self, None]` e `Annotated[Self, …]` | 324 | cheia; o teste entrou na P3 | sim |
| O `Self` importado de dois lugares, com `try` e `except` | 324 | a resposta de antes da regra; o teste entrou na P3 | não (guarda) |

## O que não muda

- O grafo, o perfil v12, a edição e as edições guardadas.
- O catálogo e o contrato v0. Nenhum motivo novo.
- A busca do passo 2.4b.
- O Healthchecks e o ray tracer: todas as respostas iguais.
- A verdade e as `occKey` das fixtures (RD-57). Só as marcas de artefato mudam, com a aprovação do usuário.
- O portão (`tools/precisao/`), fora a previsão, a linha de base e, se o usuário aprovar, a frase do relatório que cita o passo das marcas (`tools/precisao/portao.js:499`; desde a P3, cita o 5i, como na RD-302).
- A `.studio` original: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `polar-d2` `77d5301b…`, `facts.jsonl` `57a5546d…`.
- O congelado (RD-27).

## Os limites que ficam (escritos aqui)

**Linhas cheias que podem ser falsas.** Nenhuma tem caso real nas contagens da documentação.

- **As quatro variantes da classe misturada** (RD-319, condição 1):
  - a classe de fora que tem o próprio `m`;
  - a classe escrita dentro de uma função;
  - a classe escrita nos dois ramos de um `if`;
  - a classe feita por `type(…)`.

  **Nelas, a regra deste passo piora uma resposta:** quando o `classmethod` está numa classe-mãe, uma chamada que hoje sai tracejada passa a cheia, e a cheia pode ser falsa.
- **O decorador desconhecido** (RD-316): `@troca def m` continua cheia, e `m = troca(m)` sai tracejada (RD-304), embora sejam iguais no Python. São 222 cheias a métodos assim no Polar inteiro, 22 no recorte e 0 no Healthchecks. Nos cinco decoradores que aparecem, o código chama o método. A decisão volta com a medição da RD-308.
- **A anotação que mente:** um `classmethod` que escreve `-> Self` e devolve um objeto de outra classe. A regra confia no tipo escrito, como já faz com todo parâmetro.
- **A classe que uma biblioteca troca** (RD-320, condição 1): se uma biblioteca trocar a classe por outra sem nada escrito no projeto, a linha cheia pode ser falsa. A medição da RD-308 conta quantas linhas cheias dependem disso.
- **A `property` ou a `cached_property`** chamada pela classe (`K.m()`, `cls.m()`) ou, na `cached_property`, por `super()`. Chamar uma `property` pela classe é erro no Python.
- **A troca que a regra não vê** (P1, seção 8 do relatório): `setattr`, `K.m = …` escrito fora da classe, e `self.__class__.m = …`.

  **Aqui a regra deste passo também piora uma resposta:** com `X.make = Outra.make` escrito fora da classe, o `x.m()` de `x = X.make()` passa de tracejada a cheia, e a cheia pode ser falsa. Achado do Claude na revisão da P2, com um teste em cópia. São 0 casos no Polar para o `from_session` e o `model_validate_form`, por busca de texto no `d15f7e7`.
- **O `__init__` escrito à mão que chama, pelo nome, o `__init__` de outra `@dataclass`** (`M2.__init__(self, v)`), com uma `@dataclass` irmã antes dela na ordem (P1b).
- **O `__slots__` sem o nome escrito** (`__slots__ = nomes()`): a regra só lê os textos escritos na atribuição (P1b).
- **A troca por `patch`** nos testes (RD-254): 9 das cheias novas do inteiro. A linha aponta o código como está escrito.

**Respostas mais fracas do que poderiam ser:**

- **`cls.m()`, `super().m()`, `self.m()`, `objeto.m()` e o método comum com `Self`** ficam como hoje (RD-311). São 0 cheias a menos nos projetos; se um projeto novo mostrar ganho, a regra se alarga com medição.
- **O tipo exato** (RD-310): 1 chamada fica tracejada, `polar/transaction/export.py:176`.
- **O `cls(…)` de um `@classmethod`** (RD-313): a PL-117 continua `sem_candidato`; 51 chamadas no inteiro e 20 no recorte. É candidato a um passo próprio, sem data.
- **O `await`** (RD-274): `x = await X.cria()` continua sem tipo.
- **O embrulho honesto fora da lista** (RD-304) vira tracejada. São 0 no corpo de uma classe nos projetos.
- **A classe que só anota o nome** (RD-305), com decorador do projeto ou base de fora, perde a cheia certa. São 0.
- **O `def m` sob um `if` que sempre roda** (RD-314) perde a cheia certa. São 0.
- **A `@dataclass` com um `classmethod` que devolve `Self`** fica como hoje (RD-312).
- **A base sem nome conhecido** (`class X(Base, faz())`) fica com a resposta de antes da regra (RD-324). É dúvida de verdade: a metaclasse pode vir de `faz()` (RD-325). São 0 respostas nos projetos.
- **O `metaclass=ABCMeta` escrito no projeto e o `Self` importado de dois lugares** também ficam com a resposta de antes da regra (RD-324), mas são **limite a corrigir** (RD-325): o código decide, e um compilador afirmaria a linha cheia. Hoje a resposta sai tracejada e mostra também o método da classe-mãe, que não roda. Não é linha cheia falsa. São 0 casos no Polar, por busca de texto no `d15f7e7`; um caso real pede um passo próprio, com teste e medição.
- **O `del m` em duas classes seguidas, ou com uma base de fora no caminho** (RD-318), sai tracejado, embora às vezes haja um só método possível. São 0.
- **A troca possível com homônimos** (`m = print` sob `if`, `m = troca(m)`, `self.m = …`, `cls.m = …`, o campo anotado): a tracejada traz todas as declarações do nome, também as de classes alheias, e acima do limite de candidatas sai a lacuna `ABOVE_CANDIDATE_LIMIT`. O mesmo vale para o `del m` sob `if` sem outro `m` que possa rodar depois dele. Nada disso dá linha cheia falsa.
- **O `K.m()`** continua com a lista tracejada de antes, também com o `m` apagado ou trocado. Isso acontece com homônimos e também sem eles, com só a `Base` e a `K`: a lista ainda traz o `K.m`, que não roda.
- **O `cls.m()`** cai para tracejada quando uma subclasse grava `self.m = …`, embora pela classe a troca não conte.
- **O `self.m = …` de uma classe ou função escrita dentro de um método** conta para a classe de fora, e derruba uma cheia certa quando o `self` é outro.
- **A `@dataclass` com um `__init__` escrito à mão** é tratada como se criasse o dela. O mesmo vale para o `__init__` à mão que não chama o `super()`, abaixo de uma `@dataclass` (RD-322, o custo aceito).
- **O `del self.m`** não desfaz a troca do `self.m = …`: a cheia certa continua perdida.
- **`_orig, x = m, 1`** e depois `m = f(_orig)`: o nome guardado por uma tupla não é seguido, e sai lacuna. O mesmo com `:=` (`n = [m := f(m)]`): a troca é vista, mas não o que o valor lê.
- **A troca nos dois ramos do `if`** sai tracejada (RD-299).
- **O `__init__` trocado no corpo** não é conferido no campo que diz qual `__init__` roda.

**Uma frase que pode exagerar:** com uma base sem nome conhecido, sai `DISPATCH_BODIES` ("Several bodies of the project may run…") com um corpo só na lista, e o outro pode não ser do projeto. O despacho já responde assim hoje em outro caso. São 0 casos; a frase se revê com a próxima versão do contrato, junto da do `NO_CANDIDATE_IN_PROJECT` (RD-289).

**O que as contagens não pegam:** `setattr`, `K.m = …` escrito fora da classe, metaclasses, bases que o Librarian não lê, classes de fora do repositório que herdam das do projeto, e classes criadas por outras funções que não `type(…)`.

**As contagens refeitas a cada projeto novo do portão:**

- as cheias certas perdidas pelo campo anotado (RD-305);
- o que o tipo exato ganharia (RD-310);
- os casos reais da classe misturada (RD-319); um caso reabre a opção (c) ou a (d) dela;
- os casos em que a troca possível lista classes alheias ou vira `ABOVE_CANDIDATE_LIMIT`: hoje, 0;
- o `metaclass=ABCMeta` escrito no projeto e o `Self` importado de dois lugares (RD-325), também na medição da RD-308: hoje, 0 no Polar; um caso real pede um passo próprio.

## Tabela: RD → onde entrou

| RD | Condição | Onde entrou |
|---|---|---|
| 303 | o segundo projeto Rust é o ripgrep; o limite do que ele cobre | `PLANO.md`; `00-estado.md`. Aqui, só em "Dependências" |
| 304 | a lista fechada | regra 1.1; testes; limite |
| 304, 1 | o embrulhado é o próprio método | regra 1.1; teste próprio |
| 304, 2 | pela origem, com o `import *` | regra 1.1; teste próprio |
| 305 | decorador, metaclasse ou base de fora | regra 1.2; testes; limite |
| 305, 1 | `Generic`, `Protocol` e `ABC` não contam | regra 1.2; teste de guarda |
| 305, 2 | contagem a cada projeto novo | limites; `00-estado.md` |
| 306 | pelo começo e pelo fim, nos dois lugares | regra 1.3 |
| 306, condição | os dois sentidos | dois testes |
| 307 | os quatro casos | regras 1.4 e 1.5; um teste por caso |
| 307, 1 | sem `m` na base, lacuna | regra 1.5; teste |
| 307, 2 | ajuste pequeno; nenhuma resposta muda | cumprida no complemento da 1a; critério da P1 |
| 308 | a medição do Python inteiro | `PLANO.md`; `00-estado.md`. Aqui, em "Dependências" e nos limites da RD-316 |
| 309 | o nome 5i | esta spec; as pastas; `PLANO.md` |
| 310 | `X` ou subclasse | regra 2; testes; limite |
| 310, 1 | recontar o tipo exato | limites; `00-estado.md` |
| 310, 2 | testar e contar a classe misturada | cumprida (Parada 1b, seção 14); virou a RD-319 |
| 311 | só `X.m(…)`, só `classmethod` | regra 2; teste de guarda; limite |
| 312 | decorador ou metaclasse em `X` ou numa base | regra 2; teste de guarda; limite |
| 312, 1 | o `ABC` não conta | regra 2; teste próprio |
| 312, 2 | a P2 confirma as 263 e as 3.090 | P2; critério de pronto |
| 313 | o `cls(…)` fora | limite; `00-estado.md` |
| 314 | o `def m` sob condição | regra 1.6; três testes; limite |
| 315 | a corrotina | regra 1.7 |
| 315, condição | a variável e a chamada direta | dois testes |
| 316 | continua cheia, até a medição da RD-308 | limite; `00-estado.md`; `PLANO.md`, linha da medição |
| 317 | a classe do receptor | regra 1.2; teste |
| 317, condição | a P1 mede; se mudar, para | P1; critério da P1 |
| 318 | cheia para o `Base.m` | regra 1.5; teste |
| 318, condições | `del` sob condição; a mesma conferência; sem `m` na base | regra 1.5; um teste para cada |
| 318, com a 283 e a 299 | a lista traz os que podem rodar, e só eles | regra 1.5, "A lista da tracejada"; cinco linhas de teste |
| 318 | se passar de um ajuste pequeno, para | regra 1.5; P1 |
| 319 | a busca continua | regra 1.8; um teste por variante |
| 319, 1 | o limite escrito, e o que a regra piora | limites, o primeiro item; testes `limit_…` |
| 319, 2 | a contagem a cada projeto novo | limites; `00-estado.md` |
| 319, 3 | a medição da RD-308 lista as classes não lidas | `PLANO.md`, linha da medição; `00-estado.md` |
| 320 | a metaclasse de uma biblioteca não conta | regra 2; teste próprio |
| 320, 1 | o limite escrito | limites; `00-estado.md` |
| 320, 2 | a medição da RD-308 conta as que dependem dele | `PLANO.md`, linha da medição; `00-estado.md` |
| 321 | o `InitVar` e a filha `@dataclass` | regra 1.2; um teste por variante |
| 321, a ressalva | sem base de fora, metaclasse ou outro decorador | regra 1.2; um teste por caso |
| 321, 1 | uma guarda para cada caso que continua cheio | testes |
| 321, 2 | a P1 mede; se mudar, ou se passar de um ajuste pequeno, para | P1; critério da P1 |
| 322 | as três linhas falsas que sobraram | regras 1.2 e 1.8; um teste por forma; uma guarda por cheia vizinha |
| 322, 1 | as duas lacunas viram tracejada | regra 1.1; testes |
| 322, 2 | a P1b fecha a lista | limites; P1b |
| 322, 3 | se uma resposta mudar, para | P1b; critério da P1b |
| 324 | os quatro casos que a spec não descrevia | regra 2; testes; limites |
| 324, condição | os testes das três formas do `Self` e do `Self` de dois lugares, antes do portão | P3; testes |
| 325 | o `metaclass=ABCMeta` e o `Self` de dois lugares são limite a corrigir; a base sem nome, não | limites |
| 325, condição | contados a cada projeto Python novo e na medição da RD-308 | limites, "As contagens refeitas"; `00-estado.md`; `PLANO.md`, linha da medição |

## Paradas

**Em todas: no máximo 12 threads na compilação e no medidor, e uma coisa pesada por vez.** A CPU do usuário chega a 95 graus. Na prática:

- `CARGO_BUILD_JOBS=12` e `RUST_TEST_THREADS=12` antes de cada `cargo`, e também antes do portão, que compila;
- `FIOS=12`, ou menos, no medidor;
- o portão, os testes, o medidor e as baterias nunca ao mesmo tempo.

Os resultados não mudam com isso, só o tempo.

- **P1, a correção, num commit próprio.**
  - **Antes de rodar,** a previsão escrita e com hash: nenhuma resposta muda.
  - O código dos itens 1.1 a 1.8 e os testes.
  - **A medição do que o protótipo não mediu:** a RD-317 e a RD-321, cada uma ligada sozinha.
  - O relatório traz:
    - a comparação chamada a chamada nos três projetos e no Polar inteiro, com **nenhuma resposta diferente**;
    - o portão, sem previsão, contra a `fd3b4e17…`: APROVADO, sem nenhuma mudança de categoria;
    - o projeto fabricado contra o Python, com as falsas que sobram, uma a uma;
    - os três textos do item 1.8, para o usuário validar.
  - **Se uma resposta mudar, a sessão para. Pare no fim.** O commit vem depois do "validado"; o push, quando o usuário pedir.
- **P1b, as três que sobraram e as duas lacunas, num commit próprio** (RD-322), depois da P1 e antes da P2.
  - **Antes de compilar,** a previsão com hash: nenhuma resposta muda; os níveis sintéticos do portão, um a um, contra os da P1; as falsas que sobram no projeto fabricado.
  - **A medição:** os quatro conjuntos contra a P1; o projeto fabricado contra o Python; o portão contra a `fd3b4e17…`, sem previsão; o tempo, em três rodadas, pela mediana.
  - **Uma forma nova sem caso real vira limite escrito,** e não outra parada. **Pare no fim.**
- **P2, a regra, num commit próprio.**
  - **Antes de rodar,** a previsão em `tools/precisao/previsao-passo-05i-p2.json`, com as chamadas da seção "O que o portão mede"; o sha256 vai ao relatório.
  - O código do item 2 e os testes.
  - O relatório traz:
    - **as 263 e as 3.090 cheias novas, com a RD-312 ligada.** Se alguma cair, a sessão para e mostra;
    - as cheias novas contra o mypy (263 e 3.081) e as 9 sem ele, já conferidas pelo usuário no fonte (RD-155). Uma décima, ou uma que o mypy negue, vai ao fonte;
    - as cheias novas contra os casos da correção;
    - a segunda ordem (RD-190), com 0 na documentação;
    - a tabela de transição da amostra, no recorte e no inteiro, e as marcas.
  - **Pare** para o usuário validar.
- **P3, o fechamento.**
  - **Antes do portão,** os testes da RD-324: `Optional[Self]`, `Union[Self, None]` e `Annotated[Self, …]`, e o `Self` importado de dois lugares.
  - A previsão da P3, com hash; a marca da PL-174 e os campos do inteiro das PL-111, 187 e 197, com a aprovação do usuário; o portão contra a `fd3b4e17…`. **Pare antes do `--gravar-base`.**
  - Com a aprovação: a linha de base gravada, e o portão sem previsão contra ela, APROVADO.
  - Depois: as 10 baterias de tela; o `CLAUDE.md` e o `00-estado.md`; os READMEs, perguntando antes; o commit depois do "validado"; o push quando o usuário pedir; o CI verde em Ubuntu e Windows (RD-120).

**Uma linha cheia falsa real é parada obrigatória** em qualquer parada (RD-232).

## Critério de pronto

- **P1 e P1b:** nenhuma resposta diferente nos três projetos e no Polar inteiro.
- **P2:** 263 cheias novas no recorte e 3.090 no Polar inteiro, com 0 perdidas, 0 de alvo trocado e 0 falsas. O Healthchecks e o ray tracer sem nenhuma resposta diferente.
- `link_falso` em 0 nos três projetos; o portão só com as mudanças previstas.
- Cada linha da tabela "RD → onde entrou" conferida no relatório do passo.
- `cargo test --workspace --locked` e o build de release sem nenhum aviso (RD-290).
- Os quatro hashes da `.studio` original iguais; o grafo, a edição, o catálogo e o contrato sem mudança.
- A linha de base gravada com a aprovação do usuário, e o portão APROVADO contra ela.
- As 10 baterias e o CI sem falha.

## O que o portão de precisão mede

Contra a linha de base `fd3b4e17…`, com as 21 marcas [previsão da documentação; Parada 1b, seção 8]:

| Chamada | Recorte | Inteiro |
|---|---|---|
| PL-153, 160, 162, 163, 166 e 169 | `ambigua` → `correta` | igual |
| PL-174 | `ambigua` → `correta` | `lacuna_acima_do_limite_projeto` → `correta`; deixa de ser artefato |
| PL-111 | não muda (`sem_candidato`) | `ambigua` → `correta`; continua artefato |
| PL-187 | não muda (`candidatos_falsos`) | `lacuna_acima_do_limite_projeto` → `correta`; continua artefato |
| PL-197 | não muda (`candidatos_falsos`) | `ambigua` → `correta`; continua artefato |

| Polar | Hoje | Com a regra |
|---|---:|---:|
| Chamadas que contam | 180 | 181 |
| `correta` | 64 | 71 |
| `ambigua` | 13 | 7 |
| Cheias certas | 107 | 114 |
| Marcas de artefato | 21 | 20 |
| `link_falso` | 0 | 0 |

O Healthchecks e o ray tracer não mudam. O Polar não tem amostra do "quem usa".

## Riscos

- **A previsão é do protótipo,** não do código. A P1 e a P2 conferem chamada a chamada.
- **Nenhuma condição ficou sem medição:** a RD-317 e a RD-321 foram medidas na P1, com 0 mudanças; a RD-312, na P2, com as 263 e as 3.090 cheias novas, e nenhuma caiu.
- **A P1 junta onze correções num commit.** Se uma delas mudar uma resposta, a sessão tem de dizer qual: por isso o relatório mede cada uma ligada sozinha quando a comparação não sair vazia.
- **O despacho é usado por quase toda chamada com subclasse.** A RD-319 mexe nele. No protótipo, o tempo por medição não mudou de forma perceptível no Polar inteiro.
- **O Polar inteiro não passa pelo portão:** a medição dele é pelo medidor, fora do repositório.

## Conferências do usuário

- **P1:** a previsão e o hash; a comparação vazia; as falsas que sobram no projeto fabricado; os três textos do item 1.8.
- **P1b:** a previsão e o hash; a comparação vazia; as falsas que sobram; o tempo.
- **P2:** a previsão e o hash; as contagens; a tabela de transição; as marcas.
- **P3:** o diff da linha de base, antes de gravar; os quatro hashes.
- **Em todas:** a RD-232 (a linha cheia falsa para), a RD-155 (nenhum selo de revisão muda), a RD-243, item 4 (a raiz de cada run num clone com o `.git` do projeto) e os quatro hashes da `.studio` original.
