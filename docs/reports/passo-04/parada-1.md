# Passo 4, Parada 1: a previsão

**Data:** 02/12/2026. **Base:** `main` em `83c9bc8`. **Só leitura:** nenhum arquivo de `crates/`, `tools/` ou das fixtures mudou; a linha de base não foi regravada. A medição rodou em cópias: da `.studio` (em `%TEMP%\librarian-precisao-UNTJns`, com runs gerados agora pelo binário de release) e de `librarian-core`, `librarian-graph-engine` e `librarian-ingest` (no scratchpad, com dois pontos de registro, abaixo). A `.studio` original não mudou: hash conferido antes e depois de gerar os runs na cópia (`healthchecks` `d99590190279…`, `raytracer` `44c30cc5b50d…`) e de novo pelo portão. Spec: [spec-04](../../plano/spec-04-marca-de-teste-e-unique.md).

**Antes desta parada**, na mesma sessão, a correção do CI do passo 3 (`483ac42`, `83c9bc8`; os dois jobs verdes no run `46805782299`). Ela só tocou `crates/librarian-studio/src/store.rs`; `librarian-ingest`, onde a regra mora, é o mesmo das fontes `cd9908f0…`.

**Como ler:** [verificado] é o que li no código ou medi rodando; [leitura] é interpretação minha. Os scripts e as saídas estão em [dados/](dados/) (seção 9).

## 0. Resumo para decidir

1. **O `unique` de hoje é de dois tipos.** Na maior parte, o import, o escopo, o módulo ou o tipo do receptor **já confirmam** o alvo, e o rótulo `unique` fica só por precedência (`resolve.rs:2066-2067`, `:2078-2089`; o comentário em `:18-20`). Só o resto é "o nome escrito só combina com esta declaração": **213 de 1.898 no Healthchecks e 96 de 1.028 no ray tracer**. Os links falsos de linha cheia são **todos** desse resto: os 4 das amostras validadas, os 18 usos ligados falsos e os 42 candidatos do gabarito do 2.4e. Os 48 `unique` confirmados das fixtures estão todos certos. **Recomendo** que vire tracejada só o `unique` pelo nome, e que os confirmados passem a sair com o rótulo e o `basis` de quem confirmou (decisão D1).
2. **A amostra do portão:** 22 chamadas mudam de categoria (17 no Healthchecks, 5 no ray tracer). O `link_falso` vai de 1 a 0, nenhuma vira `link_falso`, nenhuma some, e nenhuma linha cheia para fora cai sobre uma verdade do projeto (seção 2).
3. **A régua nova do portão**, rodada sobre o código de hoje: **APROVADO**, com as mesmas contagens e as 241 chamadas na mesma categoria pelas duas classificações (seção 3).
4. **Achados que a spec não previu** (seção 7): o descarte pelo escopo inclui uma variável local, que não pode virar linha cheia para fora; o `#[cfg(all(test, …))]`; o relatório 06 conta 48 módulos de teste no ray tracer, quando são 23; os três testes da A-muda 9 não são todos corrigidos por este passo; duas baterias conferem o rótulo `unique`.

## 1. As contagens nos dois projetos

### 1.1 O `unique` [verificado]

"Teste" e "produção" pela marca proposta (seção 4); a marca de hoje dá 648 chamadores de teste no Healthchecks e 691 no ray tracer.

| Origem do `unique` | Healthchecks (produção / teste) | ray tracer (produção / teste) | Vira |
|---|---|---|---|
| **só pelo nome** | **213** (151 / 62) | **96** (70 / 26) | tracejada (`SINGLE_SAME_NAME_CANDIDATE`, ou `TEST_ONLY_CANDIDATE`, 1.2) |
| o escopo confirma por `import` (`Scoped::Target(_, Import)`, `resolve.rs:2066`) | 830 (361 / 469) | 16 (9 / 7) | cheia, `basis: import` (D1) |
| o escopo confirma pela definição (`Scope`) | 318 (278 / 40) | 16 (10 / 6) | cheia, `basis: scope` (D1) |
| `m.f()`, `m` um módulo do projeto (`module`, `:2078`) | 92 (92 / 0) | 0 | cheia, `basis: import` (D1) |
| o tipo do receptor confirma (a cadeia de classes de 2.4b, ou o tipo escrito que cabe, `fits`) | 445 (199 / 246) | 900 (236 / 664) | cheia, `basis: type` (D1) |
| **total** | 1.898 (1.081 / 817) | 1.028 (325 / 703) | |

No pool do portão (`obj.metodo()` fora de testes, `lib.js:131-142`), o `unique` é: Healthchecks, 146 pelo nome, 92 pelo módulo e 87 pelo tipo (325 no total); ray tracer, 58 pelo nome e 36 pelo tipo (94).

