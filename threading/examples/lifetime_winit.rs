//! 実際のバックエンド(winit)で、ウィンドウを drop した後と、イベントループが終わった後の動きを見る。
//! ディスプレイが要る(Xvfb でもよい)。`cargo run --locked --example lifetime_winit`
use slint::ComponentHandle;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use threading::{AppWindow, quit_after};

fn main() {
    let ui = AppWindow::new().unwrap();
    let weak = ui.as_weak();
    drop(ui);

    let called = Arc::new(AtomicBool::new(false));
    let c = called.clone();
    let sent = weak.upgrade_in_event_loop(move |_ui| c.store(true, Ordering::SeqCst));
    quit_after(Duration::from_millis(300));
    slint::run_event_loop_until_quit().unwrap();
    println!(
        "lifetime_winit: drop 後の upgrade_in_event_loop: 登録の結果={sent:?}、クロージャが呼ばれた={}",
        called.load(Ordering::SeqCst)
    );
    let ran = Arc::new(AtomicBool::new(false));
    let r = ran.clone();
    let after = slint::invoke_from_event_loop(move || r.store(true, Ordering::SeqCst));
    println!("lifetime_winit: イベントループ終了後の invoke_from_event_loop: {after:?}");
    println!("lifetime_winit: 終了直後に、クロージャが呼ばれたか={}", ran.load(Ordering::SeqCst));
    // もう一度イベントループを回すと、積まれていた関数が呼ばれるか
    quit_after(Duration::from_millis(200));
    slint::run_event_loop_until_quit().unwrap();
    println!("lifetime_winit: イベントループをもう一度回した後に、クロージャが呼ばれたか={}", ran.load(Ordering::SeqCst));
}
