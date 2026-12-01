#!/usr/bin/env bash
# 構成ごとにクリーンビルドし、サイズを記録する。
# 使い方: scripts/build.sh [出力 CSV]
# feature の構成ごとに target ディレクトリを分け、ビルドの前にその構成のプロファイルの出力を cargo clean で消す。
set -u
ROOT=$(cd "$(dirname "$0")/.." && pwd)
APP=$ROOT
OUT=${1:-$ROOT/results/build.csv}
LOG=$ROOT/results/logs; mkdir -p "$LOG"
cd "$APP" || exit 1

build() { # $1=名前 $2=feature $3=プロファイル
  local name=$1 feat=$2 prof=$3 tdir="target/$2" dir
  [ "$prof" = dev ] && dir=debug || dir=$prof
  # 前回のログは上書きせず、日時を付けて残す
  local old
  for old in "$LOG/$name.log" "$LOG/$name.clean.log"; do
    [ -f "$old" ] && mv "$old" "${old%.log}.$(date -r "$old" +%Y%m%dT%H%M%S).log"
  done
  # 前回の実行ファイルの写しは消す(ビルドに失敗したとき、古いものを動作確認しないため)
  rm -f "$ROOT/results/bin-$name"
  # クリーンビルドを保証する: この構成(feature × プロファイル)の出力を消してからビルドする。消せなければ中止
  if ! cargo clean --profile "$prof" --target-dir "$tdir" > "$LOG/$name.clean.log" 2>&1; then
    echo "cargo clean に失敗したため測定を中止します: $name(ログ: $LOG/$name.clean.log)" >&2
    exit 1
  fi
  local t0=$(date +%s.%N)
  if cargo build --locked --profile "$prof" --features "$feat" --target-dir "$tdir" > "$LOG/$name.log" 2>&1; then
    local t1=$(date +%s.%N) bin="$tdir/$dir/binary-size"
    local sec=$(echo "$t1 - $t0" | bc)
    read -r text data bss _ < <(size "$bin" | tail -1)
    local libs=$(ldd "$bin" | awk '{print $1}' | sort | tr '\n' ' ')
    echo "$name,$feat,$prof,ok,$sec,$(stat -c %s "$bin"),$text,$data,$bss,$libs" >> "$OUT"
    cp "$bin" "$ROOT/results/bin-$name" 2>/dev/null || true
  else
    echo "$name,$feat,$prof,FAILED,,,,,," >> "$OUT"
  fi
  echo "done: $name"
}

# 追加の 1 構成だけを CSV に追記する: ONLY="名前 feature プロファイル" scripts/build.sh
if [ -n "${ONLY:-}" ]; then
  [ -f "$OUT" ] || echo "config,feature,profile,status,build_sec,file_bytes,text,data,bss,ldd_libs" > "$OUT"
  build $ONLY; exit 0
fi
# 既にある結果は上書きせず、日時を付けて残す
[ -f "$OUT" ] && cp "$OUT" "${OUT%.csv}.$(date -r "$OUT" +%Y%m%dT%H%M%S).csv"
echo "config,feature,profile,status,build_sec,file_bytes,text,data,bss,ldd_libs" > "$OUT"
# ビルドの種類
build debug-default f-default dev
build release-default f-default release
# feature・バックエンド・レンダラー(release)
for f in f-default-no-a11y-tray f-winit-sw f-x11-sw f-wayland-sw f-kms-bare-sw f-kms-sw f-qt f-x11-femtovg f-x11-skia f-x11-skia-gl; do
  build "release-${f#f-}" "$f" release
done
# プロファイル(既定 feature と最小構成)
for f in f-default f-x11-sw; do
  for p in r-strip r-lto-thin r-lto-fat r-os r-oz r-cgu1 r-abort r-all; do
    build "${p#r-}-${f#f-}" "$f" "$p"
  done
done
# 組み合わせ(x11 + ソフトウェアレンダラーの最小構成)
for p in c-os-strip c-oz-strip c-fat-strip c-fat-oz-strip c-fat-oz-cgu1-strip c-all-unwind c-all-os; do
  build "${p#c-}-x11-sw" f-x11-sw "$p"
done
# 組み合わせ(既定の feature)
for p in c-oz-strip c-fat-strip c-all-unwind; do
  build "${p#c-}-default" f-default "$p"
done
# ほかの構成に全部入り(r-all)を適用
for f in f-kms-bare-sw f-kms-sw f-x11-femtovg; do
  build "all-${f#f-}" "$f" r-all
done
