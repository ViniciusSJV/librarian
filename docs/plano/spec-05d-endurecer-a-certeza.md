# Spec do passo 5d: endurecer a certeza

**Estado:** validada pelo usuário em 09/12/2026 (RD-188 a RD-193).

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md), [spec-04](spec-04-marca-de-teste-e-unique.md) (a classificação do portão com `fora_certa`) e [spec-04b](spec-04b-tipo-escrito.md) (os padrões P1 a P6 e a trava do P5). Relatório [docs/reports/documentacao-5d/parada-1.md](../reports/documentacao-5d/parada-1.md): as medições, o protótipo e o portão com as escolhas ligadas (seções 1 a 7).

## Objetivo

Responder às cinco perguntas que eram "decidir antes do passo 7" (RD-156), antes de o passo 6 guardar as decisões da regra como imutáveis (RD-52). A regra passa a afirmar "vai para fora" sempre que o escopo sabe, e deixa de afirmar linha cheia onde ela se apoia em adivinhação: o que uma função de fora devolve, uma chamada tracejada, um tipo achado só pelo nome.

## RD que cumpre

RD-156 (o passo); RD-123 (a opção C e o limite do receptor), RD-139, RD-142, RD-144 (as perguntas). O que a documentação 5d decidiu: RD-188 a RD-193 (as D1 a D6 da Parada 1). O que a Parada 1 da implementação decidiu: RD-194 (o registro do executor no portão) e RD-195 (o `T::f`). O que a Parada 2 decidiu: RD-196 (o `getattr` e afins), RD-197 (a lista fixa da linguagem) e RD-198 (a RD-197 alcança a RD-123).

## Dependências

Depende do 5c. Depois dele vem o 5e, o servidor do Polar como terceiro projeto de teste (RD-187), e o passo 6 depende dos dois.

## Por que (as medições)

Da Parada 1 da documentação 5d [verificado com um protótipo, numa cópia, sobre runs novos: Healthchecks 16.287 chamadas, ray tracer 2.545]:

- **(1) A opção C:** o escopo liga a chamada a algo de fora e o projeto não tem nome igual. Ela sai lacuna, quando a mesma chamada, com nome igual no projeto, sai linha cheia para fora desde o passo 4.
  - Nome simples: Healthchecks 3.061 (2.356 por import, 705 builtins), ray tracer 24 (16 do prelúdio, 8 do `use` da `std`).
  - Receptor importado de fora sem nome igual: Healthchecks 1.285.
  - Receptor importado de fora acima do teto: 1 (`hc/lib/emails.py:19`).
  - Nenhum import é do projeto (todas as raízes conferidas) e os 36 builtins são do Python.
- **(2) O receptor pelo primeiro nome** (`resolve.rs:1072-1110`, a cabeça em `:1076`): no Healthchecks, 69 chamadas com uma chamada no receptor (21 hoje linhas cheias para fora, 48 lacunas) e 1 com índice. Nenhuma devolve objeto do projeto hoje.
- **(3) A linha cheia apoiada numa tracejada:** Healthchecks 5 de 16 linhas cheias tipadas pelo retorno (4 sobre `unique`, 1 sobre `homonym`); ray tracer 0 de 202 (o 4b contou 201). As 5 estão certas.
- **(4) O tipo pelo nome** (`resolve.rs:792`, `:779`):
  - Rust: 0 casos em que o escopo diz "de fora" e o nome aponta para o projeto.
  - Python: 4 chamadas em que o nome erra, nenhuma ligada hoje. Entre elas, `a = apprise.Apprise()` contra `class Apprise` do projeto (`hc/integrations/apprise/transport.py:16`, `:28`, `:34`).
  - O risco no Python passa por `fits` (`:1015`), que aceita qualquer método de classe, e chega à linha cheia `type` em `:2438`.
- **(5) O limite do P1:** só `impl Equivalence<f64> for f64` (ray tracer, `src/equivalent.rs:11`), com 43 linhas cheias, nenhuma colidindo com método do `f64`.

## O que muda

1. **A opção C ampla (RD-188).** Vira linha cheia para fora (alvo `OUT_OF_PROJECT`), haja ou não nome igual no projeto:
   - a chamada que o escopo liga a algo de fora: `basis` `import` (import de fora, `use` de outra crate) ou `scope` (builtin, prelúdio);
   - **o `scope` só da lista fixa da linguagem (RD-197):** os builtins do Python 3.13.18 e o prelúdio 2021 da `std` 1.100.1, com a fonte citada no código (`PYTHON_BUILTINS` e `RUST_PRELUDE`, `resolve.rs:120-158`). Um nome que nenhum escopo liga e que não está na lista fica lacuna `NO_CANDIDATE_IN_PROJECT`, também com declaração de mesmo nome no projeto (RD-198, que alcança a RD-123);
   - **o `getattr`, `hasattr`, `setattr` e `delattr` (RD-196):** saem para fora por `scope`, com o aviso `DYNAMIC_ACCESS` (RD-164) ao lado, na mesma ocorrência;
   - a chamada com o receptor importado de fora, também acima do teto: `basis` `import`.

   Hoje a regra pede nome igual em `resolve.rs:2412` (`same_named`) e em `:2508` (`!all.is_empty()`).
