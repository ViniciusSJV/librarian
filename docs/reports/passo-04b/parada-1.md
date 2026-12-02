# Passo 4b, Parada 1: a separação e a previsão

**Data:** 02/12/2026. **Base:** `main` em `904ce90` (passo 4 fechado; CI verde no run `46896473206`). **Só leitura:** nenhum arquivo de `crates/`, `tools/` ou das fixtures mudou; a linha de base não foi regravada. Spec: [spec-04b](../../plano/spec-04b-tipo-escrito.md).

**Como foi medido.**
- **A resposta de hoje** de cada chamada saiu de runs novos, gerados pelo binário de release de `904ce90` numa cópia da `.studio` (`%TEMP%\librarian-precisao-I9PKZj`), lidos por um medidor de rascunho ([dados/medir-main.rs](dados/medir-main.rs)) compilado sobre uma cópia das crates no scratchpad. A cópia só ganhou um método de leitura ([dados/patch-diagnostico.js](dados/patch-diagnostico.js)).
- **A previsão** saiu de um **protótipo dos padrões**, escrito na mesma cópia das crates, nunca em `crates/`. O diff do protótipo contra o código de hoje está em [dados/resolve.rs.diff](dados/resolve.rs.diff) e [dados/rust.rs.diff](dados/rust.rs.diff). O mesmo medidor rodou antes e depois, e as respostas foram comparadas chamada a chamada ([dados/diff.js](dados/diff.js)). Depois, o **portão inteiro** rodou com o binário do protótipo (`--bin`), sobre outra cópia da `.studio`.
- **Os números da previsão são exatos para o protótipo.** O código da Parada 2 pode diferir dele, e o relatório da Parada 2 compara o medido com o previsto.
- **A `.studio` original não mudou:** hash de cada arquivo antes de começar e no fim (seção 8).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Os caminhos do ray tracer são relativos a `C:\Users\beatl\Documents\Projetos\renderer` (`e38254b`); os do Healthchecks, a `C:\Users\beatl\Documents\Projetos\pilotos\healthchecks` (`6c05a7a`).

## 0. Resumo para decidir

- **As 26 continuam tracejadas hoje, pelo mesmo motivo e na mesma forma do passo 0** (seção 1). O passo 4 não as tocou: nenhuma é `unique`.
- **Separação (seção 2): 18 com o tipo escrito, todas do ray tracer; 8 com o tipo só inferido** (as 4 do Healthchecks, pelo ORM do Django, e 4 do ray tracer, por operador aritmético ou pela `std`).
- **Seis padrões de leitura**, todos do Rust (seção 3). No Python não entra nenhum, porque as 4 do Healthchecks são inferidas.
- **A previsão na população (seção 4):** no Healthchecks, **0** mudanças. No ray tracer, **74 ligações passam de tracejada a linha cheia**, e mais nada muda de certeza (nenhuma lacuna, nenhuma linha cheia para fora). Nos usos, 74 possíveis viram ligados e 350 possíveis falsos somem. Fatos e níveis ficam iguais. O grafo e a edition saem idênticos, byte a byte.
- **Conferência:** as 74 contra o índice SCIP do gabarito (só como régua): **74 de 74 com o mesmo alvo**. Uma amostra sorteada de 21, fora da verdade validada, conferida pela leitura do código: **21 de 21 certas** (seção 5).
- **Portão (seção 6):** mudam 8 chamadas da amostra, todas do ray tracer, de `ambigua` para `correta`; `link_falso` fica 0. Com o protótipo e o arquivo de previsão proposto, o portão aprova.
- **`RECEIVER_TYPE_NOT_WRITTEN` está no catálogo:** `crates/librarian-core/src/catalog.rs:72` (seção 7). Não é versão nova.
- **Portão sobre o código de hoje: saída 0, APROVADO, igual à base** (seção 8).
- **Há 7 decisões suas** (seção 10). A mais delicada é a D5: em que chamadas entra o motivo novo, porque a frase do catálogo afirma "não está escrito", e a regra só sabe dizer "não li".

## 1. As 26 sobre o código de hoje (item 1) [verificado]

**Como medi.** Cada chamada da tabela do passo 0 ([tracejadas.md](../passo-00/dados/tracejadas.md)) foi achada no run novo pelo arquivo, pela linha e pelo começo do texto ([dados/as26.js](dados/as26.js)). Para as 12 que estão na amostra do portão, a resposta de `/api/calls` foi lida também no `resultado.json` do portão da seção 8. As 14 `PH-*` são pares da amostra de usos, que o portão não lê (`amostra-usos.json`, campo `nota`).

**Todas as 26 continuam tracejadas pelo motivo (a).** A resposta de cada uma é `homonym`, certeza `dashed`, motivo `SAME_NAME_CANDIDATES` (`crates/librarian-ingest/src/graph/v2.rs:526-527`). O número de candidatas é o mesmo do passo 0 em todas.

