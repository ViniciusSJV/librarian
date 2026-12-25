# Documentação do passo do `from_session` (5i), Parada 1b: a regra

**Data:** 23/12/2026; complemento em 24/12/2026. **Estado:** as onze decisões estão respondidas (seções 11 e 14.6; RD-309 a RD-319). O complemento (seção 14) disparou a condição de parada, e a decisão 11 a resolveu. A escrita dos documentos está em [parada-2.md](parada-2.md).

**Escopo:** só medição e desenho. Nada mudou em `crates/`, em `tools/`, nas fixtures, na linha de base nem na `.studio` original.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** é o que o passo deve mostrar. Tudo foi medido com a correção da [Parada 1a](parada-1a.md) ligada, na forma das RD-304 a RD-307. O material está em `C:\Users\beatl\librarian-gabaritos\documentacao-5i\`.

## 1. Resumo

- **A regra dá 263 linhas cheias novas no recorte e 3.090 no Polar inteiro.** Nenhuma cheia se perde e nenhuma troca de alvo [verificado].
- **O mypy concorda com 3.081.** As outras 9 ele não resolve; conferi cada uma no fonte, e as 9 estão certas (seção 7.2) [verificado].
- **Nenhuma linha cheia falsa real.** Não houve parada obrigatória.
- **A promessa é "um `X` ou uma subclasse"**, e isso basta: exigir o tipo exato ganharia 1 chamada em 139.062 (seção 4).
- **Os dois `from_session` "sobrescritos" não sobrescrevem nada:** são de classes sem base e sem subclasse (seção 5.1).
- **Achei uma sexta linha cheia falsa possível no código de hoje**, a corrotina sem `await` (seção 6). Tem 0 casos reais.
- **No portão:** 6 PL passam a `correta`, e a PL-174 deixa de ser artefato (seção 8) [previsão].
- **Dez decisões suas**, respondidas na seção 11. A 11ª, a da classe misturada, nasceu no complemento e está respondida na seção 14.6: opção (b), a RD-319.

## 2. Os números de partida [verificado]

Os números da 5h incluíam as cheias do próprio 5h, que já estão na linha de base `fd3b4e17…`.

| | Recorte | Inteiro |
|---|---:|---:|
| Cheias novas ditas na 5h | 274 | 3.212 |
| Destas, do próprio 5h | 11 | 122 |
| **Cheias novas deste passo** | **263** | **3.090** |
| Sem o mypy, na 5h | 0 | 12 |
| Destas, já conferidas no 5h (`_datatable.py:295`, `actor.py:60` e `:65`) | | 3 |
| **Sem o mypy, neste passo** | **0** | **9** |

**A corrigir na Parada 2:** a linha do passo no `PLANO.md:37` e a do "Para acompanhar" no `00-estado.md:248`.

## 3. O que a regra lê [verificado]

Hoje, em `crates/librarian-ingest/src/resolve.rs`:

- em `x = X.from_session(s)`, o tipo de `x` vem do retorno escrito do método (`binding_return`, `:1502`);
- quando o retorno é `Self`, o `returned_type` responde com **a classe que escreve o método** (`:1558`). Para todo repositório, dá `RepositoryBase` (`polar/kit/repository/base.py:243-245`).

É como perguntar "de que loja é este bolo?" e ouvir sempre o nome da dona da receita.

**A regra proposta, em uma frase:** em `X.m(…)`, com `X` o nome de uma classe do projeto e `m` um `@classmethod` ligado por linha cheia que devolve `Self`, o objeto é um `X` ou uma subclasse de `X`.

As condições:

- o `Self` vem do `typing` ou do `typing_extensions`, pela origem, escrito `Self`, `typing.Self`, `"Self"` ou `Self | None`;
- o `classmethod` é o do Python, e é o único decorador do método;
- o método não é `async def`;
- se faltar uma condição, vale a resposta de hoje.

A regra mora no `Resolver`. O grafo, o perfil v12, o catálogo e o contrato não mudam.

## 4. A certeza: tipo exato ou "X ou subclasse"

O `-> Self` promete um `X` **ou uma subclasse**. O protótipo da 5h já tratava assim: se uma subclasse sobrescreve o método chamado, sai tracejada com os corpos que podem rodar.

| | Recorte: cheias novas | Inteiro: cheias novas |
|---|---:|---:|
| X ou subclasse | 263 | 3.090 |
| Tipo exato, quando o corpo só faz `return cls(…)` | 263 | 3.091 |

**A única que muda** [verificado]: `polar/transaction/export.py:176`, `repository.get_base_statement()`. O `repository` é um `TransactionRepository`, e seis subclasses sobrescrevem o método (`polar/transaction/repository.py:126` a `:207`). Hoje ela tem 8 candidatas. Com "X ou subclasse", 7. Com o tipo exato, sairia cheia e certa.

**O que o tipo exato pediria:** ler o corpo do método e conferir `__new__`, metaclasse e decorador de classe. Dos 39 `classmethod` com `Self` do inteiro, 27 só fazem `return cls(…)`. Os outros devolvem uma variável, chamam outro método ou são assinaturas de `@overload`.

**Se o corpo devolve outra coisa**, executado no projeto fabricado:

| O corpo | O que roda | X ou subclasse | Tipo exato |
|---|---|---|---|
| `return Y()`, com `Y` subclasse que sobrescreve | o de `Y` | tracejada, com os dois: certa | igual: o corpo não é `cls(…)` |
| `novo = cls(); return novo` | o de `X` | tracejada, com os dois | igual |
| `cls = Y; return cls()` | o de `Y` | tracejada, com os dois: certa | igual |
| `return Outro()`, contra o que está escrito | o de `Outro` | **cheia falsa** | **cheia falsa** |

A última é uma anotação que mente. A regra confia no tipo escrito, como já faz com todo parâmetro e retorno. Um verificador de tipos acusaria esse erro no projeto [leitura].

## 5. Os casos perigosos

O que roda foi obtido executando cada módulo no Python (`controle-fs\`, 42 casos). A tabela inteira está em `controle-fs\tabela-final.tsv` [verificado].

### 5.1 O `from_session` sobrescrito

| Onde | Retorno | Base | Subclasses |
|---|---|---|---:|
| `polar/kit/repository/base.py:244`, `RepositoryBase` | `Self` | nenhuma | 104 |
| `polar/authz/repository.py:119`, `AuthzRepository` | `Self` | nenhuma | 0 |
| `polar/user_organization/repository.py:25`, `UserOrganizationRepository` | `Self` | nenhuma | 0 |

Os dois últimos são métodos próprios de classes soltas. O `Self` deles já é a classe certa hoje.

No projeto fabricado:

| Caso | Hoje | Com a regra |
|---|---|---|
| A filha sobrescreve e devolve `Outro` | cheia para `Outro` | igual, certa |
| A filha sobrescreve sem escrever o retorno | tracejada | igual |
| A filha de `X` sobrescreve o método chamado | tracejada, 3 | tracejada, 2 |
| O nome `from_session` é trocado no caminho (RD-300) | tracejada | igual: a ligação não é cheia |

### 5.2 O `Self` de outros métodos

| No inteiro | Funções | Entra na regra? | Cheias novas |
|---|---:|---|---:|
| `classmethod` com `Self` ou `Self \| None` | 39 | sim, menos as 4 assinaturas de `@overload` e o `async` | 3.090 |
| `classmethod` com `set[Self]` ou `AsyncIterator[Self]` | 9 | não | 0 |
| Método comum com `Self` | 58 | não (decisão 3) | 0, se entrasse |
| Método comum com `Self` dentro de outro tipo | 3 | não | 0 |
| `staticmethod` | 0 | não | 0 |

- **As cheias novas vêm de dois métodos:** 3.089 do `from_session` e 1 do `model_validate_form` (`polar/backoffice/forms.py:653`; a chamada é `polar/backoffice/customers/endpoints.py:689`).
- **No recorte,** há 35 funções com `Self`, e as 263 vêm do `from_session`. No Healthchecks, nenhuma.
- **O `typing.Self`** é usado pelo SDK do Polar (`from_service`, 84 chamadas). Ler essa forma não dá nenhuma cheia nova hoje.
- **A lista completa,** com o número de chamadas de cada nome, sai de `scripts\self-ast.py` (`casos\self-inteiro.json`).

**O que a contagem não pega:** retorno sem anotação e `Self` importado com outro nome. As chamadas são contadas pelo nome do método, então incluem homônimos de fora.

### 5.3 O retorno e o decorador

| Caso | O que acontece no Python | Com a regra |
|---|---|---|
| `Self \| None` | um `X`, ou `None` | cheia, como todo `T \| None` de hoje |
| `list[Self]`, com `x.count(1)` | roda o `count` da lista | não se aplica |
| `@contextmanager`, `Iterator[Self]` | o `with` dá um `X` | não se aplica |
| `async def`, com `await` | um `X` | não se aplica: o `await` não é lido (RD-274) |
| `async def`, sem `await` | uma corrotina | não se aplica (seção 6) |
| `@outro` por cima do `@classmethod` | o que ele devolver | não se aplica |
| `@overload`, com a `def` de corpo | um `X` | cheia |
| Um `Self` ou um `classmethod` do próprio projeto | outra coisa | não se aplica |
| `cls: type[T]` e `-> T` | um `X` | não se aplica; 0 no Polar |

Contra o protótipo da 5h, essas condições tiram 5 linhas falsas do projeto fabricado.

### 5.4 Como se chega ao método

| Forma | No inteiro | Entra? |
|---|---:|---|
| `x = X.from_session(s)`, com `X` o nome da classe ou um apelido | cerca de 1.850 | sim |
| `X.from_session(s).m()` | 493, com 491 cheias novas | sim |
| `self.x = X.from_session(s)` | incluídas nas de cima | sim |
| `cls.m()`, `super().m()`, `self.m()`, `objeto.m()` | 0 cheias novas | não (decisão 3) |
| `type(self).m()`, `t: type[X]` | não aparecem no `from_session` | não: a regra de hoje não lê esse receptor |

**A chamada direta não reabre a RD-189.** Aquela trata do que uma função **de fora** devolve. O `f(…).m()` com `f` do projeto já é lido desde o passo 2.3c.

### 5.5 A variável, a construção e os testes

- **Variável ligada a duas classes diferentes**, em sequência ou nos dois ramos de um `if`: tracejada, como hoje. No Polar, 0 com o `from_session`. Há 30 mudanças com mais de uma ligação, todas da mesma classe.
- **`__new__` e metaclasse que constroem uma subclasse:** tracejada, com os dois corpos. No Polar, 0 entre as novas.
- **Decorador de classe que troca a classe:** **cheia falsa** no projeto fabricado, 0 no Polar. É a decisão 4.
- **Subclasse fora do recorte:** comparei as 263 do recorte com o inteiro. As mesmas chamadas têm o mesmo alvo nos dois.
- **Troca por `patch`** (RD-254): 9 no inteiro, todas em testes (ex.: `tests/integrations/polar/test_service.py:243`). A linha aponta o código como está escrito, como nos singletons.

## 6. A sexta linha falsa, no código de hoje [verificado]

```python
class X:
    def close(self): ...

