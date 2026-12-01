#!/usr/bin/env bash
# ビルドした実行ファイルを Xvfb 上で起動し、表示と操作を確かめる。
# 1. 起動してウィンドウが出るのを待つ  2. 画面を撮る  3. 「+1」を 3 回押す  4. もう一度撮る
# 5. 実行中に読み込まれた共有ライブラリ(/proc/<pid>/maps)を記録する
# 使い方: scripts/runcheck.sh <名前>...   (results/bin-<名前> を使う)
set -u
ROOT=$(cd "$(dirname "$0")/.." && pwd)
RAW=$ROOT/results
mkdir -p "$RAW/shots" "$RAW/maps" "$RAW/logs"
DISP=:97
Xvfb $DISP -screen 0 640x480x24 >/dev/null 2>&1 &
XPID=$!
trap 'kill $XPID 2>/dev/null' EXIT
sleep 1
for name in "$@"; do
  bin=$RAW/bin-$name
  DISPLAY=$DISP "$bin" > "$RAW/logs/run-$name.log" 2>&1 &
  pid=$!
  wid=""
  for _ in $(seq 1 50); do
    wid=$(DISPLAY=$DISP xdotool search --name '^binary-size$' 2>/dev/null | head -1)
    [ -n "$wid" ] && break
    sleep 0.2
  done
  if [ -z "$wid" ] || ! kill -0 $pid 2>/dev/null; then
    echo "$name: ウィンドウが出なかった(ログ: logs/run-$name.log)"
    kill $pid 2>/dev/null; wait $pid 2>/dev/null; continue
  fi
  sleep 1.5
  DISPLAY=$DISP import -window root "$RAW/shots/$name-1-start.png"
  eval "$(DISPLAY=$DISP xdotool getwindowgeometry --shell "$wid")"
  # 「+1」ボタンはウィンドウの左半分、高さの中ほど(ui/app.slint のレイアウト)
  bx=$((X + WIDTH / 4)); by=$((Y + HEIGHT / 2))
  for _ in 1 2 3; do
    DISPLAY=$DISP xdotool mousemove $bx $by click 1; sleep 0.3
  done
  sleep 0.8
  DISPLAY=$DISP import -window root "$RAW/shots/$name-2-after3clicks.png"
  grep -o '/[^ ]*\.so[^ ]*' /proc/$pid/maps | sort -u > "$RAW/maps/$name.txt"
  kill $pid 2>/dev/null; wait $pid 2>/dev/null
  echo "$name: ok (window ${WIDTH}x${HEIGHT}, 共有ライブラリ $(wc -l < "$RAW/maps/$name.txt") 個)"
done
