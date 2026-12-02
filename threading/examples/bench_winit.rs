//! winit(ウィンドウ表示)での測定用のプログラム。scripts/bench.sh から呼ばれる。
//! 使い方: bench_winit <モード> [送信頻度 Hz(0 = 全力)]   環境変数: D(測定秒、既定 3)、WARM(ウォームアップ秒、既定 1)、N(全力送信の回数、既定 100000)
//!
//! モード:
//!   idle / stage1 / stage2 / stage3 : Timer の最大の間隔の原因の切り分け(下の段階。ワーカーなし)
//!     idle = 測定用の 10ms の Timer だけ / stage1 = +16ms の Timer(何もしない) / stage2 = +共有変数の読み出し / stage3 = +プロパティの更新
//!   latest : stage3 + ワーカーが最新値を共有変数に書く(頻度は第 2 引数)
//!   invoke : ワーカーが更新ごとに upgrade_in_event_loop を呼ぶ(頻度は第 2 引数)
//!   ui-block / worker-block : 300ms 後に、UI スレッドで / ワーカーで、1 秒の sleep
//!   async-await / async-block : 300ms 後に、spawn_local の中で tokio の sleep を await / std::thread::sleep を実行
//! 出力: key=value の 1 行(bench ...)。時間は、ウォームアップ後の測定開始からの値。
use slint::ComponentHandle;
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::*};
use std::sync::Arc;
use std::time::{Duration, Instant};
use threading::AppWindow;

#[derive(Default)]
struct Stats {
    sent: AtomicUsize,
    applied: AtomicUsize, // UI スレッドで、プロパティを更新した回数
    sum_ns: AtomicU64,    // 送信(または書き込み)から、プロパティ更新までの時間の合計
    max_ns: AtomicU64,
    send_ns: AtomicU64,  // ワーカーが送信(書き込み)に使った時間
    final_ns: AtomicU64, // 最後の値の送信(書き込み)から、そのプロパティ更新までの時間
    done: AtomicBool,
}

