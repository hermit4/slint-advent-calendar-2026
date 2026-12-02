// 同じ 1 秒の処理を、ワーカースレッドに移す。結果は upgrade_in_event_loop で UI に渡す。
use std::time::Duration;
use slint::ComponentHandle;
use threading::{AppWindow, Probe, quit_after};

#[test]
fn worker_thread() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    ui.on_heavy(move || {
        let weak = weak.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1000));
            weak.upgrade_in_event_loop(|ui| ui.set_status("完了".into())).unwrap();
        });
    });
    let probe = Probe::start(Duration::from_millis(10));
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(300), move || weak.unwrap().invoke_heavy());
    quit_after(Duration::from_millis(1500));
    slint::run_event_loop_until_quit().unwrap();
    let (n, max) = probe.finish();
    println!("e1_worker: 回数={n} 最大の間隔={}ms 状態={}", max.as_millis(), ui.get_status());
    assert_eq!(ui.get_status(), "完了");
    assert!(max < Duration::from_millis(500), "固まらないはず: {max:?}");
}
