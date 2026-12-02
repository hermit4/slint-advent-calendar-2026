#!/bin/bash
# ビルド済みバイナリ(Linux x86-64)を release から取得し、CMAKE_PREFIX_PATH で指してビルドする。ネットワークが要る。
# 取得先は一時ディレクトリ(既定は mktemp)。記録: results/build-prebuilt.log
set -u
cd "$(dirname "$0")/.."
LOG=results/build-prebuilt.log
W=${WORK_DIR:-$(mktemp -d)}
B=${BUILD_DIR:-build-prebuilt}
URL=https://github.com/slint-ui/slint/releases/download/v1.19.1/Slint-cpp-1.19.1-Linux-x86_64.tar.gz
{
  echo "# $(date -u +%Y-%m-%dT%H:%MZ) $(cmake --version | head -1) $(g++ --version | head -1) $(ninja --version)"
  S=$(date +%s); curl -sL -o "$W/slint-cpp.tar.gz" "$URL"; echo "download: $(( $(date +%s) - S )) 秒, $(stat -c %s "$W/slint-cpp.tar.gz") バイト"
  mkdir -p "$W/ex"; tar xzf "$W/slint-cpp.tar.gz" -C "$W/ex"
  S=$(date +%s); cmake -S . -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$W/ex/Slint-cpp-1.19.1-Linux-x86_64" 2>&1 | grep -E "Slint|Configuring|error" ; echo "configure: $(( $(date +%s) - S )) 秒"
  S=$(date +%s); cmake --build "$B" 2>&1 | tail -2; echo "build: $(( $(date +%s) - S )) 秒"
  ls -la "$B/cpp_minimal" | awk '{print "実行ファイルのサイズ: "$5" バイト"}'
  echo "Rust(rustc)を使ったか: ビルドの中で cargo は呼ばれない(プレビルドのため。ログで確認: $(grep -c cargo "$B/build.ninja") 件)"
} 2>&1 | sed "s#$PWD#<sample>#g; s#$W#<work>#g; s#$HOME#~#g" | tee "$LOG"
