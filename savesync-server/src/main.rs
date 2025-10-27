use std::{net::ToSocketAddrs, path::PathBuf, pin::Pin, result::Result, sync::OnceLock};

mod data;
mod domain;

use chrono::{DateTime, Utc};
use savesync_common::data::savesync::{
    save_sync_server::SaveSync, DownloadChunkDto, DownloadRequestDto, UploadChunkDto,
    UploadResponseDto,
};
use serde::{Deserialize, Serialize};
use surrealdb::{
    engine::{
        any::{connect, Any},
        local::{Db, RocksDb},
        remote::ws::Ws,
    },
    opt::auth::Root,
    Surreal,
};
use tokio::sync::mpsc;
use tokio_stream::{wrappers::ReceiverStream, Stream, StreamExt};
use tonic::{transport::Server, Request, Response, Status, Streaming};

use crate::{data::repository::FileRepository, domain::usecase::create_file::create_file};

const BASE_PATH: &str = "./target/test_folder";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub total_size: u64,
}

// Response struct that matches the query result
#[derive(Debug, Deserialize)]
struct ProfileWithVersions {
    #[serde(flatten)]
    profile: Profile,
    versions: Vec<Version>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = Surreal::new::<Ws>("127.0.0.1:8000").await?;
    db.signin(Root {
        username: "root",
        password: "root",
    })
    .await?;
    db.use_ns("test").use_db("savesync").await?;

    let results: Vec<ProfileWithVersions> = db
        .query(
            r#"
                    SELECT
                        *,
                        ->has_version->version.*
                        AS versions
                    FROM profile
                "#,
        )
        .await?
        .take(0)?;

    println!("{:?}", results);

    let server = SaveSyncServer {};
    Server::builder()
        .add_service(savesync_common::data::savesync::save_sync_server::SaveSyncServer::new(server))
        .serve("[::1]:50051".to_socket_addrs().unwrap().next().unwrap())
        .await
        .unwrap();

    Ok(())
}

struct SaveSyncServer;

type DownloadChunkResponseStream =
    Pin<Box<dyn Stream<Item = Result<DownloadChunkDto, Status>> + Send>>;

#[tonic::async_trait]
impl SaveSync for SaveSyncServer {
    async fn upload_files(
        &self,
        request: Request<Streaming<UploadChunkDto>>,
    ) -> Result<Response<UploadResponseDto>, Status> {
        let mut stream = request.into_inner();
        while let Some(result) = stream.next().await {
            match result {
                Ok(chunk) => {
                    create_file::<FileRepository>(chunk.into()).await.unwrap();
                }
                Err(err) => println!("{}", err.message()),
            }
        }

        Ok(Response::new(UploadResponseDto {
            success: true,
            version_id: "".to_string(),
        }))
    }

    type DownloadFilesStream = DownloadChunkResponseStream;

    async fn download_files(
        &self,
        request: Request<DownloadRequestDto>,
    ) -> Result<Response<Self::DownloadFilesStream>, Status> {
        let download_request = request.into_inner();
        let (tx, rx) = mpsc::channel(128);

        tokio::spawn(async move {
            for path in download_request.file_paths.into_iter() {
                tx.send(Ok(DownloadChunkDto {
                    file_path: path,
                    data: Vec::new(),
                    is_last: false,
                }))
                .await
                .unwrap();
            }
        });

        let out_stream = ReceiverStream::new(rx);

        Ok(Response::new(
            Box::pin(out_stream) as Self::DownloadFilesStream
        ))
    }
}
