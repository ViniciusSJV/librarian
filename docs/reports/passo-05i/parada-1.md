# Passo 5i, Parada 1: a correção das linhas cheias falsas possíveis

**Data:** 25/12/2026. **Estado:** validada pelo usuário em 25/12/2026, com os três textos da seção 3.3, o caso sintético `CN-py-religada-objeto` e o limite do `K.m()` com o `m` apagado.

**Escopo:** só a P1 da [spec-05i](../../plano/spec-05i-from-session.md), com a RD-321. A regra do `from_session` é a P2 e não começou. Nada foi instalado.

Legenda: **[verificado]** foi lido no código ou executado nesta sessão; **[leitura]** é interpretação minha; **[previsão]** foi escrito antes de medir. As saídas estão em `C:\Users\beatl\librarian-gabaritos\passo-05i\p1\` (com `LEIAME.txt`); os caminhos sem outra raiz, abaixo, partem dali. `resolve.rs`, `python_types.rs`, `python.rs` e `v2.rs` são `crates/librarian-ingest/src/resolve.rs`, `…/src/extractors/python_types.rs`, `…/src/extractors/python.rs` e `…/src/graph/v2.rs`.

## 1. Resumo

**O que deu errado ou ficou em dúvida:**

- **Uma resposta mudou num caso sintético do portão, e a minha previsão não a citava** (seção 5.4). É o nível `CN-py-religada-objeto`, marcado como "LINK FALSO CONHECIDO" desde o passo 2.4d-0 (`tools/precisao/fixtures/niveis.json:283`): `def m` e depois `m = outra`. A cheia falsa virou lacuna, como a RD-300 manda. Nenhuma chamada dos projetos reais muda.
- **Três formas de linha cheia falsa continuam, fora do texto das RD** (seção 7). Achei-as ao montar o projeto fabricado e, como você pediu, não corrigi. Nenhuma tem caso real nas contagens. Recomendo corrigir as três, num passo pequeno antes da P2.
- **A segunda é mais larga do que a que mostrei antes, e nela a spec contradiz o Python.** A spec mantém cheia a chamada a um `m` que é `property` (`spec-05i-from-session.md:65`, sobre o `self.m = …`), e a P1 aplica isso também ao campo anotado. Com um simples `@dataclass(slots=True)`, sem `init=False`, o Python roda o valor do campo.
- **O `K.m()` com o `m` apagado continua tracejado pelo nome,** e a lista ainda traz o `K.m`, que não roda. Não é linha cheia falsa. A spec só escreve esse limite para o caso com homônimos (`:299`); aqui acontece também com só a `Base` e a `K`.
- **O tempo no Polar inteiro ficou sem uma resposta firme:** 35,8 s antes; com a P1, 49,6 s numa rodada e 35,1 s na outra (seção 5.5).

**O que deu certo:**

- **Nenhuma resposta muda** nos três projetos e no Polar inteiro, em nenhum campo [verificado]. A RD-317 e a RD-321, cada uma ligada sozinha, também não mudam nada.
- **O portão:** saída 0, **APROVADO** contra a `fd3b4e17…`, sem previsão, sem mudança de categoria e com 0 `link_falso`.
- **O projeto fabricado saiu igual à previsão,** linha por linha.
- **Os testes:** 720 passam, 0 falham, 1 ignorado; eram 649. O build de release sai sem avisos. Nenhuma asserção antiga mudou.
- **A RD-321 pediu um ajuste pequeno:** 2 linhas na regra do campo anotado (seção 3.2).
- A busca do 2.4b, o grafo, o perfil v12, o catálogo e o contrato não mudaram.

## 2. O ponto de partida [verificado]

| O quê | Achado |
|---|---|
| HEAD | `c0bb5050767304653313b076e3c4cd20f598ab5d`, com a árvore limpa |
| As fontes | `3c6d4bb04c3c58fd09378681c06fdccb3b501107a52e1227be9887dc1939ce21`, 251 arquivos |
| A linha de base | `fd3b4e17e6add0adfeab48e4faa9b110447d593d1da31229b425cd95c3f1c2ef` |
| `.studio`, `healthchecks` | `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3`, 933 arquivos |
| `.studio`, `raytracer` | `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca`, 43 arquivos |
| `.studio`, `polar-d2` | `77d5301bfc834660ff5684bacf42a48f809a9c13e16df25d81392c262e1e1307`, 266 arquivos |
| `.studio`, `facts.jsonl` | `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa` |

**A RD-321** está em `docs/plano/decisoes.md:3819`, idêntica ao texto do seu pedido (comparada por script).

## 3. O que mudou

### 3.1 Em cada crate (RD-91)

| Crate | Arquivo | Linhas (+/−) | O quê |
|---|---|---|---|
| `librarian-ingest` | `resolve.rs` | +391/−37 | a conferência na saída do `resolve`, o despacho, a corrotina, a classe aninhada |
| | `python_types.rs` | +201/−4 | a leitura do que cada classe faz com os próprios nomes, na carga |
| | `python.rs` | +1 | a posição dos `import *` (`:248`) |
| | `v2.rs` | +6/−1 | a tracejada usa a lista que a regra dá (`:525`) |
| | `tests/from_session_5i.rs` | novo, 621 | os 71 testes |
| | `tests/despacho_2_4c.rs` | +2/−1 | só um comentário |
| `librarian-core`, `librarian-studio`, `llm-engine` | | 0 | nada |

Nos documentos: `decisoes.md`, a spec, `PLANO.md`, `CLAUDE.md`, `00-estado.md` e a nota na DEC-44 (`DECISOES.md:54`).

### 3.2 O tamanho de cada correção

As correções dividem funções. O número é o das linhas da função, com o comentário de fora, e uma função usada por várias aparece uma vez.

| Correção | Onde | Linhas |
|---|---|---|
| A conferência, comum a todas | `resolve` (`resolve.rs:3339`), `kept` (`:2569`), `line` (`:2539`), `classes_after` (`:2531`), `on_object` (`:2549`), os tipos (`:564-591`) | cerca de 105 |
| Os fatos lidos na carga, comuns | `python_types.rs:444-` e os tipos em `resolve.rs:296-351` | cerca de 255 |
| RD-300, 314 e 318: o que o nome é no fim do corpo | `ends` (`:2490`), `may_run` (`:2555`) | 38 + 11 |
| RD-304: o embrulho e a origem | `origin` (`:2458`), `wrapper` (`:2477`) | 17 + 11 |
| RD-305: o campo anotado | `field_hides` (`:2592`), `dataclass` (`:2613`), `is_dataclass` (`:2617`), `built_outside` (`:2623`) | 18 + 3 + 3 + 10 |
| RD-306: a classe aninhada | `class_body` (`:2450`), usada em `:1354` e `:2243` | 4 + 2 |
| RD-307: as lacunas | `may_leave` (`:2637`), usada em `:1357` | 12 + 1 |
| RD-315: a corrotina | `returned_type` (`:1649`), `is_async` (`:364`; `python_types.rs:887`) | 6 |
| RD-317: a classe do receptor | dentro da `field_hides`: `\|\| self.built_outside(receiver)` | 1 |
| RD-318: o próximo `m` | `surely_next` (`:2652`), a lista em `v2.rs:506` e `:525-538` | 10 + 7 |
| RD-319: a classe misturada | `dispatch` (`:2791`): `Outside` continua (`:2810`), `Unknown` tira a cheia (`:2811`), o `self.m` da subclasse | cerca de 15; saíram o `break` e o filtro `attribute_names` |
| **RD-321** | dentro da `field_hides`: o `InitVar` só depois da pergunta da RD-305, e `\|\| self.dataclass(receiver) == Some(true)` | **2** |

- **A RD-306 no `receiver_class` (`:2243`) é prevenção:** nenhum erro foi reproduzido ali.
- **Uma conferência que a spec não cita:** o tipo lido por uma `property` (`property_class`, `:1988`, 4 linhas) passa pela mesma pergunta. Sem ela, uma `property` trocada ainda daria tipo [leitura]. Não muda nenhuma resposta nos projetos.

### 3.3 Os três textos do item 1.8, para você validar

**1. O comentário do despacho,** antes em `resolve.rs:2469-2470`, agora em `:2788-2790`:

- Antes: "A base from outside, before the class in a subclass, does not count."
- Depois: "A base from outside, before the class in a subclass, does not count by itself; the search goes on past it (step 5i, RD-319). **A base the rule cannot name, before the class, may bring the method.**"
- A frase em negrito não estava na proposta da spec. Acrescentei-a porque o código passou a tratar os dois casos de modo diferente.

**2. O comentário do teste,** `tests/despacho_2_4c.rs:130-131`:

- Antes: "A base from outside before the class, in a subclass, does not count (a limit)."
- Depois: "A base from outside before the class, in a subclass, does not count by itself (a limit); a mixin of the project after it does (step 5i)."

**3. A DEC-44,** `DECISOES.md:54`, com uma nota no fim da linha; o texto original fica:

- Antes: "uma base de fora antes de `T` numa subclasse não conta, e o link continua único".
- Nota: "desde o passo 5i (RD-319), a busca continua depois da base de fora: um `Mixin` do projeto com o método entra na lista, e o link deixa de ser único".

## 4. Os testes

São 71 em `crates/librarian-ingest/tests/from_session_5i.rs`: 50 de correção e 21 de guarda ou limite.

**Como conferi que falham sem a correção (RD-224)** [verificado]: o mesmo arquivo rodado sobre o código do `c0bb505` dá **50 falhas, exatamente os de correção,** e os 21 de guarda e limite passam (`med/testes-antes.txt`). Com só a RD-317 desligada, falha 1 (`med/testes-sem317.txt`); com só a RD-321 desligada, falham 10 (`med/testes-sem321.txt`).

Os nomes `guard_…` e `limit_…` não falham sem a correção, por definição.

| Caso | RD | Teste (linha) | Falha sem a correção? |
|---|---|---|---|
| `def m` e `m = print`, também por `K.m()` | 300 | `a_method_bound_to_something_else_after_the_def_is_a_gap_by_every_receiver` (122) | sim |
| O mesmo sob `if` e no `try` | 300 | `a_method_that_may_be_bound_again_is_dashed` (130) | sim |
| `m = None` e depois `def m` | 300 | `guard_a_value_before_the_def_changes_nothing` (137) | não |
| `m = None` e depois `if …: def m` | 300 | `a_value_before_a_def_under_a_condition_is_dashed` (142) | sim |
| `@property` com `@m.setter` | 300 | `guard_a_property_with_its_setter_keeps_the_two_defs` (147) | não |
| Os seis embrulhos da lista | 304 | `guard_the_wrappers_of_the_list_keep_the_full_link` (155) | não |
| `m = troca(m)` | 304 | `another_function_over_the_method_is_dashed` (162) | sim |
| `m = property(outra, m)`, `m = lru_cache(outra)(m)` | 304, 1 | `a_wrapper_of_something_else_is_not_a_wrapper_of_the_method` (167) | sim |
| `cache` redefinido, do projeto, e `import *` depois | 304, 2 | `a_wrapper_is_known_by_where_it_comes_from` (174) | sim |
| `self.m = valor`, na classe e acima | 300 | `an_attribute_of_the_object_hides_the_method` (185) | sim |
| O mesmo por tupla, laço ou sob condição | 300 | `an_attribute_written_by_a_tuple_a_loop_or_under_a_condition_hides_it_too` (191) | sim |
| `self.m = cache(self.m)` | 300, 304 | `guard_the_object_s_own_method_under_a_cache_keeps_the_full_link` (198) | não |
| `self.m = property(self.m)` | 304 | `a_property_on_the_object_does_not_run_the_method` (205) | sim |
| `self.m = valor`, por `K.m()`, `cls.m()`, `super().m()` | 300 | `guard_the_class_and_super_do_not_go_through_the_object` (210) | não |
| `self.m = valor`, com `m` sendo `property` | 300 | `guard_a_property_is_not_hidden_by_the_object` (218) | não |
| `self.m: T`, só anotado | 300 | `guard_an_attribute_only_annotated_writes_nothing` (223) | não |
| `m` sendo `cached_property`, `staticmethod`, `classmethod` | 300 | `a_cached_property_…` (228), `a_staticmethod_…` (233), `a_classmethod_is_hidden_by_the_object` (238) | sim, os três |
| `m` sob outro descritor | 300 | `a_method_under_another_descriptor_is_hidden_by_the_object` (243) | sim |
| `cls.m = …`, na classe e acima | 300 | `an_attribute_written_on_the_class_is_dashed_by_every_receiver` (254) | sim |
| O campo anotado: dataclass, base de fora, metaclasse | 305 | `a_field_that_something_may_write_is_dashed` (273) | sim |
| As três formas do `@dataclass` | 300, 305 | `the_three_forms_of_the_dataclass_decorator` (280) | sim |
| Um `dataclass` do projeto | 305 | `a_dataclass_of_the_project_is_any_decorator` (287) | sim |
| O campo com valor ou `default_factory`, por `x.m()` | 300 | `guard_a_field_with_a_value_is_a_gap_on_the_object` (292) | não |
| A filha comum de uma dataclass com o campo | 300 | `a_plain_child_of_a_dataclass_with_the_field` (299) | sim |
| `def m` na filha, com o campo acima | 300 | `a_method_under_a_dataclass_that_has_the_field` (304) | sim |
| `m: ClassVar[T]` | 305 | `guard_a_class_variable_is_no_field` (311) | não |
| `m: InitVar[T]` numa dataclass | 305, 321 | `guard_an_init_var_of_a_dataclass_is_not_written` (320) | não |
| `m: InitVar[T]` com outro decorador, metaclasse, base de fora | 321 | `an_init_var_with_another_decorator_…` (327), `…_a_metaclass_…` (332), `…_a_base_from_outside_is_dashed` (337) | sim, os três |
| `@dataclass(init=False)` sozinha | 305, 317, 321 | `guard_a_dataclass_without_init_writes_nothing` (342) | não |
| A filha comum dela | 321 | `guard_a_plain_child_of_a_dataclass_without_init` (349) | não |
| `@dataclass(init=False)` com base de fora, metaclasse, outro decorador, na classe que anota | 321, ressalva | `a_dataclass_without_init_and_…` (354, 359, 364) | sim, os três |
| O mesmo, na classe do receptor | 321, ressalva | `a_receiver_with_…_over_a_dataclass_without_init_is_dashed` (369, 374, 379) | sim, os três |
| A filha `@dataclass` de uma `@dataclass(init=False)` | 321 | `a_dataclass_under_a_dataclass_without_init_writes_its_field` (384) | sim |
| A dataclass cuja mãe comum só anota | 305, 317, 321 | `guard_a_dataclass_does_not_write_what_a_plain_class_annotates` (389) | não |
| `Generic`, `Protocol`, `ABC` como única base a mais | 305, 1 | `guard_generic_protocol_and_abc_are_no_base_from_outside` (394) | não |
| Só a filha herda de uma classe de fora | 317 | `a_plain_class_annotates_and_only_the_receiver_has_a_base_from_outside` (404) | sim |
| A classe aninhada, nos dois sentidos | 306 | `the_last_class_of_another_one_is_read_by_its_own_body` (411) | sim |
| `m = cache(Base.m)` | 307, caso 1 | `the_method_of_the_base_under_a_wrapper_may_run` (424) | sim |
| `field(init=False)` | 307, caso 2 | `a_field_out_of_the_init_leaves_the_method_of_the_base` (429) | sim |
| `default_factory`, por `K.m()`, `cls.m()`, `super().m()` | 307, caso 4 | `a_field_with_a_factory_leaves_the_method_of_the_base_in_the_class` (434) | sim |
| `def m` e `del m`, com `m` na base | 318 | `a_deleted_method_leaves_the_one_of_the_base` (446) | sim |
| O `del` sob `if`, `try`, `except`; com 0, 1 e 40 alheias | 318, 283, 299 | `a_method_that_may_be_deleted_is_dashed_with_the_one_of_the_base` (455) | sim |
| A `Base` também o apaga sob `if` (as duas linhas da spec) | 318 | `a_base_that_may_delete_its_own_too_goes_on_to_the_next` (469) | sim |
| O `del` e uma subclasse que sobrescreve | 318 | `a_subclass_over_a_deleted_method` (483) | sim |
| O `del` sem `m` na base | 307, 1; 318 | `a_deleted_method_without_another_is_a_gap` (492) | sim |
| O `del`, com o `m` da `Base` trocado | 318 | `the_method_after_the_deleted_one_passes_the_same_check` (497) | sim |
| O `del`, com base de fora antes da `Base` | 318 | `a_base_from_outside_before_the_next_one_is_dashed` (504) | sim |
| O `del`, com uma subclasse misturada | 318, 319 | `a_mixed_subclass_with_another_method_after_the_deleted_one` (510) | sim |
| O `K.m()` com o `m` apagado (fora da spec) | 318 | `limit_by_the_class_s_name_the_deleted_method_stays_in_the_list` (517) | não |
| `def m` sob `if` e `try`; alheias; subclasse | 314 | `a_def_under_a_condition_is_dashed_with_the_one_of_the_base` (527) | sim |
| `def m` sob `if`, sem `m` na base | 314 | `guard_a_def_under_a_condition_without_another_stays_full` (539) | não |
| A corrotina, pela variável e direta | 315 | `a_coroutine_is_not_what_its_return_says` (547) | sim |
| `Y(Fora, Mixin, X)` | 319 | `a_mixin_after_a_base_from_outside_answers` (566) | sim |
| `Y(Mixin2, X)`, com `Mixin2(Fora, Mixin)` | 319 | `a_mixin_that_a_mixin_inherits_after_a_base_from_outside_answers` (571) | sim |
| `Y(G[int], Mixin, X)` | 319 | `a_mixin_after_a_generic_class_answers` (576) | sim |
| `Y(faz(), Mixin, X)` | 319 | `a_mixin_after_a_base_without_a_name_answers` (581) | sim |
| `Y(faz(), X)` | 319 | `a_base_without_a_name_before_the_class_leaves_no_full_link` (586) | sim |
| O `Mixin` que só grava `self.m` | 319 | `a_mixin_that_only_writes_the_attribute_leaves_no_full_link` (591) | sim |
| `Y(Mixin, X)` e `Y(X, Mixin)` | 319 | `guard_a_mixin_before_the_class_answers_and_one_after_it_does_not` (597) | não |
| As quatro variantes que sobram | 319, 1 | `limit_a_class_from_outside_…` (603), `…_written_in_a_function_…` (609), `…_in_the_two_branches_of_an_if_…` (614), `…_made_by_type_…` (619) | não |

## 5. As medições

### 5.1 A previsão

`previsao/previsao-p1.json`, escrita às 01:28:38, antes de compilar qualquer código novo; sha256 `574a22bdca33f161ed64663564af86d39e64b459dcecb180ff1febd5bc5a737b`. Ela diz: nenhuma resposta muda, e as linhas falsas que sobram no fabricado, uma a uma. **Os projetos e o fabricado saíram como previsto.** A previsão não falava dos níveis sintéticos do portão, e um deles mudou (seção 5.4).

### 5.2 As respostas, chamada a chamada, em todos os campos [verificado]

| Conjunto | Chamadas | A P1 inteira | Só a RD-317 | Só a RD-321 |
|---|---|---|---|---|
| Healthchecks | 16.287 | 0 mudam | 0 | 0 |
| Ray tracer | 2.545 | 0 | 0 | 0 |
| Recorte do Polar | 18.203 | 0 | 0 | 0 |
| Polar inteiro | 139.062 | 0 | 0 | 0 |

O fonte do repositório não mudou depois de compilado o binário medido (`exe/depois-v1.exe`).

### 5.3 O projeto fabricado contra o Python [verificado]

Python 3.14.10, com o attrs 26.1.0, o Pydantic 2.14.4 e o SQLAlchemy 2.1.6. Cada caso foi executado, e a resposta comparada com o que rodou.

| Projeto | Casos | Falsas antes | Falsas com a P1 | Cheias certas que caem |
|---|---|---|---|---|
| `controle` | 84 | 202 | 12 | 14 |
| `controle-final` | 34 | 55 | 10 (8 são da seção 7) | 21 |
| `controle-mist` | 63 | 20 | 8 | 0 |
| `controle-del` | 48 | (*) | 0 | 0 |
| `controle-desc` | 4 | 12 | 3 | 0 |

- (*) A tabela do `controle-del` só mostra as respostas com a P1; o antes de cada chamada está em `controle-del/a-off.jsonl`, sem soma.
- **A tabela do `controle` mostra 27, e não 12.** As outras 15 (`a_del_base`, `a_del_base_roda`, `a_del_base_if`) são um erro do script herdado da documentação, que supõe que o alvo é sempre o `K.m`. Conferi os alvos: são o `Base.m`, o que o Python roda.
- **Os três casos da ressalva** (`@dataclass(init=False)` com base de fora, outro decorador e metaclasse) estão no `controle-final`, na classe que anota (`rs_pydantic`, `rs_define`, `rs_meta`) e na do receptor (`rs_r_…`). Nos seis, o Python roda o valor do campo; hoje saem cheias, e com a P1, tracejadas.
- **`iv_attrs` e `si_filha_dc`,** em que o protótipo errava, saem tracejadas.

**As linhas falsas que sobram,** e onde estão nos limites da spec:

| Caso | Chamadas | Limite |
|---|---|---|
| `@troca def m` (`e_decorador`) | 6 | `spec-05i-from-session.md:281`, RD-316 |
| A `property` pela classe (`e_property`, `s_property`, `s_property_b`) | 5 | `:284` |
| A `cached_property` pela classe ou por `super()` (`s_cached_property`, `h_funcprop`) | 6 | `:284` |
| As quatro variantes da classe misturada, duas chamadas cada | 8 | `:274`, RD-319 |
| As três da seção 7 | 8 | **em nenhum** |

**As cheias certas que caem:**

| Caso | Chamadas | Limite |
|---|---|---|
| Um decorador do projeto (`d_do_projeto`, `dataclass_projeto`), uma base de fora ou um decorador que não gravam o campo (`x_attrs_so_anota`, `x_abcmeta`) | 12 | `:294`, RD-305 |
| O `InitVar` e a `init=False` com base de fora, decorador ou metaclasse que não gravam o campo (`iv_fora`, `iv_deco`, `iv_meta`, `si_fora`, `si_deco`, `si_meta`) | 18 | o custo escrito na RD-321 |
| O `def m` sob um `if` que sempre roda (`x_def_condicional`) | 5 | `:295`, RD-314 |

### 5.4 O portão, os testes e o build [verificado]

- **O portão:** saída 0, **APROVADO** contra a `fd3b4e17…`, sem `--previsao` e sem `--gravar-base`, em 771 s. Nenhuma chamada muda de categoria.

| Projeto | Amostra | Corretas | `link_falso` | Candidatos falsos | Ambíguas | Sem candidato | Fora certa | Lacuna acima do limite |
|---|---|---|---|---|---|---|---|---|
| Healthchecks | 171 | 87 | 0 | 15 | 17 | 33 | 19 | 0 |
| Ray tracer | 70 | 52 | 0 | 1 | 1 | 10 | 5 | 1 |
| Recorte do Polar | 180 | 64 | 0 | 14 | 13 | 32 | 43 | 14 |

- **Os níveis sintéticos,** comparados campo a campo com os da linha de base: um só difere, e o portão o registra sem reprovar. É o `x.tarefa_cn()` do `CN-py-religada-objeto`:
  - antes, cheia para o `CnReligada.tarefa_cn` (`tools/precisao/sinteticos/py/pkg/classe_nome.py:107`), que não roda;
  - agora, lacuna `NO_CANDIDATE_IN_PROJECT`, porque a `:110` troca o nome por outra função;
  - foi a RD-300 que a mudou. Na P3, a linha de base gravada vai trazer essa diferença. O campo `atual` da fixture continua com a resposta antiga: não mexi nela.
- **`cargo test --workspace --locked --offline`:** saída 0; 720 passam, 0 falham, 1 ignorado. São os 649 de antes e os 71 novos.
- **O build de release:** saída 0, com os seis crates recompilados e nenhum aviso.
- **Avisos do compilador nos testes:** nenhum. O log tem duas linhas `warning:` do Git, sobre fim de linha, que um teste provoca, como no passo 5h.
- **As 10 baterias de tela não rodaram:** a spec as põe na P3.

### 5.5 O tempo

Só a resolução das chamadas, no medidor, sem a carga:

| Conjunto | Fios | Antes | Com a P1 |
|---|---|---|---|
| Healthchecks | 4 | 2,3 s | 2,6 s |
| Ray tracer | 4 | 0,06 s | 0,07 s |
| Recorte do Polar | 4 | 1,8 s | 1,8 s |
| Polar inteiro | 12 | 35,8 s | 49,6 s e 35,1 s (duas rodadas) |

- **As duas rodadas do Polar inteiro discordam,** e não sei por que a primeira foi mais lenta. A segunda usou a cópia com as três correções possíveis desligadas; as respostas são as mesmas, uma a uma. Sem mais rodadas, não dá para dizer que a P1 custa tempo ali, nem que não custa.
- No Healthchecks, o aumento foi de 13,5 % (2.332 para 2.647 ms), também com uma rodada de cada.
- A carga do Polar inteiro foi de 292 s antes; com a P1, 281 s e 264 s.
- **De onde um aumento viria** [leitura]: a RD-319 tirou o filtro que dispensava o despacho quando só uma classe declara o nome. Agora ele percorre as subclasses também aí.

### 5.6 No fim [verificado]

- **Os quatro hashes da `.studio` original** e a **linha de base** (`fd3b4e17…`) são os da seção 2.
- **As fontes:** `3c6d4bb0…` (251 arquivos) passaram a `dfc1db771c0f1fd954577534f878a1ebc7f0f9dfc54ca9c9205355572367ab85` (252: entrou o `from_session_5i.rs`).

## 6. A tabela "RD → onde entrou", as linhas da P1

| RD | Onde entrou |
|---|---|
| 300 | `resolve.rs:2490` (`ends`), `:2569` (`kept`), `:3339` (a conferência) |
| 304 | `resolve.rs:2477` (`wrapper`: a lista fechada) |
| 304, 1 | `python_types.rs:482` (`wrapper`: o embrulhado é o próprio); teste 167 |
| 304, 2 | `resolve.rs:2458` (`origin`), `python.rs:248` (o `import *`); teste 174 |
| 305 | `resolve.rs:2592` (`field_hides`), `:2623` (`built_outside`); limite `:294` da spec |
| 305, 1 | `resolve.rs:2624` (`Generic`, `Protocol`, `ABC`); teste 394 |
| 305, 2 | limite; nada no código |
| 306 | `resolve.rs:2450` (`class_body`), usada em `:1354` e `:2243` |
| 306, condição | teste 411, os dois sentidos |
| 307 | `resolve.rs:2637` (`may_leave`), `:1357`; testes 424, 429, 434 |
| 307, 1 | `resolve.rs:3368` (a lista vazia dá lacuna); teste 492 |
| 307, 2 | seção 5.2: nenhuma resposta muda |
| 314 | `resolve.rs:2490` e `:2555` (`may_run`); testes 142, 527, 539; limite `:295` da spec |
| 315 | `resolve.rs:1649`; `python_types.rs:887` |
| 315, condição | teste 547, a variável e a direta |
| 316 | limite `:281` da spec; nada no código |
| 317 | `resolve.rs:2592`, a pergunta sobre o receptor; teste 404 |
| 317, condição | seção 5.2: 0 mudanças sozinha |
| 318 | `resolve.rs:2652` (`surely_next`); teste 446 |
| 318, condições | testes 455, 497, 492 |
| 318, com a 283 e a 299 | `resolve.rs:2555`, `v2.rs:525`; testes 455, 469, 483 |
| 318, ajuste pequeno | 17 linhas a mais (`surely_next` e `v2.rs`), além da `ends` e da `may_run`, que a RD-314 também usa. O protótipo tinha cerca de 6 mais 35 |
| 319 | `resolve.rs:2791`, `:2810-2814`; testes 566 a 597 |
| 319, 1 | testes `limit_…` 603 a 619; limite `:274` da spec |
| 319, 2 e 3 | limites; nada no código |
| 321 | `resolve.rs:2592`; testes 327, 332, 337, 384 |
| 321, a ressalva | testes 354, 359, 364, 369, 374, 379 |
| 321, 1 | guardas 320, 342, 349, 389 |
| 321, 2 | seção 5.2: 0 mudanças sozinha; seção 3.2: 2 linhas |

As RD-303, 308 a 313 e 320 não são da P1.

## 7. As três linhas falsas que continuam, sem correção

Nos exemplos, `Base` tem `def m(self)`, e a chamada é `x.m()` num parâmetro `x: R`. As três correções existem só na cópia do medidor (`scripts/correcoes-possiveis.js`) e foram medidas ali. "Tracejada" quer dizer que a cheia some e o `Base.m` fica como candidata.

| | 1. O `__init__` herdado | 2. O slot | 3. A troca na subclasse |
|---|---|---|---|
| O que o Python roda | o valor do campo | erro, ou o valor do campo | o valor da subclasse |
| Hoje e com a P1 | cheia para o `Base.m` | cheia para o `Base.m` | cheia para o `Base.m` |
| Tamanho da correção | cerca de 8 linhas | cerca de 11 linhas | cerca de 4 linhas |
| Mexe no despacho? | não | não | não no corpo dele; passa a chamá-lo de um lugar novo |
| Respostas que mudam nos três projetos | 0 | 0 | 0 |
| No Polar inteiro | 0 | 0 | 0 |
| Casos reais | 0 | 0 | 0 |
| Recomendação | corrigir | corrigir, com o slot escrito à mão | corrigir |

### 7.1 A `@dataclass` no meio do caminho

```python
@dataclass(init=False)
class C(Base):
    m: object
