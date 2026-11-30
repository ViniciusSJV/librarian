# Passo 1: o que fica e o que muda (só documentação)
 
**Estado:** **partes A, B1, B2 e C validadas pelo usuário em 26/11/2026; partes D e E validadas em 30/11/2026.** A (geração do grafo e das ligações): decisões 8 e 9; A1 confirmada pela parte C. B1 (o léxico): decisões 10, 11 e 12 (claims, portão entre o agente e o Librarian, a pessoa sempre valida antes de salvar). B2 (a busca): decisão 13; o corte de 60% muda pela decisão 18. C (o extrator): decisões 16 e 18. D (envio e conferência): decisões 20, 24, 25 e 26. E (percurso, envelope, Medir, Escada, Régua): decisões 35, 36 e 40 a 46. Nada muda no código por causa deste documento. A mudança vem depois, passo a passo, com o portão.
 
**Fontes:** os relatórios do mapeamento (`docs/reports/mapeamento/01` a `08`), lidos pelo sync. Onde o relatório marcou "leitura minha", a classificação também é leitura. Os ids `MAP-On` apontam para o relatório de onde vem cada item.
 
**Classes:** **fica** (existe e atende); **muda** (existe, precisa mudar: onde); **falta** (não existe: projetar); **sai** (sobra para o objetivo).
 
**Ordem do passo 1 (decisão 7 do usuário):** (A) a geração do grafo e das ligações; (B) o léxico e a busca (parte 5); (C) o extrator (A1); (D) o envio e a conferência (parte 7); (E) a volta às ligações (parte 8). **Todas feitas.** Depois: o desenho, a sessão de documentação e o passo 0.
 
**Vocabulário (decisão 39):** "portão" só para o **portão de precisão** e o **portão de claims**; o resto é "conferência" (ex.: a conferência do léxico). Onde este documento, escrito antes, diz "portão do léxico", leia-se "conferência do léxico".
 
**Duas medições sustentam a parte A, as duas conferidas por execução em 26/11/2026:**
- **Amostras validadas pelo usuário** (parte 3, 2-bis): os falsos de linha cheia de hoje são 4, todos `unique`; os 18 usos ligados falsos são todos `unique`; o tracejado por nome tem todas as candidatas falsas em 15 de 32.
- **Gabarito do 2.4e** (parte 4, J5: a comparação refeita a partir das saídas guardadas deu o mesmo `medicao.json` byte a byte): fora de testes, **42 candidatos a link falso** (30 Healthchecks, 12 ray tracer), **todos `unique` numa chamada de método**; zero em `type`, `trait_default`, `import`, `scope` e `receiver`. Por família: FM-1 (dublê de teste) 17, todos no Healthchecks; FM-2 (método de biblioteca com o nome de um do projeto) 13 no Healthchecks e 12 no ray tracer. Os 12 do Rust vêm só do índice; a execução do Rust não enxerga esses casos. **São candidatos** (suspeitas das réguas); a verdade validada pelo usuário cobre uma parte (os 10 da FM-2 validados no 2.4e e as amostras). As réguas não foram refeitas.
---
 
## A. Geração do grafo e das ligações (validada)
 
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| A1 | Extratores Rust (`syn`) e Python (`rustpython`) gravando a edition imutável, com hashes | É a base de tudo; a chamada crua guarda o lugar exato (bytes, nome, regra do tipo). **Confirmada pelo mapeamento do extrator inteiro (parte C, decisão 18)**, com as mudanças e faltas listadas lá | 03 (A), 01, 06 |
| A2 | As ligações por `import`, `scope`, `receiver`, `type` e `trait_default` (linha cheia; decisão 8) | Ligam como um compilador; **nenhum falso** nas amostras validadas nem no gabarito do 2.4e | 03 (C, E, 2-bis), 04 (J5) |
| A3 | A cadeia de bases e o despacho do Python (2.4b, 2.4c), que dão "os corpos que podem rodar" | É a tracejada por tipo do modelo do usuário; os 4 casos medidos têm verdade ambígua, nenhum falso | 03 (B, C, 2-bis) |
| A4 | As guardas do Python (nome religado, atributo, `__getattr__`, `Protocol`, metaclasse, nome privado, `super()`) | Evitam links falsos conhecidos | 03 (F, MAP-O29) |
| A5 | A `evidence` com o lugar da chamada e o hash da fonte | Rastreabilidade de onde a ligação foi lida. (Falta a outra metade: ver A-muda 6) | 03 (G) |
| A6 | O portão de precisão e as fixtures com a verdade validada pelo usuário | São a régua das ligações; nenhum crate as lê, medem de fora | 03 (D), 01 |
| A7 | Os testes da regra (111, 14 arquivos), **menos os 3 de A-muda 9** | Fixam o comportamento passo a passo | 03 (H) |
| A8 | A comparação do gabarito (`medir.js`, `tabelas.js`) | Refeita a partir das saídas guardadas, deu o mesmo resultado byte a byte; só lê e grava na pasta de saída | 04 (J5) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | `unique` | Linha cheia; decide **pelo nome**; é a origem de **todos** os falsos de linha cheia de hoje (4 nas amostras, 42 candidatos no gabarito) e dos 18 usos ligados falsos | Sai da linha cheia; vira tracejada com "fora do projeto" como opção (decisão 8, MAP-Q9) | 03 (C, E, MAP-O24), 04 (J5) |
| 2 | `homonym` por nome (`graph_edge`) | Tracejada "A ou B"; em 15 de 32, **todas** as candidatas são falsas e a verdade é de fora | A tracejada ganha "fora do projeto" como opção, como o `unique`; as candidatas continuam visíveis para o agente investigar, sem afirmar que uma delas é a certa (decisão 9) | 03 (MAP-O26, 2-bis) |
| 3 | Origem e certeza | Misturadas no mesmo campo `resolution`; não há campo de certeza | Campos separados: como foi descoberta; quanto se pode afirmar (cheia, tracejada, lacuna) | 03 (D, MAP-O19) |
| 4 | Validação humana | Não existe campo; `chosen` (escolha da pessoa) **apaga** o que a regra diria | A escolha humana fica ao lado da decisão da regra, sem apagá-la; e vai ao acervo | 03 (D, MAP-O20) |
| 5 | Vários alvos da regra | `/api/calls` mostra os homônimos admitidos, não os alvos que a regra deu (2 alvos → 3 homônimos); o inventário faz diferente | Uma única leitura da regra; mostrar os alvos que ela deu | 03 (MAP-O17, O27) |
| 6 | A evidência da **decisão** | A `evidence` é só o lugar da chamada | Acrescentar o que sustenta: a linha do import, da definição, da anotação, a base da cadeia | 03 (D, MAP-O19) |
| 7 | Os motivos de "sem ligação" | "Nenhum nome igual", "descartada pelo escopo ou tipo" e "fora da cadeia" saem com o mesmo motivo; um descarte acima do teto sai como "acima do teto" | Motivos distintos; o descarte é uma afirmação ("não é do projeto"), não lacuna | 03 (MAP-O18, O28) |
| 8 | Ligações não guardadas | Recalculadas a cada pedido, sobre o grafo e a edition | Guardar as decisões da regra junto da edition (imutável), para a auditoria e para o acervo apontar para uma decisão fixa (decisão 9); apontando para o id de identidade, com o id de prova junto (decisão 18, C-falta 2) | 03 (MAP-O16) |
| 9 | 3 testes que fixam um resultado falso como esperado | `tests/resolve.rs:324`, `usos_2_4d.rs:304-305`, `retorno_2_3c.rs:514` | Reescrever junto com a mudança da regra que os corrige; não antes | 03 (F, MAP-O29) |
| 10 | Nomes e comentários | `Resolution` com três sentidos; comentários da precedência e dos campos desatualizados | Nomes próprios e comentários conferidos, no passo que mexer em cada um | 03 (MAP-O21, O22, O30) |
| 11 | O gabarito do 2.4e (as réguas) | Sem comando único; versões das ferramentas não gravadas; saídas e ambiente fora do repositório (`C:\Users\beatl\librarian-gabaritos`); réguas do Python rodam na pasta original do Healthchecks; `rs-sonda/target` fora do `.gitignore`; não confere o commit dos projetos | Antes de refazer as réguas (2.4f?): comando único, versões e saídas guardadas, réguas sobre cópia | 04 (MAP-O35 a O42) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| F1 | Saber o que é código de teste e o que é código de produção | É regra do sistema que falta (decisão 8, MAP-Q11): uma chamada de produção não pode ser ligada com certeza a um símbolo que só existe nos testes. FM-1: 17 candidatos no Healthchecks (o dublê `FakeCurl`); a regra não lê `is_test`. Critério da marca: decisão 16 (C-muda 1) | 03 (F), 04 (J5), 06 (D1) |
| F2 | Reconhecer receptor de tipo da linguagem ou de biblioteca sem tipo escrito | FM-2: 13 no Healthchecks e 12 no ray tracer (`Vec::len` → `Groups::len`, `f64::clamp` → `Color::clamp`); a execução do Rust não enxerga esses casos, só o índice. Pela parte 6, o extrator não grava nada sobre o tipo quando ele não está escrito (D2) | 03 (E, F), 04 (MAP-O37, J5), 06 (D2) |
| F3 | "Fora do projeto" como opção explícita da tracejada e da lacuna | Hoje a tracejada só lista candidatas do projeto; as decisões 8 e 9 pedem essa opção | 03 (C, E) |
| F4 | O estado que o agente usa para pedir mais evidência (ciclo da lacuna) | Não há como a ligação dizer "peça mais" nem registrar a resposta | visão-alvo; 03 (D) |
 
