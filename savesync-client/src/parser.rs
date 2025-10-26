use std::path::{PathBuf};

pub fn scan_directory(path: PathBuf) -> Vec<PathBuf> {
    println!("Scanning directory: {:?}", path);
    let mut file_paths = Vec::new();
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                file_paths.push(PathBuf::from(path));
            } else if path.is_dir() {
                let mut nested_files = scan_directory(path);
                file_paths.append(&mut nested_files);
            }
        }
    }
    file_paths
}

pub fn get_file_content(path: String) -> Vec<u8> {
    std::fs::read(path).unwrap_or_default()
}

