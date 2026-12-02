# Passo 4, Parada 2: o código

**Data:** 02/12/2026. **Base:** `main` em `83c9bc8`, mais a documentação da Parada 1 (RD-121 a RD-131). **Decisões:** as da Parada 1 (`parada-1.md`, seção 8), validadas pelo usuário como recomendado, com as condições do "validado" (RD-121 corrige o item 3 da spec-04; a opção C da D3 vai para o PLANO; a linha da RD-129 na spec-07; a linha de base só é regravada depois do diff mostrado). Spec: [spec-04](../../plano/spec-04-marca-de-teste-e-unique.md).

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Toda medição rodou sobre cópias da `.studio`; a original não mudou (conferida pelo hash antes e depois de cada rodada).

## 0. Resumo

1. **O portão de precisão, com a régua nova (RD-130) e a previsão aprovada (`--previsao`): APROVADO**, saída 0 [verificado]. As 24 mudanças de categoria da amostra são **exatamente** as previstas na Parada 1 (19 no Healthchecks, 5 no ray tracer), e nenhuma outra mudou. `link_falso` de linha cheia: Healthchecks 1 → **0**, ray tracer 0. Nenhuma chamada some. Os 18 usos ligados falsos deixam de ser ligados. A invariante do `used_by`, 0 exceções.
2. **Testes:** `cargo test --workspace --locked`, saída 0, **547 passam**, 0 falham, 1 ignorado (eram 541; entraram os 6 de `tests/marca_4.rs`) [verificado].
3. **Baterias:** as 10, uma rodada isolada cada, sobre o binário final: todas passam (seção 6). Quatro mudaram, cada uma pelo motivo dito: os casos que esperavam `unique` onde o import, o escopo ou o módulo confirmam (RD-121), e o uso de `get_body`, que deixou de ser ligado.
4. **O que difere da previsão** (seção 4): os símbolos de módulo são 14, não os 8 arquivos com chamadas; a contagem exata das linhas cheias para fora no Healthchecks é 199, não 186 (a heurística da Parada 1 contou mal um grupo; a amostra não foi afetada); nos níveis, os descartes são 8, não 7. Nenhuma diferença na amostra, nos usos ou nos fatos.
5. **A linha de base não foi regravada.** O diff contra a de hoje está na seção 7. **Paro aqui**, como pedido, antes de gravar.

## 1. O que mudou em cada crate (RD-91)

| Crate | O que mudou |
|---|---|
| `librarian-ingest` | **o perfil v11** e o formato 3 da edition (`lib.rs:62-66`, `extractors/mod.rs:575-614`), com o texto de escopo novo da marca de teste (`extractors/mod.rs:523-544`; os do v10 não mudam, RD-92); **a marca pelo lugar** (`mark_tests`, `extractors/mod.rs:94-133`; o `#[cfg(test)]` e o `#[cfg(all(test, …))]` no Rust, `extractors/rust.rs:253-279`, `:345`) e o campo `test_criterion` (`lib.rs:152-155`; no nó do grafo, `graph.rs:34-37`, `graph/v2.rs:45-48`); **o símbolo de módulo** do Python (`extractors/python.rs:60-68`, `:918-953`), fora dos `contains` (`graph.rs:122-130`, pelo `file_module` do extrator, `extractors/mod.rs:74-79`); **a regra**: o `unique` dividido (`resolve.rs:2082-2111`), o `Scoped::Outside` e o `Resolution::RuledOut` (`resolve.rs:299`, `:442`, `:2082`, `:2093`, `:2172`); **a resposta**: a certeza, o motivo, `out_of_project_possible` e a lista `out_of_project` (`graph/v2.rs:318-342`, `:458-460`, `:491-496`, `:526-534`), o percurso pela RD-129 (`graph/v2.rs:647`, `:682`); **o `used_by`**: a tracejada é uso possível e o percurso a segue só pelo nome (`graph/uses.rs:269`, `:361`); **o envelope e o dono** não seguem a `TEST_ONLY_CANDIDATE` (`envelope.rs:226`, `owner.rs:405`); o inventário lê o `RuledOut` como lacuna (`inventory.rs:527`); os testes (seção 5) |
| `librarian-studio` | a página (`web/index.html`): a tracejada desenhada como tal (`dashed`), a lista "Fora do projeto, pela regra" na caixa das chamadas não apresentadas, os textos do `unique` tracejado e da `TEST_ONLY_CANDIDATE`, a explicação do "sem candidato" ajustada, e o texto da ligação que não é seguida mantém o porquê ("decidida, sem seguir (pelo import do arquivo): …") |
| `librarian-core`, `librarian-evidence`, `librarian-graph-engine`, `librarian-llm-engine` | nada. O catálogo já tinha `SINGLE_SAME_NAME_CANDIDATE`, `TEST_ONLY_CANDIDATE`, `SAME_NAME_CANDIDATES` e `DISPATCH_BODIES`; o contrato v0 não mudou |