| Por dentro da regra | Chamadas | Por que sai `homonym` |
|---|---|---|
| `Linked(Trait, 8)`: as 8 candidatas são de um trait só | as 16 `x.equivalent(..)` e as 4 `.material()` | `resolve.rs:2165-2167` liga as 8 implementações; com mais de um alvo, a resposta vira `homonym` (`v2.rs:506`) |
| `Linked(Type, 2)`: o tipo escrito acha dois impls | PH-26 (`mat4.submatrix`) | O tipo do receptor é lido sem o argumento genérico: `Matrix<4>` vira `Matrix` (`extractors/rust.rs:584-592`, `type_name`), e `impl Matrix<4>` e `impl Matrix<3>` cabem (`resolve.rs:2150-2153`) |
| `Homonym` com 2 ou 4 | HC-59, PH-2, RT-21 | Nada decide (`resolve.rs:2180`) |
| `Homonym` com 1 candidata | HC-109, HC-108 | Há 2 `check_token`/`ping`; a forma da chamada admite 1, mas a regra só fecha `unique` com uma candidata no total (`resolve.rs:2091`) |

**Nenhuma mudou de forma ou de categoria.** No portão, as 12 da amostra estão em `ambigua` hoje, e antes do passo 4 também (`categoria_antes_do_passo4`). O RD-121 só alcança o `unique`, e nenhuma das 26 é `unique`.

## 2. A separação, uma a uma (item 2)

**Critério.** "Escrito" quer dizer que o tipo do receptor sai de declarações do projeto lidas em sequência: uma anotação, um parâmetro tipado, o tipo do `impl` para `self`, o tipo declarado de um campo de struct, o elemento de um array declarado, o retorno declarado de um método (achado pelo tipo, não pelo nome). "Inferido" quer dizer que algum passo depende do que a régua deduz: a assinatura de algo de fora do projeto (a `std`, o Django), um operador, ou o plugin do mypy para o Django. Uma variável reatribuída não pesa no Rust, onde a variável não muda de tipo; um `let` novo com o mesmo nome é outra variável, e o extrator já troca o tipo (`extractors/rust.rs:876-890`).

### 2.1 Tipo escrito: 18, todas do ray tracer [verificado: lido no código]

| Fixture | Chamada | De onde vem o tipo, passo a passo | Alvo (a verdade) |
|---|---|---|---|
| PH-30 | `src/camera.rs:215` `self.field_of_view.equivalent(..)` | `self` no `impl Equivalence<Camera> for Camera` (`camera.rs:210`) → campo `field_of_view: f64` (`camera.rs:28`) | `impl Equivalence<f64> for f64::equivalent` (`equivalent.rs:11-12`) |
| RT-29, PH-32 | `src/color.rs:35` `self.red.equivalent(..)` | `self` no `impl Equivalence<Color> for Color` (`color.rs:33`) → `red: f64` (`color.rs:6`) | idem |
| RT-26 | `src/color.rs:36` `self.green.equivalent(..)` | idem → `green: f64` (`color.rs:7`) | idem |
| RT-60, PH-37 | `src/tuple.rs:26` `self.w.equivalent(0.0)` | `self` no `impl Tuple` (`tuple.rs:12`) → `w: f64` (`tuple.rs:9`) | idem |
| RT-10, PH-39 | `src/cone.rs:34` `ray.direction.y.equivalent(0.)` | parâmetro `ray: Ray` (`cone.rs:33`) → `direction: Tuple` (`ray.rs:7`) → `y: f64` (`tuple.rs:7`) | idem |
| PH-31 | `src/matrix.rs:215` `self.data[1][1].equivalent(..)` | `self` no `impl Equivalence<Matrix<2>> for Matrix<2>` (`matrix.rs:209`) → `data: [[f64; D]; D]` (`matrix.rs:8`) → elemento → elemento: `f64` | idem |
| PH-27 | `src/matrix.rs:226` | idem, no `impl … for Matrix<3>` (`matrix.rs:219`) | idem |
| PH-29 | `src/matrix.rs:231` | idem (`matrix.rs:219`) | idem |
| PH-38 | `src/matrix.rs:239` | idem, no `impl … for Matrix<4>` (`matrix.rs:235`) | idem |
| PH-25 | `src/matrix.rs:249` | idem (`matrix.rs:235`) | idem |
| PH-23 | `src/matrix.rs:252` | idem | idem |
| PH-35 | `src/matrix.rs:253` | idem | idem |
| PH-26 | `src/matrix.rs:504` `mat4.submatrix(2, 1)` | `let mat4: Matrix<4> = …` (`matrix.rs:497`): a anotação escreve o `<4>` | `impl Matrix<4>::submatrix` (`matrix.rs:91`) |
| RT-21 | `src/world.rs:112` `xs.hit()` | `let xs = self.intersect_world(ray);` (`world.rs:111`); `intersect_world` achado por `self` (`World`), com `-> Intersections` escrito (`world.rs:28`) | `impl Intersections::hit` (`intersection.rs:119`) |
| RT-17 | `src/world.rs:66` `comps.object.material()` | parâmetro `comps: Computations` (`world.rs:65`) → `object: Object` (`intersection.rs:9`) | `impl Intersectable for Object::material` (`object.rs:113`) |
| RT-18 | `src/world.rs:71` | idem (`world.rs:65`) | idem |
| RT-20 | `src/world.rs:89` | parâmetro `comps: Computations` (`world.rs:74`) → `object: Object` | idem |
| PH-36 | `src/world.rs:75` `(comps.object.material().transparency).equivalent(0.)` | `comps: Computations` (`world.rs:74`) → `object: Object` (`intersection.rs:9`) → `material()` de `impl Intersectable for Object`, com `-> Material` (`object.rs:113`) → `transparency: f64` (`materials.rs:15`) | `impl Equivalence<f64> for f64::equivalent` |

