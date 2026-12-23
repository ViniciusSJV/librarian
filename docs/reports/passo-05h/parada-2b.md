# Passo 5h, Parada 2b: duas correções pequenas

**Data:** 23/12/2026. **Estado:** validada pelo usuário em 23/12/2026, com três ajustes antes do commit (este relatório e um comentário de teste). Commit `168a6b5`. Sem push e sem `--gravar-base`.

**Escopo:** só as correções das RD-294 (a linha cheia falsa do passo 5e) e RD-296 (o caso (c)). Partida: `8bb5775`, o commit da P2. Nada foi instalado.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** foi escrito antes de medir. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05h\p2b\`.

## 1. Resumo

- **Correção 1 (RD-294):** se uma classe no caminho troca o método por outra coisa, a linha para o método da mãe não sai mais cheia [verificado].
- **Correção 2 (RD-296):** se o import aponta para uma declaração que nunca roda, a resposta é a lacuna, e não a homônima de outro arquivo [verificado].
- **A previsão se cumpriu:** nenhuma resposta mudou em relação à P2, em nenhum campo, nas 16.287 + 2.545 + 18.203 + 139.062 chamadas [verificado].
- **O portão:** saída 0, **APROVADO**, só com as 3 mudanças já previstas na P2 e **0 `link_falso`** nos três projetos [verificado].
- **Os testes:** 649 passam, 0 falham, 1 ignorado: os 641 de antes e 8 novos. **Uma asserção da P2 mudou**, com a sua aprovação (seção 4.2) [verificado].
- **Nenhum caso real de linha cheia falsa** (seção 6) [verificado].
- **Um ponto saiu diferente do que você esperava:** com `C = b.C` no `else`, a resposta é linha cheia para a `C` de `app/b.py`, e não lacuna. Já era assim na P2, e está certa (seção 5.3) [verificado].
- **Três decisões suas** na seção 8.

## 2. O que mudou em cada crate (RD-91) [verificado]

| Crate | O que mudou |
|---|---|
| `librarian-ingest` | `src/resolve.rs`, `src/extractors/python.rs` e `tests/type_checking_overload_5h.rs` |
| os outros | nada |

| Onde | O que faz |
|---|---|
| `resolve.rs:1247`, `replaced` | anda da classe do receptor até a do alvo e diz se alguma liga o nome a outra coisa: sempre, talvez ou não |
| `resolve.rs:3084` | usa essa resposta: "sempre" vira lacuna; "talvez" deixa de ser cheia |
| `resolve.rs:2704`, em `python_in_module` | o módulo só declara o nome sob `TYPE_CHECKING`: a resposta é essa declaração, que não roda |
| `resolve.rs:642` | `Scoped::Signatures` passa a se chamar `Scoped::LeftOut`, porque agora serve aos dois casos |
| `resolve.rs:349` e `python.rs:637-644` | marcam o `m: T` sem valor, que não liga nada quando o código roda |

O grafo, o perfil v12, o contrato e o catálogo não mudam. **As fontes:** `4cd3843c…` → **`3043fb35…`** (251 arquivos).

**As fontes do commit são as `a12d4187…`** (251 arquivos) [verificado]. O portão e as medidas desta parada foram feitos com as `3043fb35…`; depois disso só mudou um comentário de teste (`tests/type_checking_overload_5h.rs:166`), sem mudar asserção nem o número de linhas.

## 3. A previsão e o resultado

**[previsão]** Gravada em 23/12/2026, 00:45:38 (-0300), antes de mexer em `crates/`: `p2b\previsao\previsao-passo-05h-p2b.json`, sha256 `b0bfbef574446306ffb4e9c3d0e5866252465375fb041c26849081e139e48b19`. Diz: nenhuma resposta muda, em nenhum campo. A `previsao-passo-05h-p2.json` não mudou (`bfb31eb8…`).

**[verificado]** O medidor foi refeito com o código final:

| | Chamadas | Iguais à P2, em todos os campos | Hash do grafo refeito |
|---|---:|---:|---|
| Healthchecks | 16.287 | 16.287 | `a4311211…`, igual |
| Ray tracer | 2.545 | 2.545 | `04edabdd…`, igual |
| Polar, recorte | 18.203 | 18.203 | `a442199d…`, igual |
| Polar, inteiro | 139.062 | 139.062 | `fb44318c…`, igual |

Os campos comparados: resposta, alvos, certeza, motivo, base, `count`, `runs`, `abstract`, `type_rule` e o detalhe da lacuna.

**O portão:** [verificado] saída 0, **APROVADO** contra a `4726e3e3…`, com a `previsao-passo-05h-p2.json` e as fontes `3043fb35…`, em 709 s, sem nada pesado ao lado. Só a PL-057, a PL-064 e a PL-067 mudam de categoria; 0 `link_falso`; as 21 marcas iguais. As 421 chamadas das amostras (171 + 70 + 180) têm a mesma resposta do portão da P2.

**As outras conferências** [verificado]:
- As referências de tipo são iguais às da P2 nos quatro.
- Os quatro hashes da `.studio` original são os do começo (`cbf718d9…`, `44c30cc5…`, `77d5301b…` e, no `facts.jsonl`, `57a5546d…`).
- A linha de base continua `4726e3e3…`.
- A raiz de cada run é um clone com o `.git` do projeto (RD-243, item 4).
- 0 avisos do compilador no `cargo test` e no build de release.

## 4. Os testes [verificado]

### 4.1 Com cada correção desligada

| Rodada | Passam | Falham | Quais falham (`type_checking_overload_5h.rs`) |
|---|---:|---:|---|
| Código final | 649 | 0 | |
| Sem a correção 1 | 646 | 3 | `:395`, `:418`, `:433` |
| Sem a correção 2 | 647 | 2 | `:160`, `:480` |

Os quatro de guarda novos (`:440`, `:460`, `:496`, `:516`) passam nas três.

### 4.2 A asserção da P2 que mudou, com a sua aprovação

O teste registrava o limite do caso (c), que a **RD-296** manda tirar. É a única asserção antiga que mudou.

| | Antes (`limit_c_…_stays_dashed_never_full`) | Agora (`c_…_is_no_candidate_of_the_import`, `:160`) |
|---|---|---|
| `C()` | `dashed:unique:SINGLE_SAME_NAME_CANDIDATE app/b.py:1` | `gap:NO_CANDIDATE_IN_PROJECT [type_checking_only=app/a.py:4] [runtime_bindings=app/a.py:8]` |
| `x.m()`, com `x: C` | `dashed:… app/b.py:2` | não muda |

Com a correção 2 desligada, ele falha.

## 5. O antes e o depois

### 5.1 Correção 1

```python
class Base:
    def m(self): return 1

