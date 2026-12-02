use iced::{theme, Background, Color, Element, Length, Theme, color};
use iced::alignment::Vertical::Center;
use iced::widget::{button, column, row, scrollable, text, text_input};
use iced::widget::button::{Status, Style};
use iced::widget::scrollable::{Direction, Scrollbar};
use crate::database;

#[derive(Default)]
pub struct App {
    path: Vec<String>,
    input_word: String,
}

#[derive(Clone)]
pub enum Message {
    WordClicked(String, usize),
    WordDeleteClicked(String),
    WordInputChanged(String),
    WordSubmitted,
    Deselect,
}

impl App {
    pub fn style(_state: &App, _theme: &Theme) -> theme::Style {
        theme::Style {
            background_color: color!(0x24273A),
            text_color: Color::WHITE,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::WordClicked(word, index) => {
                self.path.truncate(index);
                self.path.push(word.clone());
            },
            Message::WordDeleteClicked(word) => {
                if let Some(index) = self.path.iter().position(|path_word| path_word == &word) {
                    self.path.truncate(index);
                }
                match database::remove_word(&word) {
                    Ok(_) => {},
                    Err(err) => println!("{}", err),
                }
            },
            Message::WordInputChanged(text) => {
                self.input_word = text;
            },
            Message::WordSubmitted => {
                if let Some(last) = self.path.last() {
                    match database::connect_words(last, &self.input_word) {
                        Ok(_) => self.input_word.clear(),
                        Err(err) => println!("{}", err),
                    }
                } else  {
                    match database::add_word(&self.input_word) {
                        Ok(_) => self.input_word.clear(),
                        Err(err) => println!("{}", err),
                    }
                }
            },
            Message::Deselect => {
                self.path.clear();
            }
        }
    }

    fn make_deselect_button(&self) -> Element<'static, Message> {
        let enabled = !self.path.is_empty();

        button("Deselect")
            .on_press_maybe(enabled.then_some(Message::Deselect))
            .into()
    }

    fn make_word_input(&self) -> Element<'static, Message> {
        text_input("New word", &self.input_word)
            .on_input(Message::WordInputChanged)
            .on_submit(Message::WordSubmitted)
            .into()
    }

    fn color_from_status(r: f32, g: f32, b: f32, status: &Status) -> Color {
        match status {
            Status::Active => Color::from_rgb(r, g, b),
            Status::Hovered => Color::from_rgb(r * 1.1, g * 1.1, b * 1.1),
            Status::Pressed => Color::from_rgb(r * 1.2, g * 1.2, b * 1.2),
            Status::Disabled => Color::from_rgb(r * 0.5, g * 0.5, b * 0.5),
        }
    }

    fn make_word_widget(&self, word: &String, index: usize) -> Element<'static, Message> {
        let word_in_path = match self.path.get(index) {
            Some(path_word) => path_word == word,
            None => false,
        };

        let last_word_in_path = match self.path.last() {
            Some(path_word) => path_word == word,
            None => false,
        };

        row![
            button(text(word.clone()))
                .style(move |_, status| Style{
                    background: Some(Background::Color(match word_in_path {
                        true => match last_word_in_path {
                            true => Self::color_from_status(0.45, 0.45, 0.65, &status),
                            false => Self::color_from_status(0.3, 0.3, 0.5, &status),
                        },
                        false => Self::color_from_status(0.2, 0.2, 0.5,  &status),
                    })),
                    text_color: Color::WHITE,
                    border: Default::default(),
                    shadow: Default::default(),
                    snap: false,
                })
                .width(100.0)
                .on_press(Message::WordClicked(word.clone(), index)),

            button(
                text("×")
                    .height(Length::Fill)
                    .align_y(Center)
            )
                .style(move |_, status| Style{
                    background: Some(Background::Color(match word_in_path {
                        true => match last_word_in_path {
                            true => Self::color_from_status(0.4, 0.4, 0.6, &status),
                            false => Self::color_from_status(0.25, 0.25, 0.45, &status),
                        },
                        false => Self::color_from_status(0.15, 0.15, 0.35, &status),
                    })),
                    text_color: Color::from_rgb(0.7, 0.7, 0.7),
                    border: Default::default(),
                    shadow: Default::default(),
                    snap: false,
                })
                .height(Length::Fill)
                .padding([0.0, 8.0])
                .on_press(Message::WordDeleteClicked(word.clone())),
        ].height(Length::Shrink).into()
    }

    fn make_words_column(&self, words: &Vec<String>, index: usize) -> Element<'static, Message> {
        scrollable(
            column(words.iter().map(|word| self.make_word_widget(word, index)))
                .spacing(2)
        )
            .direction(Direction::Vertical(Scrollbar::new().width(2).scroller_width(2)))
            .into()
    }

    fn make_all_word_column(&self) -> Element<'static, Message> {
        match database::get_all_words() {
            Ok(words) => self.make_words_column(&words, 0),
            Err(err) => text(err.to_string()).into(),
        }
    }

    fn make_word_column(&self, word: &String, index: usize) -> Element<'static, Message> {
        match database::find_connections(word) {
            Ok(words) => self.make_words_column(&words, index + 1),
            Err(err) => text(err.to_string()).into(),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let columns = self.path
            .iter()
            .enumerate()
            .map(|(index, word)| self.make_word_column(word, index));

        column![
            row![
                self.make_deselect_button(),
                self.make_word_input(),
            ].spacing(10),

            scrollable(
                row![
                    self.make_all_word_column(),
                    row(columns).spacing(2),
                ].spacing(2)
            )
                .direction(Direction::Horizontal(Scrollbar::new().width(2).scroller_width(2)))
                .width(Length::Fill)
                .height(Length::Fill)
        ].spacing(10).padding(10).into()
    }
}
