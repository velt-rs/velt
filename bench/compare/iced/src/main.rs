use iced::widget::{button, column, container, row, scrollable, text, text_input, Column};
use iced::{Element, Fill, Size};

#[derive(Default)]
struct App {
    count: i32,
    input: String,
}

#[derive(Debug, Clone)]
enum Message {
    Increment,
    Input(String),
}

impl App {
    fn update(&mut self, message: Message) {
        match message {
            Message::Increment => self.count += 1,
            Message::Input(s) => self.input = s,
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let sidebar = container(scrollable(Column::with_children((1..=50).map(|i| text(format!("Item {i}")).into())).spacing(8).padding(8)))
            .width(220)
            .height(Fill);

        let header = row![text("Compare App").size(24), container(text(format!("Count: {}", self.count))).width(Fill).align_right(Fill)]
            .padding(12);

        let toolbar = row![
            text_input("Type here...", &self.input).on_input(Message::Input).width(Fill),
            button("Increment").on_press(Message::Increment),
        ]
        .spacing(8);

        let cards = Column::with_children((0..6).map(|r| {
            row((0..4).map(|c| {
                let i = r * 4 + c + 1;
                container(column![text(format!("Card {i}")).size(18), text("First line of card text."), text("Second line of card text.")].spacing(4))
                    .padding(12)
                    .width(Fill)
                    .style(container::bordered_box)
                    .into()
            }))
            .spacing(12)
            .into()
        }))
        .spacing(12);

        row![sidebar, column![header, scrollable(column![toolbar, cards].spacing(12).padding(16)).height(Fill)].width(Fill)].into()
    }
}

fn main() -> iced::Result {
    iced::application(App::default, App::update, App::view)
        .title("Compare")
        .window_size(Size::new(960.0, 640.0))
        .run()
}
