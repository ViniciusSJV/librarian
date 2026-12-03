#!/usr/bin/env bash
# Step 5a, D1 (criterion 2): the gaps of the real Check.ping. On a copy of the Healthchecks edition of 18/11 (the
# .studio is only read), with the code of the working tree. From the repository root, in Git Bash:
#   bash docs/reports/passo-05a/dados/sonda-check-ping.sh [<.studio>] > docs/reports/passo-05a/dados/sonda-check-ping.txt
# The probe file goes into crates/librarian-ingest/tests/ only while it runs, and is removed after.
set -euo pipefail
studio="${1:-.studio}"
edition="$studio/projects/healthchecks/runs/20261118-061046/edition"
copy="$(mktemp -d)/edition"
cp -r "$edition" "$copy"
diff -r "$edition" "$copy" > /dev/null
probe=crates/librarian-ingest/tests/sonda_check_ping.rs
trap 'rm -f "$probe"; rm -rf "$(dirname "$copy")"' EXIT
cp docs/reports/passo-05a/dados/sonda-check-ping.rs "$probe"
echo "edition: $edition (copiada; manifest sha256 $(sha256sum "$edition/manifest.json" | cut -c1-64))"
echo "codigo: $(git rev-parse HEAD) com a arvore de trabalho"
PING_EDITION="$copy" cargo test -q -p librarian-ingest --locked --test sonda_check_ping -- --nocapture 2>/dev/null | grep -E '^(SYMBOL|GAP) '