**Fora de `crates/`:**
- `tools/precisao/`: `portao.js` (a classificação da RD-130, `:59-80`; a regra das cheias certas e o `--previsao`, `:366-372`; a leitura da lista `out_of_project`; as regras antigas leem a chamada para fora como "sem candidato", `before4`, `:84`), `lib.js` (a certeza, o motivo e a lista `out_of_project` no `answers`, `:160-171`), `previsao-passo-04.json` (novo), `README.md` (a categoria `fora_certa`, a régua e a opção);
- as baterias `docs/reports/fase-2/dados/2.2/tela-22.js`, `2.3/tela-23.js`, `2.3b/tela-23b.js`, `2.4a/tela-24a.js`, `2.4d/tela-24d.js` e `docs/reports/piloto-1b/dados/g3/tela-g3.js` (seção 6);
- os READMEs da raiz: o passo 4 "feito" e a limitação "até o passo 4" sai (RD-90);
- `docs/plano/`: `decisoes.md` (RD-121 a RD-131), `spec-04` (item 3 corrigido pela RD-121, e os itens 5, 6 e 8), `PLANO.md` (a pergunta aberta da opção C), `spec-07` (o fim da exceção da RD-129).

## 2. O código, peça a peça [verificado: lido e testado]

### 2.1 A marca de teste (RD-16, RD-131)
- No perfil v11, depois da marca do adaptador (o nome no Python, o atributo no Rust), `mark_tests` passa o critério do contêiner marcado ao que ele contém e marca pelo arquivo (`test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`) e pela pasta (`tests/`). O `is_test` passa a valer junto com o critério (`extractors/mod.rs:130-131`).
- No Rust, `cfg_test` aceita `#[cfg(test)]` e `#[cfg(all(…, test, …))]`; `any(test, …)` e `not(test)` não marcam (`extractors/rust.rs:253-279`; teste `rust_cfg_test_marks_what_it_holds_and_only_when_it_requires_a_test_build`).
- **Medido** (run novo, cópia): Healthchecks, 471 `file` e 1.790 `name` (eram 1.789 marcados; entram os 469 da previsão, mais os símbolos de módulo de 3 arquivos de teste); ray tracer, 243 `attribute` (214 + 29).

### 2.2 O símbolo de módulo (RD-113, RD-126)
- O extrator Python cria o símbolo `module` (o arquivo inteiro, com a identidade `` `hc.api.urls`/ ``) quando alguma ocorrência fica sem declaração em volta; uma ocorrência de tipo que só é guardada quando o nome casa (`matched_only`) não conta, porque o casamento depende dos outros arquivos (`extractors/python.rs:60-68`).
- O grafo não o põe nos `contains` (`graph.rs:122-130`), e o dono de uma ocorrência continua sendo a menor declaração em volta: o módulo só fica com o que nada mais segura.
- **Medido:** 14 símbolos de módulo no Healthchecks, donos das 99 ocorrências (48 chamadas); 0 no ray tracer; 0 `contains` saindo deles.

