// ワーカーは、最新の値だけを共有の変数に書く(既定は 10 万回。環境変数 N で変えられる)。
// UI 側が 16ms ごとに読んで反映する。最後の値を書いてから、UI がその値を反映するまでの遅れを測る。
use slint::ComponentHandle;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use threading::{AppWindow, Probe};

#[test]
fn latest_value_only() {
    let n: i64 = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000);
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let probe = Probe::start(Duration::from_millis(10));
    let latest = Arc::new(AtomicI64::new(-1));
    let done = Arc::new(AtomicBool::new(false));
    let updates = Arc::new(AtomicUsize::new(0));
    let last_sent = Arc::new(Mutex::new(None::<Instant>));

    let (l, d, ls) = (latest.clone(), done.clone(), last_sent.clone());
    let worker = std::thread::spawn(move || {
        let start = Instant::now();
        for i in 0..n {
            l.store(i, Ordering::Relaxed);
        }
        *ls.lock().unwrap() = Some(Instant::now());
        d.store(true, Ordering::Release);
        start.elapsed()
    });

    let shown = Arc::new(Mutex::new(None::<Instant>));
    let timer = slint::Timer::default();
    let (weak, l, d, u, sh) = (ui.as_weak(), latest.clone(), done.clone(), updates.clone(), shown.clone());
    timer.start(slint::TimerMode::Repeated, Duration::from_millis(16), move || {
        let v = l.load(Ordering::Relaxed);
        weak.unwrap().set_counter(v as i32);
        u.fetch_add(1, Ordering::Relaxed);
        if d.load(Ordering::Acquire) && v == n - 1 {
            *sh.lock().unwrap() = Some(Instant::now());
            slint::quit_event_loop().unwrap();
        }
    });
    slint::run_event_loop_until_quit().unwrap();
    let sent = worker.join().unwrap();
    let delay = shown.lock().unwrap().unwrap().saturating_duration_since(last_sent.lock().unwrap().unwrap());
    let (cnt, max) = probe.finish();
    println!(
        "e3_latest_only(N={n}): 書き込みに {}ms、最後の値を書いてから UI が反映するまで {}ms、UI での反映 {} 回、Timer の最大の間隔 {}ms(回数 {cnt})、最終値 {}",
        sent.as_millis(),
        delay.as_millis(),
        updates.load(Ordering::Relaxed),
        max.as_millis(),
        ui.get_counter()
    );
    assert_eq!(ui.get_counter(), (n - 1) as i32);
}
