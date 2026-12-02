// ウィンドウが無いとき、イベントループが終わった後に、更新を頼むとどうなるか。
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use slint::ComponentHandle;
use threading::{AppWindow, quit_after};

#[test]
fn after_drop_and_after_quit() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    drop(ui); // ウィンドウ(コンポーネント)を drop する

    let called = Arc::new(AtomicBool::new(false));
    let c = called.clone();
    let sent = weak.upgrade_in_event_loop(move |_ui| c.store(true, Ordering::SeqCst));
    quit_after(Duration::from_millis(300));
    slint::run_event_loop_until_quit().unwrap();
    println!(
        "e5: drop 後の upgrade_in_event_loop: 登録の結果={sent:?}、クロージャが呼ばれた={}",
        called.load(Ordering::SeqCst)
    );

    // イベントループが終わった後で、invoke_from_event_loop を呼ぶ
    let after = slint::invoke_from_event_loop(|| {});
    println!("e5: イベントループ終了後の invoke_from_event_loop: {after:?}");
}