### Sai
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| S1 | `measured` (as contagens do Medir tudo chegando pelo campo `chosen`) | O Medir sai do escopo (decisão 1); hoje ele se mistura com a escolha humana | 03 (MAP-O20) |
 
### O que continua aberto na parte A
 
- Nada. A A1 foi confirmada pela parte C (decisão 18).
---
 
## B1. O léxico (validado)
 
**Papel no objetivo:** o léxico é o dicionário que a **pergunta em linguagem natural** usa para achar o nó ou os nós de entrada no grafo. Ele liga as palavras do domínio, como a pessoa fala ("verificação", "canal", "saturação"), aos termos do código e aos nós e fatos aprovados. Quem propõe é um **agente do léxico**; o Librarian prepara os insumos, confere a proposta no portão (entre o agente e o Librarian) e registra; **a pessoa sempre valida antes de salvar** (decisão 12; DEC-22). O Librarian não fala com LLM (decisão 5).
 
### O fluxo (descrito pelo usuário em 26/11/2026)
 
1. **Depois de montar o grafo,** o Librarian aplica as regras mecânicas (as de hoje e as propostas abaixo: filtros, corte, o que ficou de fora) e monta os insumos.
2. **Os insumos vão ao agente do léxico:** os termos do código, o léxico atual, os termos que não acharam nada e **as fichas conferidas** (os fatos já aprovados por uma pessoa no acervo, com o nó a que se referem).
3. **O agente devolve a proposta em claims** (decisão 11): cada grupo, stop word ou ligação a um fato é uma afirmação que cita a evidência (os símbolos e as linhas onde a palavra aparece, ou o fato aprovado).
4. **O portão confere a proposta** mecanicamente contra o código e contra as evidências citadas; o que não bate é recusado com motivo. O portão confere a forma, não o sentido: um grupo com duas palavras que existem no código, mas que não têm a ver uma com a outra, passa.
5. **A pessoa valida e salva** (decisão 12). O primeiro léxico do projeto é o mais importante e o mais trabalhoso; depois de validado, "fica fechado".
6. **O Librarian registra** a versão nova, quem propôs, o que o portão aceitou e recusou, quem validou e quando.
7. **Resultado na pergunta:** quem perguntar sobre um conceito com fato aprovado (ex.: "a conta da média de saturação de mercadoria") chega pelo léxico ao nó e ao link do fato já aprovado.
8. **Manutenção:** quando qualquer agente mudar o código (melhoria, correção), a mudança passa pelo agente do léxico, que propõe a atualização do catálogo. Essas propostas tendem a ser menores e a já vir com fatos no código, o que facilita; seguem os passos 3 a 6, **também com validação da pessoa**.
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| L1 | Os três insumos mecânicos de hoje: os termos do código (`code_terms`), o léxico atual e os termos de perguntas que não acharam nada (`missed_terms`) | São o que o agente do léxico precisa receber; nada disso usa LLM (passo 2 do fluxo) | 05 (A) |
| L2 | A conferência da proposta contra o código (o portão do léxico): grupo sem palavra do código é recusado; stop word que nomeia algo do código é recusada; a recusa fica no relatório e a pessoa decide | É o passo 4 do fluxo; já pegou 2 grupos e 10 stop words ruins no léxico atual do ray tracer | 05 (D) |
| L3 | A pessoa aplica e confirma no Salvar; o agente só propõe | Passo 5; a validação humana fica antes de salvar, sempre (decisão 12; DEC-22) | 05 (C) |
| L4 | O `lexicon_sha256` gravado em cada pergunta | Liga cada pergunta à versão do léxico que ela usou; permite saber, numa revisão, quais perguntas uma versão afetou | 05 (MAP-O47) |
| L5 | O formato do dicionário em grupos e stop words, palavra única, sem palavra em dois grupos | Simples e conferível; homônimos e ligação a fatos entram como acréscimo (L-falta 1 e 3) | 05 (C) |
| L6 | Onde o léxico mora: o léxico em uso fica no `project.json` do projeto, dentro da `.studio`; pode ser importado do `librarian.json` do projeto analisado (`imported_from`, `store.rs:1507-1508`) | Por ora, mantém assim (decisão 12). No futuro, com vários agentes, pode valer persistir em outro lugar para recuperação; a decidir quando chegar lá | 05 (C, MAP-O46, MAP-O47) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | O vocabulário que vai ao agente | Entram símbolos de teste, blocos `impl`/`module`/`class` e stop words embutidas: no ray tracer o 1º termo é `impl`; no Healthchecks é `test` (2.009); 35 e 51 dos 80 vêm na maior parte de testes | Os mesmos filtros da busca; testes à parte ou marcados (liga com A-falta F1) | 05 (MAP-O43) |
| 2 | O corte em 80 | Parte empates em ordem alfabética (`between` entra, `caps`, `create`, `depth`, `eye` ficam) | Não partir empate; o número vira configuração; o que ficou de fora é declarado ao agente | 05 (MAP-O44) |
| 3 | "Existe no código" | Três sentidos (grupo: token de nome com 3+ letras; stop word: nome, nome qualificado ou caminho; busca: nome, escopo, caminho e corpo). `["identificador","id"]` recusado com 54 símbolos que têm `id` | Um sentido só, o mesmo da busca | 05 (MAP-O45) |
| 4 | Quem passa pela conferência | Só as propostas; o léxico salvo à mão ou importado do `librarian.json` não é conferido (o do ray tracer foi feito pelo Claude no começo, sem portão: usuário, 26/11/2026) | Todo léxico passa pela conferência antes de valer, venha de onde vier | 05 (MAP-O46, MAP-Q16) |
| 5 | O registro | Não guarda qual proposta foi aplicada, quem confirmou, quando, nem o léxico anterior; cada conferência regrava a anterior | Três coisas, mantidas no fluxo mesmo com a validação manual (decisão 12): **(a)** cada versão do léxico guardada, com quem propôs, o que o portão aceitou e recusou, quem validou e quando; **(b)** voltar a uma versão anterior; **(c)** saber quais perguntas usaram cada versão (pelo `lexicon_sha256`) | 05 (MAP-O47) |
| 6 | Regras que só estão nas instruções | "Ao menos uma palavra em português" não é conferida; a palavra nova de um conceito que já tem grupo faz o grupo inteiro ser recusado (`feixe` perdido) | A conferência aplica as regras que pede; a palavra nova é proposta como acréscimo ao grupo existente | 05 (MAP-O48) |
| 7 | A stop word | Só é recusada; `zzz` passa sem nota | Conferir que a stop word aparece em perguntas ou é palavra da língua; o resto vai com nota para a pessoa | 05 (MAP-O49) |
| 8 | A forma da proposta | Sem formato estruturado; a leitura tolera texto em volta e resposta cortada | A proposta do agente chega **em claims** (decisão 11), cada item citando a evidência; o portão confere cada claim | 05 (MAP-O50) |
| 9 | Nomes | `lexico` × `lexicon`; "conferir" com três nomes | Um nome por coisa, no passo que mexer | 05 (MAP-O51) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| LF1 | Homônimos no dicionário | O usuário quer o léxico "com os homônimos e stop words"; hoje não há campo de homônimo e uma palavra não pode estar em dois grupos (ex.: `check` como verificação e como o modelo `Check`) | 05 (C); visão-alvo |
| LF2 | A entrega ao agente do léxico e a volta da proposta, por contrato (claims), com o portão entre o agente e o Librarian | Hoje o Studio monta o pedido e chama o LLM; no fluxo, o Librarian entrega os insumos e recebe a proposta em claims (passos 2 a 4) | decisões 5, 7 e 11; fluxo |
| LF3 | As fichas conferidas como insumo, e a ligação de uma palavra a um nó e ao fato aprovado | Hoje o pedido do léxico não leva fatos do acervo, e o dicionário só liga palavra a palavra; o fluxo quer que a pergunta chegue ao fato aprovado pelo léxico (passos 2 e 7). A ligação aponta para o id de identidade (decisão 18, C-falta 2) | fluxo do usuário |
| LF4 | A atualização do léxico quando o código muda | Hoje não há gatilho; o fluxo pede que toda mudança de código feita por um agente passe pelo agente do léxico (passo 8). Precisa saber o que mudou entre duas editions e propor só a parte afetada; hoje o id de todo símbolo de um arquivo editado muda (MAP-O76), por isso depende do id de identidade (C-falta 2) | fluxo do usuário; 06 (E) |
| LF5 | A vista da diferença entre versões | Para a pessoa validar uma atualização pequena sem reler o léxico inteiro: o que o agente acrescentou, tirou e o que o portão recusou | decisão 12; L-muda 5 |
 
