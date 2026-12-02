// invoke_from_event_loop の中でプロパティを設定したとき、changed ハンドラはいつ動くか。
use std::sync::{Arc, Mutex};
use slint::ComponentHandle;
use threading::AppWindow;

#[test]
fn changed_handler_timing() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    let seen = Arc::new(Mutex::new((-1, -1)));
    let s = seen.clone();
    slint::invoke_from_event_loop(move || {
        let ui = weak.unwrap();
        ui.set_counter(1);
        // 設定の直後に、changed ハンドラの結果(seen-counter)を読む
        s.lock().unwrap().0 = ui.get_seen_counter();
        // 次のイベントループの反復で、もう一度読む
        let s2 = s.clone();
        slint::invoke_from_event_loop(move || {
            s2.lock().unwrap().1 = weak.unwrap().get_seen_counter();
            slint::quit_event_loop().unwrap();
        })
        .unwrap();
    })
    .unwrap();
    slint::run_event_loop_until_quit().unwrap();
    let (immediately, next) = *seen.lock().unwrap();
    println!("e6: 設定の直後の seen-counter={immediately}、次の反復での seen-counter={next}");
    assert_eq!(next, 1);
}
