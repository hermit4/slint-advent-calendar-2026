# architecture

センサーモニタの最小版で、UI(`.slint`)、境界(Global のアダプター)、ロジック(Rust)を分けたサンプルです。

| パス | 役割 |
|---|---|
| `core/`(`sensor-core`) | UI に依存しないロジック(しきい値の判定、警報を確認できるかの判断、固定シードのダミーデータ)。slint に依存しない |
| `app/ui/adapters.slint` | 境界の Global `MonitorAdapter` と、表示用の型 `SensorRow`・`AlarmLevel` |
| `app/ui/main.slint`、`theme.slint`、`views/` | ビュー |
| `app/slint-project.json` | edition(1.19)と入口のファイル。`slint-viewer` やエディターのプレビューが読む |
| `app/src/controller.rs` | core を包み、`slint::Model` として公開する(生成された UI の型には依存しない) |
| `app/src/adapter.rs` | Global とコントローラーをつなぐ。`MapModel` でドメインの型を表示用の型に変える |
| `app/tests/` | テスト用バックエンド(`i-slint-backend-testing`)で、表示なしにアダプターを試す。画面の要素を探すテストのため、`build.rs` はデバッグビルドだけ Slint のデバッグ情報を入れる |

## 使い方
```sh
# 必要なもの(Ubuntu の例): libfontconfig-dev(Slint の既定の構成で必要)
cargo test -p sensor-core --locked   # ロジックだけ(Slint はビルドしない)
cargo test --workspace --locked      # ディスプレイが無くても通る
cargo run -p sensor-monitor --locked # 1 秒ごとにダミーデータで更新
SENSOR_SEED=17 SENSOR_INTERVAL_SEC=3600 cargo run -p sensor-monitor --locked  # 最初から警報が出る値で止めておく
```

`i-slint-backend-testing` は Slint のテスト用の内部向けクレート(名前が `i-` で始まる)で、API の互換性が保証されているかは確かめていません。

プレビュー(`slint-viewer app/slint-project.json` やエディターの live-preview。`slint-viewer` 1.19.1 で確認)では、`Platform.uses-mock-data` が true になり、`adapters.slint` のダミーデータが表示されます。アプリでは false なので、ダミーデータは入りません。
