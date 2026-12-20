use iced::widget::{button, column, row, text, text_input};
use iced::{Element, Task};

#[derive(Default)]
struct CounterApp {
    count: i32,
    name: String,
    message: String,
}

#[derive(Debug, Clone)]
enum Message {
    Decrement,
    Increment,
    NameChanged(String),
    SaveName,
}

fn update(app: &mut CounterApp, message: Message) -> Task<Message> {
    match message {
        Message::Decrement => app.count -= 1,
        Message::Increment => app.count += 1,
        Message::NameChanged(name) => app.name = name,
        Message::SaveName => {
            app.message = if app.name.trim().is_empty() {
                "이름을 먼저 입력하세요.".to_owned()
            } else {
                format!("안녕하세요, {}님!", app.name.trim())
            };
        }
    }

    Task::none()
}

fn view(app: &CounterApp) -> Element<'_, Message> {
    column![
        text("iced 상태 관리 예제").size(28),
        row![
            button("-").on_press(Message::Decrement),
            text(format!("카운트: {}", app.count)).size(20),
            button("+").on_press(Message::Increment),
        ]
        .spacing(12),
        text_input("이름을 입력하세요", &app.name).on_input(Message::NameChanged),
        button("인사하기").on_press(Message::SaveName),
        text(&app.message),
    ]
    .padding(24)
    .spacing(16)
    .into()
}

fn main() -> iced::Result {
    iced::application("iced 카운터", update, view).run()
}