2. **O receptor com uma chamada ou um índice não é decidido pelo primeiro nome (RD-189).** O `module` não liga o receptor a um import quando ele tem uma chamada ou um índice (`now().replace()`, `TimestampSigner().sign()`, `mail.outbox[1].subject.startswith()`); a chamada cai na regra do `x.m()`. O receptor com atributo (`os.path.join`, `User.objects.get`) continua pelo primeiro nome.
3. **O tipo pelo retorno só de uma linha cheia, nas duas linguagens (RD-190).** A chamada que liga o receptor dá o seu retorno só quando é linha cheia: um alvo, pelo tipo, o receptor, o import ou o escopo, e não produção chegando a teste. É a trava do P5 (RD-137, `binding_targets`, `resolve.rs:1286`) estendida a toda chamada que liga um receptor, no Python e no Rust. Sem ela, a chamada cai na regra de sempre, com os motivos que já existem (`SINGLE_SAME_NAME_CANDIDATE`, `SAME_NAME_CANDIDATES`). Nenhum motivo novo no catálogo.
4. **O tipo escrito do receptor pelo escopo (RD-191):**
   - **Rust:** o tipo achado pelo nome (`receiver_types`, `resolve.rs:792`; `T::f`, `:779`) é descartado quando o escopo diz que o nome é de fora (`rust_type_at` dá `Outside`). Quando o escopo não decide, fica o nome, como hoje (o caminho inteiro `crate::a::T`, que o escopo não lê).
   - **A leitura para o `T::f` (RD-195, Parada 1 da implementação):** o `T` de fora só é descartado quando colide com um tipo do projeto de mesmo nome. Um `T` de fora que não colide (`Vec::new()`, `String::from(…)`) não acha tipo nenhum do projeto e continua como está: afasta os métodos dos tipos do projeto (`fits`, `type_rules_out`), e a resposta não muda.
   - **Python:** o nome é descartado **sempre que o escopo não o liga à classe** (`class_named` não acha a classe), não só quando diz "de fora".
5. **Os testes:**
   - **A opção C:** um caso por classe (nome importado de fora, builtin, prelúdio, `use` de outra crate, receptor importado de fora sem nome igual, receptor de fora acima do teto).
   - **O limite da C (RD-188):** um pacote do projeto fora das pastas analisadas sai "de fora". O teste mostra o limite, não o conserta.
   - **A RD-189:** o receptor com chamada e com índice; o receptor com atributo continua de fora.
   - **A RD-190:** Python e Rust, `x = f(); x.m()` com `f` ligada por `unique` e por `homonym`.
   - **A RD-191:** um tipo de fora de mesmo nome de um tipo do projeto, nas duas linguagens; no Python, também o alias local (`Data = dict[…]`) e a variável (`Project = apps.get_model(…)`).
   - **A RD-195:** um tipo de fora que não colide (`Vec::new()`), com a resposta igual à de antes.
   - **A RD-196:** o teste do 5b (`declaracoes_5b.rs`) confere, na mesma ocorrência, a chamada para fora por `scope` e o `DYNAMIC_ACCESS` presente.
   - **A RD-197 e a RD-198:** um nome que ninguém define (o G3, que não muda; `ajudante()`; no Rust, `gerado()`) e um fora da lista com declaração de mesmo nome (`uso()`) ficam lacuna; um nome da lista com declaração de mesmo nome (`drop(Guard)`) continua para fora.
   - **O limite do P1 (RD-192):** o teste do 4b continua (`crates/librarian-ingest/tests/tipo_escrito_4b.rs`, `x.floor()` com `impl Arredonda for f64`).

## O que não muda

- As fixtures e a verdade validada (RD-57, RD-21). A conferência fora da verdade (Parada 1) não entra nas fixtures.
- O catálogo e o contrato: os motivos, o alvo `OUT_OF_PROJECT` e os `basis` `import` e `scope` já existem.
- **O P1 (RD-192):** continua como o 4b o deixou, com o limite escrito na spec e no código (comentário em `path_types`), e com o teste do 4b. Reavaliar num segundo projeto Rust.
- O receptor com atributo (RD-189): continua pelo primeiro nome.
- O percurso, o visto, o guardar das ligações (passo 6).

## Os limites que ficam (escritos aqui e no código)

