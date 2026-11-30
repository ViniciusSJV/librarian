# Librarian: visão-alvo e método da reestruturação
 
**Contexto de referência deste Project desde 26/11/2026.** Escrito a partir das palavras do usuário (26/11/2026). Substitui, para este Project, os `.md` do repositório como fonte: **a verdade é o código** (decisão do usuário). As decisões ficam em `claude/decisoes-a-registrar.md`; a classificação do que fica e do que muda, em `claude/passo-1-classificacao.md`; o uso de hoje, pela narração do vídeo do usuário ("diz ser"), em `claude/uso-atual-studio.md`.
 
## O que o Librarian deve ser
 
- **Liga como um compilador.** Cada chamada do código é ligada:
  - por **tipo**, quando dá para afirmar: **linha cheia**;
  - como **"pode ser A ou B"**, quando há candidatos e o código não decide: **linha tracejada**;
  - como **lacuna**, quando não sabe: ele diz que não sabe.
  - No Python há ligações que só se decidem rodando o código; essas viram tracejada ou lacuna, nunca linha cheia. Hoje o código liga por tipo e por nome (homônimos); os links falsos que isso gera foram achados em parte nos passos 2.4, sobretudo no 2.4e.
- **Hub de evidências.** Recebe uma pergunta em linguagem natural, acha pelo léxico o nó ou os nós de entrada no grafo e percorre os caminhos ("quem chama" e "o que é chamado"). Entrega ao agente, conforme o pedido:
  1. as fichas sem acervo (para um LLM mais simples criar o acervo);
  2. as fichas com os fatos já validados por humanos;
  3. o workflow inteiro (talvez sem o limite de hoje);
  4. só os nós relevantes à pergunta (ex.: tirar a validação de CPF: o nó que valida, onde é usado e quem chama).
  Sempre com selos, lacunas e o que ficou de fora.
- **Não interpreta, não mede, não executa, não propõe e não fala com LLM.** Isso é dos agentes: o do léxico, o do acervo, de impacto (inclusive entre sistemas), performance, segurança/LGPD, workflows, documentação.
- **Ciclo da lacuna:** o Librarian avisa o que não conseguiu ligar; o agente pede mais evidência até 3 vezes; sem resposta, fica como lacuna e vai à validação humana; o humano aponta a ligação certa e ela vai ao acervo; a próxima pergunta que passa por esse nó recupera o fato sem refazer a investigação.
- **Léxico:** começa vazio; um agente o propõe olhando o projeto pelo grafo, em claims; o portão confere; a pessoa sempre valida antes de salvar (decisões 10 a 12).
- **Um id próprio por projeto** (decisão 17), para no futuro ligar projetos (Java, IaC) e as fronteiras de um sistema distribuído; e **um id de identidade estável** por símbolo, que não muda quando o arquivo muda, para o acervo e as ligações guardadas não perderem a referência (decisão 18). Hoje nenhum dos dois existe; a forma vai ser desenhada.
- **O que não lê, declara:** um arquivo que o leitor não leu, uma macro, um nome em texto viram lacuna declarada, e a pergunta segue (decisão 18).
## Como era (validado pelo usuário, com vídeos)
 
No Studio: gerava o grafo; clicava num nó (ex.: o planejador de rota); com "quem chama" e "o que é chamado por ele", montava o fluxo à mão. O Librarian sugeria envelopes por nomes e homônimos. Perguntas simples ao Qwen (Ollama) ficha a ficha ("onde fala com o banco?", "onde faz conta pesada?"); a resposta, conferida, ia ao acervo como memória. Nas tarefas complexas (ex.: performance), o envelope com todas as fichas e os fatos do acervo ia ao Claude. Detalhe passo a passo, com os tempos do vídeo: `claude/uso-atual-studio.md`.
 
## Método (desde 26/11/2026)
 
