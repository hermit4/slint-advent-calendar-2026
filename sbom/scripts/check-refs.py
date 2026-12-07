"""CycloneDX の VEX の BOM-Link(urn:cdx:<serialNumber>/<version>#<bom-ref>)が、実在する SBOM の要素を指しているか確認する。
使い方: python check-refs.py <VEX の JSON> <SBOM の JSON>
スキーマの検証では分からない、「参照先が存在するか」だけを確認する(影響の判断の正しさは確認しない)。
終了コード: すべて解決できれば 0、解決できない参照があれば 1。"""
import json, re, sys
vex = json.load(open(sys.argv[1])); sbom = json.load(open(sys.argv[2]))
serial = sbom["serialNumber"].replace("urn:uuid:", "")
refs = {c["bom-ref"] for c in sbom.get("components", []) if "bom-ref" in c}
if "component" in sbom.get("metadata", {}): refs.add(sbom["metadata"]["component"]["bom-ref"])
bad = 0
links = [vex["metadata"]["component"]["externalReferences"][0]["url"]] if vex["metadata"]["component"].get("externalReferences") else []
for v in vex["vulnerabilities"]:
    for a in v["affects"]:
        links.append(a["ref"])
for l in links:
    m = re.fullmatch(r"urn:cdx:([0-9a-f-]{36})/(\d+)(?:#(.+))?", l)
    if not m: print("NG  形式が BOM-Link ではない:", l[:80]); bad += 1; continue
    ok = m.group(1) == serial and int(m.group(2)) == sbom["version"] and (m.group(3) is None or m.group(3) in refs)
    print(("OK  " if ok else "NG  ") + l[:100]); bad += 0 if ok else 1
sys.exit(1 if bad else 0)
