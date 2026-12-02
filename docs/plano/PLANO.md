# Plano da reestruturação do Librarian

**Estado:** validado pelo usuário em 30/11/2026 (Parada 2 da sessão de documentação, `9bb925e`).

**Fontes:** [decisoes.md](decisoes.md) (RD-1 a RD-105), [classificacao.md](classificacao.md) (o que fica, muda, falta e sai; ids A1, EF4, ES9…), [desenho.md](desenho.md) (ids, ligação guardada, contrato v0), [visao-e-metodo.md](visao-e-metodo.md) e os relatórios do mapeamento em [docs/reports/mapeamento/](../reports/mapeamento/) (01 a 09).

## Princípios

- **O que o Librarian é** (RD-3): um hub de evidências. Liga como um compilador (linha cheia, tracejada, lacuna), percorre a partir de nós de entrada e entrega ao agente o pedido, com selos, lacunas e o que ficou de fora. Não interpreta, não mede, não executa, não propõe e não fala com LLM (RD-1, RD-5, RD-11).
- **O núcleo não gera texto** (RD-38); o back-end é em inglês (RD-20); avisos e recusas vêm de um catálogo único, fechado por versão do contrato (RD-54, RD-60).
- **Cada passo com paradas, portão de precisão e validação do usuário** (RD-22; DEC-34). O portão mede sem interrupção do passo 3 ao 8: a chave das fixtures nunca muda (RD-57).
- **Na dúvida, o código fica** sem uso e sem melhora (RD-23).
- **Vocabulário** (RD-39): linha cheia, tracejada, lacuna; homônimos; visto; "portão" só o de precisão e o de claims; o resto é conferência.

## Os passos 0 a 8

Ordem das RD-22, RD-23 e RD-27. Cada passo tem uma spec, `spec-NN-*.md`, nesta pasta (feitas nas Paradas 3 e 4 da sessão de documentação; a do 4b, na documentação 2). Nenhum passo começa sem a spec validada e sem autorização do usuário.

