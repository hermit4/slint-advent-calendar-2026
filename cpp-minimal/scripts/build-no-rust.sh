#!/bin/bash
# PATH と HOME を絞った環境(PATH=/usr/bin:/bin、HOME は空の一時ディレクトリ)で、ビルド済みバイナリを使ってビルドし、別に実行する。
# これは「Rust がインストールされていない PC」ではなく、同じ PC で rustc、cargo、rustup が PATH から見つからない状態にした検証である。
# ソースは、最小例の 5 ファイルだけを新しい一時ディレクトリに写して使い、ビルドディレクトリも新しく作る(既存の成果物や CMakeCache.txt の影響を受けない)。
# どれかの段階が失敗したら、その時点で「失敗」と記録して、終了コード 1 で止める(成功とは扱わない)。ネットワークが要る。記録: results/build-no-rust.log
# 環境変数: SLINT_URL でビルド済みバイナリの取得先を変えられる(失敗時の動作の確認用)。
set -u -o pipefail
cd "$(dirname "$0")/.."
SRC_ROOT=$PWD
LOG=${LOG:-results/build-no-rust.log}
T=$(mktemp -d)           # 作業用(取得物、ソースの写し、ビルドディレクトリ)
H=$T/home; mkdir -p "$H" # 空の HOME
SRC=$T/src; B=$T/build; mkdir -p "$SRC/ui" "$SRC/src"
URL=${SLINT_URL:-https://github.com/slint-ui/slint/releases/download/v1.19.1/Slint-cpp-1.19.1-Linux-x86_64.tar.gz}
CLEAN() { env -i PATH=/usr/bin:/bin HOME="$H" LANG=C.UTF-8 "$@"; }
SAN() { sed "s#$SRC_ROOT#<sample>#g; s#$T#<work>#g; s#$HOME#~#g"; }
FAIL() { echo "結果: 失敗($1)。以降の段階は実行しない"; exit 1; }
main() {
  echo "# $(date -u +%Y-%m-%dT%H:%MZ) $(uname -srm)(コンテナは使わず、PATH と HOME を絞った同じ PC の環境)"
  echo "== 環境の確認"
  echo "PATH から検出されるか: rustc: $(CLEAN bash -c 'command -v rustc || echo 検出されない')  cargo: $(CLEAN bash -c 'command -v cargo || echo 検出されない')  rustup: $(CLEAN bash -c 'command -v rustup || echo 検出されない')"
  echo "HOME の下に .cargo があるか(HOME は空): $(CLEAN bash -c 'ls -d "$HOME/.cargo" 2>/dev/null || echo ない')"
  echo "cmake: $(CLEAN cmake --version | head -1)  g++: $(CLEAN g++ --version | head -1)"
  cp CMakeLists.txt slint-project.json "$SRC"/; cp ui/main.slint "$SRC/ui/"; cp src/main.cpp "$SRC/src/"
  echo "ソース: 最小例の 5 ファイルだけを新しいディレクトリに写した($(cd "$SRC" && find . -type f | sort | tr '\n' ' '))"
  echo "== 取得と展開"
  CLEAN curl -fsSL -o "$T/slint-cpp.tar.gz" "$URL" || FAIL "取得"
  mkdir -p "$T/ex" && tar xzf "$T/slint-cpp.tar.gz" -C "$T/ex" || FAIL "展開"
  P="$T/ex/Slint-cpp-1.19.1-Linux-x86_64"; [ -d "$P" ] || FAIL "展開先が見つからない"
  echo "取得と展開: 成功"
  echo "== configure(find_package(Slint 1.19.1 EXACT) で見つかるか)"
  CLEAN cmake -S "$SRC" -B "$B" -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH="$P" > "$T/configure.out" 2>&1 || { tail -5 "$T/configure.out"; FAIL "configure"; }
  grep -E "FetchContent で取得" "$T/configure.out" && FAIL "find_package で見つからず、FetchContent に切り替わった"
  echo "configure: 成功。Slint_DIR=$(grep '^Slint_DIR' "$B/CMakeCache.txt")"
  echo "== ビルド(.slint から C++ を生成し、コンパイルしてリンクする)"
  CLEAN cmake --build "$B" > "$T/build.out" 2>&1 || { tail -5 "$T/build.out"; FAIL "ビルド"; }
  [ -f "$B/main.h" ] && [ -f "$B/slint_generated_main_1.cpp" ] && [ -x "$B/cpp_minimal" ] || FAIL "生成物か実行ファイルが無い"
  echo "ビルド: 成功(生成物 main.h、slint_generated_main_1.cpp。ビルドログの中の cargo、rustc の件数: $(grep -c -E 'cargo|rustc' "$T/build.out"))"
  echo "== 実行(Xvfb 上で 3 秒起動し続けるか。共有ライブラリの探索: ビルドディレクトリの RPATH)"
  echo "ldd で見つからない共有ライブラリ: $(CLEAN ldd "$B/cpp_minimal" | grep -c 'not found') 件"
  Xvfb :92 -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
  CLEAN env DISPLAY=:92 timeout 3 "$B/cpp_minimal" > "$T/run.out" 2>&1; RC=$?
  kill $XP
  grep -v "libEGL warning" "$T/run.out" | head -3
  if [ $RC -eq 124 ]; then echo "実行: 成功(3 秒たっても終了せず timeout で止めた = 起動し続けた。終了コード 124)"; else echo "実行: 失敗(終了コード $RC)"; exit 1; fi
}
main 2>&1 | SAN | tee "$LOG"
RC=${PIPESTATUS[0]}
rm -rf "$T"
exit $RC
