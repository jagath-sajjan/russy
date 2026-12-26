use super::*;
use iced::widget::image::Handle;
use matrix_sdk::{
    media::{MediaFormat, MediaRequestParameters, MediaThumbnailSettings},
    ruma::events::room::MediaSource,
};
const MAX: usize = 192;

impl App {
    pub(super) fn load_faces(&mut self) -> Task<Msg> {
        let Some(client) = self.client.clone() else {
            return Task::none();
        };
        let mut uris = Vec::new();
        let candidates: Vec<_> = self
            .account
            .avatar
            .iter()
            .chain(
                self.lines
                    .iter()
                    .rev()
                    .take(60)
                    .filter_map(|l| l.avatar.as_ref()),
            )
            .chain(
                self.matching_people()
                    .take(40)
                    .filter_map(|m| m.avatar.as_ref()),
            )
            .chain(self.rooms.iter().filter_map(|r| r.avatar.as_ref()))
            .take(MAX)
            .cloned()
            .collect();
        for url in &candidates {
            if !self.avatars.contains_key(url) && self.fetching.insert(url.clone()) {
                uris.push(url.clone());
            }
        }
        let sid = self.session;
        Task::run(
            iced::futures::stream::iter(uris)
                .map(move |url| {
                    let client = client.clone();
                    async move {
                        let h = avatar(client, &url).await;
                        (url, h)
                    }
                })
                .buffer_unordered(4),
            move |(url, h)| Msg::Avatar(sid, url, h),
        )
    }
    pub(super) fn store_face(&mut self, url: String, h: Option<Handle>) {
        self.fetching.remove(&url);
        if self.avatars.len() >= MAX
            && let Some(old) = self.avatars.keys().next().cloned()
        {
            self.avatars.remove(&old);
        }
        self.avatars.insert(url, h);
    }
}
async fn avatar(client: Client, url: &str) -> Option<Handle> {
    let request = MediaRequestParameters {
        source: MediaSource::Plain(url.into()),
        format: MediaFormat::Thumbnail(MediaThumbnailSettings::new(80u32.into(), 80u32.into())),
    };
    let bytes = client
        .media()
        .get_media_content(&request, true)
        .await
        .ok()?;
    if bytes.len() > 1024 * 1024 {
        return None;
    }
    tokio::task::spawn_blocking(move || {
        let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(1024);
        limits.max_image_height = Some(1024);
        reader.limits(limits);
        let img = reader
            .decode()
            .ok()?
            .resize_to_fill(80, 80, image::imageops::FilterType::Triangle)
            .to_rgba8();
        Some(Handle::from_rgba(80, 80, img.into_raw()))
    })
    .await
    .ok()?
}
