#!/bin/bash
# Rust(rustc、cargo、rustup)が PATH に無い環境で、ビルド済みバイナリを使ってビルドし、別に実行する。
# 環境の作り方: env -i で環境変数を捨て、PATH を /usr/bin:/bin だけにし、HOME を空の一時ディレクトリにする(~/.cargo を見せない)。
# ビルドの成功と、実行の成功は、別々に記録する。ネットワークが要る(ビルド済みバイナリの取得)。記録: results/build-no-rust.log
set -u
cd "$(dirname "$0")/.."
LOG=results/build-no-rust.log
W=${WORK_DIR:-$(mktemp -d)}
H=$(mktemp -d)          # 空の HOME
B=build-no-rust
URL=https://github.com/slint-ui/slint/releases/download/v1.19.1/Slint-cpp-1.19.1-Linux-x86_64.tar.gz
CLEAN() { env -i PATH=/usr/bin:/bin HOME="$H" LANG=C.UTF-8 "$@"; }
{
  echo "# $(date -u +%Y-%m-%dT%H:%MZ) $(uname -srm)(Docker などは使わず、PATH と HOME を絞った同じ PC の環境)"
  echo "== 環境の確認"
  echo "rustc: $(CLEAN bash -c 'command -v rustc || echo なし')  cargo: $(CLEAN bash -c 'command -v cargo || echo なし')  rustup: $(CLEAN bash -c 'command -v rustup || echo なし')"
  echo "ディレクトリ ~/.cargo の有無(HOME は空): $(CLEAN bash -c 'ls -d "$HOME/.cargo" 2>/dev/null || echo なし')"
  echo "cmake: $(CLEAN cmake --version | head -1)  g++: $(CLEAN g++ --version | head -1)"
  echo "== 取得と展開"
  CLEAN curl -sL -o "$W/slint-cpp.tar.gz" "$URL" && mkdir -p "$W/ex" && tar xzf "$W/slint-cpp.tar.gz" -C "$W/ex" && echo "取得と展開: 成功"
  P="$W/ex/Slint-cpp-1.19.1-Linux-x86_64"
  echo "== configure(find_package(Slint 1.19.1 EXACT) で見つかるか)"
  CLEAN cmake -S . -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$P" 2>&1 | grep -E "Slint|FetchContent|Configuring|Error" 
  echo "Slint_DIR: $(grep '^Slint_DIR' "$B/CMakeCache.txt" | sed "s#$P#<prefix>#")"
  echo "== ビルド(.slint から C++ を生成し、コンパイルしてリンクする)"
  if CLEAN cmake --build "$B" > "$H/build.out" 2>&1; then echo "ビルド: 成功"; else echo "ビルド: 失敗"; tail -5 "$H/build.out"; fi
  echo "生成物: $(ls "$B"/main.h "$B"/slint_generated_main_1.cpp 2>/dev/null | xargs -n1 basename | tr '\n' ' ')"
  echo "ビルドログの中の cargo / rustc の件数: $(grep -c -E 'cargo|rustc' "$H/build.out")"
  echo "== 実行(Xvfb 上で 3 秒起動し続けるか。ライブラリの探索: ビルドディレクトリの RPATH)"
  echo "ldd で見つからない共有ライブラリ: $(CLEAN ldd "$B/cpp_minimal" | grep -c 'not found') 件"
  Xvfb :92 -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
  CLEAN env DISPLAY=:92 timeout 3 "./$B/cpp_minimal" > "$H/run.out" 2>&1; RC=$?
  echo "実行: 終了コード $RC(124 は、3 秒たっても終了せず timeout で止めた = 起動し続けた)"
  grep -v "libEGL warning" "$H/run.out" | head -3
  kill $XP
} 2>&1 | sed "s#$PWD#<sample>#g; s#$W#<work>#g; s#$H#<home>#g; s#$HOME#~#g" | tee "$LOG"
