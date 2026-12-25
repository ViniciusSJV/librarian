# Documentação do passo do `from_session` (nome provisório: 5i), Parada 1a: a correção da RD-300

**Data:** 23/12/2026. **Estado:** respondida em 23/12/2026: as decisões 1 a 4 serão as RD-304 a RD-307 (seção 9). O complemento pedido na resposta está na seção 12 e não disparou parada; a 1b está em [parada-1b.md](parada-1b.md).

**Escopo:** só medição e desenho. Nada mudou em `crates/`, em `tools/`, nas fixtures, na linha de base nem na `.studio` original.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** foi escrito antes de medir. O material está em `C:\Users\beatl\librarian-gabaritos\documentacao-5i\`.

## 1. Resumo

- **As três linhas cheias falsas existem no código de hoje**, cada uma com exemplo mínimo (seção 3) [verificado].
- **Achei uma quarta**, no `replaced` da P2b: uma classe aninhada que termina no mesmo ponto que a classe de fora (seção 3.2). Tem 0 casos reais [verificado].
- **Há uma quinta**, o `def m` sob `if` ou `try` com outro `m` na base. A primeira versão a tratava como limite; a seção 12.3 a corrige. Tem 0 casos reais [verificado].
- **O desenho é uma conferência na saída da regra.** A busca do passo 2.4b não muda (seção 4).
- **A previsão se cumpriu:** nenhuma resposta muda, em nenhum campo, nas 16.287 + 2.545 + 18.203 + 139.062 chamadas, e nenhuma cheia se perde (seção 6) [verificado].
- **O contador funciona:** num projeto fabricado com 59 módulos, há 134 linhas cheias falsas hoje e 21 com a correção. Nenhuma cheia certa cai (seção 7) [verificado].
- **Um ponto muda o que se esperava do campo de dataclass:** ele dá tracejada, e não lacuna, porque a regra não sabe o que está no campo, e o padrão dele é o método da base (seção 5.4) [verificado].
- **Quatro decisões suas**, na seção 9, já respondidas.
- **O complemento (seção 12):** com as decisões aplicadas, de novo nenhuma resposta muda. As seções 5 a 7 são a primeira medição; onde diferem da 12, vale a 12.

## 2. O ponto de partida [verificado]

Tudo bateu:

| O quê | Valor |
|---|---|
| HEAD e árvore | `5cd8ce2`, limpa |
| Fontes | `3c6d4bb0…`, 251 arquivos |
| Linha de base | `fd3b4e17…` |
| `.studio` original | `cbf718d9…`, `44c30cc5…`, `77d5301b…` e, no `facts.jsonl`, `57a5546d…` |
| Grafos da `passo-05h\p2b\` | `a4311211…`, `04edabdd…`, `a442199d…`, `fb44318c…` |
| Última decisão | RD-302 |

**O medidor** é o `crates/` de hoje, mais o anexo de leitura da P2b e o protótipo. Os interruptores são `r300` (esta correção), `r300w` (a forma larga da decisão 2) e `fs` (o `from_session`). O `fs` ainda é o protótipo antigo, só transportado: compila, mas não foi medido. A 1b o refaz.

**Com tudo desligado, as respostas são as de hoje**, chamada a chamada: 16.287, 2.545, 18.203 e 139.062.

## 3. De onde nasce cada linha falsa [verificado]

### 3.1 As três da RD-300

Os exemplos estão em `minimos\proj\app\`. Nos cinco, o Python roda o `print`, e não o método.

| Caso | Exemplo | Hoje | Com a correção |
|---|---|---|---|
| 1. `def um` e depois `um = print` | `um.py:9`, `x.um()` | cheia para `K1.um` | lacuna |
| 2. `self.dois = print` na classe do alvo | `dois.py:10`, `x.dois()` | cheia para `K2.dois` | tracejada |
| 2. `self.acima = print` numa classe acima | `dois_acima.py:12`, `x.acima()` | cheia para `K3.acima` | tracejada |
| 3. Dataclass com `tres: Callable`, e `def tres` na base | `tres.py:16`, `x.tres()` | cheia para `Base.tres` | tracejada |
| 4. Classe aninhada (o achado novo) | `quatro.py:11`, `self.quatro()` | cheia para `Mae.quatro` | lacuna |

Onde nasce, em `crates/librarian-ingest/src/resolve.rs`:

- **Caso 1:** a `search` devolve o método da própria classe assim que o acha (`:2294-2298`), sem olhar o que vem depois dele no corpo. Num ancestral, é igual (`:2324-2328`).
- **Caso 2:** o mesmo retorno de `:2297` vem antes da conferência do `self.m = …`, que só existe para o método herdado (`:2327`).
- **Caso 3:** a busca desiste, porque o nome está no corpo da classe. Depois, o `replaced` descarta a anotação sem valor (`:1266`), e o tipo escrito dá a cheia (`:3092-3098`).
- **O `self.m()` com homônimos** tem uma saída própria, pelo receptor (`:3107` e `:3116`). Ela também precisa da conferência.

O próprio `replaced` já dizia que não lê a classe do alvo nem as de cima (`:1246`).

### 3.2 A quarta, no `replaced` da P2b

```python
class Fora:
    class K5(Mae):
        quatro = print

        def usa(self):
            return self.quatro()   # roda o print
