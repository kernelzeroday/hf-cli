use owo_colors::OwoColorize;

use crate::models::*;

fn format_count(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}k", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_params(n: u64) -> String {
    if n >= 1_000_000_000 {
        format!("{:.1}B", n as f64 / 1_000_000_000.0)
    } else if n >= 1_000_000 {
        format!("{:.0}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.0}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

fn format_bytes(n: u64) -> String {
    const TB: u64 = 1_000_000_000_000;
    const GB: u64 = 1_000_000_000;
    const MB: u64 = 1_000_000;
    if n >= TB {
        format!("{:.1} TB", n as f64 / TB as f64)
    } else if n >= GB {
        format!("{:.1} GB", n as f64 / GB as f64)
    } else if n >= MB {
        format!("{:.0} MB", n as f64 / MB as f64)
    } else {
        format!("{n} B")
    }
}

fn colored_pipeline(tag: &str) -> String {
    match tag {
        "text-generation" => tag.green().to_string(),
        "text2text-generation" => tag.green().to_string(),
        "image-classification" => tag.magenta().to_string(),
        "image-text-to-text" => tag.magenta().to_string(),
        "text-to-image" => tag.magenta().to_string(),
        "object-detection" => tag.magenta().to_string(),
        "automatic-speech-recognition" => tag.cyan().to_string(),
        "text-to-speech" => tag.cyan().to_string(),
        "audio-classification" => tag.cyan().to_string(),
        "feature-extraction" => tag.blue().to_string(),
        "fill-mask" => tag.blue().to_string(),
        "sentence-similarity" => tag.blue().to_string(),
        "translation" => tag.yellow().to_string(),
        "summarization" => tag.yellow().to_string(),
        "question-answering" => tag.yellow().to_string(),
        "any-to-any" => tag.red().to_string(),
        _ => tag.white().to_string(),
    }
}

fn relative_time(iso: &str) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let parsed = iso.split('T').next().and_then(|date| {
        let parts: Vec<&str> = date.split('-').collect();
        if parts.len() != 3 {
            return None;
        }
        let y: i64 = parts[0].parse().ok()?;
        let m: i64 = parts[1].parse().ok()?;
        let d: i64 = parts[2].parse().ok()?;
        let days = (y - 1970) * 365 + (y - 1969) / 4 - (y - 1901) / 100 + (y - 1601) / 400;
        let month_days = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
        let mut total = days + month_days.get((m - 1) as usize).copied()? + d - 1;
        if m > 2 && (y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)) {
            total += 1;
        }
        Some(total * 86400)
    });

    let then_secs = match parsed {
        Some(s) => s as u64,
        None => return iso.to_string(),
    };

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if now_secs < then_secs {
        return iso.to_string();
    }

    let diff = now_secs - then_secs;
    let hours = diff / 3600;
    let days = diff / 86400;
    let months = days / 30;
    let years = days / 365;

    if hours < 1 {
        "just now".to_string()
    } else if hours < 24 {
        format!("{hours}h ago")
    } else if days < 30 {
        if days == 1 { "1 day ago".to_string() } else { format!("{days}d ago") }
    } else if months < 12 {
        if months == 1 { "1 month ago".to_string() } else { format!("{months}mo ago") }
    } else if years == 1 {
        "1 year ago".to_string()
    } else {
        format!("{years}y ago")
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let mut end = max - 1;
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}…", &s[..end])
    }
}

pub fn print_search_results(models: &[Model]) {
    if models.is_empty() {
        eprintln!("No results found.");
        return;
    }

    for (i, m) in models.iter().enumerate() {
        if i > 0 {
            println!();
        }

        let mut line = m.id.bold().to_string();
        if let Some(ref p) = m.pipeline_tag {
            line.push_str(&format!("  {}", colored_pipeline(p)));
        }
        println!("{line}");

        let mut meta = Vec::new();
        meta.push(format!("{} {}", "▼".dimmed(), format_count(m.downloads)));
        meta.push(format!("{} {}", "♥".dimmed(), format_count(m.likes)));
        if let Some(ref lib) = m.library_name {
            meta.push(lib.dimmed().to_string());
        }
        if let Some(ref t) = m.last_modified.as_ref().or(m.created_at.as_ref()) {
            meta.push(relative_time(t).dimmed().to_string());
        }
        println!("  {}", meta.join(" · "));
    }
}

