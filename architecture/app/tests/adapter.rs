//! アダプター(Global)とコントローラーの接続を、表示なしで確かめる。
//! テスト用バックエンド(init_no_event_loop)はスレッドごとに初期化する。cargo test はテストごとに
//! 別のスレッドで動かすので、各テストの最初に呼ぶ(同じスレッドで 2 回呼ぶとパニックする)。

use i_slint_backend_testing::ElementHandle;
use sensor_monitor::{adapter, controller::MonitorController, ui};
use slint::{ComponentHandle, Model};

#[test]
fn adapter_connects_view_and_controller() {
    i_slint_backend_testing::init_no_event_loop();

    let window = ui::MainWindow::new().unwrap();
    let adapter_global = window.global::<ui::MonitorAdapter>();

    // アプリ(プレビューではない)では、プレビュー用のダミーデータは入っていない
    assert!(!window.get_preview_mode());
    assert_eq!(adapter_global.get_sensors().row_count(), 0);

    let controller = MonitorController::new(1);
    adapter::connect(&window, &controller);
    controller.apply(&[41.0, 72.0, 1000.0]);

    // コントローラーの値が、表示用の型に変換されて Global に見えている
    let rows = adapter_global.get_sensors();
    assert_eq!(rows.row_count(), 3);
    let first = rows.row_data(0).unwrap();
    assert_eq!(first.name, "温度");
    assert_eq!(first.value_text, "41.0 ℃");
    assert_eq!(first.level, ui::AlarmLevel::Alarm);
    assert!(first.can_acknowledge, "未確認の警報は確認できる");
    let second = rows.row_data(1).unwrap();
    assert_eq!(second.level, ui::AlarmLevel::Warning);
    assert!(!second.can_acknowledge, "警告は確認の対象外");
    assert_eq!(adapter_global.get_unacknowledged_alarms(), 1);

    // UI から呼ばれるのと同じコールバックを呼ぶ → コントローラーが状態を変える → Global に戻る
    adapter_global.invoke_acknowledge(0);
    let first = rows.row_data(0).unwrap();
    assert!(first.acknowledged);
    assert!(!first.can_acknowledge, "確認した後は押せない");
    assert_eq!(adapter_global.get_unacknowledged_alarms(), 0);
    assert_eq!(controller.unacknowledged_alarms(), 0);
}

/// 値の変化が、Model の通知(row_changed)で画面の要素まで届くこと。
/// row_data() で読むだけだと、通知が無くても最新の値が返るので、表示の要素を調べる。
/// (要素を探すにはデバッグ情報が要る。build.rs でデバッグビルドだけ入れている)
#[test]
fn row_changes_reach_the_view() {
    i_slint_backend_testing::init_no_event_loop();

    let window = ui::MainWindow::new().unwrap();
    let controller = MonitorController::new(1);
    adapter::connect(&window, &controller);

    controller.apply(&[41.0, 72.0, 1000.0]);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "41.0 ℃").count(),
        1
    );

    controller.apply(&[20.0, 72.0, 1000.0]);
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "20.0 ℃").count(),
        1
    );
    assert_eq!(
        ElementHandle::find_by_accessible_label(&window, "41.0 ℃").count(),
        0
    );
}
