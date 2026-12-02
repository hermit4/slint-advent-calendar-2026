# threading

Slint 1.19.1 で、UI スレッド(イベントループ)をブロックしたときの動きと、ワーカースレッド・async から UI を更新する方法を確かめるための、小さなサンプルです。

「固まる」は、短い周期(10ms)の `Timer` の実際の間隔の最大値で測ります。表示なしのテスト用バックエンド(`i-slint-backend-testing`、内部向けのクレート)で動かすので、測っているのはイベントループとスレッドの動きで、描画の遅れではありません。値は、この PC(x86_64 Linux)での 1 回の実行です。

## 実行

```sh
cargo test --locked --test e1_blocking -- --nocapture   # 個別
scripts/measure.sh                                      # 全部。results/measure.log に記録
scripts/compile-fail.sh                                 # 別スレッドで UI を直接使うとコンパイルできないことの確認
```

| テスト | 確かめること |
|---|---|
| e1_baseline / e1_blocking / e1_worker | 何もしない / コールバックで 1 秒ブロック / ワーカーに移す、での Timer の最大の間隔 |
| e2_update_model | ワーカーでは `upgrade()` が `None`、クロージャは UI スレッドで動く、`VecModel` の更新 |
| e3_flood_invoke / e3_latest_only | 更新ごとに `invoke_from_event_loop` する場合と、最新値だけ共有して Timer で読む場合(`N` で回数を変更) |
| e4_async / e4_no_compat | `spawn_local` と tokio(`async_compat::Compat` の有無) |
| e5_lifetime、examples/lifetime_winit | drop 後・イベントループ終了後の呼び出し(winit は Xvfb で確認) |
| e6_changed | `invoke_from_event_loop` の中でプロパティを設定した直後の `changed` ハンドラ |