@dataclass
class M(C): pass
class R(M): pass
```

- **De onde nasce:** a última linha da `field_hides` (`resolve.rs:2592`) só pergunta se a classe do receptor é uma `@dataclass` que cria o `__init__`. A `R` não é; quem cria é a `M`, e a `R` o herda.
- **A sua ideia, olhar qual `__init__` roda, inclusive o herdado:** funciona, e é o que eu faria. Procura-se, na ordem de herança do receptor, a primeira `@dataclass` que cria o `__init__`; se a classe que anota o campo está acima dela, tracejada. Os limites dela:
  - **O `__init__` escrito à mão no meio.** Se ele chama `super().__init__(…)`, roda o valor; se não chama, roda o `Base.m`. A versão que medi não lê o corpo do `__init__`: dá tracejada nos dois, e no segundo perde uma cheia certa. Ler o corpo custaria mais e não decidiria o `super()` sob condição.
  - **Um decorador desconhecido no meio,** como o `dataclass` do Pydantic, também roda o valor. A correção o inclui.
  - Uma `@dataclass` irmã, que não herda da `C`, continua cheia, e está certo.
- **Casos reais:** nenhum `@dataclass(init=False)` no Healthchecks, no recorte nem no Polar inteiro.

### 7.2 O slot com o nome do método

```python
@dataclass(init=False, slots=True)
class R(Base):
    m: object          # x.m() dá AttributeError

