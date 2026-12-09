# Documentação 5d, Parada 2: a escrita

**Data:** 09/12/2026. **Base:** `main` em `d1f0905`, com as decisões D1 a D6 da [Parada 1](parada-1.md), validadas pelo usuário no chat (09/12/2026), e o texto das RD-187 a RD-193 colado pelo usuário.

**Como ler:** [verificado] é o que conferi rodando ou lendo; [leitura] é interpretação minha.

## 0. Resumo

- **A spec do passo 5d:** [spec-05d-endurecer-a-certeza.md](../../plano/spec-05d-endurecer-a-certeza.md), no formato das outras specs: o objetivo, as RD, as dependências, as medições, o que muda, o que não muda, os limites que ficam, o custo, as paradas, o critério de pronto, o que o portão mede, os riscos e as conferências do usuário.
- **O PLANO:** o 5d detalhado; o passo novo **5e**, o servidor do Polar (RD-187), com as condições das RD-188, RD-189 e RD-190; o 6 passa a depender de 5d e 5e.
- **O 00-estado.md:** o 5c fechado com o CI verde; a documentação 5d; o próximo trabalho.
- **As RD-187 a RD-193** no `decisoes.md`, transcritas do texto do usuário.
- **Nada de código, fixtures, linha de base ou `.studio` original mudou.**

## 1. O que foi escrito, arquivo por arquivo

### 1.1 `docs/plano/spec-05d-endurecer-a-certeza.md` (novo)

- **O que muda:**
  1. a opção C ampla (RD-188);
  2. o receptor com chamada ou índice fora do primeiro nome (RD-189);
  3. o retorno só de uma linha cheia, nas duas linguagens (RD-190);
  4. o tipo escrito pelo escopo, com a diferença do Python (o nome descartado sempre que o escopo não liga à classe; RD-191);
  5. os testes de cada um, inclusive o do pacote do projeto fora das pastas analisadas (RD-188) e os dos tipos de fora de mesmo nome nas duas linguagens (RD-191).
- **Os limites que ficam:** "de fora" é "não achado nas pastas analisadas" (RD-188); `globals()`, `exec` e macro; o receptor com atributo (RD-189); o P1 (RD-192), a reavaliar num segundo projeto Rust.
- **O custo:**
  - RD-189: 14 linhas cheias certas viram tracejada `unique` com a candidata errada (o `sign` do projeto) mais "fora do projeto"; com a C, 49 ficam lacuna.
  - RD-190: HC-107 e HC-110 de `correta` a `ambigua`.
- **As paradas (RD-193):**
  - Parada 1: a previsão, a explicação do 202 contra 201 e a conferência fora da verdade, por sorteio com semente fixa registrada no relatório.
  - Parada 2: o código.
- **O que o portão mede:** a previsão da Parada 1 desta documentação (as 10 mudanças do Healthchecks, nenhuma no ray tracer), que a implementação refaz sobre o código de verdade.

### 1.2 `docs/plano/PLANO.md`

- **As fontes:** RD-1 a RD-193 (dizia RD-161, desatualizado desde o 5a).
- **"Cada passo tem uma spec":** acrescentada "a do 5d, na documentação 5d".
- **A linha do 5d:** o link para a spec e o resumo das cinco respostas; RD-188 a RD-193.
- **A linha nova do 5e (RD-187)**, entre o 5d e o 6, com as condições:
  - o recorte: módulo do próprio projeto não analisado sai lacuna, nunca "de fora" (RD-188);
  - medir o custo de alcance das chamadas encadeadas a partir de função de fora (RD-189);
  - medir as linhas cheias que deixam de sair pelo retorno de uma tracejada, com a opção C da D3 a reabrir só se o Polar mostrar muitos casos (RD-190).

  A spec do 5e fica para outra sessão.
- **O 6:** depende de "3, 4, 4b, 5d e 5e".
- **O bloco das perguntas do 5d:** uma nota "Respondidas na documentação 5d", com a resposta de cada uma; o texto das perguntas fica como estava.
- **"Depois do passo 8":** duas ideias sem RD, como o usuário pediu: ler o retorno das funções de fora (stubs, typeshed), da D2; a linha cheia com a dependência registrada, da D3.

### 1.3 `docs/plano/00-estado.md`

- **O cabeçalho:** 09/12/2026. **As decisões:** 193.
- **O passo 5c:** fechado, com o CI verde (`d1f0905`, run `47257509390`). Os jobs `test (ubuntu-latest)` e `test (windows-latest)` estão `completed`/`success`, conferidos nesta sessão pela API pública [verificado].
- **A documentação 5d:** os dois relatórios, a spec, as RD-188 a RD-193 e o passo 5e.
- **O próximo trabalho:** (1) o passo 5d, com autorização; (2) a sessão de documentação da spec do 5e. O Polar não foi clonado nem instalado.
- **A ordem dos passos:** … 5c → 5d → 5e (o Polar) → 6 → 7 → 8.

