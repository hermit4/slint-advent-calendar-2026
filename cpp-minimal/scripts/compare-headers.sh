#!/bin/bash
# FetchContent 版とビルド済みバイナリ版で、生成された main.h と slint_generated_main_1.cpp が同一かを比べる。
# 先に build-fetch と build-prebuilt を作っておく。記録: results/compare-headers.log
set -u
cd "$(dirname "$0")/.."
LOG=results/compare-headers.log
{
  for f in main.h slint_generated_main_1.cpp; do
    echo "$f: 行数 fetch=$(wc -l < build-fetch/$f) prebuilt=$(wc -l < build-prebuilt/$f)"
    if diff -q build-fetch/$f build-prebuilt/$f >/dev/null; then echo "  diff: 同一"; else echo "  diff: 差あり(下は先頭 6 行)"; diff build-fetch/$f build-prebuilt/$f | head -6; fi
  done
} 2>&1 | sed "s#$PWD#<sample>#g; s#$HOME#~#g" | tee "$LOG"
