mod parser;

use std::path::PathBuf;
use savesync_common::{
    data::savesync::save_sync_client::SaveSyncClient, domain::types::UploadChunkEntity,
};
use tokio_stream::StreamExt;
use clap::Parser;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let mut files: Vec<PathBuf> = Vec::new();
    for path in args.path {
        files.append(&mut parser::scan_directory(PathBuf::from(path)));
    }

    let mut client = SaveSyncClient::connect("http://[::1]:50051").await.unwrap()
        .max_encoding_message_size(1024 * 1024 * 100) // 100 MB
        .max_decoding_message_size(1024 * 1024 * 100); // 100 MB
    // todo: split file instead of increasing message size limit

    let stream = tokio_stream::iter(0..files.len()).map(move |file_index| {
        let file = files.get(file_index).unwrap_or_else(|| panic!("Wrong file index"));
        let filename = file.to_str().unwrap().to_string();
        UploadChunkEntity {
            profile_id: "mdr".to_string(),
            file_path: filename.clone(),
            data: parser::get_file_content(filename),
            is_last: file_index == files.len() - 1,
        }
        .into()
    });

    client.upload_files(stream).await.unwrap();
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    path: Vec<String>,
}