| Passo | Objetivo (uma frase) | RD que cumpre | Depende de |
|---|---|---|---|
| **0. Preparação** | Deixar a régua repetível e conferir as hipóteses do desenho antes de mexer no código: backup da `.studio` e do gabarito, gabarito com comando único e versões (indexadores SCIP), as conferências das RD-47, 49, 50 e 55, a medição das tracejadas por causa e a linha de base do portão. | RD-21, RD-30, RD-36 (a medição), RD-47, RD-49, RD-50, RD-55; o que o passo decidiu: RD-66 a RD-72 | — |
| **1. Remoção** | Tirar do escopo o que sai: o Medir, a Escada, a Régua, o portão de mudanças, o Portão 3 do fato, o transporte ao LLM, a prosa, as skills, o SYSTEM, o campo `language` e as baterias que testam o que sai; as três peças do ciclo da lacuna saem do `ladder` para um módulo próprio. | RD-1, RD-5, RD-20 (o que sai), RD-22 (item 1), RD-23, RD-41, RD-42, RD-43 (o Portão 3), RD-44, RD-64 (o que não sai); o que o passo decidiu: RD-80 a RD-89 (a cidade 3D e o three.js saem; as instruções ao modelo e o `language` ficam até o passo 5; o formato do pacote não muda; a nova tentativa da RD-73 não entrou, porque a abertura não pede mais nada ao CDN) | 0 |
| **2. Inglês e catálogo** | Passar tudo o que o back-end produz para o inglês, com o catálogo único de cinco tipos fechado no schema, a partir do inventário do relatório 09; inclui o congelado. | RD-20, RD-26 (recusas com identificador), RD-39 (nomes no código), RD-42 (nomes do ciclo da lacuna), RD-54, RD-60, RD-61, RD-63, RD-64, RD-74 (o aviso dos tipos de relação não calculados no catálogo) | 1 |
| **3. Ids** | Dar a cada símbolo um id de identidade estável na gramática do SCIP, com a chave do projeto escolhida pela pessoa, e a cada ocorrência uma identidade relativa ao dono, com a prova em bytes. | RD-17, RD-18 (identidade), RD-29, RD-47, RD-48, RD-49, RD-50, RD-57 (a conferência das `occKey`), RD-58 (o módulo como dono); RD-66, RD-67, RD-69 (os descritores conferidos no passo 0) | 2 |
| **4. Marca de teste e `unique` tracejada (o 2.4f)** | Marcar o código de teste também pelo lugar, com o critério, e fazer o `unique` virar tracejada com "fora do projeto" como opção; o descarte por regra vira linha cheia para fora. | RD-8, RD-16, RD-62 | 3 |
| **4b. O tipo escrito nas tracejadas (a)** | Separar as 26 tracejadas da verdade validada em que a régua sabe o tipo (RD-72) em "tipo escrito no código" e "tipo só inferido"; só as de tipo escrito viram linha cheia, as outras ficam tracejadas com o motivo declarado. Sem dedução. | RD-72, RD-76; o que o passo decidiu: RD-134 a RD-144 (a separação, os seis padrões P1 a P6 do Rust, cada nome pelo escopo, e o motivo só onde o código mostra que o tipo vem de fora) | 4 |
| **5. Lacunas declaradas e selos** | Declarar no contrato o que o Librarian não vê (o arquivo não lido, a escrita de campo no Python) e pôr os selos e os textos de escopo como identificadores; o portão de claims com `refusal` e `adjustment`. | RD-18 (arquivo não lido), RD-20 (o contrato em claims), RD-24 (só a marca dos 26 fatos de agente), RD-26, RD-33 (até o Ruff), RD-45, RD-54, RD-58, RD-60, RD-63, RD-65 (a marca e o selo `FACTS_APPROVED_BY_AGENT`; o campo de quem revisou fica para depois do 8) | 2 e 4 |
| **6. Guardar as ligações e os vistos** | Calcular as decisões da regra uma vez e guardá-las com a edição (uma ligação por chamada, veredito imutável), com o registro de vistos à parte, só de acréscimo e só de pessoa, e a carga inicial gerada das fixtures. | RD-9, RD-27, RD-35, RD-50, RD-51, RD-52, RD-55 (a carga), RD-57 (a carga por script), RD-69 (os 40 pares identificáveis), RD-74 (o tipo de relação no veredito guardado) | 3, 4, 4b e 5 |
| **7. Percorrer e entregar por contrato** | Um percurso só, pelas ligações guardadas: segue a tracejada com visto, para na sem visto e a entrega como ponta "não seguida", declara cada corte e entrega pelo contrato v0; o envelope e o inventário passam a ler as mesmas ligações. | RD-2, RD-15 (o envelope), RD-27, RD-35, RD-36, RD-40, RD-53, RD-55 (o percurso), RD-58, RD-62, RD-74 (o tipo de relação na entrega; os tipos não calculados declarados) | 6 |
| **8. O front simples** | Abrir o projeto, navegar por busca e índice pedidos ao servidor, ver quem chama e o que é chamado e dar o visto em cada ligação; pronto quando passar a "volta no trajeto conhecido". | RD-27, RD-35, RD-37, RD-56, RD-73 (terceiros sem CDN) | 6 e 7 |

**Notas para as specs** (registradas em [decisoes.md](decisoes.md), "Notas para as specs"): o limite de nós do código (300) contra o do contrato (120), no passo 7 (MAP-O125); o selo de revisão por pessoa nos 26 fatos aprovados por agente, no passo 5 (MAP-O126); o corte por profundidade silencioso, no passo 7 (MAP-O120).

**Pergunta aberta, decidir antes do passo 7** (RD-123, opção C): a chamada que o escopo liga a algo de fora do projeto (um import de fora, um builtin, o prelúdio do Rust) e que **não tem nome igual** no projeto continua lacuna (`NO_CANDIDATE_IN_PROJECT`), mas a regra sabe que ela vai para fora. Medido no passo 4: 3.052 no Healthchecks (2.348 import de fora, 704 builtin) e 24 no ray tracer (16 prelúdio, 8 `use` de fora). Exemplo: `render` (`from django.shortcuts import render`, com uma função `render` no projeto) vira linha cheia para fora pela RD-123, e `redirect`, importado do mesmo jeito mas sem nome igual no projeto, continua lacuna, com o mesmo conhecimento. Decidir se também vira linha cheia para fora (relatório `docs/reports/passo-04/parada-1.md`, seção 1.3). **Decidir junto, antes do passo 7, um limite achado no passo 4** (`docs/reports/passo-04/parada-2.md`, seção 4): o "receptor importado de fora" é decidido pelo primeiro nome do receptor (`crates/librarian-ingest/src/resolve.rs:760`, `module`); erraria se uma função de fora devolvesse um objeto do projeto (`get_object_or_404(…).m()`, `apps.get_model(…)`), que até o passo 3 saía lacuna e desde o passo 4 sairia linha cheia para fora. Hoje, 0 casos nos dois projetos.

