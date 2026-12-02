# Passo 4b, Parada 2: o código e a medição

**Data:** 02/12/2026. **Base:** `main` em `904ce90`, com as decisões da Parada 1 (D1 a D7, validadas) e as desta parada (D8, D9, D10, validadas no chat). Spec: [spec-04b](../../plano/spec-04b-tipo-escrito.md). Previsão: [parada-1.md](parada-1.md).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Medições sobre runs gerados numa cópia da `.studio` (`%TEMP%\librarian-precisao-I9PKZj`), por um medidor de rascunho sobre uma cópia das crates com o código desta parada ([dados/parada-2/medir-main.rs](dados/parada-2/medir-main.rs), mais dois métodos de leitura só na cópia: [a1.js](dados/parada-2/a1.js), [d5dbg.js](dados/parada-2/d5dbg.js)). Nada foi commitado.

## 0. Resumo

- **Os seis padrões (P1 a P6) estão no código, só para o Rust, e cada nome de tipo é lido pelo escopo do arquivo onde está escrito (D8).** O Healthchecks sai com **0** mudanças (condição 5).
- **Ray tracer: 73 ligações passam de tracejada a linha cheia**, todas conferidas contra o índice SCIP do gabarito (73 de 73). A previsão era 74: a diferença é `src/world.rs:35`, aceita por você (seção 3).
- **As 18 (a) de tipo escrito saem linha cheia, `type`, com o alvo certo; as 8 inferidas continuam tracejadas** (seção 2).
- **O motivo `RECEIVER_TYPE_NOT_WRITTEN` (D5 B, D10 A):** 34 tracejadas no Healthchecks e 5 no ray tracer; das 8 inferidas, recebem PH-2, PH-28, PH-33 e PH-40 (seção 4).
- **Portão com `--previsao tools/precisao/previsao-passo-04b.json`: saída 0, APROVADO**, mudaram exatamente as 8 previstas, `link_falso` 0 (seção 5).
- **`cargo test --workspace --locked`: 557 passam, 0 falham, 1 ignorado** (eram 547; entram os 10 de `tests/tipo_escrito_4b.rs`). **Dois testes antigos mudaram de resposta esperada**, e peço a sua validação (seção 6).
- **Baterias:** seção 7.

## 1. O que mudou em cada crate (RD-91) [verificado: `git diff --stat`]

- **`librarian-ingest`** (só ele):
  - `src/resolve.rs` (+329):
    - os fatos novos (`CallFacts.rust_paths`, `rust_structs`, `generic_returns`, `operator_receivers`, `:83-94`) e os tipos (`WrittenType`, `PathStep`, `RustPath`, `FieldType`, `RustStruct`, `TypeAt`, `PathType`, `:99-162`);
    - o tipo pelo caminho (`path_types`, `rust_type_at`, `path_type`, `methods_of_type`, `impl_type`, `scoped_return`, `:787-958`), chamado por `receiver_types` quando nada mais deu tipo (`:767`, `:778`);
    - o P4 (`:2458-2464`, `impl_args` e `literal` em `:2497-2507`);
    - o P5 (`binding_return`, `:1226-1236`; `binding_targets`, `:1260-1268`);
    - o motivo (`receiver_type_not_written`, `:963`; `implements_operator`, `:933`).
  - `src/extractors/rust.rs` (+320), só os fatos do arquivo, nunca as ocorrências:
    - o caminho do receptor (`path_of`, `:1087`) e o tipo escrito de parâmetros, `let` anotados e `self` (`written_type`, `:654`; os genéricos do `impl` e da função, `generic_names`, `:640`);
    - os campos de cada struct (`Shapes.structs`, `:544`; `field_type`, `:671`) e os argumentos genéricos (`type_args`, `:684`);
    - os retornos genéricos (`Returns`);
    - os padrões que ligam um nome de novo (`unbind`, `:1072`: `for`, closure, `match`, `if let`; `:1416-1435`);
    - `let x = r.m(..)` (`:1571`);
    - o operador do receptor (`operator`, `:710`; `:1479`).
  - `src/graph/v2.rs` (+11): o motivo (`:526`).
  - `tests/tipo_escrito_4b.rs` (novo, 10 testes).
  - `tests/resolve.rs` e `tests/resolve_forma.rs`: duas respostas esperadas (seção 6).