```

- **A causa:** o `replaced` acha o corpo da classe só pelo ponto onde ela termina (`resolve.rs:1265`). A `K5` é a última coisa da `Fora`, e as duas terminam no mesmo byte. A regra lê o corpo da `Fora`.
- **O inverso também acontece:** se a `Fora` tem `m = print` e a `K` só anota o `m`, uma cheia certa vira lacuna.
- **A mesma busca** está em `resolve.rs:2145` (`C.D.m()`, passo 2.4d-0). Ali não reproduzi erro.
- **Nos projetos:** 25 classes aninhadas no Healthchecks e 9 no Polar inteiro. Nenhuma termina junto com a de fora.

## 4. O desenho

**Em uma frase:** quando a regra vai dar linha cheia para um método, ela antes confere se o nome ainda é esse método, no corpo da classe e no objeto.

É como conferir o nome na porta antes de entregar a carta. O caminho até a porta não muda.

### 4.1 Onde entra

- **Na saída do `resolve`** (`resolve.rs:3022`), para toda cheia de Python por tipo ou pelo receptor. Uma conferência só cobre as quatro saídas da seção 3.1.
- **A busca do 2.4b não muda:** nem a `search`, nem a `chain_classes`, nem o despacho.
- **A segunda ordem fica coberta:** o tipo pelo retorno usa o mesmo `resolve` (`:1541`). O tipo por uma `property` (`:1880`) ganha a mesma conferência.
- **Os fatos novos** são lidos do arquivo na carga, em `extractors/python_types.rs`: o valor de cada nova ligação no corpo, cada `self.m = …` com o valor, os campos anotados e os decoradores da classe.

O grafo, o perfil v12, o catálogo e o contrato não mudam.

### 4.2 O que se aproveita do `replaced`

- **Fica** a conferência das classes entre a do receptor e a do alvo, com três consertos: achar o corpo pelo começo e pelo fim, e as duas lacunas erradas da seção 5.5.
- **É novo** o que ele não lia: a classe do alvo, por ordem do texto, e o objeto.

### 4.3 Lacuna ou tracejada (RD-299)

| O que a regra vê | Resposta |
|---|---|
| O corpo da classe do alvo sempre termina com o nome ligado a outra coisa, ou com `del m` | lacuna |
| Talvez: sob `if` ou `try`, `m = f(m)` com `f` desconhecida | tracejada |
| `self.m = …` ou campo de dataclass, quando se chega pelo objeto | tracejada |
| `cls.m = …` em qualquer classe da cadeia | tracejada |
| Um embrulho conhecido, ou uma `property` | continua cheia |

**Acima do limite de candidatas**, as duas primeiras viram a lacuna de sempre, `ABOVE_CANDIDATE_LIMIT`. Com homônimos, a tracejada traz a lista deles [verificado, em `controle-h\`]. **Ajuste de 25/12/2026:** no `del m` e no `def m` sob condição, a lista passa a ser só a dos que podem rodar, também acima do limite (`parada-2.md`, seção 3.1).

## 5. Os casos perigosos [verificado]

O que roda vem de `casos\roda-python.txt` (CPython 3.14.10). "Hoje" e "deve sair" vêm do medidor. Sem outra indicação, a chamada é `x.m()`, com `x: K`.

### 5.1 A ordem no corpo

| Caso | O que roda | Hoje | Deve sair |
|---|---|---|---|
| `def m`, depois `m = print` | o `print` | cheia | lacuna |
| `m = None`, depois `def m` | o método | cheia | cheia |
| `def m`, depois `if …: m = print` | depende | cheia | tracejada |
| `def m`, depois `try: m = print` | o `print` | cheia | tracejada: a regra não sabe se o `try` completa |
| `m = None`, depois `if …: def m` | depende | cheia | tracejada |
| `def m`, depois `del m` | nada, ou o método da base | cheia | lacuna |
| `@property` com `@m.setter` | o *getter* | tracejada com 2 | igual: são duas `def` |

O `K.m()` do primeiro caso, hoje tracejado, também vira lacuna.

### 5.2 O embrulho

| Caso | O que roda | Hoje | Deve sair |
|---|---|---|---|
| `m = property(m)`, `staticmethod(m)`, `cache(m)`, `lru_cache(maxsize=None)(m)` | o método | cheia | cheia |
| `self.m = cache(self.m)` | o método | cheia | cheia |
| `m = troca(m)`, com `troca` devolvendo outra função | a outra função | cheia | tracejada |
| `m = cache(m)`, com um `cache` do projeto | o que ele devolver | cheia | tracejada |
| `self.m = property(self.m)` | erro: não é chamável | cheia | tracejada |

**Como a regra separa:** por uma lista fechada, reconhecida pela origem, como o `overload` da RD-288. No corpo da classe: `property`, `staticmethod` e `classmethod` do Python, e `cache`, `lru_cache` e `cached_property` do `functools`. No `self.m = …`: só `cache` e `lru_cache`. Qualquer outra função é "talvez", porque a regra não lê o que ela devolve.

### 5.3 O `self.m = …`, por forma de chegar

| Chamada | O que roda | Hoje | Deve sair |
|---|---|---|---|
| `x.m()`, `self.m()`, `K().m()` | o valor do objeto | cheia | tracejada |
| `K.m()`, `cls.m()`, `super().m()` | o método | cheia | cheia |

| Com `m` sendo | O que roda em `x.m()` | Deve sair |
|---|---|---|
| `property` | o *getter*: a atribuição não o troca | cheia |
| `cached_property`, `staticmethod` ou `classmethod` | o valor do objeto | tracejada |
| outro descritor (`declared_attr`, `hybrid_property`) | depende dele | tracejada |

O `self.m: Callable`, só anotado, não troca nada e continua cheio.

### 5.4 A dataclass

**Por que tracejada:** a regra não sabe o que foi guardado no campo, e o padrão dele é o próprio `Base.m`. Quando a dataclass anota `m: T` sem valor, o Python procura um padrão pela herança e acha o método da base. O objeto, então, guarda uma destas coisas [verificado, `casos\ajuste-1a.txt`]:

| Como o objeto foi feito | O que está no campo | O que `x.m()` faz |
|---|---|---|
| com o campo | o valor passado | roda o valor |
| sem o campo, com `def m(self)` na base | a função `Base.m`, solta, sem o `self` | `TypeError: … missing 1 required positional argument: 'self'` |
| sem o campo, com um `Base.m` que aceita ser chamado sem argumento (`self=None`) | a mesma função, solta | o `Base.m` roda, sem o objeto |

A primeira versão deste relatório só citava a terceira linha. A segunda é a mais comum, e nela a chamada chega ao `Base.m`, mas falha antes de o corpo rodar.

**O `field(init=False)` sem padrão é diferente.** O nome não fica no objeto, e a dataclass o tira da classe. O `Base.m` é achado pela herança e roda normalmente, com o `self`. Também sai tracejada, com o `Base.m` como candidato.

| Caso | O que roda | Hoje | Deve sair |
|---|---|---|---|
| `m: T` | o valor do campo; sem ele, a função `Base.m` solta | cheia | tracejada |
| `m: T = valor`, ou com `default_factory` | o valor | lacuna | lacuna |
| `m: T = field(init=False)`, sem padrão | o `Base.m`, pela herança | lacuna | tracejada |
| `m: ClassVar[T]`, `m: InitVar[T]` | o `Base.m` | cheia | cheia |
| `@dataclass(init=False)` | o `Base.m` | cheia | cheia |
| Filha comum de uma dataclass com o campo | como a mãe | cheia | tracejada |
| `def m` na filha, com o campo na dataclass acima | o campo | cheia | tracejada |
| Dataclass cuja mãe comum só anota | o `Base.m` | cheia | cheia |

O decorador vale pela origem: `@dataclass`, `@dataclass(…)` e `@dataclasses.dataclass`. Um `dataclass` do projeto não ativa a regra.

### 5.5 Duas lacunas erradas da P2b

Nas duas, o método da base **roda**, e hoje sai lacuna. Com o desenho, sai tracejada:

- a filha com `m = cache(Base.m)`;
- a dataclass com `m: T = field(init=False)`, sem padrão.

### 5.6 As bibliotecas que também gravam o campo

Executei com o Pydantic 2.14.4, o SQLAlchemy 2.1.6 e o attrs 26.1.0. Nos três, o `m: T` anotado esconde o método da base, e hoje sai linha cheia falsa.

| | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Classes | 649 | 770 | 7.573 |
| `@dataclass` | 1 | 28 | 1.540 |
| Com o `BaseModel` do Pydantic na raiz | 39 | 90 | 1.570 |
| Campos `Mapped[…]` | 0 | 1.167 | 1.288 |
| Chamadas cheias atingidas | 0 | 0 | 0 |

São a decisão 2.

## 6. A medição

**[previsão]** Gravada antes do protótipo, em `previsao\previsao-1a.json` (sha256 `41312030…`): nenhuma resposta muda.

**[verificado]** Os campos comparados são todos os do medidor: resposta, alvos, certeza, motivo, base, contagem e detalhe da lacuna.

| | Chamadas | Iguais | Cheias de Python | Cheias perdidas | Tempo sem / com |
|---|---:|---:|---:|---:|---:|
| Healthchecks | 16.287 | 16.287 | 2.428 | 0 | 2,0 s / 2,0 s |
| Ray tracer | 2.545 | 2.545 | 0 (é Rust) | 0 | 0,07 s / 0,06 s |
| Polar, recorte | 18.203 | 18.203 | 4.361 | 0 | 1,7 s / 1,8 s |
| Polar, inteiro | 139.062 | 139.062 | 49.044 | 0 | 44,1 s / 45,6 s |

- **A tabela de transição está vazia:** não há mudança para mostrar no fonte.
- **O tempo** é só o das respostas, sem a carga do grafo. O medidor agora reparte as chamadas entre vários fios, com o mesmo resultado.
- **A forma larga** (decisão 2) também não muda nenhuma resposta.
- **Os testes do `librarian-ingest`**, com a correção desligada, ligada e na forma larga: 395 passam, 0 falham, 1 ignorado nas três. Rodaram na cópia; os outros crates não.

**Pelas declarações**, chamadas ou não, contadas pela árvore do CPython:

- `def m` seguido de `m = valor`, `m = f(m)` ou `del m`: 0 nos três projetos.
- `self.m = …` com `def m` na mesma classe: 1, o `BenefitGrant.error` (`polar/models/benefit_grant.py:218` e `:253`). É uma coluna do SQLAlchemy, e nenhuma linha cheia chega a ela.
- Campo anotado contra `def` numa base: 3 no inteiro, pelo último nome da base. São `polar/checkout/guard.py:10` e `:12`, já vistos na P2b, e `polar/payout_account/schemas.py:156`, que só coincide no nome.

**O que o método não pega:** `setattr`, `K.m = …` de fora da classe (RD-266), metaclasses, `__slots__` e `@dataclass(slots=True)`.

## 7. O contador, no projeto fabricado [verificado]

São 59 módulos, um por caso, com 6 formas de chegar. O que roda foi obtido executando cada um no Python, e não escrito à mão.

| | Hoje | Com a correção | Na forma larga |
|---|---:|---:|---:|
| Linhas cheias falsas | 134 | 21 | 12 |
| Cheias certas que caem | | 0 | 6 |

A classe aninhada fica fora dessa conta. Foi conferida à parte (seção 3.2).

**As 21 que ficam:**

- **9** das bibliotecas da seção 5.6;
- **6** de `@troca` escrito como decorador: a regra ignora os decoradores desde sempre. No recorte, 1 chamada cheia vai para um método com decorador fora dos conhecidos (`polar/subscription/scheduler.py:77`); no Healthchecks, 0; no inteiro, 23, de três decoradores. Em 4, o decorador é do projeto e chama o método (`polar/subscription/scheduler.py:35`, `packages/sdk/src/polar_sdk/outpost/client.py:168`); em 19, é o `instrument` do `logfire`, de fora, que não abri;
- **6** de `property` ou `cached_property` chamada pela classe (`K.m()`, `cls.m()`) ou, na `cached_property`, por `super()`. Chamar uma `property` pela classe é erro no Python.

**As 6 certas que a forma larga perde** são de classes que só anotam o nome e têm base de fora ou decorador do projeto. Viram tracejadas.

## 8. Os limites que ficariam escritos

Três limites da primeira versão saíram daqui. O `del m` e o `default_factory` passaram à decisão 4 (RD-307). O `def m` sob `if`, com `m` na base, não é um limite: é a quinta linha cheia falsa possível (seção 12.3).

- `m = troca(m)` sai tracejada, e `@troca def m` continua cheia, embora sejam iguais no Python.
- A troca nos dois ramos do `if`, ou num `try` que sempre completa, sai tracejada (RD-299).
- Com homônimos, o `K.m()` continua com a lista tracejada de antes, também quando a troca é certa.
- Um `__init__` trocado no corpo não é conferido no campo que diz qual `__init__` roda.
- `K.m()`, com `self.m = …` numa base, continua tracejado, embora pudesse ser cheio.
- **A `property` ou a `cached_property` chamada pela classe ou por `super()`** continua cheia, e a linha é falsa. No projeto fabricado são 6; nos três projetos e no Polar inteiro, nenhuma cheia chama uma `property` pela classe, por `cls` ou por `super()` (contagem por `scripts\property-pela-classe.py`, pelo rótulo do alvo).

## 9. As decisões que dependem de você

Uma por vez. **Nenhuma mexe no contrato, no catálogo, no grafo ou no perfil v12.** A RD-303 já está ocupada (o segundo projeto Rust é o ripgrep); estas serão as RD-304 a RD-307. Os textos completos entram no `decisoes.md` na Parada 2.

### Decisão 1. Como separar um embrulho de uma troca

Embrulhar um presente não muda o presente. Mas, se entrego a caixa a um desconhecido e ele devolve uma caixa, não sei se é a mesma.

- **(a) Lista fechada, pela origem** (seção 5.2). Os conhecidos continuam cheios; os outros viram tracejada. Custo: um embrulho legítimo fora da lista perde a cheia. Hoje são 0.
- **(b) Todo `m = f(m)` continua cheio**, como o decorador. Custo: deixa passar a linha falsa do `troca`.
- **(c) Nenhum continua cheio.** Custo: derruba cheias certas, contra a RD-300.

**Recomendo (a).**

**Resposta (RD-304): (a), com duas condições.** O embrulhado tem de ser o próprio método (`property(outra, m)` não conta). Se o arquivo redefine o nome, se ele vem do projeto ou se um `import *` depois pode trocá-lo, sai tracejada. Um teste para cada condição.

### Decisão 2. Attrs, Pydantic e `Mapped`

A dataclass é uma empresa que troca a fechadura da casa. Há outras três que fazem o mesmo. Conferimos só a primeira ou todas?

- **(a) Só a dataclass**, e as outras como limite escrito. Custo: a linha falsa continua possível onde o Polar mais escreve campos.
- **(b) A forma larga:** o campo anotado também conta quando a classe tem decorador, metaclasse ou uma base de fora do projeto. Custo: uma classe que só anota o nome e herda de algo de fora perde a cheia certa. Hoje são 0 nos três projetos.

**Recomendo (b).** Uma linha cheia falsa custa mais que uma tracejada a mais, e o preço medido é zero. Ela vai um pouco além do texto da RD-300, que fala só da dataclass.

**Resposta (RD-305): (b), com duas condições.** `Generic`, `Protocol` e `ABC`, pela origem, não contam como base de fora, com teste. A contagem das cheias certas que se perdem é refeita a cada projeto novo do portão.

### Decisão 3. A quarta linha falsa, da classe aninhada

Duas portas têm o mesmo número, e a regra abre a primeira. Basta conferir também a rua.

- **(a) Corrigir no mesmo commit.** São duas linhas (`resolve.rs:1265` e `:2145`) e dois testes.
- **(b) Deixar como limite.** Custo: uma linha falsa conhecida fica no código.

**Recomendo (a).** É a mesma conferência que a RD-300 manda completar.

**Resposta (RD-306): (a), no mesmo commit.** Os testes cobrem os dois sentidos: a cheia falsa que some e a certa que volta. A `:2145` é corrigida por prevenção, sem erro reproduzido.

### Decisão 4. As duas lacunas erradas da P2b (seção 5.5)

A regra diz "ninguém mora aqui", e mora.

- **(a) Passar a tracejada no mesmo commit.** Custo: dois testes a mais.
- **(b) Deixar como limite.** Não é linha falsa, só uma lacuna a mais.

**Recomendo (a):** a RD-283 pede tracejada quando a candidata pode rodar.

**Resposta (RD-307): quatro casos, e não dois.** Entram também o `def m` seguido de `del m`, com `m` na base (sem ele, continua lacuna), e a dataclass com `default_factory` por `K.m()`, `cls.m()` e `super().m()`.

**Mudado depois (RD-318):** com o `del m` sem condição, a resposta é linha cheia para o `Base.m`, e não tracejada (Parada 1b, seção 14.5).

## 10. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `crates/librarian-ingest/src/resolve.rs:2294-2298` | o método da própria classe sai antes de qualquer conferência | a origem dos casos 1 e 2 |
| `crates/librarian-ingest/src/resolve.rs:1265-1266` | o corpo achado só pelo `end`; o `annotation_only` descartado | a origem do caso 3 e da quarta |
| `documentacao-5i\minimos\proj\app\quatro.py` | a `K5` é a última coisa da `Fora` | o exemplo da quarta |
| `documentacao-5i\casos\roda-python.txt`, os blocos "dataclass" | "construída SEM o campo" dá `B.m`, e o padrão do campo é `B.m` (`True`) | por que a dataclass é tracejada |
| As seções 5.1 a 5.4 | a coluna "deve sair" | se concorda, ela vira a tabela de testes da spec |

**O que a sessão já conferiu e você não precisa refazer:** o ponto de partida, a comparação chamada a chamada, os testes do `librarian-ingest`, o projeto fabricado contra o Python e os hashes.

## 11. O que mudou e as conferências do fim [verificado]

- **Em cada crate (RD-91):** nada. O protótipo está só na cópia (`prototipo-r300.diff`).
- **No repositório:** só este arquivo é novo. Sem commit.
- **Os quatro hashes da `.studio` original:** iguais aos do começo.
- **As pastas:** `documentacao-5i\` tem 1,6 GB, quase tudo medições e o build do medidor. Nada foi apagado nem instalado.

## 12. O complemento (23/12/2026)

### 12.1 Resumo [verificado]

- **Com as decisões aplicadas, nenhuma resposta muda** nos três projetos e no inteiro.
- **O `def m` sob `if` ou `try` com outro `m` na base é a quinta linha cheia falsa** possível no código de hoje. Não tem caso real.
- **O `instrument` do `logfire` chama o método** nas 19 chamadas, e os outros dois decoradores, nas 4.
- **Nenhuma condição de parada aconteceu:** as linhas falsas são possíveis, mas nenhuma é real. Os itens 12.3 e 12.4 entram na 1b como decisões suas.

### 12.2 O protótipo com as decisões, medido de novo

**[previsão]** Gravada antes, em `previsao\previsao-1a-complemento.json` (sha256 `67a3fd53…`): nenhuma resposta muda.

**[verificado]**

| | Chamadas | Iguais | Cheias de Python | Perdidas | Novas |
|---|---:|---:|---:|---:|---:|
| Healthchecks | 16.287 | 16.287 | 2.428 | 0 | 0 |
| Ray tracer | 2.545 | 2.545 | 0 (é Rust) | 0 | 0 |
| Polar, recorte | 18.203 | 18.203 | 4.361 | 0 | 0 |
| Polar, inteiro | 139.062 | 139.062 | 49.044 | 0 | 0 |

Os testes do `librarian-ingest`, na cópia, com a correção desligada, ligada e com o item 12.3: 395 passam, 0 falham, 1 ignorado nas três.

**O que cada decisão virou:**

| RD | No protótipo | Tamanho |
|---|---|---|
| RD-304 | o `m` tem de ser o primeiro argumento; todas as ligações do nome no arquivo têm de dizer a mesma origem, sem `import *` depois | uma função |
| RD-305 | a base conta como "de fora" só se não for `Generic`, `Protocol` ou `ABC`, pela origem | uma função |
| RD-306 | o corpo da classe achado pelo começo e pelo fim, nos dois lugares | duas linhas |
| RD-307, `del m` | procura o próximo `m` na ordem de herança, depois da classe que apagou | cerca de 25 linhas |
| RD-307, `default_factory` | um fato a mais por campo, e uma condição no `replaced` | cerca de 10 linhas |

Os dois casos a mais da RD-307 couberam num ajuste pequeno, sem mexer na busca do 2.4b.

**Um caso a mais da RD-304, achado ao escrever:** `m = lru_cache(outra)(m)` chama a `outra`, e não o `m`. A forma `f(…)(m)` só conta para o `lru_cache`, e com constantes dentro. Com `lru_cache(maxsize=None)(m)` nada muda.

**O projeto fabricado**, agora com 82 módulos:

| | Hoje | Com as decisões | Mais o item 12.3 |
|---|---:|---:|---:|
| Linhas cheias falsas | 197 | 25 | 15 |
| Cheias certas que caem | | 9 | 14 |

As 25 falsas que ficam:

- **10** do `def m` sob `if` ou `try` (seção 12.3);
- **6** de `@troca` escrito como decorador (seção 12.4);
- **6** de `property` ou `cached_property` chamada pela classe ou por `super()`, como na seção 7;
- **3** de um caso novo: a classe que anota o campo é comum, e só a filha herda do `BaseModel` do Pydantic. A RD-305 olha a classe que anota. O Pydantic cria o campo mesmo assim. Nos projetos, 0 chamadas. É uma decisão da 1b.

As 9 certas que caem são de três módulos, em três formas cada: um decorador `dataclass` do projeto, uma base de fora (`Exception`) e uma `metaclass=ABCMeta`. As três viram tracejadas. Classes com `Generic`, `Protocol` ou `ABC` continuam cheias.

As 5 a mais da última coluna são de um módulo em que o `def m` está sob um `if` que roda.

**Uma frase que não serve bem:** depois do `del m`, a tracejada aponta só para o `Base.m`, com o motivo `SINGLE_SAME_NAME_CANDIDATE` ("Only one declaration matches the written name…"). Há duas declarações com o nome; a outra foi apagada. Também é uma decisão da 1b.

### 12.3 A quinta linha falsa: o `def m` sob `if`, com outro `m` na base

**O exemplo mínimo** (`minimos5\proj\app\cinco.py`) [verificado]:

```python
LIGADO = False

