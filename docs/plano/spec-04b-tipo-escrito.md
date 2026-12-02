# Spec do passo 4b: o tipo escrito nas tracejadas (a)

**Estado:** documentação 2, validada pelo usuário em 01/12/2026.

**Lê junto:** `CLAUDE.md`, [00-estado.md](00-estado.md), [spec-04](spec-04-marca-de-teste-e-unique.md) (a classificação nova do portão). Relatório [docs/reports/passo-00/parada-2.md](../reports/passo-00/parada-2.md), seção 2, e a tabela [dados/tracejadas.md](../reports/passo-00/dados/tracejadas.md) (as 68 tracejadas por causa).

## Objetivo

Das 26 tracejadas da verdade validada em que a régua sabe o tipo e a regra não o lê (causa (a), RD-72), fazer virar linha cheia só as que têm o **tipo escrito no código**; as de **tipo só inferido** continuam tracejadas, com o motivo declarado. Sem dedução: nenhum caminho falso.

## RD que cumpre

RD-72 (as 26 (a)), RD-76 (o passo próprio, entre o 4 e o 5; só o tipo escrito; sem dedução). Também o selo `WRITTEN_TYPES_ONLY` (RD-63): o Librarian continua lendo só tipos escritos.

## Por que (as medições)

- 68 tracejadas na verdade validada; 26 de causa (a): 4 no Healthchecks, 22 no ray tracer, todas tracejadas "por nome" (`tracejadas.md`, tabela do topo).
- Limite do método (RD-72): a régua diz que o tipo existe, não onde está escrito; (a) quer dizer "o tipo está disponível", não necessariamente "escrito".
- As outras causas não são deste passo: (a') despacho, 7 (ler o tipo não acaba com a tracejada); (b) tipo de fora, 33; (c) sem tipo, 1; (–) a régua não diz, 1.
- As 26 tracejadas (a) da RD-72 não são os 26 fatos aprovados por agente da RD-24 e da RD-65: os números coincidem, e nada mais.

## O que muda

1. **A separação** (Parada 1): cada uma das 26 vai para "tipo escrito no código" (anotação, construtor, retorno escrito, parâmetro tipado…; com o `ARQUIVO:linha` de onde o tipo está escrito) ou "tipo só inferido" (com o motivo: onde a régua o deduziu e por que a regra não tem onde lê-lo).
2. **A regra lê o tipo escrito** nos padrões que a separação achar (só eles): a ligação vira linha cheia, com o `basis` `type` e a evidência de onde o tipo está escrito.
3. **As de tipo só inferido** ficam tracejadas, com o motivo declarado por um identificador do catálogo: `RECEIVER_TYPE_NOT_WRITTEN` (RD-98), **só onde o código mostra que o tipo vem de fora** (RD-138, RD-143): o receptor é, ou está ligado a, uma expressão com um operador que o projeto não implementa, ou chamadas que a regra manda para fora do projeto ou deixa sem candidata. As outras ficam com `SAME_NAME_CANDIDATES`, que também é verdade: no passo 4b, as 3 do Django (HC-59, HC-108, HC-109) e o RT-19 (o `+`, que o projeto implementa). *Corrigido no fechamento do passo 4b (RD-138): o texto validado na documentação 2 punha o motivo em todas as de tipo só inferido, e a frase do catálogo afirma "não está escrito", quando a regra só sabe "não li".*
4. **Os testes** do extrator e da regra para cada padrão novo, com um caso do Healthchecks e um do ray tracer quando houver.

## O que não muda

- As fixtures e a verdade validada (RD-57, RD-21).
- As causas (a'), (b), (c) e (–).
- Nenhum tipo deduzido (RD-76): o que não está escrito não vira linha cheia.
- O percurso, o visto e o contrato.

## Paradas da sessão de implementação

- **Parada 1 (a separação e a previsão, só leitura):** as 26, uma a uma, em "tipo escrito" ou "tipo só inferido", com o `ARQUIVO:linha` e o motivo; os padrões de leitura que a regra precisa; **a previsão em toda a população**, não só nas 26: quantas ligações de cada projeto mudam de tracejada para cheia por padrão, e uma amostra delas fora da verdade validada para conferir que nenhuma vira linha cheia falsa. Pare para o usuário validar a separação e a previsão.
- **Parada 2 (o código):** a regra, os testes, o portão (com a classificação do passo 4), as baterias, o relatório comparando o medido com o previsto.

## Critério de pronto

- As 26 separadas e validadas pelo usuário.
- Toda (a) de tipo escrito sai linha cheia, com o alvo certo; toda (a) de tipo só inferido sai tracejada, com o motivo.
- Nenhum link falso de linha cheia novo no portão; toda mudança de categoria está na previsão da Parada 1.
- `cargo test --workspace --locked` passa; as baterias passam ou a mudança delas está explicada.
- `docs/plano/00-estado.md` atualizado.

## O que o portão de precisão mede

Segundo passo que muda ligações de propósito: com a classificação nova do passo 4, as (a) de tipo escrito passam de "tracejada com o alvo certo entre as candidatas" a "linha cheia certa"; nenhuma chamada some; `link_falso` não sobe. Toda diferença fora da previsão reprova.

## Riscos

- **Um padrão de leitura vale fora das 26:** a regra muda para todas as chamadas, não só para a amostra. Por isso a previsão em toda a população e a amostra fora da verdade validada na Parada 1.
- **A fronteira entre "escrito" e "inferido"** pode ter casos de dúvida (ex.: o tipo escrito num lugar e a variável reatribuída depois): na dúvida, fica tracejada e vai para a lista do usuário.
- **O motivo novo no catálogo:** se o nome não entrou no passo 2, pede versão nova do catálogo (RD-54).

## Conferências do usuário

- A separação das 26 e a previsão (Parada 1).
- Os casos de dúvida entre "escrito" e "inferido".