**Decidir também antes do passo 7, junto da opção C e do limite do receptor** (passo 4b; `docs/reports/passo-04b/parada-2.md`):
- **A linha cheia apoiada numa tracejada** (RD-139): o tipo do receptor vem do retorno escrito de uma chamada que a regra liga só pelo nome (`unique`) ou por homônimos (o 2.3c, DEC-41). Ex.: `profile = Profile.objects.for_user(user)` e `profile.send_instant_login_link()` (`hc/accounts/views.py:238-239`). Medido: Healthchecks, 5 de 16 linhas cheias tipadas pelo retorno; ray tracer, 0 de 201. As 5 são certas; o 4b só proibiu isso para o `let x = r.m(..)` do Rust (RD-137).
- **O `receiver_types` de hoje acha o tipo só pelo nome** (RD-142): `basis: type`, linha cheia no Rust (`crates/librarian-ingest/src/resolve.rs:686-687`; `graph/v2.rs:58-60`). Um tipo de fora com o mesmo nome de um do projeto daria linha cheia falsa. Hoje, 0 casos nos dois projetos (`grep`). Os padrões do 4b já leem pelo escopo (RD-141).
- **O limite do P1** (RD-144): no Rust, o método próprio de um tipo de fora ganha do método de trait do projeto, e a regra não conhece os métodos da `std` (`x.floor()` com `impl Arredonda for f64`, `tests/tipo_escrito_4b.rs`). Hoje, 0 casos nos dois projetos.

## As cinco classes de relação (RD-74)

Cada ligação da entrega diz o tipo de relação (`relation_kind`, no contrato v0). A lista é fechada; o que o Librarian ainda não calcula fica na lista, e a entrega o declara com o aviso `RELATION_KIND_NOT_COMPUTED` (tipo `cut`, fora do ciclo da lacuna), para a ausência não parecer "não existe".

| Classe | No contrato | Hoje | Quando |
|---|---|---|---|
| Chamada | `call`, com o `call_kind` (`calls`, `instantiates`, `decorates`) | calculada (`graph/v2.rs:393-402`) | no schema desde a documentação 2; o aviso no catálogo no passo 2; na entrega no passo 7 |
| Resolução semântica (o tipo, o import, o escopo) | não é tipo de relação: é a origem da ligação (`basis`) | a regra de hoje | o `basis` fechado no passo 2 (RD-58) |
| Fluxo de dados (leitura e escrita de campo) | `field_read`, `field_write` | não calculado, nas duas linguagens: a regra não resolve campo (EFa8); o Python nem separa escrita de leitura (RD-45) | depois do passo 8, com o parser do Ruff (RD-33, RD-45) e antes do recorte (RD-31) |
| Dependência de controle | `control_dependence` | não calculada | sem data, depois do passo 8 |
| Execução observada | não é tipo de relação: é a origem "observada" (RD-19) | não existe | com o agente de experimentos, depois do passo 8 |

## Congelado até o passo 8 terminar (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. Por ora, o léxico e as perguntas são feitos pelo próprio Claude Code. A tradução do passo 2 os alcança (RD-61). Consequência aceita: sem o perfil do Django, não há ligação da rota para a view; no Healthchecks, o front começa pela função.

## Depois do passo 8

Sem ordem fixada entre si, salvo onde dito. Cada um vira passo próprio, com spec, paradas e portão.

