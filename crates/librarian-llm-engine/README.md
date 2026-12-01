> Desatualizado: descreve o Librarian antes da reestruturação (RD-91). Veja o [README da raiz](../../README.pt-BR.md).

# Librarian LLM Engine

O [contrato experimental de afirmações](CLAIMS.md) acrescenta preparação de query
e verificação mecânica de categorias/citações, sem alterar o transporte legado
ou aprovar semanticamente as respostas. Use `claims prepare` e `claims check`.

Tudo o que o Librarian faz com um modelo. Este crate não depende do renderer, do Graph Engine ou de um modelo específico.

- **`models`:** a biblioteca de modelos, uma fonte só para as tarefas (`verificavel`, `performance`,
  `lexico` e o legado `analista`), os perfis (local `qwen3coder`, remoto `claude`), os idiomas, o
  padrão de cada ação e as skills que cada tarefa aceita. Lê o [`catalog.json`](../../modelfiles/catalog.json)
  e monta o Modelfile de cada tarefa × perfil × idioma. Os que existiam como arquivo saem byte a byte
  (o teste fixa os hashes). `task_for_question` diz a tarefa de uma pergunta pela política de claims dela.
- **`transport`:** roda uma query preparada num provedor. No Ollama, faz `ollama create` do Modelfile
  montado (a cópia vai gravada com o hash) e chama `/api/generate` pelo `ollama::client`. No Claude Code
  CLI, sem ferramentas, sem MCP e sem sessão, usa o `SYSTEM` como system prompt. Em ambos, a query
  precisa ainda bater com o hash do vínculo conferido; se não bater, nada é enviado.
- **`claims`:** o contrato de afirmações e a conferência mecânica de cada resposta.

O adaptador HTTP é o Ollama `/api/generate`, não uma API universal de provedores. Quem escolhe a
tarefa, o perfil e o idioma é o consumidor (o Studio): este crate não decide nada disso por conta própria.

## Usar no Librarian

Na raiz do Librarian:

```powershell
cargo build --locked -p librarian-llm-engine --bins
cargo test --locked -p librarian-llm-engine
cargo run --locked -p librarian-llm-engine --bin prepare_ollama -- query.json NOME_DO_MODELO request-novo.json
cargo run --locked -p librarian-llm-engine --bin send_ollama -- query.json http://127.0.0.1:11434/api/generate NOME_DO_MODELO 300000 1048576 TENTATIVA_01 tentativa-nova
```

Os dois últimos comandos exigem uma query existente com `question`, `evidence`
como objeto e `instructions` como lista de textos. O primeiro prepara sem rede;
o segundo exige servidor/modelo disponíveis e envia. Destinos devem ser novos.
Nenhuma configuração de modelo é criada automaticamente por esses executáveis.
O Modelfile, seleção e política de domínio continuam sendo responsabilidade do consumidor.

## API pública e fronteiras

- `ollama::request(query, model)`: valida a estrutura básica e preserva os bytes
  da query como prompt; envia `model`, `prompt`, `stream=false`, sem overrides, e
  `format` quando a query traz `response_schema`.
- `ollama::client::Config`: endpoint, modelo, timeout e limite de bytes explícitos, e se
  o schema vai como `format` (`structured_output`).
- `ollama::client::attempt_linked(query_path, destination, id, &config, link)`:
  preserva consulta, request, retorno bruto, texto e estado. Use `None` para envio
  isolado; não reconfere as fontes nem julga afirmações.
- Os helpers de arquivos/hashes são públicos para o coordenador existente.
  `cli` contém as entradas compartilhadas pelas CLIs; estas podem encerrar o processo.
  Consumidores de biblioteca devem usar a API `ollama`.

`link=Some(...)` é uma declaração confiada ao coordenador: este deve realizar a
conferência e validar origem/seleção/rubrica antes da chamada. O transporte apenas
confere o hash da query contra o vínculo e preserva os metadados; não autentica
um vínculo arbitrário. Não apresentar a API como validação automática de evidência.

`completed` continua significando conclusão estrutural do transporte. Avaliação
semântica fica separada. Falhas, limites, timeouts, ausência de retry e preservação
de diretórios parciais mantêm o comportamento anterior. A prévia da CLI preparadora
inclui um LF final; o request do transporte não inclui esse LF adicional.

## Estado atual

O [Librarian Studio](../../STUDIO.md) envia ao Ollama o `query.json` de um bundle
produzido por `prepare` e conferido por `verify-prepared` imediatamente antes do
envio, ou, no formato **claims**, a query derivada desse bundle, usando `attempt_linked`
deste crate. O transporte preserva query, request,
retorno bruto, texto e estado.

- **Linhas numeradas.** Com `prepare.numbered_lines`, cada linha do contexto leva a linha
  original do arquivo. Registro de uma execução da L1, em prosa
  ([plano](../../docs/historico/PLANO-ate-18-11.md#l1--resultado-20102026)): a resposta
  da câmera passou a citar a linha 86 de `src/camera.rs`, onde antes citava "linha 11", a
  posição dentro do trecho; ela não nomeou a função e copiou o objeto `{number, text}`
  como evidência, e a avaliação semântica não foi feita. Uma execução não mede tendência.
- **O contrato de afirmações está na trilha do studio** desde a L2: o formato **claims**
  deriva a query do bundle conferido, confere cada resposta (`check.json`) e mostra o
  resultado na conversa. Aprovada na mecânica não quer dizer correta. As
  [séries de experimentos](../../experiments/), anteriores a isso, são registro: nas 13
  respostas preservadas, `claims check` com o contexto de cada série dá o mesmo resultado
  gravado, com as séries 01, 02 e 05 rejeitadas e as séries 03 e 04 aprovadas na mecânica.
  Nenhuma foi aceita.
- **Vínculo do bundle no envio (L3):** o studio passa a `attempt_linked` o vínculo
  com o bundle conferido, e o transporte recusa a query cujo hash mudou
  (`input_rejected`) e grava o vínculo em `result.json` (`integration`). A CLI
  `send_ollama` continua passando `None`.

A fase L (limites do LLM Engine) está registrada no
[plano](../../docs/historico/PLANO-ate-18-11.md#fase-l--limites-do-llm-engine). Origem do crate,
validação da extração (27/09/2026) e experimentos anteriores estão no
[HISTORICO](../../HISTORICO.md).
