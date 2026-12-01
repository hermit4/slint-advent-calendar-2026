//! センサーモニタのロジック(UI に依存しない)。
//!
//! - 値から警告の段階を判定する
//! - 固定シードのダミーデータを作る
//! - センサーの状態を持ち、更新された行を返す

/// 警告の段階。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Level {
    #[default]
    Normal,
    Warning,
    Alarm,
}

/// しきい値(上限側だけを見る簡単なもの)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Threshold {
    pub warning: f32,
    pub alarm: f32,
}

impl Threshold {
    pub fn judge(&self, value: f32) -> Level {
        if value >= self.alarm {
            Level::Alarm
        } else if value >= self.warning {
            Level::Warning
        } else {
            Level::Normal
        }
    }
}

/// 1 つのセンサーの状態。
#[derive(Clone, Debug, PartialEq)]
pub struct Sensor {
    pub name: String,
    pub unit: String,
    pub value: f32,
    pub threshold: Threshold,
    pub level: Level,
    /// 警報を確認済みか。段階が変わると false に戻る。
    pub acknowledged: bool,
}

impl Sensor {
    pub fn new(name: &str, unit: &str, threshold: Threshold) -> Self {
        Self {
            name: name.into(),
            unit: unit.into(),
            value: 0.0,
            threshold,
            level: Level::Normal,
            acknowledged: false,
        }
    }

    /// 警報を確認できるか(警報で、まだ確認していない)。確認の可否の判断はここだけに置く。
    pub fn can_acknowledge(&self) -> bool {
        self.level == Level::Alarm && !self.acknowledged
    }
}

/// センサーの一覧と、その更新。
#[derive(Debug, Default)]
pub struct Monitor {
    sensors: Vec<Sensor>,
}

impl Monitor {
    pub fn new(sensors: Vec<Sensor>) -> Self {
        Self { sensors }
    }

    pub fn len(&self) -> usize {
        self.sensors.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sensors.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&Sensor> {
        self.sensors.get(index)
    }

    /// 新しい値を反映し、表示が変わる行の番号を返す。
    pub fn update(&mut self, values: &[f32]) -> Vec<usize> {
        let mut changed = Vec::new();
        for (i, (sensor, &value)) in self.sensors.iter_mut().zip(values).enumerate() {
            let level = sensor.threshold.judge(value);
            if level != sensor.level {
                // 段階が変わったら、確認済みの印を外す
                sensor.acknowledged = false;
            }
            if value != sensor.value || level != sensor.level {
                changed.push(i);
            }
            sensor.value = value;
            sensor.level = level;
        }
        changed
    }

    /// 警報を確認済みにする。警報でない行や、範囲外の番号なら false。
    pub fn acknowledge(&mut self, index: usize) -> bool {
        match self.sensors.get_mut(index) {
            Some(s) if s.can_acknowledge() => {
                s.acknowledged = true;
                true
            }
            _ => false,
        }
    }

    /// 未確認の警報の数(= 確認できる警報の数)。確認の条件を変えるときは、この数の意味も見直す。
    pub fn unacknowledged_alarms(&self) -> usize {
        self.sensors.iter().filter(|s| s.can_acknowledge()).count()
    }
}

/// 固定シードのダミーデータ(線形合同法)。同じシードなら毎回同じ値になる。
#[derive(Debug, Clone)]
pub struct DummySource {
    state: u64,
}

impl DummySource {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_unit(&mut self) -> f32 {
        // Knuth(MMIX)の定数
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.state >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// 各センサーの「中心値 ± 幅」の範囲で値を作る。
    pub fn next_values(&mut self, ranges: &[(f32, f32)]) -> Vec<f32> {
        ranges
            .iter()
            .map(|&(center, spread)| {
                let v = center + (self.next_unit() * 2.0 - 1.0) * spread;
                (v * 10.0).round() / 10.0
            })
            .collect()
    }
}

/// デモで使うセンサーの構成と、ダミーデータの範囲。
pub fn demo_sensors() -> (Vec<Sensor>, Vec<(f32, f32)>) {
    (
        vec![
            Sensor::new(
                "温度",
                "℃",
                Threshold {
                    warning: 35.0,
                    alarm: 40.0,
                },
            ),
            Sensor::new(
                "湿度",
                "%",
                Threshold {
                    warning: 70.0,
                    alarm: 85.0,
                },
            ),
            Sensor::new(
                "気圧",
                "hPa",
                Threshold {
                    warning: 1030.0,
                    alarm: 1040.0,
                },
            ),
        ],
        vec![(33.0, 9.0), (60.0, 20.0), (1013.0, 20.0)],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn monitor() -> Monitor {
        Monitor::new(vec![Sensor::new(
            "温度",
            "℃",
            Threshold {
                warning: 35.0,
                alarm: 40.0,
            },
        )])
    }

    #[test]
    fn judge_boundaries() {
        let t = Threshold {
            warning: 35.0,
            alarm: 40.0,
        };
        assert_eq!(t.judge(34.9), Level::Normal);
        assert_eq!(t.judge(35.0), Level::Warning);
        assert_eq!(t.judge(40.0), Level::Alarm);
    }

    #[test]
    fn update_reports_changed_rows_only() {
        let mut m = monitor();
        assert_eq!(m.update(&[20.0]), vec![0]);
        assert_eq!(m.update(&[20.0]), Vec::<usize>::new());
    }

    #[test]
    fn acknowledge_only_alarms() {
        let mut m = monitor();
        m.update(&[36.0]);
        assert!(!m.acknowledge(0), "警告は確認の対象外");
        m.update(&[41.0]);
        assert_eq!(m.unacknowledged_alarms(), 1);
        assert!(m.acknowledge(0));
        assert!(!m.acknowledge(0), "二重に確認しない");
        assert_eq!(m.unacknowledged_alarms(), 0);
        assert!(!m.acknowledge(5), "範囲外");
    }

    #[test]
    fn can_acknowledge_only_unacknowledged_alarms() {
        let mut m = monitor();
        m.update(&[20.0]);
        assert!(!m.get(0).unwrap().can_acknowledge(), "正常");
        m.update(&[36.0]);
        assert!(!m.get(0).unwrap().can_acknowledge(), "警告");
        m.update(&[41.0]);
        assert!(m.get(0).unwrap().can_acknowledge(), "未確認の警報");
        m.acknowledge(0);
        assert!(!m.get(0).unwrap().can_acknowledge(), "確認済みの警報");
    }

    #[test]
    fn new_alarm_clears_acknowledgement() {
        let mut m = monitor();
        m.update(&[41.0]);
        m.acknowledge(0);
        m.update(&[20.0]);
        m.update(&[42.0]);
        assert_eq!(m.unacknowledged_alarms(), 1);
    }

    #[test]
    fn dummy_source_is_deterministic() {
        let (_, ranges) = demo_sensors();
        let a = DummySource::new(42).next_values(&ranges);
        let b = DummySource::new(42).next_values(&ranges);
        assert_eq!(a, b);
        for (v, (c, s)) in a.iter().zip(&ranges) {
            assert!((c - s..=c + s).contains(v), "{v} が範囲外");
        }
    }
}
