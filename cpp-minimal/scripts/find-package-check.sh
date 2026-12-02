#!/bin/bash
# find_package の書き方で、インストール済みの Slint(ビルド済みバイナリ)が見つかるかを確かめる(configure のみ)。
# 使い方: PREFIX=<ビルド済みバイナリの展開先> scripts/find-package-check.sh   記録: results/find-package.log
set -u
cd "$(dirname "$0")/.."
: "${PREFIX:?PREFIX を指定してください}"
LOG=results/find-package.log; : > "$LOG"
for req in "1.19" "1.19.1" "1.19.1 EXACT" "1.19.2 EXACT" "1.20" "2.0"; do
  W=$(mktemp -d)
  cat > "$W/CMakeLists.txt" <<CM
cmake_minimum_required(VERSION 3.21)
project(v LANGUAGES NONE)
find_package(Slint $req QUIET)
if (Slint_FOUND)
  message(STATUS "RESULT: 見つかった(Slint_VERSION=\${Slint_VERSION})")
else()
  message(STATUS "RESULT: 見つからない")
endif()
CM
  echo "find_package(Slint $req QUIET): $(cmake -S "$W" -B "$W/b" -DCMAKE_PREFIX_PATH="$PREFIX" 2>&1 | grep RESULT | sed 's/.*RESULT: //')" | tee -a "$LOG"
  rm -rf "$W"
done
