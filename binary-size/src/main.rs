// Slint のバイナリサイズ比較用のサンプル(Slint Advent Calendar 2026)
slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let weak = app.as_weak();
    app.on_increment(move || {
        if let Some(app) = weak.upgrade() {
            app.set_counter(app.get_counter() + 1);
        }
    });
    app.run()
}
