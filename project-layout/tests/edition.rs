// ウィンドウを表示せずに、同じ中身の部品がエディションごとにどう違うかを調べる。
slint::include_modules!();

#[test]
fn edition_changes_default_of_property_set_only_by_states() {
    i_slint_backend_testing::init_no_event_loop();
    let new = NewProbeWindow::new().unwrap();
    let old = OldProbeWindow::new().unwrap();
    println!(
        "1.19: {}px, 1.18(ライブラリ): {}px",
        new.get_probe_height(),
        old.get_probe_height()
    );
    // 1.19: どの state も当てはまらない間、height は既定のまま(親の高さ 100px)
    assert_eq!(new.get_probe_height(), 100.0);
    // 1.18: 0px
    assert_eq!(old.get_probe_height(), 0.0);
}
