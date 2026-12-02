# cpp-minimal

Slint 1.19.1 を C++(CMake)から使う、小さな例です。`ui/main.slint` に、プロパティ、コールバック、Global、Model を 1 つずつ置き、`src/main.cpp` から使います。`threads/` は、ワーカースレッドから UI を更新する確認用です。

測定値は、この PC(x86_64 Linux、CMake 3.28.3、g++ 13.3.0、Ninja)と Xvfb での値で、実機の性能を示すものではありません。

## ビルド

```sh
# 1. FetchContent(v1.19.1 に固定)。GitHub から取得し、Slint を Rust からビルドする(rustc 1.95 以上が要る)
cmake -S . -B build-fetch -G Ninja -DCMAKE_BUILD_TYPE=Release && cmake --build build-fetch
# 2. ビルド済みバイナリ(release の Slint-cpp-1.19.1-Linux-x86_64.tar.gz を展開して、場所を渡す)
cmake -S . -B build-prebuilt -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_PREFIX_PATH=<展開先>/Slint-cpp-1.19.1-Linux-x86_64
cmake --build build-prebuilt
```

| スクリプト | 内容 | 記録 |
|---|---|---|
| `scripts/build-fetch.sh` | FetchContent でビルドし、所要時間を記録(ネットワークが要る) | `results/build-fetch.log` |
| `scripts/build-prebuilt.sh` | ビルド済みバイナリを取得してビルドし、所要時間を記録(ネットワークが要る) | `results/build-prebuilt.log` |
| `scripts/compare-headers.sh` | FetchContent 版とビルド済みバイナリ版の生成物(`main.h`、`slint_generated_main_1.cpp`)の比較 | `results/compare-headers.log` |
| `scripts/variants.sh` | `slint_target_sources` の渡し方、`NAMESPACE`、`COMPILATION_UNITS` で何が生成されるか(`PREFIX` が要る) | `results/variants.log` |
| `scripts/threads.sh` | ワーカーからの更新、`blocking_invoke_from_event_loop`、10ms の Timer の最大の間隔(`PREFIX` が要る。Xvfb) | `results/threads.log` |

`images/cpp-minimal.png` は、Xvfb 上で起動し、ボタンを 2 回クリックしたあと(Counter が 42 から 44)の画面です。ログの `libEGL warning`(Xvfb が DRI3 に対応していない旨)は、`threads.sh` で取り除いています。
