#!/bin/bash
# slint-viewer(1.19.1)で、プロジェクトファイルの設定が効くかを確かめる。
# 使い方: scripts/viewer-check.sh <slint-viewer のパス>(Xvfb :95 を使う)。結果は results/viewer.log と images/viewer.png。
set -u
cd "$(dirname "$0")/.."
V=${1:?slint-viewer のパスを指定してください}
LOG=results/viewer.log; : > "$LOG"
Xvfb :95 -screen 0 640x480x24 >/dev/null 2>&1 &
XPID=$!; sleep 1
for args in "--component AppWindow slint-project.json" "--component AppWindow ui/main.slint" "--component AppWindow --project-root . ui/main.slint"; do
    echo "### slint-viewer $args" | tee -a "$LOG"
    DISPLAY=:95 timeout 4 "$V" $args 2>&1 | grep -v -E "WARN|^$" | head -6 | tee -a "$LOG"
    echo "(終了コード: ${PIPESTATUS[0]}。124 は 4 秒後に timeout で止めた = 表示できていた、255 はエラー終了)" | tee -a "$LOG"
done
sed -i "s#$PWD#<project>#g" "$LOG"
DISPLAY=:95 "$V" --component AppWindow slint-project.json >/dev/null 2>&1 &
PID=$!; sleep 3
DISPLAY=:95 import -window root -crop 320x260+0+0 images/viewer.png
kill $PID $XPID
