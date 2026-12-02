//! changed ハンドラが動くタイミングの確認(winit、Xvfb でよい)。Slint のバージョンを変えて比べるための例。
//! 結果: 設定の直後 / 次のクロージャ / 次の Timer(16ms 後)で、changed ハンドラの結果(seen-counter)を読む。
//! invoke_from_event_loop の中での設定と、spawn_local の中での設定の両方を試す。
use slint::ComponentHandle;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use threading::AppWindow;

fn main() {
    let ui = AppWindow::new().unwrap();
    ui.show().unwrap();
    let r: Arc<Mutex<Vec<String>>> = Arc::default();

    // 1) invoke_from_event_loop の中で設定する
    let (weak, r1) = (ui.as_weak(), r.clone());
    slint::invoke_from_event_loop(move || {
        let ui = weak.unwrap();
        ui.set_counter(1);
        let now = ui.get_seen_counter();
        let (weak2, r2) = (weak.clone(), r1.clone());
        slint::invoke_from_event_loop(move || {
            let next = weak2.unwrap().get_seen_counter();
            r2.lock().unwrap().push(format!("invoke: 設定の直後={now}、次のクロージャ={next}"));
        })
        .unwrap();
    })
    .unwrap();

    // 2) spawn_local の中で設定する(.await をまたぐ)
    let (weak, r2) = (ui.as_weak(), r.clone());
    slint::Timer::single_shot(Duration::from_millis(100), move || {
        let r3 = r2.clone();
        slint::spawn_local(async move {
            let ui = weak.unwrap();
            ui.set_counter(2);
            let now = ui.get_seen_counter();
            // 設定の直後と、50ms 後の Timer で読む
            let weak2 = weak.clone();
            slint::Timer::single_shot(Duration::from_millis(50), move || {
                r3.lock().unwrap().push(format!("spawn_local: 設定の直後={now}、50ms 後の Timer={}", weak2.unwrap().get_seen_counter()));
            });
        })
        .unwrap();
    });
    slint::Timer::single_shot(Duration::from_millis(400), || slint::quit_event_loop().unwrap());
    slint::run_event_loop_until_quit().unwrap();
    for l in r.lock().unwrap().iter() { println!("changed_winit: {l}"); }
}
