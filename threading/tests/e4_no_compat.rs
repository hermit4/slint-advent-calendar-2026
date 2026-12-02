// Compat で包まずに、tokio の sleep を spawn_local の中で使うとどうなるか。
use std::time::Duration;
use threading::AppWindow;

#[test]
fn async_without_compat() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let _ui = AppWindow::new().unwrap();
    slint::spawn_local(async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        slint::quit_event_loop().unwrap();
    })
    .unwrap();
    let result = std::panic::catch_unwind(|| slint::run_event_loop_until_quit());
    match result {
        Ok(r) => println!("e4_no_compat: パニックしなかった: {r:?}"),
        Err(e) => {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            println!("e4_no_compat: パニックした: {msg}");
        }
    }
}
