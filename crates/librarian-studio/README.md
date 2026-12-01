> Desatualizado: descreve o Librarian antes da reestruturação (RD-91). Veja o [README da raiz](../../README.pt-BR.md).

# librarian-studio

Servidor local do [Librarian Studio](../../STUDIO.md). Como iniciar e usar a página está
no `STUDIO.md`; aqui ficam só os detalhes técnicos.

```powershell
cargo run --release --locked -p librarian-studio [-- --port 8765]
cargo test --locked -p librarian-studio
```

Variáveis: `LIBRARIAN_ROOT` (raiz do Librarian; padrão, a do workspace) e
`LIBRARIAN_CLAUDE` (caminho do `claude.exe`).

## Módulos

| Arquivo | Papel |
| --- | --- |
| `src/main.rs` | Escuta em `127.0.0.1`, recusa `Host` e `Origin` de fora, roteia e envia com o vínculo da conferência |
| `src/http.rs` | HTTP/1.1 mínimo sobre `std`: uma requisição por conexão, corpo por `Content-Length` (até 16 MiB) |
| `src/store.rs` | Projetos, execuções e perguntas em `.studio/`; importa `librarian.json`; grava critérios antes da query; lê o que o pacote de evidências precisa e o grava; lê os artefatos da pergunta antes de cada envio, na ordem das conferências, e monta o vínculo; é o `Keeper` do Evidence Builder (sugestões, execuções, grafo, LACUNA dos envios); Modelfiles; navegação de pastas. Montar, conferir (H1 a H4), aceitar a seleção e sugerir o envelope são do [`librarian-evidence`](../librarian-evidence/README.md) |
| `web/index.html` | A página: o mapa como cidade (Three.js 0.180.0 fixado no jsDelivr), o fluxograma, projeto e conversa |
| `src/lexicon.rs` | Pedido de léxico, leitura da resposta e conferência mecânica de cada grupo |
| `src/facts.rs` | L4: portões, revisão por item (`reviews.jsonl`), acervo de fatos (`facts.jsonl`) e reconferência por texto contra uma edition |
| `src/llm.rs` | Os envios do Studio: a tarefa vem do que é enviado (a política de claims da pergunta, ou o léxico), o perfil é a escolha da pessoa e o idioma é o do projeto; o Modelfile, o transporte (Ollama e Claude Code CLI) e a biblioteca de modelos são do `librarian-llm-engine`. Grava o `send.json` com o vínculo, o perfil, a tarefa e o idioma |

O studio usa os crates do workspace (`librarian-ingest`, `librarian-evidence`, `librarian-llm-engine`) e não
adiciona dependências: o `reqwest` é o mesmo do LLM Engine. O contrato do pacote de
evidências (tipos, `lines-v1`, conferências puras) fica em `librarian-ingest`, em
`src/evidence.rs`, sem nenhuma regra de linguagem. Quem monta e confere o pacote é o
[`librarian-evidence`](../librarian-evidence/README.md), que não conhece o Studio: o Studio lê os
arquivos e entrega os dados. A identidade do builder (`build.rs`) foi junto com ele.

## Evidências

O **Evidence Builder** escolhe, por regras e sem modelo, o que vai ao LLM: sugere fontes a
partir das medições e do grafo, e a pessoa junta, tira ou aceita. Desde a Etapa 4:

- **Seleção.** A página manda o registro da seleção (formato 2) e os hashes das sugestões que
  usou. O servidor confere tudo contra os registros de sugestão e a edition antes de criar a
  pergunta, e recusa `notes`.
- **Pacote.** Cada pergunta nova ganha um pacote de evidências (`evidence.json`): de onde veio
  cada parte da query, quem declarou cada coisa (`client`, `server`, `server_lacuna`,
  `server_retry`) e os hashes que a ligam à edition.
- **Conferências.** H1 (integridade dos arquivos), H2 (cada trecho sai de novo da edition) e
  H3 (o código atual refaz a mesma query e o mesmo pacote) rodam antes de cada envio; se uma
  falha, nada é enviado. H4 refaz a sugestão e só informa.
- **Consulta.** `GET /api/evidence` mostra, sem gravar nada, o que foi gravado e o que foi
  conferido agora; a conversa mostra o mesmo na seção "Pacote de evidências e conferências".
- **Formatos.** Pacotes de formato 1 (gravados até 11/11/2026, antes da P1) continuam valendo
  como foram gravados, com o aviso de que o `measure_diverges` deles nunca foi calculado. O formato 2
  grava a comparação das medições (`measure_divergence`), que não bloqueia o envio.
- **Limites.** As conferências provam que os arquivos são consistentes, não que uma resposta
  é verdadeira, que as evidências bastam ou que uma pessoa agiu.