**Duas observações [leitura].**
- **PH-36 é a mais longa:** quatro passos, todos escritos.
- **A verdade de 7 delas é um par** ("não pode rodar" outra candidata, `amostra-usos.json`). O alvo da coluna é o do índice SCIP; a verdade validada só diz que a candidata do par não roda, e com a linha cheia para o `f64` o par some, como ela pede.

### 2.2 Tipo só inferido: 8 [verificado: lido; a régua, no passo 0]

| Fixture | Chamada | Por que a regra não tem onde ler |
|---|---|---|
| HC-109 | `hc/accounts/backends.py:38` `profile.check_token(token)` | `profiles = Profile.objects.select_related("user")` e `profile = profiles.get(…)` (`backends.py:33-34`). O `Profile` está escrito, mas o tipo de `get` vem do `Manager` genérico dos stubs do Django; o mypy deduz `Profile` por eles |
| HC-108 | `hc/api/management/commands/smtpd.py:91` `check.ping(` | `check = Check.objects.get(…)` (`smtpd.py:61` e `:70`): idem, pelo `Manager.get` do Django |
| PH-2 | `hc/api/views.py:585` `check.to_dict(…)` | `check = get_object_or_404(Check, code=code)` (`views.py:565`): o retorno vem da assinatura genérica do Django (`klass: type[_T]` → `_T`), que o código do projeto não escreve |
| HC-59 | `hc/accounts/models.py:626` `self.user.profile.can_accept(…)` | `user = models.ForeignKey(User, …)` (`models.py:613`), e `.profile` é o acesso reverso que o Django cria para `Profile.user = models.OneToOneField(User, …)` (`models.py:84`); o tipo vem do plugin do mypy para o Django |
| RT-19 | `src/cylinder.rs:59` `a.equivalent(0.)` | `let a = local_ray.direction.x.powi(2) + local_ray.direction.z.powi(2);` (`cylinder.rs:57`): `powi` e o `+` são da `std`, e o rust-analyzer deduz `f64` |
| PH-28 | `src/patterns.rs:230` `((point.x.powi(2) + …).sqrt().floor() % 2.).equivalent(0.)` | O receptor é uma expressão de operadores e de métodos da `std` |
| PH-33 | `src/patterns.rs:256` `((point.x.floor() + …) % 2.).equivalent(0.)` | idem |
| PH-40 | `src/intersection.rs:84` `containers.last().unwrap().material()` | `let mut containers: Vec<Object> = vec![];` (`intersection.rs:78`) escreve `Object`, mas o tipo do receptor passa por `Vec::last` e `Option::unwrap`, da `std` |

### 2.3 Casos de dúvida (ficam tracejados)

- **PH-40** e **PH-2**: um nome de tipo do projeto aparece escrito na expressão (`Vec<Object>`, `get_object_or_404(Check, …)`), mas a ligação entre ele e o receptor é a assinatura de algo de fora (`std`, Django). Pus em "inferido". Ficam tracejados de qualquer jeito.
- **Nenhuma das 18 tem reatribuição** que mude o tipo [verificado: lido entre a ligação e a chamada; no Rust, o tipo da variável não muda].

**O índice de array (P3, 7 das 18)** não está aqui, porque não tenho dúvida: o tipo do elemento está escrito na declaração `[[f64; D]; D]` (`matrix.rs:8`), e indexar um array é da linguagem, não de biblioteca. Mas é a forma mais nova, e por isso vai para a sua confirmação (D2).

## 3. Os padrões de leitura (item 3)

Seis, todos do Rust. Hoje a regra já lê o tipo do receptor em vários casos: o tipo de `self.f` com o campo declarado **no mesmo arquivo** (`extractors/rust.rs:923-930`, `:944`), a anotação e o parâmetro (`:836-860`, `:1237-1252`), e o retorno de `let x = T::f(..)` e de `let x = f(..)` (`:1254-1262`; `resolve.rs:912-1003`). **O que falta** está abaixo, com a linha onde a regra leria. A coluna "das 26" é o que justifica cada padrão.

