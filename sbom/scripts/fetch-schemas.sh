#!/usr/bin/env bash
# SBOM・VEX のスキーマを、コミットを固定して取得する(2026-12-07 時点の各リポジトリの先頭)
# 使い方: bash fetch-schemas.sh <保存先ディレクトリ>
set -euo pipefail
D="${1:?保存先ディレクトリを指定してください}"
mkdir -p "$D"
CDX=268705713f7096049b94bff0ad7a069ed693c350    # CycloneDX/specification (master, 2026-12-04)
SPDX=6f2cb47d13db19b12c23885573b22ef32ec1ada5   # spdx/spdx-spec (support/2.3, 2026-10-05)
OVX=93139bd2c65390b504e47f82f11c50451289f93a    # openvex/spec (main, 2026-10-30)
for f in bom-1.3.schema.json bom-1.4.schema.json bom-1.7.schema.json spdx.schema.json jsf-0.82.schema.json; do
  curl -sfL "https://raw.githubusercontent.com/CycloneDX/specification/$CDX/schema/$f" -o "$D/$f"
done
curl -sfL "https://raw.githubusercontent.com/spdx/spdx-spec/$SPDX/schemas/spdx-schema.json" -o "$D/spdx-2.3.schema.json"
curl -sfL "https://raw.githubusercontent.com/openvex/spec/$OVX/openvex_json_schema.json" -o "$D/openvex.schema.json"
( cd "$D" && sha256sum *.json )