**Os falsos estão todos no "só pelo nome"** [verificado, cruzando as verdades com a origem de cada `unique`]:
- **As amostras validadas:** HC-27, UQ-4, UQ-19 e UQ-23 (os 4 de 4).
- **Os 18 usos ligados falsos:** `Ping.get_body` (4), `Groups::len` (4) e `Sorteio::next` (10).
- **Os 42 candidatos do gabarito do 2.4e:** 30 + 12. Para listá-los, rodei uma cópia do `medir.js` sobre uma cópia das saídas guardadas; o `medicao.json` dela saiu idêntico byte a byte ao guardado.
- **Os confirmados das fixtures** (amostras e estrato UQ) estão todos certos: 48, sendo 36 no Healthchecks (tipo 22, import 8, módulo 3, escopo 3) e 12 no ray tracer (tipo 10, import 1, escopo 1).

### 1.2 Teste só (`TEST_ONLY_CANDIDATE`) [verificado]

- **Healthchecks:** 17 chamadas de produção ligadas a um símbolo só de teste, todas `unique` pelo nome. São as de `hc/lib/curl.py`, de `:139` a `:203`, para `FakeCurl.setopt` (15), `FakeCurl.perform` (1) e `FakeCurl.getinfo` (1, a HC-27). É a FM-1 inteira.
- **ray tracer:** 0.
- **As outras linhas cheias** (`import`, `scope`, `type`, `receiver`, `trait_default`) de produção para um símbolo de teste: 0 nos dois projetos.

### 1.3 Os descartes [verificado]

O motivo de cada "sem ligação" foi registrado na cópia instrumentada. O ponto de cada `return` está nas linhas indicadas; "havia candidatas" quer dizer que existia algum nome igual no projeto.

| Motivo | Onde | Healthchecks (produção) | ray tracer | Proposta |
|---|---|---|---|---|
| a cadeia de classes (`OutOfChain`) | `resolve.rs:2054` | 23 (23) | 0 | **cheia para fora**, `basis: type` |
| o tipo do receptor descarta a candidata | `:2079-2080` | 0 | 8 (8) | **cheia para fora**, `basis: type` |
| o escopo liga o nome a um import de fora, havia candidatas | `:2064`; `python_from`, `:1734` | 110 (110) | 0 | **cheia para fora**, `basis: import` |
| o escopo: nome que nenhum `use` liga (o prelúdio), havia candidatas | `rust_scoped`, `:1820` | 0 | 1 (`drop`, `src/canvas.rs:118`) | **cheia para fora**, `basis: scope` |
| o escopo: **variável local** chamada, havia candidatas | `python_bound`, `:1715` | 1 (`Project`, `hc/accounts/migrations/0018_auto_20190112_1426.py:16`) | 0 | **fica lacuna** (D3): o valor pode ser uma função do projeto |
| a forma: receptor importado de fora (`Form::Outside`) | `:1143`, `:1160` | 53 (30) | 0 | D3: cheia para fora (`basis: import`) ou lacuna |
| a forma: `x.f()` só com funções de mesmo nome | `:1161` | 1.061 (234) | 2 | lacuna (o mesmo que "nenhum método com esse nome") |
| a forma: `f()` só com métodos de outra classe | `:1162` | 0 | 4 | lacuna (idem) |
| o escopo liga a algo de fora, **nenhum nome igual** | `:2064` | 3.052 (1.341): import de fora 2.348, builtin 704 | 24: prelúdio 16, `use` de fora 8 | D3: lacuna (a spec) ou cheia para fora |
| o escopo: variável local, nenhum nome igual | `:1715` | 10 | 0 | lacuna |
| nenhum nome igual | `:2149` | 6.617 | 517 | lacuna (`NO_CANDIDATE_IN_PROJECT`) |

**Pela recomendação (D3, opção B):** linhas cheias para fora, Healthchecks 133 + 53 = **186** (163 de produção) e ray tracer **9**. Pelo texto da spec (opção A): 133 e 9.

### 1.4 A marca de teste [verificado]

**Healthchecks:** 4.718 símbolos; 1.789 marcados hoje, pelo nome.

- **Novos: 469**, o número do relatório 06, D1.
  - 255 pelo arquivo (`test_*.py`, `*_test(s).py`, `conftest.py`) e 214 herdados do contêiner marcado.
  - Por critério gravado: `file` 468 e `name` 1 (um herdado de um contêiner marcado pelo nome).
  - A **pasta** sozinha não marca nenhum: todo arquivo em `tests/` do Healthchecks também é `test_*.py`, e o arquivo vem antes da pasta.
  - Por tipo: 220 `class`, 188 `method`, 29 `variable`, 25 `field`, 7 `function`.
- O `FakeCurl` e os seus 7 membros ficam marcados (`file`).
- **Sem marca, por nenhum critério:** `hc/test.py`, com o `BaseTestCase`. Não é `tests/` nem `test_*.py`. É o caso que a spec previu ("um projeto pode ter código de teste fora das convenções"), e o chamador da HC-134 está nele [leitura].

