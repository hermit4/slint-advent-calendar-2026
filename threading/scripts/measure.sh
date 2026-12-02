#!/bin/bash
# 測定と確認を順に実行して、results/measure.log に記録する(約 1〜2 分)。
# 使い方: scripts/measure.sh   (lifetime_winit だけ、ディスプレイが要る。Xvfb が無ければ飛ばす)
set -u
cd "$(dirname "$0")/.."
LOG=results/measure.log; : > "$LOG"
{
  echo "# 日時: $(date -u +%Y-%m-%dT%H:%MZ)  Slint 1.19.1  $(rustc --version)  $(uname -srm)"
  echo "# nproc=$(nproc)"
} | tee -a "$LOG"
for t in e1_baseline e1_blocking e1_worker e2_update_model e3_flood_invoke e3_latest_only e4_async e4_no_compat e5_lifetime e6_changed; do
  echo "=== $t" | tee -a "$LOG"
  cargo test --locked --test "$t" -- --nocapture 2>&1 | grep -E "^e[0-9]|panicked|test result" | tee -a "$LOG"
done
for n in 1000000; do
  for t in e3_flood_invoke e3_latest_only; do
    echo "=== $t (N=$n)" | tee -a "$LOG"
    N=$n cargo test --locked --test "$t" -- --nocapture 2>&1 | grep -E "^e[0-9]|panicked|test result" | tee -a "$LOG"
  done
done
if command -v Xvfb >/dev/null; then
  echo "=== example lifetime_winit (Xvfb)" | tee -a "$LOG"
  Xvfb :98 -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
  DISPLAY=:98 cargo run --locked --example lifetime_winit 2>&1 | grep -E "^lifetime_winit|panicked" | tee -a "$LOG"
  for m in "invoke 100000" "invoke 1000000" "latest 2" "latest 1000" "latest 100000"; do
    set -- $m
    for r in 1 2 3; do
      DISPLAY=:98 N=$2 cargo run --release --locked --example flood_winit -- $1 2>&1 | grep -E "^flood_winit|panicked" | tee -a "$LOG"
    done
  done
  kill $XP
fi