pub fn print_model_info(info: &ModelInfo) {
    println!("{}", info.id.bold());
    println!();

    if let Some(ref author) = info.author {
        println!("{}  {}", "Author:".dimmed(), author);
    }
    if let Some(ref p) = info.pipeline_tag {
        println!("{}    {}", "Task:".dimmed(), colored_pipeline(p));
    }
    if let Some(ref lib) = info.library_name {
        println!("{} {}", "Library:".dimmed(), lib);
    }

    if let Some(ref cd) = info.card_data {
        if let Some(ref lic) = cd.license {
            println!("{} {}", "License:".dimmed(), lic);
        }
    }

    if let Some(ref gated) = info.gated {
        match gated {
            serde_json::Value::Bool(true) => println!("{}  gated", "Access:".dimmed()),
            serde_json::Value::String(s) if s != "false" => {
                println!("{}  gated ({})", "Access:".dimmed(), s)
            }
            _ => {}
        }
    }

    println!();

    let mut stats = Vec::new();
    stats.push(format!("{} downloads", format_count(info.downloads)));
    stats.push(format!("{} likes", format_count(info.likes)));
    if let Some(ref st) = info.safetensors {
        if let Some(total) = st.total {
            stats.push(format!("{} params", format_params(total)));
        }
    }
    if let Some(storage) = info.used_storage {
        stats.push(format!("{} storage", format_bytes(storage)));
    }
    println!("{}", stats.join(" · "));

    if let Some(ref t) = info.last_modified {
        println!("{} {}", "Updated:".dimmed(), relative_time(t));
    }
    if let Some(ref t) = info.created_at {
        println!("{} {}", "Created:".dimmed(), relative_time(t));
    }
    println!();

    let interesting_tags: Vec<&str> = info
        .tags
        .iter()
        .filter(|t| {
            !t.starts_with("arxiv:")
                && !t.starts_with("base_model:")
                && !t.starts_with("license:")
                && !t.starts_with("region:")
                && *t != "endpoints_compatible"
                && *t != "text-generation-inference"
                && *t != "eval-results"
        })
        .map(|s| s.as_str())
        .collect();
    if !interesting_tags.is_empty() {
        println!(
            "{}  {}",
            "Tags:".dimmed(),
            truncate(&interesting_tags.join(", "), 100)
        );
    }

    if !info.siblings.is_empty() {
        let notable: Vec<&str> = info
            .siblings
            .iter()
            .map(|s| s.rfilename.as_str())
            .filter(|f| {
                f.ends_with(".safetensors")
                    || f.ends_with(".bin")
                    || f.ends_with(".gguf")
                    || *f == "config.json"
                    || *f == "tokenizer.json"
            })
            .collect();
        let total = info.siblings.len();
        if !notable.is_empty() {
            println!(
                "{} {} ({} total)",
                "Files:".dimmed(),
                truncate(&notable.join(", "), 80),
                total
            );
        } else {
            println!("{} {} files", "Files:".dimmed(), total);
        }
    }

    println!(
        "\n{}  https://huggingface.co/{}",
        "View:".dimmed(),
        info.id
    );
}

pub fn print_trending(entries: &[TrendingEntry]) {
    if entries.is_empty() {
        eprintln!("No trending models found.");
        return;
    }

    for (i, e) in entries.iter().enumerate() {
        let r = &e.repo_data;
        let mut parts = vec![
            format!("{:>3}", i + 1).dimmed().to_string(),
            r.id.bold().to_string(),
        ];

        if let Some(ref p) = r.pipeline_tag {
            parts.push(colored_pipeline(p));
        }
        if let Some(params) = r.num_parameters {
            parts.push(format!("{}p", format_params(params)).dimmed().to_string());
        }
        parts.push(format!("▼{}", format_count(r.downloads)).dimmed().to_string());
        parts.push(format!("♥{}", format_count(r.likes)).dimmed().to_string());

        println!("{}", parts.join("  "));
    }
}