### 2.3 A regra (RD-121, RD-123)
- **O escopo confirma** (`Scoped::Target`): sai com o rótulo do escopo, `import` ou `scope` (`resolve.rs:2083`).
- **Um candidato só**: `m.f()` com `m` módulo do projeto é `import` (`:2104-2106`); a cadeia de classes ou o tipo escrito que cabe confirmam, `type` (`:2107-2109`); só o resto é `unique`.
- **Descartes que vão para fora:** a cadeia (`OutOfChain`, `basis: type`); o tipo do receptor (`RuledOut(type)`, `:2093`); o escopo ligado a um import de fora (`Scoped::Outside(import)`) ou a nada do projeto (`Scoped::Outside(scope)`: o builtin, o prelúdio, `:2082`), só quando havia nome igual no projeto; o receptor importado de fora (`RuledOut(import)`, `:2171-2174`).
- **Fica lacuna:** a variável local do chamador (`Scoped::Nothing`), o "nenhum nome igual" e as formas `x.f()` só com funções e `f()` só com métodos de outra classe.

### 2.4 A resposta e o percurso (RD-122, RD-125, RD-129)
- **Certeza e motivo** (`graph/v2.rs:526-534`): o `homonym` é tracejado, com `SAME_NAME_CANDIDATES` (ou `DISPATCH_BODIES` nas sobrescritas); um alvo só de teste, a partir de código de produção (e não escolhido por pessoa), é tracejado com `TEST_ONLY_CANDIDATE`; o `unique` é tracejado com `SINGLE_SAME_NAME_CANDIDATE`; o resto é cheio. Toda tracejada sai com `out_of_project_possible: true`. A marca de teste vem do nó do grafo (só nos grafos do v11).
- **A lista `out_of_project`** (`graph/v2.rs:318-342`): `certainty: full`, o `basis` e as candidatas descartadas (`ruled_out`); a chamada sai do `unresolved`.
- **O percurso** segue a linha cheia e a tracejada pelo nome; não segue o `homonym` nem a `TEST_ONLY_CANDIDATE` (`Answer::followed`, `:458-460`; `:682`). O `used_by` faz o mesmo (`graph/uses.rs:361`). O envelope e o dono continuam pelo `SETTLED`, sem a `TEST_ONLY_CANDIDATE`.

## 3. O portão de precisão [verificado]

`node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --previsao tools/precisao/previsao-passo-04.json`, sobre as fontes finais (seção 8): **APROVADO**, saída 0.

| | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato | Fora certa | Não encontradas |
|---|---|---|---|---|---|---|---|
| Python (Healthchecks) (171) | 89 (−7) | **0 (−1)** | 16 (+1) | 15 (+7) | 40 (−11) | 11 (+11) | 0 |
| Rust (ray tracer) (70) | 44 | 0 | 1 | 10 | 10 (−5) | 5 (+5) | 0 |

