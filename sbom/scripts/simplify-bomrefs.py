"""cargo-cyclonedx が出力した SBOM の bom-ref(Cargo のパッケージ ID。# や + を含む)を、単純な識別子に置き換える。
使い方: python simplify-bomrefs.py <元の SBOM> <構成名> <出力する SBOM> [<VEX の JSON(入力と出力を兼ねる)>]
- ルート: vuln-demo-<構成名>、その他: <名前>-<版>
- 置き換えるのは bom-ref、dependencies の ref と dependsOn。VEX を指定すると、affects.ref の BOM-Link の # 以降も、対応表で置き換える。
元の SBOM は変更しない(加工したものと区別するため、別のファイルに出力する)。"""
import json, re, sys
src, cfg, out = sys.argv[1:4]
d = json.load(open(src))
m = {}
root = d["metadata"]["component"]
m[root["bom-ref"]] = "vuln-demo-" + cfg
for c in d.get("components", []):
    m[c["bom-ref"]] = f'{c["name"]}-{c["version"]}'
for n in root.get("components", []):  # 入れ子のコンポーネント(bin-target)。VEX からは参照しない
    m[n["bom-ref"]] = m[root["bom-ref"]] + "-" + n["bom-ref"].split(" ")[-1]
for n in root.get("components", []): n["bom-ref"] = m[n["bom-ref"]]
root["bom-ref"] = m[root["bom-ref"]]
for c in d.get("components", []): c["bom-ref"] = m[c["bom-ref"]]
for e in d.get("dependencies", []):
    e["ref"] = m[e["ref"]]
    if "dependsOn" in e: e["dependsOn"] = [m[x] for x in e["dependsOn"]]
json.dump(d, open(out, "w"), ensure_ascii=False, indent=1)
if len(sys.argv) > 4:
    v = json.load(open(sys.argv[4]))
    for x in v.get("vulnerabilities", []):
        for a in x["affects"]:
            h, _, frag = a["ref"].partition("#")
            a["ref"] = h + "#" + (m[frag] if frag in m else frag)
    json.dump(v, open(sys.argv[4], "w"), ensure_ascii=False, indent=1)
assert len(set(m.values())) == len(m), "置き換え後の識別子が重複"
for k, n in m.items(): print(f"{k}  ->  {n}")
