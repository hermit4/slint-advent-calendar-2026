#!/bin/bash
# slint-project.json まわりの挙動を、コピーを作って壊しながら確かめる。
# 元のファイルは変更しない。結果は results/experiments.log に残す。
# 使い方: scripts/experiments.sh
#   FONT=/path/to/Some.ttf scripts/experiments.sh   (フォントの import の実験 E14〜E16 も行う。フォントはリポジトリに入れず、実験用のコピーにだけ置く)
set -u
cd "$(dirname "$0")/.."
ROOT=$PWD
WORK=$(mktemp -d)
LOG=$ROOT/results/experiments.log
: > "$LOG"
say() { echo "$*" | tee -a "$LOG"; }
# ログにローカルのパスを残さない
trap 'sed -i -E "s#$WORK/p#<work>#g; s#$ROOT#<project>#g" "$LOG"' EXIT

# コピーで cargo build する(target は共有して再コンパイルを減らす)
try() { # 名前 変更用のコマンド
    local name=$1; shift
    rm -rf "$WORK/p"; mkdir "$WORK/p"
    tar -C "$ROOT" --exclude=target --exclude=results -cf - . | tar -C "$WORK/p" -xf -
    # コピーした直後の更新日時を新しくして、前の実験の結果を cargo が再利用しないようにする
    ( cd "$WORK/p" && eval "$@" && find . -type f -exec touch {} + )
    say "=== $name"
    ( cd "$WORK/p" && CARGO_TARGET_DIR="$ROOT/target-exp" cargo build --locked >"$WORK/out.txt" 2>&1; echo "$?" >"$WORK/status.txt" )
    grep -v -E "^\s+(Compiling|Finished|Downloaded|Downloading)|^Caused by|process didn't exit|^$|RUST_BACKTRACE" "$WORK/out.txt" | head -${LINES_MAX:-14} | tee -a "$LOG"
    say "(cargo build の終了コード: $(cat "$WORK/status.txt"))"
}

try "E0 そのまま" "true"
try "E1 edition を消す" "sed -i '/\"edition\"/d' slint-project.json"
try "E2 edition を数値で書く" "sed -i 's/\"edition\": \"1.19\"/\"edition\": 1.19/' slint-project.json"
try "E3 edition を 1.17(最古の 1.18 より古い)に" "sed -i 's/\"edition\": \"1.19\"/\"edition\": \"1.17\"/' slint-project.json"
try "E4 edition を 1.20(使っている Slint より新しい)に" "sed -i 's/\"edition\": \"1.19\"/\"edition\": \"1.20\"/' slint-project.json"
try "E5 main を消す" "sed -i '/\"main\"/d' slint-project.json"
try "E6 build.rs で compile(\"ui/main.slint\")(プロジェクトファイルを渡さない)" "sed -i 's#compile(\".\")#compile(\"ui/main.slint\")#' build.rs"
try "E7 include-paths を消す" "sed -i '/include-paths/d' slint-project.json"
try "E8 @widgets/card.slint を import(ライブラリの main に無いファイルを指定)" "sed -i 's#from \"@widgets\"#from \"@widgets/card.slint\"#' ui/views/home.slint"
try "E9 @widgets の main が export していないものを import" "sed -i 's#import { Card } from \"@widgets\";#import { Card, Helper } from \"@widgets\";#' ui/views/home.slint"
try "E10 library-paths の widgets を消す" "sed -i '/\"widgets\":/d' slint-project.json"
try "E11 同名ファイルを ui/views/ にも置く。中身は SectionTitle を export しない(相対のほうが選ばれるなら、ビルドが失敗する)" "printf 'export component Other inherits Text { }\n' > ui/views/section-title.slint"
try "E12 画像のパスを main.slint の基準だと思って書く(ui/assets/ ではなく assets/)" "sed -i 's#\"../assets/mark.png\"#\"assets/mark.png\"#' ui/views/home.slint"
try "E13 存在しないフォントを相対パスで import(エラーに出るパスが基準を示す)" "sed -i '1i import \"../assets/NoSuch.ttf\";' ui/views/home.slint"
if [ -n "${FONT:-}" ]; then
    try "E14 フォントを ui/views/ から相対パスで import(../assets/Font.ttf)" "cp \"$FONT\" ui/assets/Font.ttf && sed -i '1i import \"../assets/Font.ttf\";' ui/views/home.slint"
    try "E15 同じフォントを assets/Font.ttf として ui/views/ から import(ui/views/assets/ は無い)" "cp \"$FONT\" ui/assets/Font.ttf && sed -i '1i import \"assets/Font.ttf\";' ui/views/home.slint"
    try "E16 同じフォントを assets/Font.ttf として ui/main.slint から import(ui/assets/ がある)" "cp \"$FONT\" ui/assets/Font.ttf && sed -i '1i import \"assets/Font.ttf\";' ui/main.slint"
else
    say "(FONT が未指定のため、フォントの実験 E14〜E16 は行っていない)"
fi
say "=== 終了"
rm -rf "$WORK"
