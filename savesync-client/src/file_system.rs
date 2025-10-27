use std::io;
use std::path::PathBuf;

pub fn scan_directory(path: PathBuf) -> io::Result<Vec<PathBuf>> {
    println!("Scanning directory: {:?}", path);
    let mut file_paths = Vec::new();

    let entries = std::fs::read_dir(&path)?;

    for entry in entries.flatten() {
        let entry_path = entry.path();
        if entry_path.is_file() {
            file_paths.push(entry_path);
        } else if entry_path.is_dir() {
            let nested_files = scan_directory(entry_path)?;
            file_paths.extend(nested_files);
        }
    }

    Ok(file_paths)
}

pub fn read_file_bytes(path: impl Into<PathBuf>) -> io::Result<Vec<u8>> {
    let path: PathBuf = path.into();
    std::fs::read(path)
}
