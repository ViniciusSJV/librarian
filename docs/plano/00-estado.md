# Estado em uma página

**Atualizado em:** 30/11/2026 (sessão de documentação, Parada 2).

## Onde estamos

- **Mapeamento do repositório: fechado.** Relatórios 01 a 09 em [docs/reports/mapeamento/](../reports/mapeamento/), todos validados pelo usuário; o 09 é o inventário das mensagens (`75952f8`).
- **Decisões: 65**, em [decisoes.md](decisoes.md) (RD-1 a RD-65; validadas). Classificação, visão e desenho copiados para esta pasta (RD-59).
- **Sessão de documentação: em andamento.**

| Parada | O quê | Estado |
|---|---|---|
| 0 | Relatório 08 marcado como validado; `owner.rs:174-226` | feita (`22f81bf`) |
| 1 | Relatório 09, `decisoes.md`, cópias da classificação, da visão e do desenho | feita (`6eb0bde`, `75952f8`) |
| 2 | `CLAUDE.md`, este arquivo, [PLANO.md](PLANO.md) | feita (`9bb925e`) |
| 3 | Specs dos passos 0 a 4 (`spec-00` a `spec-04`) | feita (`0ecc701`) |
| 4 | Specs dos passos 5 a 8 (`spec-05` a `spec-08`); `contrato/delivery-v0.schema.json`; apagar `docs/plano/entrada/` | a validar |

- **Implementação: não começou.** Nenhum código mudou desde o 2.4e (fechado como medição em 26/11/2026). O portão de precisão e a linha de base estão em `tools/precisao/` (`linha-de-base.json`); o passo 0 refaz a linha de base.

## Próximo passo

1. Validar a Parada 4; depois, apagar `docs/plano/entrada/`.
2. **Passo 0, preparação** ([PLANO.md](PLANO.md)): só depois das specs validadas e com autorização do usuário.

## Congelado até o passo 8 (RD-27)

O léxico, a busca, o acervo, os agentes, o perfil do Django e o parser do Ruff: o código fica e funciona, sem melhora. O passo 2 traduz os textos deles (RD-61).

## Dados fora do Git

- `.studio/` (os runs; `healthchecks-25597e41` e `renderer-9b78f3a9`): toda sessão trabalha sobre cópia. Backup no passo 0.
- O gabarito do 2.4e (ambiente, saídas, cópia do ray tracer) em `C:\Users\beatl\librarian-gabaritos`: backup e comando único no passo 0 (RD-30).
- Projetos analisados: Healthchecks em `6c05a7a`, ray tracer em `e38254b`, congelados.

## Pendência para o passo 0

- **As baterias de tela não passaram no lote inteiro** (30/11/2026, fontes `3aeb2fa7…`, sem mudança de código): 755 verificações passam e 1 falha (2.4c); 2.1, 2.3, 2.4d-0 e 2.4d param com `TimeoutError` ao abrir a página. Rodadas uma a uma, a 2.1, a 2.3, a 2.4d-0 e a 2.4d passam inteiras; a 2.4c roda 174 de 193 sem falha (a falha do lote não se repetiu) e para de novo por `TimeoutError` na espera de 60 s pela página (`docs/reports/fase-2/dados/2.4c/tela-24c.js:23`). *Leitura minha:* tempo de espera da página, não defeito do código; a conferir no passo 0 (rodar cada bateria isolada, ou subir a espera), antes do passo 1, para haver linha de base. O portão (APROVADO) e os testes (557 passam) passaram. Detalhe na seção "Comandos" do `CLAUDE.md`.

## Pendências desta sessão

- Apagar `docs/plano/entrada/` (não versionada) depois da validação da Parada 4.
- `ESTADO-ATUAL.md` deixou de ser a entrada: é histórico desde 30/11/2026, com uma linha no topo apontando para este arquivo.
