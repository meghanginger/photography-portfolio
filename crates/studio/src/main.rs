//! `studio`, the publishing tool for the photography site. See SPEC.md section 4.

mod build;
mod content;
mod images;
mod manifest;
mod new_post;
mod publish;
mod settings;

use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(version, about = "Publishing tool for the photography site")]
struct Cli {
    /// The repo folder. By default, the nearest folder upwards that holds content/.
    #[arg(long, global = true)]
    root: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create content/posts/<slug>/index.md from a template, as a draft
    New { slug: String },
    /// Make the public images for new or changed photos and update the manifest
    Build,
    /// Build, upload new images to R2, then commit and push content
    Publish,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let root = match cli.root {
        Some(root) => root,
        None => content::find_root(&std::env::current_dir()?)?,
    };

    match cli.command {
        Commands::New { slug } => {
            let today = jiff::ZonedDateTime::now().date();
            let file = new_post::new_post(&root, &slug, today)?;
            println!("Created {}", file.display());
            println!("Put the photos beside it, then run: studio build");
        }
        Commands::Build => build::build(&root)?.print(),
        Commands::Publish => publish::publish(&root)?,
    }
    Ok(())
}
