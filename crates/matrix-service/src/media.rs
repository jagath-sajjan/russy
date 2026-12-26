use crate::{auth::Outcome, chat::Timeline};
use matrix_sdk::{
    media::{MediaFormat, MediaRequestParameters},
    ruma::events::room::{MediaSource, message::MessageType},
};
use matrix_sdk_ui::timeline::AttachmentSource;
use std::{path::PathBuf, sync::Arc};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

pub fn source(msg: &MessageType) -> Option<MediaSource> {
    Some(match msg {
        MessageType::File(f) => f.source.clone(),
        MessageType::Image(f) => f.source.clone(),
        MessageType::Audio(f) => f.source.clone(),
        MessageType::Video(f) => f.source.clone(),
        _ => return None,
    })
}

pub async fn upload(t: Arc<Timeline>, path: PathBuf) -> Outcome<()> {
    crate::crypto::check(t.room()).await?;
    const LIMIT: u64 = 20 * 1024 * 1024;
    let filename = path
        .file_name()
        .and_then(|f| f.to_str())
        .ok_or("Invalid file name.")?
        .to_owned();
    let file = tokio::fs::File::open(&path)
        .await
        .map_err(|_| "File could not be opened.")?;
    if !file
        .metadata()
        .await
        .is_ok_and(|m| m.is_file() && m.len() <= LIMIT)
    {
        return Err("Select a regular file up to 20 MiB.");
    }
    let mut bytes = Vec::new();
    file.take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .await
        .map_err(|_| "Could not read file.")?;
    if bytes.len() as u64 > LIMIT {
        return Err("File grew beyond 20 MiB.");
    }
    t.send_attachment(
        AttachmentSource::Data { bytes, filename },
        mime::APPLICATION_OCTET_STREAM,
        Default::default(),
    )
    .await
    .map_err(|_| "Upload failed.")
}

pub async fn download(t: Arc<Timeline>, source: MediaSource, path: PathBuf) -> Outcome<()> {
    let request = MediaRequestParameters {
        source,
        format: MediaFormat::File,
    };
    let bytes = t
        .room()
        .client()
        .media()
        .get_media_content(&request, false)
        .await
        .map_err(|_| "Download or decryption failed.")?;
    write_new(path, &bytes).await
}

async fn write_new(path: PathBuf, bytes: &[u8]) -> Outcome<()> {
    let mut options = tokio::fs::OpenOptions::new();
    #[cfg(unix)]
    options.mode(0o600);
    let mut file = options
        .create_new(true)
        .write(true)
        .open(path)
        .await
        .map_err(|_| "Choose a new writable file name.")?;
    file.write_all(bytes)
        .await
        .map_err(|_| "Incomplete download.")?;
    file.flush().await.map_err(|_| "Could not flush download.")
}

#[tokio::test]
async fn never_overwrite() {
    let path = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
    write_new(path.clone(), b"one").await.unwrap();
    assert!(write_new(path.clone(), b"two").await.is_err());
    assert_eq!(tokio::fs::read(&path).await.unwrap(), b"one");
    tokio::fs::remove_file(path).await.unwrap();
}