**ray tracer:** 819 símbolos; 214 marcados hoje pelo `#[test]`.

- **Novos: 29.**
  - 23 módulos de teste pelo atributo: 22 `#[cfg(test)]` e o `tests_count`, com `#[cfg(all(test, feature = "librarian-count"))]` (`src/count.rs:116`).
  - 6 funções herdadas: as duas `create_default_world` (`src/world.rs:146`, `src/camera.rs:291`) e 4 escritas dentro de funções de teste.

**Achado:** o relatório 06, D1, fala em "os 48 `module` dos `#[cfg(test)]`". O ray tracer tem 48 módulos ao todo, e **25 são os `mod x;` de produção em `src/lib.rs:3-27`**. Os de teste são 23. A causa provável é o critério de contagem daquele relatório ("módulo `tests*`" contado sobre todos os módulos) [leitura].

A amostra para conferir o critério (Conferências do usuário) está em `dados/previsao.json`, `hc.marca`. A lista inteira dos marcados (`marks-hc.json`) ficou no scratchpad; posso trazê-la para `dados/` se você quiser conferir símbolo a símbolo.

### 1.5 As chamadas no nível do módulo (RD-113) [verificado]

Hoje a ocorrência sem símbolo em volta não entra no grafo: `let Some(owner) = owner else { return };`, em `crates/librarian-ingest/src/graph.rs:402` (era a `:321` quando a spec foi escrita).

- **Healthchecks: 48 chamadas** (17 `call_observed` e 31 `method_call_observed`), em 8 arquivos: `hc/settings.py` 34, `manage.py` 4, `hc/urls.py` 2, `docker/fetchstatus.py` 2, `docker/gunicorn.conf.py` 2, `hc/api/urls.py` 2, `hc/wsgi.py` 1, `hc/accounts/admin.py` 1. Nenhuma está em arquivo de teste.
  - **11 têm nome igual a um símbolo do projeto:** 8 em `hc/settings.py` (`envbool` 3, `envint` 2, `envsecret` 3), que a regra deve ligar pelo escopo, como a HC-113 e a HC-114; e 3 com receptor (`os.environ.setdefault` 2, `" ".join` 1), que a forma descarta.
  - Além das chamadas, há **51 outras ocorrências sem dono**: `local_binding` 18, `name_reference` 15, `attribute_access` 13, `with_block` 2, `loop` 1, `loop_iterable` 1, `receiver_type` 1 (D6).
- **ray tracer:** 0. Em Rust, todo código fica dentro de um item.

**O efeito no portão** [verificado nas regras; o número é previsão]:
- O pool só pega chamadas cujo dono é `function` ou `method` (`lib.js:136`). Por isso a população, a amostra e a Parte C não mudam.
- O `used_by` ganha cerca de 8 usos ligados (`envbool`, `envint`, `envsecret`). Nenhum desses símbolos está na amostra de usos (UB-1 a UB-28).
- A invariante continua com 0 exceções. O número de símbolos que ela percorre sobe com os símbolos de módulo, se eles entrarem (D6): 657 arquivos Python no Healthchecks.

## 2. As chamadas da amostra que mudam de categoria

A resposta de hoje de cada chamada da amostra, tirada da cópia instrumentada, dá exatamente a categoria da linha de base nas 241 [verificado]. A previsão abaixo vale para as recomendações D1, D2 e D3 (opção B); `dados/amostra-prevista.txt` traz também as opções.

**Healthchecks** (171): correta 96 → **89**; link_falso 1 → **0**; candidatos_falsos 15 → **16**; ambíguas 8 → **15**; sem candidato 51 → **42**; fora certa 0 → **9** (+2 com a forma importada, D3).

