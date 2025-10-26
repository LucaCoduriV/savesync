use savesync_common::{
    data::savesync::save_sync_client::SaveSyncClient, domain::types::UploadChunkEntity,
};
use tokio_stream::StreamExt;

#[tokio::main]
async fn main() {
    let mut client = SaveSyncClient::connect("http://[::1]:50051").await.unwrap();

    let stream = tokio_stream::iter(1..2).map(|i| {
        UploadChunkEntity {
            profile_id: "mdr".to_string(),
            file_path: "test/test.txt".to_string(),
            data: Vec::from("coucou".as_bytes()),
            is_last: true,
        }
        .into()
    });

    client.upload_files(stream).await.unwrap();
}