### Sai
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| LS1 | O Studio chamar o LLM para o léxico (provedor, perfil, Ollama ou Claude) | A comunicação com o LLM passa a ser do agente (decisão 5). O caminho `manual`, que monta o pedido sem chamar ninguém, é a base da entrega ao agente | 05 (B) |
| LS2 | A leitura tolerante de resposta em texto livre | Com a proposta em claims (L-muda 8), ela não é mais necessária | 05 (MAP-O50) |
 
### Ideia registrada para o agente do léxico (decisão 13; depois, sem data)
 
**Busca por sentido (embeddings, "Hybrid Search") dentro do agente do léxico, não na busca do Librarian.** Os termos que não acharam nada (`missed_terms`) vão ao agente do léxico; ele pode usar embeddings para achar o termo do código mais próximo pelo sentido (ex.: "parar de pagar" perto de `cancel_subscription`) e **propor isso como sinônimo, em claims**. O portão confere, a pessoa valida, e o sinônimo entra no léxico. A partir daí a busca do Librarian acha a palavra de forma mecânica, explicável e repetível. Motivo: um resultado de embedding só se justifica por "os vetores estão próximos" e muda com o modelo; dentro da busca, isso quebraria "tudo verificado e rastreado" e "não interpreta".
- Se um dia a busca por sentido entrar no Librarian: lista separada, selo próprio ("achado por sentido"), nunca linha cheia, modelo, versão e pontuação gravados, fusão das listas pela posição (cálculo mecânico).
### O `librarian-llm-engine` (consequência das decisões 5 e 11)
 
