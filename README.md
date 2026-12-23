# slint-advent-calendar-2026

[Slint Advent Calendar 2026](https://qiita.com/advent-calendar/2026/slint) の hermit4 の記事で使ったサンプルと画像です。

## 記事とディレクトリ
| 日 | 記事 | ディレクトリ |
|---|---|---|
| 4 日目 | Slint アプリはどこまで小さくできる？ ― Cargo feature・LTO・strip によるバイナリサイズの比較 | `binary-size/` |
| 6 日目 | (公開前。タイトルは公開時に記載) | `architecture/` |
| 8 日目 | (公開前。タイトルは公開時に記載) | `project-layout/` |
| 未定 | (公開前。タイトルは公開時に記載) | `ai-plugin/` |
| 未定 | (公開前。タイトルは公開時に記載) | `python-pyside/` |
| 23 日目 | (公開前。タイトルは公開時に記載) | `opengl-tree/` |
| (記事なし) | 2024 年のアナログ時計(Slint-Python)を最新の Slint で作り直したサンプル | `python-clock/` |

記事に載せた画像と測定結果は、それぞれのディレクトリの中(`images/`、`results/`)に置いています。

## 前提
- Slint 1.19.1(依存は各サンプルの `Cargo.lock` で固定)、Rust 1.95 以上。動作は x86_64 の PC(Ubuntu 24.04、rustc 1.96.0)で確かめました。
- 各サンプルのビルド・実行の方法は、それぞれのディレクトリの README を見てください。

## ライセンス
このリポジトリのコード・スクリプト・画像は MIT(`LICENSE`)です。依存している Slint 本体は別のライセンス(GPLv3、Royalty-free、商用から選択)で、MIT ではありません。ビルドした実行ファイルを配布する場合は、[Slint のライセンス](https://github.com/slint-ui/slint/blob/v1.19.1/LICENSE.md)に従ってください。
