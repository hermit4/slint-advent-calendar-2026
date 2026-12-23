# opengl-tree

Slint 1.19.1 の UI の下に、OpenGL(`glow` 0.18.0)でクリスマスツリーを描く Rust のサンプルです。単色の背景から、3D(遠近、深度テスト、陰影)のツリーまで、5 段階で作っています。

| ディレクトリ | 内容 |
|---|---|
| `01-background` | 単色の背景を塗る |
| `02-triangle` | 三角形を 1 枚描く(RAII、ステートの保存と復元、`Result`) |
| `03-tree` | ツリーの形にする(平面) |
| `04-lamps` | 電飾と、Slint の UI からの操作(色、傾き、点滅) |
| `05-3d` | 3D にする(遠近、深度テスト、陰影。向きと見下ろす角度の操作) |

各ディレクトリは、それぞれ独立した Cargo プロジェクトです。

## 動かす

```sh
cd 05-3d
cargo run --release
```

画面左上のパネルで、電飾の色、ツリーの向き、見下ろす角度、電飾の点滅を操作できます。
ウィンドウの大きさが画面の拡大率で変わるときは、`SLINT_SCALE_FACTOR=1` を付けて起動してください。

確認用のコマンドです。

```sh
cargo build --locked && cargo clippy --locked --all-targets && cargo fmt --check && cargo test --locked
```

## 前提

- Slint 1.19.1、glow 0.18.0、Rust 1.96(edition 2024)。依存は各ディレクトリの `Cargo.lock` で固定しています
- 対象の GL は、デスクトップの OpenGL 3.3 以上と、OpenGL ES 3.0 以上です(それ以外は `GlError::UnsupportedVersion`)。OpenGL ES で試すときは、`src/main.rs` の `require_opengl()` を `require_opengl_es()` に変えてください
- 動作は、Kubuntu 24.04(X11)、Intel Arc Graphics(Mesa 25.2.8、OpenGL 4.6)で確かめました。仮想 X サーバー(Xvfb)上の Mesa llvmpipe(OpenGL 4.5 と OpenGL ES 3.2)でも確かめました。Windows と macOS では確かめていません

## 構成(`05-3d`)

| ファイル | 内容 |
|---|---|
| `src/main.rs` | Slint の描画フックの登録。`#![deny(unsafe_code)]` で `unsafe` を禁止し、`gl::context_from_api`(`unsafe fn`)を呼ぶ1か所だけに `#[allow(unsafe_code)]` と `// SAFETY:` を付けている |
| `src/gl.rs` | OpenGL を直接扱うモジュール(`unsafe` を書くのは、ここと、`main.rs` の呼び出し1か所だけ。すべての `unsafe` ブロックに `// SAFETY:` を付け、`unsafe fn` には `# Safety` を書いている) |
| `src/tree.rs` | ツリーの形(頂点とインデックス)。GL に依存しない |
| `src/math.rs` | 行列とベクトルの計算。GL に依存しない |
| `src/color.rs` | 色相から RGB への変換 |
| `ui/app.slint` | ウィンドウとパネル |

## images

記事に載せた画面です。実機(上の環境)のデスクトップで、各段階のビルドを起動して撮りました。

## ライセンス

このリポジトリのコード・画像は MIT(リポジトリの `LICENSE`)です。依存している Slint 本体は別のライセンスです。
