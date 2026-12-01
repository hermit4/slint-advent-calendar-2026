//! コントローラー: sensor-core のロジックを持ち、変更を Slint の Model の通知として出す。
//! 生成された UI の型(ui::*)には依存しない。

use std::cell::RefCell;
use std::rc::Rc;

use sensor_core::{DummySource, Monitor, Sensor, demo_sensors};
use slint::{Model, ModelNotify, ModelRc, ModelTracker};

type AlarmsChanged = Rc<RefCell<Option<Rc<dyn Fn(usize)>>>>;

#[derive(Clone)]
pub struct MonitorController {
    model: SensorModel,
    source: Rc<RefCell<DummySource>>,
    ranges: Rc<Vec<(f32, f32)>>,
    on_alarms_changed: AlarmsChanged,
}

impl MonitorController {
    pub fn new(seed: u64) -> Self {
        let (sensors, ranges) = demo_sensors();
        Self {
            model: SensorModel {
                monitor: Rc::new(RefCell::new(Monitor::new(sensors))),
                notify: Rc::new(ModelNotify::default()),
            },
            source: Rc::new(RefCell::new(DummySource::new(seed))),
            ranges: Rc::new(ranges),
            on_alarms_changed: Rc::new(RefCell::new(None)),
        }
    }

    /// センサーの一覧(Slint の Model)。
    pub fn sensors(&self) -> ModelRc<Sensor> {
        ModelRc::new(self.model.clone())
    }

    /// ダミーデータを 1 回分読み込む(定期更新のたびに呼ぶ)。
    pub fn tick(&self) {
        let values = self.source.borrow_mut().next_values(&self.ranges);
        self.apply(&values);
    }

    /// 値を反映する(テストでは決まった値を入れるために直接呼ぶ)。
    pub fn apply(&self, values: &[f32]) {
        let changed = self.model.monitor.borrow_mut().update(values);
        for row in changed {
            self.model.notify.row_changed(row);
        }
        self.alarms_changed();
    }

    pub fn acknowledge(&self, index: usize) {
        if self.model.monitor.borrow_mut().acknowledge(index) {
            self.model.notify.row_changed(index);
            self.alarms_changed();
        }
    }

    pub fn unacknowledged_alarms(&self) -> usize {
        self.model.monitor.borrow().unacknowledged_alarms()
    }

    /// 未確認の警報の数が変わるかもしれないときに呼ばれる関数を登録する。
    pub fn on_alarms_changed(&self, f: impl Fn(usize) + 'static) {
        *self.on_alarms_changed.borrow_mut() = Some(Rc::new(f));
    }

    fn alarms_changed(&self) {
        let count = self.unacknowledged_alarms();
        // 借用を外してから呼ぶ(呼ばれた側が登録し直しても二重借用にならない)
        let f = self.on_alarms_changed.borrow().clone();
        if let Some(f) = f {
            f(count);
        }
    }
}

#[derive(Clone)]
struct SensorModel {
    monitor: Rc<RefCell<Monitor>>,
    notify: Rc<ModelNotify>,
}

impl Model for SensorModel {
    type Data = Sensor;

    fn row_count(&self) -> usize {
        self.monitor.borrow().len()
    }

    fn row_data(&self, row: usize) -> Option<Sensor> {
        self.monitor.borrow().get(row).cloned()
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        self.notify.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    // UI もテスト用バックエンドも使わずに試せる
    #[test]
    fn acknowledge_updates_count_and_notifies() {
        let c = MonitorController::new(1);
        let seen = Rc::new(Cell::new(usize::MAX));
        c.on_alarms_changed({
            let seen = seen.clone();
            move |n| seen.set(n)
        });
        c.apply(&[41.0, 50.0, 1000.0]);
        assert_eq!(seen.get(), 1);
        c.acknowledge(0);
        assert_eq!(seen.get(), 0);
        assert!(c.sensors().row_data(0).unwrap().acknowledged);
    }
}
