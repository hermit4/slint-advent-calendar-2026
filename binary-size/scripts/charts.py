#!/usr/bin/env python3
"""build.csv から横棒グラフ(SVG)を作る。PNG への変換は inkscape で行う。

使い方: python3 scripts/charts.py [出力ディレクトリ](省略時は images/)
値はすべて実行ファイル 1 個のサイズ(MB = 10^6 バイト)。共有ライブラリやフォントは含まない。
"""
import csv
import pathlib
import subprocess
import sys
from xml.sax.saxutils import escape

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ROOT / "images")
rows = {}
for r in csv.DictReader(open(ROOT / "results/build.csv", encoding="utf-8")):
    if r["status"] == "ok":
        rows[r["config"]] = int(r["file_bytes"]) / 1e6
BASE = rows["release-default"]

# 色: dataviz スキルの既定パレット(単一系列なので series-1 のみ。基準の行は灰色で区別し、ラベルでも示す)
BAR, BASEBAR, TEXT, TEXT2, GRID, SURF = "#257de0", "#9c9c9c", "#191919", "#666666", "#e6e6e6", "#ffffff"
FONT = "Noto Sans CJK JP"


def chart(name, title, subtitle, groups, xmax, note=""):
    """groups: [(見出し or None, [(ラベル, config), ...]), ...]"""
    W, LW, RW, BH, GAP, TOP = 900, 330, 110, 20, 10, 78
    PW = W - LW - RW
    y = TOP
    parts = []
    for head, items in groups:
        if head:
            y += 8
            parts.append(f'<text x="16" y="{y + 14}" font-size="14" font-weight="bold" fill="{TEXT}">{escape(head)}</text>')
            y += 26
        for label, cfg in items:
            v = rows[cfg]
            w = PW * v / xmax
            color = BASEBAR if cfg == "release-default" else BAR
            r = min(4, w / 2)
            # 基線側は角を立て、先端だけ 4px 丸める
            parts.append(
                f'<path d="M{LW},{y} h{w - r} a{r},{r} 0 0 1 {r},{r} v{BH - 2 * r} a{r},{r} 0 0 1 {-r},{r} h{-(w - r)} z" fill="{color}"/>'
            )
            parts.append(f'<text x="{LW - 10}" y="{y + 15}" font-size="13" text-anchor="end" fill="{TEXT}">{escape(label)}</text>')
            pct = "基準" if cfg == "release-default" else f"{100 * (v - BASE) / BASE:+.1f}%"
            parts.append(f'<text x="{LW + w + 6}" y="{y + 15}" font-size="13" fill="{TEXT}">{v:.2f} MB</text>')
            parts.append(f'<text x="{LW + w + 6}" y="{y + 15}" dx="72" font-size="12" fill="{TEXT2}">{pct}</text>')
            y += BH + GAP
    H = y + (60 if note else 40)
    grid = []
    step = 5
    for t in range(0, int(xmax) + 1, step):
        x = LW + PW * t / xmax
        grid.append(f'<line x1="{x}" y1="{TOP - 6}" x2="{x}" y2="{y}" stroke="{GRID}" stroke-width="1"/>')
        grid.append(f'<text x="{x}" y="{y + 18}" font-size="12" text-anchor="middle" fill="{TEXT2}">{t}</text>')
    grid.append(f'<text x="{LW + PW / 2}" y="{y + 36}" font-size="12" text-anchor="middle" fill="{TEXT2}">実行ファイルのサイズ (MB)</text>')
    if note:
        grid.append(f'<text x="16" y="{y + 56}" font-size="12" fill="{TEXT2}">{escape(note)}</text>')
    svg = f'''<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" viewBox="0 0 {W} {H}" font-family="{FONT}">
<rect width="{W}" height="{H}" fill="{SURF}"/>
<text x="16" y="30" font-size="18" font-weight="bold" fill="{TEXT}">{escape(title)}</text>
<text x="16" y="54" font-size="12" fill="{TEXT2}">{escape(subtitle)}</text>
{"".join(grid)}
{"".join(parts)}
</svg>
'''
    OUT.mkdir(parents=True, exist_ok=True)
    svgp = OUT / f"{name}.svg"
    svgp.write_text(svg, encoding="utf-8")
    subprocess.run(["inkscape", str(svgp), "--export-type=png", f"--export-filename={OUT / (name + '.png')}", "--export-dpi=144"],
                   check=True, capture_output=True)
    print(OUT / f"{name}.png")


SUB = "Slint 1.19.1、x86_64 PC、rustc 1.96.0。実行ファイル 1 個のサイズ(共有ライブラリ・フォントは含まない)。% は既定 feature の Release(灰色)との比"
chart("size-by-feature", "feature・バックエンド・レンダラーによる違い", SUB, [
    ("Release(プロファイルは既定のまま)", [
        ("既定の feature", "release-default"),
        ("既定から accessibility・system-tray を外す", "release-default-no-a11y-tray"),
        ("winit(X11 + Wayland)+ ソフトウェア", "release-winit-sw"),
        ("winit(Wayland のみ)+ ソフトウェア *", "release-wayland-sw"),
        ("winit(X11 のみ)+ ソフトウェア", "release-x11-sw"),
        ("winit(X11 のみ)+ FemtoVG", "release-x11-femtovg"),
        ("winit(X11 のみ)+ Skia", "release-x11-skia"),
        ("LinuxKMS(libinput あり)+ ソフトウェア *", "release-kms-sw"),
        ("LinuxKMS(libinput なし)+ ソフトウェア *", "release-kms-bare-sw"),
        ("Qt(Qt の共有ライブラリは別)", "release-qt"),
    ]),
    ("全部入りのプロファイル(r-all)", [
        ("既定の feature", "all-default"),
        ("winit(X11 のみ)+ FemtoVG", "all-x11-femtovg"),
        ("winit(X11 のみ)+ ソフトウェア", "all-x11-sw"),
        ("LinuxKMS(libinput あり)+ ソフトウェア *", "all-kms-sw"),
        ("LinuxKMS(libinput なし)+ ソフトウェア *", "all-kms-bare-sw"),
    ]),
], 30, "* はビルドのみ確認(この PC では起動できないため)。ほかは起動・表示・操作を確認")
chart("size-by-profile", "Cargo のプロファイルによる違い(既定の feature)", SUB, [
    ("1 項目ずつ変える", [
        ("release(opt-level 3)", "release-default"),
        ('strip = true', "strip-default"),
        ('lto = "thin"', "lto-thin-default"),
        ('lto = "fat"', "lto-fat-default"),
        ('opt-level = "s"', "os-default"),
        ('opt-level = "z"', "oz-default"),
        ("codegen-units = 1", "cgu1-default"),
        ('panic = "abort"', "abort-default"),
    ]),
    ("組み合わせる", [
        ('strip + opt-level "z"', "oz-strip-default"),
        ('strip + lto "fat"', "fat-strip-default"),
        ('strip + lto "fat" + "z" + codegen-units = 1', "all-unwind-default"),
        ('上 + panic "abort"(全部入り、r-all)', "all-default"),
    ]),
], 30)
