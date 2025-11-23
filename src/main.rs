mod organizer;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::*;
use dialoguer::{Input, Select, theme::ColorfulTheme};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "file-manager")]
#[command(about = "A CLI tool to manage and organize files", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Organize files in a directory based on extensions
    Organize {
        /// The path to organize (defaults to current directory)
        #[arg(short, long, default_value = ".")]
        path: PathBuf,

        /// Run without making changes
        #[arg(short, long)]
        dry_run: bool,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Organize { path, dry_run }) => {
            organizer::organize_files(path, *dry_run)?;
        }
        None => {
            // Interactive Mode
            println!("{}", "Welcome to File Manager CLI! 📂".cyan().bold());

            let selections = &[
                "Organize Current Directory",
                "Organize Specific Path",
                "Dry Run Current Directory",
                "Dry Run Specific Path",
                "Exit",
            ];

            let selection = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("What would you like to do?")
                .default(0)
                .items(&selections[..])
                .interact()?;

            match selection {
                0 => {
                    let path = PathBuf::from(".");
                    organizer::organize_files(&path, false)?;
                }
                1 => {
                    let input: String = Input::with_theme(&ColorfulTheme::default())
                        .with_prompt("Enter the path to organize")
                        .interact_text()?;
                    let path = PathBuf::from(input);
                    organizer::organize_files(&path, false)?;
                }
                2 => {
                    let path = PathBuf::from(".");
                    organizer::organize_files(&path, true)?;
                }
                3 => {
                    let input: String = Input::with_theme(&ColorfulTheme::default())
                        .with_prompt("Enter the path to dry run")
                        .interact_text()?;
                    let path = PathBuf::from(input);
                    organizer::organize_files(&path, true)?;
                }
                _ => println!("Exiting..."),
            }
        }
    }

    Ok(())
}
