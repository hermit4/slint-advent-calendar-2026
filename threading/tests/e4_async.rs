// spawn_local で async の処理を動かす。tokio の機能を使うので、Compat で包む。
use std::time::Duration;
use slint::ComponentHandle;
use threading::{AppWindow, Probe, quit_after};

#[test]
fn async_with_compat() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    let probe = Probe::start(Duration::from_millis(10));
    slint::spawn_local(async_compat::Compat::new(async move {
        tokio::time::sleep(Duration::from_millis(1000)).await;
        weak.unwrap().set_status("完了".into());
    }))
    .unwrap();
    quit_after(Duration::from_millis(1500));
    slint::run_event_loop_until_quit().unwrap();
    let (n, max) = probe.finish();
    println!("e4_async: 回数={n} 最大の間隔={}ms 状態={}", max.as_millis(), ui.get_status());
    assert_eq!(ui.get_status(), "完了");
    assert!(max < Duration::from_millis(500));
}