| Id | Onde | Chamada | Hoje | Categoria | Por quê |
|---|---|---|---|---|---|
| HC-02 | `hc/api/management/commands/sendreports.py:57` | `profile.choose_next_report_date()` | `unique` → `Profile.choose_next_report_date` | correta → **ambigua** | tracejada, `SINGLE_SAME_NAME_CANDIDATE` (Parte C) |
| HC-15 | `hc/integrations/slack/transport.py:52` | `check.cloaked_url()` | `unique` → `Check.cloaked_url` | correta → **ambigua** | idem (Parte C) |
| HC-17 | `hc/integrations/email/transport.py:84` | `Profile.objects.for_user(…)` | `unique` → `ProfileManager.for_user` | correta → **ambigua** | idem (Parte C) |
| HC-23 | `hc/api/decorators.py:59` | `Project.objects.for_api_key(…)` | `unique` → `ProjectManager.for_api_key` | correta → **ambigua** | idem |
| HC-26 | `hc/integrations/pagertree/transport.py:29` | `flip.owner.tags_list()` | `unique` → `Check.tags_list` | correta → **ambigua** | idem |
| HC-27 | `hc/lib/curl.py:203` | `c.getinfo(pycurl.RESPONSE_CODE)` | `unique` → `FakeCurl.getinfo` | link_falso → **candidatos_falsos** | tracejada, `TEST_ONLY_CANDIDATE`; verdade `externo` (D4) |
| HC-143 | `hc/integrations/zulip/transport.py:48` | `self.channel.zulip.formatted_to()` | `unique` → `ZulipConf.formatted_to` | correta → **ambigua** | tracejada |
| HC-171 | `hc/integrations/email/tests/test_notify.py:187` | `Ping.GetBodyError()` | `unique` → `Ping.GetBodyError` [instancia] | correta → **ambigua** | tracejada |
| HC-73 | `hc/integrations/webhook/views.py:50` | `render` | sem candidato | sem_candidato → **fora_certa** | o escopo liga a `django.shortcuts` |
| HC-116, HC-117, HC-118 | `hc/api/apps.py:38`, `:66`, `:121` | `Error` | sem candidato | sem_candidato → **fora_certa** | o escopo liga a `django.core.checks` |
| HC-133 | `hc/integrations/webhook/forms.py:70` | `super().clean()` | sem candidato | sem_candidato → **fora_certa** | a cadeia (nenhuma classe do projeto declara) |
| HC-134 | `hc/test.py:26` | `super().setUp()` | sem candidato | sem_candidato → **fora_certa** | a cadeia |
| HC-135 | `hc/lib/signing.py:29` | `super().sign(value)` | sem candidato | sem_candidato → **fora_certa** | a cadeia |
| HC-136 | `hc/integrations/webhook/forms.py:49` | `super().validate(value)` | sem candidato | sem_candidato → **fora_certa** | a cadeia |
| HC-137 | `hc/api/models.py:1049` | `self.get_kind_display()` | sem candidato | sem_candidato → **fora_certa** | a cadeia |
| *(D3, B)* HC-43 | `hc/front/management/commands/populate_searchdb.py:17` | `sqlite3.connect(…)` | sem candidato | sem_candidato → **fora_certa** | receptor importado de fora |
| *(D3, B)* HC-61 | `hc/lib/signing.py:27` | `time.time()` | sem candidato | sem_candidato → **fora_certa** | idem |

**ray tracer** (70): correta 44 (igual); sem candidato 15 → **10**; fora certa 0 → **5**; o resto igual. O `unique` pelo nome da amostra do ray tracer não está entre as chamadas que mudam: as 7 de `unique` da amostra são confirmadas (escopo, import ou tipo) e continuam cheias.

| Id | Onde | Chamada | Categoria | Por quê |
|---|---|---|---|---|
| RT-56 | `src/bin/cena_video.rs:107` | `balls.len()` | sem_candidato → **fora_certa** | o tipo (`Vec`) descarta `Groups::len` |
| RT-57 | `src/obj.rs:124` | `objects.len()` | sem_candidato → **fora_certa** | idem |
| RT-58 | `src/groups.rs:61` | `self.children.len()` | sem_candidato → **fora_certa** | idem |
| RT-59 | `src/world.rs:30` | `self.inverses.len()` | sem_candidato → **fora_certa** | idem |
| RT-61 | `src/canvas.rs:118` | `drop` | sem_candidato → **fora_certa** | nenhum `use` liga `drop` (o prelúdio) |

**O resto do que o portão mede** [previsão, pelas mesmas contas]:
- **Parte C:** HC-02, HC-15 e HC-17 vão de correta para ambígua. A Parte C do Healthchecks fica 1 correta, 3 ambíguas e 16 sem candidato; a do ray tracer não muda.
- **Amostra de usos:**
  - UB-10, `Ping.get_body`: ligado falso 4 → 0; possível falso 0 → 4.
  - UB-15, `Groups::len`: ligado falso 4 → 0; possível falso 0 → 4.
  - UB-23, `Sorteio::next`: ligado falso 10 → 0; possível falso 0 → 10; o único uso certo é confirmado pelo tipo e continua ligado.
  - UB-17 e UB-16: um uso certo cada vira "só possível".
  - Nenhum uso da verdade some. É o "os 18 usos ligados falsos deixam de ser ligados" do critério de pronto.
- **Auditoria dos fatos:** F9 (`hc/api/decorators.py:59`) e F16 (`sendalerts.py:145`, `:155`) dependem de um `unique` pelo nome com o alvo certo: correto → **suspeito**. É registro e não reprova. F7, F8, F10, F13, F17 e F21 são `unique` confirmados e não mudam de categoria.
- **Níveis N0–N8:** é registro e não reprova. Os casos cujo alvo está escrito como `resolution: unique` mudam de estado:
  - **para `mudou`, pelo rótulo novo:** N0-py-unica e N0-rs-unica (o import confirma); DP-py-sem-sobrescrita e DP-py-fora-antes (o tipo confirma);
  - **para tracejada:** N0-py-typechecking (pelo nome);
  - **os 7 descartes** (N3c-rs-fora, N0-py-fora, N5-py-derruba, N5-py-so-fora e os 3 CN de cadeia) viram linha cheia para fora, e a fixture dos níveis os espera `no_candidate_in_project`;
  - **N0-py-local** continua lacuna (D3).

  A fixture dos níveis é uma régua do portão. Ajustar o "alvo" dela é mudar verdade validada (RD-21, RD-57): fica como está e o estado aparece como `mudou`, a menos que você decida outra coisa (D8).
