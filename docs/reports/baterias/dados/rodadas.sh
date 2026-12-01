#!/usr/bin/env bash
# Passo pequeno das baterias, Parada 2 (RD-73): each named battery run ISOLATED (telas.js --so), N times in a row, as
# docs/reports/passo-00/dados/baterias.sh does three. Measure only.
#   bash docs/reports/baterias/dados/rodadas.sh <output folder> <N> <names...>
set -u
OUT="$1"; N="$2"; shift 2
mkdir -p "$OUT"
for n in "$@"; do
  for i in $(seq 1 "$N"); do
    d="$OUT/$n/rodada-$i"; mkdir -p "$OUT/$n"
    node tools/precisao/telas.js --so "$n" --saida "$d" > "$d.log" 2>&1 || true
    linha=$(grep -E "^(ok   |FALHA) $n:" "$d.log" | head -1)
    echo "$(date -u +%FT%TZ) $n rodada-$i ${linha:-SEM RESUMO (ver $d.log)}" | tee -a "$OUT/resumo.txt"
    grep -E "^        NOVA TENTATIVA" "$d.log" | sed "s|^|    |" | tee -a "$OUT/resumo.txt"
  done
done
