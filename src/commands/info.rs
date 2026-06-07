use anyhow::Result;

use crate::client::HfClient;
use crate::display;

pub async fn run(client: &HfClient, id: &str, json: bool) -> Result<()> {
    let info = client.model_info(id).await?;

    if json {
        println!("{}", serde_json::to_string_pretty(&info)?);
    } else {
        display::print_model_info(&info);
    }

    Ok(())
}
