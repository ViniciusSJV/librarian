# Librarian

**Comece por [docs/plano/00-estado.md](docs/plano/00-estado.md)**: onde estamos, o próximo passo e o que está congelado. O plano é [docs/plano/PLANO.md](docs/plano/PLANO.md); as decisões, [docs/plano/decisoes.md](docs/plano/decisoes.md) (RD-1 a RD-64).

## O que o Librarian é

Um hub de evidências sobre código (RD-3). Ele liga cada chamada como um compilador: **linha cheia** quando o tipo permite afirmar; **tracejada** ("pode ser A ou B") quando há candidatas e o código não decide; **lacuna** quando não sabe, e diz que não sabe. A partir de um ou mais nós de entrada, percorre "quem chama" e "o que é chamado" e entrega ao agente, pelo contrato, as fichas, as ligações, os selos, as lacunas e o que ficou de fora.

Ele **não interpreta, não mede, não executa, não propõe e não fala com LLM**. Isso é dos agentes (léxico, acervo, impacto, experimentos, documentação). Visão completa: [docs/plano/visao-e-metodo.md](docs/plano/visao-e-metodo.md).

## Regras fixas

- **O agente propõe; o usuário valida (DEC-22).** A verdade das amostras, a aprovação de fatos e o visto de uma ligação são do usuário. O que o agente acha vai marcado como proposta até a validação.
- **O portão de precisão decide se um passo passa (DEC-34).** Ele mede as ligações contra a verdade validada (`tools/precisao/`), fora do Librarian. Reprovou, o passo não passa; exceção só com justificativa caso a caso e aprovação do usuário.
- **O núcleo não gera texto (RD-38).** Ele produz dados estruturados: fichas, ligações, selos, lacunas, cortes, recusas e claims conferidos. Avisos e recusas são frases fixas com identificador; todo texto para pessoas e todo prompt para modelos é do agente.
- **O back-end é todo em inglês (RD-20):** identificadores, enums, campos, avisos, limites, recusas e logs. Cada aviso tem um identificador fixo `UPPER_SNAKE` do catálogo único (RD-54, RD-60). O português fica nos docs, nos relatórios, nos commits, no front e nos agentes.
- **O passado é laboratório; a verdade validada fica (RD-21).** As fixtures de `tools/precisao/fixtures/` e o gabarito do 2.4e são a régua das ligações. As fixtures não mudam (RD-57); qualquer ajuste na verdade validada só em passo próprio, validado pelo usuário (RD-21).
- **Fonte é o código** (RD-6), mais `docs/reports/mapeamento/` e `docs/plano/` (RD-28, RD-59). Os outros `.md` do repositório (inclusive `ESTADO-ATUAL.md`, `DECISOES.md`, o PLANO antigo e o CTX) são histórico: não são fonte.
- **Toda afirmação sobre o código leva `ARQUIVO:linha`**, separando o que foi verificado (lido ou executado) do que é leitura do agente. Todo "sem uso" achado por grep diz o que o método não pega.
- **Commits em português, sem acentos e sem coautoria.** Documentação e código validados pelo usuário antes do commit. **Push só quando o usuário pedir.**

## Vocabulário

- **Linha cheia, tracejada, lacuna** (as três certezas). **Homônimos** (o mesmo nome em mais de uma declaração).
- **Visto:** a validação de uma ligação por uma pessoa, ao lado do veredito da regra; só de pessoa (RD-35, RD-52). **Ponta "não seguida":** a tracejada sem visto onde o percurso para (RD-36, RD-53).
- **Id de identidade** (não muda com o corpo nem com as linhas acima) e **id de prova** (o trecho exato) (RD-18, RD-47).
- **Portão** só para o **portão de precisão** e o **portão de claims** (RD-39). O resto é **conferência** (ex.: a conferência do léxico, a conferência do pacote).
- **Conferir**, nunca "provar". **Acervo** é o `facts.jsonl` do projeto (os fatos aprovados).
- **Gap, cut, refusal, error, adjustment** são os cinco tipos do catálogo (RD-60).

## Como trabalha uma sessão de implementação

1. **Lê só** este arquivo, `docs/plano/00-estado.md` e a spec do seu passo (`docs/plano/spec-NN-*.md`). Abre um relatório do mapeamento, a classificação ou o desenho só nas seções que a spec cita.
2. **Trabalha em paradas**, as que a spec define. Em cada parada: para, lista os arquivos criados ou mudados e diz ao usuário o que validar (`arquivo:linha`, o que deve aparecer).
3. **Roda o portão de precisão** onde a spec manda, e os testes e as baterias de tela quando mexe em código (seção "Comandos").
4. **Trabalha sobre cópia da `.studio`**; confere ao fim que a original não mudou.
5. **Nada de commit sem o usuário escrever "validado".**
6. **Ao fechar o passo**, atualiza `docs/plano/00-estado.md` (no mesmo commit da documentação do passo).
7. Achou algo que a spec não previu: registra e pergunta. Não decide sozinho nem reabre uma RD.

## Comandos

Na raiz do repositório, no Git Bash. Conferidos rodando uma vez em 30/11/2026, sobre `75952f8` (fontes `3aeb2fa7…`).

| Para quê | Comando | Conferido em 30/11/2026 |
|---|---|---|
| Portão de precisão | `node tools/precisao/portao.js --studio .studio --base tools/precisao/linha-de-base.json` | saída 0, **APROVADO**; cerca de 4 min. Compila o `target/release` antes, roda sobre uma cópia da `.studio` e confere que a original não mudou. Relatório em `%TEMP%\librarian-precisao-relatorio` (ou `--saida <pasta>`). `--fontes <hash>` trava as fontes medidas; `--gravar-base` só com aprovação do usuário. Detalhe: `tools/precisao/README.md` |
| Testes | `cargo test --workspace --locked` | saída 0; 557 passam, 0 falham, 2 ignorados |
| Baterias de tela vivas (DEC-47) | `node tools/precisao/telas.js` (antes, uma vez: `npm ci --prefix tools/precisao`); uma só: `--so <nome>` | saída 1 no lote inteiro (12 baterias, cerca de 15 min): 755 verificações passam e 1 falha (2.4c, "EN notify (abstrato): limpar as escolhas volta à caixa"); 2.1, 2.3, 2.4d-0 e 2.4d param com `TimeoutError` ao abrir a página. Rodadas uma a uma (`--so`): 2.1 (51), 2.3 (84), 2.4d-0 (240) e 2.4d (71) passam inteiras; a 2.4c roda 174 de 193 sem falha e para de novo por `TimeoutError` na espera de 60 s pela página (`docs/reports/fase-2/dados/2.4c/tela-24c.js:23`). Nenhum código mudou desde a arrumação das baterias (25/11/2026; mesmas fontes). **Pendência do passo 0** (`00-estado.md`) |

Códigos de saída do portão: 0 aprovado (ou só medição), 1 reprovado, 2 não conseguiu medir.

## Congelado até o passo 8 (RD-27)

O código fica e funciona, **sem melhora**: o léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff. A tradução do passo 2 os alcança (RD-61); nada mais. O Medir, a Escada, a Régua e o portão de mudanças saem do escopo no passo 1 (RD-23; na dúvida, o código fica sem uso).

## Não editar

[docs/historico/](docs/historico/), as seções datadas do [CONTEXTO-CONTINUIDADE.md](CONTEXTO-CONTINUIDADE.md) e as decisões já registradas em [docs/plano/decisoes.md](docs/plano/decisoes.md) (decisão nova entra como RD nova, validada pelo usuário).