- **`librarian-core`, `librarian-graph-engine`, `librarian-evidence`, `librarian-llm-engine`, `librarian-studio`:** não mudaram. O catálogo não muda: o identificador já estava lá (`catalog.rs:72`).
- **`tools/precisao/previsao-passo-04b.json`** (novo, D7).
- **O formato gravado não muda:** os runs dão o mesmo `graph_sha256` (Healthchecks `9c57d735…`, ray tracer `fde886be…`), e o portão confere as editions antigas (iguais).

## 2. As 18 escritas e as 8 inferidas, medidas (condição 4) [verificado]

Todas as 18 de tipo escrito saem `resolution: type`, certeza `full`, `basis: type`:

| Fixture | Chamada | Alvo |
|---|---|---|
| PH-30 | `src/camera.rs:215` | `impl Equivalence<f64> for f64::equivalent` |
| RT-29, PH-32 | `src/color.rs:35` | idem |
| RT-26 | `src/color.rs:36` | idem |
| RT-10, PH-39 | `src/cone.rs:34` | idem |
| PH-31 | `src/matrix.rs:215` | idem |
| PH-27 | `src/matrix.rs:226` | idem |
| PH-29 | `src/matrix.rs:231` | idem |
| PH-38 | `src/matrix.rs:239` | idem |
| PH-25 | `src/matrix.rs:249` | idem |
| PH-23 | `src/matrix.rs:252` | idem |
| PH-35 | `src/matrix.rs:253` | idem |
| RT-60, PH-37 | `src/tuple.rs:26` | idem |
| PH-36 | `src/world.rs:75` | idem |
| PH-26 | `src/matrix.rs:504` | `impl Matrix<4>::submatrix` |
| RT-21 | `src/world.rs:112` | `impl Intersections::hit` |
| RT-17 | `src/world.rs:66` | `impl Intersectable for Object::material` |
| RT-18 | `src/world.rs:71` | idem |
| RT-20 | `src/world.rs:89` | idem |

As 8 inferidas continuam tracejadas: HC-109, HC-108 e HC-59 com `SAME_NAME_CANDIDATES`; PH-2, PH-28, PH-33 e PH-40 com `RECEIVER_TYPE_NOT_WRITTEN`; RT-19 com `SAME_NAME_CANDIDATES` (D10).

## 3. A população: o medido contra o previsto [verificado]

| | Previsto (Parada 1) | Medido |
|---|---:|---:|
| Healthchecks, tracejada → cheia | 0 | **0** |
| Ray tracer, tracejada → cheia | 74 | **73** |
| Outras mudanças de certeza (lacuna, linha cheia para fora) | 0 | **0** |
| Conferem com o índice SCIP | 74 de 74 | **73 de 73** |

**Antes → depois, no ray tracer:** `trait` com 8 → `type` 49; `unique` → `type` 18; `homonym` com 2 → `type` 3; `type` com 2 ou 3 → `type` 3. Lista completa em [dados/parada-2/mudancas-rt.json](dados/parada-2/mudancas-rt.json); a régua, em [dados/parada-2/scip-check.json](dados/parada-2/scip-check.json).

**A diferença, uma só:** `src/world.rs:35`, `object.transform().inverse()`. O `object` vem de `for (i, object) in self.objects.iter().enumerate()`, e o código toma como raiz só um parâmetro, um `let` anotado ou `self`. O tipo do elemento passa pelo `Vec` e pelo iterador da `std`, como no PH-40. Aceita por você; a previsão do portão não muda.

**Por que a população do portão muda em 37, e não em 73** [verificado: o critério de `tools/precisao/lib.js`, `pool`, aplicado às 73]: a população do portão é só `nome.campo.m(..)` fora de código de teste e fora de `self.m(..)`. Das 73, 37 estão nela (`type` 89 → 126; `unique` 58 → 43; `homonym` 35 → 13); 31 ficam de fora pelo receptor (índice, parênteses ou chamada no meio: `self.data[i][j]`, `(…).equivalent`, `r.transforma().inversa()`), e 5 por estarem em código de teste (pelo caminho ou pelo nome do dono). Não é só produção.

**O escopo (D8) não mudou nenhuma outra das 74:** as outras 73 são as da previsão, chamada a chamada.

**Usos e percurso** [verificado no portão]: a invariante do `used_by` sai com 0 exceções nos dois projetos. No ray tracer, os links na ida passam de 868 para 717, porque os homônimos de 8 viram um alvo só. Das 73, 55 eram homônimas (ponta não seguida) e passam a ser seguidas; 18 eram `unique` (já seguidas até o passo 7, RD-129) e continuam.

