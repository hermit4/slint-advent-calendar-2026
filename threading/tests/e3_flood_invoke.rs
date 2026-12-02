// ワーカーが、更新のたびに invoke_from_event_loop を呼ぶ(既定は 10 万回。環境変数 N で変えられる)。
// 知りたいのは、ワーカーが最後の値を送ってから、UI がその値を反映するまでの遅れ。
use slint::ComponentHandle;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use threading::{AppWindow, Probe};

#[test]
fn flood_with_invoke() {
    let n: i32 = std::env::var("N").ok().and_then(|v| v.parse().ok()).unwrap_or(100_000);
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    let probe = Probe::start(Duration::from_millis(10));
    let applied = Arc::new(AtomicUsize::new(0));
    let last_sent = Arc::new(Mutex::new(None::<Instant>));
    let last_shown = Arc::new(Mutex::new(None::<Instant>));
    let (weak, a, ls, lw) = (ui.as_weak(), applied.clone(), last_sent.clone(), last_shown.clone());
    let worker = std::thread::spawn(move || {
        let start = Instant::now();
        for i in 0..n {
            let (a, lw) = (a.clone(), lw.clone());
            weak.upgrade_in_event_loop(move |ui| {
                ui.set_counter(i);
                a.fetch_add(1, Ordering::Relaxed);
                if i == n - 1 {
                    *lw.lock().unwrap() = Some(Instant::now());
                    slint::quit_event_loop().unwrap();
                }
            })
            .unwrap();
        }
        *ls.lock().unwrap() = Some(Instant::now());
        start.elapsed()
    });
    slint::run_event_loop_until_quit().unwrap();
    let sent = worker.join().unwrap();
    let delay = last_shown.lock().unwrap().unwrap().saturating_duration_since(last_sent.lock().unwrap().unwrap());
    let (cnt, max) = probe.finish();
    println!(
        "e3_flood_invoke(N={n}): 送信に {}ms、最後の値を送ってから UI が反映するまで {}ms、UI での反映 {} 回、Timer の最大の間隔 {}ms(回数 {cnt})、最終値 {}",
        sent.as_millis(),
        delay.as_millis(),
        applied.load(Ordering::Relaxed),
        max.as_millis(),
        ui.get_counter()
    );
    assert_eq!(applied.load(Ordering::Relaxed), n as usize);
}
