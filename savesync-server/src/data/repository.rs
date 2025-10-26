use std::path::Path;

use anyhow::Result;
use tokio::fs;

pub trait FileRepositoryTrait {
    async fn create_file(path: impl AsRef<Path>, data: &[u8]) -> Result<()>;
}

pub struct FileRepository;
impl FileRepositoryTrait for FileRepository {
    async fn create_file(path: impl AsRef<Path>, data: &[u8]) -> Result<()> {
        let path = path.as_ref();

        // Create parent directories if they don't exist
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Write the file
        fs::write(path, data).await?;

        Ok(())
    }
}