## 4. O motivo `RECEIVER_TYPE_NOT_WRITTEN` (D5 B, D10 A) [verificado]

Entra só nas tracejadas com várias candidatas cujo receptor nenhuma regra tipa. O `unique` continua com `SINGLE_SAME_NAME_CANDIDATE`.

| Projeto | Por chamada de fora ou sem candidata | Por operador que o projeto não implementa | Total |
|---|---:|---:|---:|
| Healthchecks | 34 | 0 | **34** |
| Ray tracer | 2 | 3 | **5** |

- **Healthchecks**, exemplos: `t.render(Context())` (`hc/front/tests/test_asciitable_tag.py:29`, `t = Template(…)`); `check.to_dict(…)` (`hc/api/views.py:585`, o PH-2, `check = get_object_or_404(…)`); `c.close()` (`hc/lib/curl.py:204`, `c = pycurl.Curl()`).
- **Ray tracer:**
  - por operador: `(x.floor() % 2.).equivalent(0.)` (`patterns.rs:177`), PH-28 (`patterns.rs:230`) e PH-33 (`patterns.rs:256`); o `%` não tem `impl ops::Rem` no projeto;
  - por chamada: `containers.last().unwrap().material()` (`intersection.rs:84`, o PH-40, e `:99`).
- **Ficam com `SAME_NAME_CANDIDATES` pela D10:** RT-19 (`cylinder.rs:59`, `let a = … + …`) e `cone.rs:69-70`, porque o projeto implementa `ops::Add` e `ops::Sub` para `Tuple` e `Color`.
- **Nenhuma das 39 tem tipo escrito no projeto** [leitura: cada ligação é do Django, da biblioteca padrão, do `pycurl` ou do `json`; os operadores são `%` sobre `f64`]. Lista: [dados/parada-2/motivo-receiver-type-not-written.json](dados/parada-2/motivo-receiver-type-not-written.json).
- **Como o operador é julgado:** um `impl` cujo trait tem o nome do operador conta como "o projeto implementa", a não ser que o escopo do seu arquivo diga que o nome é um trait do projeto. Na dúvida, conta (`resolve.rs:933`).

**O A1 (condição 3)** [verificado: [dados/parada-2/a1.json](dados/parada-2/a1.json)]: linhas cheias cujo tipo do receptor vem do retorno pelo 2.3c, com a chamada que liga a variável `unique` ou com homônimos. **Healthchecks: 5 de 16. Ray tracer: 0 de 201.** Os dois números vão para a pergunta do PLANO.

## 5. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --previsao tools/precisao/previsao-passo-04b.json`:
- Binário compilado agora; **fontes `6b761a46…` (245 arquivos)**.
- **Saída 0, APROVADO.** Amostra: Python 89 / 0 / 16 / 15 / 40 / 11, igual; Rust **52 (+8)** / 0 / 1 / **2 (−8)** / 10 / 5.
- **Mudaram de categoria exatamente as 8 previstas**, de `ambigua` para `correta`: RT-10, RT-17, RT-18, RT-20, RT-21, RT-26, RT-29, RT-60.
- Níveis, fatos e editions iguais à linha de base. A invariante do `used_by`, 0 exceções nos dois projetos.
- Amostra de usos: UB-16 ganha um uso ligado certo (`camera.rs:285`); UB-25 cai de 8 possíveis falsos para 2.
- `.studio` original inalterada (Healthchecks `d99590190279…`, ray tracer `44c30cc5b50d…`).

A linha de base **não** foi regravada: isso fica para o fechamento, com a sua aprovação.

## 6. Os testes [verificado]

`cargo test --workspace --locked --no-fail-fast`: **557 passam, 0 falham, 1 ignorado.**