class K(Base):
    m = print

def u(x: K):
    return x.m()      # roda o print
```

Na P2, linha cheia para `Base.m`. Agora, **lacuna** [verificado].

**Lacuna ou tracejada?** Segui a RD-283: tracejada só quando a candidata pode rodar [leitura].

| O que K (ou uma classe do meio) faz | `Base.m` pode rodar? | Sai agora |
|---|---|---|
| `m = print`, `m = print()`, `m: object = print`, `from os import getcwd as m` | não | lacuna |
| `if … : m = print`, com ou sem `else` | talvez | tracejada |
| `self.m = print` num método | sim, até a atribuição | tracejada |
| `m = Base.m` | sim, e a regra não lê isso | tracejada |

Com `if/else` nos dois ramos, `Base.m` também nunca roda. Mas a regra sabe só que cada ramo é condicional, não que os dois cobrem tudo, e fica na tracejada.

**Por cada forma de chegar**, com `m = print` em K:

| Forma | P2 | Agora |
|---|---|---|
| `x: K`, `self.m()`, `K().m()` | cheia | lacuna |
| `s = K()` no mesmo arquivo | cheia | lacuna |
| `K.m()` | tracejada | lacuna |
| `s` importado de outro módulo | tracejada | tracejada |
| `super().m()` dentro da K | cheia | cheia, e certa: o `super()` pula a K |

O `K.m()` já não era cheio. Virou lacuna pela mesma conferência, para dar a mesma resposta que `x: K`.

**As guardas** continuam cheias e certas: o caso limpo, `m: Callable` só anotado, o `super()`, a classe irmã e a classe acima da do alvo. O `m: Callable` por `K.m()` e pelo `s` importado já era tracejado na P2 e não mudou.

### 5.2 Correção 2

```python
# app/a.py
if TYPE_CHECKING:
    class C: ...
