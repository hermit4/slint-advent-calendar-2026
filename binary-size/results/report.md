# 比較表(自動生成: scripts/report.py)

サイズは実行ファイル 1 個のバイト数を 10^6 で割った MB。削減率は `release-default`(既定の feature、`--release`)に対する増減。
text は `size` コマンドの text(機械語と読み取り専用データ)。ビルド時間は各構成 1 回のクリーンビルド(参考値)。

| 構成 | feature | プロファイル | サイズ (MB) | 基準比 | text (MB) | ビルド (秒) |
|---|---|---|---|---|---|---|
| `debug-default` | `f-default` | `dev` | 317.00 | +1077.6% | 47.15 | 34 |
| `release-default` | `f-default` | `release` | 26.92 | +0.0% | 21.19 | 62 |
| `release-default-no-a11y-tray` | `f-default-no-a11y-tray` | `release` | 21.82 | -18.9% | 17.14 | 57 |
| `release-winit-sw` | `f-winit-sw` | `release` | 20.50 | -23.8% | 16.11 | 55 |
| `release-x11-sw` | `f-x11-sw` | `release` | 17.11 | -36.4% | 13.84 | 49 |
| `release-wayland-sw` | `f-wayland-sw` | `release` | 19.21 | -28.7% | 15.17 | 53 |
| `release-kms-bare-sw` | `f-kms-bare-sw` | `release` | 13.77 | -48.9% | 11.57 | 39 |
| `release-kms-sw` | `f-kms-sw` | `release` | 13.84 | -48.6% | 11.62 | 39 |
| `release-qt` | `f-qt` | `release` | 9.69 | -64.0% | 8.12 | 38 |
| `release-x11-femtovg` | `f-x11-femtovg` | `release` | 16.71 | -37.9% | 13.44 | 50 |
| `release-x11-skia` | `f-x11-skia` | `release` | 26.21 | -2.6% | 20.59 | 61 |
| `release-x11-skia-gl` | `f-x11-skia-gl` | `release` | 26.21 | -2.6% | 20.59 | 61 |
| `strip-default` | `f-default` | `r-strip` | 21.76 | -19.2% | 21.19 | 67 |
| `lto-thin-default` | `f-default` | `r-lto-thin` | 26.32 | -2.2% | 21.32 | 62 |
| `lto-fat-default` | `f-default` | `r-lto-fat` | 21.05 | -21.8% | 18.54 | 140 |
| `os-default` | `f-default` | `r-os` | 24.71 | -8.2% | 17.77 | 53 |
| `oz-default` | `f-default` | `r-oz` | 26.50 | -1.5% | 17.44 | 51 |
| `cgu1-default` | `f-default` | `r-cgu1` | 22.31 | -17.1% | 18.75 | 78 |
| `abort-default` | `f-default` | `r-abort` | 22.23 | -17.4% | 18.14 | 62 |
| `all-default` | `f-default` | `r-all` | 11.84 | -56.0% | 11.50 | 84 |
| `strip-x11-sw` | `f-x11-sw` | `r-strip` | 14.21 | -47.2% | 13.84 | 49 |
| `lto-thin-x11-sw` | `f-x11-sw` | `r-lto-thin` | 16.64 | -38.2% | 13.85 | 46 |
| `lto-fat-x11-sw` | `f-x11-sw` | `r-lto-fat` | 13.53 | -49.7% | 12.12 | 98 |
| `os-x11-sw` | `f-x11-sw` | `r-os` | 16.39 | -39.1% | 12.09 | 45 |
| `oz-x11-sw` | `f-x11-sw` | `r-oz` | 17.61 | -34.6% | 11.99 | 43 |
| `cgu1-x11-sw` | `f-x11-sw` | `r-cgu1` | 14.55 | -46.0% | 12.48 | 58 |
| `abort-x11-sw` | `f-x11-sw` | `r-abort` | 14.79 | -45.1% | 12.37 | 48 |
| `all-x11-sw` | `f-x11-sw` | `r-all` | 8.73 | -67.6% | 8.52 | 66 |
| `os-strip-x11-sw` | `f-x11-sw` | `c-os-strip` | 12.52 | -53.5% | 12.09 | 45 |
| `oz-strip-x11-sw` | `f-x11-sw` | `c-oz-strip` | 12.47 | -53.7% | 11.99 | 42 |
| `fat-strip-x11-sw` | `f-x11-sw` | `c-fat-strip` | 12.30 | -54.3% | 12.12 | 93 |
| `fat-oz-strip-x11-sw` | `f-x11-sw` | `c-fat-oz-strip` | 9.53 | -64.6% | 9.31 | 70 |
| `fat-oz-cgu1-strip-x11-sw` | `f-x11-sw` | `c-fat-oz-cgu1-strip` | 9.25 | -65.6% | 9.04 | 65 |
| `all-unwind-x11-sw` | `f-x11-sw` | `c-all-unwind` | 9.25 | -65.6% | 9.04 | 63 |
| `all-os-x11-sw` | `f-x11-sw` | `c-all-os` | 9.10 | -66.2% | 8.92 | 66 |
| `oz-strip-default` | `f-default` | `c-oz-strip` | 18.16 | -32.5% | 17.44 | 51 |
| `fat-strip-default` | `f-default` | `c-fat-strip` | 18.85 | -30.0% | 18.54 | 139 |
| `all-unwind-default` | `f-default` | `c-all-unwind` | 12.93 | -52.0% | 12.59 | 89 |
| `all-kms-bare-sw` | `f-kms-bare-sw` | `r-all` | 7.76 | -71.2% | 7.55 | 51 |
| `all-kms-sw` | `f-kms-sw` | `r-all` | 7.86 | -70.8% | 7.65 | 51 |
| `all-x11-femtovg` | `f-x11-femtovg` | `r-all` | 8.73 | -67.6% | 8.51 | 60 |
