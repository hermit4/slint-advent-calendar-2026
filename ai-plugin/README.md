# ai-plugin

Slint 公式の AI Plugin(1.19.1、コミット `c2991ef`)を Claude Code(2.1.347)で使って作った、小さな設定画面です。スライダー(音量 0〜100)、スイッチ(通知)、現在の設定値の表示、リセットボタンを持ちます。

| ファイル | 内容 |
|---|---|
| `settings-v1.slint` | AI が最初に作った版。リセットしてもスライダーのつまみが戻らない不具合がある |
| `settings.slint` | 症状を伝えて AI に直させた版。`changed volume` でつまみを合わせ直す |
| `images/` | 記事に載せた画像(`check_slint` の最初のフレーム、`slint-viewer` の画面) |

## 見る方法

`slint-viewer`(1.19.1)で開きます。

```sh
slint-viewer settings.slint
```

組み込み MCP で操作する場合は、`SLINT_MCP_PORT=9315 slint-viewer settings.slint` で起動し、`http://127.0.0.1:9315/mcp` に要素ツリーの取得、`set_element_value`、`click_element`、`take_screenshot` などを送ります(`slint-viewer` の prebuilt は MCP 入り。1.18 以降)。

## 確認した範囲
- x86_64 の PC(Linux)で、`slint-viewer` 1.19.1 の組み込み MCP から操作して確認しました。マウスのドラッグそのものと実機は試していません。
- 日本語のラベルは、`slint-viewer` では表示されますが、AI Plugin の `check_slint` の画像には出ませんでした。