| Padrão | O que lê | Das 26 | Onde a regra leria |
|---|---|---|---|
| **P1** tipo de fora com trait do projeto | O receptor tem tipo escrito de fora do projeto (`f64`) e o projeto implementa um trait para ele (`impl Equivalence<f64> for f64`). Hoje esse tipo é lido e gravado (`receiver_types` dos fatos do arquivo), mas `receiver_types` só devolve tipos com declaração no projeto (`resolve.rs:687`) e o descarta | as 13 `equivalent` escritas | `resolve.rs:657-699` (`receiver_types`): aceitar o nome quando `impl_traits` tem um `impl … for` ele; daí `resolve.rs:2150-2153` escolhe o método desse impl |
| **P2** campo de struct de outro arquivo, em cadeia | `a.f.g`: o tipo declarado de cada campo, lido no arquivo da struct (hoje só `self.f` com a struct no mesmo arquivo) | RT-10, RT-17, RT-18, RT-20, PH-36 (e as outras `equivalent` escritas, pelo caminho do protótipo) | extrator: o caminho do receptor a partir de um nome tipado (`extractors/rust.rs:1193-1201`) e os campos de cada struct (`Shapes`, `:499-532`) nos fatos do arquivo; regra: um passo por campo, com a struct achada pelo nome (uma só no projeto) |
| **P3** elemento de array | `x[i]` com `x` de tipo `[T; N]` declarado: `T` | as 7 `self.data[i][j]` | extrator: o tipo do campo inteiro, com os arrays (hoje `type_name` dá `None` para array, `extractors/rust.rs:584-592`) |
| **P4** argumento genérico literal | `Matrix<4>` escrito escolhe `impl Matrix<4>`, não `impl Matrix<3>`. Só quando os dois lados são literais; `impl<const D: usize> … Matrix<D>` continua cabendo em todos | PH-26 | extrator: os argumentos escritos (parâmetro, `let` anotado, campo, `impl` de `self`); regra: filtrar `own` em `resolve.rs:2150-2153` |
| **P5** `let x = r.m(..)` com retorno escrito | O retorno declarado do método que liga a variável, **só quando essa ligação é linha cheia** (não `unique`, não homônimos) | RT-21 | extrator: `visit_local` grava a ligação também para chamada de método (`extractors/rust.rs:1254-1262`); regra: `binding_targets` (`resolve.rs:954-975`) recusa `unique` e `homonym` quando a chamada é de método |
| **P6** retorno de método no meio do caminho | `a.m().f`: o método achado pelo tipo de `a` (um só para aquele tipo) e o seu retorno declarado | PH-36 | regra: um passo `Method` no caminho do P2, com `returned_type` (`resolve.rs:979-1003`) |

**Por que a restrição do P5** [verificado no protótipo; leitura quanto ao risco]. Sem ela, o P5 dava 82 mudanças, e 8 delas tiravam o tipo de uma chamada ligada **só pelo nome**:
- **3 com o receptor inferido:** `let light_vector = (light.position - point).normalize();` (`materials.rs:56`), em que o tipo de `(light.position - point)` vem do operador `-`, e `transformations.rs:10-13`. Isso seria dedução.
- **5 escritas a dois níveis:** `canvas = camera.render(world)` com `camera = Camera::new(…).with_transform(…)`. Na leitura interna, que tem um nível só (DEC-41, `resolve.rs:1008`), `camera.render` sai `unique`.

As 8 eram todas certas pelo índice SCIP, mas com a restrição nenhuma ligação cheia depende de uma tracejada. As 5 escritas ficam tracejadas, que é o lado seguro.

**Um limite do P1** [leitura, pela regra do Rust]: no Rust, um método próprio do tipo (inerente) ganha de um método de trait com o mesmo nome. A regra não conhece os métodos próprios da `std`. Se o projeto implementasse para `f64` um trait com um método `floor`, o P1 ligaria `x.floor()` ao do projeto, e quem roda é `f64::floor`. **Nos dois projetos não há caso:** o único `impl` de trait do projeto para um tipo de fora é `impl Equivalence<f64> for f64` (`equivalent.rs:11`), com `equivalent` e `not_equivalent`, que o `f64` não tem [verificado: `grep "^impl.* for "` em `src/`; o grep não pega `impl` escrito em mais de uma linha nem gerado por macro]. Fica escrito como limite, com um teste.

**Não muda o formato gravado** [verificado]: os padrões só mexem nos fatos que a regra lê do arquivo ao carregar (`call_facts`, `extractors/rust.rs:127-169`), não nas ocorrências. Os runs gerados com o protótipo dão o mesmo `graph_sha256` dos de hoje (Healthchecks `9c57d735…`, ray tracer `fde886be…`). Não precisa de perfil novo.

## 4. A previsão em toda a população (item 4) [verificado: protótipo sobre uma cópia]

| Projeto | Tracejada → cheia | Outras mudanças de certeza |
|---|---:|---|
| Healthchecks | **0** | nenhuma |
| Ray tracer | **74** | nenhuma |

**Ray tracer, por forma de antes e por padrão** (cada mudança com os padrões sem os quais ela não acontece; ablação com um padrão desligado por vez, [dados/ablacao.js](dados/ablacao.js)):

