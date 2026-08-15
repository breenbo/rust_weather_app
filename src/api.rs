use serde::Deserialize;
use std::collections::HashMap;

use crate::{CityTemperatures, DaysForecast, Error, Forecast};

#[derive(Deserialize)]
struct DailyForecast {
    time: Vec<String>,
    temperature_2m_max: Vec<f32>,
    temperature_2m_min: Vec<f32>,
    uv_index_max: Vec<f32>,
    sunset: Vec<String>,
    sunrise: Vec<String>,
    rain_sum: Vec<f32>,
    weather_code: Vec<u8>,
}

#[derive(Deserialize)]
struct ResForecast {
    daily: DailyForecast,
}

#[derive(Deserialize)]
struct Current {
    temperature_2m: f32,
    apparent_temperature: f32,
}
#[derive(Deserialize)]
struct WeatherResponse {
    current: Current,
}

#[derive(Deserialize)]
struct WeatherCodeDetails {
    description: String,
    image: String,
}
#[derive(Deserialize)]
struct WeatherCodesDaily {
    day: WeatherCodeDetails,
}

type WeatherCodeMap = HashMap<u8, WeatherCodesDaily>;

pub async fn get_forecast(name: &str) -> Result<DaysForecast, Error> {
    let loc = get_lat_lon(name).await?;

    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&daily=temperature_2m_max,temperature_2m_min,uv_index_max,sunset,sunrise,rain_sum,weather_code&timezone=Europe%2FBerlin",
        loc.lat, loc.lon
    );
    let res = reqwest::get(url).await?;
    let res_json = res.json::<ResForecast>().await?;
    let mut forecast = Vec::new();

    let weather_codes_str = include_str!("assets/weather_code.json");
    let weather_codes_map = serde_json::from_str::<WeatherCodeMap>(weather_codes_str)?;

    for i in 0..res_json.daily.time.len() {
        let daily_code = res_json.daily.weather_code[i];
        let (weather_code, image_url) = match weather_codes_map.get(&daily_code) {
            Some(code) => (code.day.description.clone(), code.day.image.clone()),
            None => ("".to_string(), "".to_string()),
        };

        let fc = Forecast {
            date: res_json.daily.time[i].clone(),
            temp_max: res_json.daily.temperature_2m_max[i],
            temp_min: res_json.daily.temperature_2m_min[i],
            uv_index: res_json.daily.uv_index_max[i],
            sunset: res_json.daily.sunset[i].clone(),
            sunrise: res_json.daily.sunrise[i].clone(),
            rain: res_json.daily.rain_sum[i],
            weather_code,
            image_url,
        };

        forecast.push(fc)
    }

    let res = DaysForecast {
        name: loc.name,
        forecast,
    };

    Ok(res)
}

pub async fn get_weather(name: &str) -> Result<CityTemperatures, Error> {
    let loc = get_lat_lon(name).await?;

    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,apparent_temperature",
        loc.lat, loc.lon
    );
    let res = reqwest::get(url).await?;

    // let full = res.text().await?;
    // println!("{:?}", full);
    let j = res.json::<WeatherResponse>().await?;

    let r = CityTemperatures {
        name: loc.name,
        temp: j.current.temperature_2m,
        apparent_temp: j.current.apparent_temperature,
    };

    Ok(r)
}

#[derive(Deserialize, Debug)]
struct Location {
    name: String,
    lat: String,
    lon: String,
}
async fn get_lat_lon(city: &str) -> Result<Location, Error> {
    let client = reqwest::Client::builder()
        .user_agent("MonApplication/1.0 (contact@email.com)")
        .build()?;
    let url = format!(
        "https://nominatim.openstreetmap.org/search?city={}&format=json",
        city
    );

    let mut j = client
        .get(url)
        .send()
        .await?
        .json::<Vec<Location>>()
        .await?;

    if j.is_empty() {
        return Err(Error::NoCityFound(city.to_string()));
    }

    let loc = j.remove(0);
    Ok(loc)
}
