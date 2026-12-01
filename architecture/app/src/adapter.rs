//! アダプター: Global(MonitorAdapter)とコントローラーをつなぐ。

use std::rc::Rc;

use sensor_core::{Level, Sensor};
use slint::{ComponentHandle, MapModel};

use crate::controller::MonitorController;
use crate::ui;

pub fn connect(window: &ui::MainWindow, controller: &MonitorController) {
    let adapter = window.global::<ui::MonitorAdapter>();

    // ドメインの型(Sensor)を、表示用の型(SensorRow)に変えて渡す
    adapter.set_sensors(Rc::new(MapModel::new(controller.sensors(), to_row)).into());
    adapter.set_unacknowledged_alarms(controller.unacknowledged_alarms() as i32);

    // UI の操作 → コントローラー
    adapter.on_acknowledge({
        let controller = controller.clone();
        move |index| controller.acknowledge(index as usize)
    });

    // コントローラーの変化 → UI。ウィンドウは Weak で持つ(強い参照だと循環参照になる)
    controller.on_alarms_changed({
        let window = window.as_weak();
        move |count| {
            if let Some(window) = window.upgrade() {
                window
                    .global::<ui::MonitorAdapter>()
                    .set_unacknowledged_alarms(count as i32);
            }
        }
    });
}

fn to_row(s: Sensor) -> ui::SensorRow {
    // 判断は core のものをそのまま渡す(ここで条件を書き直さない)
    let can_acknowledge = s.can_acknowledge();
    ui::SensorRow {
        name: s.name.into(),
        value_text: format!("{:.1} {}", s.value, s.unit).into(),
        level: match s.level {
            Level::Normal => ui::AlarmLevel::Normal,
            Level::Warning => ui::AlarmLevel::Warning,
            Level::Alarm => ui::AlarmLevel::Alarm,
        },
        acknowledged: s.acknowledged,
        can_acknowledge,
    }
}