| Antes | Quantas |
|---|---:|
| `trait` com 8 (homônimas) | 49 |
| `unique` (`SINGLE_SAME_NAME_CANDIDATE`) | 19 |
| `homonym` com 2 | 3 |
| `type` com 2 ou 3 | 3 |

| Padrões | Quantas | Exemplos |
|---|---:|---|
| P1+P2+P3 | 29 | `self.data[i][j].equivalent(..)` (`matrix.rs:211-255`) |
| P2 | 13 | `comps.object.material()`; `local_ray.direction.dot(..)` (`sphere.rs:34`) |
| P1+P2 | 12 | `self.red.equivalent(..)`; `ray.direction.y.equivalent(0.)` |
| P5 | 10 | `xs.hit()` (`world.rs:112`); `pixel.clamp(0.0, 1.0)` (`canvas.rs:50`) |
| P6 | 3 | `object.transform().inverse()` (`world.rs:35`, `patterns.rs:14`); `transform.inverse().transpose()` (`obj.rs:56`) |
| P4 | 2 | `mat3.submatrix(0, 2)` (`matrix.rs:485`), `mat4.submatrix(2, 1)` (`:504`) |
| P1+P2+P6 | 2 | `(comps.object.material().reflective).equivalent(0.)` (`world.rs:66`), `….transparency` (`:75`) |
| P2+P4 | 1 | `self.transform.equivalent(other.transform)` (`camera.rs:212`) |
| P2+P5 | 1 | `normal_v.dot(eye_v)` (`intersection.rs:29`) |
| P2+P6 | 1 | `comps.object.material().lighting(..)` (`world.rs:50`) |

Lista completa: [dados/mudancas-rt.json](dados/mudancas-rt.json).

**O que mais muda, e o que não muda:**
- **Lacunas, linhas cheias para fora:** nenhuma muda. Nenhuma lacuna vira ligação, nenhum `unique` sai para fora pelo tipo novo.
- **Usos (`used_by`):** 74 usos possíveis viram ligados, e 350 possíveis somem das outras candidatas (as 7 outras `equivalent` ou `material` de cada uma das 49 e as outras dos homônimos).
- **Percurso:** as regras não mudam, mas 55 ligações que eram homônimas, e paravam o percurso como ponta não seguida, passam a ser seguidas. As 19 `unique` já eram seguidas (RD-129) e continuam.
- **Fatos:** os F1–F26 são todos do Healthchecks: iguais. **Níveis N0–N8:** iguais à base. Nenhum nível sintético exercita esses padrões, e por isso a Parada 2 precisa de testes novos (spec, item 4).
- **As 100 `type` com várias que ficam** são `Object::from(…)` e `Patterns::from(…)`: o `impl From<X>` é escolhido pelo tipo do argumento, não do receptor. Não são deste passo.
- **Escritas que ficam tracejadas** (o protótipo não as alcança; nenhuma é das 26): `self.submatrix(row, colunm).determinant()` (`matrix.rs:50`, `:115`), em que `submatrix` tem dois impls para `Matrix` e o P6 exige um só; e as 5 de dois níveis da seção 3. `mat3.submatrix(1, 0)` (`matrix.rs:523`) fica porque ali o `<3>` não está escrito: vem do tamanho do literal.

## 5. A amostra fora da verdade validada (item 5)

**A régua em toda a população** [verificado]: cada uma das 74 contra o índice SCIP do gabarito do 2.4e (`C:\Users\beatl\librarian-gabaritos\saida\renderer.scip`), pela referência no nome do método chamado ([dados/scip-check.js](dados/scip-check.js)). **74 de 74 com o mesmo alvo** ([dados/scip-check.json](dados/scip-check.json)). O índice é só régua: a ligação vem da regra.

**A amostra sorteada** ([dados/sorteio.js](dados/sorteio.js), [dados/sorteio.json](dados/sorteio.json)):
- **Semente:** `passo-4b-parada-1-2026-12-02`. **Ordem:** `sha256(semente | occKey)`, como a RD-119.
- **Fora da verdade validada:** sai toda chamada que uma fixture cita, pela `occKey` (`amostra-rt`, `estrato-unique`) ou pela linha (os pares e os usos de `amostra-usos`). Sobram 50 das 74; 24 estão na verdade validada.
- **Tamanho: 21 de 50.** Um estrato de até 3 entra inteiro; acima, o maior entre 3 e 20 %. **Por quê:** os estratos grandes são repetitivos (22 das 50 são `self.data[i][j]`), os pequenos são os padrões mais novos (P4, P6, as combinações), e a régua já conferiu as 74. A amostra serve para conferir pela leitura **cada forma**, não para estimar uma taxa.