async def cria() -> X:
    return X()

def usa():
    x = cria()      # sem await: x é uma corrotina
    x.close()       # roda o close da corrotina
```

- **Hoje** sai cheia para `X.close`.
- **De onde nasce:** o `returned_type` (`resolve.rs:1549`) lê o retorno escrito sem olhar se a função é `async`.
- **O risco é estreito:** só os nomes que a corrotina também tem (`close`, `send`, `throw`) rodam outra coisa. Com qualquer outro nome, o Python dá erro.
- **Casos reais:** 0 nos três projetos e no inteiro.
- **A correção** é uma condição na `binding_return`, medida à parte: nenhuma resposta muda.

Não depende da regra nova. É a decisão 7.

## 7. As cheias novas

### 7.1 A comparação [verificado]

| | Healthchecks | Ray tracer | Recorte | Inteiro |
|---|---:|---:|---:|---:|
| Chamadas | 16.287 | 2.545 | 18.203 | 139.062 |
| Respostas que mudam | 0 | 0 | 263 | 3.091 |
| Cheias novas | 0 | 0 | 263 | 3.090 |
| O mypy concorda | | | 263 | 3.081 |
| O mypy não resolve | | | 0 | 9 |
| O mypy discorda | | | 0 | 0 |
| Cheias perdidas ou com alvo trocado | 0 | 0 | 0 | 0 |

De onde vêm as 3.091 do inteiro:

| De | Para | Chamadas |
|---|---|---:|
| lacuna acima do limite | cheia | 800 |
| tracejada com 1 candidata | cheia | 1.408 |
| tracejada com 2 ou mais | cheia | 882 |
| tracejada com 8 | tracejada com 7 | 1 |

- **A concordância com o mypy** é pelo nome completo do método, com o módulo.
- **Contra as situações da RD-300:** nenhuma das novas tem algum dos fatos do contador.
- **Segunda ordem (RD-190):** 0. Nenhuma resposta muda por causa do retorno de uma chamada que virou cheia.
- **Os testes do `librarian-ingest`**, na cópia, com a regra ligada: 395 passam, 0 falham, 1 ignorado. Os outros crates não rodaram.

### 7.2 As 9 sem o mypy, uma a uma [verificado]

| Chamada | A ligação no fonte | Alvo | Certa? |
|---|---|---|---|
| `tests/declarative_config/test_service.py:5568` | `CatalogMeterRepository.from_session(…).get_all_by_catalog(…)` | `polar/catalog/repository.py:362` | sim |
| `tests/customer_meter/test_service.py:1821` | `repository = CustomerMeterRepository.from_session(session)` | `polar/customer_meter/repository.py:110` | sim |
| `tests/organization_review/test_tasks.py:224` | `… = OrgReviewRepository.from_session(session)`, `:222` | `polar/organization/repository.py:603` | sim |
| `tests/organization_review/test_tasks.py:230` | `… = AgentReviewRepository.from_session(session)` | `polar/organization_review/repository.py:75` | sim |
| `polar/customer_meter/service.py:482` | `event_repository = EventRepository.from_session(session)` | `polar/event/repository.py:1066` | sim |
| `polar/customer_meter/service.py:506` | `… = CustomerMeterRepository.from_session(session)` | `polar/customer_meter/repository.py:110` | sim |
| `polar/customer_meter/service.py:510` | a mesma variável | `polar/kit/repository/base.py:220` | sim |
| `polar/customer_meter/service.py:514` | a mesma do `:482` | `polar/event/repository.py:1112` | sim |
| `services/event-mover/src/event_mover/__init__.py:74` | `repository = EventRepository.from_session(session)` | `polar/event/repository.py:285` | sim |

**Conferidas pelo usuário no fonte** (RD-155, "fonte"):

- em 23/12/2026: `tests/organization_review/test_tasks.py:224` e `:230`;
- em 24/12/2026: `tests/declarative_config/test_service.py:5568`, `tests/customer_meter/test_service.py:1821`, `polar/customer_meter/service.py:482`, `:506`, `:510` e `:514`, e `services/event-mover/src/event_mover/__init__.py:74`.

**A mais delicada** é o par `:224` e `:230`. Há duas classes chamadas `OrganizationReviewRepository`, importadas com apelidos (`tests/organization_review/test_tasks.py:18-23`). Cada chamada foi para a classe do seu import.

## 8. A previsão do portão [previsão]

| Chamada | Recorte | Inteiro |
|---|---|---|
| PL-153, 160, 162, 163, 166 e 169 | `ambigua` → `correta` | igual |
| PL-174 | `ambigua` → `correta` | `lacuna_acima_do_limite_projeto` → `correta`; **deixa de ser artefato** |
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

- **É igual à previsão da 5h.** Não há diferença a explicar.
- **O Healthchecks e o ray tracer não mudam.**
- **A conferência do método:** com a regra desligada, as 201 chamadas do medidor batem com a linha de base.
- Está em `previsao\amostra-1b-final.json`.

## 9. O `cls(…)` da PL-117 [verificado]

| `cls(…)` dentro de um `@classmethod` | Healthchecks | Recorte | Inteiro |
|---|---:|---:|---:|
| Total | 0 | 20 | 51 |
| A classe não tem subclasse no projeto | 0 | 18 | 46 |
| A classe tem subclasse | 0 | 2 | 5 |

**É outra regra.** O `from_session` diz o tipo de um objeto que já existe. O `cls(…)` diz qual classe a chamada constrói, e o alvo é uma classe, não um método. Com subclasse, seria preciso decidir entre uma linha e várias.

**O efeito na PL-117**, se entrasse: de `sem_candidato` a `correta`, porque a `BillingEntry` não tem subclasse [previsão, não medida com protótipo]. É a decisão 5.

A contagem usa o último nome da base e não segue apelidos. O `cls` guardado em outra variável também fica fora.

## 10. Esboço da spec

**Objetivo:** ler o `Self` de um `classmethod` como a classe chamada. Antes, num commit próprio, corrigir as linhas cheias falsas possíveis da Parada 1a.

**O que muda:** `crates/librarian-ingest/src/resolve.rs` e `src/extractors/python_types.rs`, mais os testes.

**O que não muda:** o grafo, o perfil v12, o contrato, o catálogo, a busca do passo 2.4b e as fixtures, fora as marcas de artefato da seção 8.

**Os limites:** a anotação que mente; o `patch` (RD-254); o `await` (RD-274); os receptores da seção 5.4; o `cls(…)`; os da seção 8 da Parada 1a.

**Os testes da regra** (os da correção são as tabelas das seções 5 e 12 da Parada 1a):

| Caso | O que o teste confere | Falha com a regra desligada? |
|---|---|---|
| `x = X.cria(); x.m()`, com `m` em `X` e na base | cheia para `X.m` | sim |
| A chamada direta, `self.x = …` e o apelido `R = X` | cheia | sim |
| `typing.Self`, `"Self"`, `Self \| None` | cheia | sim |
| `@overload` com `def` de corpo | cheia | sim |
| Subclasse que sobrescreve `m` | tracejada, só `X` e a subclasse | sim |
| Duas classes homônimas, importadas com apelidos | cada chamada na sua | sim |
| A filha sobrescreve e devolve outro tipo | cheia para o outro tipo | não: guarda |
| `cria` trocado no caminho | tracejada | não: guarda |
| `Self` ou `classmethod` do projeto; outro decorador; `staticmethod` | a resposta de hoje | não: guarda |
| `list[Self]`, `Iterator[Self]`, `async def` | a resposta de hoje | não: guarda |
| Decorador de classe em `X` (decisão 4) | a resposta de hoje | não: guarda |
| A variável ligada a duas classes | tracejada | não: guarda |

**As paradas:**

1. **P1, a correção:** o código, os testes e a medição "nenhuma resposta muda". Commit próprio.
2. **P2, a regra:** o código, os testes, os três projetos e o inteiro, chamada a chamada, contra a seção 7.
3. **P3, o fechamento:** o portão com a previsão da seção 8, a marca da PL-174, a linha de base (com a sua aprovação) e as baterias de tela.

**O critério de pronto:** as 263 e as 3.090, com 0 perdidas e 0 `link_falso`; o portão só com as mudanças da seção 8; todos os testes sem aviso; a `.studio` original igual; o CI verde nos dois sistemas.

## 11. As dez decisões, respondidas

**Nenhuma opção recomendada mexe no contrato, no catálogo, no grafo ou no perfil v12.** Só a opção (b) da decisão 10 mexe no catálogo. Os números começam na RD-309, porque a RD-308 é a medição do Python inteiro. Os textos completos entram no `decisoes.md` na Parada 2.

### Decisão 1 (RD-309). O nome do passo

- **(a) 5i**, com `spec-05i-from-session.md` e `docs/reports/passo-05i/`.
- **(b) Outro nome.** Custo: renomear a pasta deste relatório.

**Recomendo (a).**

**Resposta:** (a).

### Decisão 2 (RD-310). "X ou subclasse", ou o tipo exato

A etiqueta diz "bolo da loja X ou de uma filial". Podemos confiar na etiqueta, ou abrir a caixa para saber de qual.

- **(a) X ou subclasse.** Se uma subclasse sobrescreve o método, tracejada. Custo: 1 chamada fica tracejada (`polar/transaction/export.py:176`).
- **(b) Tipo exato quando o corpo só faz `return cls(…)`.** Custo: ler o corpo, mais as conferências da construção, por 1 chamada.

**Recomendo (a).** É o que o `Self` promete.

**Resposta:** (a), com duas condições: refazer a cada projeto novo a contagem do que o tipo exato ganharia; testar e contar a classe misturada antes da Parada 2 (seção 14).

### Decisão 3 (RD-311). Até onde a regra vai

- **(a) Só `X.m(…)`, com `X` o nome da classe, e só `classmethod`.** Custo: `cls.m()`, `self.m()` e o método comum com `Self` ficam como hoje. São 0 cheias a menos nos projetos.
- **(b) Também esses.** Custo: mais código e mais testes, sem ganho medido.

**Recomendo (a).** Se um projeto novo mostrar ganho, a regra se alarga com medição.

**Resposta:** (a).

### Decisão 4 (RD-312). A classe com decorador

`@vira class X` pode entregar outra classe com o nome `X`.

- **(a) Se `X` ou uma base dela tem decorador ou metaclasse, a regra não se aplica.** Custo: uma `@dataclass` com um `classmethod` assim fica como hoje. Entre as novas, são 0.
- **(b) Aplicar assim mesmo.** Custo: uma linha cheia falsa possível, a do projeto fabricado.

**Recomendo (a).**

**Resposta:** (a), com duas condições: o `ABC` do Python não conta como metaclasse, com teste; e a P2 confirma que as 263 e as 3.090 continuam.

### Decisão 5 (RD-313). O `cls(…)` da PL-117

- **(a) Fora, com o limite escrito.** Custo: a PL-117 continua `sem_candidato`, e 51 chamadas do inteiro continuam sem ligação.
- **(b) Dentro.** Custo: uma segunda regra no mesmo passo, contra a RD-256, com casos perigosos ainda não medidos.

**Recomendo (a)**, e registrar como candidato a um passo próprio.

**Resposta:** (a). Fica como candidato a um passo próprio, sem data.

### Decisão 6 (RD-314). A quinta linha falsa: o `def m` sob `if`, com `m` na base

O cartaz diz "atendimento aqui, se a porta estiver aberta". Hoje a regra ignora o "se". A medição está na Parada 1a, seção 12.3.

- **(a) Corrigir no primeiro commit:** tracejada com os dois. Custo: cerca de 6 linhas e três testes; uma cheia certa cai quando o `if` sempre roda. Hoje são 0.
- **(b) Deixar como limite.** Custo: uma linha falsa conhecida fica no código.

**Recomendo (a).**

**Resposta:** (a).

### Decisão 7 (RD-315). A sexta linha falsa: a corrotina sem `await`

Pedir um bolo não é ter o bolo: sem o `await`, só há o pedido.

- **(a) Corrigir no primeiro commit:** a chamada a um `async def` sem `await` não dá tipo. Custo: um fato e uma condição, mais um teste. Nenhuma resposta muda.
- **(b) Deixar como limite.** Custo: uma linha falsa conhecida, mais estreita que a quinta.

**Recomendo (a).**

**Resposta:** (a), com uma condição: o teste cobre a variável (`x = cria(); x.close()`) e a chamada direta (`cria().close()`).

### Decisão 8 (RD-316). O decorador desconhecido

`@troca def m` pode entregar outra função. A medição está na Parada 1a, seção 12.4: 222 cheias no inteiro, e o código mostra que as 222 chamam o método.

- **(a) Continua cheia, com o limite escrito**, e a contagem refeita a cada projeto novo do portão. Custo: uma linha falsa possível se um decorador trocar a função.
- **(b) Tracejada para todo decorador fora da lista da RD-304.** Custo: 222 cheias certas caem no inteiro e 22 no recorte.
- **(c) Tracejada, com o `contextlib` na lista.** Custo: 23 certas caem no inteiro e 1 no recorte.

**Recomendo (a).** Hoje, (b) e (c) só derrubam cheias certas. A contagem não cobre funções soltas com decorador.

**Resposta:** (a), só até a medição da RD-308, que conta também as funções soltas com decorador. Com o número, a decisão volta, antes do segundo projeto Rust.

### Decisão 9 (RD-317). O campo do Pydantic anotado numa classe comum

A RD-305 olha a classe que anota o campo. Se ela é comum e só a filha herda do `BaseModel`, o Pydantic cria o campo mesmo assim, e a cheia continua falsa.

- **(a) Olhar também a classe do receptor.** Custo: uma condição e um teste. Nenhuma chamada real tem esse campo.
- **(b) Deixar como limite.** Custo: a linha falsa possível.

**Recomendo (a).** Só foi conferida no projeto fabricado como falha; a correção ainda não foi medida, e a P1 a mediria.

**Resposta:** (a), com uma condição: a P1 mede a correção; se alguma resposta mudar, a sessão para.

### Decisão 10 (RD-318). A frase da tracejada depois do `del m`

A tracejada aponta só para o `Base.m`, com o motivo "Only one declaration matches the written name". Há duas com o nome; a outra foi apagada.

- **(a) Manter essa frase, com o limite escrito.** Custo: a frase é imprecisa num caso com 0 chamadas reais.
- **(b) Um motivo novo.** Custo: mexe no catálogo e no contrato.
- **(c) Listar os dois métodos.** Custo: mostra um candidato que nunca roda, contra a RD-283.

**Recomendo (a)**, e rever a frase na próxima versão do contrato.

**Resposta:** **(d), opção nova:** com `def m` e depois `del m`, os dois sem condição, e `m` numa base do projeto, linha cheia para o `Base.m`. Muda o caso 3 da RD-307. Com o `del` sob condição, tracejada; sem `m` na base, lacuna; e o `Base.m` passa pela mesma conferência das outras cheias. A medição está na seção 14.5.

## 12. O que você valida

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `crates/librarian-ingest/src/resolve.rs:1558` | `Self` vira a classe que contém o método | a origem do problema |
| `polar/kit/repository/base.py:243-245` | `from_session(cls, …) -> Self`, com `return cls(session)` | o caso principal |
| `tests/organization_review/test_tasks.py:18-23`, `:222-230` | dois apelidos para duas classes de mesmo nome | o alvo mais delicado das 9 está certo |
| `polar/transaction/export.py:174-176` e `polar/transaction/repository.py:114-207` | o repositório-mãe, e seis filhas que sobrescrevem | o custo inteiro da decisão 2 |
| `polar/authz/repository.py:113-120` | uma classe sem base | não é um `from_session` sobrescrito |
| `controle-fs\tabela-final.tsv` | `FALSA` na última coluna só em `corpo_mente` e `decorador_de_classe` | o que a regra ainda deixa passar |

**O que a sessão já conferiu e você não precisa refazer:** a comparação chamada a chamada, as 3.081 contra o mypy, as 263 do recorte contra o inteiro, o projeto fabricado contra o Python e a previsão do portão.

## 13. O que mudou e as conferências do fim [verificado]

- **Em cada crate (RD-91):** nada. O protótipo está só na cópia (`scripts\prototipo-fs5i.py`).
- **No repositório:** só esta pasta de relatórios é nova. Sem commit.
- **Os quatro hashes da `.studio` original:** iguais aos do começo.
- **A linha de base:** igual, `fd3b4e17…`.
- **As pastas:** `documentacao-5i\` tem 3,3 GB, quase tudo medições (`med\` e `fs\`) e o build do medidor. Nada foi apagado nem instalado.

## 14. O complemento (24/12/2026)

### 14.1 Resumo [verificado]

- **O caso escrito na RD-310 está certo.** Em `class Y(Mixin, X)`, com `m` só no `Mixin` e no `X`, o despacho de hoje vê o `Mixin.m` e responde tracejada com os dois.
- **Dez variantes dele dão linha cheia falsa no projeto fabricado.** Foi a condição de parada do pedido: a sessão parou e perguntou (decisão 11, RD-319).
- **O defeito é do despacho de hoje**, e já aparece com um parâmetro `x: X`. A regra nova o alcança mais vezes: quando o `classmethod` está numa classe-mãe, uma chamada que hoje sai tracejada passaria a cheia falsa.
- **Casos reais: nenhum achado** nos três projetos e no Polar inteiro (seção 14.4, com o que a contagem não pega).
- **Uma correção pequena fecha seis das dez**, sem mudar nenhuma resposta dos projetos. As outras quatro ficam como limite escrito (decisão 11, seção 14.6).
- **A RD-318 coube num ajuste pequeno**, e nenhuma resposta muda (seção 14.5).

### 14.2 O que o despacho vê [verificado]

O `dispatch` (`resolve.rs:2471`) pergunta, a cada subclasse conhecida, qual `m` ela rodaria. É como ligar para cada filial e perguntar quem atende. A `Y` não precisa escrever o `m`: a busca percorre a ordem de herança inteira dela, e acha o `Mixin` antes do `X`.

A resposta falha em três pontos:

| Origem | Onde | O que acontece |
|---|---|---|
| **A.** Uma base de fora, ou sem nome conhecido, vem antes | `resolve.rs:2488` | a busca para ali (`break`), e a subclasse não conta |
| **B.** O `m` do `Mixin` é um campo do objeto (`self.m = …`) | `resolve.rs:2477` | se só o `X` declara `m` como método, a regra sai antes de olhar as subclasses |
| **C.** A classe `Y` não foi lida | `extractors/python_types.rs:287` | só se leem as classes escritas direto no módulo ou em outra classe; uma classe dentro de função ou sob `if` não tem ordem de herança, e não entra nas subclasses |

**Parte da A já é um limite escrito:** a DEC-44 diz que "uma base de fora antes de `T` numa subclasse não conta", e um teste o fixa (`tests/despacho_2_4c.rs:130`). A base sem nome conhecido, a B e a C não estão lá.

### 14.3 O projeto fabricado [verificado]

São 21 variantes, cada uma em três formas, executadas no Python (`controle-mist\`, 63 casos):

- `x: X`, por parâmetro: a regra de hoje;
- `x = X.cria()`, com `cria` escrito na `X`;
- `x = X.cria()`, com `cria` escrito numa classe-mãe: é aqui que a regra nova age.

O `cria` devolve `Self` por um corpo diferente de `return cls(…)`: pega uma subclasse e constrói um objeto dela.

**O exemplo mínimo:**

```python
from collections import UserList

