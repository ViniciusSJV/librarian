# Portão de precisão da Fase 2

Binário: C:\Users\beatl\Documents\Projetos\librarian\target\release (compilado agora); fontes 4121efb45f049d9425d4e5971814fada2aaee452a32ec7d53bee4ffa9b4057f2 (243 arquivos: crates/ sem os .md, Cargo.toml, Cargo.lock e o que um .rs embute de fora de crates/); identidade recorded:83c9bc855511faf40818ef270916c1dafc4607be:false; sha256 librarian_studio 1712e998ce91d0b749a29ce8d3c75078a8b0b5b28984a1f90f35933260093828, librarian_ingest 34c9225bf622a324cc576091275205aab589e0f9e8191156bdbf000684dbc8b4 (só registro: muda a cada link). Gerado em 2026-12-02T04:07:30.980Z.

## Amostra (contagens reais)

| | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato | Fora certa | Não encontradas |
|---|---|---|---|---|---|---|---|
| Python (Healthchecks) (171) | 96 | 1 | 15 | 8 | 51 | 0 | 0 |
| Rust (ray tracer) (70) | 44 | 0 | 1 | 10 | 15 | 0 | 0 |

Parte C (as 30 originais, dentro da amostra):

- Python (Healthchecks): sem_candidato 16, correta 4
- Rust (ray tracer): correta 3, sem_candidato 6, ambigua 1

## Estimativa para a população (ponderada pelo peso de cada estrato; é **estimativa**, não contagem)

| | População | Corretas | link_falso | candidatos_falsos | Ambíguas | Sem candidato |
|---|---|---|---|---|---|---|
| Python (Healthchecks) | 1956 | ~356 | ~31 | ~120 | ~0 | ~1342 |
| Rust (ray tracer) | 515 | ~161 | ~0 | ~0 | ~31 | ~323 |

## População de chamadas obj.metodo() (contagem real)

| | Total | Sem candidato | Única | Homônimo | Acima do teto | Receptor | Outras | Método → função solta |
|---|---|---|---|---|---|---|---|---|
| Python (Healthchecks) | 1956 | 1313 | 325 | 187 | 24 | 0 | type 91, import 16 | 30 |
| Rust (ray tracer) | 515 | 323 | 94 | 35 | 3 | 0 | type 53, trait_default 7 | 0 |

## Chamadas da amostra que mudaram de categoria

Nenhuma.

## Classificação do passo 4 contra a anterior

Chamadas classificadas pelas duas: 241. Com categoria diferente:

Nenhuma.

## Regra da DEC-40 contra a anterior

Chamadas classificadas pelas duas regras: 241, das quais 241 estão na linha de base. Com veredito diferente:

Nenhuma.

## Executor (DEC-40; registrado, não reprova)

| Id | Executor | Dono no grafo | O /api/calls do executor mostra a chamada |
|---|---|---|---|
| HC-94 | TestServer.__init__ (hc/api/tests/test_smtpd.py:48) | TestServer.stdout | sim |
| HC-95 | Command.__init__ (hc/api/management/commands/sendalerts.py:61) | Command.executor | sim |
| HC-96 | CreateHelper.__init__ (hc/lib/webauthn.py:18) | CreateHelper.server | sim |
| HC-97 | GetHelper.__init__ (hc/lib/webauthn.py:53) | GetHelper.credentials | sim |

## used_by pela regra: Python (Healthchecks)

Invariante: 4718 símbolos no used_by, 565 com /api/calls pedido; 2156 links na ida, 2156 usos na volta, **0 exceções**.

| Id | Estrato | Ligado certo | Ligado falso | Possível certo | Possível falso | Só possível | Só na lacuna | Só por nome | Não aparece |
|---|---|---|---|---|---|---|---|---|---|
| UB-1 | escolhido | 0 | 0 | 1 | 0 | 0 | 1 | 0 | 0 |
| UB-2 | escolhido | 0 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |
| UB-3 | escolhido | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-4 | escolhido | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-5 | escolhido | 0 | 0 | 0 | 0 | 0 | 0 | 8 | 0 |
| UB-6 | escolhido | 3 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| UB-7 | escolhido | 2 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| UB-8 | escolhido | 1 | 0 | 3 | 0 | 3 | 0 | 0 | 0 |
| UB-9 | escolhido | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-10 | escolhido | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-11 | escolhido | 13 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-12 | escolhido | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-17 | sorteado | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-18 | sorteado | 1 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-19 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-20 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-21 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 144 | 0 |
| UB-22 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 1 | 0 |

