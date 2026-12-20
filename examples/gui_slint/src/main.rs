slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    let weak_app = app.as_weak();

    app.on_increment(move || {
        if let Some(app) = weak_app.upgrade() {
            app.set_counter(app.get_counter() + 1);
        }
    });

    app.run()
}
