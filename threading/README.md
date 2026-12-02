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

## winit での測定(Xvfb、リリースビルド、ウィンドウ表示)

| スクリプト | 内容 | 記録 |
|---|---|---|
| `scripts/bench.sh` | `examples/bench_winit.rs` を条件ごとに 3 回実行(約 10 分)。Timer の最大の間隔の切り分け(ウォームアップの有無、レンダラー)、送信頻度 100Hz / 1kHz / 10kHz / 全力での比較、UI のブロックと async のブロック | `results/bench.log`、`results/bench-summary.md`(最小 / 中央値 / 最大) |
| `scripts/changed-compare.sh` | `changed` ハンドラのタイミングを Slint 1.18.0 と 1.19.1 で比較(`examples/changed_winit.rs`) | `results/changed.log` |

`examples/flood_winit.rs` は最初の確認用で、`bench_winit` の `invoke` / `latest` に置き換えました(クロージャの中身が違うため、値は一致しません)。測定値は、この PC と Xvfb での値で、実機の性能を示すものではありません。測定に使ったレンダラーの名前は確認していません。

`changed.log` の読み方: `spawn_local: 設定の直後=1` の 1 は、直前に設定した値(1)の結果で、新しい値(2)は未反映を意味します。50 ms 後の Timer で 2 になります。