| O quê | RD | Condição ou nota |
|---|---|---|
| **O parser do Ruff**, com a leitura e a escrita de campo separadas no extrator de Python | RD-33, RD-45 | Antes de usar o Librarian numa empresa; antes do recorte por campo. O extrator é mexido uma vez só. A forma de depender do parser (commit fixado ou fork) se decide na hora. |
| **O recorte por relevância**, por program slicing (para trás, para frente, por campo), com o que ficou de fora declarado | RD-15, RD-31 | Gabarito de recortes validado pelo usuário antes de implementar. É a entrega 4 da visão. |
| **O CodeQL** como segunda opinião de fluxo de dados, só em código aberto, nunca dependência do Librarian | RD-32 | Junto com o recorte. |
| **O perfil do Django** (rota → view, `include` → `urls.py` do app) | RD-18 | Antes dele, a função citada como valor passa a poder ligar a funções (RD-18, CF4). |
| **Os agentes**: o do léxico (RD-10 a RD-13), o do acervo, com o LLM local e um conjunto fixo de conferência (RD-15, RD-34), o de experimentos (RD-19), e os de impacto, performance e documentação | RD-10 a RD-15, RD-19, RD-24, RD-25, RD-34, RD-43, RD-64, RD-65 | O acervo, quando descongelar: o campo obrigatório de quem revisou (pessoa ou agente, com modelo e versão) e a recusa do portão sem ele (RD-24, RD-65), a entrada própria da pessoa (RD-25), o fato de mudança com o registro de execução do agente (RD-43; a captura do graph-engine é candidata a conferi-lo, RD-64). |
| **A cópia de trabalho das medições** (o agente de experimentos): ela fica fora da `.studio`, em `%TEMP%librarian-copies<chave>…` (`crates/librarian-studio/src/execution.rs:444`, `:602-606`), pela chave do projeto. Desde o passo 3 a chave é escolhida (RD-116) e pode se repetir entre instalações: a pasta da cópia tem de distinguir a instalação | RD-19, RD-116 | Achado do passo 3, Parada 2 (`docs/reports/passo-03/parada-2.md`, seção 3). O código é do Medir, sem rota e congelado (RD-27, RD-81); os testes já usam uma chave por teste. Resolver quando a execução voltar com os agentes. |
| **A busca e o léxico** voltam a evoluir: o corte de 60% só com os grupos que acham algo, termos sem hit como lacuna | RD-13, RD-14, RD-18 | Depois de descongelados. |
| **Tirar o teto do caminho** (6 níveis, 120 nós) | RD-2 | O contrato v0 mantém o teto (RD-58). |
| **Fronteiras entre sistemas** (ids por projeto para ligar projetos; IaC, contratos) | RD-3, RD-17 | O id de identidade já leva o projeto (RD-47, RD-48). |
| **A dependência de controle**, como tipo de relação calculado | RD-74 | Sem data. Até lá, a entrega a declara como não calculada. |
| **A limpeza dos `.md` antigos e a documentação nova** (Diátaxis: `tutorials/`, `how-to/`, `explanation/` com um arquivo por crate, `reference/`; `docs/plano/` e `docs/reports/` ficam como estão) | RD-91 | Os `.md` antigos da raiz e as pastas sem papel vão para `docs/historico/`, sem apagar, depois de conferir quem aponta para cada um; pode ser antecipada se um `.md` antigo confundir uma sessão. Até lá, nenhum `.md` novo fora de `docs/plano/` e `docs/reports/` (os READMEs são exceção), e cada relatório de passo diz o que mudou em cada crate. |
| **Os modelos de framework do CodeQL como referência** para escrever os perfis (Django, Flask/FastAPI, Spring) | RD-132 | Não é dependência: o CodeQL não roda nem entra no Librarian (RD-32). Cada regra é rejulgada pela régua do Librarian (linha cheia só quando está escrito; o que o framework gera sem corpo, como o `findByNome` do JPA, vira ligação a "gerado pelo framework", com selo), porque o CodeQL é feito para segurança. O perfil grava de onde veio cada regra e para que versão do framework vale, e passa pelo portão com amostra validada. A licença se confere na hora. |
| **A conferência de entrada num projeto novo**: sortear uma amostra pequena de ligações (por semente, RD-119) e validá-la à mão antes de confiar nas linhas cheias | RD-133 | O "zero linha cheia falsa" foi medido só no Healthchecks e no ray tracer. A lacuna não é erro; o que se procura é a certeza falsa. |
| **Normalizar e deduplicar os fatos do acervo** com um modelo ajustado (fine-tuning), num agente | RD-75 | Ideia sem data, junto do agente do acervo (RD-15, RD-34). Só com um acervo grande; antes, medir se um modelo sem ajuste dá conta; treino só com equivalências confirmadas por pessoa. Não vale para as ligações. |
