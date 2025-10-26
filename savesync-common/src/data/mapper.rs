use crate::{
    data::savesync::{DownloadChunkDto, DownloadRequestDto, UploadChunkDto, UploadResponseDto},
    domain::types::{
        DownloadChunkEntity, DownloadRequestEntity, UploadChunkEntity, UploadResponseEntity,
    },
};

impl From<UploadChunkDto> for UploadChunkEntity {
    fn from(value: UploadChunkDto) -> Self {
        UploadChunkEntity {
            profile_id: value.profile_id,
            file_path: value.file_path,
            data: value.data,
            is_last: value.is_last,
        }
    }
}

impl From<UploadChunkEntity> for UploadChunkDto {
    fn from(value: UploadChunkEntity) -> Self {
        UploadChunkDto {
            profile_id: value.profile_id,
            file_path: value.file_path,
            data: value.data,
            is_last: value.is_last,
        }
    }
}

impl From<DownloadChunkDto> for DownloadChunkEntity {
    fn from(value: DownloadChunkDto) -> Self {
        DownloadChunkEntity {
            file_path: value.file_path,
            data: value.data,
            is_last: value.is_last,
        }
    }
}

impl From<DownloadChunkEntity> for DownloadChunkDto {
    fn from(value: DownloadChunkEntity) -> Self {
        DownloadChunkDto {
            file_path: value.file_path,
            data: value.data,
            is_last: value.is_last,
        }
    }
}

impl From<DownloadRequestDto> for DownloadRequestEntity {
    fn from(value: DownloadRequestDto) -> Self {
        DownloadRequestEntity {
            profile_id: value.profile_id,
            file_paths: value.file_paths,
        }
    }
}

impl From<DownloadRequestEntity> for DownloadRequestDto {
    fn from(value: DownloadRequestEntity) -> Self {
        DownloadRequestDto {
            profile_id: value.profile_id,
            file_paths: value.file_paths,
        }
    }
}

impl From<UploadResponseDto> for UploadResponseEntity {
    fn from(value: UploadResponseDto) -> Self {
        UploadResponseEntity {
            success: value.success,
            version_id: value.version_id,
        }
    }
}

impl From<UploadResponseEntity> for UploadResponseDto {
    fn from(value: UploadResponseEntity) -> Self {
        UploadResponseDto {
            success: value.success,
            version_id: value.version_id,
        }
    }
}
