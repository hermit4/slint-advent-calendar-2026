//! コールバックにウィンドウの強い参照を持たせると、ウィンドウが解放されないことを確かめる。

use sensor_monitor::ui;
use slint::ComponentHandle;

#[test]
fn strong_handle_in_callback_leaks_weak_does_not() {
    i_slint_backend_testing::init_no_event_loop();

    // 強い参照(clone_strong)を自分のコールバックに持たせる
    let window = ui::MainWindow::new().unwrap();
    let probe = window.as_weak();
    let strong = window.clone_strong();
    window
        .global::<ui::MonitorAdapter>()
        .on_acknowledge(move |_| {
            strong
                .global::<ui::MonitorAdapter>()
                .set_unacknowledged_alarms(0);
        });
    drop(window);
    assert!(
        probe.upgrade().is_some(),
        "強い参照の循環で、手放しても残る"
    );

    // Weak を持たせる
    let window = ui::MainWindow::new().unwrap();
    let probe = window.as_weak();
    let weak = window.as_weak();
    window
        .global::<ui::MonitorAdapter>()
        .on_acknowledge(move |_| {
            if let Some(w) = weak.upgrade() {
                w.global::<ui::MonitorAdapter>()
                    .set_unacknowledged_alarms(0);
            }
        });
    drop(window);
    assert!(probe.upgrade().is_none(), "Weak なら手放すと解放される");
}
