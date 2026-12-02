"""results/bench.log を、条件ごとに最小・中央値・最大の表にして results/bench-summary.md に書く。"""
import re, statistics, collections, pathlib
rows = collections.OrderedDict()
for line in pathlib.Path("results/bench.log").read_text().splitlines():
    if line.startswith("#") or "bench mode=" not in line:
        continue
    label = line.split(" run=")[0]
    kv = dict(re.findall(r"(\w+)=(\S+)", line.split("bench ", 1)[1]))
    rows.setdefault((label, kv["mode"], kv["rate"]), []).append(kv)
keys = ["actual_hz", "sent", "applied", "gap_max_ms", "backlog_max", "delay_mean_us", "delay_max_ms", "final_ms"]
def fmt(vals):
    v = [float(x) for x in vals]
    return f"{min(v):g} / {statistics.median(v):g} / {max(v):g}"
out = ["# 測定のまとめ(最小 / 中央値 / 最大。scripts/summarize.py が bench.log から作成)", "",
       "| 条件 | モード | 設定の頻度 | 回数 | " + " | ".join(keys) + " |", "|" + "---|" * (len(keys) + 4)]
for (label, mode, rate), lst in rows.items():
    out.append(f"| {label} | {mode} | {rate} | {len(lst)} | " + " | ".join(fmt([k[x] for k in lst]) for x in keys) + " |")
pathlib.Path("results/bench-summary.md").write_text("\n".join(out) + "\n")
print("\n".join(out))
