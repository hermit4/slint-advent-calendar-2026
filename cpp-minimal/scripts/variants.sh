#!/bin/bash
# slint_target_sources の渡し方(ファイル / ディレクトリ / プロジェクトファイル)、NAMESPACE、COMPILATION_UNITS で、
# 何が生成されるかを確かめる。ビルド済みバイナリを使う(PREFIX にその場所を渡す)ので、ネットワークは使わない。
# 使い方: PREFIX=<ビルド済みバイナリの展開先> scripts/variants.sh   記録: results/variants.log
set -u
cd "$(dirname "$0")/.."
: "${PREFIX:?PREFIX を指定してください}"
LOG=results/variants.log; : > "$LOG"
try() { # ラベル  slint_target_sources の引数  [プロジェクトファイルを消すなら nopj]
  local label="$1" args="$2" nopj="${3:-}"
  local W; W=$(mktemp -d); cp -r slint-project.json ui src "$W"/
  [ "$nopj" = nopj ] && rm "$W/slint-project.json"
  cat > "$W/CMakeLists.txt" <<CM
cmake_minimum_required(VERSION 3.21)
project(v LANGUAGES CXX)
find_package(Slint 1.19 REQUIRED)
add_executable(v src/main.cpp)
target_link_libraries(v PRIVATE Slint::Slint)
slint_target_sources(v $args)
CM
  {
    echo "=== $label: slint_target_sources(v $args)"
    (cd "$W" && cmake -S . -B b -G Ninja -DCMAKE_PREFIX_PATH="$PREFIX" 2>&1 | grep -E "Error|error|CMake Error" -A2 | head -4)
    local S; S=$(date +%s.%N)
    (cd "$W" && cmake --build b 2>&1 | grep -E "error|Error" | head -3)
    echo "生成物: $(cd "$W/b" 2>/dev/null && ls *.h slint_generated_* 2>/dev/null | tr '\n' ' ')"
    echo "名前空間 ui の宣言: $(grep -c 'namespace ui' "$W/b/main.h" 2>/dev/null)  ビルド: $(echo "$(date +%s.%N) - $S" | bc | cut -c1-4) 秒"
  } 2>&1 | sed "s#$W#<work>#g; s#$PREFIX#<prefix>#g; s#$HOME#~#g" | tee -a "$LOG"
  rm -rf "$W"
}
# 同じ .slint を、同じディレクトリの 2 つのターゲットに渡す(生成先が同じになる)
try2() {
  local W; W=$(mktemp -d); cp -r slint-project.json ui src "$W"/
  cat > "$W/CMakeLists.txt" <<CM
cmake_minimum_required(VERSION 3.21)
project(v LANGUAGES CXX)
find_package(Slint 1.19 REQUIRED)
add_executable(v1 src/main.cpp)
target_link_libraries(v1 PRIVATE Slint::Slint)
slint_target_sources(v1 ui/main.slint)
add_executable(v2 src/main.cpp)
target_link_libraries(v2 PRIVATE Slint::Slint)
slint_target_sources(v2 ui/main.slint)
CM
  {
    echo "=== 同じ .slint を、同じディレクトリの 2 つのターゲットに渡す"
    (cd "$W" && cmake -S . -B b -G Ninja -DCMAKE_PREFIX_PATH="$PREFIX" 2>&1 | grep -E "CMake Error" -A6 | head -8)
  } 2>&1 | sed "s#$W#<work>#g; s#$PREFIX#<prefix>#g; s#$HOME#~#g" | tee -a "$LOG"
  rm -rf "$W"
}
try "ファイルを渡す" "ui/main.slint"
try "ディレクトリを渡す(slint-project.json あり)" "."
try "プロジェクトファイルを渡す" "slint-project.json"
try "ディレクトリを渡す(slint-project.json なし)" "." nopj
try "NAMESPACE ui" "ui/main.slint NAMESPACE ui"
try "COMPILATION_UNITS 4" "ui/main.slint COMPILATION_UNITS 4"
try2
