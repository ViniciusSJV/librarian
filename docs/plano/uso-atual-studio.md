# Como o Studio é usado hoje (pelo vídeo do usuário)
 
**O que é:** a narração do vídeo do usuário (26/11/2026) sobre o uso do Librarian numa API Python de uma transportadora (template FastAPI, Postgres no Docker; rota do dia de um caminhão, 200 entregas). Status: **"diz ser"**. Não é fonte; a verdade continua sendo o código. Serve para comparar com o código quando o envelope for mapeado (decisão 15) e para separar o que o Studio fazia sozinho do que o usuário fazia à mão, que é o que os agentes vão automatizar.
 
**Projeto do vídeo (usuário, 26/11/2026):** não está no repositório nem guardado à parte; "deve estar no Docker Desktop". Não é o Healthchecks nem o ray tracer. Não usar como dado enquanto não for recuperado e congelado (commit ou cópia com hash). Se for recuperado, é candidato a projeto de teste do recorte por relevância, porque tem os três casos com verdade conhecida (o cache, as 406 consultas, o async) e a lacuna da `zone_of`.
 
## O fluxo do vídeo, passo a passo
 
| Tempo | O que o vídeo mostra | Quem fez | Onde se liga (leitura do Claude, a conferir no código) |
|---|---|---|---|
| 01:44–01:57 | Catálogo: uma ficha por função e classe, com arquivo e linha; 61 arquivos, 348 fichas, sem erro de leitura | Studio (mecânico) | Extrator (parte 6) |
| 02:07–02:30 | O Qwen propõe o dicionário; a máquina confere se as palavras existem no código (passaram 69 grupos); o usuário tira o que não faz sentido (ligou "tempo" a `date`) e acrescenta o que faltou | Qwen propõe, máquina confere, pessoa valida | Léxico (B1; decisões 10 a 12). É o caso exato do motivo da decisão 12: o portão confere a forma, não o sentido |
| 02:40–03:43 | Medição antes de perguntar ("aferidor"): comandos só depois de aprovados, numa cópia; carga de 30 s, 3 vezes; pistas: 406 consultas por rota, a lista em 12,5 s, a memória de 111 para 546 MB, 2,4 rotas/s | Studio (Medir, Escada) | Sai do Librarian (decisão 1). **Ver o risco 1** |
| 03:52–04:39 | Mapa do pedido de rota: para nos dois `plan_route` (o da API e o do planejador), "o mapa não adivinha: eu digo qual seguir"; segue `list_for_day`, `address_of`, `zone_of`, solver, `haversine`, `save`; "o mapa segue os nomes que estão escritos no código" | Studio mostra, pessoa escolhe | Homônimo = tracejada, e a pessoa decide (decisões 8 e 9). "Segue os nomes" é a ligação por nome que o 2.4 e o 2.4e corrigem |
| 04:39–05:48 | A mesma pergunta para cada ficha ("onde conversa com o banco ou faz conta pesada?"); o Qwen recebe só a página, com linhas numeradas; a conferência mecânica recusa o que não bate (passaram 12 de 15; uma recusada apontou a função inteira); o usuário lê, recusa uma (a `haversine` "pesada") e aprova 6 como fato, com nota | Qwen, portão de claims, pessoa | Agente do acervo (decisão 15) e portão de claims (decisão 11) |
| 06:02–07:38 | Três perguntas, cada uma com só a página certa. Na primeira, nem o Qwen nem o Haiku apontaram a linha certa: "fica sem ficha, eu sigo com o que vi no código" (o `lru_cache(maxsize=None)`). Nas outras duas, o Qwen aponta a linha e o usuário aprova | Qwen, Haiku, pessoa | Ciclo da lacuna: depois das tentativas, a pessoa decide. **Ver o achado 2** |
| 07:38–07:46 | As suspeitas juntam as pistas da medição e os fatos aprovados; "são minhas, não da IA" | Pessoa | Trabalho dos agentes (impacto, performance) |
| 08:16–08:37 | "Sugerir envelope" a partir da `haversine`: traz quem chama (`two_opt`, `nearest_neighbor`, `tour_length_km`), cada página com o motivo; o usuário tira o planejador e fica com o roteirizador; as fichas aprovadas vão junto | Studio sugere (mecânico), pessoa decide | Recorte por relevância (decisão 15; `envelope.rs`, `owner.rs`, `inventory.rs`, ainda não mapeados) |
| 08:44–08:57 | O "revisor" grava os critérios antes da resposta (nada guardado entre pedidos, a rota final igual, os testes passando) | Pessoa | Agente (critérios de domínio, LGPD, governança) |
| 09:04–10:29 | O Haiku propõe, declara o que não sabe ("ninguém mediu esse ganho"); teste e medição na cópia; o usuário aceita | Haiku, Medir, pessoa | Agentes; a medição sai do Librarian |
| 10:58–11:21 | "Sugerir envelope" a partir da `list_for_day`: traz a `Delivery` (o que ela devolve), o topo do arquivo (os imports) e o planejador (quem chama); "é um processo mecânico, que segue os nomes escritos no código" | Studio, pessoa | Recorte; papéis "retorno", "topo do arquivo", "quem chama" |
| 11:35–12:28 | O Haiku declara a lacuna ("a área do CEP vem de `zone_of`, que não aparece nas evidências"); a mudança cobre só metade (406 → 207 consultas) | Haiku, Medir | A lacuna que o envelope não vinculou (o caso da decisão 4) |
| 12:30–13:55 | Volta ao bibliotecário: o usuário põe à mão o `Address` e a `zone_of` no envelope e pede a sugestão de novo; 406 → 8 consultas | Pessoa completa, Studio sugere | **Exatamente o que o ciclo da lacuna automatiza**: o agente pede mais evidência; o Librarian entrega |
| 14:20–15:58 | O sintoma está na lista, a causa na rota async; o usuário põe a rota da API no envelope, não a lista; o Haiku propõe tirar o `async` | Pessoa, Haiku | Ligação entre sintoma e causa: não é pelo grafo de chamadas (concorrência no event loop). Trabalho do agente |
| 16:32 | O acervo terminou com 8 fatos sobre a API | Pessoa | Acervo = os fatos aprovados (a favor da leitura do Claude na MAP-Q10) |
 
