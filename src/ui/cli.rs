use crate::{CityTemperatures, DaysForecast, Forecast};

fn print_weather(forecast: &Forecast) {
    let sunset = forecast.sunset.split('T').collect::<Vec<&str>>()[1];
    let sunrise = forecast.sunrise.split('T').collect::<Vec<&str>>()[1];

    println!("{}", forecast.date);
    println!("Température max: {}°C", forecast.temp_max);
    println!("Température min: {}°C", forecast.temp_min);
    println!("Index UV: {}", forecast.uv_index);
    println!("Lever du soleil: {}", sunrise);
    println!("Coucher du soleil: {}", sunset);
    println!("Précipitation: {} mm", forecast.rain);
    println!("Code: {}", forecast.weather_code);
    println!("Image: {}", forecast.image_url);
    println!("---");
}

pub fn print_weather_forecast(forecast: &DaysForecast) {
    println!(" ");
    println!("Prévisions pour {}", forecast.name);
    for day in &forecast.forecast {
        print_weather(day);
    }
}

pub fn print_current_temperatures(temp: &CityTemperatures) {
    println!("Hello, la température actuelle à {} est :", temp.name);
    println!(
        "Reelle: {}°C - Ressentie: {}°C",
        temp.temp, temp.apparent_temp
    );
}
