//! Global はウィンドウ(コンポーネントのインスタンス)ごとに別、を確かめる。

use sensor_monitor::ui;
use slint::ComponentHandle;

#[test]
fn globals_are_per_component_instance() {
    i_slint_backend_testing::init_no_event_loop();

    let a = ui::MainWindow::new().unwrap();
    let b = ui::MainWindow::new().unwrap();
    a.global::<ui::MonitorAdapter>()
        .set_unacknowledged_alarms(5);

    assert_eq!(
        a.global::<ui::MonitorAdapter>().get_unacknowledged_alarms(),
        5
    );
    assert_eq!(
        b.global::<ui::MonitorAdapter>().get_unacknowledged_alarms(),
        0
    );
}
