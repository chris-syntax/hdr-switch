use std::fs;
use std::path::PathBuf;

fn main() {
    let home_dir = match std::env::var("HOME") {
        Ok(dir) => dir,
        Err(_) => {
            eprintln!("Error: HOME environment variable not set");
            std::process::exit(1);
        }
    };

    let file1 = PathBuf::from(&home_dir)
        .join(".config")
        .join("hypr")
        .join("monitors.conf");
    let file2 = PathBuf::from(&home_dir)
        .join(".config")
        .join("hypr")
        .join("monitors.conf.disabled");

    // Check if at least one file exists
    let file1_exists = file1.exists();
    let file2_exists = file2.exists();

    if !file1_exists && !file2_exists {
        eprintln!("Error: Neither file exists:");
        eprintln!("  {}", file1.display());
        eprintln!("  {}", file2.display());
        std::process::exit(1);
    }

    // Read contents of both files
    let content1 = if file1_exists {
        match fs::read_to_string(&file1) {
            Ok(content) => Some(content),
            Err(e) => {
                eprintln!("Error: Failed to read {}: {}", file1.display(), e);
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    let content2 = if file2_exists {
        match fs::read_to_string(&file2) {
            Ok(content) => Some(content),
            Err(e) => {
                eprintln!("Error: Failed to read {}: {}", file2.display(), e);
                std::process::exit(1);
            }
        }
    } else {
        None
    };

    // Write swapped contents back to files
    // This preserves the file inodes, so file watchers should detect the changes
    if let Some(ref content) = content2 {
        if let Err(e) = fs::write(&file1, content) {
            eprintln!("Error: Failed to write to {}: {}", file1.display(), e);
            std::process::exit(1);
        }
    } else if file1_exists {
        // If file2 doesn't exist but file1 does, remove file1
        if let Err(e) = fs::remove_file(&file1) {
            eprintln!("Error: Failed to remove {}: {}", file1.display(), e);
            std::process::exit(1);
        }
    }

    if let Some(ref content) = content1 {
        if let Err(e) = fs::write(&file2, content) {
            eprintln!("Error: Failed to write to {}: {}", file2.display(), e);
            std::process::exit(1);
        }
    } else if file2_exists {
        // If file1 doesn't exist but file2 does, remove file2
        if let Err(e) = fs::remove_file(&file2) {
            eprintln!("Error: Failed to remove {}: {}", file2.display(), e);
            std::process::exit(1);
        }
    }

    println!("Successfully swapped files:");
    println!("  {} <-> {}", file1.display(), file2.display());
}

