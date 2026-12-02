//! スレッドと非同期の確認用の部品。
//!
//! 「UI が固まる」を、見た目ではなく数値で示すために、短い周期の Timer の実際の間隔を記録する。
//! 間隔の最大値が大きいほど、イベントループが長く止まっていたことになる。
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

slint::include_modules!();

/// 一定の周期で動く Timer の、実際の間隔を記録する。
pub struct Probe {
    timer: slint::Timer,
    gaps: Rc<RefCell<Vec<Duration>>>,
}

impl Probe {
    pub fn start(period: Duration) -> Self {
        let gaps = Rc::new(RefCell::new(Vec::new()));
        let last = Rc::new(RefCell::new(Instant::now()));
        let timer = slint::Timer::default();
        let (g, l) = (gaps.clone(), last.clone());
        timer.start(slint::TimerMode::Repeated, period, move || {
            let now = Instant::now();
            let mut last = l.borrow_mut();
            g.borrow_mut().push(now - *last);
            *last = now;
        });
        Self { timer, gaps }
    }

    /// 記録を止めて、(回数, 間隔の最大値)を返す。
    pub fn finish(self) -> (usize, Duration) {
        self.timer.stop();
        let gaps = self.gaps.borrow();
        (gaps.len(), gaps.iter().copied().max().unwrap_or_default())
    }
}

/// 指定の時間が経ったら、イベントループを終了する(確認用)。
pub fn quit_after(duration: Duration) {
    slint::Timer::single_shot(duration, || {
        slint::quit_event_loop().unwrap();
    });
}
