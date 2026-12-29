mod swdm;

use std::{env, time::Duration};

use anyhow::Result;
use futures_util::{StreamExt, stream::abortable};
use serde_json::Value;
use thirtyfour::bidi::events::ResponseCompleted;
use thirtyfour::prelude::*;
use tokio::{task, time};

use crate::swdm::get_average_emissions_per_page_view;

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let url = &args[1];

    let mut caps = DesiredCapabilities::firefox();
    caps.enable_bidi()?;

    let driver = WebDriver::managed(caps).await?;
    let bidi = driver.bidi().await?;

    let events = bidi.subscribe::<ResponseCompleted>().await?;
    let (mut events, abort_handle) = abortable(events);
    let mut total_bytes = 0;

    driver.goto(url).await?;

    task::spawn(async move {
        time::sleep(Duration::from_secs(3)).await;
        abort_handle.abort();
    });

    while let Some(entry) = events.next().await {
        if entry.response.url.starts_with("data:") {
            continue;
        }

        let body_size_serde = entry.response.extra.get("bodySize").unwrap_or_default();
        let body_size: i64 = match body_size_serde {
            Value::Number(num) => num.as_i64().unwrap_or_default(),
            _ => 0,
        };

        println!("loaded: {} / {} bytes", entry.response.url, body_size,);

        total_bytes += body_size;
    }

    println!("{}", "-".repeat(80));
    println!("Total transferred data: {} bytes", total_bytes);
    println!(
        "Average CO2: {:.4} gCO2/view",
        get_average_emissions_per_page_view(total_bytes)
    );
    println!("{}", "-".repeat(80));

    Ok(())
}