- **Fonte:** só o código (`.rs`, `.py`, `.js`, `Cargo.toml`, CI, JSON de configuração e de fixtures). Os `.md` do repositório ficam de lado. Exceções: os relatórios do mapeamento (`docs/reports/mapeamento/`), os dados com verdade validada pelo usuário (fixtures do portão, gabarito do 2.4e) e, por exceção pontual autorizada, o `docs/reports/fase-2/2.4e-parada-2.md` só para as MAP-Q12 a Q15, como "diz ser".
- **O estado de hoje é o perfil v9** (decisão 16): o que o código gera e o portão mede. Os runs gravados na `.studio` (18/11) são do v8.
- **Pelo fluxo, em partes pequenas.** Feito: como o grafo nasce e como a chamada vira ligação (partes 1 a 4), o léxico e a busca (parte 5), o extrator (parte 6). Depois: o envio e a conferência; depois a volta às ligações (percurso a partir de um nó, envelope, onde o Medir é lido) e o 2.4f.
- **Uma parte por sessão do Claude Code**, só leitura, com `ARQUIVO:linha`, separando verificado de leitura do agente. O usuário valida cada parte. Sem a skill "elementary school teacher".
- **Depois do mapeamento de um trecho,** cada peça é classificada: fica; muda (onde); falta (projetar); sai. Só então se muda o código, passo a passo, com o portão.
## Ciclo de cada parte (usuário, 26/11/2026)
 
1. A sessão do Claude Code mapeia e grava o relatório em `docs/reports/mapeamento/`, uma pasta só com esses relatórios.
2. Ao fim de cada parada, a sessão marca no topo o estado (validado com data, ou pendente), commita **só** `docs/reports/mapeamento/` (português, sem acentos, sem coautoria) e dá push. **Sem rodar testes** por causa do commit: são só documentos, e a pasta está fora de `crates/`, então não muda o hash das fontes do portão.
3. O usuário clica em "Sync now" no Project, que sincroniza só essa pasta. O Claude lê os relatórios direto, avalia, e o usuário valida.
4. Duas sessões não commitam na mesma pasta ao mesmo tempo (evita conflito de push).
## Onde estamos (26/11/2026, noite)
 
| Relatório | O quê | Estado |
|---|---|---|
| `01-mapa-geral.md` | Árvore, crates, dependências, CI (só `cargo test`), o que fora de `crates/` é lido por código vivo, hash das fontes do portão | Validado; MAP-Q1 respondida |
| `02-core-graph-engine.md` | O `librarian-graph-engine` **não tem grafo**: valida o dossiê, monta o `query.json` e grava o bundle, no fim do caminho da pergunta | Validado (`66efcbf`) |
| `03-ligacoes.md` | Como a chamada vira ligação; ligações recalculadas a cada pedido; os falsos de linha cheia são todos `unique`. Conferido por execução (2-bis) | Validado (`66efcbf`); MAP-Q9 e Q11 respondidas (decisão 8) |
| `04-gabarito-2.4e.md` | O gabarito: 4 réguas, famílias FM-1 a FM-5; não repetível só pelo repositório; comparação refeita a partir das saídas guardadas, igual byte a byte | Validado (`66efcbf`) |
| `05-lexico.md` | O léxico e a busca (corte de 60%, `top`, `hits`, `radius`, `depth`) | Validado (`66efcbf`); decisões 10 a 14 |
| `06-extrator.md` | Entradas, extrator Rust e Python, marca de teste, tipo do receptor, edition, ids, fronteira, rotas do Django, o que não é visto, `construtor`, corte de 60% | **Validado pelo usuário em 26/11/2026** (Paradas 1 e 2, `52292f4` e `3c610e8`; decisões 16 e 18); a marcar no topo do relatório |
 
**Passo 1:** partes A, B1, B2 e C validadas (`claude/passo-1-classificacao.md`). **Em aberto que importa:** a MAP-Q10 ("acervo" = a coleção de fatos aprovados, pela leitura do Claude). As demais estão em `claude/decisoes-a-registrar.md`, seção "Em aberto".
 
## `.studio` e gabarito
 
O usuário tinha apagado a `.studio` e a restaurou em 26/11/2026; a integridade foi conferida (hashes iguais ao `studio_original`; conferidos de novo nas Paradas 1 e 2 da parte 6: `61cd25c1…`, 932 arquivos, e `612cdbf6…`, 42). O gabarito do 2.4e (ambiente `venv-hc`, saídas, cópia instrumentada do ray tracer) mora fora do repositório, em `C:\Users\beatl\librarian-gabaritos`. As duas pastas precisam de backup: não estão no Git. O projeto da transportadora do vídeo também não está no Git (deve estar no Docker Desktop do usuário).
 