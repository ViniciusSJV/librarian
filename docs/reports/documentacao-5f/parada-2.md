# Documentação 5f, Parada 2: a escrita

**Data:** 10/12/2026. **Estado:** validado pelo usuário em 10/12/2026, com as quatro mudanças da seção 3.1.

Sessão só de documentação: nada de código, fixtures, linha de base ou `.studio` original mudou, e nada foi instalado.

## 1. As decisões do usuário (10/12/2026)

| Decisão | Escolha | RD |
|---|---|---|
| D1. As 47 que diferem do inteiro | (d): a verdade validada contra o fonte inteiro; artefato do recorte pela categoria do portão; refina o item 3 da RD-209 | RD-226 |
| D2. Os arquivos que o leitor não entende | (a): o limite escrito, as 9 validadas normalmente, os números em "Para acompanhar" | RD-227 |
| D3. O `__getattr__` | (d): fica como está; fecha a RD-218 | RD-228 |
| D4. Os singletons | (a): o passo 5g, depois do 5f e antes do segundo projeto Rust | RD-229 |
| D5. O Polar no portão | (A): a chave `polar-d2` na `.studio` original, com a população inteira | RD-230 |
| D6. A fixture, o registro e os lotes | a recomendação, com a condição do "fonte obrigatório" | RD-231 |
| A nota para a spec do 6 (do chat) | transcrita | RD-225 |

## 2. As duas respostas que as decisões pediram [verificado]

**D1, condição 2: quantas das 47 dependem só do rótulo do alvo.**
- O `amostra-5f.json` guarda do inteiro só o rótulo do alvo. A comparação de categoria depende dele quando a resposta do inteiro tem alvo (linha cheia ou tracejada): **20 das 47**. As outras 27 são lacunas no inteiro e não dependem de rótulo.
- **As 20 têm o id do alvo** no medidor do inteiro (`C:\Users\beatl\librarian-gabaritos\passo-05e\final3\pt.jsonl`), e o id dá o arquivo e a linha.
- **Os rótulos repetidos**, contados no `symbols.jsonl` da edição do inteiro (run `20261210-060311`): **um caso**. É `create_subscription`, de `tests/subscription/test_endpoints.py:3117`, que existe em `scripts/create_subscription.py` e em `tests/fixtures/random_objects.py`. O id do alvo aponta para `tests/fixtures/random_objects.py`, que é o alvo do mypy (`tests.fixtures.random_objects.create_subscription`). A comparação não se engana.
- A spec manda a sessão de código comparar pelo id, não pelo rótulo.

**D2: há versão do `rustpython-parser` que leia o PEP 758?**
- Consultei o índice do crates.io com `cargo search`, sem instalar nada: a última `rustpython-parser` é a **0.4.0**, a que o Librarian usa (`crates/librarian-ingest/Cargo.toml:13`). Ela não lê o PEP 758, como os 7 erros do recorte mostram.
- **Só nota, não proposta:** existe `rustpython-ruff_python_parser` 0.16.10 ("Unofficial fork for RustPython"), uma cópia do parser do Ruff; **não conferi** se ela lê o PEP 758. Seria o parser do Ruff, congelado pela RD-27 até depois do passo 8 (RD-33). Na spec-05f e no `00-estado.md` ela não aparece.

## 3. O que mudou em cada arquivo

| Arquivo | O que mudou |
|---|---|
| `docs/plano/decisoes.md` | RD-225 a RD-232 antes de "Notas para as specs"; o título (RD-1 a RD-232) e a linha do estado |
| `docs/plano/spec-05f-verdade-do-polar.md` (novo) | a spec, no formato da spec-05e: o objetivo; o que muda (a verdade contra o fonte inteiro; a ficha e as perguntas por estrato; o registro e os lotes; a marca de artefato pelo id; a fixture; o Polar no portão; a linha de base; as `.studio` de `%TEMP%`); o que não muda; os limites (o E10 e a R1, os arquivos não lidos, o `__getattr__`, o `loadGraph`, a marca do código do 5e); as paradas; o critério de pronto; o que o portão mede; os riscos; as conferências. O estado: "aguarda a validação do usuário" |
| `docs/plano/PLANO.md` | as fontes (RD-1 a RD-232) e a nota das specs; a linha do 5f reescrita; **a linha nova do 5g** (depende do 5f); o segundo projeto Rust continua dependendo do 5f (a regra dos singletons é do Python; a ordem 5f → 5g → Rust → 6 fica na ordem dos passos); o 6 passa a depender também do 5g; no passo 7, o aviso de "projeto analisado em parte" conta os arquivos não lidos (RD-227); o parágrafo dos singletons diz "decidida na documentação 5f (RD-229): antes do 6, no passo 5g" |
| `docs/plano/spec-06-ligacoes-guardadas.md` | no item 3 (o registro de vistos), a nota "Para a revisão desta spec (RD-225)" |
| `docs/plano/00-estado.md` | a data; 232 decisões; o fechamento do 5e com `9b9e053` e o run `48499148494`; a entrada da documentação 5f; o próximo trabalho (validar a spec, o 5f em duas sessões, o 5g, o segundo projeto Rust); a ordem dos passos com o 5g; em "Para acompanhar", os arquivos não lidos e a nota do `CLAUDE.md:44`; em "Dados fora do Git", a pasta da documentação 5f e o destino das `.studio` de `%TEMP%` |
| `docs/reports/documentacao-5f/parada-1.md` | a seção 1 corrigida ("cerca de 29", não "cerca de 25", com a nota da correção); a seção 9.2 aponta para este relatório |
| `docs/reports/documentacao-5f/parada-2.md` (novo) | este relatório |
| `README.md`, `README.pt-BR.md` | a linha do 5g na tabela dos passos, "planejado", com o mesmo texto nas duas línguas (autorizado pelo usuário em 10/12/2026) |
| `docs/reports/documentacao-5f/dados/as47.json` (da Parada 1) | as 47, os grupos, as categorias e as reposições da opção (c) |