Hoje ele faz duas coisas diferentes (parte 1):
- **o transporte:** mandar o pedido ao Ollama ou ao Claude e trazer a resposta (`transport.rs`, `ollama/`, perfis, `modelfiles/`);
- **o contrato de claims e a conferência mecânica:** conferir se cada afirmação de uma resposta cita linhas que existem no pacote (`claims.rs` e `claims/*`).
Com os agentes, o **transporte sai** (quem fala com o LLM é o agente) e a **conferência de claims vira o portão** entre o agente e o Librarian. Por isso o crate será refeito: a parte da conferência é aproveitada ou reescrita como o portão; a do transporte sai. (Parte 7, MAP-O88: as duas metades se separam; ver a parte D.)
 
### Pendências do léxico
 
- ~~**O formato da entrega ao agente da pergunta** fica para a parte "envio e conferência".~~ **(Parte D: o contrato é o query de claims, decisão 20.)**
- **MAP-Q16 respondida (usuário, 26/11/2026):** o léxico do ray tracer foi feito pelo Claude no começo, em outro projeto, sem portão nem regras; "não importa". Ele passa pela conferência quando a L-muda 4 for implementada.
- **MAP-Q17:** os pontos de MAP-O43 e MAP-O45 entram como itens a decidir (L-muda 1 e 3).
- **Onde persistir o léxico no futuro** (com vários agentes): fica para depois (L6).
---
 
## B2. A busca (validada)
 
**Papel no objetivo:** a busca é o caminho da pergunta em linguagem natural, pelo léxico, até o nó ou os nós de entrada no grafo, e daí até as fichas que vão ao agente. Ela é mecânica e fica no Librarian. O que o agente recebe tem de dizer o que ficou de fora (objetivo: "com selos, lacunas e o que ficou de fora").
 
**Base:** `05-lexico.md`, Parada 2 (E a H). Execução numa cópia da `.studio`, sem LLM; o original conferido igual depois; 11 testes do léxico e da busca passaram.
 
### O fluxo (proposta do Claude, validada pelo usuário em 26/11/2026)
 
1. **Chega a pergunta** em linguagem natural (de um agente ou da pessoa), ou um **pedido "a partir deste nó"**, que pula para o passo 5.
2. **A pergunta vira termos;** o léxico tira as stop words e troca sinônimos pelos termos do código.
3. **A busca mecânica roda uma vez:** pontua por nome, escopo, caminho e corpo; corta abaixo de 60% de cobertura, contando só os termos que acham algo no código (decisão 18, B2-muda 9); tira os testes, se configurado.
4. **Sai a lista** (`top`); os primeiros (`hits`) viram fichas, e **cada ficha é um nó de entrada** (não só a primeira).
5. **De cada nó, o percurso segue as ligações resolvidas** (cheia, tracejada com "fora do projeto", lacuna), sem acender homônimos. **(Decisões 35 e 36: a tracejada com visto humano é seguida; a sem visto vira ponta "não seguida", com as candidatas, e o agente pede para continuar.)**
6. **Junto de cada nó vêm os fatos aprovados** do acervo sobre ele.
7. **O agente recebe as fichas e o que ficou de fora, com motivo:** hits não entregues, termos que não acharam nada, cortes do percurso, arquivos que não foram lidos (decisão 18). Cada termo sem hit também vai ao agente do léxico.
8. **Se o agente precisa de mais,** pede: mais linhas na mesma ficha (`radius`) ou outro nó, no ciclo da lacuna (até 3 vezes).
9. **Tudo fica registrado:** termos, hits, descartados, hash do léxico.
**Dois caminhos de pergunta hoje:**
- **pela busca** (`/api/ask`): pergunta → termos → léxico → hits → fichas;
- **reunida à mão** (`/api/gathered-question`): a pessoa escolhe as declarações; não há busca nem léxico. As 14 perguntas do Healthchecks na `.studio` são todas deste tipo; a busca pelo léxico só foi testada no ray tracer (MAP-Q18, usuário).
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| BF1 | A busca lexical mecânica: termos da pergunta, léxico (stop words e sinônimos), pesos por nome, escopo, caminho e corpo, corte de 60% de cobertura, desconto para teste | É o caminho até o nó de entrada; determinística (duas buscas iguais dão os mesmos bytes); não usa LLM. O cálculo do corte muda (B2-muda 9) | 05 (E, F, H) |
| BF2 | `top` (quantos resultados a busca devolve) e `hits` (quantos viram fichas) como configurações | São o "quanto entra" que o usuário lembrava; o padrão de `hits` é 1 | 05 (F) |
| BF3 | `exclude_tests` (tirar os símbolos de teste da busca) | Muda o que a busca acha e já é declarado nos limites ("test symbols … were left out"); liga com A-falta F1 | 05 (F) |
| BF4 | `radius` (linhas a mais em volta da ficha), padrão 0 | Não muda o que a busca acha; só aumenta o trecho de cada ficha. É a **forma de o agente pedir mais evidência** no ciclo da lacuna (A-falta F4): "mesma ficha, mais linhas" | 05 (F) |
| BF5 | O registro da busca (`search.json`, com os termos, os hits até `top`, as razões e o `lexicon_sha256`; o hash dele entra no pacote) | Rastreabilidade: dá para refazer e auditar por que cada ficha entrou | 05 (E, G, MAP-O54) |
| BF6 | As recusas quando não há o que entregar: `no_lexical_evidence` e a recusa do `prepare` quando há menos hits que `hits` | O Librarian não inventa ficha; diz que não achou | 05 (acréscimo 4) |
| BF7 | A pergunta reunida à mão (escolher as declarações sem busca) | É o "a partir deste nó" que o usuário fazia no Studio; com os agentes, vira um tipo de pedido: o agente (ou a pessoa) já sabe o nó | 05 (E, MAP-O52) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | O que fica de fora | A consulta que vai para fora não diz: os hits além de `hits`, os termos da pergunta que não acharam nada, o corte da vizinhança. Os candidatos depois de `top`, abaixo dos 60% ou pulados por sobreposição não ficam gravados em lugar nenhum | Declarar ao agente tudo o que ficou de fora, com motivo: hits não entregues, termos sem hit, cortes; e gravar os candidatos descartados no registro | 05 (MAP-O54) |
| 2 | Termo sem hit | Um termo que não toca nada (ex.: `atualiza`) passa sem aviso na consulta; só a página marca | Cada termo sem hit vira lacuna declarada ("a palavra X não achou nada no código") e alimenta os `missed_terms` do agente do léxico (B1, L1) | 05 (acréscimo 4) |
| 3 | O nó de entrada é só o primeiro hit | A vizinhança e o mapa saem só de `hits[0]` | Vários nós de entrada: cada ficha entregue pode ser ponto de partida (a visão-alvo fala em "o nó ou os nós") | 05 (G) |
| 4 | O percurso a partir do nó de entrada | Hoje é a vizinhança do **grafo sintático**, nos dois sentidos, com as arestas de homônimo (`name_candidate`); não usa as ligações resolvidas | O percurso usa as ligações resolvidas, com os estados da parte A (cheia, tracejada, lacuna); nada de homônimo puro aceso como vizinho. Mapeado na parte 8 (decisões 35 e 36) | 05 (MAP-O55); parte A; 08 |
| 5 | Padrões diferentes por caminho | `depth` 2 no Studio × 1 na CLI; a CLI não tem `exclude_tests`; `numbered_lines` muda se o projeto é novo ou vem do `librarian.json` | Um padrão só, o mesmo em todo caminho | 05 (MAP-O57) |
| 6 | A busca roda duas vezes por pergunta | Em `Store::ask` e no `prepare`; o resultado é igual | Rodar uma vez e reaproveitar | 05 (MAP-O56) |
| 7 | `hits` com dois sentidos | Na busca, a lista de resultados; nas configurações, quantos viram fichas | Um nome para cada | 05 (MAP-O53) |
| 8 | A página diz o mesmo para "a busca tirou todos os termos" e "a pergunta não buscou" | Texto único "nenhum termo após as stop words" | Mensagens distintas (vale para a ferramenta de demonstração que vier depois) | 05 (MAP-O52) |
| 9 | O denominador do corte de 60% | Conta todos os grupos da pergunta, inclusive os que não existem no código (`search.rs:243`; grupos em `:208-219`, só sem as stop words). Pergunta com dois assuntos: 1 hit, contra 6 e 10 de cada assunto sozinho | Conta só os grupos que acham algo no código; os outros vão como lacuna (B2-muda 2) e ao agente do léxico (decisão 18) | 06 (anexo, MAP-O73) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| BFa1 | O pedido "a partir deste nó" como entrada do agente, sem pergunta e sem léxico | O caminho reunido à mão existe só no Studio; com os agentes, precisa ser um pedido por contrato | 05 (MAP-O52); visão-alvo |
| BFa2 | A ligação do hit ao fato aprovado | A busca não traz os fatos do acervo sobre o nó achado; a visão-alvo entrega "as fichas com os fatos validados" | visão-alvo; B1 (LF3) |
| BFa3 | Exercitar a busca pelo léxico no Healthchecks | Só foi testada no ray tracer (MAP-Q18); o léxico do Healthchecks está vazio e nunca foi usado por uma pergunta | 05 (MAP-O52); usuário |
 