- **As 24 mudanças de categoria** são as de `parada-1.md`, seção 2, uma a uma (com a opção B da D3: HC-43 e HC-61 entram): HC-02, HC-15, HC-17, HC-23, HC-26, HC-143 e HC-171, de correta para ambígua (tracejada, `SINGLE_SAME_NAME_CANDIDATE`); HC-27, de link_falso para candidatos_falsos (`TEST_ONLY_CANDIDATE`); HC-43, HC-61, HC-73, HC-116 a HC-118 e HC-133 a HC-137, de sem candidato para fora certa; RT-56 a RT-59 e RT-61, idem. O portão reprovaria qualquer outra ou uma prevista que não mudasse (`portao.js:366-369`).
- **Cheias certas** (correta + fora_certa): Healthchecks 96 → 100; ray tracer 44 → 49.
- **Parte C:** Healthchecks, 1 correta, 3 ambíguas, 16 sem candidato (HC-02, HC-15 e HC-17 viram ambíguas, como previsto); ray tracer igual.
- **Amostra de usos:** UB-10 (`Ping.get_body`) e UB-15 (`Groups::len`), ligado falso 4 → 0; UB-23 (`Sorteio::next`), 10 → 0, com o único certo ainda ligado; UB-16 e UB-17, um uso certo cada vira "só possível". Nenhum uso da verdade some (UB-15 continua com os 2 que não apareciam).
- **Invariante do `used_by`:** 0 exceções nos dois projetos; o Healthchecks percorre 4.732 símbolos (4.718 mais os 14 módulos).
- **Fatos:** F9 e F16, de correto para suspeito (o `unique` pelo nome deles tem o alvo certo); o resto igual.
- **Níveis:** registrados, não reprovam; o que mudou está na seção 4.
- **Editions antigas:** `verify-graph` ok, arquivos iguais; **`.studio` original inalterada**.
- **População** (`obj.metodo()` fora de testes): Healthchecks, `unique` 325 → 146, `type` 91 → 178, `import` 16 → 108, `out_of_project` 27, sem candidato 1.313 → 1.286; ray tracer, `unique` 94 → 58, `type` 53 → 89, `out_of_project` 8, sem candidato 323 → 315. É a previsão da Parada 1 (seção 1.1: no pool, 146 e 58 pelo nome), menos os 3 do Healthchecks da seção 4.
- **Estimativa para a população** (ponderada por estrato, não reprova): Healthchecks, `link_falso` ~31 → **~0**; o resto muda de peso porque o estrato `unique` passou a ter só os pelo nome (`parada-1.md`, seção 3).

## 4. O medido contra o previsto

| Item | Previsto (Parada 1) | Medido | Por quê |
|---|---|---|---|
| Amostra do portão | 24 mudanças (opção B) | as mesmas 24 | — |
| Usos e fatos | seção 2 da Parada 1 | iguais | — |
| `unique` pelo nome | 213 / 96 | 213 (17 `TEST_ONLY_CANDIDATE`) / 96 | — |
| Linhas cheias para fora | 186 (163 de produção) / 9 | **199 (172) / 9** | A Parada 1 separou "receptor importado de fora" de "`x.f()` só com funções" por uma heurística (as candidatas eram todas funções ou classes?); um receptor importado de fora cujas candidatas são funções (`auth.login(1)`) caiu no segundo grupo. O código decide pela forma (`Form::Outside`), e a conta exata, por um contador sobre o código novo numa cópia, dá 176 pelo import e 23 pela cadeia. As 13 a mais não tocam a amostra (a previsão dela bateu chamada a chamada) [verificado] |
| Símbolos de módulo | "8 arquivos" (os que têm chamada sem dono) | **14** | A RD-126 põe dentro todas as ocorrências sem dono, não só as chamadas: 6 arquivos têm só outras (um `local_binding`, um `attribute_access`). As 99 ocorrências e as 48 chamadas batem. Numa primeira versão saíram 18, com 4 vazios (os arquivos cujas únicas ocorrências sem dono eram de tipo `matched_only` sem casamento); a regra foi ajustada para não criar módulo por elas (seção 2.2) |
| Níveis: os descartes | "os 7" | **8** | Erro meu de contagem: são 4 casos CN de cadeia (CN-py-init-ninguem, CN-py-ninguem, CN-py-so-de-fora, CN-py-fora-classmethod), não 3 |
| Níveis: N0-py-typechecking | "para tracejada" | tracejada; o estado do nível não muda | O estado compara o rótulo, que continua `unique` |
| Níveis: N4-py-dono | "não medido" | `import` | O import confirma `Repo` |

**As 13 linhas cheias para fora além da previsão** [verificado: a lista por um contador sobre o código novo, numa cópia; os imports lidos no Healthchecks em `6c05a7a`]. Todas pelo receptor ligado a um import de fora (`basis: import`); 11 a Parada 1 tinha contado como "`x.f()` só com funções", e 2 são chamadas no nível do módulo, que só entram no grafo agora:

