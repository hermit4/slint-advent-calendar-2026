#!/bin/bash
# winit(Xvfb、リリースビルド、ウィンドウ表示)での測定。各条件を REPEAT 回(既定 3)実行して results/bench.log に記録し、
# scripts/summarize.py で results/bench-summary.md を作る。所要時間は 10〜15 分。
set -u
cd "$(dirname "$0")/.."
REPEAT=${REPEAT:-3}
LOG=results/bench.log
DISP=:97
cargo build --release --locked --example bench_winit 2>&1 | tail -1
Xvfb $DISP -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
BIN=./target/release/examples/bench_winit
{
  echo "# 日時: $(date -u +%Y-%m-%dT%H:%MZ)  Slint 1.19.1  $(rustc --version)  $(uname -srm)  nproc=$(nproc)"
  echo "# CPU: $(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ //')"
  echo "# Xvfb  リリースビルド、ウィンドウ表示、測定用 Timer 10ms、ウォームアップは WARM 秒(既定 1)"
} > "$LOG"
run() { # 名前(ラベル) 環境変数... -- モード 頻度
  local label="$1"; shift
  local envs=(); while [ "$1" != "--" ]; do envs+=("$1"); shift; done; shift
  for r in $(seq "$REPEAT"); do
    echo "$label run=$r $(env DISPLAY=$DISP "${envs[@]}" $BIN "$@")" | tee -a "$LOG"
  done
}
# T01: Timer の最大の間隔の原因の切り分け(ワーカーなし)。ウォームアップの有無と、レンダラー(femtovg / software)
for backend in default winit-software; do
  for warm in 0 1; do
    for stage in idle stage1 stage2 stage3; do
      run "T01 backend=$backend warm=$warm" SLINT_BACKEND_X=$backend WARM=$warm $( [ $backend != default ] && echo SLINT_BACKEND=$backend ) -- $stage 0
    done
  done
done
# T02/T03: 送信頻度ごとの比較(ウォームアップ 1 秒、測定 3 秒)
for hz in 100 1000 10000 0; do
  run "T02 hz=$hz" WARM=1 D=3 -- invoke $hz
  run "T02 hz=$hz" WARM=1 D=3 -- latest $hz
done
# T04/T05: ブロッキング(UI のコールバック、ワーカー、async)
for m in idle ui-block worker-block async-await async-block; do
  run "T04T05" WARM=1 -- $m 0
done
kill $XP
python3 -I scripts/summarize.py