**O run `48499148494`, conferido pela API pública** (`curl`, 10/12/2026): `test (windows-latest)` e `test (ubuntu-latest)`, os dois `completed`/`success`, no `9b9e053`.

**Não mudou:**
- `crates/`, `tools/`, as fixtures, a linha de base e o `CLAUDE.md`.
- A linha do 5f nos READMEs (`README.md:126`, `README.pt-BR.md:130`).

## 3.1 As quatro mudanças antes do commit (usuário, 10/12/2026)

1. **A RD-232** (texto do usuário): uma linha cheia falsa (`link_falso`) achada na validação é parada obrigatória; o usuário decide, antes de gravar a linha de base, entre corrigir num passo próprio (o 5g é o candidato) ou aceitar como erro conhecido. Entrou no `decisoes.md` e na spec-05f, em "Paradas" (o lote e a Parada 7) e em "Critério de pronto"; as contagens passaram a 232 no `decisoes.md`, no `PLANO.md`, no `00-estado.md` e na spec.
2. **O E11 na spec-05f** ("Os limites que ficam"): escrito como previsão [leitura], porque a marca só é calculada depois da verdade (RD-226).
3. **O exemplo do 5g no `PLANO.md`.** O nome muda no import [verificado, no clone em `d15f7e7`]:
   - o singleton: `subscription = SubscriptionService()` em `polar/subscription/service.py:5482`;
   - o import: `from polar.subscription.service import subscription as subscription_service` em `polar/checkout/service.py:133` (também em `polar/backoffice/subscriptions/endpoints.py:53` e `polar/catalog_migration/service.py:26`; 14 arquivos de `polar/` com esse import, por grep da linha exata, que não pega o import em várias linhas nem o `import` dentro de função);
   - o uso: `subscription_service.uncancel(…)` em `polar/backoffice/subscriptions/endpoints.py:876`.

   O exemplo da linha do 5g passou a escrever o import, e "o import com `as`, que muda o nome" entrou como o primeiro dos casos perigosos. O parágrafo dos singletons diz "importado com `as`".
4. **O "Onde entra" da RD-225:** "spec-06, item 3; `decisoes.md`".

## 4. O que mudou em cada crate (RD-91)

Nada.

## 5. A `.studio` original e o `%TEMP%` [verificado]

**A `.studio` original, no fim da Parada 2**, igual à do começo da sessão: Healthchecks `cbf718d99cc6…` (933 arquivos), ray tracer `44c30cc5b50d…` (43), `facts.jsonl` `57a5546d…`. Continua com as duas chaves.

**O `%TEMP%`:** existem `librarian-5e-rtpiP9` e `librarian-5e-08BJds`. **A `librarian-5e-vjBMmq` não está mais lá**, e esta sessão não apagou nada. A sessão de código do 5f lista o que houver antes de apagar (RD-230).

## 6. Para validar

- **A [spec-05f](../../plano/spec-05f-verdade-do-polar.md):**
  - "O que muda", itens 2 (a ficha e as perguntas), 3 (o registro, a condição do "fonte obrigatório", os lotes) e 4 (a marca pelo id);
  - "Os limites que ficam";
  - "Paradas".
- **O `decisoes.md`:** as RD-225 a RD-232, com a sua escolha em cada uma.
- **O `PLANO.md`:** as linhas do 5f e do 5g, as dependências do segundo projeto Rust e do 6, e o passo 7.
- **O `00-estado.md`:** "Próximo trabalho" e "Para acompanhar".
- **Os READMEs:** a linha do 5g (`README.md:127`, `README.pt-BR.md:131`).
