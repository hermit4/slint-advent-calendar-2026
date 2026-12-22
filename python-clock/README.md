# python-clock

Slint-Python(slint 1.19.1b1)で作ったアナログ時計です。2024 年に作った時計(画像を使う版)を、今の Slint で作り直しました。

![左が Slint 版、右が PySide6 版の時計を並べて 30 秒録画した動画](images/clock-slint-pyside.gif)

- 文字板、目盛り、針、キャップは、すべて `Rectangle` と `Text` で描いています。画像ファイルは使いません
- 針は `transform-rotation`(と `transform-origin`)で回します。Rectangle を回せるのは、全要素で回転できるようになった Slint 1.14 以降です
- 時刻の取得と角度の計算は Python で行い、`.slint` の Timer(100ms)が `tick` コールバックで呼びます
- 針は 59 秒から 0 秒に戻るときに逆回りにアニメーションしないよう、角度を折り返さない値にして渡しています(`clock.py` の `unwrap`)

| ファイル | 内容 |
|---|---|
| `clock.slint` | 画面。320x240、背景 `#646464` |
| `clock.py` | 時刻から針の角度を求め、Slint に渡す |
| `clock.qml` | PySide6(QML)版の画面。`clock.slint` と同じ寸法と見た目 |
| `clock_pyside.py` | PySide6 版の起動。角度の計算は `clock.py` を共通で使う |
| `test_clock.py` | 角度の計算のテスト(画面は使わない) |
| `images/clock-10-08-42.png` | Slint 版を `--at 10:08:42` で起動して数秒後の画面(Xvfb) |
| `images/clock-pyside-10-08-42.png` | PySide6 版を同じ条件で起動した画面(Xvfb) |
| `images/clock-slint-pyside.gif` | 2 つを並べて 30 秒録画した動画(左が Slint、右が PySide6。Linux X11 のデスクトップで録画。15fps の GIF) |
| `results/` | テストとコンパイルのログ |

## 動かす

```sh
python3 -m venv .venv
.venv/bin/pip install slint==1.19.1b1
.venv/bin/python clock.py                  # 今の時刻
.venv/bin/python clock.py --at 10:08:42    # その時刻から進み始める
.venv/bin/python test_clock.py             # テスト
```

PySide6 版は、別の venv に入れて動かします(`clock.py` の `import` のため、このディレクトリで実行します)。

```sh
python3 -m venv .venv-pyside
.venv-pyside/bin/pip install PySide6_Essentials==6.12.1
.venv-pyside/bin/python clock_pyside.py --at 10:08:42
```

2 つを並べると、Slint 版のほうが大きく見えることがあります。Slint は X11 で画面の拡大率を自動で決めるため、環境によっては 320x240 ではなく、その拡大率を掛けた大きさ(確認した PC では 374x280、約 1.17 倍)で開きます。Qt(PySide6)は拡大率 1 のままで 320x240 です。同じ大きさで比べるときは、Slint 側に拡大率を指定します。

```sh
SLINT_SCALE_FACTOR=1 .venv/bin/python clock.py
```

`slint` はベータ版なので、版の指定(`==1.19.1b1`)を付けています。Python は 3.12 以上が必要です。

## 確かめたこと(2026-12-22、実行確認)

環境は Kubuntu 24.04、Python 3.12.3、slint 1.19.1b1、Xvfb(仮想の画面)です。実機の画面や GPU での確認ではありません。

- `test_clock.py` の 6 件が通る(0 時・3 時・6 時 30 分などの角度、分またぎ・0 時またぎで角度が減らないこと)
- `.slint` を読み込んでも警告・エラーが出ない(`results/compile.log`)
- `--at 10:08:42` で起動した画面で、3 本の針の向きが時刻と合う(`images/clock-10-08-42.png`)
- `--at 10:59:57` で起動して 0.1 秒に満たない間隔で画面を撮り、画像から秒針の向きを求めた。59 秒から 0 秒への折り返しで、秒針は逆回りせず、約 354 度、約 359 度、約 0〜3 度と進んだ

PySide6 版(PySide6_Essentials 6.12.1)は、Xvfb で起動して `--at 10:08:42` の画面を撮り、Slint 版と針の向きが合うことを目で確かめました(`images/clock-pyside-10-08-42.png`)。59 秒から 0 秒への折り返しは、角度を渡す `clock.py` の部分が Slint 版と共通でテスト済みですが、PySide 版の画面では撮っていません。実機の画面での確認もしていません。

## 2024 年の版との違い

| | 2024 年の版 | この版 |
|---|---|---|
| 見た目 | Qt のデモの画像 5 枚 | 画像なし(四角と文字) |
| 針の回転 | `Image` の `rotation-angle` | `Rectangle` の `transform-rotation` |
| 針の角度 | 時・分・秒の数値を渡し、Slint 側で角度にする | 角度を Python で計算して渡す |
| 時針 | 1 分で 0.4 度(11:59 に長針と重ねる調整) | 1 分で 0.5 度 |
| 分針 | 1 分ごとに 6 度 | 1 秒で 0.1 度ずつ動く |

画像を使わないので、サンプルにはほかのプロジェクトの素材は含まれません(このリポジトリの MIT ライセンスのとおりです)。
