// コールバックの中で、1 秒かかる処理を UI スレッドで直接やる。
use std::time::Duration;
use slint::ComponentHandle;
use threading::{AppWindow, Probe, quit_after};

#[test]
fn blocking_in_callback() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    ui.on_heavy(|| std::thread::sleep(Duration::from_millis(1000)));
    let probe = Probe::start(Duration::from_millis(10));
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(300), move || weak.unwrap().invoke_heavy());
    quit_after(Duration::from_millis(1500));
    slint::run_event_loop_until_quit().unwrap();
    let (n, max) = probe.finish();
    println!("e1_blocking: 回数={n} 最大の間隔={}ms", max.as_millis());
    assert!(max >= Duration::from_millis(900), "固まるはず: {max:?}");
}
