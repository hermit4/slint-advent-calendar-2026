use slint::{ComponentHandle, Timer, TimerMode};
use std::time::Duration;

fn main() -> Result<(), slint::PlatformError> {
    // 動作確認用: ダミーデータのシードと更新間隔(秒)を環境変数で変えられる
    let seed = std::env::var("SENSOR_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    let interval = std::env::var("SENSOR_INTERVAL_SEC")
        .ok()
        .and_then(|s| s.parse().ok())
        .filter(|&s: &u64| s > 0)
        .unwrap_or(1);
    let (window, controller) = sensor_monitor::init(seed)?;

    // 定期更新(既定は 1 秒ごと)。ワーカースレッドは使わない
    let timer = Timer::default();
    timer.start(
        TimerMode::Repeated,
        Duration::from_secs(interval),
        move || controller.tick(),
    );

    window.run()
}