- **O estrato UQ** (não entra nas contagens do portão): UQ-1, UQ-3, UQ-5, UQ-6, UQ-8, UQ-9, UQ-10, UQ-13, UQ-14, UQ-16, UQ-18, UQ-20, UQ-22, UQ-24, UQ-25, UQ-26, UQ-28 e UQ-30 vão de correta para ambígua. UQ-4, UQ-19 e UQ-23 vão de link_falso para candidatos_falsos. Os outros 9 são confirmados e não mudam.

## 3. A régua nova do portão e a prova sobre o código de hoje

**A classificação proposta** está em [dados/portao-passo4-proposto.js](dados/portao-passo4-proposto.js), uma cópia do `portao.js` gerada por `dados/patch-portao.js`.

1. **A certeza** vem da resposta (`certainty`, `out_of_project`). Quando a resposta não a traz (antes do passo 4), vem da `resolution` como sempre: resolução ligada é cheia; `homonym` é tracejada; sem candidato e acima do teto são lacuna.
2. **Linha cheia para fora:** `fora_certa` contra a verdade `externo` (RD-62); contra uma verdade do projeto ou `ambigua`, `link_falso`.
3. **Tracejada** (o `homonym` de hoje ou o `unique` pelo nome): `ambigua` se a verdade está entre as candidatas, `candidatos_falsos` se não. Hoje o `homonym` já é julgado assim (`portao.js:40`, `:46`).
4. **Linha cheia para o projeto:** a regra de hoje, a DEC-40 incluída, mantida como `classifyBefore4`.
5. **Lacunas:** a regra de hoje.
6. **Os fatos:** a tracejada é lida como o `homonym` (correto vira suspeito); a cheia para fora é correta contra `externo`.
7. **A invariante:** a tracejada é um uso "possível", como o `homonym`.

**A regra do portão proposta:**
- `link_falso` não sobe;
- as **cheias certas** (`correta` + `fora_certa`) não caem;
- uma chamada não some;
- o resto, como hoje.

**A exceção deste passo (DEC-34):** o portão ganha `--previsao <arquivo>`, com a categoria nova de cada chamada prevista.
- Com ela, toda mudança de categoria contra a linha de base tem de estar no arquivo, com a mesma categoria nova. Uma prevista que não mudar também reprova.
- As cheias certas podem cair só pelas chamadas previstas.

O arquivo da previsão entra em `tools/precisao/` na Parada 2, com as 22 chamadas da seção 2 (ou 24, com a forma importada). Depois da regravação da linha de base, aprovada por você, a opção deixa de ser usada.

**A prova** [verificado]: `node <cópia>/portao.js --studio .studio --base tools/precisao/linha-de-base.json`, fontes `4121efb4…` (as de `83c9bc8`).
- **Saída 0, APROVADO** contra a linha de base.
- A amostra dá Python 96 / 1 / 15 / 8 / 51 e Rust 44 / 0 / 1 / 10 / 15, com 0 fora certa e 0 não encontradas.
- "Classificação do passo 4 contra a anterior": 241 chamadas, **nenhuma** com categoria diferente.
- A invariante dá 0 exceções nos dois projetos; os fatos e os níveis saem iguais aos da linha de base.
- O `resultado.json` é igual ao da linha de base em `populacao`, `amostra_contagem`, `parte_c_contagem`, `amostra`, `executores`, `usos`, `fatos` e `niveis`. A estimativa só ganha a chave `fora_certa: 0`.
- O relatório da rodada está em [dados/portao-classificacao-nova-sobre-hoje.md](dados/portao-classificacao-nova-sobre-hoje.md).

**A estimativa para a população** pondera por estrato (`portao.js:27`, `stratum`), e o estrato usa o rótulo `unique`. Com o rótulo novo (D1), o estrato `unique->outro` passa a ter só os pelo nome, e o peso dos estratos muda. Como é estimativa, não reprova; o relatório da Parada 2 dá as duas [leitura].

## 4. A forma da marca de teste na edition

**Recomendação: perfil novo, v11, com o formato 3 da edition.**

- **Por que não um campo opcional no v10:** o texto de escopo do v10 diz "Test markers are observations (Rust #[test]; Python test*/Test* names), not evidence that tests ran." (`crates/librarian-ingest/src/extractors/mod.rs:457`, compartilhado pelo v10, `:439`). Os textos de um perfil não mudam (RD-92).
- **E a verificação:** toda edition é conferida extraindo de novo (`Catalog::load`, relatório 06). Uma edition v10 marcada pela regra nova não passaria nessa conferência, e uma v10 antiga passaria a ser lida com outra marca.