@dataclass(slots=True)
class R(Base):         # o m da Base é uma property
    m: object          # x.m() roda o valor do campo
```

- **De onde nasce:** o `slots=True` faz o Python criar um descritor `m` na própria classe, que esconde o `Base.m`. A `ends` (`resolve.rs:2490`) não sabe disso e segue para a base. A `field_hides` ainda dispensa os dois casos: o `init=False`, pela `dataclass` (`:2613`), e a `property`.
- **O segundo exemplo é o que contradiz a spec** (seção 1). Acontece também com a classe de slots no meio da herança.
- **A correção:** ler o `slots` do decorador e perguntar por ele antes das duas dispensas.
- **O que ela não cobre:** o `__slots__ = ("m",)` escrito à mão, que dá o mesmo erro, com e sem a anotação. Faria sentido entrar junto; não escrevi nem medi essa parte.
- **Casos reais:** o Polar inteiro tem 1.374 `@dataclass(slots=True)`, o recorte 5 e o Healthchecks 0. Nenhuma tem um campo com o nome de um método da base. À mão, são 4 `__slots__` no Polar inteiro e 0 no Healthchecks, também sem esse nome.

### 7.3 A classe só anota, e a subclasse troca

```python
class R(Base):
    m: object
class S(R):
    m = lambda *a: "valor"     # chega um S em x: R