| Onde | Chamada | O import | Para onde vai | A candidata do projeto descartada |
|---|---|---|---|---|
| `hc/api/transports.py:122` | `render_to_string(…).strip().replace(…)` | `from django.template.loader import render_to_string` (`:7`) | `str.replace` | `replace` (`hc/lib/string.py:10`) |
| `hc/front/views.py:466` | `os.path.join(…)` | `import os` (`:5`) | `os.path.join` | `join` (`hc/integrations/matrix/client.py:26`) |
| `manage.py:7` (nível do módulo) | `os.environ.setdefault(…)` | `import os` (`:3`) | `dict.setdefault` do `os.environ` | `gotify_form.setdefault` (`hc/integrations/gotify/views.py:32`) |
| `hc/wsgi.py:16` (nível do módulo) | `os.environ.setdefault(…)` | `import os` (`:12`) | idem | idem |
| `hc/api/models.py:831` | `naturaltime(…).replace(…)` | `from django.contrib.humanize.templatetags.humanize import naturaltime` (`:19`) | `str.replace` | `replace` (`hc/lib/string.py:10`) |
| `hc/lib/emails.py:46` | `render(…).replace(…)` | `from django.template.loader import render_to_string as render` (`:12`) | `str.replace` | idem |
| `hc/front/templatetags/hc_extras.py:223` | `now().replace(microsecond=0)` | `from django.utils.timezone import now` (`:15`) | `datetime.replace` | idem |
| `hc/api/tests/test_list_checks.py:16` | `now().replace(microsecond=0)` | `from django.utils.timezone import now` (`:6`) | `datetime.replace` | idem |
| `hc/api/tests/test_get_check.py:17` | `now().replace(microsecond=0)` | `from django.utils.timezone import now` (`:7`) | `datetime.replace` | idem |
| `hc/front/tests/test_log_events.py:92` | `now().timestamp()` | `from django.utils.timezone import now` (`:7`) | `datetime.timestamp` | `timestamp` (`hc/front/templatetags/hc_extras.py:226`) |
| `hc/lib/tests/test_curl.py:34` | `pycurl.error(…)` | `import pycurl` (`:6`) | a exceção `pycurl.error` | `error` (`hc/api/decorators.py:21`) |
| `hc/accounts/middleware.py:54` | `auth.logout(request)` | `from django.contrib import auth` (`:6`) | `django.contrib.auth.logout` | `logout` (`hc/accounts/views.py:204`) |
| `hc/accounts/middleware.py:72` | `auth.logout(request)` | idem | idem | idem |

Nenhuma pode ser do projeto: o que o import traz é do Django, da biblioteca padrão ou do `pycurl`, e o que ele devolve (texto, `datetime`) não tem método do projeto [leitura, pelos imports e pela documentação pública dessas funções].

**Um limite da regra, achado nessa conferência** [verificado no código; leitura quanto ao risco]: o receptor ligado a um import de fora é decidido pelo **primeiro nome** do receptor (`resolve.rs`, `module`, a partir da `:760`; vem do passo 2.2). Em `now().replace()`, o primeiro nome é `now`, de fora, e a regra diz que o método também é de fora. Isso erra se uma função de fora devolver um objeto do projeto (`get_object_or_404(Check, …).ping()`, `apps.get_model(…)`): até o passo 3 essa chamada saía lacuna ("não alcança nada do projeto"); desde o passo 4, linha cheia para fora. **Nos dois projetos medidos, não há nenhum caso**: das 199 linhas cheias para fora do Healthchecks, 21 têm receptor vindo de chamada, todas de `TimestampSigner(…)` (14), `now()` (4), `render_to_string`, `render` e `naturaltime` (objetos de fora); o padrão `get_object_or_404(…).m()` e afins não aparece no código do Healthchecks (`grep`; o `grep` não pega a fábrica escrita de outro jeito, guardada numa variável). Fica registrado para a decisão da opção C (PLANO), que trata do mesmo tipo de conhecimento.

