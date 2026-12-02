#!/bin/bash
# C++ のスレッドの確認(Xvfb、ビルド済みバイナリ版)。PREFIX にビルド済みバイナリの場所を渡す。記録: results/threads.log
set -u
cd "$(dirname "$0")/.."
: "${PREFIX:?PREFIX を指定してください}"
B=${BUILD_DIR:-build-prebuilt}
cmake -S . -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCPP_MINIMAL_EXTRAS=ON -DCMAKE_PREFIX_PATH="$PREFIX" >/dev/null && cmake --build "$B" 2>&1 | grep -E "error" ; 
Xvfb :91 -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
LOG=results/threads.log; : > "$LOG"
echo "# $(date -u +%Y-%m-%dT%H:%MZ) Slint 1.19.1(ビルド済みバイナリ)、Xvfb、リリースビルド、ウォームアップ 1 秒、測定 2 秒" | tee -a "$LOG"
for m in idle ui-block worker worker-blocking ui-deadlock update-check blocking-readback join-safe close-early-default close-early-rununtilquit join-deadlock; do
  for r in 1 2 3; do DISPLAY=:91 timeout 20 "./$B/threads/thread_demo" $m 2>&1 | grep -v "libEGL warning" | tee -a "$LOG"; done
done
for m in strong weak; do DISPLAY=:91 timeout 20 "./$B/cycle/cycle_demo" $m 2>&1 | grep -v "libEGL warning" | tee -a "$LOG"; done
DISPLAY=:91 timeout 20 "./$B/worker/worker_example" 2>&1 | grep -v "libEGL warning" | tee -a "$LOG"
kill $XP
