//! Print end credits from Patreon and YouTube membership exports.

use std::path::{Path, PathBuf};

use anyhow::{ensure, Context, Result};
use clap::Parser;
use fast_strip_ansi::strip_ansi_string;
use serde::{de::DeserializeOwned, Deserialize};
use unicode_width::UnicodeWidthStr;

const LINK: &str = "https://ysap.sh/patreon";
const PATREON_TIERS: &[(&str, u32)] = &[
    // name, color (ANSI 256), from most to least expensive
    ("/usr/bin/env bash", 162),
    ("/bin/bash", 167),
    ("/bin/sh", 179),
];
const YOUTUBE_LEVEL: &str = "/bin/yt";
const YOUTUBE_COLOR: u32 = 81;
const COLUMNS: usize = 3;
const WIDTH: usize = 25;

#[derive(Parser)]
#[command(
    about = "Print member shoutouts from Patreon and YouTube CSV exports"
)]
struct Args {
    /// Patreon membership export
    #[arg(long, value_name = "CSV")]
    patreon: PathBuf,

    /// YouTube membership export
    #[arg(long, value_name = "CSV")]
    youtube: PathBuf,
}

#[derive(Deserialize)]
struct PatreonMember {
    #[serde(rename = "Name")]
    name: String,
    #[serde(rename = "Patron Status")]
    patron_status: Option<String>,
    #[serde(rename = "Tier")]
    tier: Option<String>,
    #[serde(rename = "Additional Details")]
    additional_details: Option<String>,
}

impl PatreonMember {
    fn styled_name(&self) -> String {
        let name = self.additional_details.as_deref().unwrap_or(&self.name);
        let name = name.replace("\\e", "\x1b").replace("\x1b#8", "<<E>>");
        format!("{}{}", name, rst())
    }
}

#[derive(Deserialize)]
struct YouTubeMember {
    #[serde(rename = "Member")]
    name: String,
    #[serde(rename = "Current level")]
    level: String,
}

fn read_export<T: DeserializeOwned>(
    path: &Path,
    platform: &str,
    required_columns: &[&str],
) -> Result<Vec<T>> {
    let mut reader = csv::Reader::from_path(path).with_context(|| {
        format!("opening {platform} CSV {}", path.display())
    })?;
    let read_error = || format!("reading {platform} CSV {}", path.display());
    let headers = reader.headers().with_context(read_error)?;
    for column in required_columns {
        ensure!(
            headers.iter().any(|header| header == *column),
            "{platform} CSV {} is missing the {column:?} column",
            path.display()
        );
    }

    reader.deserialize().collect::<csv::Result<_>>().with_context(read_error)
}

fn color256(n: u32) -> String {
    format!("\x1b[38;5;{}m", n)
}
fn rst() -> &'static str {
    "\x1b[0m"
}
fn dim() -> &'static str {
    "\x1b[2m"
}

fn render_tier(tier: &str, platform: &str, color: u32, names: &[String]) {
    println!(
        "{}{tier} - {platform}{} {}({} members){}",
        color256(color),
        rst(),
        dim(),
        names.len(),
        rst()
    );

    let mut column = 0;
    for name in names {
        let double_height = name.contains("\x1b#3") || name.contains("\x1b#4");
        let width = strip_ansi_string(name).width();
        if double_height || name.contains('\n') || width >= WIDTH {
            if column != 0 {
                println!();
                column = 0;
            }
            if double_height {
                println!("\n{name}\n");
            } else {
                println!("{name}");
            }
        } else if column == COLUMNS - 1 {
            println!("{name}");
            column = 0;
        } else {
            print!("{name}{:padding$}", "", padding = WIDTH - width);
            column += 1;
        }
    }
    if column != 0 {
        println!();
    }
    println!();
}

fn main() -> Result<()> {
    let args = Args::parse();
    let patreon = read_export::<PatreonMember>(
        &args.patreon,
        "Patreon",
        &["Name", "Patron Status", "Tier"],
    )?;
    let youtube = read_export::<YouTubeMember>(
        &args.youtube,
        "YouTube",
        &["Member", "Current level"],
    )?;

    let mut patreon_count = 0;
    for (tier, color) in PATREON_TIERS {
        let names: Vec<_> = patreon
            .iter()
            .filter(|m| {
                m.patron_status.as_deref() == Some("Active patron")
                    && m.tier.as_deref() == Some(tier)
            })
            .map(PatreonMember::styled_name)
            .collect();
        render_tier(tier, "Patreon", *color, &names);
        patreon_count += names.len();
    }

    let youtube_names: Vec<String> = youtube
        .iter()
        .filter(|m| m.level == YOUTUBE_LEVEL)
        .map(|m| {
            strip_ansi_string(&m.name)
                .chars()
                .filter(|c| !c.is_control())
                .collect()
        })
        .collect();
    let youtube_count = youtube_names.len();
    render_tier(YOUTUBE_LEVEL, "YouTube", YOUTUBE_COLOR, &youtube_names);

    let total = patreon_count + youtube_count;
    println!(
        "{}total: {total} memberships ({patreon_count} Patreon, {youtube_count} YouTube){}",
        dim(),
        rst()
    );
    println!("{}patreon: {}{}{}{}", dim(), rst(), color256(6), LINK, rst());

    Ok(())
}