A forma proposta:
- **`Symbol`** (`crates/librarian-ingest/src/lib.rs:129-145`) ganha `test_criterion: Option<String>`, com `name`, `attribute`, `folder` ou `file` (os valores do `is_test.criterion` do contrato v0). Fica ausente quando é `None` e só existe no v11. O `is_test: bool` fica como está, e os perfis antigos geram os mesmos bytes, como no passo 3 (RD-112).
- **O texto de escopo do v11** passa a descrever a regra nova, por exemplo: "Test markers are observations (Rust #[test], #[cfg(test)]; Python test*/Test* names; test files and tests/ folders), each with the criterion that marked it, not evidence that tests ran."
- **A ordem dos critérios** quando mais de um vale:
  1. o de hoje (`name` no Python, `attribute` no Rust);
  2. o `attribute` do `#[cfg(test)]` ou `#[cfg(all(test, …))]`;
  3. o do contêiner marcado, herdado com o mesmo critério;
  4. `file`;
  5. `folder`.

  Um `cfg` que só **admite** teste (`cfg(any(test, …))`, `cfg(not(test))`) não marca.
- **O símbolo de módulo** (D6), se entrar, também é do v11.

## 5. O percurso e o `unique` tracejado (a pergunta da spec)

**Hoje:** o percurso segue tudo que não é `homonym` (`crates/librarian-ingest/src/graph/v2.rs:585`). O envelope e o dono leem o `SETTLED` (`resolve.rs:30`; `envelope.rs:226`; `owner.rs:405`). O `used_by` segue só o `linked` (`graph/uses.rs:253`, `:339`). O inventário segue todo `Linked` (`inventory.rs:517`).

**O que está em jogo:** com a recomendação D1, as tracejadas novas são o `unique` pelo nome: 151 chamadas de produção no Healthchecks e 70 no ray tracer. Na maioria têm o alvo certo: no estrato UQ, 9 de 10 no Healthchecks e 10 de 12 no ray tracer.

- **A. Até o passo 7, o percurso continua seguindo a tracejada pelo nome** (`SINGLE_SAME_NAME_CANDIDATE`). A resposta passa a dizer que ela é tracejada, com a certeza e o motivo. O envelope, o dono, o inventário e o `used_by` (na profundidade) continuam como hoje. O que a página mostra não encolhe e as baterias de percurso não mudam. O custo é que, até o passo 7, o percurso segue uma tracejada sem visto, contra a RD-36; fica declarado na resposta, e a ponta "não seguida" do passo 7 resolve.
- **B. Para já em toda tracejada.** É coerente com a RD-36 desde agora. O preço:
  - a página e as baterias perdem o que vinha por essas 221 chamadas;
  - o envelope perde as ligações até o passo 7 (RD-40), sem ponta declarada ("não seguida" é do passo 7) nem visto (passo 6);
  - quem lê não sabe onde o percurso parou.
- **Recomendação: A, com uma exceção.** A tracejada `TEST_ONLY_CANDIDATE` (as 17 do `FakeCurl`) **não** é seguida já agora: é a regra da RD-8 (dublê de teste não é alvo de produção), e seguir para dentro do dublê é o erro que motivou o passo.

## 6. Os 3 testes que fixam um resultado falso (spec-04, item 6)

| Teste | O que fixa | Verdade | Este passo corrige? |
|---|---|---|---|
| `crates/librarian-ingest/tests/resolve.rs:324` | `m.det()` → `type` com `impl M<2>::det` e `impl M<3>::det` (os argumentos genéricos não são comparados) | um só roda | **Não.** Não é `unique`, não é teste e não é descarte. Os dois alvos já saem como `homonym` na resposta (`graph/v2.rs:437`, `:446`: mais de um alvo). Corrigir pede comparar os argumentos genéricos. |
| `tests/usos_2_4d.rs:304-305` | `f64::from(1u8)`, acima do teto, listado como "pode usar" `Alvo::from` e `Outro::from` | o `From` de `f64`, de fora | **Não.** É o `may_reach` acima do teto, que não descarta por primitivo (`resolve.rs:1171-1173`; `outside_rules_out`, `:738-745`, só descarta método inerente). O descarte deste passo é sobre candidatas com aresta, não sobre o "acima do teto". |
| `tests/retorno_2_3c.rs:515` (era `:514`) | `p.take()` com `Option<Self>` → `homonym` entre `Nota::take` e `Pedido::take` | `Option::take`, de fora | **Em parte.** Com a A-muda 2, a tracejada ganha "fora do projeto", e a verdade passa a estar entre as opções. O teste passa a conferir `out_of_project_possible`. Reconhecer o `Option` é tipo de fora (F2), de depois. |

