mod client;
mod commands;
mod display;
mod models;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "hf-cli",
    about = "Search and browse the Hugging Face model hub from the terminal.",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Search for models
    Search {
        /// Search query (multiple words allowed)
        query: Vec<String>,

        /// Filter by pipeline/task (text-generation, image-classification, etc.)
        #[arg(long, short)]
        pipeline: Option<String>,

        /// Filter by library (transformers, diffusers, etc.)
        #[arg(long, short = 'L')]
        library: Option<String>,

        /// Sort order (downloads, likes, lastModified, createdAt)
        #[arg(long, short)]
        sort: Option<String>,

        /// Max number of results
        #[arg(long, short, default_value = "20")]
        limit: u32,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show detailed info about a model
    Info {
        /// Model ID (e.g. meta-llama/Llama-3.1-8B)
        id: String,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show trending models
    Trending {
        /// Max number of results
        #[arg(long, short)]
        limit: Option<usize>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = client::HfClient::new()?;

    match cli.command {
        Commands::Search {
            query,
            pipeline,
            library,
            sort,
            limit,
            json,
        } => {
            let q = query.join(" ");
            let q = if q.is_empty() { None } else { Some(q) };
            commands::search::run(
                &client,
                q.as_deref(),
                pipeline.as_deref(),
                library.as_deref(),
                sort.as_deref(),
                limit,
                json,
            )
            .await
        }
        Commands::Info { id, json } => commands::info::run(&client, &id, json).await,
        Commands::Trending { limit, json } => commands::trending::run(&client, limit, json).await,
    }
}