**Os 10 novos** (`crates/librarian-ingest/tests/tipo_escrito_4b.rs`), um projeto sintético em Rust mais um arquivo Python:
- P1+P2 (campo de outro arquivo, `f64` com trait do projeto);
- P3 (elemento de array);
- P4 (argumento literal; e o `impl<const D: usize> Matriz<D>`, que cabe em qualquer um);
- P5 (`let xs = mundo.intersecta(r)`; e com `unique`, que não dá tipo);
- P6 (retorno no caminho; e com dois impls de `sub`, que para);
- o escopo (D8): um `Tupla` de outra crate (`use outra::Tupla;`) não é o do projeto;
- um campo de tipo genérico (`inner: Item`, com `Item` parâmetro da struct e também nome de uma struct do projeto) não é lido;
- o limite que fica (D8): dois `Ponto` do projeto em módulos diferentes deixam a chamada tracejada entre os dois, nunca uma linha cheia falsa;
- o limite do P1: `x.floor()` com `impl Arredonda for f64` liga ao do projeto, embora o Rust rode o `f64::floor`; escrito no teste;
- o motivo (D5, D10): `%` e chamada sem candidata dão `RECEIVER_TYPE_NOT_WRITTEN`; `(para - de).normaliza()` com `impl ops::Sub for Tupla` dá `SAME_NAME_CANDIDATES`; no Python, `json.loads` dá o motivo e um parâmetro não.

**O teste do escopo pegou um erro**, corrigido antes da medição final. O P1 aceitava um tipo de fora sempre que algum `impl` do projeto tinha um tipo com o mesmo nome, e o `Tupla` de outra crate saía ligado ao `Tupla` do projeto. Agora um nome de fora só vale se nenhum tipo do projeto tiver esse nome (`path_types`, `resolve.rs:787`).

**Dois testes antigos mudaram de resposta esperada; peço a sua validação:**
1. **`tests/resolve.rs`, `n_generic`, `m.det()` com `m: &M<3>`:** era o teste da A-muda 9 que a RD-127 deixou com o limite escrito ("os argumentos genéricos não são comparados"; os dois impls como tracejada). Com o P4, a resposta é a certa: `type`, `impl M<3>::det`, linha cheia. As duas asserções e o comentário foram atualizados.
2. **`tests/resolve_forma.rs`, `n_trait_externo`, `x.len()` com `x: f64` e `impl Quase for f64`:** era `unique` para `impl Groups::len`, um método próprio de `Groups`, que nunca roda num `f64`.
   - A regra do 2.2 não descartava nada para um tipo de fora que o projeto estende com um trait.
   - Com o P1, o `f64` é lido e `Groups::len` não cabe nele: a chamada **sai para fora pelo tipo**, uma linha cheia para fora.
   - É a única mudança desse tipo, e só no teste sintético: nos dois projetos medidos, 0 [verificado na medição da seção 3].

## 7. As baterias

**As 10, uma rodada isolada cada** (`node tools/precisao/telas.js --so <nome>`), sobre o código desta parada [verificado]: **945 verificações passam, 0 falham**, como no passo 4, e nenhuma nova tentativa por CDN.

| Bateria | Verificações |
|---|---:|
| 2.1 | 51 |
| 2.2 | 56 |
| 2.3 | 84 |
| 2.3b | 102 |
| 2.4a | 88 |
| 2.4c | 193 |
| 2.4d-0 | 240 |
| 2.4d | 71 |
| g3 | 14 |
| tela-estado | 46 (1 linha "pulada", como antes) |

Nenhuma expectativa de bateria precisou mudar: as baterias abrem projetos e chamadas que os padrões não alcançam [leitura, pelo resultado].

**O que muda na tela (condição 7)** [leitura]:
- **Texto:** 39 tracejadas trocam o motivo de `SAME_NAME_CANDIDATES` para `RECEIVER_TYPE_NOT_WRITTEN`, que a página já traduz (`index.html:5634`).
- **Percurso:** no ray tracer, 55 homônimas viram linha cheia e passam a ser seguidas; o "o que chama?" e o "quem usa?" dessas chamadas mostram um alvo só, e o percurso vai mais longe a partir delas.

## 8. Para o fechamento (não feito)

- A linha de base regravada, com a sua aprovação.
- RD-132 a RD-143 em `decisoes.md`:
  - RD-132 e RD-133, as ideias do chat;
  - RD-134 a RD-140, as D1 a D7;
  - RD-141 e RD-142, as D8 e D9;
  - RD-143, a D10.
- `00-estado.md` (o CI do passo 4 e o passo 4b), a spec-04 (item 6, `:514` → `:515`), a spec-04b (item 3, a D5), o PLANO (a pergunta do A1, com os números da seção 4, junto da opção C, do limite do receptor e da D9; as RD-132 e RD-133).
- Antes do commit, o texto das RD-132 a RD-143 para você.