Detalhes no [STUDIO.md](../../STUDIO.md#pacote-de-evidências-etapa-4).

## Simplificação de 17/11/2026

O fluxo principal ficou **Projeto → Investigar → Seleção → Pacote → Consumir**:

- **Seleção.** A vista que se chamava "Evidence Builder" na tela. O nome Evidence Builder fica
  para o crate que monta e confere o pacote.
- **Pacote.** A antiga "Revisão", que absorveu a seção de pacote que cada pergunta tinha na
  conversa: pergunta, seleção, pacote e proveniência, H1 a H4, tarefa, idioma, o que só você vê.
- **Envio.** Todo envio sai da vista Pacote. O compositor só prepara. A busca livre, a cadeia e o
  cartão de desempenho preparam e abrem o Pacote. No fluxograma, **Juntar os pontos marcados** põe
  os pontos na Seleção. A escada é **Enviar pela escada**, no Pacote, sobre o mesmo pacote.
- **Quem responde.** É um perfil da biblioteca de modelos (local: Qwen3-Coder; remoto: Claude). Não
  há mais Modelfile, escada nem skills no compositor, e os padrões de cada ação vêm da biblioteca.
- **Configurações.** Ganharam o **Idioma** do projeto, o único lugar que decide o idioma. A prosa
  ficou como legado.
- **Modelos.** A ferramenta, que antes era Modelfiles, mostra a biblioteca só para leitura.

A especificação funcional e o estado da implementação abaixo descrevem as etapas F0 a F10, de antes
dessa simplificação. Onde divergem, vale o `STUDIO.md`.

## Especificação funcional do frontend

A reformulação funcional do Studio está em andamento, em etapas. A organização tem três
colunas: à esquerda a navegação (áreas Projeto, Explorar, Régua e Acervo, e as ferramentas
Léxico, Configurações, Modelfiles e Abrir arquivos); no centro a cidade como base, com o
fluxograma, o Evidence Builder, a revisão e a comparação como vistas sobrepostas; à direita a
linha do tempo da pergunta e o compositor.

Até o F4 foram implementados a nova estrutura de navegação, a exploração e a inspeção, e as
vistas do espaço central (a cidade e o fluxograma, com a barra de vistas). O F5 pôs o Evidence
Builder no centro, como vista: a lista de fontes saiu do compositor, e a seleção aparece nas
quatro listas do formato 2. O F6 guarda o rascunho do Builder no navegador, por projeto e run, e o
restaura ao recarregar e ao voltar à run (restaurar a run ativa ao recarregar fica para o F9). O
F7 separa o compositor da gravação do perfil: o modo passa a ser a política gravada em cada projeto,
alterada só por uma operação própria; Salvar é a única outra gravação, sempre explícita e com a
lista do que muda; os critérios do compositor são os do rascunho. O F8 reformulou a conversa: a
linha do tempo da run, os estados de cada pergunta lidos do registro, a política e os critérios
que a pergunta usou ao lado dos atuais, cada envio em três camadas (o que chegou, o que o Librarian
conferiu, o que você decide), as execuções e os fatos de cada pergunta, Copiar diff, e respostas de
outra run ou projeto que nunca aparecem como da run aberta. O F9 trouxe a área Projeto com o resumo
de estado do projeto, a run escolhida guardada por projeto (recarregar volta a ela, com a pergunta
ativa e o rascunho), a confirmação antes de sair de um projeto com alterações não salvas e o aviso do
navegador ao recarregar com elas; a Régua com a versão de cada comando, a linha de base em vigor e os
links para a pergunta e para Onde pesa; e o Acervo com filtro por estado, ida à pergunta de origem
(também em outra run) e a declaração de um fato juntada ao rascunho. O F9 foi auditado, fechado e
aprovado: cada item do resumo carrega à parte e uma falha na leitura do grafo é dita no lugar dele;
a aprovação de outra versão de um comando e o Python com medição continuam parciais, por dependerem
do servidor. O F10 trouxe a revisão antes do envio, em três operações separadas: Preparar (pelo
Builder ou por um achado) cria a pergunta sem enviá-la e abre a Revisão, uma vista do centro com o
que o envio vai entregar, o que o servidor confere agora e o que esta revisão não confere; só o botão
Enviar envia. Separar e Conferir fatos criam perguntas independentes, revisadas em lote, e "Enviar
as marcadas" envia cada uma sozinha, uma por vez. "Aprovar todos…" mostra antes os FACTs que serão
aprovados e os que não serão, com o motivo, e depois o resultado de cada um. A revisão continua
parcial (depende do servidor: identidade com o envio, SYSTEM e skills, recusa por fato revogado).
A comparação e as ferramentas continuam previstas para etapas posteriores (F11 e F12). O frontend
novo não está concluído, e o `STUDIO.md` ainda descreve a página anterior à reformulação.

A [especificação funcional do Studio](../../docs/ESPECIFICACAO-FUNCIONAL-STUDIO.md) é a
referência dessa implementação, feita em passos com autorização própria. Ela separa o que já
existia, o que foi aprovado e o que depende de mudanças no servidor.

O [estado da implementação](../../docs/ESTADO-IMPLEMENTACAO-STUDIO.md) registra o que dessa
especificação já foi implementado e verificado, etapa por etapa: os testes, as decisões aprovadas
e as pendências. Ele não autoriza nenhuma etapa; cada uma continua com autorização própria.

## API

A tabela lista as rotas principais; a lista completa está em `src/main.rs`.

| Rota | Função |
| --- | --- |
| `GET /` | `web/index.html`, lido do disco a cada requisição (editar a página não exige recompilar) |
| `GET /api/status` | Ollama (executável, se responde, modelos), Claude CLI, os perfis oferecidos (`llm.providers`), a biblioteca de modelos (`models`) e as skills |
| `GET /api/browse?path=` | Subpastas (marca as que têm `Cargo.toml`); sem `path`, unidades e pasta do usuário |
| `POST /api/project {root}` | Abre ou cria o projeto da pasta |
| `GET /api/project?key=` · `PUT /api/project {key, settings}` | Lê ou salva as configurações (a pasta não muda) |
| `POST /api/generate {key}` | Nova execução: edition, grafo v2 e conferência |
| `GET /api/graph?key=&run=` · `GET /api/turns?key=&run=` | Grafo e perguntas de uma execução |
| `POST /api/ask {key, run, question}` | Critérios, busca, `prepare` e `verify` |
| `POST /api/envelope/suggest {key, run, nodes}` | Sugestão do envelope, gravada em `suggestions/<sha256>.json`; a resposta traz o hash |
| `POST /api/gathered-question {key, run, question, nodes, with_facts?, origin?}` | Pergunta com as fontes juntadas; recusa `notes` em qualquer parte do corpo e confere a seleção (formato 2) antes de criar |
| `GET /api/evidence?key=&run=&turn=` | Pacote e registro da seleção como gravados, H1 a H3 conferidos agora, H4 refeito agora; só leitura |
| `POST /api/send {key, run, turn, profile, claude_model?, skills?}` | `verify-prepared`, H1 a H3 do pacote e envio pelo perfil, com a tarefa da pergunta e o idioma do projeto; `501` para um perfil que a biblioteca não tem; um pedido que ainda nomeia um `modelfile`, ou uma skill que a tarefa não aceita, é recusado antes de enviar |
| `POST /api/paste {key, run, turn, text}` | Resposta trazida de fora, com a mesma conferência do envio |
| `POST /api/ladder {key, run, turn, gate, models?, retries?: 0, lacuna_rounds?: 0}` | Escada sobre uma pergunta já preparada e revisada no Pacote: um único envio desse pacote a um único modelo (sem `models`, o padrão da biblioteca), e o portão com os comandos aprovados. Antes de qualquer execução ou envio, recusa `notes` em qualquer parte do corpo, a falta de `turn`, `question`/`nodes`/`with_facts`/`origin`, `retries` ou `lacuna_rounds` diferentes de 0, `models` com outro número de itens que não 1, portão vazio e pacote que não passa em H1 a H3. Uma LACUNA ou uma recusa só é registrada; nada é perguntado de novo (18/11) |
| `POST /api/continue {key, run, turn, question}` | Cadeia: nova pergunta com as declarações das respostas que passam de novo na mecânica e os fatos vigentes sobre elas |
| `POST /api/review {key, run, turn, send, claim, decision, note}` | Aprova (`approved`, com nota, passando pelos portões) ou recusa (`rejected`, revoga a promoção anterior) um item |
| `GET /api/facts?key=&run=` | Acervo de fatos reconferido contra a edition da execução (vigente, desatualizado, revogado) |
| `DELETE /api/turn {key, run, turn}` | Apaga a pergunta e tudo o que foi enviado para ela |
| `POST /api/lexicon/suggest {key, run, profile, claude_model?}` | Vocabulário da edition, pedido no idioma do projeto ao perfil (ou só o pedido, em `manual`) e conferência dos grupos |
| `POST /api/lexicon/check {key, run, id, text}` | Confere uma resposta colada para um pedido anterior |
| `POST /api/project/export {key, dry_run}` | Lista (`dry_run` true, padrão) ou grava `librarian.json` e os arquivos dele no projeto |
| `GET /api/modelfiles` | A biblioteca de modelos, só leitura: perfis, tarefas e skills, padrão de cada ação e cada Modelfile montado (tarefa × perfil × idioma). Não há mais gravação de Modelfile |
| `POST /api/path-questions` | Uma pergunta por ponto de um caminho, só preparada. A página não a usa mais (os pontos vão à Seleção); nada é enviado. **Mantida por decisão de 18/11/2026:** é uma capacidade de preparar perguntas, com testes próprios do pacote da rota `path` |

Erros voltam como `{"error": "..."}` com status 400, 403, 404 ou 501.