class X:
    def m(self): ...

class Mixin:
    def m(self): ...

class Y(UserList, Mixin, X):    # UserList vem de fora, e não tem m
    pass

def recebe(x: X):
    x.m()                       # com um Y, roda o Mixin.m; hoje: cheia para X.m
```

**As variantes certas, nas três formas:**

| Variante | O que roda | Resposta |
|---|---|---|
| `class Y(Mixin, X)` | `Mixin.m` | tracejada, com os dois |
| O `m` do `X` vem da base dele | `Mixin.m` | tracejada, com os dois |
| O `Mixin` herda da mesma base, antes ou depois do `X` | `Mixin.m` | tracejada, com os dois |
| O `m` está na mãe do `Mixin`; ou a mistura está numa neta | `Mixin.m` | tracejada, com os dois |
| O `Mixin` herda de `Generic[T]` ou de uma classe de fora | `Mixin.m` | tracejada, com os dois |
| `class Y(X, Mixin)` | `X.m` | cheia, certa |
| O `Mixin` escreve `m = solta` | a função `solta` | tracejada, só com o `X.m` |
| Comparação: a própria `Y` escreve `m` | `Y.m` | tracejada, com os dois |

**As variantes com linha cheia falsa, também nas três formas:**

| Variante | Origem | Fecha com a opção (b)? |
|---|---|---|
| `class Y(Fora, Mixin, X)` | A | sim |
| `class Y(Mixin2, X)`, com `class Mixin2(Fora, Mixin)` | A | sim |
| `class Y(G[int], Mixin, X)`, com `class G(Generic[T])` | A | sim |
| `class Y(faz(), Mixin, X)` ou `class Y(faz(), X)`, base dada por uma função | A | sim |
| O `Mixin` só grava `self.m = …` no `__init__` | B | sim |
| `class Y(Fora, X)`, com o `m` na própria classe de fora | A | não |
| A `Y` escrita dentro de uma função, ou nos dois ramos de um `if` | C | não |
| `Y = type("Y", (Mixin, X), {})` | C | não |

A quarta e a sétima linha juntam duas variantes cada uma. São 10 variantes em três formas: 30 casos falsos.

**Na terceira forma, a regra nova piora a resposta:** os 10 casos saem tracejados hoje, e cheios falsos com a regra. Nas outras duas formas, já são falsos hoje.

### 14.4 Os casos reais [verificado]

Contei por três caminhos:

| | Healthchecks | Recorte | Polar inteiro |
|---|---:|---:|---:|
| Classes com mais de uma base | 0 | 54 | 263 |
| **1.** Respostas que mudam se a base de fora ou sem nome antes, ou o campo, tirarem a linha cheia (A e B) | 0 | 0 | 0 |
| **2.** Classes que o Librarian não lê e que herdam do projeto (C) | 0 | 0 | 10 |
| Cheias que uma delas desviaria | 0 | 0 | 0 |

O ray tracer é Rust e não tem o caso.

- **O caminho 1 cobre as cheias de hoje e as novas,** porque foi medido com a correção e a regra ligadas, chamada a chamada (16.287, 18.203 e 139.062).
- **No caminho 2,** a contagem apontou uma chamada, `polar/webhook/webhooks.py:263`, `super().__get_pydantic_json_schema__(…)`. Abri no fonte: é um `super()`, e a classe de `tests/webhooks/test_webhooks.py:115` só acrescenta uma filha embaixo. O alvo não muda.
- **Terceiro caminho: a mistura simples existe no Polar, e está certa.** O padrão real é o `get_base_statement`, escrito no `RepositoryBase` e no `RepositorySoftDeletionMixin`. Conferi as cheias para esse método por fora do Librarian, com a ordem de herança calculada à parte: 392 têm o receptor lido pelo script. Em 391, o alvo é o único `m` que a classe e as subclasses alcançam. A outra é erro do script, que trocou duas classes homônimas; a do fonte (`polar/organization/repository.py:600`, só `RepositoryBase`) confirma a resposta do Librarian.
- **Nove cheias para esse método o script não leu.** São `polar/backoffice/organizations_v2/orders_import.py:50` e oito em `tests/models/test_event.py`. Elas estão cobertas pelo caminho 1.

**O que as contagens não pegam:**

- uma classe de fora do repositório que herde de uma do projeto;
- classes criadas por outras funções que não `type(…)` com três argumentos, como o `create_model` do Pydantic com `__base__`;
- no caminho 2, as bases importadas com apelido (compara pelo último nome);
- no caminho 1, a classe que a C esconde, que é o motivo do caminho 2.

### 14.5 A RD-318 no protótipo [verificado]

- **Nenhuma resposta muda:** Healthchecks, ray tracer, recorte e Polar inteiro saem iguais, byte a byte, à medição da Parada 1b.
- **Os testes do `librarian-ingest`**, na cópia: 395 passam, 0 falham, 1 ignorado.
- **O custo:** cerca de 6 linhas.

| Caso, no projeto fabricado | Resposta |
|---|---|
| `def m`, `del m`, com `m` na base | cheia para `Base.m` |
| O `del m` sob `if` | tracejada, com os dois (**só sem outros homônimos;** ver a nota) |
| Sem `m` na base, ou com o `m` da base trocado por outra coisa | lacuna |
| Uma base de fora entre a classe e a `Base` | tracejada, só com o `Base.m` |
| A `Base` também apaga o `m`, e a mãe dela o tem | tracejada, só com o da mãe |
| `K.m()`, pelo nome da classe | tracejada com os dois, como hoje |

**Nota de 25/12/2026.** O caso medido aqui só tinha duas declarações do nome. Com uma terceira classe de mesmo método, ela entrava na lista; acima do limite de candidatas, saía lacuna. O ajuste está no `parada-2.md`, seção 3.1.

**O motivo das duas tracejadas do meio.** Na primeira medição, saía `SINGLE_SAME_NAME_CANDIDATE`, com a frase "Only one declaration matches the written name; nothing else confirms it." (`catalog.rs:71`). Ela é falsa nesses casos: há duas declarações com o nome, ou três (RD-227).

Cabe outro motivo que já existe: **`SAME_NAME_CANDIDATES`**, "Several declarations of the project match the written name; the code does not decide which." (`catalog.rs:69`). A frase é verdadeira: várias declarações têm o nome, e a regra não decide se roda o `Base.m`.

- **A lista fica só com o `Base.m`** (ou o da mãe). O `m` apagado não entra, porque nunca roda (RD-283).
- **A forma já existe:** "tracejada com um alvo só, `SAME_NAME_CANDIDATES`" está no `00-estado.md`, em "Para acompanhar" (30 no recorte e 717 no Healthchecks, pela documentação 5h).
- **O custo:** uma linha a mais em `graph/v2.rs:524`, para a resposta usar a lista que a regra dá, e não todas as candidatas do nome.
- **Uma diferença no percurso:** até o passo 7, o percurso segue a tracejada `SINGLE_SAME_NAME_CANDIDATE` e não segue esta (`graph/v2.rs:474-476`). Ele para ali, em vez de seguir um alvo incerto.
- **Medido de novo com essa troca:** nenhuma resposta muda (seção 14.9).

**Duas diferenças a escrever na spec:**

- As duas tracejadas do meio são cautela. Para não dar cheia falsa numa classe misturada, a linha cheia exige que o `Base.m` seja o próximo `m` também em cada subclasse do receptor. Usei para isso a `continues_to` (`resolve.rs:2529`), que já existe.
- No `K.m()`, a lista ainda mostra o `m` apagado, que nunca roda. É o limite dos homônimos, da seção 8 da Parada 1a.

O limite da `property` e da `cached_property` está agora na seção 8 da Parada 1a. Nos projetos, nenhuma cheia chama uma delas pela classe, por `cls` ou por `super()`.

### 14.6 Decisão 11. A classe misturada

O despacho liga para cada filial e pergunta quem atende. Hoje, se a primeira porta é de outra empresa, ele desiste daquela filial e responde como se ela não existisse.

**Nenhuma opção mexe no contrato, no catálogo, no grafo ou no perfil v12.** As opções (a), (b) e (c) não mudam nenhuma resposta nos três projetos nem no Polar inteiro. A (d) não foi medida.

- **(a) Deixar como está, com o limite escrito.** Custo: 30 casos falsos no projeto fabricado, e a regra nova cria 10 deles onde hoje a resposta é tracejada.
- **(b) Continuar a busca depois da base de fora, e duvidar da base sem nome e do campo.** Se aparecer o `m` de um `Mixin` do projeto, ele entra na lista. Custo: cerca de 8 linhas e um teste por variante, na P1. Os 395 testes passam. Sobram 12 casos falsos: a classe de fora com o próprio `m`, a classe em função, a dos dois ramos e o `type(…)`.
- **(c) A (b), e tracejada sempre que houver uma base de fora antes,** fora `Generic`, `Protocol` e `ABC`. Custo: muda o limite escrito na DEC-44 e o que dois testes esperam (`despacho_2_4c.rs`, `classe_nome_2_4d0.rs`). Num projeto com `class Y(TestCase, X)`, derruba cheias que podem estar certas. Sobram 9 casos falsos.
- **(d) A (b), e ler também as classes dentro de função e sob `if`.** Custo: mexe na leitura das classes, com efeito em outras regras. **Não medi.** Sobram 6: a classe de fora com o próprio `m` e o `type(…)`.

**Recomendo (b)**, no primeiro commit do passo, com o que sobra escrito como limite e a contagem refeita a cada projeto novo do portão. Ela fecha o que o Librarian já tem como ver. A (c) duvida de toda base de fora sem saber se ela tem o `m`, e a (d) merece medição própria.

**Resposta (24/12/2026): (b), com três condições. É a RD-319.**

1. **O limite escrito:** sobram quatro variantes. A spec diz que, quando o `classmethod` está numa classe-mãe, a regra do `from_session` troca nelas uma tracejada por uma cheia que pode ser falsa.
2. **A contagem é refeita** a cada projeto novo do portão. Um caso real reabre a (c) ou a (d).
3. **A medição da RD-308 lista** as classes que o Librarian não lê e que herdam do projeto (hoje, 10 no Polar inteiro e 0 no Healthchecks).

### 14.7 O que você valida no complemento

| Abra | O que deve aparecer | O que significa se bater |
|---|---|---|
| `crates/librarian-ingest/src/resolve.rs:2483-2488` | o laço das subclasses, e o `break` quando a base não é do projeto | a origem A |
| `crates/librarian-ingest/src/resolve.rs:2477-2479` | a saída antes de olhar as subclasses | a origem B |
| `crates/librarian-ingest/src/extractors/python_types.rs:286-287` | só entra o que é classe no corpo lido | a origem C |
| `controle-mist\proj\app\fora_antes_do_mixin_par.py` | o exemplo mínimo, com nomes compridos | é código comum, e não um truque |
| `controle-mist\tabela-opcoes.tsv` | `FALSA` 30 vezes na 4ª coluna e 12 na 6ª | hoje com a regra, e depois com a opção (b) |
| `polar/organization/repository.py:600` | `OrganizationReviewRepository(RepositoryBase[…])`, uma base só | a única diferença da conferência por fora é do script |

**O que a sessão já conferiu:** os 63 casos contra o Python, as quatro medições chamada a chamada, os testes na cópia com a opção (b) e com a RD-318, e as contagens da seção 14.4.

**Conferido pelo usuário no fonte (24/12/2026):** `resolve.rs:2477` e `:2488`, e `python_types.rs:287`.

### 14.8 As conferências do fim [verificado]

- **No repositório:** só esta pasta de relatórios é nova, sem commit. Nada mudou em `crates/` nem em `tools/` (RD-91).
- **Os quatro hashes da `.studio` original e a linha de base:** iguais aos do começo.
- **Fora do repositório:** os scripts novos são `prototipo-mist.py`, `controle-mist.py`, `classes-fora-da-vista.py`, `mist-independente.py` e `property-pela-classe.py`. Nada foi apagado nem instalado.

### 14.9 Depois da resposta (24/12/2026)

**A DEC-44 com a opção (b)** [verificado]. O limite escrito nela diz: "uma base de fora antes de `T` numa subclasse não conta, e o link continua único".

- **A primeira metade continua verdadeira:** a classe de fora em si não conta, mesmo que tenha o próprio `m`.
- **A segunda deixa de valer sempre:** se, depois da base de fora, houver um `Mixin` do projeto com o `m`, o link não é mais único.
- **Nenhum teste muda o que espera.** O `d_fora_antes` (`tests/despacho_2_4c.rs:130-131`) continua linha cheia, porque ali não há `Mixin` depois da base de fora. Com a (b), os 395 testes passam.
- **Um texto da DEC-44 passa a ser cumprido:** ela já diz que as subclasses são lidas quando o nome "aparece como campo ou atributo". A origem B é o código não cumprir isso para o `self.m = …`.

Três textos ficam como item da P1, para o usuário validar. A proposta de cada um está na spec-05i, item 1.8:

- o comentário da `dispatch` (`resolve.rs:2469-2470`);
- o comentário do teste (`despacho_2_4c.rs:130`);
- uma nota na linha da DEC-44 (`DECISOES.md:54`).

**Uma frase que pode exagerar, na opção (b)** [leitura]. Com uma base sem nome conhecido, sai a tracejada `DISPATCH_BODIES`, "Several bodies of the project may run; the object's class decides which.", com um corpo só na lista. O outro corpo pode não ser do projeto: a regra não sabe. O despacho já responde assim hoje quando uma subclasse liga o nome a outra coisa. São 0 casos; fica como limite na spec.

**A medição da forma final** [verificado], com a correção, a regra, a RD-318 com o motivo novo e a RD-319 juntas. As respostas são iguais, byte a byte, às da medição da Parada 1b, nos quatro conjuntos. A tabela compara com o código de hoje:

| Conjunto | Chamadas | Mudam só com a correção (a P1) | Mudam com tudo (a P2) | O mypy concorda |
|---|---|---|---|---|
| Healthchecks | 16.287 | 0 | 0 | — |
| Ray tracer | 2.545 | 0 | 0 | — |
| Polar, recorte | 18.203 | 0 | 263, todas cheias novas | 263 |
| Polar, inteiro | 139.062 | 0 | 3.091: 3.090 cheias novas e 1 tracejada, de 8 para 7 candidatas | 3.081; as outras 9 ele não julga |

Nenhuma cheia de hoje se perde nem troca de alvo.
