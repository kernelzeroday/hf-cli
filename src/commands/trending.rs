use anyhow::Result;

use crate::client::HfClient;
use crate::display;

pub async fn run(client: &HfClient, limit: Option<usize>, json: bool) -> Result<()> {
    let mut entries = client.trending().await?;

    if let Some(limit) = limit {
        entries.truncate(limit);
    }

    if json {
        println!("{}", serde_json::to_string_pretty(&entries)?);
    } else {
        display::print_trending(&entries);
    }

    Ok(())
}
