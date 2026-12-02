# project-layout

`.slint` ファイルをフォルダに分け、`slint-project.json`(Slint 1.19.0 で追加されたプロジェクトファイル)で設定をまとめたサンプルです。

| パス | 役割 |
|---|---|
| `slint-project.json` | `edition`、`main`、`include-paths`、`library-paths`。`build.rs` が `slint_build::compile(".")` で読む |
| `ui/main.slint` | 入口。`AppWindow` のほか、エディションの違いを調べるための `NewProbeWindow`・`OldProbeWindow` を export |
| `ui/views/`、`ui/components/`、`ui/theme/` | 画面、部品(構造体も export)、色と余白の Global |
| `ui/shared/` | `include-paths` の動きを見せるためのディレクトリ(`views/home.slint` から `"section-title.slint"` で import)。**機能の説明用で、おすすめのフォルダ構成ではありません** |
| `ui/assets/` | 画像(`@image-url` は import 元の `.slint` ファイルが基準) |
| `libs/widgets/` | 自分のプロジェクトファイル(edition 1.19)を持つライブラリ。`widgets.slint` が export した `Card` だけが `@widgets` から見える(`helper.slint` は export していない) |
| `libs/legacy/` | エディションの違いを確かめるための edition 1.18 のライブラリ(検証用)。`ui/components/probe.slint` と同じ中身で、エディションだけが違う |
| `tests/edition.rs` | 同じ中身の部品が、エディション 1.19 と 1.18 で違う値になることを、表示なしで確かめる |
| `scripts/experiments.sh` | コピーを作って設定を壊し、エラーの出方を `results/experiments.log` に記録する(元のファイルは変更しない) |
| `scripts/viewer-check.sh` | `slint-viewer` でプロジェクトファイルの設定が効くかを確かめ、`results/viewer.log` と `images/viewer.png` を作る |

## このサンプルの位置づけ
小さなサンプルで、`slint-project.json` の各設定(`edition`、`main`、`include-paths`、`library-paths`)を一通り動かして確かめるためのものです。`ui/shared/` や `libs/legacy/` は、その機能を試すために置いています。実際のアプリのフォルダ構成の見本としてではなく、機能の検証用の構成として読んでください。Cargo のワークスペースや、Rust 側の UI との接続は入れていません。

## 使い方
```sh
# 必要なもの(Ubuntu の例): libfontconfig-dev(Slint の既定の構成で必要)
cargo build --locked
cargo test --locked                  # ディスプレイが無くても通る
cargo run --locked
scripts/experiments.sh               # 14 通りの壊し方(約 2 分。target-exp/ を作る)
FONT=/path/to/Some.ttf scripts/experiments.sh   # フォントの import の実験 3 通りを加える(フォントはリポジトリに入れない)
scripts/viewer-check.sh /path/to/slint-viewer   # Xvfb と xdotool 相当のツール(import)が要る
```

`i-slint-backend-testing` は Slint のテスト用の内部向けクレート(名前が `i-` で始まる)で、API の互換性が保証されているかは確かめていません。

## 結果の読み方
`results/experiments.log` の各実験(E0〜E16。E14〜E16 は `FONT` を指定したときだけ)の意味は、スクリプトの `try` の説明のとおりです。確かめたのは Slint 1.19.1、x86_64 の PC(Ubuntu 24.04、rustc 1.96.0)だけです。
