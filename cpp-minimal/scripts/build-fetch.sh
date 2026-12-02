#!/bin/bash
# FetchContent(v1.19.1)でビルドし、所要時間を results/build-fetch.log に記録する。ネットワークが要る。
set -u
cd "$(dirname "$0")/.."
LOG=results/build-fetch.log
B=${BUILD_DIR:-build-fetch}
{
  echo "# $(date -u +%Y-%m-%dT%H:%MZ) $(cmake --version | head -1) $(g++ --version | head -1) $(rustc --version) $(ninja --version)"
  S=$(date +%s); cmake -S . -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release 2>&1 | tail -3; echo "configure: $(( $(date +%s) - S )) 秒"
  S=$(date +%s); cmake --build "$B" 2>&1 | tail -3; echo "build: $(( $(date +%s) - S )) 秒"
  ls -la "$B/cpp_minimal" | awk '{print "実行ファイルのサイズ: "$5" バイト"}'
} 2>&1 | sed "s#$PWD#<sample>#g; s#$HOME#~#g" | tee "$LOG"