Os níveis cujo estado mudou contra a linha de base: N0-py-unica e N0-rs-unica ("no alvo (já era)" → "mudou", agora `import`); DP-py-sem-sobrescrita e DP-py-fora-antes ("no alvo" → "mudou", agora `type`). Os 8 descartes já estavam "mudou" e agora saem `out_of_project`. A fixture dos níveis não muda (RD-128).

## 5. Os testes [verificado]

`cargo test --workspace --locked`: saída 0; 547 passam, 0 falham, 1 ignorado.

- **Novos** (`crates/librarian-ingest/tests/marca_4.rs`, 6): a marca no Python com cada critério; o `cfg` no Rust; o perfil v10 inalterado (sem `test_criterion`, sem módulo, o `FakeCurl` sem marca); o módulo como dono, sem `contains`; a certeza de cada chamada, a `TEST_ONLY_CANDIDATE` não seguida, a pelo nome seguida, a lista `out_of_project` com a candidata descartada, a lacuna sem nome igual; o `used_by` com a tracejada como possível.
- **Reescritos com a mudança** (as expectativas que a regra mudou de propósito, cada uma com o comentário do passo): o `unique` confirmado passa a `import`, `scope` ou `type` (`calls.rs`, `despacho_2_4c.rs`, `dono_2_3b.rs`, `g3.rs`, `heranca_2_4b.rs`, `inventory.rs`, `resolve.rs`, `resolve_forma.rs`, `tipos_2_3a.rs`, `usos_2_4d.rs`); o "sem candidato" dos descartes passa a `out_of_project` com o `basis` (`classe_nome_2_4d0.rs`, `escopo_2_4a.rs`, `escopo_visivel_2_4a.rs`, `heranca_2_4b.rs`, `resolve_forma.rs`, `retorno_2_3c.rs`, `tipos_2_3a.rs`); a variável local continua lacuna (`escopo_2_4a.rs`, `usa_local`); o formato 3 (`ids_3.rs`); a invariante dos testes lê a certeza (`usos_2_4d.rs`); os helpers que traduzem a `Resolution` ganham as variantes novas (9 arquivos).
- **Os 3 da A-muda 9 (RD-127):** `retorno_2_3c.rs:515` passa a afirmar a tracejada com "fora do projeto"; `resolve.rs:324` e `usos_2_4d.rs:304-305` ficam, com o comentário do limite que fixam.
- **Os nomes livres não vistos** (`escopo_visivel_2_4a.rs`, `escopo_2_4a.rs`: o nome definido em outra função, no corpo da classe, depois do uso no nível do módulo): o escopo não liga o nome a nada do projeto, e a regra os declara para fora, pelo escopo, como o builtin. No código que roda, são builtins ou erros de nome; no Healthchecks, nenhuma chamada com nome igual cai nesse caso (Parada 1, seção 1.3: 0) [leitura].

## 6. As baterias [verificado]

Uma rodada isolada de cada uma das 10, sobre o binário final (`node tools/precisao/telas.js --so <nome>`): **todas passam** (os números na seção 8).

O que mudou nelas, e por quê:
- **`tela-22` (2.2):** o caso `ping` (HC-F7) passa a `scope` (o escopo do arquivo confirma; RD-121).
- **`tela-23` (2.3):** `TransportError` e `forms.WebhookForm` passam a `import` (o import e o módulo confirmam); e o texto esperado da ligação não seguida, como na `2.3b`.
- **`tela-23b` (2.3b):** `cors`, `forms.WebhookForm` e `TransportError` passam a `import`, `NullSink` a `scope`; e o texto da ligação que não é seguida: o de `import` e de `scope` começa com "seguida pelo …", e a página passou a escrever "decidida, sem seguir (pelo import do arquivo): …". Isso era um defeito da página que só aparecia agora: a troca de "seguida:" por "decidida, sem seguir" só pegava o texto do `unique`; um decorador ou uma instância sem `__init__` confirmados pelo import ou pelo escopo diziam "seguida".
- **`tela-24a` (2.4a):** o caso `_lookup` ("o `unique` que o escopo confirma") passa a `scope`.
- **`tela-24d` (2.4d):** o `used_by` de `Ping.get_body` passa a 0 ligados e 4 possíveis pelo nome (eram os 4 ligados falsos da UB-10); como os homônimos, os possíveis pelo nome são contados e ficam fora do desenho (`index.html`, o filtro de `useKind`).
- **`g3`:** os `fN()` do projeto sintético são confirmados pelo escopo; o texto esperado é o do escopo.
- As outras (`2.1`, `2.4c`, `2.4d-0`, `tela-estado`) não mudaram.

