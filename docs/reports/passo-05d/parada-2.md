# Passo 5d, Parada 2: o código

**Data:** 09/12/2026. **Base:** `main` em `ed9325f` (a documentação 5d), com a Parada 1 validada pelo usuário em 09/12/2026. Healthchecks em `6c05a7a`, ray tracer em `e38254b`.

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Cada busca por `grep` diz o que ela não pega.

## 0. Resumo

| O quê | Resultado |
|---|---|
| A regra (RD-188 a RD-191, RD-195) | Em `crates/librarian-ingest/src/resolve.rs`, como na Parada 1, sem as chaves de medição. Medida sobre os mesmos runs: **idêntica byte a byte** à medição "todas" da Parada 1, nos dois projetos (16.287 chamadas no Healthchecks, 2.545 no ray tracer) |
| Medido contra previsto | **Igual:** as 4.324 chamadas do Healthchecks e as 24 do ray tracer que a Parada 1 previu, e nenhuma outra |
| Decisões novas desta parada | RD-194 (o executor no portão), RD-195 (o `T::f`), RD-196 (o `getattr` "para fora"), RD-197 (a lista dos builtins e do prelúdio) e RD-198 (a RD-197 alcança a RD-123). Seção 2 |
| RD-197 | Nos dois projetos, **nenhuma resposta muda**: a medição sai idêntica byte a byte. Os 36 nomes do Healthchecks (705 chamadas) e os 4 do ray tracer (17 chamadas) estão nas listas |
| Testes | `cargo test --workspace --locked`: **saída 0, 561 passam, 0 falham, 1 ignorado** (552 do 5c + 9 de `certeza_5d.rs`). 13 asserções antigas ajustadas, em 9 arquivos, cada um com a sua RD (seção 3) |
| Portão de precisão | **APROVADO**, saída 0, com `--previsao`: exatamente as 10 previstas. Rodado três vezes: antes e depois da mudança do executor (RD-194) e com a RD-197. Entre os três, só mudam o registro do executor (HC-95, 96 e 97) e o que identifica cada execução (seção 4) |
| Baterias de tela | As 10, uma rodada isolada cada: **todas passam**, 945 verificações, nenhuma nova tentativa por CDN (seção 5) |
| Tempo e tamanho das rotas | Tempo igual, dentro da variação entre rodadas (Healthchecks −0,3%, ray tracer +1,5%). `/api/calls` do Healthchecks **7,2% menor** (seção 6) |
| Custo da RD-189 | +14 usos possíveis (tracejados) em `ShortHexTimestampSigner.sign`/`.unsign`, a candidata errada, no "quem chama" (seção 7.1) |
| `.studio` original | Inalterada: Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…` (seção 9) |

## 1. O que mudou em cada crate (RD-91) [verificado]

| Crate ou pasta | O que mudou |
|---|---|
| `librarian-ingest`, `src/resolve.rs` | A regra do 5d (seção 1.1). Saiu o campo `functions_by_name`, que só o `binding_targets` antigo usava |
| `librarian-ingest`, `tests/certeza_5d.rs` (novo) | 9 testes: um por caso da spec (item 5), os dois limites e a RD-197 (seção 3.1) |
| `librarian-ingest`, 9 arquivos de teste antigos | 13 asserções ajustadas, cada uma com um comentário citando a sua RD (seção 3.2) |
| `librarian-core`, `librarian-evidence`, `librarian-studio`, `llm-engine` | Nada |
| `tools/precisao/portao.js` | A conferência do executor também lê `out_of_project` (`:294`, RD-194). Não reprova nada; só registra |
| `tools/precisao/previsao-passo-05d.json` (novo) | As 10 mudanças previstas na Parada 1 |
| `docs/plano/spec-05d-endurecer-a-certeza.md` | O estado "validada", a leitura da RD-191 para o `T::f` (RD-195) e o teste dela. Os textos da RD-196 a RD-198 entram no fechamento |

### 1.1 `resolve.rs`, mudança por mudança

- **RD-188, a opção C ampla:** `:2487-2493` (`Scoped::Outside(basis)` dá `RuledOut(basis)` sem pedir uma candidata de mesmo nome) e `:2586` (o receptor de fora também acima do teto).
- **RD-189, o receptor com chamada ou índice:** `:1153-1158`. O `module()` devolve `None` quando o receptor tem `(` ou `[`, e a regra de sempre do `x.m()` decide.
- **RD-190, o tipo pelo retorno só de linha cheia:** `binding_targets`, `:1356-1367`. A chamada que liga o receptor só dá o retorno quando é `Linked` com um alvo, sem ser `unique` nem `trait`, e sem ser produção chegando a teste. A doc de `binding_return` (`:1321`) diz o mesmo.
- **RD-191 e RD-195, o tipo escrito pelo escopo:**
  - `T::f`, em `:814-822`: o `T` de fora só é descartado quando colide com um tipo do projeto de mesmo nome.
  - O ramo dos nomes, em `:839-845`.
  - O método novo `written_by_scope`, em `:858-875`: no Python, a classe escrita pelo escopo; no Rust, o `rust_type_at` do tipo escrito.
- **RD-192, o limite do P1:** escrito na doc de `path_types`, `:882-886`. O teste do 4b que o fixa continua (`tipo_escrito_4b.rs`, `limit_p1_a_method_of_the_type_itself_is_not_known`).
- **Limite da RD-188** (o pacote do projeto fora das pastas analisadas sai "de fora"): escrito na doc de `project_module`, `:1531-1535`.
- **RD-197, as listas:**
  - `PYTHON_BUILTINS`, em `:120-147`, da documentação do Python 3.13.18: `functions.html`, `constants.html` com os nomes do `site`, e `exceptions.html` com os apelidos de `OSError`.
  - `RUST_PRELUDE`, em `:149-158`, da documentação da `std` 1.100.1: o prelúdio v1 mais os três que o 2021 acrescenta. O ray tracer usa `edition = "2021"`.
  - Um nome que nenhum escopo liga só sai "para fora" quando está na lista; fora dela, `Scoped::Nothing`, que vira lacuna `NO_CANDIDATE_IN_PROJECT`. Está em `:2103-2108` (Python) e `:2237-2242` (Rust). A doc de `python_name` (`:2068-2069`) e o comentário do `resolve` (`:2488`) dizem o mesmo.
  - **De onde vieram as listas:** um agente leu as páginas. Na primeira leitura da página de exceções, 11 nomes vieram de um resumo dela, e não do texto lido palavra por palavra: os avisos de `PendingDeprecationWarning` a `EncodingWarning`, mais `BaseExceptionGroup` e `ExceptionGroup`. **Relidos antes do validado** (seção 12): estão todos no texto da página, palavra por palavra. Nenhum deles aparece nos dois projetos [verificado, `nomes-scope.js`].
  - **A base de uma classe** (`base()`, `:1730`) já tratava `Nothing` e `Outside` do mesmo jeito. Ali nada muda [verificado: lido].

## 2. As decisões desta parada

| RD | O que decide | Origem |
|---|---|---|
| RD-194 | O executor no portão: a conferência também lê `out_of_project` (opção B), com a condição de rodar o portão antes e depois e mostrar que só o registro do executor muda | Parada 1, item 7.4. O texto vem do usuário no fechamento |
| RD-195 | O `T::f`: o tipo de fora só é descartado quando colide com um tipo do projeto de mesmo nome; o que não colide (`Vec::new()`) continua afastando os métodos do projeto | Parada 1, item 7.1. O texto vem do usuário no fechamento |
| RD-196 | O `getattr`, `setattr`, `hasattr` e `delattr` que a regra não liga saem "para fora" (`scope`, RD-188), com o `DYNAMIC_ACCESS` ao lado (RD-164). Recusada: B (os quatro nomes viram exceção e continuam lacuna: o mesmo conhecimento daria respostas diferentes, contra a RD-188) | Esta parada, seção 3.2 |
| RD-197 | Um nome que nenhum escopo liga só sai "para fora" quando é da lista dos builtins do Python ou do prelúdio do Rust, de fonte com versão fixa citada no código. Fora da lista, lacuna `NO_CANDIDATE_IN_PROJECT`. Recusada: A (um nome inexistente sairia "para fora" com `basis` `scope`, sem distinção de um builtin: seria deduzir pela ausência, e o G3 existe para impedir isso) | Esta parada, a partir do teste do G3 |
| RD-198 | A RD-197 alcança a RD-123 no caso do nome que nenhum escopo liga, fora da lista da linguagem, com declaração de mesmo nome no projeto: vira lacuna. Nos dois projetos, nenhum caso assim. Recusada: B (a RD-197 só sem declaração de mesmo nome: a resposta voltaria a depender de coincidência de nome, contra a RD-188) | Esta parada, seção 3.2 |

## 3. Os testes [verificado]

`cargo test --workspace --locked`: **saída 0; 561 passam, 0 falham, 1 ignorado.** Log em `C:\Users\beatl\AppData\Local\Temp\claude\s\671487535244\scratchpad\5d\cargo-test-6.log`.

Na primeira rodada apareceu uma falha só, a do 5b. O `cargo test` para no primeiro arquivo de teste que falha; com `--no-fail-fast`, apareceram as outras.

### 3.1 Os 9 de `crates/librarian-ingest/tests/certeza_5d.rs`

| Teste | O caso | Contra o código de antes |
|---|---|---|
| `option_c_what_the_scope_binds_outside_goes_out_without_a_same_named_declaration` | um caso por classe da opção C: nome importado de fora (`redirect`), builtin (`len`), prelúdio (`Some`), `use` de outra crate (`swap`), receptor importado de fora (`json.dumps(x)`) e acima do teto (`Thread.__init__(self)`, 9 classes + 1) | falha |
| `limit_a_package_of_the_project_outside_the_analysed_folders_is_from_outside` | o limite da RD-188: `fora/util.py` fora de `inputs`, `ajuda()` sai `out:import`. Mostra o limite sem consertá-lo | falha |
| `a_receiver_with_a_call_or_an_index_is_not_decided_by_its_first_name` | RD-189: `now().replace(…)` e o índice viram lacuna; `TimestampSigner().sign("a")` vira tracejada; `os.path.join(…)` continua `out:import` | falha |
| `a_return_types_the_receiver_only_from_a_full_link_python` | RD-190: o retorno de uma linha cheia tipa; o de `unique` e o de homônimos não | falha |
| `a_return_types_the_receiver_only_from_a_full_link_rust` | RD-190 no Rust | falha |
| `a_type_from_outside_with_the_name_of_a_type_of_the_project_is_not_that_type_rust` | RD-191 no Rust: `use outra::Ponto` não é o `Ponto` do projeto (`p.mede()`, `Ponto::new`) | falha (antes, **linha cheia falsa** em `p.mede()`) |
| `a_type_from_outside_that_no_type_of_the_project_has_still_rules_out_rust` | RD-195: `Vec::new()` continua `out:type` | passa (a resposta não muda, como pedido) |
| `a_written_type_counts_only_as_the_scope_binds_it_to_the_class_python` | RD-191 no Python: `Apprise` de fora, um apelido local e uma variável | falha (antes, **linha cheia falsa** em `a.adiciona(1)`) |
| `a_name_no_scope_binds_goes_out_only_when_a_builtin_or_of_the_prelude` | RD-197 e RD-198: `ajudante()` (nome que ninguém define), `uso()` (só métodos `Peca.uso` e `Outra.uso` no projeto) e, no Rust, `gerado()`: os três são lacuna | não medido contra o código de antes (o teste entrou depois da RD-197) [leitura: no código de antes, `uso()` sairia `out:scope`] |

O G3 (`tests/g3.rs`) cobre o nome que ninguém define no Python e **não mudou**.

### 3.2 Os 13 ajustes em testes antigos

Cada um com um comentário `Step 5d (RD-…)` ao lado.

| Arquivo:linha | Antes | Agora | RD |
|---|---|---|---|
| `declaracoes_5b.rs:160-167` | `getattr`/`hasattr` em `unresolved`, `NO_CANDIDATE_IN_PROJECT` | Na mesma ocorrência: em `out_of_project`, `full`, `scope`, fora de `unresolved`, sem `NO_CANDIDATE_IN_PROJECT`; e o `DYNAMIC_ACCESS` presente (linha 159, os três avisos) | RD-196 (RD-188, RD-164) |
| `tipos_2_3a.rs:392` | `a.notify()`, `Apprise` de fora: linha cheia `type` | tracejada `unique` | RD-191 |
| `resolve_forma.rs:377` | `TimestampSigner().sign(1)`: para fora, `import` | tracejada `unique` (`Admin.sign`) | RD-189 |
| `retorno_2_3c.rs:459` | `igual()` duas vezes, as duas devolvendo `Pedido`: linha cheia `type` | homônimos | RD-190 (seção 7.2) |
| `marca_4.rs:168` | `pycurl.Curl()`: lacuna | para fora, `import`, sem candidata afastada | RD-188 |
| `dono_2_3b.rs:190-201` | "cada chamada contada uma vez" sobre ligações e lacunas | também sobre `out_of_project`; os dois `open(…)` agora saem para fora | RD-188 |
| `escopo_2_4a.rs:484` | `tarde` (usado no módulo antes de ser definido): para fora, `scope` | lacuna | RD-197, RD-198 |
| `escopo_2_4a.rs:549` | `livre` no Rust, não visível: para fora, `scope` | lacuna | RD-197, RD-198 |
| `escopo_visivel_2_4a.rs:340` | `escondida`, aninhada em outra função: para fora | lacuna | RD-197, RD-198 |
| `escopo_visivel_2_4a.rs:346` | `da_classe`, do corpo da classe: para fora | lacuna | RD-197, RD-198 |
| `escopo_visivel_2_4a.rs:355` | `escondida` no Rust: para fora | lacuna | RD-197, RD-198 |
| `escopo_visivel_2_4a.rs:369` | `importada` sem o `use`: para fora | lacuna | RD-197, RD-198 |
| `resolve_forma.rs:404-406` | `gravar()`, só um método tem o nome: para fora | lacuna | RD-197, RD-198 |

**Antes de ajustar os seis da RD-198** [verificado]: nenhum dos nomes (`tarde`, `livre`, `escondida`, `da_classe`, `importada` e `gravar`) está nas listas. Busquei `"<nome>"` exato no texto das duas constantes. O caso "builtin com declaração de mesmo nome no projeto" existe em outro teste: `drop(Guard)` contra `impl Drop for Guard::drop` (`resolve_forma.rs:411-412`). Ele **continua "para fora"** e passa.

**O `DYNAMIC_ACCESS` não some em lugar nenhum** (a condição da RD-196):
- **No teste** [verificado]: os três avisos continuam presentes.
- **No código** [verificado: lido]: o aviso sai do mesmo jeito nos dois ramos, o "para fora" (`graph/v2.rs:661`) e a lacuna (`:672`). Ele só sumiria se a chamada virasse ligação.
- **Na população do Healthchecks** [verificado, `dados/parada-2/dinamicos.js`]: as 12 chamadas a esses nomes (6 `getattr`, 4 `hasattr` e 2 `setattr`) passam de lacuna a "para fora". Nenhuma vira ligação. A busca é pelo texto da chamada: não pega um `getattr` chamado por outro nome (`g = getattr; g(…)`).
- **No portão:** ele não confere esse aviso.
- **`setattr` e `delattr` nos testes do 5b:** os testes do 5b não os cobrem, então não acrescentei nada.

## 4. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --previsao tools/precisao/previsao-passo-05d.json`, com o `target/release` do repositório, três vezes:

| Execução | Código | Resultado |
|---|---|---|
| Antes do executor | a regra do 5d, `portao.js:294` como estava | **APROVADO**, saída 0 |
| Depois do executor | a mesma regra, `portao.js:294` lendo também `out_of_project` (RD-194) | **APROVADO**, saída 0 |
| Com a RD-197 | a regra com as listas | **APROVADO**, saída 0 |

Em todas, exatamente as 10 mudanças previstas: HC-05, 91, 92, 93, 95, 96, 97 e 169 vão para `fora_certa`; HC-107 e HC-110 vão de `correta` a `ambigua`; nenhuma no ray tracer.

**A condição da RD-194** ([dados/parada-2/portao-executor-diff.txt](dados/parada-2/portao-executor-diff.txt), comparação campo a campo dos dois `resultado.json` com [dados/parada-2/diff-portao.js](dados/parada-2/diff-portao.js)). Só difere:
- `quando` e os dois `run_novo`;
- o executor do **HC-95** (`Command.__init__`, `hc/api/management/commands/sendalerts.py:61`), do **HC-96** (`CreateHelper.__init__`, `hc/lib/webauthn.py:18`) e do **HC-97** (`GetHelper.__init__`, `hc/lib/webauthn.py:53`), que passam de "não mostra" a "mostra".

Nada mais difere: o veredito, as categorias das 171 chamadas da amostra do Healthchecks e das 70 do ray tracer, os 162 níveis, os 26 fatos, a amostra de usos e o `used_by`. O HC-94 já mostrava. O ray tracer não tem executores.

**A RD-197** ([dados/parada-2/portao-rd197-diff.txt](dados/parada-2/portao-rd197-diff.txt)): contra a execução anterior, só mudam o hash das fontes e dos binários, `quando` e os `run_novo`.

## 5. As baterias de tela [verificado]

`bash docs/reports/baterias/dados/rodadas.sh <pasta> 1 <as 10>`, uma rodada isolada de cada ([dados/parada-2/baterias-resumo.txt](dados/parada-2/baterias-resumo.txt)). Rodaram com a regra do 5d antes da RD-197. **Antes do validado, as 10 rodaram de novo com o binário da RD-197** (seção 12): o mesmo resultado, com o tempo de cada uma na casa de ±5 s.

| Bateria | Verificações | Passam | Tempo |
|---|---:|---:|---:|
| 2.1 | 51 | 51 | 25 s |
| 2.2 | 56 | 56 | 31 s |
| 2.3 | 84 | 84 | 42 s |
| 2.3b | 102 | 102 | 57 s |
| 2.4a | 88 | 88 | 38 s |
| 2.4c | 193 | 193 | 267 s |
| 2.4d-0 | 240 | 240 | 277 s |
| 2.4d | 71 | 71 | 58 s |
| g3 | 14 | 14 | 5 s |
| tela-estado | 46 | 46 (1 linha "pulada", a parte B de sempre) | 7 s |

Nenhuma nova tentativa por CDN. Isso confirma a previsão da Parada 1 (seção 6): as 10 passam sem mudança.

## 6. O tempo e o tamanho das rotas (o risco da spec) [verificado]

O método do 5b (`docs/reports/passo-05b/parada-2.md`, seção 4.2): `/api/calls` e `/api/used-by` em profundidade 1 para cada símbolo, sobre a mesma cópia da `.studio` da Parada 1 (runs `20261209-133407` e `20261209-133416`). São os 300 primeiros símbolos do Healthchecks e os 819 do ray tracer, em duas rodadas alternadas por binário.
- **O binário "antes"** é o código do `HEAD` (`ed9325f`), compilado numa cópia à parte. Ela é igual ao `HEAD` nos 107 `.rs`, a menos dos finais de linha e do medidor só de leitura da Parada 1.
- **O binário "5d"** é o do repositório, já com a RD-197.

O script e a saída: [dados/parada-2/tempo-rotas.js](dados/parada-2/tempo-rotas.js) e [dados/parada-2/tempo-rotas.txt](dados/parada-2/tempo-rotas.txt).

| | Antes (rodadas 1 e 2) | 5d (rodadas 1 e 2) | Diferença |
|---|---|---|---|
| Healthchecks, 600 pedidos | 145,5 s e 145,1 s | 144,4 s e 145,2 s | −0,3% |
| Ray tracer, 1.638 pedidos | 41,4 s e 40,7 s | 41,5 s e 41,9 s | +1,5% |
| `/api/calls`, Healthchecks (bytes) | 3.345.374 | 3.104.048 | **−7,2%** |
| `/api/calls`, ray tracer (bytes) | 4.708.568 | 4.695.996 | −0,3% |
| `/api/used-by`, Healthchecks (bytes) | 12.487.577 | 12.497.408 | +0,08% |
| `/api/used-by`, ray tracer (bytes) | 17.041.040 | 17.040.996 | 0,0% |

- **O tempo** fica dentro da variação entre rodadas. O 5d não acrescenta custo [leitura: a regra nova só lê fatos que o `Resolver` já tem].
- **O tamanho** cai. No Healthchecks, em `/api/calls`, `unresolved` vai de 1.036 a 609 e `out_of_project` de 12 a 439. Na amostra, 427 lacunas viram "para fora". A entrada "para fora" é menor que a lacuna, que traz o seu aviso `NO_CANDIDATE_IN_PROJECT` [leitura].
- **As ligações** de `/api/calls` ficam iguais (841 e 1.919). O "quem chama" do Healthchecks sobe de 2.392 para 2.406, +14 (seção 7.1).

O risco da spec ("a lista `out_of_project` maior") se confirma no número de entradas, mas a resposta fica menor, e o tempo não muda.

## 7. Os custos

### 7.1 RD-189: 14 usos possíveis novos na candidata errada [verificado]

As 14 chamadas `TimestampSigner().sign(…)`/`.unsign(…)` do Django (o receptor é o resultado de uma chamada a uma classe de fora) deixaram de sair "para fora". Agora caem na regra de sempre do `x.m()`: tracejadas, `unique`, `SINGLE_SAME_NAME_CANDIDATE`, com a única candidata de mesmo nome do projeto, `ShortHexTimestampSigner.sign`/`.unsign` (`hc/lib/signing.py`). **É a candidata errada:** o `TimestampSigner` é do Django.

No "quem chama" ([dados/parada-2/usos-signer.js](dados/parada-2/usos-signer.js), a saída do 5d em [dados/parada-2/usos-signer-5d.txt](dados/parada-2/usos-signer-5d.txt)):

| Método | Antes | 5d | Os novos |
|---|---:|---:|---|
| `ShortHexTimestampSigner.sign` | 10 | 22 | +12: `hc/accounts/decorators.py:43` e `:48`, `hc/accounts/models.py:134`, `hc/accounts/tests/test_change_email_verify.py:23`, `hc/accounts/tests/test_check_token.py:16`, `hc/accounts/tests/test_sudo_mode.py:35`, `:48` e `:61`, `hc/accounts/tests/test_unsubscribe_reports.py:20`, `:39` e `:61` (`signing.TimestampSigner(salt="reports")`), `hc/test.py:76` |
| `ShortHexTimestampSigner.unsign` | 7 | 9 | +2: `hc/accounts/decorators.py:21`, `hc/accounts/models.py:138` |

- **São tracejadas:** a resposta não afirma; diz "pode ser", com o motivo. O percurso para nelas até o passo 7 (RD-36, RD-53).
- **Na amostra da medida de tempo**, os dois métodos estão nas posições 60 e 61 dos 300 primeiros símbolos. As +14 ligações do "quem chama" ali são exatamente estas.

### 7.2 RD-190: homônimos que concordam no retorno [verificado]

No teste `retorno_2_3c.rs:459`, `igual()` está declarado duas vezes e as duas devolvem `Pedido`. O tipo do receptor `d` era, portanto, certo. Com a RD-190, só uma linha cheia dá o retorno, e esse caso também saiu: `d.fechar()` passa de linha cheia `type` (`Pedido.fechar`) a homônimos (`Nota.fechar | Pedido.fechar`).

**Fica como ideia, sem RD:** "homônimos que concordam no retorno". A reabrir no 5e se o Polar mostrar muitos casos. Nos dois projetos de hoje, a Parada 1 mediu a mudança 3 inteira (seção 2.3 de `parada-1.md`).

## 8. O que conferir no editor

| Arquivo:linha | O que deve aparecer |
|---|---|
| `crates/librarian-ingest/src/resolve.rs:120-158` | As duas listas, cada uma com a fonte e a versão na doc |
| `crates/librarian-ingest/src/resolve.rs:2103-2108` e `:2237-2242` | "Para fora" só com o nome na lista; senão, `Scoped::Nothing` |
| `crates/librarian-ingest/src/resolve.rs:1153-1158` | O `return None` do receptor com `(` ou `[` (RD-189) |
| `crates/librarian-ingest/src/resolve.rs:1356-1367` | O `binding_targets` só com linha cheia (RD-190) |
| `crates/librarian-ingest/src/resolve.rs:814-822`, `:839-875` | O `T::f` (RD-195) e o `written_by_scope` (RD-191) |
| `crates/librarian-ingest/src/resolve.rs:882-886`, `:1531-1535` | Os dois limites escritos (RD-192 e RD-188) |
| `crates/librarian-ingest/tests/certeza_5d.rs` | Os 9 testes da seção 3.1 |
| `crates/librarian-ingest/tests/declaracoes_5b.rs:159-167` | As duas coisas na mesma ocorrência (RD-196) |
| `tools/precisao/portao.js:289` e `:294` | O comentário com a RD-194 e o `...(answer.out_of_project ?? [])` |

## 9. A `.studio` original [verificado]

Conferida no início da sessão, depois da Parada 1 e agora: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43) e `facts.jsonl` `57a5546d…`, iguais. As três execuções do portão também conferiram (`studio_original.inalterado: true`). Toda medição foi feita sobre cópias: `%TEMP%\librarian-precisao-ZBIwIe` e as cópias do próprio portão.

## 10. O que fica para o fechamento

- **A linha de base:** regravar com `--gravar-base` só com a sua aprovação, mostrando o diff antes.
- **As decisões:** as RD-194 e RD-195 (com o texto que você vai passar) e as RD-196 a RD-198 em `docs/plano/decisoes.md`. Os intervalos "RD-1 a RD-…" no `CLAUDE.md`, no `00-estado.md`, no `decisoes.md` e no `PLANO.md` passam a ir até a RD-198.
- **A spec:** o texto da RD-196 a RD-198 nos itens que eles tocam (a opção C, os testes e os riscos: a linha 69, sobre o nome posto por `globals()`/`exec`, muda com a RD-197).
- **O resto:**
  - a linha "Testes" da tabela de comandos do `CLAUDE.md` (561);
  - o `00-estado.md`;
  - o commit, sem coautoria, depois do "validado";
  - o push só quando você pedir, e o CI pela API pública.

## 11. Os dados desta parada

Em [dados/parada-2/](dados/parada-2/). Os caminhos do scratchpad estão escritos nos scripts.
- **`diff-portao.js`:** compara dois `resultado.json` do portão campo a campo. As saídas estão em `portao-executor-diff.txt` e `portao-rd197-diff.txt`.
- **`dinamicos.js`:** as chamadas a `getattr`/`setattr`/`hasattr`/`delattr`, antes e depois.
- **`nomes-scope.js`:** os nomes que saem "para fora" pelo escopo, por projeto.
- **`tempo-rotas.js` e `tempo-rotas.txt`:** o tempo e o tamanho das rotas.
- **`usos-signer.js` e `usos-signer-5d.txt`:** o "quem chama" dos dois métodos do signer.
- **`baterias-resumo.txt`:** o resumo das 10 baterias; **`baterias-rd197-resumo.txt`:** o da segunda rodada, com a RD-197.

## 12. As conferências antes do validado [verificado]

Pedidas pelo usuário depois da Parada 2:

1. **A lista do Python (`resolve.rs:120-147`).** A página `https://docs.python.org/3.13/library/exceptions.html` existe e mostra "Built-in Exceptions — Python 3.13.18 documentation". O agente releu a página inteira, em duas partes: o texto passou do tamanho de uma leitura. Os 11 nomes que tinham vindo do resumo estão no texto, palavra por palavra, cada um como entrada documentada (`_exception_ PendingDeprecationWarning[¶]` e assim por diante; `BaseExceptionGroup(_msg_, _excs_)` e `ExceptionGroup(_msg_, _excs_)`). As seções de avisos e de grupos de exceções não têm outra classe além das da lista. Nada mudou no código, nem em comentário.
2. **As baterias com o binário da RD-197.** A g3 (o projeto sintético do `missing_helper`) e as outras 8 que montam um projeto sintético: a busca por pasta temporária nos arquivos `tela-*.js` acha todas menos a `tela-estado`, que também rodou. Uma rodada isolada de cada: **as 10 passam**, 945 verificações, nenhuma nova tentativa por CDN ([dados/parada-2/baterias-rd197-resumo.txt](dados/parada-2/baterias-rd197-resumo.txt)). A busca é pelo texto do script: uma bateria que monte o projeto de outro jeito não apareceria nela, mas as 10 rodaram de qualquer forma.

**A conferência fora da verdade da Parada 1 (RD-193):** extraída pelo agente (`conferir.js`), conferida pelo usuário sobre a tabela (RD-155).

## 13. O fechamento: a linha de base [verificado]

**O portão sobre as fontes finais** (`801faa6b…`, 244 arquivos: entrou o `tests/certeza_5d.rs`), com `--previsao tools/precisao/previsao-passo-05d.json` e `--gravar-base` num arquivo à parte: **APROVADO**, saída 0, as 10 previstas e nenhuma outra. A `.studio` original saiu inalterada.

**O diff, mostrado ao usuário antes de gravar** ([dados/parada-2/linha-de-base-diff.txt](dados/parada-2/linha-de-base-diff.txt), 61 linhas):
- **Os runs:** os ids dos dois.
- **A amostra do Healthchecks, só as 10 previstas:**
  - HC-05, 91, 92, 93, 95, 96 e 97 passam de `sem_candidato` a `fora_certa`;
  - HC-169 passa de `candidatos_falsos` a `fora_certa`;
  - HC-107 e HC-110 passam de `correta` a `ambigua`.
- **As contagens da amostra, da parte C, da população e da estimativa.**
- **A invariante do `used_by`:** de 2.156 a 2.160, com 0 exceções.
- **Os fatos:** F2, F3 e F26 passam de "não depende" a "correto".

Não mudam o ray tracer (só o id do run), os 162 níveis, a amostra de usos, os outros 23 fatos e o `link_falso`, que continua 0.

**Gravada por cima de `tools/precisao/linha-de-base.json`** com a aprovação do usuário (09/12/2026). Daqui em diante, o `previsao-passo-05d.json` sai de uso (`tools/precisao/README.md`, linha do `--previsao`).

### 13.1 Os campos `categoria_antes_do_passo4` e `categoria_regra_anterior` [verificado: lido em `tools/precisao/portao.js`]

**O que são:** as duas são a classificação antiga aplicada à resposta de hoje, e não a resposta de antes (`portao.js:285`).
- **`categoria_antes_do_passo4`** é `classifyBefore4(before4(a), verdade)`. O `classifyBefore4` (`:34-57`) é a régua de antes da RD-130.
- **`categoria_regra_anterior`** é `classifyBefore40(before4(a), verdade)`. O `classifyBefore40` (`:88-107`) é a régua de antes da DEC-40, congelada.
- **A resposta `a`** é a do binário que está rodando. O `before4` (`:84`) só traduz uma resposta "para fora" para `no_candidate_in_project` sem alvos, como as regras de antes a liam. Uma tracejada `unique` fica como ligada.
- **Para que servem:** o relatório do portão usa os dois campos para mostrar onde as réguas novas divergem das antigas (`:438` e `:445-449`).

**Por que mudaram em HC-110 e HC-169:** porque a resposta de hoje mudou, e as réguas antigas a leem de outro jeito.
- **HC-110:** a resposta passou de `type` com dois alvos (`Member.can_accept`) a `homonym`. Nas duas réguas antigas, um homônimo com a verdade entre as candidatas é `ambigua` (`:46` e `:100`). Antes, era uma ligação `type` com um alvo mostrado (o `(2)` é o número de candidatas), o certo: `correta` (`:54` e `:104`).
- **HC-169:** a resposta passou de `above_candidate_limit` (30) a "para fora". O `before4` a lê como `no_candidate_in_project`, que nas duas réguas é `sem_candidato` (`:44` e `:98`). Antes, acima do teto e com a verdade "de fora" (sem `alvo`), era `candidatos_falsos` (`:45` e `:99`).

**Por que não mudaram nas outras oito:**
- **As sete que vão para `fora_certa`:** eram lacuna e agora saem "para fora". O `before4` as lê de novo como `no_candidate_in_project`, então `sem_candidato` antes e depois.
- **HC-107:** passou de `type` a tracejada `unique`. O `before4` não mexe numa `unique`, e as réguas antigas a leem como ligada a um alvo certo, então `correta` antes e depois.

Só registro: o portão não mudou.
