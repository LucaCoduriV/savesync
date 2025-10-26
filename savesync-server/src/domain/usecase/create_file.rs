use std::path::PathBuf;

use anyhow::Result;
use savesync_common::domain::types::UploadChunkEntity;

use crate::{data::repository::FileRepositoryTrait, BASE_PATH};

pub async fn create_file<T: FileRepositoryTrait>(chunk: UploadChunkEntity) -> Result<()> {
    let base_path = PathBuf::from(BASE_PATH);
    let relative_path = PathBuf::from(&chunk.file_path);
    let path = base_path.join(relative_path);

    println!("Creating file at: {:?}", path.as_os_str());

    T::create_file(path, &chunk.data).await?;
    Ok(())
}
