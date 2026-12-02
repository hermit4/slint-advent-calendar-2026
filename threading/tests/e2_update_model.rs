// ワーカーから、一覧(VecModel)を更新する。Model は UI スレッドの中だけで触る。
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use threading::{AppWindow, quit_after};

#[test]
fn update_model_from_worker() {
    i_slint_backend_testing::init_integration_test_with_system_time();
    let ui = AppWindow::new().unwrap();
    ui.set_readings(ModelRc::from(Rc::new(VecModel::<i32>::default())));

    let ui_thread = std::thread::current().id();
    let report = Arc::new(Mutex::new((true, Vec::new())));
    let (weak, r) = (ui.as_weak(), report.clone());
    let worker = std::thread::spawn(move || {
        // ワーカーでは、upgrade() は None になる
        r.lock().unwrap().0 = weak.upgrade().is_none();
        for i in 0..5 {
            let r = r.clone();
            weak.upgrade_in_event_loop(move |ui| {
                // このクロージャは、UI のスレッドで動く
                r.lock().unwrap().1.push(std::thread::current().id() == ui_thread);
                let model = ui.get_readings();
                model.as_any().downcast_ref::<VecModel<i32>>().unwrap().push(i);
            })
            .unwrap();
        }
    });
    quit_after(Duration::from_millis(500));
    slint::run_event_loop_until_quit().unwrap();
    worker.join().unwrap();

    let (upgrade_is_none, on_ui_thread) = report.lock().unwrap().clone();
    println!(
        "e2: ワーカーでの upgrade() は None={upgrade_is_none}、クロージャが UI スレッドで動いた={on_ui_thread:?}、行数={}",
        ui.get_readings().row_count()
    );
    assert!(upgrade_is_none);
    assert!(on_ui_thread.iter().all(|b| *b) && on_ui_thread.len() == 5);
    assert_eq!(ui.get_readings().row_count(), 5);
}
