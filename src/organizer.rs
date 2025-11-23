use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub fn organize_files(path: &Path, dry_run: bool) -> Result<()> {
    let entries = fs::read_dir(path).context("Failed to read directory")?;

    // Collect files first to know count
    let mut files_to_process = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            files_to_process.push(path);
        }
    }

    let total_files = files_to_process.len() as u64;
    if total_files == 0 {
        println!("{}", "No files found to organize.".yellow());
        return Ok(());
    }

    println!(
        "{}",
        format!("Found {} files to organize...", total_files).cyan()
    );

    let pb = ProgressBar::new(total_files);
    pb.set_style(
        ProgressStyle::default_bar()
            .template(
                "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta})",
            )
            .unwrap()
            .progress_chars("#>-"),
    );

    let mut category_map: HashMap<&str, Vec<&str>> = HashMap::new();
    category_map.insert(
        "Images",
        vec!["jpg", "jpeg", "png", "gif", "bmp", "svg", "webp"],
    );
    category_map.insert(
        "Documents",
        vec![
            "pdf", "doc", "docx", "txt", "md", "xls", "xlsx", "ppt", "pptx",
        ],
    );
    category_map.insert("Audio", vec!["mp3", "wav", "flac", "aac", "ogg"]);
    category_map.insert("Video", vec!["mp4", "mkv", "avi", "mov", "webm"]);
    category_map.insert("Archives", vec!["zip", "rar", "7z", "tar", "gz"]);
    category_map.insert(
        "Code",
        vec![
            "rs", "py", "js", "ts", "html", "css", "json", "c", "cpp", "h", "java",
        ],
    );

    for path in files_to_process {
        if let Some(extension) = path.extension() {
            if let Some(ext_str) = extension.to_str() {
                let ext_lower = ext_str.to_lowercase();
                let mut category = "Others";

                for (cat, exts) in &category_map {
                    if exts.contains(&ext_lower.as_str()) {
                        category = cat;
                        break;
                    }
                }

                let target_dir = path.parent().unwrap().join(category);
                let mut target_path = target_dir.join(path.file_name().unwrap());

                // Handle collisions
                if target_path.exists() {
                    let file_stem = path.file_stem().unwrap().to_string_lossy();
                    let extension = path.extension().unwrap().to_string_lossy();

                    // Get modification time
                    let metadata = fs::metadata(&path).context("Failed to get file metadata")?;
                    let modified: DateTime<Local> = metadata.modified()?.into();
                    let date_str = modified.format("%Y-%m-%d").to_string();

                    // Try with date first
                    let mut new_name = format!("{}_{}.{}", file_stem, date_str, extension);
                    target_path = target_dir.join(&new_name);

                    // If date-appended name also exists, append counter
                    let mut counter = 1;
                    while target_path.exists() {
                        new_name =
                            format!("{}_{} ({}).{}", file_stem, date_str, counter, extension);
                        target_path = target_dir.join(&new_name);
                        counter += 1;
                    }
                }

                if dry_run {
                    pb.println(format!(
                        "{} {:?} -> {:?}",
                        "WOULD MOVE:".yellow(),
                        path.file_name().unwrap(),
                        target_path.file_name().unwrap()
                    ));
                } else {
                    if !target_dir.exists() {
                        fs::create_dir(&target_dir)
                            .context("Failed to create category directory")?;
                    }
                    fs::rename(&path, &target_path).context("Failed to move file")?;
                }
            }
        }
        pb.inc(1);
    }

    pb.finish_with_message("Done");
    println!("{}", "Organization complete! 🚀".green().bold());

    Ok(())
}