### Sai
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| BS1 | `depth` e a vizinhança acesa no mapa, como parte da busca | É a configuração "quanto dos vizinhos acende" que o usuário lembrava (MAP-Q19). Só a página lê; não vai na consulta; acende homônimos. O percurso real passa a ser o de B2-muda 4. O desenho 3D provavelmente sai com o front | 05 (F, G, MAP-O55) |
 
### Pendências da busca
 
- **Uma ideia do usuário ainda não formulada** (26/11/2026): algo sobre a pergunta que chega de outro agente quando o léxico já está pronto. Ficou para a parte "envio e conferência"; não foi retomada na parte D.
---
 
## C. O extrator (validado em 26/11/2026; decisões 16 e 18)
 
**Papel no objetivo:** o extrator lê os arquivos do projeto e grava a edition: a cópia fiel de cada fonte, uma ficha por declaração (função, tipo, método, campo) com o lugar exato e a marca de teste, e os diagnósticos do que não conseguiu ler. É dele que saem as ocorrências do grafo e os fatos que a regra de ligação usa. Tudo o que o Librarian entrega começa aqui: o que o extrator não vê, nenhuma ligação vê.
 
**Base:** `06-extrator.md`, Paradas 1 e 2 (commits `52292f4` e `3c610e8`). Execução numa cópia da `.studio`, sem LLM, com runs v9 novos; o original conferido igual depois (`61cd25c1…`, 932 arquivos; `612cdbf6…`, 42). 9 arquivos de testes do extrator e da edition: 44 aprovados, 0 falhas. **O usuário conferiu no código** (decisão 18): `lib.rs:271`, `python.rs:790` e `rust.rs:235`, `prepare.rs:119-120`, `store.rs:351-352` e `:371-373`, `python.rs:102`, `search.rs:243` e `:208-219`. Os números do rótulo adulterado, das rotas e do anexo vêm da sessão.
 
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| E1 | A edition imutável: uma pasta nova por geração, `manifest.json` gravado por último, conferida inteira a cada `load` (o extrator roda de novo e compara) | Reprodutível byte a byte: duas gerações do mesmo código dão os mesmos registros e snapshots; do v8 (18/11) para o v9 os ids dos símbolos são os mesmos. Uma cópia adulterada é recusada | 06 (A, E, MAP-O76) |
| E2 | Os leitores `syn` `=3.0.5` (Rust) e `rustpython-parser` `0.4.0` (Python), com os bytes exatos (BOM, CRLF, `#!`) | A ficha aponta para o trecho certo; é a base da evidência. A versão do leitor do Python muda (C-muda 6) | 06 (B, C, G) |
| E3 | A regra do `construtor` no Python | Zero ligações por tipo que tratam uma função ou um método como se fosse a classe: das 235, 89 de classe do projeto, 141 de `super()`, 5 por retorno anotado. A regra só tira uma classe quando o nome é de uma classe do projeto, ou pelo retorno escrito. *O método não pega:* ligações com `basis` diferente de `type` (como o `unique`) e uma classe do projeto com o mesmo nome de uma função de fora | 06 (ajuste 4, MAP-O75) |
| E4 | Os testes do extrator e da edition (9 arquivos, 44 testes), inclusive o `v1_regression.rs` com a edition v1 congelada | Fixam a reprodução, a detecção de adulteração, os casos de Unicode e as falhas de leitura guardadas | 06 (G) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | A marca de teste | Só pelo atributo no Rust (`#[test]`) e pelo nome no Python (`test*`/`Test*`); o lugar nunca conta. 469 símbolos de teste sem marca no Healthchecks, inclusive o `FakeCurl`; a regra, o grafo e o léxico não leem a marca | Passa a contar a pasta e o arquivo (`tests/`, `test_*.py`, `*_test.py`, `*_tests.py`, `conftest.py`; no Rust, `#[cfg(test)]`), guardando o critério que marcou (decisão 16); a regra de ligação passa a ler a marca (A-falta F1) | 06 (D1, MAP-O64) |
| 2 | O arquivo que o leitor não leu | O arquivo inteiro fica sem fichas; o `prepare` recusa a edition se há qualquer diagnóstico (`prepare.rs:119-120`), sem dizer qual arquivo; o `accept_diagnostics` libera todos de uma vez; `Diagnostic.code` e `.message` não são lidos por ninguém | A pergunta segue; cada arquivo não lido vira **lacuna declarada** ("o arquivo X não foi lido", com a mensagem), entregue ao agente quando o percurso passa por ele (decisão 18) | 06 (A, F, MAP-O61, MAP-O71) |
| 3 | O grafo conferido só na geração | `store.rs:351-352` grava e confere; `store.rs:371-373` só lê. Na cópia, um rótulo adulterado foi recusado pela CLI e mostrado pela página | Conferir o grafo também quando é lido, ou guardá-lo na edition, com a mesma garantia dela | 06 (E, MAP-O70) |
| 4 | A extração refeita a cada pedido | O extrator roda quatro vezes; `Catalog::load` refaz a extração inteira em cada `/api/calls` e `prepare`; os fatos da regra nunca são gravados | Extrair uma vez e guardar (junto com as ligações guardadas, A-muda 8 e decisão 9) | 06 (A, MAP-O58) |
| 5 | Que arquivos entram | Só 15 nomes de pasta são pulados; o `.gitignore` não é lido; pastas ocultas são percorridas; sem limite de tamanho, e o tempo cresce cerca de 4 vezes quando o arquivo dobra | Ler o `.gitignore`, não entrar em pastas ocultas por padrão, avisar sobre arquivo grande; investigar o custo (a causa em `line_at` é leitura da sessão) | 06 (A, MAP-O60) |
| 6 | O leitor de Python fixado | Recusa o que é do Python 3.12 a 3.14 (aspas iguais dentro de f-string, default de parâmetro de tipo, `except A, B:`, t-string): o arquivo inteiro vira diagnóstico. `type X = ..` é lido, mas não vira símbolo. Os dois pilotos não usam nada disso hoje | Atualizar o leitor ou, no mínimo, declarar o que ele não lê (com C-muda 2, o arquivo vira lacuna em vez de parar a pergunta). Troca pelo parser do Ruff depois do passo 8 (decisão 33) | 06 (MAP-O72) |
| 7 | O `type_rule` `construtor` | Grava como "tipo" o texto antes do `(` de qualquer chamada: 698 nós no Healthchecks sem classe do projeto (`super`, `get_object_or_404`, `self.client.get`…). Não gera ligação falsa (E3), mas é homônimo: quer dizer coisas diferentes nas duas linguagens | Gravar só o que é tipo, ou dar outro nome ao que não é | 06 (D2, MAP-O66) |
| 8 | Campos produzidos que ninguém lê | `Source.byte_len` só na conferência; `Diagnostic.code` e `.message` em nenhum lugar; os limites do manifest só na conferência | Passam a ser lidos (o diagnóstico, por C-muda 2; os limites, por C-falta 1) ou saem, no passo que mexer em cada um | 06 (F) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| CF1 | Declarar ao agente o que o extrator não vê | Hoje quase tudo é calado: conteúdo de macro do Rust (só um texto geral na consulta), chamada solta fora de qualquer símbolo (`manage.py`, `register_converter`), `getattr` e nomes em texto (só no manifest), templates, `.js`, `.css` e outras extensões (nada). Passa a ser lacuna declarada, com motivo, e a chegar a `/api/calls` e `/api/used-by` | 06 (ajuste 3, MAP-O59, O62, O63, O71) |
| CF2 | **Um id de identidade estável** para cada símbolo, separado do id de conteúdo | Hoje o id é a prova do trecho (`src:{hash do caminho}:{hash do conteúdo}:{kind}:{início}:{fim}`) e muda com qualquer mudança no arquivo, até uma linha acima. O acervo, as ligações guardadas e o léxico ligado a fatos apontam para a identidade (ex.: caminho + `qualified_name` + `kind`) e guardam junto o id de prova (decisão 18). Forma a desenhar, a partir da gramática SCIP (decisão 29) | 06 (E, MAP-O76) |
| CF3 | Ids distintos por projeto | Hoje o projeto não entra no id (`lib.rs:271`). Decisão 17; forma a desenhar junto com a CF2. *Leitura do Claude, não verificada:* se o caminho for relativo, dois projetos com o mesmo arquivo no mesmo lugar e o mesmo conteúdo dão o mesmo id | 06 (E); decisão 17 |
| CF4 | Função citada como valor | Uma função escrita sem ser chamada (`views.ping`, callbacks, `signal.connect(handler)`, tarefas) vira `attribute_access`, que só tem campos como candidatos (`python.rs:102`): 0 de 30 rotas chegam à view, e 9 arestas de nome vão para campos homônimos. Passa a poder ligar a funções, como tracejada ou lacuna. **Entra antes da 2B** (decisão 18) | 06 (ajuste 2, MAP-O74) |
| CF5 | Rota → view e `include` → `urls.py` do app | `include("hc.api.urls")` é um texto; nada liga o `urls.py` raiz ao do app. É conhecimento do framework: **fica no perfil do Django, na Fase 2B** (decisão 18) | 06 (ajuste 2, MAP-O74) |
| CF6 | No Python, descartar o que é de fora do projeto, como no Rust | O descarte por tipo de fora só vale para método de `impl`; um `Curl` de fora não descarta. É a FM-2 (A-falta F2) | 06 (D2); 03 (F) |
 
