use gtk::prelude::*;
use gtk::{Application, ApplicationWindow, Button};
use std::cell::Cell;
use std::rc::Rc;

fn main() {
    let app = Application::builder()
        .application_id("com.example.gtk4counter")
        .build();

    app.connect_activate(|app| {
        let count = Rc::new(Cell::new(0));
        let button = Button::with_label("카운트: 0");
        let button_count = Rc::clone(&count);

        button.connect_clicked(move |button| {
            let next_count = button_count.get() + 1;
            button_count.set(next_count);
            button.set_label(&format!("카운트: {next_count}"));
        });

        let window = ApplicationWindow::builder()
            .application(app)
            .title("GTK4 카운터")
            .default_width(360)
            .default_height(180)
            .child(&button)
            .build();

        window.present();
    });

    app.run();
}
