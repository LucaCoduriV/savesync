pub struct UploadChunkEntity {
    pub profile_id: String,
    pub file_path: String,
    pub data: Vec<u8>,
    pub is_last: bool,
}

pub struct UploadResponseEntity {
    pub success: bool,
    pub version_id: String,
}

pub struct DownloadRequestEntity {
    pub profile_id: String,
    pub file_paths: Vec<String>,
}

pub struct DownloadChunkEntity {
    pub file_path: String,
    pub data: Vec<u8>,
    pub is_last: bool,
}