### Sai
 
- Nada pelo mapeamento do extrator.
---
 
## D. Envio e conferência (validada em 30/11/2026; decisões 20, 24, 25 e 26)
 
**Papel no objetivo:** é o caminho da entrega ao agente e da volta da resposta. O Librarian monta o pacote (fichas, selos, o que ficou de fora), entrega ao agente pelo contrato e, quando a resposta volta, confere cada afirmação contra as evidências entregues. O que passa pode virar fato no acervo, sempre com uma pessoa aprovando (DEC-22). O Librarian não fala com LLM (decisões 5 e 11) nem gera texto (decisão 38).
 
**Base:** `07-envio.md`, Paradas 1 e 2. Execução numa cópia da `.studio`, sem LLM; o original conferido igual depois. **O usuário conferiu no código os seis itens da decisão 20** (`store.rs:1091-1099`, `:439` e `:448`, `main.rs:344-347`, `store.rs:202-204` e `:228-231`, `claims.rs` (llm) `:221` e `:366-388`, `store.rs:1049-1056`).
 
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| D1 | O query de claims como contrato com o agente | É o que vai ao agente; o query do bundle fica como a prova interna que o Librarian confere (decisão 20, MAP-Q21) | 07 (A, MAP-Q21) |
| D2 | A conferência de claims | Vira o **portão de claims** entre o agente e o Librarian (decisões 11 e 39); confere cada afirmação contra as linhas entregues | 07 (D, E) |
| D3 | O `facts.jsonl`, só de acréscimo, como acervo | No código, o acervo é `projects/<key>/facts.jsonl`, por projeto, nunca a edition (MAP-Q10 respondida pelo código, MAP-O96) | 07 (F, MAP-O96) |
| D4 | As conferências antes de um item virar fato (os Portões 1 e 2 de `facts.rs`) | Exigem a resposta preservada, a conferência com o mesmo hash, a nota e só FACT (ou HYPOTHESIS com mudança). Pela decisão 39, passam a ser conferências dentro do portão de claims | 07 (F) |
| D5 | O registro das decisões de cada revisão (`reviews.jsonl`) e dos eventos do acervo (`promoted`, `revoked`) | Rastreabilidade de quem aprovou o quê e quando; falta o campo de quem revisou (D-muda 7) | 07 (F) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | Os textos de escopo e os selos | Só no bundle e na prosa; o query de claims vai sem eles | O contrato ganha os textos de escopo e os selos (o que cada trecho cobre, "esta fonte descreve código, não execução", "sem seleção por relevância", a frase de cada ficha, a autoria), como frases fixas com identificador (decisões 20 e 38) | 07 (MAP-O77) |
| 2 | A conferência na hora de entregar | O que se mostra para copiar não é reconferido; só a colagem confere | A entrega é conferida na hora de entregar e leva tudo o que vai (decisão 20, MAP-Q22) | 07 (MAP-O78) |
| 3 | As permissões (`inference`, `hypothesis`, `edits`) | Configuração do projeto; a instrução e a conferência dizem coisas diferentes | Vêm no pedido do agente, pergunta a pergunta; o portão confere; a instrução e a conferência passam a dizer o mesmo (decisão 20, MAP-Q23) | 07 (MAP-O82) |
| 4 | O registro da pergunta | `search.json`, `prepare-request.json`, `criteria-before.md`, `claims/*`, `question.json` e `send.json` são regravados | Imutável (decisão 20) | 07 (MAP-O81) |
| 5 | O modelo e a versão | Só o apelido (`sonnet`, `qwen3-coder:30b`); a colagem nem grava a hora | Gravar o modelo e a versão declarados pelo agente, e a hora (decisão 20) | 07 (MAP-O80) |
| 6 | As recusas e os avisos | Em português e inglês misturados, às vezes na mesma mensagem | Identificador fixo em inglês mais uma frase curta em inglês; o agente decide pelo identificador; o front traduz (decisão 20) | 07 (MAP-O86, MAP-O98) |
| 7 | Quem revisou | `/api/review` não tem o campo; a autoria é a constante "revisão humana no Librarian Studio" (`facts.rs:21`) | Campo obrigatório: pessoa ou agente, e qual (modelo e versão, para agente); o portão recusa sem ele (decisão 24). Os 26 fatos atuais do Healthchecks ficam marcados como "aprovados por agente" | 07 (MAP-O94, MAP-Q24) |
| 8 | O ajuste antes de conferir | O `resolve` acerta a linha quando o trecho citado só existe num lugar e acrescenta a citação esquecida, sem dizer | A ajuda fica, mas cada correção é registrada no resultado da conferência, para o agente e a auditoria (decisão 26) | 07 (E, MAP-O90, MAP-O91) |
| 9 | O fato aponta para o texto | Aponta para caminho, nome, linhas e texto citado (`facts.rs:59-62`); uma linha a mais no topo deixa todos os fatos do arquivo `stale` | Aponta para o id de identidade, com o id de prova junto (decisões 18 e 25) | 07 (MAP-O93, MAP-Q25) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| DF1 | A entrada própria para a pessoa gravar um fato, sem fingir ser modelo | Hoje o único caminho é colar um JSON de claims escrito à mão (`/api/paste`), e o fato não diz que foi colado. Passa pelo mesmo portão e fica com a origem "pessoa" (decisão 25). Fecha o ciclo da lacuna e o caso do `lru_cache` do vídeo. Detalhe quando o acervo for mapeado | 07 (MAP-O95, MAP-Q26) |
| DF2 | O fato observado em execução como tipo próprio | Vem do agente de experimentos (decisão 19); separado do fato vindo de modelo | decisão 19 |
 
