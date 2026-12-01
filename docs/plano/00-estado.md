# Estado em uma página

**Atualizado em:** 30/11/2026 (fim do passo 0).

## Onde estamos

- **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
- **Decisões: 72**, em [decisoes.md](decisoes.md) (RD-1 a RD-72; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
- **Sessão de documentação: fechada em 30/11/2026.** Plano, decisões, specs dos passos 0 a 8 e o contrato v0 nesta pasta.
- **Passo 0, preparação: fechado em 30/11/2026** ([spec-00-preparacao.md](spec-00-preparacao.md)). Relatórios [parada-1.md](../reports/passo-00/parada-1.md) e [parada-2.md](../reports/passo-00/parada-2.md), validados; decisões RD-66 a RD-72. `crates/` não mudou (fontes `3aeb2fa7…`).

| Parada do passo 0 | O quê | Estado |
|---|---|---|
| 1 | Backup da `.studio` e do gabarito; o gabarito com um comando (`tools/precisao/gabarito/gabarito.js`); a régua do Rust pelo índice SCIP (RD-67); o Python na reserva (RD-66); a suíte do Healthchecks com o conjunto exato de falhas (RD-68) | feita (`a782e06`) |
| 2 | Conferências do desenho (RD-69); a linha de base do portão, não regravada (RD-70); a contagem por pares distintos à parte (RD-70); as baterias isoladas, três rodadas, espera de 180 s (RD-71); as tracejadas por causa (RD-72) | feita (commit do fechamento) |

## Próximo trabalho

1. **Um passo pequeno, antes do passo 1, que só mexe em baterias (RD-71):** investigar as duas instáveis.
   - A abertura da página: a rota que troca o HTML (`docs/reports/fase-2/dados/2.4d0/tela-24d0.js:21`). A página travou 1 vez em 6 na 2.4d-0, mesmo com 180 s.
   - A verificação "limpar as escolhas volta à caixa" da 2.4c (`docs/reports/fase-2/dados/2.4c/tela-24c.js:173`): falhou 1 vez em 6 e quebra o resto da bateria quando falha.

   Se a sessão não achar a causa, vale a regra "roda de novo, isolada". Sem spec própria hoje: o usuário diz como quer o passo.
2. **Passo 1** ([spec-01](spec-01-remocao.md)): só depois desse passo pequeno, e com autorização do usuário.

## Registrado para as specs (sem mudança nelas no passo 0)

As RD-66, RD-67, RD-69 e RD-72 citam onde entram, mas as specs e o PLANO não foram mudados no passo 0:
- spec-03: os descritores do Python sem índice SCIP (RD-66) e os do Rust (RD-67, RD-69: o caminho do arquivo ou o alvo de compilação nos binários, nas cenas e nos testes de integração; o detalhe na Parada 1 do passo 3);
- spec-06: RD-69;
- spec-04 e PLANO: as 26 tracejadas (a) ("o tipo está disponível") não têm passo no plano; a decidir em que passo entram (RD-72).

Quando entram nas specs é decisão do usuário.

## Congelado até o passo 8 (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. O passo 2 traduz os textos deles (RD-61).

## Dados fora do Git

- `.studio/` (os runs; `healthchecks-25597e41` e `renderer-9b78f3a9`): toda sessão trabalha sobre cópia.
- Backup do passo 0 em `C:\Users\beatl\librarian-backups\2026-11-30\` (a `.studio` e o gabarito do 2.4e; manifestos e `LEIAME.txt` ao lado).
- O gabarito do 2.4e em `C:\Users\beatl\librarian-gabaritos\saida`; a rodada do passo 0 em `C:\Users\beatl\librarian-gabaritos\passo-00\` (a saída, as cópias e as rodadas das baterias).
- Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, congelados.

## Notas

- `ESTADO-ATUAL.md` deixou de ser a entrada: é histórico desde 30/11/2026, com uma linha no topo apontando para este arquivo.