| Estrato | Pop. | Amostra | Chamadas (todas conferidas pela leitura: o alvo é o que roda) |
|---|---:|---:|---|
| P1+P2+P3 | 22 | 5 | `matrix.rs:214`, `:221`, `:229`, `:240`, `:242`: `self.data[i][j]` dentro de `impl Equivalence<Matrix<N>>` (`:209`, `:219`, `:235`); `data` em `:8` |
| P5 | 8 | 3 | `canvas.rs:50` (`pixel = self.get_pixel_color(x, y)`, `-> Color` em `canvas.rs:19`); `camera.rs:342` (`camera = Camera::new(…).with_transform(…)`, `-> Self` em `camera.rs:70`); `world.rs:101` (`intersections = self.intersect_world(…)`, `world.rs:28`) |
| P1+P2 | 7 | 3 | `tuple.rs:30`, `:44`, `:45`: campos `f64` de `Tuple` (`tuple.rs:6-9`) |
| P2 | 6 | 3 | `sphere.rs:34` e `triangle.rs:40` (`local_ray: Ray` → `direction: Tuple`, `ray.rs:7`); `world.rs:80` (`comps.eye_v`, `intersection.rs:13`) |
| P6 | 3 | 3 | `world.rs:35` (`object` do `for` sobre `self.objects: Vec<Object>`, `world.rs:12`; `transform()` de `Object`, `object.rs:124`, `-> Matrix<4>`; `inverse` em `impl Matrix<4>`, `matrix.rs:193`); `patterns.rs:14` (parâmetro `object: Object`); `obj.rs:56` (parâmetro `transform: Matrix<4>`, `obj.rs:55`) |
| P4 | 1 | 1 | `matrix.rs:485` (`let mat3: Matrix<3>`, `matrix.rs:479`) |
| P2+P4 | 1 | 1 | `camera.rs:212` (`transform: Matrix<4>`, `camera.rs:29`) |
| P2+P5 | 1 | 1 | `intersection.rs:29` (`normal_v = intersection.object.normal_at(point)`, `intersection.rs:27`; `normal_at` de `Intersectable`, `-> Tuple`, `object.rs:35`) |
| P1+P2+P6 | 1 | 1 | `world.rs:66` (`reflective: f64`, `materials.rs:14`) |

**Resultado:** 21 de 21 com o alvo certo pela leitura, e as mesmas 21 pelo índice SCIP. Nenhuma linha cheia falsa.

**As 24 da verdade validada** [verificado contra as fixtures]: as 8 da amostra do portão (seção 6) e as duas do `estrato-unique` (UQ-24 `intersection.rs:41` → `impl Tuple::reflect`; UQ-28 `intersection.rs:27` → `Intersectable::normal_at`) dão o alvo da verdade. Os pares mudam como a verdade pede: um par "não pode rodar" com outra candidata some (ex.: PH-21 `world.rs:50` com `Sphere::material`), e o PH-27, "pode rodar" o `f64`, vira ligado.

## 6. A amostra do portão: o que muda de categoria, e a previsão (item 6)

**As 8 chamadas que mudam**, todas do ray tracer, todas de `ambigua` para `correta`, com o alvo da verdade [verificado: portão com o binário do protótipo, abaixo]:

| Id | Chamada | Hoje | Depois | Verdade |
|---|---|---|---|---|
| RT-10 | `src/cone.rs:34` `ray.direction.y.equivalent(0.)` | `homonym` (8) | `impl Equivalence<f64> for f64::equivalent` | idem (`equivalent.rs:12`) |
| RT-17 | `src/world.rs:66` `comps.object.material()` | `homonym` (8) | `impl Intersectable for Object::material` | idem (`object.rs:113`) |
| RT-18 | `src/world.rs:71` `comps.object.material()` | `homonym` (8) | idem | idem |
| RT-20 | `src/world.rs:89` `comps.object.material()` | `homonym` (8) | idem | idem |
| RT-21 | `src/world.rs:112` `xs.hit()` | `homonym` (2) | `impl Intersections::hit` | idem (`intersection.rs:119`) |
| RT-26 | `src/color.rs:36` `self.green.equivalent(..)` | `homonym` (8) | `impl Equivalence<f64> for f64::equivalent` | idem |
| RT-29 | `src/color.rs:35` `self.red.equivalent(..)` | `homonym` (8) | idem | idem |
| RT-60 | `src/tuple.rs:26` `self.w.equivalent(0.0)` | `homonym` (8) | idem | idem |

As 3 do Healthchecks na amostra (HC-59, HC-108, HC-109) e o RT-19 são inferidas e não mudam.

**A proposta de `tools/precisao/previsao-passo-04b.json`**, no formato do passo 4 ([dados/previsao-passo-04b-proposta.json](dados/previsao-passo-04b-proposta.json)): `hc` vazio; `rt` com as 8 acima, todas `"correta"`. Ela entra em `tools/` na Parada 2, depois da sua aprovação, e sai de uso quando a linha de base for regravada.

