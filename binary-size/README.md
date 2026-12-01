# binary-size

Slint 1.19.1 の Rust アプリで、Slint の feature・バックエンド・レンダラーと、Cargo のプロファイル(strip、LTO、opt-level、codegen-units、panic)によって、実行ファイルのサイズがどう変わるかを比べるためのサンプルと測定結果です。

Qiita の記事「Slint アプリはどこまで小さくできる？ ― Cargo feature・LTO・strip によるバイナリサイズの比較」([Slint Advent Calendar 2026](https://qiita.com/advent-calendar/2026/slint) の 4 日目)で使いました。

## 前提
- 測定は x86_64 の PC(Ubuntu 24.04.5、rustc 1.96.0)で行いました。組込み機器のターゲットで同じ値になるとは限りません。詳しくは `results/environment.txt` を見てください。
- サイズはツールチェーンや依存クレートの版で変わります。依存は `Cargo.lock` で固定しています。
- 実行ファイルにはソースのパスやパッケージ名などが入るので、置き場所が違うだけでも数十バイト変わります。

## 中身
| パス | 内容 |
|---|---|
| `ui/app.slint`、`src/main.rs`、`build.rs` | 測定に使ったカウンターアプリ(すべての構成で同じ) |
| `Cargo.toml` | 構成ごとの feature(`f-*`)とプロファイル(`r-*`、`c-*`) |
| `scripts/build.sh` | 全構成をクリーンビルドし、サイズを `results/build.csv` に記録する |
| `scripts/runcheck.sh` | Xvfb 上で起動し、スクリーンショットを撮り、「+1」を 3 回押し、読み込んだ共有ライブラリを記録する |
| `scripts/report.py` | `results/build.csv` から比較表 `results/report.md` を作る |
| `scripts/charts.py` | `results/build.csv` から横棒グラフ(`images/size-by-*.svg` と、inkscape で変換した `.png`)を作る |
| `images/` | 記事に載せた画像(グラフ、日本語表示の比較) |
| `results/` | 測定結果。スクリプトが作るもの: `build.csv`(build.sh)、`report.md`(report.py)、`maps/`(runcheck.sh)、`runcheck.log`(runcheck.sh の出力を保存)。手作業で取ったもの: `sections.txt`(`readelf -SW` と関数シンボルの数)、`link-args-*.txt`(リンクのコマンド)、`environment.txt`(環境)。`sections.txt` と `link-args-*.txt` は、ファイルの先頭に取得のコマンドを書いている |

## 必要なもの(測定した環境は Ubuntu 24.04)
- Rust 1.95 以上(Slint 1.19 の MSRV。測定は rustc 1.96.0)。
- すべての構成: `libfontconfig-dev`(Slint のドキュメントでは、フォントの扱いにすべての構成で必要とされている)と `pkg-config`。
- LinuxKMS + libinput(`f-kms-sw`): `libinput-dev`、`libudev-dev`、`libxkbcommon-dev`(`libinput-dev` が無いとリンクで失敗することを確認した)。
- Qt バックエンド(`f-qt`): Qt 5.15 以上(`qtbase5-dev` など。測定は Qt 5.15.13)。
- Skia(`f-x11-skia*`): ビルド時に Skia のビルド済みバイナリを GitHub からダウンロードする(ネットワークが必要)。
- スクリプト: `bc`、`binutils`(`size`、`readelf`)。動作確認には `xvfb`、`xdotool`、`imagemagick`。グラフには `inkscape`。

上は測定した環境に入っていたものと、ドキュメントやビルドの失敗で必要と分かったものです。最小限の組み合わせを一つずつ確かめたわけではありません。

## 使い方
```sh
# 1 つの構成をビルドして実行する
cargo run --release --locked --features f-x11-sw

# 全構成を測る(構成ごとに target/ を分け、各ビルドの前にその構成の出力を cargo clean で消す。clean に失敗したら中止する。
# ディスクを数十 GB 使い、時間もかかります。既にある results/build.csv は日時を付けて残してから作り直します)
scripts/build.sh

# 1 つの構成だけを測って追記する
ONLY="release-x11-sw f-x11-sw release" scripts/build.sh

# 動作確認(xvfb、xdotool、ImageMagick が必要)
scripts/runcheck.sh release-x11-sw | tee results/runcheck.log
python3 scripts/report.py
python3 scripts/charts.py
```

`default-features = false` にするときは、`compat-1-18` の feature が必須です(Slint 1.19.1 の `api/rs/slint/lib.rs`)。

## 備考
- 動作確認のスクリプトは、起動・撮影・「+1」を 3 回押す操作を自動で行いますが、「Count: 3」になったかは自動では判定しません。スクリーンショット(`results/shots/` に保存。リポジトリには入れていない)を目で見て確かめました。
- `images/ja-x11-sw-parley-disabled.png` は、日本語版のソフトウェアレンダラーの構成を環境変数 `SLINT_SOFTWARE_RENDERER_PARLEY_DISABLED=1` で起動したときの画面です(操作前)。
- Wayland と LinuxKMS の構成は、測定した環境では起動できないため、ビルドだけを確かめています。
- 記事中の日本語表示の比較(`images/ja-render-compare.png`。左: FemtoVG、右: ソフトウェアレンダラー。Xvfb 上で撮影)は、`ui/app.slint` のラベルを日本語に書き換えてビルドしたものです(書き換えたソースはこのリポジトリには入れていません)。

## ライセンス
このディレクトリのコード・スクリプト・データは、リポジトリの `LICENSE`(MIT)に従います。依存している Slint 本体は別のライセンス(GPLv3、Royalty-free、商用から選択)で、MIT ではありません。ビルドした実行ファイルを配布する場合は、[Slint のライセンス](https://github.com/slint-ui/slint/blob/v1.19.1/LICENSE.md)に従ってください。