- **"De fora" é "não achado nas pastas analisadas"** (RD-188; `module_file`, `project_module`, `resolve.rs:1454-1473`). Num projeto analisado em parte, a chamada a um módulo do próprio projeto que ficou fora das pastas analisadas sai linha cheia para fora, falsa. Nos dois projetos de hoje, nenhum caso. O passo do Polar (5e, RD-187) trata o recorte.
- **Um nome posto por `globals()`, `exec` ou `builtins`** (RD-197): fora da lista da linguagem, fica lacuna; com o nome de um builtin (`globals()["len"] = f`), sai "builtin", para fora, falso. **Um item gerado por macro do projeto:** fica lacuna, a menos que tenha o nome de um item do prelúdio. Nos dois projetos de hoje, nenhum caso (a medição da RD-197 saiu idêntica).
- **O receptor com atributo de um objeto de fora** (`settings.X.m()`, no Django) continua de fora pelo primeiro nome (RD-189).
- **O limite do P1** (RD-144, RD-192): o método próprio de um tipo de fora ganha do método de trait do projeto, e a regra não conhece a `std`.

## O custo (registrado, RD-189 e RD-190)

- **RD-189, no Healthchecks:**
  - 14 linhas cheias certas para fora (`TimestampSigner().sign(…)` e afins) viram tracejada `unique`, com a candidata errada (o `sign` do projeto, `hc/lib/signing.py`) mais "fora do projeto";
  - 7 viram lacuna (`now().replace(…)`);
  - com a opção C, 49 chamadas (48 com chamada, 1 com índice) ficam lacuna em vez de linha cheia para fora.
- **RD-190, no Healthchecks:** 5 linhas cheias certas viram tracejada; na amostra, HC-107 e HC-110 passam de `correta` a `ambigua`.

## Paradas da sessão de implementação

- **Parada 1 (a previsão):**
  - as mudanças 1 a 4 no código, numa cópia, medidas na população dos dois projetos contra o código de hoje, com a lista de cada chamada que muda, por mudança;
  - **a diferença de 202 contra 201** linhas cheias tipadas pelo retorno no ray tracer, explicada antes de o passo 6 guardar os vereditos;
  - a previsão do portão, `tools/precisao/previsao-passo-05d.json`;
  - **a conferência fora da verdade validada (RD-193):** um sorteio com **semente fixa, registrada no relatório**, de 20 no Healthchecks (8 nome importado de fora, 6 receptor importado de fora, 6 builtins) e as 24 do ray tracer inteiras, conferidas pelo usuário. Uma que vá para o projeto reprova a opção, até a decisão do usuário.

  Pare para o usuário validar.
- **Parada 2 (o código):** a regra, os testes, o portão com `--previsao`, as baterias de tela, o relatório comparando o medido com o previsto e o que mudou em cada crate (RD-91). Pare antes do commit. A linha de base só é regravada no fechamento, com a aprovação do usuário.

## Critério de pronto

- Toda chamada das classes da opção C sai linha cheia para fora, com o `basis` certo (`import` ou `scope`).
- Nenhuma linha cheia decidida pelo primeiro nome de um receptor com chamada ou índice.
- Nenhuma linha cheia cujo tipo do receptor venha de uma chamada tracejada, nas duas linguagens.
- Nenhuma linha cheia pelo tipo escrito cujo nome o escopo liga a algo de fora (Rust) ou não liga à classe (Python).
- Os testes da seção "O que muda", item 5, inclusive os dos limites.
- A diferença de 202 contra 201 explicada; a conferência fora da verdade sem nenhum caso que vá para o projeto.
- O portão aprova com a previsão; `cargo test --workspace --locked` passa; as baterias passam ou a mudança delas está explicada.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

O passo muda ligações de propósito, como o 4 e o 4b: roda com `--previsao`, e toda mudança de categoria fora da previsão reprova.

Previsão da documentação 5d, medida com o protótipo (relatório da Parada 1, seção 7; aprovado, saída 0, sobre a linha de base de hoje):
- **Healthchecks:** 8 para `fora_certa` (HC-05, HC-91, HC-92, HC-93, HC-95, HC-96, HC-97 de `sem_candidato`; HC-169 de `candidatos_falsos`) e 2 de `correta` para `ambigua` (HC-107, HC-110). As cheias certas sobem de 100 para 106; `link_falso` fica em 0.
- **Ray tracer:** nenhuma mudança.
- **Os níveis sintéticos:** iguais.
- **A auditoria dos fatos:** F2, F3 e F26 passam de "não depende" a "correto".

A Parada 1 da implementação refaz a previsão sobre o código de verdade.

## Riscos

- **As baterias de tela:** a lista "para fora" do `/api/calls` cresce (até 4.347 no Healthchecks, somadas no grafo) e os motivos `NO_CANDIDATE_IN_PROJECT` caem; as baterias que mostram ou contam esses motivos podem mudar.
- **O tamanho da resposta e o custo de tempo das rotas** (o 5b mediu +14% no ray tracer): a lista `out_of_project` maior. Medir na Parada 2.
- **Uma mudança vale fora da amostra:** por isso a previsão em toda a população e a conferência fora da verdade.

## Conferências do usuário

- A previsão e a lista das mudanças (Parada 1).
- A conferência fora da verdade (as 20 do sorteio e as 24 do ray tracer).
- A explicação do 202 contra 201.
