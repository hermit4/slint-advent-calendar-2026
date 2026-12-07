"""SBOM・VEX の JSON をスキーマで検証する(jsonschema 4.26.0、referencing 0.37.0 で確認)。

使い方: python validate.py <スキーマのディレクトリ> <ケースの JSON>
ケース: [{"doc": "...", "schema": "bom-1.7.schema.json", "draft": "2020", "expect": "pass" | "fail"}, ...]
終了コード: すべてのケースが期待どおり(pass は合格、fail は不合格)なら 0。
期待と違うもの、または検証処理のエラーがあれば 1。
"""
import json, sys
from pathlib import Path
from jsonschema import Draft7Validator, Draft201909Validator, Draft202012Validator
from referencing import Registry, Resource

VALIDATORS = {"7": Draft7Validator, "2019": Draft201909Validator, "2020": Draft202012Validator}

def main(schema_dir, cases_path):
    sd = Path(schema_dir)
    reg = Registry()
    for f in sd.glob("*.json"):
        j = json.loads(f.read_text())
        for key in {j.get("$id", f.name), f.name, "http://cyclonedx.org/schema/" + f.name}:
            reg = reg.with_resource(key, Resource.from_contents(j))
    bad = 0
    base = Path(cases_path).parent
    for c in json.loads(Path(cases_path).read_text()):
        try:
            schema = json.loads((sd / c["schema"]).read_text())
            v = VALIDATORS[c["draft"]](schema, registry=reg)
            errs = sorted(v.iter_errors(json.loads((base / c["doc"]).read_text())), key=lambda e: list(e.path))
        except Exception as e:  # 検証処理そのもののエラー
            print("ERROR", c["doc"], type(e).__name__, str(e)[:200]); bad += 1; continue
        ok = (not errs) == (c["expect"] == "pass")
        print(("OK  " if ok else "BAD ") + c["doc"], "<-", c["schema"], f"errors={len(errs)}", f"(expect {c['expect']})")
        for e in errs[:3]:
            print("     ", list(e.path)[:5], e.message[:140])
        bad += 0 if ok else 1
    return 1 if bad else 0

if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2]))