### Sai
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| DS1 | A prosa no contrato com o agente | Em prosa nada é conferido, e um projeto sem o campo cai em prosa sem avisar (decisão 20) | 07 (MAP-O84, MAP-O85) |
| DS2 | As skills | São lidas e nunca enviadas (decisão 20) | 07 (MAP-O89) |
| DS3 | O transporte ao LLM, o SYSTEM e as instruções ao modelo dentro do Librarian, e o campo `language` | Quem fala com o LLM e monta o prompt é o agente (decisões 5, 11, 20 e 38) | 07 (MAP-O88) |
| DS4 | A Escada, a Régua e o Portão 3 do fato (execução na Régua) | Saem com o Medir e o portão de mudanças, depois de mapeados (decisões 23 e 39; parte 8) | 07 (G) |
 
### Risco conhecido, sem mudança proposta agora
 
- Nada assina o `facts.jsonl` (`facts.rs:296-301`; MAP-O96); um processo de fora pode reescrevê-lo. O pacote de cada pergunta guarda os bytes das linhas de fato que usou.
---
 
## E. Percurso, fixtures, envelope, Medir, Escada e Régua (validada em 30/11/2026; decisões 35, 36 e 40 a 46)
 
**Papel no objetivo:** é o caminho a partir de um nó: o que ele chama e quem o usa, com as linhas cheias, tracejadas e lacunas, até a entrega ao agente. Inclui as peças que hoje andam pelo grafo por conta própria (o envelope e o inventário) e as que executam ou medem (o Medir, a Escada, a Régua e o portão de mudanças), que saem do Librarian (decisão 23).
 
**Base:** `08-percurso-envelope.md`, Paradas 1 e 2 (commits `f940539` e o da Parada 2). Execução numa cópia da `.studio`, sem LLM; o original conferido igual depois. **O usuário conferiu no código:** `views.py:198-209`, `:255`, `models.py:192`, `:493`, `:539` (Healthchecks em `6c05a7a`); `v2.rs:564-567`; `amostra-hc.json:1709-1727`; `envelope.rs:283-284`; `extractors/python.rs:101`, `:645-656`; `owner.rs:174-226`; `inventory.rs:502-528`; `crates/librarian-studio/src/store.rs:75-79`.
 
**Um percurso só (decisão 40):** hoje há três respostas para "quem chama": a rota (segue a regra e para nas tracejadas), o envelope (liga só pelo nome e perde toda chamada com homônimo, MAP-O110) e o inventário (segue todo alvo `Linked`, inclusive os de vários alvos, MAP-O117). Os três passam a ler as ligações guardadas.
 
### Fica
 