**O portão com o protótipo** [verificado]: `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --bin <scratch>/ws/target/release --previsao <proposta>`.
- **Saída 0, APROVADO.**
- Amostra do ray tracer: 52 corretas (+8), 2 ambíguas (−8), `link_falso` 0. O Healthchecks, igual.
- As mudanças foram exatamente as 8 previstas.
- Níveis e fatos iguais à base; a invariante do `used_by` com 0 exceções nos dois projetos.
- Amostra de usos: UB-16 (`impl Camera::ray_from_pixel`) ganha um uso ligado certo (`camera.rs:285`, que era só possível); UB-25 (`impl Intersectable for Cube::material`) cai de 8 possíveis falsos para 2.
- A `.studio` original, inalterada.

*(Antes, uma rodada com o P5 ainda sem a restrição da seção 3 deu as mesmas 8 mudanças e também APROVADO.)*

## 7. O motivo no catálogo (item 7) [verificado]

`RECEIVER_TYPE_NOT_WRITTEN` está no catálogo de `librarian-core`: `crates/librarian-core/src/catalog.rs:72`, tipo `Gap`, frase "The receiver's type is not written in the code; it is not inferred.". Está também no schema do contrato (`docs/plano/contrato/delivery-v0.schema.json:90`) e na tradução da página (`crates/librarian-studio/web/index.html:5634`). Entrou pela RD-98 (`docs/plano/decisoes.md:1282`). **Não é versão nova do catálogo.** Hoje nada o usa [verificado: `grep` em `crates/` acha só a declaração e a tradução da página; o grep não pega um nome montado em tempo de execução].

## 8. O portão sobre o código de hoje (item 8) [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json`:
- binário compilado agora; fontes `ca8cf3dc…` (244 arquivos), as do passo 4.
- **Saída 0, APROVADO.** "Chamadas da amostra que mudaram de categoria: nenhuma."
- O `resultado.json` é **igual à linha de base** em `editions`, `fatos`, `niveis` e `studio_original`, e em `projetos` só diferem os ids dos runs novos (`run_novo`), como na RD-70.
- A amostra: Python 89 / 0 / 16 / 15 / 40 / 11; Rust 44 / 0 / 1 / 10 / 10 / 5 (correta, `link_falso`, candidatos falsos, ambíguas, sem candidato, fora certa).

**A `.studio` original:** hash de cada um dos 977 arquivos antes de começar (`sha256` da lista: `2acf4a16…`) e de novo no fim, igual (seção 11). Pelo portão, a cada rodada: Healthchecks `d99590190279…` (933 arquivos), ray tracer `44c30cc5b50d…` (43 arquivos), inalterados.

## 9. Achados e riscos

1. **A1, achado fora das 26 (Healthchecks)** [verificado: o protótipo, aplicado sem querer também ao Python, mostrou; lido no código]. Hoje, 5 linhas cheias do Healthchecks tiram o tipo do receptor de uma chamada que a regra liga **só pelo nome** ou por homônimos com o mesmo retorno (o 2.3c, DEC-41, `resolve.rs:930-975`):
   - `profile = Profile.objects.for_user(user)` e depois `profile.send_instant_login_link(…)` (`hc/accounts/models.py:490-491`; `hc/accounts/views.py:180-181`, `:238-239`) e `profile.send_transfer_request(project)` (`views.py:493-494`). O `for_user` é `unique` (tracejada desde o passo 4; é o HC-17 da amostra), com `-> Profile` escrito em `hc/accounts/models.py:62`.
   - `tr = project.transfer_request()` e `tr.can_accept()` (`views.py:508`, `:512`): `transfer_request` sai `homonym` com uma candidata admitida (a outra é a função `hc/lib/emails.py:92`, que a forma `x.m()` não alcança), com `-> Member | None` escrito em `hc/accounts/models.py:525`.

   As 5 são certas [leitura], mas são uma linha cheia apoiada numa tracejada, que a RD-121 não previu. A lista está em [dados/achado-hc-5.txt](dados/achado-hc-5.txt). O 4b não mexe nelas (D6).
2. **A2, a frase do motivo novo** (D5). A frase afirma que o tipo "não está escrito". A regra sabe dizer que "não leu".
   - **Há casos escritos e não lidos entre as tracejadas sem tipo:** `self.submatrix(row, colunm).determinant()` (`matrix.rs:50`), com `-> Matrix<2>` escrito em `matrix.rs:26`.
   - Pôr o motivo em toda tracejada sem tipo faria a frase ser falsa nesses casos.
3. **A3, o limite do P1** (seção 3): o método próprio de um tipo de fora ganha do método de trait do projeto. Sem caso nos dois projetos.
4. **A4, os níveis sintéticos** não exercitam nenhum dos seis padrões (os níveis saem iguais com o protótipo). Os testes da Parada 2 precisam cobrir cada padrão e os limites: o P1 com o método próprio, o P4 com o `impl` genérico, o P5 com `unique`, o P6 com dois impls.
5. **A5, as baterias de tela:** se o motivo novo entrar em muitas chamadas (D5, opção A), as baterias que mostram o motivo de uma tracejada podem mudar de texto. Só olho isso na Parada 2.

## 10. As decisões

