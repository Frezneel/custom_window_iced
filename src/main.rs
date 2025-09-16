use std::collections::BTreeMap;
use iced::{border, event, window, Background, Center, Color, Element, Event, Length, Shrink, Size, Subscription, Task, Theme};
use iced::theme::{palette};
use iced::widget::{button, column, container, row, svg, text, text_input, MouseArea};
use iced::widget::button::{Style};

fn main() -> iced::Result {
    iced::daemon(CustomWindow::title, CustomWindow::update, CustomWindow::view)
        .subscription(CustomWindow::event)
        .run_with(CustomWindow::new)
}

#[derive(Debug, Clone)]
enum Message {
    Minimize(window::Id),
    Maximize(window::Id),
    Quit(window::Id),
    EventOccured(Event),
    WindowOpened(window::Id),
    WindowDragged(window::Id),
}

#[derive(Default)]
struct CustomWindow {
    is_maximized: bool,
    is_minimize: bool,
    windows: BTreeMap<window::Id, Window>,
}

#[derive(Debug)]
struct Window{
    title: String,
    scale_input: String,
    current_scale: f64,
    theme: Theme,
}

impl CustomWindow {
    fn new() -> (Self, Task<Message>){
        let (_id, open) = window::open(window::Settings{
            size: Size::new(800.0, 600.0),
            position: Default::default(),
            min_size: None,
            max_size: None,
            visible: true,
            resizable: true,
            decorations: false,
            transparent: true,
            level: Default::default(),
            icon: None,
            platform_specific: Default::default(),
            exit_on_close_request: false,
        });
        (
            Self{
                is_maximized: false,
                is_minimize: false,
                windows: BTreeMap::new()
            },
            open.map(Message::WindowOpened)
        )
    }

    fn title(&self, window: window::Id) -> String {
        let title_window = window;
        format!("{} - Custom window", title_window)
    }

    fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            // Message::EventOccured(evt) => {
            //
            // },
            Message::Minimize(id) => {
                window::minimize(id, !self.is_minimize)
            },
            Message::Maximize(id) => {
                self.is_maximized = !self.is_maximized;
                window::maximize(id, self.is_maximized)
            },
            Message::Quit(id) => {
                self.windows.remove(&id);
                if self.windows.is_empty() {
                    iced::exit()
                }else {
                    Task::none()
                }
            },
            Message::EventOccured(_event) => {
                Task::none()
            },
            Message::WindowOpened(id) => {
                let window = Window::new(self.windows.len() + 1);
                let focus_input =text_input::focus(format!("input-{id}"));
                self.windows.insert(id, window);

                focus_input
            }
            Message::WindowDragged(id) => {
                window::drag(id)
            }
        }
    }

    fn view(&self, window: window::Id) -> Element<'_, Message> {
        let minimize_icon = svg::Handle::from_path("public/starter_icon/minimize_icon.svg");
        let maximize_icon = svg::Handle::from_path("public/starter_icon/maximize_icon.svg");
        let close_icon = svg::Handle::from_path("public/starter_icon/close_icon.svg");

        let title_bar = MouseArea::new(
            container(
                row![
                    text(format!("{} - Custom window", window)).width(Length::Fill),
                    button(
                        container(svg(minimize_icon.clone()).style(|y:&Theme, _z| {
                            let palette = y.extended_palette();
                            let style_svg = if palette.is_dark {
                                svg::Style{color: Color::WHITE.into()}}
                                else {svg::Style{color: Color::BLACK.into()}};
                                style_svg
                        }).width(16).height(16))
                        .center_x(Shrink)
                        .center_y(Shrink)
                    ).on_press(Message::Minimize(window)).style(|y: &Theme, z|{
                        let palette = y.extended_palette();
                        let base = styled(palette.secondary.base);
                        match z{
                            button::Status::Active => Style::default(),
                            button::Status::Pressed => {
                                Style{
                                    background: Some(Background::Color(palette.secondary.weak.color)),
                                    ..Style::default()
                                }
                            }
                            button::Status::Disabled => disabled(base),
                            button::Status::Hovered => {
                                button::Style{
                                    background: Some(Background::Color(palette.secondary.base.color)),
                                    ..Style::default()
                                }
                            }
                        }
                    }),
                    button(container(svg(maximize_icon).style(|y:&Theme, _z| {
                            let palette = y.extended_palette();
                            let style_svg = if palette.is_dark {
                                svg::Style{color: Color::WHITE.into()}}
                                else {svg::Style{color: Color::BLACK.into()}};
                                style_svg
                        }).width(16).height(16))
                        .center_x(Shrink)
                        .center_y(Shrink)
                    ).on_press(Message::Maximize(window)).style(|y: &Theme, z| {
                        let palette = y.extended_palette();
                        let base = styled(palette.secondary.base);
                        match z{
                            button::Status::Active => Style::default(),
                            button::Status::Pressed => {
                                button::Style{
                                    background: Some(Background::Color(palette.secondary.weak.color)),
                                    ..Style::default()
                                }
                            }
                            button::Status::Disabled => disabled(base),
                            button::Status::Hovered => {
                                button::Style{
                                    background: Some(Background::Color(palette.secondary.base.color)),
                                    ..Style::default()
                                }
                            }
                        }
                    }),
                     button(
                        container(svg(close_icon).style(|y:&Theme, z| {
                            let palette = y.extended_palette();
                            let style_svg = if palette.is_dark {
                                svg::Style{color: Color::WHITE.into()}}
                                else {svg::Style{color: Color::BLACK.into()}};
                            match z {
                                svg::Status::Idle => style_svg,
                                svg::Status::Hovered => svg::Style{color: Color::WHITE.into()},
                            }
                        }).width(16).height(16))
                        .center_x(Shrink)
                        .center_y(Shrink)
                    ).style(|y: &Theme, z| {
                        let palette = y.extended_palette();
                        let base = styled(palette.danger.base);
                        match z{
                            button::Status::Active => Style::default(),
                            button::Status::Pressed => {
                                button::Style{
                                    background: Some(Background::Color(palette.danger.weak.color)),
                                    ..Style::default()
                                }
                            }
                            button::Status::Disabled => disabled(base),
                            button::Status::Hovered => {
                                button::Style{
                                    background: Some(Background::Color(palette.danger.base.color)),
                                    ..Style::default()
                                }
                            }
                        }
                    }).on_press(Message::Quit(window)),
                ].align_y(Center),
            ).style(container::bordered_box)
        ).on_press(Message::WindowDragged(window));


        let content = container(
            column![
                title_bar,
                text("This is main content").size(30)
            ]
        );

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn event(&self) -> Subscription<Message> {
        event::listen().map(Message::EventOccured)
    }
}

impl Window {
    fn new(count: usize) -> Self {
        Self {
            title: format!("Window_{}", count),
            scale_input: "1.0".to_string(),
            current_scale: 1.0,
            theme: Theme::ALL[count % Theme::ALL.len()].clone(),
        }
    }
}

fn styled(pair: palette::Pair) -> Style {
    Style {
        background: Some(Background::Color(pair.color)),
        text_color: pair.text,
        border: border::rounded(2),
        ..Style::default()
    }
}

fn disabled(style: Style) -> Style {
    Style {
        background: style
            .background
            .map(|background| background.scale_alpha(0.5)),
        text_color: style.text_color.scale_alpha(0.5),
        ..style
    }
}
