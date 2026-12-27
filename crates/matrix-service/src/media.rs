use crate::{auth::Outcome, chat::Timeline};
use matrix_sdk::attachment::{AttachmentInfo, BaseFileInfo, BaseImageInfo};
use matrix_sdk::{
    media::{MediaFormat, MediaRequestParameters},
    ruma::events::room::{MediaSource, message::MessageType},
};
use matrix_sdk_ui::timeline::{AttachmentConfig, AttachmentSource};
use std::future::IntoFuture;
pub const LIMIT: u64 = 20 * 1024 * 1024;

#[derive(Clone)]
pub struct Attachment {
    pub source: MediaSource,
    pub filename: String,
    pub size: Option<u64>,
    pub image: bool,
    pub gif: bool,
}
pub fn attachment(msg: &MessageType) -> Option<Attachment> {
    let (name, size) = match msg {
        MessageType::File(f) => (f.filename(), f.info.as_ref().and_then(|i| i.size)),
        MessageType::Image(f) => (f.filename(), f.info.as_ref().and_then(|i| i.size)),
        MessageType::Audio(f) => (f.filename(), f.info.as_ref().and_then(|i| i.size)),
        MessageType::Video(f) => (f.filename(), f.info.as_ref().and_then(|i| i.size)),
        _ => return None,
    };
    let mime = match msg {
        MessageType::Image(f) => f.info.as_ref().and_then(|info| info.mimetype.as_deref()),
        MessageType::File(f) => f.info.as_ref().and_then(|info| info.mimetype.as_deref()),
        _ => None,
    };
    let gif = matches!(msg, MessageType::Image(_) | MessageType::File(_))
        && (mime.is_some_and(|m| m.eq_ignore_ascii_case("image/gif"))
            || name
                .rsplit_once('.')
                .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("gif")));
    Some(Attachment {
        source: source(msg)?,
        filename: name.to_string(),
        size: size.map(u64::from),
        image: gif || matches!(msg, MessageType::Image(_)),
        gif,
    })
}

pub async fn preview(client: matrix_sdk::Client, file: Attachment, full: bool) -> Outcome<Vec<u8>> {
    use matrix_sdk::media::MediaThumbnailSettings;
    let thumb = !full && matches!(file.source, MediaSource::Plain(_));
    if !file.image || (!thumb && file.size.is_some_and(|n| n > LIMIT)) {
        return Err("Image too large for preview.");
    }
    let mut request = MediaRequestParameters {
        source: file.source,
        format: if thumb {
            MediaFormat::Thumbnail(MediaThumbnailSettings::new(640u32.into(), 420u32.into()))
        } else {
            MediaFormat::File
        },
    };
    let media = client.media();
    let mut response = media.get_media_content(&request, true).await;
    if response.is_err() && thumb && file.size.is_some_and(|n| n <= LIMIT) {
        request.format = MediaFormat::File;
        response = media.get_media_content(&request, true).await;
    }
    let bytes = response.map_err(|_| "Could not load or decrypt image.")?;
    if bytes.len() as u64 > LIMIT {
        return Err("Image too large for preview.");
    }
    Ok(bytes)
}

#[derive(Clone)]
pub enum Upload {
    Path(PathBuf),
    Png(Arc<Vec<u8>>),
    Gif {
        filename: String,
        bytes: Arc<Vec<u8>>,
    },
}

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
    transfer(t, Upload::Path(path), |_| {}).await
}
pub async fn read(path: PathBuf) -> Outcome<(String, Vec<u8>)> {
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
    Ok((filename, bytes))
}

pub fn is_gif(bytes: &[u8]) -> bool {
    bytes.starts_with(b"GIF89a") || bytes.starts_with(b"GIF87a")
}

fn image_type(bytes: &[u8]) -> Option<mime::Mime> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(mime::IMAGE_PNG)
    } else if is_gif(bytes) {
        Some(mime::IMAGE_GIF)
    } else if bytes.starts_with(&[255, 216, 255]) {
        Some(mime::IMAGE_JPEG)
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        "image/webp".parse().ok()
    } else {
        None
    }
}

pub async fn transfer(t: Arc<Timeline>, input: Upload, mut report: impl FnMut(u8)) -> Outcome<()> {
    crate::crypto::check(t.room()).await?;
    let (filename, bytes) = match input {
        Upload::Path(path) => read(path).await?,
        Upload::Png(data) => ("Clipboard.png".into(), Arc::unwrap_or_clone(data)),
        Upload::Gif { filename, bytes } => {
            if !is_gif(&bytes)
                || filename.contains(['/', '\\'])
                || filename.chars().any(char::is_control)
            {
                return Err("Invalid GIF attachment.");
            }
            (filename, Arc::unwrap_or_clone(bytes))
        }
    };
    if bytes.len() as u64 > LIMIT {
        return Err("Select a file up to 20 MiB.");
    }
    let size = Some((bytes.len() as u32).into());
    let (kind, info) = if let Some(mime) = image_type(&bytes) {
        let dimensions = (mime == mime::IMAGE_GIF && bytes.len() >= 10).then(|| {
            let w = u16::from_le_bytes([bytes[6], bytes[7]]);
            let h = u16::from_le_bytes([bytes[8], bytes[9]]);
            (w, h)
        });
        (
            mime,
            AttachmentInfo::Image(BaseImageInfo {
                width: dimensions.map(|(w, _)| w.into()),
                height: dimensions.map(|(_, h)| h.into()),
                size,
                ..Default::default()
            }),
        )
    } else {
        (
            mime::APPLICATION_OCTET_STREAM,
            AttachmentInfo::File(BaseFileInfo { size }),
        )
    };
    let config = AttachmentConfig {
        info: Some(info),
        ..Default::default()
    };
    let upload = t.send_attachment(AttachmentSource::Data { bytes, filename }, kind, config);
    let mut progress = upload.subscribe_to_send_progress();
    let mut sending = upload.into_future();
    loop {
        tokio::select! {
        result=&mut sending=>return result.map_err(|_|"Upload failed. Check your connection and retry."),
        Some(p)=progress.next()=>if let Some(percent)=p.current.saturating_mul(100).checked_div(p.total){report(percent.min(100) as u8);}
        }
    }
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
