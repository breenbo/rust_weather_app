use clap::Parser;
use thiserror::Error;

mod api;
mod ui;

#[derive(Parser, Debug)]
#[command(name = "Weather rust")]
#[command(about = "Check weather in any city from cli")]
#[command(version, about)]
struct Args {
    name: Option<String>,
}

#[derive(Error, Debug)]
enum Error {
    #[error("City not found")]
    NoCityFound(String),
    #[error("Request failed: {0}")]
    NetworkErr(#[from] reqwest::Error),
    #[error("Failed to parse json")]
    JsonErr(#[from] serde_json::Error),
    #[error("TUI error")]
    TuiErr(#[from] color_eyre::eyre::Report),
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let args = Args::parse();

    // simple cli app
    if let Some(name) = args.name {
        let res = api::get_weather(&name).await;

        match res {
            Ok(res) => res.display(),

            Err(Error::NoCityFound(name)) => println!("City not found for: {}", name),
            Err(Error::NetworkErr(e)) => println!("Network error: {}", e),
            Err(Error::JsonErr(e)) => println!("Json error: {}", e),
            _ => println!("Unknown error"),
        }

        let fc = api::get_forecast(&name).await?;
        fc.display();
    } else {
        // launch the tui app if no argument
        ui::tui::launch_tui()?;
    }

    Ok(())
}

struct CityTemperatures {
    name: String,
    temp: f32,
    apparent_temp: f32,
}

impl CityTemperatures {
    fn display(&self) {
        ui::cli::print_current_temperatures(self);
    }
}

struct Forecast {
    date: String,
    temp_max: f32,
    temp_min: f32,
    uv_index: f32,
    sunset: String,
    sunrise: String,
    rain: f32,
    weather_code: String,
    image_url: String,
}

struct DaysForecast {
    name: String,
    forecast: Vec<Forecast>,
}
impl DaysForecast {
    fn display(&self) {
        ui::cli::print_weather_forecast(self);
    }
}
