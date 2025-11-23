# File Manager CLI (Rust)

A simple and beautiful CLI tool to organize your files into categories.

## Features
- 📂 **Categorization**: Automatically sorts files into `Images`, `Documents`, `Video`, `Audio`, `Archives`, `Code`, and `Others`.
- 🛡️ **Safe**: Never overwrites existing files. If a file with the same name exists, it appends the modification date (e.g., `image_2023-11-23.jpg`).
- 💅 **Beautiful**: Colorful output and progress bars.
- 🎮 **Interactive**: Easy-to-use menu if you don't like remembering commands.
- 🧪 **Dry Run**: Preview changes before they happen.

## Installation (Global Access)

To run this app from anywhere on your computer:

1.  Navigate to the project directory:
    ```bash
    cd /Users/w-boonprakom/Documents/rust-cli-project
    ```
2.  Install it using Cargo:
    ```bash
    cargo install --path .
    ```
3.  Now you can run it from any folder by typing:
    ```bash
    file-manager
    ```

## Usage

### Interactive Mode (Easiest)
Just run the command without arguments:
```bash
file-manager
```
You will see a menu to choose what you want to do.

### Command Line Mode

#### Dry Run (Recommended first)
Check what will happen without moving any files:
```bash
file-manager organize --path /path/to/your/files --dry-run
```

#### Organize Files
Actually move the files:
```bash
file-manager organize --path /path/to/your/files
```

### Examples

Organize the current directory:
```bash
file-manager organize --path .
```
