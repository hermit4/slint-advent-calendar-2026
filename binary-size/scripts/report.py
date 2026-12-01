#!/usr/bin/env python3
"""build.csv から比較表(Markdown)を作る。各構成は最後に成功した行を使う。"""
import csv, pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent
rows = {}
failed = []
for r in csv.DictReader(open(ROOT / "results/build.csv", encoding="utf-8")):
    if r["status"] == "ok":
        rows[r["config"]] = r
    else:
        failed.append(r)
base = int(rows["release-default"]["file_bytes"])
MB = 1_000_000
def line(name):
    r = rows[name]
    b, t = int(r["file_bytes"]), int(r["text"])
    return f"| `{name}` | `{r['feature']}` | `{r['profile']}` | {b/MB:.2f} | {100*(b-base)/base:+.1f}% | {t/MB:.2f} | {float(r['build_sec']):.0f} |"
out = ["# 比較表(自動生成: scripts/report.py)", "",
       "サイズは実行ファイル 1 個のバイト数を 10^6 で割った MB。削減率は `release-default`(既定の feature、`--release`)に対する増減。",
       "text は `size` コマンドの text(機械語と読み取り専用データ)。ビルド時間は各構成 1 回のクリーンビルド(参考値)。", "",
       "| 構成 | feature | プロファイル | サイズ (MB) | 基準比 | text (MB) | ビルド (秒) |", "|---|---|---|---|---|---|---|"]
out += [line(n) for n in rows]
if failed:
    out += ["", "## 失敗した構成(記録)", ""]
    out += [f"- `{r['config']}`(`{r['feature']}`、`{r['profile']}`): ログは `results/logs/{r['config']}.log`(後で成功した場合は上の表にある)" for r in failed]
p = ROOT / "results/report.md"
p.write_text("\n".join(out) + "\n", encoding="utf-8")
print(p)