## 7. A linha de base: o diff contra a de hoje (não gravada)

O resultado do portão final, no formato do `--gravar-base`, está em `C:\Users\beatl\AppData\Local\Temp\claude\09139e964f85837f\fd47fe71-6ae5-4ac6-9e57-f78eb2bda20a\scratchpad\final\portao\resultado.json`; a candidata, sem `quando`, `binario` e `previsao` (o que o `--gravar-base` grava), em `C:\Users\beatl\AppData\Local\Temp\claude\09139e964f85837f\fd47fe71-6ae5-4ac6-9e57-f78eb2bda20a\scratchpad\final\linha-de-base-candidata.json`. Fora os ids dos runs, ela é igual à da rodada anterior do portão, antes da última mudança da página. O que muda contra `tools/precisao/linha-de-base.json` [verificado]:

| | Hoje | Candidata |
|---|---|---|
| HC, amostra | correta 96, link_falso 1, candidatos_falsos 15, ambíguas 8, sem candidato 51 | correta 89, link_falso 0, candidatos_falsos 16, ambíguas 15, sem candidato 40, fora certa 11 |
| RT, amostra | correta 44, candidatos_falsos 1, ambíguas 10, sem candidato 15 | correta 44, candidatos_falsos 1, ambíguas 10, sem candidato 10, fora certa 5 |
| HC, Parte C | correta 4, sem candidato 16 | correta 1, ambíguas 3, sem candidato 16 |
| HC, população por resolução | sem candidato 1.313, `unique` 325, acima do teto 24, `homonym` 187, `type` 91, `import` 16 | sem candidato 1.286, `type` 178, `out_of_project` 27, `unique` 146, acima do teto 24, `homonym` 187, `import` 108 |
| RT, população por resolução | sem candidato 323, `type` 53, `trait_default` 7, `unique` 94, `homonym` 35, acima do teto 3 | sem candidato 315, `type` 89, `trait_default` 7, `unique` 58, `homonym` 35, `out_of_project` 8, acima do teto 3 |
| HC, estimativa | correta ~356, link_falso ~31, candidatos_falsos ~120, ambíguas ~0, sem candidato ~1.342 | correta ~136, link_falso ~0, candidatos_falsos ~135, ambíguas ~73, sem candidato ~1.286, fora certa ~13 |
| RT, estimativa | correta ~161, ambíguas ~31, sem candidato ~323 | igual, sem candidato ~315, fora certa ~0 |
| HC, invariante | 4.718 símbolos | 4.732 símbolos (os 14 módulos); links e usos iguais, 0 exceções |
| Fatos | correto 9, suspeito 1, errado 1, não depende 15 | correto 7, suspeito 3, errado 1, não depende 15 |
| Amostra de usos | UB-10, UB-15, UB-23 com 4, 4 e 10 ligados falsos | 0, 0 e 0; possíveis falsos 4, 4 e 10; UB-16 e UB-17 com 1 "só possível" |
| Níveis | — | N0-py-unica, N0-rs-unica, DP-py-sem-sobrescrita e DP-py-fora-antes, de "no alvo" para "mudou" (seção 4); as respostas dos descartes e dos `unique` confirmados com o rótulo novo |
| Por chamada | — | 19 categorias no Healthchecks e 5 no ray tracer; o texto da resposta muda em 72 e 23 (o rótulo novo, as marcas `[tracejada, …]` e `[fora do projeto, …]`) |