class MaeCinco:
    def cinco(self): return "MaeCinco.cinco"

class K6(MaeCinco):
    if LIGADO:
        def cinco(self): return "K6.cinco"

def usa_cinco(x: K6):
    return x.cinco()          # cinco.py:16, roda o MaeCinco.cinco
```

| Exemplo | O que o Python roda | Hoje | Com a correção proposta |
|---|---|---|---|
| `cinco.py:16`, sob `if` falso | `MaeCinco.cinco` | cheia para `K6.cinco` | tracejada, com os dois |
| `cinco_try.py:17`, sob `try` com um import que falha | `MaeTry.cinco_try` | cheia para `K7.cinco_try` | tracejada, com os dois |

**De onde nasce**, em `crates/librarian-ingest/src/resolve.rs`:

- a `search` devolve o método da própria classe assim que o acha (`:2294-2298`), e o do ancestral, igual (`:2324-2328`);
- o `own_methods` (`:2260-2262`) só tira o que está sob `TYPE_CHECKING` e as `@overload` sem corpo. Uma `def` sob outro `if` ou sob `try` entra como certa. O arquivo já marca essa condição em cada nome (`Binding.conditional`), mas esse caminho não a lê.

É a mesma origem do caso 1 da seção 3.1.

**A contagem:**

| | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Classes | 649 | 770 | 7.573 |
| `def` num corpo de classe sob `if`, `try`, `for`, `while`, `with` ou `match` | 0 | 0 | 1 |
| Destas, com outro `m` numa base do projeto | 0 | 0 | 0 |
| `def m` nos dois ramos | 0 | 0 | 0 |
| Cheias que chegam a uma delas | 0 | 0 | 0 |

O ray tracer é Rust. A única `def` é `create_endpoint_response`, sob `TYPE_CHECKING` (`polar/oauth2/authorization_server.py:377`), já tratada no passo 5h.

**A correção proposta**, pela RD-299: na mesma conferência da saída, se a única `def m` da classe está sob condição e há outro `m` depois dela na ordem de herança, a linha sai tracejada. Conferido no projeto fabricado:

| Caso | Hoje | Pela RD-299 |
|---|---|---|
| `def m` sob `if`, com `m` na base | cheia | tracejada, com os dois |
| `def m` sob `try`, com `m` na base | cheia | tracejada, com os dois |
| `def m` nos dois ramos | tracejada | igual |
| `def m` sob `if`, sem `m` na base | cheia | cheia: nenhum outro método pode rodar |

**O custo** de pôr na mesma conferência: uma função de cerca de 6 linhas, que usa a procura do `del m`, e três testes. Ligada, não muda nenhuma resposta nos três projetos e no inteiro.

**O que a contagem não pega:** a base é achada pelo último nome, sem seguir apelido. A contagem das cheias usa a ordem de herança da regra.

### 12.4 O decorador desconhecido

**Quantas cheias chegam a um método com decorador fora da lista da RD-304:**

| | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Cheias a um método | 1.056 | 2.055 | 15.956 |
| Com decorador fora da lista | 0 | 22 | 222 |
| `contextlib.asynccontextmanager` | 0 | 17 | 122 |
| `contextlib.contextmanager` | 0 | 4 | 77 |
| `logfire.instrument` | 0 | 0 | 19 |
| `_raise_redis_unavailable` (projeto) | 0 | 0 | 3 |
| `_report_failures` (projeto) | 0 | 1 | 1 |
| **O código mostra que chama o método** | 0 | 22 | 222 |
| **Não se sabe** | 0 | 0 | 0 |

**O `logfire.instrument`**, em `venv-polar\Lib\site-packages\logfire\` [verificado]:

- `__init__.py:36`: `instrument` é o método da instância padrão; `_internal\main.py:711-712` leva ao decorador.
- `_internal\instrument.py` cria um `wrapper` para cada tipo de função, e **os quatro chamam o método**: gerador (`:81`), gerador assíncrono (`:95`), corrotina (`:102`) e função comum (`:114`).
- O resultado volta sem troca, e o `functools.wraps` (`:119`) só copia o nome.
- As 19 chegam a 6 métodos: `polar/tax/calculation/numeral.py:201`, `:342`, `:413`, `:425` e `:488`, e `polar/tax/calculation/stripe.py:119`.

**Os outros quatro** [verificado]:

```python
# polar/subscription/scheduler.py:35-50, _report_failures
        try:
            return method(*args, **kwargs)
