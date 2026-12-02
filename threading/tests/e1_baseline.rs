// 基準: 何もしないときの、10ms の Timer の間隔の最大値。
use std::time::Duration;
use threading::{AppWindow, Probe, quit_after};

#[test]
fn baseline() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let _ui = AppWindow::new().unwrap();
    let probe = Probe::start(Duration::from_millis(10));
    quit_after(Duration::from_millis(1500));
    slint::run_event_loop_until_quit().unwrap();
    let (n, max) = probe.finish();
    println!("e1_baseline: 回数={n} 最大の間隔={}ms", max.as_millis());
    assert!(max < Duration::from_millis(500));
}