Comparada com a linha de base, símbolo a símbolo.

## used_by pela regra: Rust (ray tracer)

Invariante: 819 símbolos no used_by, 117 com /api/calls pedido; 868 links na ida, 868 usos na volta, **0 exceções**.

| Id | Estrato | Ligado certo | Ligado falso | Possível certo | Possível falso | Só possível | Só na lacuna | Só por nome | Não aparece |
|---|---|---|---|---|---|---|---|---|---|
| UB-13 | escolhido | 7 | 0 | 0 | 1 | 0 | 0 | 0 | 0 |
| UB-14 | escolhido | 2 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-15 | escolhido | 0 | 4 | 0 | 0 | 0 | 0 | 0 | 2 |
| UB-16 | escolhido | 4 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-23 | sorteado | 1 | 10 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-24 | sorteado | 19 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| UB-25 | sorteado | 0 | 0 | 0 | 8 | 0 | 0 | 0 | 0 |
| UB-26 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 4 | 0 |
| UB-27 | sorteado | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 |
| UB-28 | sorteado | 6 | 0 | 1 | 0 | 0 | 0 | 0 | 0 |

Comparada com a linha de base, símbolo a símbolo.

## Níveis N0–N8 (projetos sintéticos)

| Caso | Atual registrado | Agora | Alvo da Fase 2 | Passo | Estado |
|---|---|---|---|---|---|
| N0-py-livre | homonym (2) | import (2) | livre (pkg/models.py:63) [import] | 2.4 | no alvo |
| N0-py-unica | unique (1) | unique (1) | unica (pkg/models.py:67) [unique] | já correto | no alvo (já era) |
| N1-py-construtor | unique (1) | unique (1) | Cliente (pkg/models.py:1) [instancia] | 2.3 | no alvo |
| N1-py | homonym (4) | type (4) | Cliente.salvar (pkg/models.py:5) [type] | 2.3 | no alvo |
| N2-py | homonym (4) | type (4) | Cliente.salvar (pkg/models.py:5) [type] | 2.3 | no alvo |
| N3-py | homonym (4) | type (4) | Cliente.salvar (pkg/models.py:5) [type] | 2.3 | no alvo |
| N4-py | homonym (4) | type (4) | Repo.salvar (pkg/models.py:15) [type] | 2.3 | no alvo |
| N4-py-dono | ocorrência não encontrada (0) | unique (1) | Repo (pkg/models.py:14) [instancia] | 2.3b | no alvo |
| N5-py | homonym (2) | type (2) | Base.herdado (pkg/models.py:25) [type] | 2.4 | no alvo |
| N5-py-self | homonym (2) | type (2) | Base.herdado (pkg/models.py:25) [type] | 2.4 | no alvo |
| N6-py | homonym (5) | homonym (4) | Canal.notify (pkg/models.py:40) [type] | 2.6 | mudou |
| N7-py | no_candidate_in_project (0) | no_candidate_in_project (0) | notify (pkg/casos.py:42) [passa_referencia] | 2.5 | igual ao atual |
| N8-py-construtor | no_candidate_in_project (0) | import (0) | Cliente (pkg/models.py:1) [instancia] | 2.4 | no alvo |
| N8-py | homonym (4) | type (4) | Cliente.salvar (pkg/models.py:5) [type] | 2.4 | no alvo |
| N0-rs-livre | homonym (2) | import (2) | livre (src/models.rs:78) [import] | 2.4 | no alvo |
| N0-rs-unica | unique (1) | unique (1) | unica (src/models.rs:82) [unique] | já correto | no alvo (já era) |
| N1-rs-construtor | homonym (3) | type (3) | impl Cliente::new (src/models.rs:6) [type] | 2.1 | no alvo |
| N1-rs | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.1 | no alvo |
| N2-rs | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.1 | no alvo |
| N3-rs | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.3 | no alvo |
| N3b-rs | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.1 | no alvo |
| N4-rs | homonym (3) | type (3) | impl Repo::salvar (src/models.rs:34) [type] | 2.1 | no alvo |
| N5-rs | homonym (4) | type (4) | impl Notifica for Email::notify (src/models.rs:51) [type] | 2.1 | no alvo |
| N5-rs-padrao | homonym (2) | trait_default (2) | Notifica::padrao (src/models.rs:42) [trait_default] | 2.1 | no alvo |
| N6-rs | homonym (4) | homonym (4) | impl Notifica for Email::notify (src/models.rs:51) [type] | 2.6 | igual ao atual |
| N6b-rs | homonym (4) | homonym (4) | Notifica::notify (src/models.rs:40) [type] | 2.6 | igual ao atual |
| N7-rs | no_candidate_in_project (0) | no_candidate_in_project (0) | notify_one (src/casos.rs:62) [passa_referencia] | 2.5 | igual ao atual |
| N8-rs-construtor | homonym (3) | type (3) | impl Cliente::new (src/models.rs:6) [type] | 2.4 | no alvo |
| N8-rs | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.4 | no alvo |
| N3c-py-mesmo | homonym (2) | type (2) | Pedido.fechar (pkg/retorno.py:7) [type] | 2.3c | no alvo |
| N3c-py-metodo | homonym (2) | type (2) | Pedido.fechar (pkg/retorno.py:7) [type] | 2.3c | no alvo |
| N3c-py-opcional | homonym (2) | type (2) | Pedido.fechar (pkg/retorno.py:7) [type] | 2.3c | no alvo |
| N3c-py-campo | homonym (2) | type (2) | Pedido.fechar (pkg/retorno.py:7) [type] | 2.3c | no alvo |
| N3c-py-fora | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N3c-py-generico | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N3c-py-sem-anotacao | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N3c-py-dois-alvos | homonym (2) | type (2) | Pedido.fechar (pkg/retorno.py:7) [type] | 2.4 | no alvo |
| N3c-py-cadeia | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N3c-py-laco | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N3c-rs-outro | type (2) | type (2) | impl Nota::fechar (src/retorno.rs:37) [type] | 2.3c | no alvo |
| N3c-rs-option | type (2) | homonym (2) | sem tipo [homonym] | 2.3c | mudou |
| N3c-rs-box | type (2) | homonym (2) | sem tipo [homonym] | 2.3c | mudou |
| N3c-rs-ref | homonym (2) | type (2) | impl Pedido::fechar (src/retorno.rs:25) [type] | 2.3c | no alvo |
| N3c-rs-fora | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.3c | mudou |
| N3c-rs-concordam | type (2) | type (2) | impl Pedido::fechar (src/retorno.rs:25) [type] | 2.3c | no alvo |
| N3c-rs-discordam | type (2) | type (2) | impl Pedido::fechar (src/retorno.rs:25) [type] | 2.4 | no alvo |
| N3c-rs-q | homonym (2) | homonym (2) | sem tipo [homonym] | 2.3c | igual ao atual |
| N0-py-modulo | homonym (2) | scope (2) | esc_modulo (pkg/escopo.py:13) [scope] | 2.4a | no alvo |
| N0-py-fora | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4a | mudou |
| N0-py-local | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4a | mudou |
| N0-py-overload | homonym (3) | scope (3) | esc_sobre (pkg/escopo.py:25) [scope] | 2.4a | no alvo |
| N0-py-condicional | homonym (3) | homonym (3) | sem tipo [homonym] | 2.4a | igual ao atual |
| N0-py-typechecking | unique (1) | unique (1) | so_tipo (pkg/escopo_apoio.py:13) [unique] | 2.4a | no alvo |
| N0-py-estrela | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4a | igual ao atual |
| N0-py-reexport | homonym (2) | import (2) | reexp (pkg/sub/base.py:1) [import] | 2.4a | no alvo |
| N8-py-tipo | homonym (4) | type (4) | Cliente.salvar (pkg/models.py:5) [type] | 2.4a | no alvo |
| N8-py-local | homonym (4) | type (4) | Fornecedor.salvar (pkg/models.py:10) [type] | 2.4a | no alvo |
| N8-py-typealias | homonym (4) | type (4) | Fornecedor.salvar (pkg/models.py:10) [type] | 2.4a | no alvo |
| N8-py-fora | homonym (4) | homonym (4) | sem tipo [homonym] | 2.4a | igual ao atual |
| N0-rs-modulo | homonym (2) | scope (2) | esc_livre (src/escopo.rs:4) [scope] | 2.4a | no alvo |
| N0-rs-bloco | homonym (2) | scope (2) | e_bloco::esc_bloco (src/escopo.rs:13) [scope] | 2.4a | no alvo |
| N0-rs-glob | homonym (2) | import (2) | esc_livre (src/escopo.rs:4) [import] | 2.4a | no alvo |
| N0-rs-glob-fora | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4a | igual ao atual |
| N8-rs-tipo | homonym (3) | type (3) | impl Cliente::salvar (src/models.rs:10) [type] | 2.4a | no alvo |
| N5-py-cadeia | homonym (2) | type (2) | Raiz.topo (pkg/heranca_apoio.py:5) [type] | 2.4b | no alvo |
| N5-py-generica | homonym (2) | type (2) | Raiz.topo (pkg/heranca_apoio.py:5) [type] | 2.4b | no alvo |
| N5-py-apelido | homonym (2) | type (2) | Raiz.topo (pkg/heranca_apoio.py:5) [type] | 2.4b | no alvo |
| N5-py-construtor | homonym (2) | type (2) | Raiz.topo (pkg/heranca_apoio.py:5) [type] | 2.4b | no alvo |
| N5-py-fora-depois | homonym (2) | type (2) | Raiz.topo (pkg/heranca_apoio.py:5) [type] | 2.4b | no alvo |
| N5-py-fora-antes | homonym (2) | homonym (1) | sem tipo [homonym] | 2.4b | mudou |
| N5-py-diamante | above_candidate_limit (9) | type (9) | DC.mm (pkg/heranca.py:64) [type] | 2.4b | no alvo |
| N5-py-sobrescrita | type (3) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| N5-py-atributo | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4b | igual ao atual |
| N5-py-instancia | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4b | igual ao atual |
| N5-py-getattr | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4b | igual ao atual |
| N5-py-condicional | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4b | igual ao atual |
| N5-py-derruba | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4b | mudou |
| N5-py-so-fora | homonym (2) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4b | mudou |
| N5-py-super | homonym (3) | type (3) | Raiz.passo (pkg/heranca_apoio.py:8) [type] | 2.4b | no alvo |
| N5-py-super-args | homonym (3) | type (3) | Raiz.passo (pkg/heranca_apoio.py:8) [type] | 2.4b | no alvo |
| N5-py-super-coop | above_candidate_limit (9) | above_candidate_limit (9) | sem tipo [above_candidate_limit] | 2.4b | igual ao atual |
| N5-py-super-mixin | above_candidate_limit (9) | above_candidate_limit (9) | sem tipo [above_candidate_limit] | 2.4b | igual ao atual |
| N5-py-mixin | no_candidate_in_project (0) | homonym (1) | sem tipo [homonym] | 2.4b | mudou |
| N5-py-cls | homonym (2) | type (2) | Raiz.criar (pkg/heranca_apoio.py:11) [type] | 2.4b | no alvo |
| N5-py-prop | homonym (3) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| N5-py-prop-herdada | homonym (3) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| N5-py-prop-sem-tipo | homonym (3) | homonym (3) | sem tipo [homonym] | 2.4b | igual ao atual |
| N5-py-abstrato | type (5) | homonym (2) | sem tipo [homonym] | 2.4b | mudou |
| N5-py-abstrato-meio | type (5) | type (5) | EnvioA.mandar (pkg/heranca_regras.py:21) [type] | 2.4b | no alvo |
| N5-py-abstrato-construtor | type (5) | type (5) | Envio.mandar (pkg/heranca_regras.py:9) [type] | 2.4b | no alvo |
| N5-py-abstrato-super | homonym (3) | type (3) | Envio.vazio (pkg/heranca_regras.py:13) [type] | 2.4b | no alvo |
| N5-py-abc | type (5) | homonym (1) | sem tipo [homonym] | 2.4b | mudou |
| N5-py-base-dinamica | above_candidate_limit (9) | above_candidate_limit (9) | sem tipo [above_candidate_limit] | 2.4b | igual ao atual |
| N5-py-meta | above_candidate_limit (9) | above_candidate_limit (9) | sem tipo [above_candidate_limit] | 2.4b | igual ao atual |
| N5-py-decorador | above_candidate_limit (9) | above_candidate_limit (9) | sem tipo [above_candidate_limit] | 2.4b | igual ao atual |
| DP-py-parametro | type (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-self | receiver (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-cls | type (2) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-retorno | type (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-campo | type (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-prop | type (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-anotado | type (4) | homonym (4) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-abstrato | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4c | igual ao atual |
| DP-py-abstrato-meio | type (4) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-mistura | type (2) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-mistura-self | receiver (2) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-new | type (2) | homonym (2) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-atributo | unique (1) | homonym (1) | sem tipo [homonym] | 2.4c | mudou |
| DP-py-privado | receiver (2) | receiver (2) | Veiculo.__motor (pkg/despacho.py:16) [receiver] | 2.4c | no alvo |
| DP-py-meio | type (4) | type (4) | Carro.andar (pkg/despacho.py:41) [type] | 2.4c | no alvo |
| DP-py-irma | type (4) | type (4) | Moto.andar (pkg/despacho.py:60) [type] | 2.4c | no alvo |
| DP-py-sem-sobrescrita | unique (1) | unique (1) | Veiculo.parar (pkg/despacho.py:13) [unique] | 2.4c | no alvo |
| DP-py-construtor | type (4) | type (4) | Veiculo.andar (pkg/despacho.py:10) [type] | 2.4c | no alvo |
| DP-py-construtor-direto | type (4) | type (4) | Veiculo.andar (pkg/despacho.py:10) [type] | 2.4c | no alvo |
| DP-py-super | type (4) | type (4) | Veiculo.andar (pkg/despacho.py:10) [type] | 2.4c | no alvo |
| DP-py-classe | homonym (4) | type (4) | Veiculo.andar (pkg/despacho.py:10) [type] | 2.4d-0 | no alvo |
| DP-py-fora-antes | unique (1) | unique (1) | Motor.girar (pkg/despacho.py:99) [unique] | 2.4c | no alvo |
| CN-py-importada | homonym (6) | type (6) | CnBase.somar_cn (pkg/classe_nome.py:14) [type] | 2.4d-0 | no alvo |
| CN-py-mesmo-modulo | homonym (6) | type (6) | CnLocal.somar_cn (pkg/classe_nome_usos.py:14) [type] | 2.4d-0 | no alvo |
| CN-py-alias-import | homonym (6) | type (6) | CnBase.somar_cn (pkg/classe_nome.py:14) [type] | 2.4d-0 | no alvo |
| CN-py-alias-modulo | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-alias-local | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-reexportada | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-modulo | homonym (6) | type (6) | CnBase.somar_cn (pkg/classe_nome.py:14) [type] | 2.4d-0 | no alvo |
| CN-py-modulo-as | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-modulo-pontos | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-aninhada | homonym (6) | type (6) | CnOutra.CnDentro.somar_cn (pkg/classe_nome.py:57) [type] | 2.4d-0 | no alvo |
| CN-py-aninhada-modulo | homonym (6) | type (6) | CnOutra.CnDentro.somar_cn (pkg/classe_nome.py:57) [type] | 2.4d-0 | no alvo |
| CN-py-aninhada-herdada | homonym (6) | homonym (6) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-aninhada-trocada | homonym (6) | homonym (6) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-import-local | homonym (6) | type (6) | CnNeta.rotulo_cn (pkg/classe_nome.py:42) [type] | 2.4d-0 | no alvo |
| CN-py-classmethod | homonym (2) | type (2) | CnBase.criar_cn (pkg/classe_nome.py:10) [type] | 2.4d-0 | no alvo |
| CN-py-staticmethod | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-instancia | homonym (6) | type (6) | CnBase.rotulo_cn (pkg/classe_nome.py:18) [type] | 2.4d-0 | no alvo |
| CN-py-base-self | homonym (6) | type (6) | CnBase.rotulo_cn (pkg/classe_nome.py:18) [type] | 2.4d-0 | no alvo |
| CN-py-init | homonym (8) | type (8) | CnBase.__init__ (pkg/classe_nome.py:7) [type] | 2.4d-0 | no alvo |
| CN-py-init-herdado | homonym (8) | type (8) | CnFilha.__init__ (pkg/classe_nome.py:29) [type] | 2.4d-0 | no alvo |
| CN-py-init-ninguem | homonym (8) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4d-0 | mudou |
| CN-py-herdado | homonym (2) | type (2) | CnBase.herdado_cn (pkg/classe_nome.py:21) [type] | 2.4d-0 | no alvo |
| CN-py-herdado-meio | homonym (6) | type (6) | CnFilha.somar_cn (pkg/classe_nome.py:33) [type] | 2.4d-0 | no alvo |
| CN-py-solta | homonym (1) | type (1) | CnBalde.autorizar_cn (pkg/classe_nome.py:169) [type] | 2.4d-0 | no alvo |
| CN-py-sombra-variavel | type (6) | type (6) | CnOutra.rotulo_cn (pkg/classe_nome.py:73) [type] | 2.4d-0 | no alvo |
| CN-py-sombra-parametro | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-sombra-for | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-sombra-compreensao | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-condicional | homonym (6) | homonym (6) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-sombra-condicional | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-atributo | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-religada | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-religada-objeto | type (2) | type (2) | solta_tarefa_cn (pkg/classe_nome.py:97) [undefined] | 2.4d-0 | igual ao atual |
| CN-py-protocolo | homonym (6) | homonym (6) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-metaclasse | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-privado | homonym (2) | type (2) | CnPrivada.__cofre_cn (pkg/classe_nome.py:123) [type] | 2.4d-0 | no alvo |
| CN-py-privado-fora | homonym (2) | homonym (2) | sem tipo [homonym] | 2.4d-0 | igual ao atual |
| CN-py-ninguem | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4d-0 | mudou |
| CN-py-so-de-fora | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4d-0 | mudou |
| CN-py-fora-classmethod | unique (1) | no_candidate_in_project (0) | sem tipo [no_candidate_in_project] | 2.4d-0 | mudou |
| CN-py-fora-propria | homonym (2) | type (2) | CnTarefaPropria.rodar_fora_cn (pkg/classe_nome_fora.py:14) [type] | 2.4d-0 | no alvo |
| CN-py-fora-antes | homonym (6) | homonym (1) | sem tipo [homonym] | 2.4d-0 | mudou |
| CN-py-fora-depois | homonym (6) | type (6) | CnBase.rotulo_cn (pkg/classe_nome.py:18) [type] | 2.4d-0 | no alvo |
| CN-py-retorno | homonym (2) | type (2) | CnBase.liberar_cn (pkg/classe_nome.py:24) [type] | 2.4d-0 | no alvo |
| CN-py-type-self | homonym (6) | homonym (6) | sem tipo [homonym] | 2.4d-0 | igual ao atual |

## Auditoria dos fatos F1–F26 (Parte E)

| Não depende | Correto | Suspeito | Errado | Não encontrado |
|---|---|---|---|---|
| 15 | 9 | 1 | 1 | 0 |

- correto: F6, F7, F8, F9, F10, F13, F16, F17, F21
- suspeito: F23
- errado: F1

## Identidades das ocorrências das fixtures (passo 3; RD-57, RD-115)

Cada `occKey` distinta cai numa chamada só do run novo, com identidade (dono, texto chamado, ordem), e `occKey` distintas têm identidades distintas.

| Projeto | Fixture | Entradas | occKey distintas | Fora de uma chamada só | Sem identidade | Colisões | occKey repetida na fixture |
|---|---|---|---|---|---|---|---|
| Python (Healthchecks) | amostra-hc | 171 | 171 | 0 | 0 | 0 | — |
| Python (Healthchecks) | estrato-unique | 15 | 15 | 0 | 0 | 0 | — |
| Rust (ray tracer) | amostra-rt | 70 | 69 | 0 | 0 | 0 | src/world.rs@1163-1189 (RT-24, RT-52) |
| Rust (ray tracer) | estrato-unique | 15 | 15 | 0 | 0 | 0 | — |

## Editions antigas e .studio original

- healthchecks/20261118-061046: verify-graph ok, arquivos iguais; grafo do run novo diferente ao antigo
- raytracer/20261118-020654: verify-graph ok, arquivos iguais; grafo do run novo diferente ao antigo
- .studio original: inalterado (healthchecks: 933 arquivos, d99590190279…; raytracer: 43 arquivos, 44c30cc5b50d…)

## Regra do portão

Reprova se, em Python ou em Rust: link_falso aumentar; corretas diminuírem; uma chamada da amostra sumir do run novo; houver exceção na invariante do used_by (2.4d); um uso ligado falso aumentar ou um uso da verdade sumir na amostra de usos que a linha de base tem; uma edition antiga falhar no verify-graph ou mudar; o .studio original mudar; ou, desde o passo 3, uma `occKey` das fixtures não cair numa chamada só com identidade, ou duas `occKey` distintas terem a mesma identidade. candidatos_falsos, ambíguas, a população, os níveis e a auditoria dos fatos são registrados com a variação. Uma exceção só vale com justificativa caso a caso e aprovação do usuário.

**APROVADO** contra a linha de base.