### 1.4 `docs/plano/decisoes.md`

- **As RD-187 a RD-193**, depois da RD-186, no formato das anteriores: a frase de abertura em negrito com a autoria, os itens, as recusadas e a linha "Onde entra no repositório".
- **O texto é o do usuário.** Mudou só a forma:
  - o "Onde entra:" virou "Onde entra no repositório:";
  - os nomes de código e de arquivo ganharam crase;
  - os rótulos dos itens ("Recusadas", "Motivo do lugar"…) foram para negrito;
  - na RD-188, a lista das três classes foi quebrada em subitens.
- **Na RD-187**, acrescentado, como o usuário pediu: "Fechado na documentação 5d (usuário, 09/12/2026): o nome do passo, 5e".
- **O título e o estado:** "RD-1 a RD-193", e a linha do estado ganha "RD-187, o terceiro projeto de teste (o Polar), do chat de 04/12/2026, e RD-188 a RD-193 na documentação 5d, decisões D1 a D6 da Parada 1, 09/12/2026".

### 1.5 `docs/reports/documentacao-5d/`

- **[parada-1.md](parada-1.md):** as medições, o protótipo e o portão (Parada 1). A seção 10 ganhou as decisões D1 a D6 do usuário, com as condições e as notas para a spec e o PLANO.
- **parada-2.md:** este relatório.

## 2. As conferências [verificado]

- **A numeração das RD:** a spec, o PLANO e o 00-estado citam RD-188 a RD-193 na ordem das D1 a D6, a mesma do texto do usuário.
- **Nenhuma mudança fora de `docs/plano/` e `docs/reports/documentacao-5d/`:** `git diff --stat -- crates tools` vazio; as fixtures e a linha de base iguais.
- **A `.studio` original, conferida de novo ao fim:** Healthchecks `cbf718d99cc6…`, ray tracer `44c30cc5b50d…`, `facts.jsonl` `57a5546d…`, iguais aos do início da sessão.
- **Nenhum `.md` novo fora de `docs/plano/` e `docs/reports/`** (regra do `CLAUDE.md` até o passo 8).
- **O fim de linha:** os três arquivos mudados foram gravados com LF na cópia de trabalho, como o Git já avisava para eles; o `core.autocrlf` os normaliza no commit [verificado: o aviso do `git diff`].

## 3. O que mudou em cada crate (RD-91)

Nenhuma crate mudou. O protótipo e o medidor da Parada 1 viveram só numa cópia no scratchpad (`C:\Users\beatl\AppData\Local\Temp\claude\s\505502695141\scratchpad\5d\`), que não vai ao repositório. A cópia da `.studio` com os runs da medição fica em `%TEMP%\librarian-precisao-WDeaTK`.

## 4. O `git status`, por pasta

| Pasta | Arquivo | Estado |
|---|---|---|
| `docs/plano/` | `00-estado.md` | mudado |
| `docs/plano/` | `PLANO.md` | mudado |
| `docs/plano/` | `decisoes.md` | mudado (+ RD-187 a RD-193) |
| `docs/plano/` | `spec-05d-endurecer-a-certeza.md` | novo |
| `docs/reports/documentacao-5d/` | `parada-1.md`, `parada-2.md` | novos |
| raiz | `CLAUDE.md`, `README.md`, `README.pt-BR.md` | mudados (seção 6) |

## 5. Para o commit

Proposta de mensagem, em português, sem acentos e sem coautoria:

```
documentacao 5d: a spec do passo 5d e o passo 5e no PLANO (RD-187 a RD-193)
```

Nada de push sem o pedido do usuário. Depois do commit, o próximo trabalho é o passo 5d, com autorização.

## 6. As conferências pedidas antes do commit [verificado]

1. **Os intervalos "RD-1 a RD-…"** em `CLAUDE.md`, `docs/plano/` e nos READMEs:
   - estava atrasado `CLAUDE.md:3`, "RD-1 a RD-144", que passou a "RD-1 a RD-193";
   - o `PLANO.md:5` (RD-161) já tinha sido corrigido nesta parada;
   - `00-estado.md:8` e `decisoes.md:1` já iam até a RD-193;
   - os READMEs não citam intervalo de RD.
2. **A tabela dos passos dos READMEs** mostra a ordem do plano, com os passos planejados até o 8. Por isso, nos dois (`README.md`, `README.pt-BR.md`):
   - entrou a linha do **5e** (o servidor do Polar), entre o 5d e o 6;
   - a linha do **5c** passou de "planned"/"planejado" a "done"/"feito" (o passo está fechado, com o CI verde);
   - a do 5d já estava lá.
