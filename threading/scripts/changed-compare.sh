#!/bin/bash
# changed ハンドラのタイミングを、Slint 1.18.0 と 1.19.1 で比べる(winit、Xvfb)。一時コピーで試し、結果を results/changed.log に書く。
# slint-project.json は使わない(エディションの影響を除くため)。
set -u
cd "$(dirname "$0")/.."
LOG=results/changed.log; : > "$LOG"
Xvfb :96 -screen 0 640x480x24 >/dev/null 2>&1 & XP=$!; sleep 1
for ver in 1.18.0 1.19.1; do
  W=$(mktemp -d); cp -r Cargo.toml build.rs ui src "$W"/; mkdir "$W/examples"; cp examples/changed_winit.rs "$W/examples/"
  sed -i "s/=1.19.1/=$ver/g" "$W/Cargo.toml"
  sed -i 's#slint_build::compile(".")#slint_build::compile("ui/main.slint")#' "$W/build.rs"
  (cd "$W" && cargo build --release --example changed_winit 2>&1 | tail -1)
  for i in 1 2 3; do echo "slint=$ver run=$i $(cd "$W" && DISPLAY=:96 ./target/release/examples/changed_winit | tr '\n' ' ')" | tee -a "$LOG"; done
  rm -rf "$W"
done
kill $XP