## O que o vídeo mostra que o código precisa confirmar (para o mapeamento do envelope)
 
- Os papéis que o "sugerir envelope" dá a cada página (quem chama, o que devolve, topo do arquivo) e o texto do motivo.
- Se a sugestão segue só os nomes (o vídeo diz que sim) ou já usa as ligações resolvidas por tipo.
- Como a sugestão trata o homônimo: o mapa para nos dois `plan_route`; o envelope também?
- O papel "custo: rodou na medição" (`envelope.rs:522`) e o homônimo "settled" pela medição (`envelope.rs:254`): no vídeo, a medição veio antes das perguntas.
- Onde a nota do usuário ao aprovar um fato fica gravada, e se o fato aponta para a ficha e para a linha.
- Se hoje existe algum caminho para a pessoa gravar no acervo um fato que nenhum modelo apontou (achado 2).
## Riscos e achados
 
1. **Sem o Medir, de onde vêm as pistas?** (leitura do Claude, a validar) No vídeo, as três suspeitas nasceram da medição (406 consultas, 12,5 s, 546 MB), não do grafo. Pela decisão 1, medir passa a ser de um agente. Então a entrega do Librarian ao agente de performance precisa servir a um agente que já mediu e chega com uma pista (ex.: "406 consultas por rota"). O recorte parte de um nó que o agente aponta, não de uma medição que o Librarian guarda.
2. **O fato decidido pela pessoa não entrou no acervo (confirmado pelo usuário, 26/11/2026).** O `lru_cache(maxsize=None)` da `haversine` foi visto pela pessoa depois de o Qwen e o Haiku errarem a linha, e não está entre os 8 fatos. No fluxo de hoje, o acervo só recebe o que um modelo apontou e a pessoa aprovou; o que a pessoa decide depois das tentativas se perde. Na estrutura nova (ciclo da lacuna, visão), é exatamente esse fato que vai ao acervo e é reaproveitado nas próximas perguntas. Classificação proposta pelo Claude: **falta** (o caminho "a pessoa grava o fato, com arquivo:linha e nota, sem claim de modelo"), a conferir no código quando o acervo for mapeado.
3. **Sintoma e causa (14:20–14:45)** (leitura do Claude). A ligação "a lista fica lenta porque a rota async trava o laço" não aparece no grafo de chamadas. O Librarian não deve tentar fazê-la; no máximo, um atributo do nó ("declarado `async def`; chama função síncrona") como fato mecânico, sem conclusão.
4. **A sugestão mecânica que "segue os nomes"** (leitura do Claude) traz o mesmo risco dos links falsos do 2.4e. Com as ligações corrigidas (decisões 8 e 9), a sugestão do envelope deve usar as ligações resolvidas e mostrar as tracejadas e as lacunas, como o mapa já faz com os dois `plan_route`.
## Prints
 
Por ora, não. Pedir ao usuário quando o envelope for mapeado: 03:59–04:31 (o mapa e a parada nos dois `plan_route`), 05:02–05:48 (a conferência e a tela de aprovação com a nota), 08:25–08:37 e 11:07 (a sugestão com o motivo de cada página) e 12:45–13:01 (o envelope completado à mão).
 