else:
    C = make()

# app/b.py tem outra class C

from app.a import C
C()
```

| Forma | P2 | Agora |
|---|---|---|
| `from app.a import C` | tracejada para `app/b.py` | lacuna, com as duas linhas |
| `from app import C`, reexportada no `__init__.py` | tracejada para `app/b.py` | lacuna, com as duas linhas |
| `from app.a import C as D`, `D()` | lacuna sem detalhe | lacuna, com as duas linhas |
| `a.C()` e `app.a.C()` | lacuna, com as duas linhas | igual |
| função só com assinaturas `@overload` | lacuna, com `overload_only` | igual |

O caso do `@overload` já estava certo desde a P2; o teste o fixa.

### 5.3 O `else` que traz a classe de outro arquivo

É o caso que você acrescentou. Não precisou de código: a correção 2 só age quando o que sobra no módulo é um valor.

| No `else` | P2 | Agora |
|---|---|---|
| `from app.b import C`, e com `as C` | cheia, `app/b.py:1` | igual |
| `from app.b import Other as C` | cheia, para a `Other` | igual |
| `C = app.b.C` ou `C = b.C` | cheia, `app/b.py:1` | igual |
| `C = b.make()` ou `C = getattr(b, "C")` | tracejada para `app/b.py:1` | lacuna, com as duas linhas |

- **O `C = b.C` não é lacuna, como você esperava.** Desde o passo 2.4a, a regra lê um `X = Nome` simples como apelido e o segue. A resposta está certa: a `C` de `app/b.py` é a que roda. Dar lacuna pediria mudar essa outra regra, então não mexi (decisão 1).
- **Pelo módulo (`a.C()`) sai lacuna**, com as duas linhas, mesmo quando o `else` importa a classe. Já era assim na P2: nessa forma, a regra só olha o que o próprio arquivo declara.

## 6. As contagens [verificado]

**Linhas cheias falsas: nenhum caso real.** Contei nas linhas cheias de Python (2.428 no Healthchecks, 4.361 no recorte, 49.044 no inteiro; o ray tracer é Rust):

| Situação, sem corrigir | O que sai hoje | Healthchecks | Recorte | Inteiro |
|---|---|---:|---:|---:|
| A mesma classe com `def m` e depois `m = print` | cheia para o `def m`, falsa | 0 | 0 | 0 |
| Dataclass com o campo `m` anotado e a `Base` com `def m` | cheia para `Base.m`, falsa | 0 | 0 | 0 |
| `self.m = …` na classe do alvo ou acima dela (achado meu) | cheia para o método, falsa | 0 | 0 | 0 |

- **Pelas declarações**, chamadas ou não: a primeira situação não existe em nenhum dos projetos. A segunda aparece só em `polar/checkout/guard.py:10` e `:12`, numa classe sob `TYPE_CHECKING`, que não é dataclass e não roda.
- **O contador funciona:** num projeto fabricado (`p2b\controle\`), ele acha as três.
- **O que o método não pega:** `setattr`, `K.m = …` de fora da classe, metaclasses, decoradores que trocam métodos e bases que o Librarian não lê.

**O import que aponta para uma variável comum.** Sua leitura se confirma no código: num projeto fabricado, sai a tracejada para a homônima de outro arquivo. Nos projetos, não há nenhuma:

| | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Chamadas a uma variável importada | 0 | 0 | 143 |
| Saem tracejadas para homônimas | 0 | 0 | **0** |
| Com uma candidata só | 0 | 0 | 0 |

As 143 vêm de 7 variáveis, e uma contagem independente, pela árvore do CPython, dá as mesmas 143. Saem 140 lacunas, 2 cheias e 1 fora do projeto. No recorte dá 0 porque os módulos dessas variáveis não estão nas pastas analisadas.

Como não há tracejada, os cinco exemplos são do que existe:

| Chamada | Variável | Sai |
|---|---|---|
| `polar/benefit/grant/endpoints.py:23`, `APIRouter(…)` | `polar/routing.py:23` | lacuna |
| `polar/product/service.py:861`, `AccessibleOrganizationID(…)` | `polar/authz/types.py:11` | lacuna |
| `polar/auth/helpers.py:62`, `validate_email_syntax(…)` | `polar/kit/email.py:20` | lacuna |
| `polar/backoffice/webhooks/endpoints.py:22`, `BackofficeRouter(…)` | `polar/backoffice/routing.py:3` | lacuna |
| `polar/merchant_migration/importer.py:928`, `SubscriptionRecurringInterval(…)` | `polar/enums.py:101`, `= RecurringInterval` | cheia para a `RecurringInterval`, certa |

A contagem cobre `nome()`. Não cobre `variavel.metodo()`.

## 7. Os limites que ficam [verificado]

**Da correção 1:**
- Com outro `m` no projeto, a resposta é a lista tracejada de homônimas, como antes, e `Base.m` continua nela mesmo quando nunca roda.
- O singleton importado de outro módulo fica tracejado, pelo nome.
- A lacuna não mostra a linha do `m = print`. O `runtime_bindings` hoje só acompanha o `type_checking_only`.
- `m = f`, com `f` do projeto, dá lacuna: a regra não segue o apelido até a `f`.

**Da correção 2:**
- `x: C` com `x.m()`, e `C.m()`: tracejada para o `m` da outra `C`. O import aponta para `C`, mas a chamada é do `m`.
- `C()` no próprio `app/a.py`, sem `else`: tracejada para a homônima. Não há import. Com o `else`, já é lacuna, mas sem o detalhe.
- Um `import *` no módulo: tracejada, porque ele pode trazer a outra classe.
- `a.C()`, pelo módulo, com o `else` importando a classe de outro arquivo (`from app.b import C`): lacuna, com as duas linhas, embora a `C` de `app/b.py` rode. Nessa forma, a regra só olha o que o próprio arquivo declara (seção 5.3). Já era assim na P2.

## 8. As decisões que dependem de você

Uma por vez. O próximo número de RD é o 297; nada foi escrito no `decisoes.md`.

### Decisão 1. O `C = b.C` no `else`

É como um bilhete na porta dizendo "o João agora é o da sala ao lado". A regra lê o bilhete e vai até a sala certa. Você esperava que ela parasse no bilhete.

- **(a)** Deixar como está: linha cheia para a classe que roda.
- **(b)** Dar lacuna. Muda a regra dos apelidos do passo 2.4a e perde ligações certas.

**Recomendo (a).** A resposta está certa e é a mesma da P2.

**Resposta do usuário (23/12/2026, RD-298):** opção (a).

### Decisão 2. Lacuna quando a troca é certa, tracejada quando é possível (seção 5.1)

Se o filho mudou de casa, não mando a carta para os pais. Se ele talvez tenha mudado, escrevo "talvez" no envelope.

- **(a)** Como fiz: lacuna no `m = print`; tracejada no `if`, no `self.m = …` e no `m = Base.m`.
- **(b)** Tracejada em todos. É mais simples, mas sugere um método que não roda, contra a RD-283.

**Recomendo (a).**

**Resposta do usuário (23/12/2026, RD-299):** opção (a).

### Decisão 3. As três linhas cheias falsas que ficam (seção 6)

São portas parecidas com a que fechamos, em outros cômodos: a classe que troca o próprio método, o campo de dataclass e o `self.m = …` na classe do alvo ou acima dela. Ninguém passou por elas nos projetos medidos.

- **(a)** Registrar como limites na P3 e corrigir num passo próprio, com medição.
- **(b)** Corrigir já, antes da P3. Mexe na busca do passo 2.4b, e não só na conferência do 5e.

**Recomendo (a).** Há 0 casos reais, e a busca é usada por quase todas as chamadas de método.

**Resposta do usuário (23/12/2026, RD-300):** opção (a). A correção é o primeiro commit do passo do `from_session`, antes da regra dele.

## 9. O que fica para a P3

- Tudo o que a seção 12 do [parada-2.md](parada-2.md) lista.
- Transcrever as RD-291 a RD-296 e as decisões desta parada.
- Na spec: as duas correções, os limites da seção 7 e as situações da seção 6.
- As pastas temporárias: `p2b\` tem cerca de 3,5 GB, além de `p2\`. Reaproveitei as pastas de build da `p2\`, então os executáveis e builds que estavam lá foram refeitos com o código da P2b; os binários do medidor da P2 estão copiados em `p2b\exe\`, com `-da-P2` no nome. Nenhum resultado da P2 foi apagado.

## 10. O que você valida

| Abra | O que deve aparecer | O que significa |
|---|---|---|
| `crates/librarian-ingest/src/resolve.rs:3084-3088` | "sempre" devolve `NoCandidate` | a correção 1 |
| `crates/librarian-ingest/src/resolve.rs:2704-2716` | só age sem `import *` e quando o que sobra é um valor | a correção 2 |
| `crates/librarian-ingest/tests/type_checking_overload_5h.rs:160-168` | a lacuna exata, com `app/a.py:4` e `:8`; o `x.m()` igual | a única asserção antiga que mudou |
| `crates/librarian-ingest/tests/type_checking_overload_5h.rs:496-512` | cheia para `app/b.py:1` com `import C`, `as C` e `C = app.b.C` | o caso que você acrescentou |
| `polar/enums.py:101` (em `C:\Users\beatl\librarian-gabaritos\polar\server\`) | `SubscriptionRecurringInterval = RecurringInterval` | as 2 cheias da contagem estão certas |

**O que a sessão conferiu e você não precisa refazer:** os testes, os avisos, o portão, a comparação chamada a chamada, os grafos, as referências de tipo e os hashes.

## 11. Os arquivos e a mensagem do commit

Alterados: `crates/librarian-ingest/src/extractors/python.rs`, `crates/librarian-ingest/src/resolve.rs` e `crates/librarian-ingest/tests/type_checking_overload_5h.rs`. Novo: `docs/reports/passo-05h/parada-2b.md`.

```text
ingest: passo 5h, P2b, a linha cheia falsa do 5e e o import do que nunca roda

A linha cheia para o metodo de um ancestral nao sai mais quando a classe
do receptor, ou uma entre ela e a do alvo, liga o mesmo nome a outra
coisa: lacuna quando a troca e certa, tracejada quando e possivel
(RD-294). O import que aponta para uma declaracao que nunca roda da a
lacuna NO_CANDIDATE_IN_PROJECT, e nao a homonima de outro arquivo
(RD-296).

Conferido: nenhuma resposta diferente da P2, em nenhum campo, no
Healthchecks, no ray tracer, no recorte e no Polar inteiro; portao
APROVADO, so com a PL-057, a PL-064 e a PL-067, 0 link_falso e as 21
marcas iguais; cargo test --workspace --locked saida 0 (649 passam, 1
ignorado; 8 testes novos e a assercao do caso c da P2, pela RD-296).
Fontes a12d4187 (251 arquivos); o portao e as medidas foram feitos com
as 3043fb35, e depois so mudou um comentario de teste. Linha de base nao
gravada; .studio original inalterada. Relatorio em
docs/reports/passo-05h/parada-2b.md.
```