| # | Peça | Por quê | De onde |
|---|---|---|---|
| EF1 | Os limites do percurso (profundidade 1 a 6, 120 nós) | A ponta "não seguida" entra na resposta (EFa2). O teto do caminho continua em aberto (decisão 2) | 08 (A) |
| EF2 | As fixtures e a chave `occKey` (caminho e bytes) | Nenhuma fixture guarda id; a remapeação é por âncora de conteúdo (EFa5) | 08 (B) |
| EF3 | As rotas do front simples: `status` (só studio e dados), `browse`, `project`, `generate`, `calls`, `used-by` | O que o passo 8 precisa (decisão 27) | 08 (C) |
| EF4 | O envelope, parte mecânica (`candidates`, `select`, `behavior`, `notes`) | Base do recorte por relevância (decisão 15) | 08 (E) |
| EF5 | `owner.rs` | Contexto de dono do campo; o laço de escritores muda com a decisão 45 | 08 (E, H) |
| EF6 | `ladder::outcome`, `lacuna_names`, `resolve` | Num módulo próprio do ciclo da lacuna: saem do `ladder` no passo 1 e ganham nomes em inglês no passo 2 (decisão 42) | 08 (G, MAP-O116) |
 
### Muda
 
| # | O quê | Como está | O que muda | De onde |
|---|---|---|---|---|
| 1 | O percurso (`calls_from`, `UseIndex::used_by`) | Recalcula a cada pedido; não segue tracejada nenhuma (`v2.rs:564-567`, `uses.rs:337-349`), sem declarar onde parou | Lê as ligações guardadas; segue a tracejada com visto humano, com selo (decisão 35); para na tracejada sem visto e a entrega como ponta "não seguida", com as candidatas e o motivo (decisão 36) | 08 (A, MAP-O101) |
| 2 | O "quem chama" do envelope | `used_by` antigo, por nome, com `candidates == 1` (`envelope.rs:283-284`) | Lê as ligações guardadas (decisão 40) | 08 (MAP-O110) |
| 3 | O inventário (`inventory.rs`) | Segue todo alvo `Linked`, inclusive vários (`:502-528`); as rotas `/api/inventory*` ficam para um agente | Lê as ligações guardadas (decisão 40); fica no back-end | 08 (MAP-O117) |
| 4 | A lacuna `field_without_writer` | Dá a entender que não há escritor; no Python o extrator não vê escrita (`python.rs:645-656`) | No passo 5, diz o motivo verdadeiro: "o leitor de Python não distingue escrita de campo" (decisão 45) | 08 (MAP-O111, O112) |
| 5 | `/api/graph` inteiro na página | 153 MB no Healthchecks | A decidir no desenho (MAP-Q31) | 08 (MAP-O107) |
| 6 | O sorteio de `amostra.js` pelo id | Sorteia por id, que muda com os bytes | Por âncora estável | 08 (MAP-O105) |
| 7 | As rotas "Contrato" (`ask`, `gathered-question`, `evidence`, `paste`, `lexicon/check`, a parte mecânica de `envelope/suggest`) | Chamadas pela página | Saem da página e ficam no back-end, chamadas pelos agentes | 08 (C) |
| 8 | O fato de mudança | Só com execução da Régua (Portão 3, `facts.rs:141-146`) | Exige o registro de execução do agente de experimentos, conferido no portão de claims; até o passo 8, nenhum é aprovado (decisão 43) | 08 (G, MAP-Q36) |
 
### Falta
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| EFa1 | O campo de validação humana na ligação guardada: quem, quando, commit, origem, estado "a revisar" | Decisão 35 | 08 (MAP-O101) |
| EFa2 | A ponta "não seguida" e o pedido de continuar (até 3 vezes); a opção "seguir todas" | Decisão 36; a opção, a confirmar no desenho | 08 (A) |
| EFa3 | Um id estável da ligação | Hoje só (`occurrence`, `to`), que mudam com os bytes | 08 (MAP-O109, MAP-Q27) |
| EFa4 | A rota para gravar a validação de uma ligação | `/api/review` grava a de uma claim, não a de uma ligação | 08 (C) |
| EFa5 | A remapeação das fixtures para o id novo | Por âncora de conteúdo, com estado por entrada (remapeada, ambígua, não achada); ambíguas e não achadas voltam ao usuário | 08 (B, MAP-Q28, Q32) |
| EFa6 | Um leitor e a carga dos 40 `pares` de `amostra-usos.json` | Hoje nenhum leitor | 08 (MAP-O106, MAP-Q30) |
| EFa7 | Separar leitura e escrita de campo no Python | Depois do passo 8, com o parser do Ruff (decisões 33 e 45) | 08 (H, MAP-Q38) |
| EFa8 | Resolução de campo (as duas linguagens) | A regra não resolve campo; base do recorte por campo (decisão 31) | 08 (H, MAP-O118) |
 
### Sai
 
| # | O quê | Por quê | De onde |
|---|---|---|---|
| ES1 | `Graph::used_by` antigo (`v2.rs:186-261`) | Quando o envelope e o Medir tudo deixarem de usá-lo (decisões 23 e 40) | 08 (MAP-O100) |
| ES2 | O que o envelope lê da medição, inclusive o homônimo "resolvido pela medição" | Volta como a origem "observada em execução" do agente de experimentos (decisões 19 e 41) | 08 (E, MAP-O113) |
| ES3 | Medir tudo, pontos quentes, pergunta de desempenho | Vão para um agente (decisão 23) | 08 (F) |
| ES4 | As leituras da medição na página e na Escada | Sobra | 08 (F) |
| ES5 | O campo `measure_at_question` | Valeria sempre `none`; o passado é laboratório (decisão 21) | 08 (F) |
| ES6 | O laço da Escada; a Régua e o portão de mudanças | Vão para o agente de experimentos (decisões 19 e 23) | 08 (G) |
| ES7 | A política de subir de modelo | Sobra: escolher o modelo é do agente | 08 (G) |
| ES8 | O Portão 3 do fato | Sai com a Régua (decisões 39 e 43) | 08 (G) |
| ES9 | As baterias `tela-passo6` e `tela-simplificacao` (83 verificações) | Saem no passo 1, junto com o que testam; a spec lista o que deixa de ser verificado (decisão 44) | 08 (MAP-O115) |
| ES10 | `/api/project/export`, `/api/path-questions`, `/api/modelfiles` | Sem uso pela página (o método do `grep` não pega rota montada por concatenação) | 08 (C) |
 
### Cuidados
 
- **3 entradas de `amostra-rt.json` dependem dos fontes `src/bin/librarian_measure*.rs` do ray tracer** (MAP-O115): a saída do Medir do Librarian não apaga nada no ray tracer congelado em `e38254b`.
- **"Sugerir envelope" grava um registro** em `suggestions` a cada chamada (MAP-O119).
- **Correção para o relatório 08:** a citação `owner.rs:176-226` passa a `owner.rs:174-226` (na sessão de documentação).
 