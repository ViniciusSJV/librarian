#!/usr/bin/env bash
# Step 0, item 7: each live screen battery run ISOLATED (telas.js --so), three times in a row.
# The baseline of the batteries is a battery with three runs in a row without a failure; a check that passes in one
# run and fails in another is unstable (it does not approve step 1). Measure only.
#   bash docs/reports/passo-00/dados/baterias.sh <output folder> [names...]
set -u
OUT="$1"; shift
NOMES=("$@")
[ ${#NOMES[@]} -eq 0 ] && NOMES=(2.1 2.2 2.3 2.3b 2.4a 2.4c 2.4d-0 2.4d g3 tela-estado tela-simplificacao tela-passo6)
mkdir -p "$OUT"
for n in "${NOMES[@]}"; do
  for i in 1 2 3; do
    d="$OUT/$n/rodada-$i"; mkdir -p "$OUT/$n"
    node tools/precisao/telas.js --so "$n" --saida "$d" > "$d.log" 2>&1 || true
    linha=$(grep -E "^(ok   |FALHA) $n:" "$d.log" | head -1)
    echo "$(date -u +%FT%TZ) $n rodada-$i ${linha:-SEM RESUMO (ver $d.log)}" | tee -a "$OUT/resumo.txt"
  done
done