thread_local! { static KEEP: RefCell<Vec<slint::Timer>> = RefCell::new(Vec::new()); }
fn keep(t: slint::Timer) { KEEP.with(|k| k.borrow_mut().push(t)); }
fn env<T: std::str::FromStr>(k: &str, d: T) -> T { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

fn pace(start: Instant, i: u64, rate: u64) {
    if rate > 0 {
        let target = start + Duration::from_nanos(i * 1_000_000_000 / rate);
        while Instant::now() < target { std::hint::spin_loop(); }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).cloned().unwrap_or_else(|| "idle".into());
    let rate: u64 = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
    let dur = Duration::from_secs_f64(env("D", 3.0));
    let warm = Duration::from_secs_f64(env("WARM", 1.0));
    let n: u64 = env("N", 100_000);
    let base = Instant::now();
    let st = Arc::new(Stats::default());
    let ui = AppWindow::new().unwrap();
    ui.show().unwrap();

    let (weak, st2, mode2) = (ui.as_weak(), st.clone(), mode.clone());
    slint::Timer::single_shot(warm, move || {
        let t_start = Instant::now();
        // 測定用の Timer(10ms)。間隔の最大値と、送信済みと更新済みの差(キューの滞留の目安)を記録する
        let gap = std::rc::Rc::new(RefCell::new((Instant::now(), Duration::ZERO, 0usize, 0usize)));
        let (g, s, m) = (gap.clone(), st2.clone(), mode2.clone());
        let probe = slint::Timer::default();
        probe.start(slint::TimerMode::Repeated, Duration::from_millis(10), move || {
            let now = Instant::now();
            let mut g = g.borrow_mut();
            let d = now - g.0;
            g.0 = now;
            g.1 = g.1.max(d);
            g.2 += 1;
            if m == "invoke" {
                g.3 = g.3.max(s.sent.load(Relaxed).saturating_sub(s.applied.load(Relaxed)));
            }
            if s.done.load(Acquire) {
                let ap = s.applied.load(Relaxed);
                let sent = s.sent.load(Relaxed);
                let send_s = s.send_ns.load(Relaxed) as f64 / 1e9;
                let mean_us = if ap > 0 { s.sum_ns.load(Relaxed) as f64 / ap as f64 / 1e3 } else { 0.0 };
                println!(
                    "bench mode={m} rate={rate} dur={:.2} sent={sent} send_s={send_s:.3} actual_hz={:.0} applied={ap} gap_max_ms={:.1} gap_n={} backlog_max={} delay_mean_us={mean_us:.0} delay_max_ms={:.2} final_ms={:.2}",
                    t_start.elapsed().as_secs_f64(),
                    if send_s > 0.0 { sent as f64 / send_s } else { 0.0 },
                    g.1.as_secs_f64() * 1e3,
                    g.2,
                    g.3,
                    s.max_ns.load(Relaxed) as f64 / 1e6,
                    s.final_ns.load(Relaxed) as f64 / 1e6
                );
                slint::quit_event_loop().unwrap();
            }
        });
        keep(probe);

        let ui_weak = weak.clone();
        let st = st2.clone();
        let end_after = |d: Duration, st: Arc<Stats>| {
            let t = slint::Timer::default();
            t.start(slint::TimerMode::SingleShot, d, move || st.done.store(true, Release));
            keep(t);
        };
        match mode2.as_str() {
            "idle" => end_after(dur, st),
            "stage1" | "stage2" | "stage3" => {
                let t = slint::Timer::default();
                let level = mode2.as_bytes()[5] - b'0';
                let (shared, mut c) = (Arc::new(AtomicU64::new(0)), 0i32);
                t.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
                    if level >= 2 { let _ = shared.load(Relaxed); }
                    if level >= 3 { c += 1; ui_weak.unwrap().set_counter(c); }
                });
                keep(t);
                end_after(dur, st);
            }
            "latest" => {
                let seq = Arc::new(AtomicU64::new(0));
                let wtime = Arc::new(AtomicU64::new(0));
                let wdone = Arc::new(AtomicBool::new(false));
                let last_write = Arc::new(AtomicU64::new(0));
                let (sq, wt, wd, lw, s) = (seq.clone(), wtime.clone(), wdone.clone(), last_write.clone(), st.clone());
                std::thread::spawn(move || {
                    let start = Instant::now();
                    let mut i = 0u64;
                    while start.elapsed() < dur {
                        pace(start, i, rate);
                        i += 1;
                        wt.store(base.elapsed().as_nanos() as u64, Relaxed);
                        sq.store(i, Relaxed);
                        s.sent.store(i as usize, Relaxed);
                    }
                    s.send_ns.store(start.elapsed().as_nanos() as u64, Relaxed);
                    lw.store(i, Relaxed);
                    wd.store(true, Release);
                });
                let t = slint::Timer::default();
                let (s, mut last) = (st.clone(), 0u64);
                t.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
                    let v = seq.load(Relaxed);
                    let tw = wtime.load(Relaxed);
                    if v != last {
                        last = v;
                        ui_weak.unwrap().set_counter(v as i32);
                        s.applied.fetch_add(1, Relaxed);
                        let age = (base.elapsed().as_nanos() as u64).saturating_sub(tw);
                        s.sum_ns.fetch_add(age, Relaxed);
                        s.max_ns.fetch_max(age, Relaxed);
                    }
                    if wdone.load(Acquire) && v == last_write.load(Relaxed) {
                        s.final_ns.store((base.elapsed().as_nanos() as u64).saturating_sub(tw), Relaxed);
                        s.done.store(true, Release);
                    }
                });
                keep(t);
            }
            "invoke" => {
                let s = st.clone();
                std::thread::spawn(move || {
                    let start = Instant::now();
                    let mut i = 0u64;
                    loop {
                        if (rate == 0 && i >= n) || (rate > 0 && start.elapsed() >= dur) { break; }
                        pace(start, i, rate);
                        let t_send = base.elapsed().as_nanos() as u64;
                        let s2 = s.clone();
                        weak.upgrade_in_event_loop(move |ui| {
                            ui.set_counter(i as i32);
                            let lat = (base.elapsed().as_nanos() as u64).saturating_sub(t_send);
                            s2.applied.fetch_add(1, Relaxed);
                            s2.sum_ns.fetch_add(lat, Relaxed);
                            s2.max_ns.fetch_max(lat, Relaxed);
                        })
                        .unwrap();
                        s.sent.fetch_add(1, Relaxed);
                        i += 1;
                    }
                    s.send_ns.store(start.elapsed().as_nanos() as u64, Relaxed);
                    let t_last = base.elapsed().as_nanos() as u64;
                    let s2 = s.clone();
                    weak.upgrade_in_event_loop(move |_| {
                        s2.final_ns.store((base.elapsed().as_nanos() as u64).saturating_sub(t_last), Relaxed);
                        s2.done.store(true, Release);
                    })
                    .unwrap();
                });
            }
            "ui-block" | "worker-block" | "async-await" | "async-block" => {
                let m = mode2.clone();
                let s = st.clone();
                let t = slint::Timer::default();
                let weak = ui_weak.clone();
                t.start(slint::TimerMode::SingleShot, Duration::from_millis(300), move || {
                    let one = Duration::from_millis(1000);
                    match m.as_str() {
                        "ui-block" => std::thread::sleep(one),
                        "worker-block" => {
                            let w = weak.clone();
                            std::thread::spawn(move || {
                                std::thread::sleep(one);
                                w.upgrade_in_event_loop(|ui| ui.set_status("完了".into())).unwrap();
                            });
                        }
                        "async-await" => {
                            let w = weak.clone();
                            slint::spawn_local(async_compat::Compat::new(async move {
                                tokio::time::sleep(one).await;
                                w.unwrap().set_status("完了".into());
                            }))
                            .unwrap();
                        }
                        _ => {
                            let w = weak.clone();
                            slint::spawn_local(async move {
                                std::thread::sleep(one); // async の中で、ブロックする呼び出し
                                w.unwrap().set_status("完了".into());
                            })
                            .unwrap();
                        }
                    }
                });
                keep(t);
                end_after(Duration::from_millis(2000), s);
            }
            other => panic!("unknown mode {other}"),
        }
    });
    slint::run_event_loop_until_quit().unwrap();
}
