#!/bin/bash
# ワーカースレッドで、UI のコンポーネントを直接使うと、コンパイルできないことを確かめる。
# 一時コピーの中で試すので、元のファイルは変更しない。結果は results/compile-fail.log。
set -u
cd "$(dirname "$0")/.."
W=$(mktemp -d); cp -r Cargo.toml Cargo.lock build.rs slint-project.json ui src "$W"/
mkdir -p "$W/examples"
cat > "$W/examples/bad.rs" <<'RS'
use threading::AppWindow;
fn main() {
    let ui = AppWindow::new().unwrap();
    // コンポーネント(の強い参照)を、別のスレッドに渡して、直接設定する
    std::thread::spawn(move || {
        ui.set_counter(1);
    });
}
RS
LOG=results/compile-fail.log
(cd "$W" && cargo build --example bad 2>&1 | grep -E "^error|^  *= note|cannot be sent|Send|-->" | head -12) | sed "s#$W#<work>#g; s#$HOME#~#g" | tee "$LOG"
rm -rf "$W"
