#!/bin/sh
# Play every level's recorded bot run in the real game (a window opens for each), saving pictures
# to target/smoke. Any panic or hang fails it. `tools/smoke.sh market:bear` runs just one;
# `tools/smoke.sh screens` walks the menus.
set -e
cd "$(dirname "$0")/.."
cargo build --release -p bear-io
BIN=target/release/bear-io
if [ $# -gt 0 ]; then RUNS="$*"; else
  RUNS="screens"
  for level in market docks square hill locks bellevue rainier; do
    for hero in murpin spawn bear; do RUNS="$RUNS $level:$hero"; done
  done
fi
for run in $RUNS; do
  BEARIO_SMOKE=$run $BIN
done
echo "smoke: all runs passed"
