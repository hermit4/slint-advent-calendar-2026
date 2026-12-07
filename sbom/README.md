# SBOM・VEX の検証用ファイル

Slint Advent Calendar 2026 の記事「Slint アプリケーションの SBOM を作ってみよう」「Slint アプリケーションの脆弱性を調べてみよう」で使った、SBOM・VEX のスキーマ検証と、VEX から SBOM への参照確認のスクリプトと、説明用のサンプルです。`binary-size/`、`cpp-minimal/` のサンプルとは独立しています。

## 注意

- `vuln-demo/` は、**既知の脆弱性勧告(RUSTSEC-2021-0003)がある古い `smallvec` 0.6.13 を、feature `old-smallvec` で任意に取り込む、検証専用のプロジェクト**です。検査ツールの検出結果と VEX の書き方を確かめるためだけのもので、Slint とは無関係です。通常の開発で使わないでください。脆弱性の悪用コードは含みません。ビルドはしましたが、実行はしていません。
- `samples/` の SBOM は、cargo-cyclonedx 0.5.10 の出力(`--spec-version 1.7`)の `bom-ref`(Cargo のパッケージ ID)を、`vuln-demo-<構成名>`、`<名前>-<版>` の単純な識別子に置き換えたものです。ビルドした場所のパスは `<work>` に置き換え、プロジェクトの説明文(`description`)も差し替えています。cargo-cyclonedx が出力したままのもの(パスの置き換えのみ)は `samples/cyclonedx/tool-output/` にあります。置き換えには `scripts/simplify-bomrefs.py` を使いました(`python3 scripts/simplify-bomrefs.py <出力したままの SBOM> <構成名> <出力先>`)。VEX は、これらの SBOM に合わせて手で書いたものです(影響の判断は説明用の例で、実際の製品の判断ではありません)。
- `samples/spdx/vuln-demo-lock.spdx23.json` は、`vuln-demo/Cargo.lock` を置いたディレクトリを Syft 1.57.2 で走査した出力です(`syft scan dir:<ディレクトリ> -o spdx-json=...`)。
- スキーマの検証は、形式に合っているかだけを確かめます。内容の正しさ(影響の判断など)は保証しません。

## 内容

| パス | 内容 |
|---|---|
| `scripts/fetch-schemas.sh` | スキーマをコミットを固定して取得する(CycloneDX 1.3・1.4・1.7、SPDX 2.3、OpenVEX 0.2.0) |
| `scripts/validate.py` | `cases.json` の各ケースを検証する。期待どおりなら終了コード0、そうでなければ1 |
| `scripts/check-refs.py` | VEX の BOM-Link が、SBOM の要素に解決できるか確かめる |
| `cases.json` | 検証するファイル、スキーマ、期待する結果(合格か不合格か) |
| `scripts/simplify-bomrefs.py` | SBOM の bom-ref を単純な識別子に置き換える |
| `samples/` | SBOM、VEX(CycloneDX、OpenVEX。`v1-initial/` は、最初に作った VEX(CycloneDX 1.4、bom-ref を置き換える前の版は含まない)で、履歴用)、わざと誤りを入れた文書 |
| `vuln-demo/` | 検証専用のプロジェクト(上の注意を参照) |

## 使い方

Python 3 と、jsonschema 4.26.0、referencing 0.37.0 が必要です。

```bash
python3 -m venv .venv
.venv/bin/pip install jsonschema==4.26.0 referencing==0.37.0
bash scripts/fetch-schemas.sh schemas
.venv/bin/python scripts/validate.py schemas cases.json
.venv/bin/python scripts/check-refs.py samples/vex/vex-default.cdx17.json samples/cyclonedx/sbom-default.cdx17.json
```

`samples/invalid/` の `neg-cdx-vex-dangling-*.json` は、スキーマには合格しますが(参照先の存在はスキーマでは確かめられません)、`check-refs.py` は終了コード1で失敗します。

```bash
.venv/bin/python scripts/check-refs.py samples/invalid/neg-cdx-vex-dangling-fragment.json samples/cyclonedx/sbom-default.cdx17.json
```

## ライセンス

リポジトリのライセンス(MIT)に従います。スキーマは取得して使うだけで、このディレクトリには含めていません。