```

- **Por que o despacho não vê a troca:** porque ninguém pergunta a ele.
  1. A busca do 2.4b acha o nome `m` escrito na `R`, sem método, e responde "não decido" (`resolve.rs:2434`).
  2. O despacho só é chamado quando a busca acha um método (`:2745`) ou o que nunca roda (`:2752`). Aqui não é chamado.
  3. Depois, a ligação pelo tipo (`own_class`, `:3446`) vê que só o `Base.m` tem esse nome e que a `Base` está acima da `R`, e dá a linha cheia.
  4. A conferência da P1 olha da `R` para cima, e não para as subclasses.
- **A correção:** na conferência, antes de manter a cheia, perguntar ao despacho que já existe. A resposta vira tracejada com o motivo `DISPATCH_BODIES`.
- **O cuidado:** o meu primeiro rascunho mudou uma resposta real, em `polar/models/order_item.py:84`. Nela, o método ligado está só numa subclasse do tipo escrito. Com a condição de que a classe do alvo esteja na herança do receptor, voltou a 0.
- **Casos reais:** uma só classe apenas anota nomes de métodos da base, `polar/checkout/guard.py:8` (`product` e `product_price`), sob `TYPE_CHECKING`, que nunca roda. Nenhuma subclasse dela troca o nome.

### 7.4 O que a contagem dos casos reais não pega

Contei pela árvore do Python: Healthchecks (657 arquivos, 649 classes), recorte (269, 770) e Polar inteiro (2.444, 7.573). Ficam de fora:

- o `dataclass` com apelido ou guardado numa variável;
- a classe feita por `type(…)` ou com a base numa expressão;
- o nome gravado por `setattr`;
- os métodos das bases que vêm de fora do projeto;
- as classes homônimas, que a contagem junta.

### 7.5 A recomendação

Corrigir as três, com o `__slots__` escrito à mão, numa parada pequena com commit próprio, depois deste e antes da P2. São cerca de 25 linhas, fora o `__slots__`, e a linha cheia falsa é o erro mais grave do projeto. A alternativa é escrevê-las como limites na spec, porque não há caso real. Qualquer das duas pede uma RD sua.

**A resposta do usuário (25/12/2026):** corrigir as três, na P1b, com commit próprio, depois deste e antes da P2 (RD-322).

## 8. O que o método não pega

**A regra não vê:**

- `setattr`, `K.m = …` fora da classe, `del self.m` e `self.__class__.m = …`;
- o nome ligado por `:=` no corpo da classe (corrigido na P1b, em 25/12/2026: a regra o vê, e sai lacuna; o que ela não vê é o que o valor lê, em `m := f(m)`);
- `_orig = m; m = f(_orig)`: sai lacuna, embora o método possa rodar.

**Ela é mais fraca do que poderia:**

- `cls.m()` pode cair para tracejada quando uma subclasse grava `self.m = …`, embora pela classe a troca não conte;
- a `@dataclass` com um `__init__` escrito à mão é tratada como se criasse o dela;
- um `for m in …` no corpo da classe conta como troca certa, mesmo que o laço não rode.

**A medição não mostra:** 0 mudanças quer dizer que os projetos não têm esses casos, e não que a correção acerta em código real. Só o projeto fabricado e os testes a exercitam.

## 9. O que você valida

| Onde | O que deve aparecer | O que significa |
|---|---|---|
| `docs/plano/decisoes.md:3819` | a RD-321, com o seu texto | a decisão está registrada antes do código |
| `docs/plano/spec-05i-from-session.md:56-74` | o item 1.2 com a filha `@dataclass` e a ressalva | a spec diz o que a RD-321 decidiu |
| `resolve.rs:3339` | a conferência na saída do `resolve` | a cheia só fica se o nome ainda é aquele método |
| `resolve.rs:2592` | a `field_hides` | as RD-305, 317 e 321 estão num lugar só |
| `resolve.rs:2791` | o `dispatch`, com `Base::Outside(_) => continue` (`:2810`) | a busca passa da base de fora |
| `tools/precisao/fixtures/niveis.json:283` e a seção 5.4 | a cheia falsa conhecida, agora lacuna | aceita a única resposta que mudou, num caso sintético |
| Os três textos da seção 3.3 | o antes e o depois | inclusive a frase que acrescentei no primeiro |
| `tests/from_session_5i.rs:517` | o limite do `K.m()` com o `m` apagado | aceita-o como limite, ou não |
| A seção 7 | as três linhas falsas | corrigir numa parada pequena, ou escrever como limite |

## 10. A mensagem de commit proposta

```
ingest: passo 5i, P1, as linhas cheias falsas possiveis

Uma conferencia na saida do resolve: a linha cheia de Python so fica se o
nome ainda e aquele metodo, no corpo da classe e no objeto. Cobre a troca do
nome, o embrulho, o campo anotado, a classe aninhada, o del, o def sob
condicao, a corrotina e a classe misturada (RD-300, RD-304 a RD-307, RD-314,
RD-315, RD-317 a RD-319 e RD-321).

Nenhuma resposta muda nos tres projetos nem no Polar inteiro. Nos niveis
sinteticos do portao, some o link falso conhecido desde o 2.4d-0
(CN-py-religada-objeto). 71 testes novos. O portao de precisao aprovado
contra a fd3b4e17, sem previsao.
```
