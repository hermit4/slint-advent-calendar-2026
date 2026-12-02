//! 実際のバックエンド(winit)で、更新の洪水の影響を見る。ウィンドウを表示する(Xvfb でよい)。
//! `N=100000 cargo run --release --locked --example flood_winit -- invoke|latest`
//! invoke: 更新ごとに upgrade_in_event_loop。latest: 最新値だけ共有し、16ms の Timer で読む(ワーカーは約 1 秒続く)。
use slint::ComponentHandle;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use threading::{AppWindow, Probe};

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_else(|| "invoke".into());
    let n: i64 = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000);
    let ui = AppWindow::new().unwrap();
    ui.show().unwrap();
    let probe = Probe::start(Duration::from_millis(10));
    let last_sent = Arc::new(Mutex::new(None::<Instant>));
    let last_shown = Arc::new(Mutex::new(None::<Instant>));
    let _timer;
    let t0 = Instant::now();
    if mode == "invoke" {
        let (weak, ls, lw) = (ui.as_weak(), last_sent.clone(), last_shown.clone());
        std::thread::spawn(move || {
            for i in 0..n {
                let lw = lw.clone();
                weak.upgrade_in_event_loop(move |ui| {
                    ui.set_counter(i as i32);
                    if i == n - 1 {
                        *lw.lock().unwrap() = Some(Instant::now());
                        slint::quit_event_loop().unwrap();
                    }
                })
                .unwrap();
            }
            *ls.lock().unwrap() = Some(Instant::now());
        });
    } else {
        let latest = Arc::new(AtomicI64::new(-1));
        let done = Arc::new(AtomicBool::new(false));
        let (l, d, ls) = (latest.clone(), done.clone(), last_sent.clone());
        std::thread::spawn(move || {
            // 約 1 秒かけて、N 回書く(1 回ごとに短く待つ)
            let per = Duration::from_secs(1).as_nanos() as u64 / n as u64;
            let start = Instant::now();
            for i in 0..n {
                l.store(i, Ordering::Relaxed);
                while (start.elapsed().as_nanos() as u64) < per * (i as u64 + 1) {
                    std::hint::spin_loop();
                }
            }
            *ls.lock().unwrap() = Some(Instant::now());
            d.store(true, Ordering::Release);
        });
        let (weak, l, d, lw) = (ui.as_weak(), latest, done, last_shown.clone());
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
            let v = l.load(Ordering::Relaxed);
            weak.unwrap().set_counter(v as i32);
            if d.load(Ordering::Acquire) && v == n - 1 {
                *lw.lock().unwrap() = Some(Instant::now());
                slint::quit_event_loop().unwrap();
            }
        });
        _timer = timer;
    }
    slint::run_event_loop_until_quit().unwrap();
    let total = t0.elapsed();
    let delay = last_shown.lock().unwrap().unwrap().saturating_duration_since(last_sent.lock().unwrap().unwrap());
    let (cnt, max) = probe.finish();
    println!(
        "flood_winit({mode}, N={n}): 全体 {}ms、最後の値を送ってから反映まで {}ms、Timer の最大の間隔 {}ms(回数 {cnt})",
        total.as_millis(), delay.as_millis(), max.as_millis()
    );
}
