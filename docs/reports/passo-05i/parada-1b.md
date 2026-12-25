# Passo 5i, Parada 1b: as três linhas cheias falsas que sobraram e as duas lacunas

**Data:** 25/12/2026. **Estado:** validada pelo usuário em 25/12/2026, com os limites novos da spec. A P1 está no `a001c63`. O próximo trabalho é a P2, em outra sessão, quando o usuário autorizar.

**Escopo:** a RD-322 (`docs/plano/decisoes.md:3835`). Legenda, como na [parada-1.md](parada-1.md): **[verificado]**, **[leitura]**, **[previsão]**. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05i\p1b`, com `LEIAME.txt`. `resolve.rs` e `python_types.rs` são os de `crates/librarian-ingest/src/`.

## 1. Resumo

**O que deu errado ou ficou em dúvida:**

- **O relatório da P1 tinha um erro meu.** A seção 8 dizia que a regra não vê o nome ligado por `:=`. Vê, e sai lacuna; o teste novo mostrou. O que ela não vê é o que o valor lê: `n = [m := f(m)]` sai lacuna, embora o método possa rodar. Corrigi a frase, com a data, e escrevi o limite certo na spec.
- **Uma asserção antiga pegou um erro na minha primeira versão:** o campo gravado por uma subclasse derrubava também a cheia por `cls.m()`. Corrigi o código; nenhuma asserção mudou.
- **Duas formas novas de linha cheia falsa viraram limite escrito,** como manda a condição 2 (seção 6). Nenhuma tem caso real no Healthchecks nem no Polar inteiro.
- **O Polar inteiro ficou 8,7 % mais lento pela mediana,** abaixo do limite de 10 % que você deu. As rodadas variam tanto quanto essa diferença (seção 5.4).

**O que deu certo:**

- As três formas saem tracejadas, e as duas lacunas também [verificado].
- Nenhuma resposta muda nos três projetos nem no Polar inteiro. O portão deu **APROVADO**, sem previsão, com 0 `link_falso`; 750 testes passam [verificado].
- O projeto fabricado saiu igual à previsão, nas 52 formas novas e nas antigas.
- Os 14 testes de correção falham no `a001c63`.
- A busca do 2.4b, o grafo, o catálogo e o contrato não mudaram.

## 2. O que mudou

Só o `librarian-ingest` (RD-91): `resolve.rs` (+85/−18), `python_types.rs` (+75/−18) e os testes (+225).

| Correção | Onde | O que faz |
|---|---|---|
| O `__init__` herdado | `field_hides` (`resolve.rs:2653`) | acha a primeira `@dataclass` que cria o `__init__` na ordem do receptor; se ela está abaixo da classe que anota, tracejada. Um decorador desconhecido no meio também |
| O slot | `slotted` (`:2630`); `slots` e `Words` (`python_types.rs:602`, `:484`) | lê o `slots=True` e os nomes escritos no `__slots__`. Vale por qualquer receptor e também para a `property` |
| A troca na subclasse | `below` (`:2615`), chamada em `:3418`; `dispatch` (`:2885`) | pergunta ao despacho quando uma classe da linha só anota o nome, e olha se uma subclasse grava o campo ou tem o slot |
| O `for m in …` | `looped` (`python_types.rs:609`), `ends` (`resolve.rs:2511`) | a troca conta como possível |
| `_orig = m; m = f(_orig)` | `assigned` (`python_types.rs:558`), `ends` (`resolve.rs:2539`) | segue o nome guardado, também por mais de um nome |

- **Só tira cheias e só troca lacuna por tracejada:** nenhum caminho novo dá linha cheia [leitura].
- **A terceira cobre mais do que a cópia da P1 cobria:** também a subclasse que não escreve o `m`, mas grava o campo, como uma `@dataclass` abaixo de uma `@dataclass(init=False)`. O Python roda o valor nela.

## 3. Os testes [verificado]

São 30 novos em `crates/librarian-ingest/tests/from_session_5i.rs`; o arquivo tem 101. O mesmo arquivo, sobre o código do `a001c63`: falham os 14 de correção e passam os outros 87 (`med/testes-na-p1.txt`).

| Forma | Teste (linha) | Falha na P1? |
|---|---|---|
| A `@dataclass` no meio, com um e dois níveis | `the_init_a_plain_class_inherits_writes_the_field` (630) | sim |
| O `__init__` à mão, com e sem `super()` | `an_init_by_hand_over_the_inherited_one_is_dashed` (637) | sim |
| Outro decorador no meio | `another_decorator_between_the_field_and_the_receiver_is_dashed` (644) | sim |
| A `@dataclass` irmã | `guard_a_dataclass_beside_the_field_does_not_write_it` (650) | não |
| Outra `@dataclass(init=False)` no meio | `guard_a_dataclass_without_init_between_them_does_not_write_it` (655) | não |
| `slots=True` na classe; no meio | `a_dataclass_with_slots_…` (678, 684) | sim |
| O slot e a `property`, pelas duas formas | `a_slot_hides_a_property` (689) | sim |
| `slots=True` apaga o `def m` do próprio corpo | `a_dataclass_with_slots_drops_the_method_of_its_own_body` (695) | sim |
| `__slots__` à mão, em oito escritas; no meio | `a_name_in_slots_by_hand_…` (700, 709) | sim |
| Slots sem o nome do método | `guard_slots_without_the_name_change_nothing` (714) | não |
| `ClassVar`, `InitVar` e a mãe comum, com `slots=True` | `guard_what_is_no_field_makes_no_slot` (722) | não |
| O `def m` abaixo do slot | `guard_a_method_below_the_slot_runs` (730) | não |
| A subclasse troca: valor, `self.m`, slot, campo | `a_subclass_that_binds_what_the_class_annotates_leaves_no_full_link` (751) | sim |
| A subclasse grava o campo sem escrever o `m` | `a_subclass_that_writes_the_field_leaves_no_full_link` (759) | sim |
| O slot da subclasse, sem anotação | `a_slot_of_a_subclass_leaves_no_full_link` (770) | sim |
| A subclasse que não troca | `guard_a_subclass_that_binds_nothing_keeps_the_full_link` (775) | não |
| A forma do `polar/models/order_item.py:84` | `guard_a_method_only_in_a_subclass_is_as_before` (782) | não |
| `for m in …`, com quatro alvos; na base | `the_target_of_a_for_may_not_be_bound` (790) | sim |
| `for m in …` e depois `def m` | `guard_a_def_after_the_for_runs` (798) | não |
| `_orig = m`, em cinco voltas; na base | `the_method_kept_under_another_name_may_be_back` (803) | sim |
| `_orig = m`, sem outra troca | `guard_the_method_only_kept_under_another_name_is_full` (811) | não |
| O `:=` | `guard_a_name_bound_by_a_walrus_is_a_gap` (823) | não |
| Os seis limites | `limit_…` (660, 735, 816, 830, 836, 843) | não |

## 4. A previsão [previsão]

`previsao/previsao-p1b.json`, escrita às 02:26:37, antes de escrever o código; sha256 `84b40428b0ab75e8c90ce57e8693f8dbf9468a37af008a922a6168efd1cbd000`. Traz os quatro conjuntos, os 162 níveis sintéticos um a um e as falsas que sobram. **Tudo saiu como previsto.**

## 5. As medições

### 5.1 As respostas contra a P1, chamada a chamada, em todos os campos [verificado]

| Conjunto | Chamadas | Mudam |
|---|---|---|
| Healthchecks | 16.287 | 0 |
| Ray tracer | 2.545 | 0 |
| Recorte do Polar | 18.203 | 0 |
| Polar inteiro | 139.062 | 0 |

A chamada do `polar/models/order_item.py:84` está entre as iguais.

### 5.2 O projeto fabricado contra o Python [verificado]

Python 3.14.10. São 52 formas novas, cada uma por `x.m()`, `cls.m()` e `super().m()`: 156 chamadas (`fab/tabela.txt`).

| | Antes da P1 (`c0bb505`) | P1 | P1b |
|---|---|---|---|
| Cheias falsas | 51 | 48 | **4** |
| Cheias certas | 50 | 29 | 28 |
| Tracejadas | 49 | 49 | 121 |
| Lacunas | 6 | 30 | 3 |

- **A cheia certa que cai da P1 para cá** é uma, a do `__init__` à mão sem o `super()`: o custo aceito na RD-322.
- **As 4 falsas que sobram** são os dois limites novos da seção 6.
- **Os projetos da P1:** as 8 falsas da seção 7 dela somem; as outras 25 ficam como estavam, todas nos limites da spec: 6 do decorador desconhecido, 5 da `property`, 6 da `cached_property` e 8 da classe misturada.

### 5.3 O portão, os testes e o build [verificado]

- **O portão:** saída 0, **APROVADO** contra a `fd3b4e17…`, sem `--previsao` e sem `--gravar-base`, em 762 s. Nenhuma chamada muda de categoria.
- **Os 162 níveis sintéticos:** iguais aos da P1, um a um. Contra a linha de base, só difere o `CN-py-religada-objeto`, que você já validou.
- **`cargo test --workspace --locked --offline`:** saída 0; 750 passam, 0 falham, 1 ignorado (eram 720).
- **O build de release:** saída 0, com todos os crates recompilados, sem aviso. O log dos testes só tem as duas linhas `warning:` do Git, já conhecidas.

### 5.4 O tempo [verificado]

Só a resolução das chamadas, sem a carga. Três rodadas do código de antes da P1 (`c0bb505`) e três do final:

| Conjunto | Fios | Antes da P1 | Final | Mediana |
|---|---|---|---|---|
| Healthchecks | 4 | 2.401, 2.470, 2.306 ms | 2.302, 2.417, 2.301 ms | 2.401 → 2.302 ms (−4 %) |
| Polar inteiro | 12 | 34,7, 42,5, 42,4 s | 48,8, 46,1, 45,1 s | 42,4 → 46,1 s (+8,7 %) |

- **Cuidado com o Polar inteiro:** as três rodadas do código antigo rodaram antes das três do novo, e o mesmo código variou de 34,7 a 42,5 s. O aumento pode existir, mas esta medição não o separa bem do ruído.
- No Healthchecks, as rodadas se alternaram.

### 5.5 No fim [verificado]

- **Os quatro hashes da `.studio` original:** `cbf718d9…`, `44c30cc5…`, `77d5301b…` e `57a5546d…`, iguais aos do começo da P1.
- **A linha de base:** `fd3b4e17…`, igual.
- **As fontes:** de `dfc1db77…` a `3f21f948f18e62c0816d93a6889c7a41ee79f3a9e75f585de0d3b7283c722da9` (252 arquivos).

## 6. Os limites que ficam

Todos na spec, em "Os limites que ficam".

**Linhas cheias falsas, novas nesta parada:**

- **O `__init__` à mão que chama pelo nome o de outra `@dataclass`** (`M2.__init__(self, v)`), com uma `@dataclass` irmã antes dela na ordem (`:304`).
- **O `__slots__` calculado,** sem o nome escrito na atribuição (`:305`).

**Os casos reais das duas,** pela árvore do Python: 0 no Healthchecks (657 arquivos) e 0 no Polar inteiro (2.444). Nenhum `__slots__` é calculado. Há um `__init__` chamado pelo nome em cada projeto, os dois de classes de fora, e não de uma `@dataclass`: `hc/lib/emails.py:19` (`Thread`) e `packages/sdk/src/polar_sdk/outpost/telemetry.py:101` (`MetricExporter`). A contagem não pega o `__init__` guardado numa variável nem o `__slots__` posto por `type(…)`.

**Linha cheia falsa, já conhecida e agora na spec:** `setattr`, `K.m = …` fora da classe e `self.__class__.m = …` (`:303`).

**Respostas mais fracas** (a partir da `:320`):

- o `K.m()` com o `m` apagado, também sem homônimos;
- o `cls.m()`, quando uma subclasse grava `self.m = …`;
- o `self.m = …` de uma classe ou função escrita dentro de um método;
- a `@dataclass` com o próprio `__init__`, e o `__init__` à mão sem o `super()`;
- o `del self.m`;
- a lacuna de `_orig, x = m, 1` e a de `n = [m := f(m)]`.

## 7. O que você valida

| Onde | O que deve aparecer | O que significa |
|---|---|---|
| `docs/plano/decisoes.md:3835` | a RD-322, com o seu texto | comparada por script: idêntica |
| `docs/plano/spec-05i-from-session.md:55`, `:66-68` | as cinco regras da P1b | a spec diz o que o código faz |
| a mesma, `:303-305` e a partir da `:320` | os limites da seção 6 | são o que fica aceito |
| `resolve.rs:2615`, `:2630`, `:2653` | `below`, `slotted`, `field_hides` | as três correções |
| `tests/from_session_5i.rs:623` em diante | os 30 testes | um por forma, com as guardas vizinhas |
| `docs/reports/passo-05i/parada-1.md`, seção 8 | a frase do `:=` corrigida, com a data | o erro do relatório da P1 |

## 8. A mensagem de commit proposta

```
ingest: passo 5i, P1b, as tres linhas cheias falsas que sobraram

O __init__ que uma classe herda de uma dataclass, o slot com o nome do
metodo e a troca numa subclasse da classe que so anota: a linha cheia sai.
O for no corpo da classe e o metodo guardado com outro nome passam de
lacuna a tracejada (RD-322).

Nenhuma resposta muda nos tres projetos nem no Polar inteiro. 30 testes
novos. O portao de precisao aprovado contra a fd3b4e17, sem previsao.
Dois limites novos na spec, sem caso real.
```
