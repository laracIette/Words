mod app;
mod database;

use app::{App};

pub fn main() -> Result<(), Box<dyn std::error::Error>> {
    database::init()?;

    iced::application(App::default, App::update, App::view)
        .style(App::style)
        .run()?;

    Ok(())
}