**Proposta:** no passo 4, reescrever só o terceiro, que passa a afirmar a opção "fora do projeto". Os dois primeiros ficam, cada um com um comentário dizendo que fixa um limite conhecido e qual passo o corrige. Decisão D7.

## 7. Riscos e achados que a spec não previu

1. **O descarte pelo escopo inclui a variável local** (`Bound::Local`, `resolve.rs:1715`): `Project = apps.get_model(…)`, `Project(…)` numa migration. A regra não sabe para onde ela vai. Virar linha cheia para fora seria um falso; fica lacuna (D3). O nível N0-py-local é esse caso.
2. **O `unique` confirmado** (seção 1.1): a spec trata todo `unique` como "só o nome" (item 3). Pela medição, isso tracejaria 2.926 ligações para eliminar falsos que estão todos em 309 delas (D1).
3. **O "não achei nada" que a regra sabe que é de fora** (3.052 + 24 chamadas ligadas a um import de fora, a um builtin ou ao prelúdio, sem nome igual no projeto). A spec os deixa como lacuna, mas `render` com uma candidata vira linha cheia para fora e `redirect` sem candidata continua lacuna, com o mesmo conhecimento. É incoerente, e a RD-62 fala em "quando a regra sabe" (D3).
4. **O `/api/calls` não tem onde pôr a linha cheia para fora:** `CallLink.to` é um nó (`graph/v2.rs:349-351`), e o portão e a página leem `G.g.nodes[l.to]` (`lib.js:163`). A forma da resposta é decisão (D5).
5. **Duas baterias conferem o rótulo `unique`:** `tela-22` (os textos de `unique`) e `tela-24a` ("o `unique` que o escopo confirma"; `crates/librarian-studio/tests/tela/README.md:46`, `:49`). Com D1, o rótulo muda e elas mudam junto. Na Parada 2, a mudança de cada bateria vai explicada. A página tem 55 menções a `unique` ou `homonym` em `crates/librarian-studio/web/` [verificado, por grep; o grep não pega o texto montado em tempo de execução].
6. **Os testes que citam `"unique"`:** 32 ocorrências em 10 arquivos de `crates/librarian-ingest/tests/` [verificado, por grep]. Com D1, os que esperam `unique` num caso confirmado passam a esperar o rótulo de quem confirmou.
7. **O gabarito do 2.4e** classifica pelo rótulo (`tools/precisao/gabarito/medir.js:166-172`, o `grupo`). Refazer a comparação depois do passo pede que o `provavel_pelo_nome` leia a certeza, e não o rótulo. É o risco que a spec já previa; não muda neste passo.
8. **O símbolo de módulo como contêiner:** se ele entrar nos `contains` (`graph.rs:118-136`, o menor símbolo que cobre), toda declaração de topo ganha um pai. Isso mexe em `container()`, que a regra lê no `receiver` e na forma (`resolve.rs:605`, `:1150`, `:2093`, `:2102`), e mudaria ligações fora da previsão. Proposta: o módulo é dono só "de último recurso", sem `contains` (D6).
9. **O relatório 06 conta 48 módulos `#[cfg(test)]` no ray tracer:** são 23 (seção 1.4). É dado do mapeamento, que não edito. Fica registrado aqui.
10. **`hc/test.py`** fica sem marca por nenhum critério. O `BaseTestCase` e o chamador da HC-134 são "produção" pela marca proposta. A spec aceita ("por isso o critério fica gravado").
11. **Este passo muda o hash das fontes do portão e regrava a linha de base:** a linha de base só com o seu "validado", mostrando o diff antes.

## 8. As decisões

- **D1. O que vira tracejada.**
  - A: todo `unique`, como a spec escreve. São 1.898 + 1.028 ligações, e a maioria tem o alvo confirmado pelo import, escopo ou tipo.
  - **B (recomendada):** só o `unique` pelo nome (213 + 96). O que o import, o escopo, o módulo ou o tipo confirmam sai com o rótulo e o `basis` de quem confirmou (`import`, `scope`, `type`).

  A justificativa de B: os falsos medidos são 4 de 4, 18 de 18 e 42 de 42 pelo nome, e os 48 confirmados das fixtures estão certos. B cumpre a RD-8 ("ficam linha cheia `import`, `scope`, `type`…") melhor que A.
- **D2. `TEST_ONLY_CANDIDATE`.**
  - **A (recomendada):** tracejada, com o símbolo de teste visível como candidata e a opção "fora do projeto".
  - B: lacuna, sem a candidata.

  O critério de "produção": o chamador sem marca de teste.