**D1. A separação das 26.**
- O que está em jogo: quais viram linha cheia.
- Proposta: 18 com o tipo escrito e 8 com o tipo só inferido, como na seção 2, com PH-40 e PH-2 na lista de dúvidas (ficam tracejadas).
- **Recomendo validar como está.**

**D2. O índice de array conta como tipo escrito?** São 7 das 18 (as `self.data[i][j]` da verdade) e mais 22 fora dela.
- **A (recomendo):** sim. O elemento `f64` está escrito em `data: [[f64; D]; D]` (`matrix.rs:8`), e indexar um array é da linguagem, não de biblioteca.
- **B:** não. As 7 ficam tracejadas e saem da lista "escrito" (passam a 11).

**D3. Quais padrões entram.**
- **A (recomendo):** os seis, P1 a P6, com o limite do P1 escrito e testado.
- **B:** sem o P6. Ficam tracejadas PH-36 (das 26) e 5 fora dela; mas PH-36 tem o tipo escrito, e o critério de pronto pede linha cheia para toda (a) escrita.

**D4. O P5 só com a ligação da variável em linha cheia.**
- **A (recomendo):** sim. A chamada que liga `x` em `let x = r.m(..)` tem de ser ligada pelo tipo, pelo receptor, pelo import ou pelo escopo, nunca só pelo nome nem por homônimos. Tira 8 ligações certas, mas nenhuma linha cheia passa a depender de uma tracejada.
- **B:** sem a restrição, como o 2.3c faz hoje para `let x = f(..)`. São 82 mudanças, em vez de 74; 3 delas com o receptor inferido.

**D5. Em que chamadas entra `RECEIVER_TYPE_NOT_WRITTEN`.** O motivo é um campo só por ligação; hoje essas tracejadas saem com `SAME_NAME_CANDIDATES` ("várias declarações têm o nome; o código não decide").
- **A:** em toda tracejada `x.m()` com várias candidatas cujo receptor não tem tipo por nenhuma regra: 2.181 no Healthchecks e 23 no ray tracer [verificado: contado com o protótipo]. Cobre as 8 inferidas, mas a frase fica falsa onde o tipo está escrito e a regra não o lê (`matrix.rs:50`, `:115`; A2), e não sei quantas são assim entre as 2.181.
- **B (recomendo):** só onde a regra pode mostrar pelo código que o tipo vem de fora do que o projeto escreve:
  - o receptor é uma expressão de operador, ou está ligado a uma;
  - o receptor é, ou está ligado a, uma chamada que a regra manda para fora do projeto ou deixa sem candidata.

  Cobre RT-19, PH-28, PH-33, PH-40 e PH-2. As 3 do Django (HC-59, HC-108, HC-109) ficam com `SAME_NAME_CANDIDATES`, que é verdade para elas, e o critério de pronto ("com o motivo") vale para 5 das 8. A conta exata na população sai na Parada 2, antes do código.
- **C:** a opção A com uma frase nova, "the rule reads no written type for the receiver". É versão nova do catálogo (RD-54).

**D6. O achado A1 (5 linhas cheias do Healthchecks apoiadas num `unique` ou em homônimos).**
- **A (recomendo):** registrar no PLANO, junto da decisão sobre o `unique` e a opção C, antes do passo 7; o 4b não mexe no Python.
- **B:** corrigir no 4b. As 5 viram tracejadas, uma mudança fora da spec, no Python.

**D7. A previsão do portão e a amostra.**
- O arquivo `tools/precisao/previsao-passo-04b.json` com as 8 do ray tracer de `ambigua` para `correta` (seção 6), e a amostra de 21 com o tamanho e o critério da seção 5.
- **Recomendo aprovar os dois.**

## 11. O que mudou em cada crate (RD-91) e os dados

**Nenhuma crate mudou.** `crates/`, `tools/` e as fixtures estão como em `904ce90` (`git status`: só `docs/reports/passo-04b/` novo). A `.studio` original não mudou: a lista de `sha256` dos 977 arquivos é a mesma antes e depois.

**Dados** ([dados/](dados/)):
- **Os scripts:**
  - `patch-diagnostico.js`, o método de leitura do medidor;
  - `patch-prototipo.js`, o protótipo dos padrões; o estado final está nos diffs, com a restrição do P5 só para o Rust e o sinal `debug_typed` da D5;
  - `resolve.rs.diff` e `rust.rs.diff`;
  - `medir-main.rs`, `as26.js`, `diff.js`, `ablacao.js`, `scip-check.js` e `sorteio.js`.
- **As saídas:**
  - `mudancas-rt.json`, as 74 com os padrões;
  - `scip-check.json`, as 74 contra o índice;
  - `sorteio.json`, a amostra;
  - `previsao-passo-04b-proposta.json`;
  - `achado-hc-5.txt`.
- **Os scripts guardam os caminhos do scratchpad desta sessão.** As cópias da `.studio` e os runs ficam em `%TEMP%` (`librarian-precisao-I9PKZj`, `librarian-precisao-LMzhNF` e as do portão).
