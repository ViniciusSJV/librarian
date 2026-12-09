# Documentação 5d, Parada 1: as cinco perguntas medidas

**Data:** 09/12/2026. **Base:** `main` em `d1f0905` (o passo 5c fechado). Healthchecks em `6c05a7a`, ray tracer em `e38254b`. Lido: `CLAUDE.md`, [00-estado.md](../../plano/00-estado.md), o [PLANO](../../plano/PLANO.md) (5c, 5d e 6), as RD-52, RD-123, RD-139, RD-142, RD-144 e RD-156, e só as seções dos relatórios que elas citam (passo 4, Parada 1, seção 1.3, e Parada 2, seção 4; passo 4b, Parada 1, seções 3 e 9, e Parada 2, seção 4).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Cada medição por `grep` diz o que o `grep` não pega.

**Como medi** [verificado]:
- Uma cópia de `HEAD` (`git archive`) no scratchpad, com um medidor de rascunho (`examples/medir5d.rs`) e métodos só de leitura acrescentados ao fim de `resolve.rs` da cópia. O medidor grava, por chamada, a resposta da regra e o que cada pergunta precisa (o escopo, a forma, o receptor, o tipo pelo nome e pelo escopo, o retorno).
- Runs novos, gerados pelo studio da cópia numa cópia da `.studio` (`%TEMP%\librarian-precisao-WDeaTK`; Healthchecks `20261209-032642`, ray tracer `20261209-032652`). **16.287 chamadas no Healthchecks e 2.545 no ray tracer.**
- Para cada opção, um **protótipo** na mesma cópia, ligado por uma variável de ambiente (`P5D_C`, `P5D_Q2`, `P5D_Q3`, `P5D_Q4`). Sem nenhuma variável, o medidor sai idêntico byte a byte ao da cópia sem protótipo. Cada opção foi medida sozinha e junto das outras, na população inteira, e cruzada com a amostra do portão pela ocorrência (`ARQUIVO@início-fim`).
- O **portão de precisão** rodou uma vez com o binário do protótipo e as opções recomendadas ligadas, com uma previsão de rascunho (seção 7).
- **A `.studio` original não mudou:** Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`, antes e depois (seção 9).
- Scripts, protótipo, saídas e o relatório do portão ficam no scratchpad: `C:\Users\beatl\AppData\Local\Temp\claude\s\505502695141\scratchpad\5d\` (`scripts\`, `*.jsonl`, `diff.json`, `portao-todas\`). Nada disso vai ao repositório.

## 0. Resumo para decidir

| Pergunta | O que a medição mostrou | Recomendação |
|---|---|---|
| **1. A opção C** | O escopo liga a algo de fora e nenhum nome é igual: Healthchecks **3.061** (2.356 import, 705 builtin), ray tracer **24**. Há mais **1.285** no Healthchecks com o **receptor** importado de fora e nenhum nome igual, que a pergunta não contava, e 1 acima do teto. Nenhum import é do projeto; os 36 builtins são do Python | **C ampla:** as três viram linha cheia para fora. Amostra: +8 `fora_certa` (com a D2) |
| **2. O receptor pelo primeiro nome** | 69 chamadas com uma chamada no receptor (21 hoje linhas cheias para fora), 50 com atributo, 1 com índice. Nenhuma devolve objeto do projeto hoje | **B1:** receptor com chamada ou índice sai da regra. 21 linhas cheias viram 14 tracejadas e 7 lacunas; a amostra não muda |
| **3. A linha cheia apoiada numa tracejada** | Healthchecks 5 de 16 (4 sobre `unique`, 1 sobre `homonym`); ray tracer 0 de 202 | **B:** o retorno só vale de uma linha cheia, nas duas linguagens (a RD-137 para todos). HC-107 e HC-110 passam de `correta` a `ambigua` |
| **4. O `receiver_types` pelo nome** | 0 casos no Rust. No Python, 4 chamadas em que o tipo pelo nome erra (inclusive `apprise.Apprise` contra a classe `Apprise` do projeto), nenhuma ligada hoje | **B:** o escopo descarta o nome quando diz que é de fora. 0 mudanças nos dois projetos |
| **5. O limite do P1** | Um único `impl` de trait do projeto para tipo de fora (`impl Equivalence<f64> for f64`); 43 linhas cheias por ele, nenhuma colide com método do `f64` | **A:** fica como está, com o limite escrito e testado |

**Portão** com as quatro recomendações ligadas, rodado com o protótipo: **APROVADO**. Mudam de categoria exatamente as 10 chamadas previstas, todas do Healthchecks: 8 para `fora_certa` e 2 de `correta` para `ambigua`. `link_falso` fica em 0, e o ray tracer não muda (seção 7).

## 1. Pergunta 1: a opção C

**O que é.** Desde o passo 4 (RD-123, opção B), uma chamada que o escopo liga a algo de fora vira linha cheia para fora **só quando o projeto tem uma declaração com o mesmo nome** (`resolve.rs:2412`, `same_named`; e `:2508`, `outside && !all.is_empty()`). Sem nome igual, a mesma chamada, com o mesmo conhecimento, fica lacuna `NO_CANDIDATE_IN_PROJECT` [verificado].

### 1.1 As contagens [verificado]

| Classe | Onde a regra decide | Healthchecks (produção) | Ray tracer |
|---|---|---:|---:|
| Nome simples ligado a um import de fora (`from django.shortcuts import redirect`) | `python_from`, `resolve.rs:2077`; Rust `rust_use`, `:2212` | **2.356** (976) | **8** |
| Nome simples que nenhum escopo liga (builtin; o prelúdio) | `python_name`, `:2034`; `rust_scoped`, `:2163` | **705** (374) | **16** |
| Subtotal: a pergunta como o PLANO a escreve | | **3.061** | **24** |
| **Receptor importado de fora, nenhum nome igual** (`json.dumps(…)`, `timezone.now()`) | `module`, `:1072`; `:2508` | **1.285** (1.074) | 0 |
| Receptor importado de fora, acima do teto (`Thread.__init__(self)`, `hc/lib/emails.py:19`) | `:2508` (cai em `AboveLimit`) | **1** | 0 |
| **Total da opção C ampla** | | **4.347** | **24** |

- **3.061 e não 3.052:** as 9 a mais são chamadas no nível do módulo, que entraram no grafo com o passo 4 (RD-126), depois da contagem da Parada 1 dele (ex.: `hc/urls.py:12` `urlparse`, `manage.py:13` `execute_from_command_line`, `hc/api/urls.py:30` `register_converter`) [verificado].
- **O receptor de fora sem nome igual** é o mesmo conhecimento da pergunta e a pergunta não o contava: o passo 4 contou esses casos dentro dos 6.617 "nenhum nome igual" (`docs/reports/passo-04/parada-1.md`, seção 1.3). Só existe no Python: o `module` lê os imports do Python (0 no ray tracer, medido).
- **O de cima do teto** (`HC-169`) é um descuido da regra de hoje: com o receptor de fora e o nome acima do teto, a regra nem chega ao "vai para fora" (`:2508` pede `!all.is_empty()`, e acima do teto `all` é vazio) [verificado].

### 1.2 O "de fora" está certo? [verificado, com o limite dito]

- **Os imports.** A raiz de cada import que liga as 2.356 chamadas: `django` 1.285, `unittest` 473, `datetime` 406, `urllib` 43, `uuid` 27, `pydantic` 25, `secrets` 10, `zoneinfo` 9, `os` 7, `fido2` 7, e mais 24 raízes com 6 ou menos (`minio`, `cronsim`, `oncalendar`, `pydantic_core`…). Das 1.285 do receptor: `django` 893, `json` 190, `os` 59, `time_machine` 34, `logging` 21, `pygments` 15, `hashlib` 12, `re` 11 e mais 18. **Nenhuma raiz é `hc`, nenhum import é relativo.** A lista é completa (não é amostra); está em `q1.json`.
- **O que essa conferência não pega:** a regra diz "de fora" quando não acha o módulo no projeto (`module_file`, `project_module`, `resolve.rs:1454-1473`). Um pacote do projeto fora das pastas analisadas, ou achado por um `sys.path` mexido, sairia "de fora". No Healthchecks não há nenhum (pela lista das raízes).
- **Os builtins.** Os 36 nomes: `super` 165, `len` 138, `str` 125, `isinstance` 54, `int` 36, `list` 27, `bool` 21, `set` 17, `range` 17, `bytes` 12, `divmod` 11, `print` 10, `dict` 9 e mais 23 (`sorted`, `getattr`, `min`, `next`, `zip`, `max`, `enumerate`, `hasattr`, `NotImplementedError`, `chr`, `ord`, `setattr`, `open`, `hex`, `sum`, `any`, `tuple`, `reversed`, `round`, `float`, `OSError`, `input`, `map`). Todos são builtins do Python [leitura: pela lista da documentação; o Python não está instalado nesta máquina para conferir com `dir(builtins)`]. O que a regra não pega: um nome posto por `globals()`, `exec` ou mexendo em `builtins` sairia "builtin". O `import *` já fica de fora (`Undecided`, `:2030`).
- **O ray tracer** [verificado no código-fonte]: as 16 do prelúdio são `Err` 8, `Some` 4 e `Ok` 4 (os construtores de `Option` e `Result`); as 8 do `use` são `use std::fs::write` (`src/bin/cena_video.rs:9`, `librarian_measure.rs:8`, `librarian_measure_mesh.rs:9`), `use std::mem::swap` (`cylinder.rs:1`, `cone.rs:1`, `cube.rs:1`) e `use std::fs::read_to_string` (`obj.rs:1`). Um item gerado por macro do projeto, invisível ao extrator, sairia "prelúdio"; no ray tracer não há.

### 1.3 O que mais a mudança toca [verificado no código]

- **Nada além da resposta.** As três peças que leem o resultado da regra já tratam `NoCandidate` e `RuledOut` do mesmo jeito: o motivo `RECEIVER_TYPE_NOT_WRITTEN` (`resolve.rs:1007`), o tipo pelo retorno (`binding_targets`, `:1302`) e o inventário (`inventory.rs:527`).
- **O que muda na resposta:** a lista `out_of_project` do `/api/calls` cresce (até 4.347 no Healthchecks); os motivos `NO_CANDIDATE_IN_PROJECT` caem na mesma conta; as declarações do 5b contam os motivos de "sem ligação". Nada no contrato: o alvo `OUT_OF_PROJECT` e o `basis` `import` e `scope` existem desde o passo 4.

### 1.4 A amostra e a previsão do portão [verificado, pelo protótipo]

| Opção | Healthchecks | Ray tracer |
|---|---|---|
| C estrita (só o nome simples) | +5 `fora_certa`: HC-92 (`patch`), HC-93 (`override_settings`), HC-95 (`ThreadPoolExecutor`), HC-96 (`Fido2Server`), HC-97 (`AttestedCredentialData`), todas de `sem_candidato`, todas com verdade `externo` | 0 |
| C ampla | as 5, mais HC-05 (`messages.warning`), HC-91 (`admin.display`), HC-11 (`hashlib.sha1(…).hexdigest()`), de `sem_candidato`, e HC-169 (`Thread.__init__`), de `candidatos_falsos`: **+9** | 0 |
| C ampla com a B1 da pergunta 2 | as mesmas, menos HC-11 (o receptor tem uma chamada e fica lacuna): **+8** | 0 |

`link_falso` não muda em nenhuma; nenhuma `correta` cai.

### 1.5 As opções

- **A. Fica lacuna** (hoje). A mesma chamada sai lacuna ou linha cheia conforme o projeto tenha ou não um nome igual.
- **B. C estrita:** o nome simples ligado a fora vira linha cheia para fora (3.061 + 24).
- **C. C ampla (recomendo):** B, mais o receptor importado de fora sem nome igual e acima do teto (4.347 + 24; 4.298 + 24 com a B1 da pergunta 2). O mesmo conhecimento dá a mesma resposta, haja ou não nome igual no projeto.

**O critério de pronto proposto:** toda chamada das classes da opção escolhida sai linha cheia para fora com o `basis` certo (`import` ou `scope`); a amostra só muda pelas da previsão; `link_falso` não sobe; a conferência fora da verdade (D6) sem nenhum caso que vá para o projeto.

## 2. Pergunta 2: o receptor importado de fora decidido pelo primeiro nome

**O que é** [verificado]: o `module` (`resolve.rs:1072`) pega só o primeiro nome do receptor (`:1076`). Em `now().replace(…)`, o primeiro nome é `now`, importado de fora, e a regra diz que `replace` também é de fora. Isso erra se a função de fora devolver um objeto do projeto (`get_object_or_404(Check, …).ping()`).

### 2.1 A forma do receptor nas 1.352 chamadas com receptor importado de fora (Healthchecks) [verificado]

| Forma do receptor | Linha cheia para fora hoje | Lacuna hoje | Total |
|---|---:|---:|---:|
| O nome importado (`json`, `auth`, `messages`) | 30 | 1.201 (+1 acima do teto) | 1.232 |
| Atributo (`User.objects`, `os.path`, `os.environ`, `settings.SECRET_KEY`) | 15 | 35 | 50 |
| **Com uma chamada** (`now()`, `TimestampSigner()`, `json.dumps(…)`) | **21** | **48** | **69** |
| Com um índice (`mail.outbox[1].subject`) | 0 | 1 | 1 |

O ray tracer não tem essa forma (0).

- **As 21 linhas cheias com chamada no receptor** são as do passo 4: `TimestampSigner()` 14 (com `signing.TimestampSigner(…)`), `now()` 4, `render_to_string`, `render` e `naturaltime` 1 cada. As 48 lacunas: `now` 13, `json.dumps` 7, `User.objects.filter` 7, `hashlib.sha1` 6, `render_to_string` 3 e mais 12 cabeças (`token_urlsafe`, `dedent`, `salted_hmac`, `urlparse`, `Path`, `os.getenv`, `hmac.new`, `F`, `segno.make`…). **Todas devolvem objetos de fora** [leitura, pela documentação pública de cada função].
- **`grep` no Healthchecks** por `get_object_or_404(…).m(`, `get_list_or_404`, `get_model(…).m(`, `deepcopy(`, `copy.copy(`, `cache.get(…).m(`, `pickle.loads(`, `import_string(`: **0**. Os 23 `get_object_or_404(` do projeto vão todos para uma variável (que a regra trata como variável, não pelo primeiro nome) [verificado]. **O que o `grep` não pega:** a chamada quebrada em várias linhas e uma fábrica de outro nome.
- **Os atributos também têm risco** [leitura]: o `django.conf.settings` devolve valores do `settings.py` do projeto, que podem ser objetos do projeto. Hoje os 7 `settings.X.m()` do Healthchecks são todos sobre texto.
- **A incoerência de hoje** [verificado]: `t = now(); t.replace()` sai tracejada com `RECEIVER_TYPE_NOT_WRITTEN` (o passo 4b, D5), e `now().replace()` sai linha cheia para fora. O código mostra a mesma coisa nos dois.

### 2.2 O protótipo da B1 [verificado]

Com o receptor que tem uma chamada ou um índice fora do "importado de fora" (ele cai na regra de sempre, a do `x.m()`):
- **Healthchecks: 21 mudanças.** 14 linhas cheias para fora viram tracejada `unique` (`TimestampSigner().sign(…)`: a única candidata de mesmo nome é o `sign` do projeto, `hc/lib/signing.py`, numa subclasse de `TimestampSigner`); 7 viram lacuna (`now().replace(…)`: a candidata `replace` é uma função, que a forma `x.m()` não alcança).
- **Ray tracer: 0. Amostra: 0 mudanças.** Com a opção C, a B1 também deixa 49 chamadas (48 com chamada, 1 com índice) como lacuna, em vez de linha cheia para fora (entre elas HC-11).

### 2.3 As opções

- **A. Fica como está**, com o limite escrito. 0 casos hoje.
- **B1 (recomendo):** receptor com chamada ou índice não é decidido pelo primeiro nome. Perde 21 linhas cheias certas na população (nenhuma na amostra) e acaba com a incoerência entre `now().replace()` e `t = now(); t.replace()`.
- **B2:** B1 e também o atributo (`settings.X.m()`, `User.objects.get(…)`). Perde mais 15 linhas cheias certas (`User.objects.get` 12, `os.environ.setdefault` 2, `os.path.join` 1; contadas, não prototipadas); com a C, mais 35 ficam lacuna. Cobre o `settings`, mas também tira `os.path.join`, que é certo.

**O critério de pronto proposto:** nenhuma linha cheia para fora com uma chamada ou um índice no receptor decidida pelo primeiro nome; as 21 de hoje mudam como a previsão diz; a amostra não muda por esta pergunta.

## 3. Pergunta 3: a linha cheia apoiada numa tracejada (RD-139)

**O que é** [verificado]: o tipo do receptor vem do retorno escrito da chamada que liga a variável (2.3c, DEC-41). No Python, essa chamada vale mesmo quando a regra a liga só pelo nome (`unique`), por homônimos que concordam ou acima do teto (`binding_targets`, `resolve.rs:1275-1305`). No Rust, desde o 4b, `let x = r.m(..)` só vale com linha cheia (RD-137, `:1286`).

### 3.1 As contagens [verificado]

| Projeto | Linhas cheias tipadas pelo retorno | Apoiadas numa tracejada |
|---|---:|---:|
| Healthchecks | 16 | **5**: 4 sobre `unique` (`Profile.objects.for_user(…)`), 1 sobre `homonym` (`project.transfer_request()`) |
| Ray tracer | 202 | **0** (o 4b contou 201; a diferença de 1 não foi investigada) |

As 5: `hc/accounts/models.py:491`, `hc/accounts/views.py:181` (HC-107), `:239`, `:494` e `:512` (HC-110, `tr.can_accept()`). As 5 estão certas [leitura, como no 4b].

### 3.2 O protótipo da B [verificado]

A trava do 4b para todas as linguagens e todas as formas: o retorno só vale de uma chamada ligada por linha cheia (um alvo, pelo tipo, o receptor, o import ou o escopo, e não produção chegando a teste).
- **Healthchecks: 5 mudanças, só as 5.** 4 viram tracejada `unique` (`SINGLE_SAME_NAME_CANDIDATE`; 1 candidata, a certa); `tr.can_accept()` vira `homonym` (`SAME_NAME_CANDIDATES`; `Profile.can_accept` e `Member.can_accept`, a certa entre elas). **Nenhum motivo novo no catálogo.**
- **Ray tracer: 0.**
- **Amostra:** HC-107 e HC-110 passam de `correta` a `ambigua` (a verdade continua entre as candidatas).

### 3.3 As opções

- **A. Fica linha cheia** (as 5 estão certas). Uma linha cheia depende de uma tracejada sem visto, e o passo 6 a guarda assim.
- **B (recomendo):** o retorno só de linha cheia, nas duas linguagens. As 5 viram tracejadas com motivos que já existem; perde 2 `correta` na amostra, pela previsão. É a mesma escolha do 4b para o Rust (D4, RD-137): nenhuma linha cheia apoiada numa tracejada.
- **C. Linha cheia com a dependência registrada:** a ligação diz de qual tracejada depende, e o percurso a segue só quando essa tracejada tiver visto. Mais fiel, mas é campo novo no veredito guardado (passo 6) e no contrato: versão nova.

**O critério de pronto proposto:** nenhuma linha cheia cujo tipo do receptor venha de uma chamada ligada por tracejada, nas duas linguagens; as 5 mudam como a previsão diz.

## 4. Pergunta 4: o `receiver_types` que acha o tipo só pelo nome (RD-142)

**O que é** [verificado]: o tipo escrito do receptor vira o nome das declarações que o grafo ligou a ele **pelo nome** (`resolve.rs:792`; e `T::f`, `:779`). No Rust, o escopo só entra nos padrões do 4b (`path_types`, `:811`). **No Python há o mesmo risco, que a RD-142 não citava:** quando a classe pelo escopo (`written_class`, `:1146`) não acha nada, o tipo pelo nome continua valendo, e um método com uma candidata vira linha cheia `type` (`fits` devolve `true` para método de classe Python, `:1015`; `:2438`).

### 4.1 As contagens [verificado]

| Projeto | Receptores com tipo escrito e candidatas pelo nome | O escopo confirma o mesmo tipo | O escopo diz "de fora" | O escopo não decide |
|---|---:|---:|---:|---:|
| Ray tracer, `x.m()` | 365 | 360 | **0** | 5 |
| Ray tracer, `T::f` | 1.357 | 1.302 (tipo do projeto) | 19, nenhum com nome de tipo do projeto (`Vec`, `String`…) | 36 |
| Healthchecks | 4.537 | 4.533 | — | 4 |

- **As 5 do Rust em que o escopo não decide** estão certas: `src/camera.rs:152`, `:155` (RT-23), `:169` (RT-54), `:188`, `:332`, com o tipo escrito pelo caminho inteiro (`crate::sphere::Sphere::default()`), que o escopo não lê.
- **As 4 do Python em que o escopo não confirma, todas erradas pelo nome** [verificado no código-fonte]:
  - `a.add(…)` e `a.notify(…)` (`hc/integrations/apprise/transport.py:28`, `:34`): `a = apprise.Apprise()`, a biblioteca de fora; o nome aponta para a classe do projeto `class Apprise(HttpTransport)` (`:16`). Hoje acima do teto; **é exatamente o caso da RD-142**, a um método único de distância de uma linha cheia falsa;
  - `data.encode()` (`hc/lib/curl.py:172`): `Data` é um alias local (`curl.py:20`), e o nome aponta para `Signal.Data` (`hc/integrations/signal/transport.py:37`);
  - `project.save()` (`hc/accounts/migrations/0018_auto_20190112_1426.py:21`): `Project = apps.get_model(…)` (`:13`), e o nome aponta para `hc/accounts/models.py:449`.
  Nenhuma das 4 é ligada hoje (acima do teto ou sem candidata).

### 4.2 O protótipo da B [verificado]

O tipo pelo nome é descartado quando o escopo diz que o nome é de fora (Rust) ou não o liga à classe (Python); quando o escopo não decide (Rust), fica o nome, como hoje. **0 mudanças nos dois projetos**; a amostra não muda.

### 4.3 As opções

- **A. Fica como está**, com o limite escrito. 0 linhas cheias falsas hoje.
- **B (recomendo):** o escopo descarta o nome quando diz "de fora". 0 mudanças nos dois projetos, e fecha o caso `apprise` antes que um método único o transforme em linha cheia falsa, e antes de o passo 6 guardar as decisões.
- **C. Só pelo escopo**, sem o nome quando o escopo não decide: as 5 do Rust caem (RT-23 e RT-54 deixam de ser `correta`), a não ser que o escopo aprenda a ler o caminho inteiro (`crate::a::T`). Mais trabalho, sem caso que o peça.

**O critério de pronto proposto:** nenhuma linha cheia pelo tipo escrito cujo nome o escopo liga a algo de fora; os testes com um tipo de fora de mesmo nome (Rust e Python); a amostra não muda.

## 5. Pergunta 5: o limite do P1 (RD-144)

**O que é** [verificado]: o P1 aceita um tipo de fora quando o projeto implementa um trait para ele (`path_types`, `resolve.rs:814`). No Rust, um método próprio do tipo ganha do método de trait de mesmo nome, e a regra não conhece os métodos da `std`; o teste do 4b fixa o limite (`crates/librarian-ingest/tests/tipo_escrito_4b.rs:40-45`, `x.floor()` com `impl Arredonda for f64`).

### 5.1 As contagens [verificado]

- **`impl` de trait do projeto para tipo de fora:** só `impl Equivalence<f64> for f64` (`src/equivalent.rs:11`), no ray tracer. O Healthchecks é Python: não tem.
- **Chamadas em que o P1 dá o tipo:** 91 no ray tracer. **43 linhas cheias** `equivalent`; 48 lacunas (`powi` 16, `min` 6, `cos` 6, `sin` 6, `abs` 4, `is_finite` 4, `floor` 3, `max` 3), métodos da `std` sem nome igual no projeto.
- **O trait tem `equivalent` e `not_equivalent`** (`equivalent.rs:4`, `:6`); o `f64` não tem método próprio com esses nomes [leitura, pela documentação do `f64`]. **0 casos.**

### 5.2 As opções

- **A (recomendo). Fica como está**, com o limite escrito e o teste do 4b. Não há caso, e o terceiro projeto (o Polar, RD-187) é Python.
- **B. Uma lista dos métodos próprios dos tipos primitivos**, tirada da documentação da `std` de uma versão fixa: o P1 não liga um nome da lista. Pede uma fonte de fora (a documentação, ou o `rustdoc` em JSON, que é ferramenta nova) e uma régua para ela.
- **C. O P1 vira tracejada:** as 43 linhas cheias `equivalent` caem, entre elas as da verdade validada que o 4b levou a `correta`. O portão reprovaria.

**O critério de pronto proposto (A):** o limite escrito na spec e no código, com o teste; nenhuma mudança.

## 6. O passo: o nome, as paradas e a conferência fora da verdade

- **O nome:** "5d", como a RD-156 propõe, sem renumerar. A spec: `docs/plano/spec-05d-endurecer-a-certeza.md`.
- **As paradas da sessão de implementação:**
  - **Parada 1 (a previsão):** as escolhas da D1 a D5 no código, medidas na população dos dois projetos contra o código de hoje, com a lista de cada mudança; a previsão do portão (`tools/precisao/previsao-passo-05d.json`); a conferência fora da verdade validada (abaixo). Para.
  - **Parada 2 (o código):** a regra, os testes de cada pergunta (inclusive os limites que ficam), o portão com `--previsao`, as baterias, o relatório comparando o medido com o previsto. Pare antes do commit; a linha de base só é regravada no fechamento, com aprovação.
- **A conferência fora da verdade validada:** a opção C faz até 4.371 afirmações novas de "vai para fora". A seção 1.2 já confere a origem de **todas** pela raiz do import e pelo nome do builtin; proponho ainda um sorteio de 20 no Healthchecks (8 import, 6 receptor de fora, 6 builtin) e as 24 do ray tracer inteiras, conferidas pelo usuário na Parada 1, sem entrar nas fixtures (RD-57).

## 7. O portão de precisão com o protótipo

`P5D_C=1 P5D_Q2=1 P5D_Q3=1 P5D_Q4=1 node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --bin <binário do protótipo> --saida <scratchpad>\portao-todas --previsao <scratchpad>\previsao-rascunho.json`: as quatro recomendações ligadas (D1 C, D2 B1, D3 B, D4 B; a D5 A não muda nada). A previsão é de rascunho, só do scratchpad: as 10 mudanças da tabela abaixo [verificado].

- **Saída 0, APROVADO** contra a linha de base, que não foi regravada.
- **Amostra, Healthchecks (171):** `correta` 87 (−2), `link_falso` 0, `candidatos_falsos` 15 (−1), `ambigua` 17 (+2), `sem_candidato` 33 (−7), `fora_certa` 19 (+8). **Ray tracer (70): igual** (52 / 0 / 1 / 2 / 10 / 5).
- **Mudaram de categoria exatamente as 10 previstas, e nenhuma outra:**

| Chamada | De | Para | Por quê |
|---|---|---|---|
| HC-05, HC-91, HC-92, HC-93, HC-95, HC-96, HC-97 | `sem_candidato` | `fora_certa` | D1: linha cheia para fora, `basis: import` |
| HC-169 | `candidatos_falsos` | `fora_certa` | D1: o receptor de fora acima do teto |
| HC-107 | `correta` | `ambigua` | D3: `unique`, `SINGLE_SAME_NAME_CANDIDATE`, o alvo certo como candidata |
| HC-110 | `correta` | `ambigua` | D3: `homonym` (2), `SAME_NAME_CANDIDATES`, o alvo certo entre as candidatas |

- **As cheias certas** (`correta` + `fora_certa`) sobem de 100 para 106 no Healthchecks; as 2 `correta` que caem estão na previsão.
- **Os níveis sintéticos:** os 162, iguais à linha de base.
- **A auditoria dos fatos:** 3 fatos passam de "não depende" a "correto", nenhum piora: F2 (`HttpResponseBadRequest`, linha 212), F3 (`HttpResponseBadRequest`, linha 273) e F26 (`path`, linha 35) saem linha cheia para fora (D1). O portão registra e não reprova.
- **O `used_by`**, as identidades das `occKey` e as editions antigas: sem exceção; as editions antigas passam no `verify-graph`, com os arquivos iguais.
- **A `.studio` original:** inalterada (o portão confere; seção 9).

**Para a implementação** [leitura]: a previsão do passo 5d sai daqui, conforme as decisões. Com a C estrita (D1 B), só HC-92, 93, 95, 96 e 97 mudam pela D1. Com a D3 A, HC-107 e HC-110 não mudam. Com a D2 A, HC-11 também vai a `fora_certa`.

## 8. Riscos e achados que o PLANO não previa

1. **O receptor de fora sem nome igual** (1.285) e **acima do teto** (1, HC-169) estão fora da pergunta 1 como escrita (seção 1.1). Entram na D1.
2. **O risco da RD-142 existe também no Python** (seção 4): `apprise.Apprise` contra a classe `Apprise` do projeto.
3. **As baterias de tela:** a C faz a lista "para fora" do `/api/calls` crescer muito e os motivos `NO_CANDIDATE_IN_PROJECT` caírem; as baterias que mostram ou contam esses motivos podem mudar. Só a Parada 2 da implementação vê.
4. **O tamanho da resposta:** até 4.347 entradas a mais na lista `out_of_project` do Healthchecks, somadas por todo o grafo. Por nó, o `/api/calls` mostra só as de cada dono [leitura].
5. **A conta do ray tracer pelo retorno** é 202, e o 4b contou 201 (seção 3.1). Não investiguei.

## 9. O que mudou em cada crate (RD-91) e os dados

- **Nenhuma crate mudou.** `crates/`, `tools/`, as fixtures e a linha de base estão como em `d1f0905`. O protótipo e o medidor viveram só na cópia do scratchpad.
- **A `.studio` original:** antes, Healthchecks `cbf718d99cc626612b94dcfd98b242807913246d3dfdceeb594e1e70d86709a3` (933 arquivos), ray tracer `44c30cc5b50d45d98e8a0fdcb9fab8cade18c05e3ed9f73a95f4201c5d4731ca` (43), `facts.jsonl` `57a5546d7f894a1cc7b0c90e1ccab17af121b67ccbdde0b675bcffbb747685aa`; depois das medições e do portão, **os mesmos três** [verificado].
- **Fica em `%TEMP%`** a cópia da `.studio` com os runs da medição (`librarian-precisao-WDeaTK`); o portão apagou a sua.
- **O repositório:** só este arquivo novo.

## 10. As decisões

Cada uma, em linguagem fácil, vem no chat uma por vez.

- **D1. A opção C:** A (fica lacuna), B (C estrita, 3.061 + 24) ou **C (C ampla, 4.347 + 24; recomendo)**.
  - **Decidido (usuário, 09/12/2026): C, com uma condição.** A regra decide "de fora" quando não acha o módulo nas pastas analisadas (`resolve.rs:1454-1473`). Num projeto analisado em parte (a RD-187 prevê recortar o Polar, se for grande demais), a chamada a um módulo do próprio projeto que ficou fora do recorte sairia linha cheia para fora, falsa. Por isso: (1) a spec do 5d escreve esse limite e pede um teste que o mostre (um pacote do projeto fora das pastas analisadas); (2) a linha do passo do Polar no PLANO diz que a spec dele tem de tratar o recorte: módulo do próprio projeto não analisado sai lacuna, nunca "de fora".
  - **Também para a spec:** a Parada 1 da implementação explica a diferença de 202 contra 201 no ray tracer (seção 3.1) antes de o passo 6 guardar os vereditos.
- **D2. O receptor pelo primeiro nome:** A (fica), **B1 (chamada e índice saem; recomendo)** ou B2 (também o atributo).
  - **Decidido (usuário, 09/12/2026): B1.** Para a spec: (1) registrar o custo: no Healthchecks, 14 linhas cheias certas viram tracejada `unique` com a candidata errada (o `sign` do projeto) mais "fora do projeto"; com a C da D1, 49 ficam lacuna. (2) Na linha do passo do Polar no PLANO: medir quantas chamadas encadeadas a partir de função de fora (ex.: `select(...).where(...)`, `TypeAdapter(...).validate_python(...)`) ficam lacuna por causa da B1, para saber o custo de alcance num projeto FastAPI/SQLAlchemy. Ler o retorno das funções de fora (stubs, typeshed) fica como ideia para depois do passo 8, sem RD.
  - **Recusada:** B2 (o risco do `settings` é do Django; perderia 15 linhas certas sem caso).
- **D3. A linha cheia apoiada numa tracejada:** A (fica), **B (o retorno só de linha cheia, nas duas linguagens; recomendo)** ou C (a dependência registrada).
  - **Decidido (usuário, 09/12/2026): B.** Para a spec: registrar o custo (HC-107 e HC-110 de `correta` a `ambigua`). Na linha do passo do Polar no PLANO: medir quantas linhas cheias deixariam de sair por o tipo vir do retorno de uma chamada tracejada. A C (a dependência registrada) fica como ideia, para reabrir só se o Polar mostrar muitos casos; sem RD.
- **D4. O tipo pelo nome:** A (fica), **B (o escopo descarta o nome de fora; recomendo)** ou C (só pelo escopo).
  - **Decidido (usuário, 09/12/2026): B.** Para a spec: no Python, o nome é descartado sempre que o escopo não o liga à classe (não só quando diz "de fora"); os testes com tipo de fora de mesmo nome nas duas linguagens.
- **D5. O limite do P1:** **A (fica, escrito e testado; recomendo)**, B (a lista da `std`) ou C (o P1 tracejado).
  - **Decidido (usuário, 09/12/2026): A.** O limite escrito na spec e no código, com o teste do 4b; reavaliar num segundo projeto Rust.
- **D6. O passo:** o nome "5d", a spec `spec-05d-endurecer-a-certeza.md`, as duas paradas e a conferência fora da verdade da seção 6. **Recomendo como está.**
  - **Decidido (usuário, 09/12/2026): A.** O sorteio da conferência fora da verdade com semente fixa, registrada no relatório da Parada 1 da implementação.