- **D3. Os descartes que viram linha cheia para fora.**
  - A: os da spec, ou seja, a cadeia, o tipo e o escopo com candidatas, menos a variável local. São 133 no Healthchecks e 9 no ray tracer.
  - **B (recomendada):** A mais o receptor importado de fora (`Form::Outside`, 53 no Healthchecks, `basis: import`). É o mesmo conhecimento que o escopo ligado a um import de fora.
  - C: B mais o "nenhum nome igual" que a regra sabe ser de fora (3.052 + 24).

  C é o mais coerente com a RD-62, mas muda muito mais ligações e não estava na spec. Recomendo B agora e registrar C como pergunta para depois (por exemplo, o passo 5). Em todas as opções, a variável local fica lacuna.
- **D4. A tracejada com a verdade `externo` no portão.**
  - **A (recomendada):** `candidatos_falsos`, como hoje, porque "fora do projeto" vai em toda tracejada e não informa nada.
  - B: `ambigua`, porque a verdade está entre as opções.

  Com A, a A-muda 2 não muda nenhuma categoria; com B, os 15 `candidatos_falsos` de hoje viram ambíguas no Healthchecks.
- **D5. A forma do `/api/calls`** (não é o contrato).
  - **A (recomendada):** o `CallLink` ganha `certainty`, `reason` (só na tracejada) e `out_of_project_possible` (só na tracejada). A linha cheia para fora vai numa lista nova `out_of_project` (`from`, `occurrence`, `occurrence_kind`, `text`, `basis`, `via`, `evidence` e as candidatas descartadas). O `unresolved` fica só com as lacunas. A página mostra a lista nova como "fora do projeto (pela regra)".
  - B: a linha cheia para fora no `unresolved`, com um `reason` que o catálogo não tem. Não serve: todo aviso tem identificador do catálogo (RD-54).

  O contrato v0 já tem tudo que a entrega vai usar (`certainty`, `target: OUT_OF_PROJECT`, `basis`, `out_of_project_possible`, os motivos): não é versão nova.
- **D6. As ocorrências sem dono e o símbolo de módulo.**
  - **Recomendado:** no v11, um símbolo `module` por arquivo **que tenha alguma ocorrência sem símbolo em volta** (no Healthchecks, 8 arquivos), com o descritor da RD-113 (`` `hc.api.urls`/ ``). Ele é dono só dessas ocorrências e fica fora dos `contains` (risco 8).
  - **Entram todas as 99 ocorrências sem dono**, não só as 48 chamadas, porque a regra de uma chamada lê o `receiver_type` e o `local_binding` dela.
  - Alternativas: um símbolo de módulo por arquivo (657 no Healthchecks, mais o que o Rust pedir), ou só as chamadas.
- **D7. Os 3 testes da A-muda 9.** Recomendado: reescrever só o `retorno_2_3c.rs:515`; os outros dois ficam, com um comentário do limite e do passo que os corrige (seção 6).
- **D8. A fixture dos níveis.** Recomendado: não mudar. Os níveis com alvo `unique` ou `no_candidate_in_project` aparecem como `mudou` no relatório do portão, o que não reprova (seção 2).
- **D9. O percurso** (seção 5). Recomendado: A, seguir a tracejada pelo nome até o passo 7, e não seguir a `TEST_ONLY_CANDIDATE` já agora.
- **D10. A régua do portão** (seção 3). Validar a classificação, a regra das cheias certas e a opção `--previsao` como a exceção deste passo (DEC-34).
- **D11. A marca na edition** (seção 4). Perfil v11, formato 3, `test_criterion` opcional, e a ordem dos critérios.

## 9. O que mudou em cada crate (RD-91) e os dados

Nenhum crate mudou nesta parada, nem `tools/` ou as fixtures. Os arquivos novos são este relatório e `docs/reports/passo-04/dados/`.

`dados/` (os scripts rodam fora do repositório, sobre cópias):
- `medir4/`: o programa de medição (`main.rs`, `Cargo.toml`, o `Cargo.toml` do workspace da cópia) e os diffs dos dois pontos de registro na cópia de `librarian-ingest`:
  - `resolve.rs.diff`: o motivo de cada `NoCandidate` e `OutOfChain`, a origem de cada `unique` e o tipo de cada `Scoped::Nothing`;
  - `graph.rs.diff`: as ocorrências sem dono.

  A cópia dá o mesmo grafo do run: 16.239 e 2.545 chamadas, nenhuma faltando.
- `gerar.js` e `gerar-sint.js`: os runs novos numa cópia da `.studio`, e os projetos sintéticos.
- `analise.js`: as contagens das seções 1.1 a 1.5. Saída em `previsao.json`.
- `amostra-prev.js`: a seção 2. Saída em `amostra-prevista.txt`; `--forma-import` e `--sem-candidatas` dão as opções de D3.
- `patch-medir.js`: a cópia do `medir.js` que lista os 42 do gabarito.
- `patch-portao.js` e `portao-passo4-proposto.js`: a régua proposta. Na cópia, o caminho dos projetos sintéticos foi trocado para o do repositório.
- `portao-classificacao-nova-sobre-hoje.md` e `.binario.json`: a prova da seção 3.