**Vem junto, do passo 3** (a linha de base não foi regravada naquele passo): o campo `ocorrencias` (a conferência das `occKey`, RD-115) em cada projeto, e as chaves novas nas `editions` (`healthchecks`, `raytracer`, no lugar de `healthchecks-25597e41`, `renderer-9b78f3a9`).

**O que fica valendo depois de gravar:** a regra sem `--previsao` (as cheias certas não caem; `link_falso` não sobe), com 0 `link_falso` nos dois projetos. O `previsao-passo-04.json` fica no repositório como registro do passo e deixa de ser usado.

## 8. Os números finais [verificado]

- **Fontes do portão:** `ca8cf3dc53556b69b82f83cd7eb960d4b4ad557056f3dc827d7417d17dbe5a6d` (244 arquivos; eram 243 com `cd9908f0…`: entra `tests/marca_4.rs`; mudam os arquivos da seção 1, e `store.rs` nos dois commits do CI). As baterias de `docs/reports/` não entram no hash.
- **Testes:** `cargo test --workspace --locked`, saída 0: 547 passam, 0 falham, 1 ignorado.
- **Portão:** `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json --previsao tools/precisao/previsao-passo-04.json`, saída 0, **APROVADO**; a tabela da seção 3; a `.studio` original inalterada (`healthchecks` `d99590190279…`, `raytracer` `44c30cc5b50d…`).
- **Baterias** (uma rodada isolada cada, sobre o binário das fontes finais): `2.1` 51, `2.2` 56, `2.3` 84, `2.3b` 102, `2.4a` 88, `2.4c` 193, `2.4d-0` 240, `2.4d` 71, `g3` 14, `tela-estado` 46 verificações; **945, todas passam**, 0 novas tentativas por CDN (a `tela-estado` com a linha "pulada" de sempre, aposentada). O mesmo total de verificações do passo 3. A `2.3` falhou na primeira rodada sobre a página final (o texto esperado do `forms.WebhookForm`, seção 6) e passou depois do ajuste.
- **O grep de português** (`node docs/reports/passo-02/dados/lits.js . <saída>`, comparado com o mesmo sobre `83c9bc8`): 23 literais novos no back-end, nenhum em português: os 21 textos de escopo do perfil v11 (`extractors/mod.rs:523-543`, em inglês; 5 marcados "misturados" pelas palavras "no" e "de", como no passo 2) e 2 códigos. O português novo está só na página (os textos novos da seção 1), que é do front.

## 9. O fechamento

Validado pelo usuário em 02/12/2026, com o acréscimo do limite do primeiro nome do receptor à pergunta aberta do PLANO (seção 4). Feito, nesta ordem [verificado]:
1. **A linha de base regravada:** o portão com `--previsao` e `--gravar-base tools/precisao/linha-de-base.json`, APROVADO, fontes `ca8cf3dc…`. O `--gravar-base` gravava junto a `previsao` (entrada do portão, não resultado): ela foi tirada do arquivo, e o `portao.js` passou a não gravá-la. Fora os ids dos runs, o arquivo é igual à candidata da seção 7.
2. **O portão contra a linha de base nova, sem `--previsao`:** APROVADO, saída 0; nenhuma chamada da amostra mudou de categoria; Healthchecks 89 / 0 / 16 / 15 / 40 / 11 e ray tracer 44 / 0 / 1 / 10 / 10 / 5; a invariante com 0 exceções; a `.studio` original inalterada.
3. **A documentação:** `docs/plano/00-estado.md`; a RD-120 em `decisoes.md` (o CI verde nos dois sistemas) e o cabeçalho (RD-1 a RD-131); o `CLAUDE.md` ("Comandos": as fontes, os testes e o portão do passo 4; a RD-120); o `tools/precisao/README.md` (a linha de base).

Falta: o commit (sem coautoria), depois de o usuário ver o texto das RD-121 a RD-131; o push e a conferência dos dois jobs do CI pela API (RD-120). O passo só fecha com os dois verdes.
