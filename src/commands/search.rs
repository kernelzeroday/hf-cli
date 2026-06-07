use anyhow::Result;

use crate::client::HfClient;
use crate::display;

pub async fn run(
    client: &HfClient,
    query: Option<&str>,
    pipeline: Option<&str>,
    library: Option<&str>,
    sort: Option<&str>,
    limit: u32,
    json: bool,
) -> Result<()> {
    let results = client.search(query, pipeline, library, sort, limit).await?;

    if json {
        println!("{}", serde_json::to_string_pretty(&results)?);
    } else {
        display::print_search_results(&results);
    }

    Ok(())
}