```

```python
# packages/sdk/src/polar_sdk/outpost/client.py:168, _raise_redis_unavailable
        try:
            return await method(self, *args, **kwargs)
```

O primeiro serve ao `get_due_jobs` (`scheduler.py:77`). O segundo, ao `track`, ao `meter` e ao `benefit` (`client.py:1068`, `:1133` e `:1226`).

**Os dois do `contextlib`** (CPython 3.14.10, `Lib\contextlib.py`) [verificado]: a chamada cria o gerador do método (`:109`, por `:305` e `:338`), e o corpo dele roda na entrada do `with` (`:141` e `:214`).

**O que a contagem não pega:** só olha métodos, e não funções soltas com decorador. O nome do decorador é seguido pelo import do arquivo, sem reexportações.

### 12.5 O que você valida no complemento

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `logfire\_internal\instrument.py:81`, `:95`, `:102`, `:114` | `func(*func_args, **func_kwargs)` nos quatro | as 19 cheias são certas |
| `polar/subscription/scheduler.py:35-50` e `polar_sdk/outpost/client.py:168` | o `return` chama o `method` | as outras 4 também |
| `minimos5\proj\app\cinco.py` e `resolve.rs:2260-2262` | a `def` sob `if` falso; o filtro não olha a condição | a origem da quinta linha falsa |
| `casos\ajuste-1a.txt` | o `TypeError` sem o campo; o `B.m` com `self` no `field(init=False)` | o motivo da tracejada na dataclass |
| `controle\tabela-complemento-r300.tsv`, linhas `a_del_base` e `d_field_factory` | `tracejada` na coluna do depois | os dois casos a mais da RD-307 |

**No repositório:** só os relatórios desta pasta são novos. Nada em `crates/`. Sem commit.
