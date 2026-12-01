//! センサーモニタの最小版。
//!
//! - `ui`: .slint から生成されたコード(ビュー)
//! - `controller`: ロジック(sensor-core)を包み、Slint の Model として公開する
//! - `adapter`: Global(MonitorAdapter)とコントローラーをつなぐ。型を変換して両者をつなぐのはここだけ
//!
//! `init` は、ウィンドウとコントローラーを作ってアダプターを呼ぶ(組み立てるだけ)。

pub mod ui {
    slint::include_modules!();
}
pub mod adapter;
pub mod controller;

/// ウィンドウを作り、コントローラーとつないで返す。
pub fn init(
    seed: u64,
) -> Result<(ui::MainWindow, controller::MonitorController), slint::PlatformError> {
    let window = ui::MainWindow::new()?;
    let controller = controller::MonitorController::new(seed);
    adapter::connect(&window, &controller);
    // 最初の値を表示する
    controller.tick();
    Ok((window, controller))
}
