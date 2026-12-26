//! Bound work across page switches, including requests left in flight by
//! previous pages. A missing image uses initials while the SDK is loading it.
use super::*;
use iced::widget::image::Handle;
use matrix_sdk::{
    media::{MediaFormat, MediaRequestParameters, MediaThumbnailSettings},
    ruma::events::room::MediaSource,
};
use std::collections::{HashMap, HashSet, VecDeque};

const MAX: usize = 192;
const CONCURRENT: usize = 4;

#[derive(Default)]
pub struct Cache {
    loaded: HashMap<String, Option<Handle>>,
    fetching: HashSet<String>,
    queue: VecDeque<String>,
    wanted: HashSet<String>,
}

impl Cache {
    pub fn get(&self, url: &str) -> Option<&Handle> {
        self.loaded.get(url)?.as_ref()
    }
    pub fn retry_missing(&mut self) {
        self.loaded.retain(|_, value| value.is_some());
    }
    fn prioritize(&mut self, urls: Vec<String>) {
        self.queue.clear();
        self.wanted.clear();
        for url in urls {
            if self.wanted.insert(url.clone())
                && !self.loaded.contains_key(&url)
                && !self.fetching.contains(&url)
            {
                self.queue.push_back(url);
            }
            if self.wanted.len() == MAX {
                break;
            }
        }
    }
    fn next(&mut self) -> Option<String> {
        if self.fetching.len() >= CONCURRENT {
            return None;
        }
        let url = self.queue.pop_front()?;
        self.fetching.insert(url.clone());
        Some(url)
    }
    fn finish(&mut self, url: String, handle: Option<Handle>) {
        self.fetching.remove(&url);
        if !self.wanted.contains(&url) {
            return;
        }
        if self.loaded.len() >= MAX {
            self.loaded.retain(|key, _| self.wanted.contains(key));
        }
        self.loaded.insert(url, handle);
    }
}

impl App {
    pub(super) fn load_faces(&mut self) -> Task<Msg> {
        if self.client.is_none() {
            return Task::none();
        }
        let candidates = {
            let mut rooms = self.filtered().filter_map(|r| r.avatar.as_ref());
            let mut spaces = self
                .rooms
                .iter()
                .filter(|r| r.space)
                .filter_map(|r| r.avatar.as_ref());
            let mut urls: Vec<_> = self
                .account
                .avatar
                .iter()
                .chain(self.current().and_then(|c| c.avatar.as_ref()))
                .chain(
                    self.lines[self.range()]
                        .iter()
                        .rev()
                        .filter_map(|l| l.avatar.as_ref()),
                )
                .chain(spaces.by_ref().take(40))
                .chain(rooms.by_ref().take(48))
                .cloned()
                .collect();
            if self.people || self.panel == Panel::Members {
                urls.extend(
                    self.matching_people()
                        .filter_map(|m| m.avatar.as_ref())
                        .take(MAX)
                        .cloned(),
                );
            }
            urls.extend(rooms.chain(spaces).take(MAX).cloned());
            urls
        };
        self.avatars.prioritize(candidates);
        self.request_faces()
    }
    pub(super) fn store_face(&mut self, url: String, handle: Option<Handle>) -> Task<Msg> {
        self.avatars.finish(url, handle);
        self.request_faces()
    }
    fn request_faces(&mut self) -> Task<Msg> {
        let Some(client) = self.client.as_ref() else {
            return Task::none();
        };
        let sid = self.session;
        let mut tasks = Vec::new();
        while let Some(url) = self.avatars.next() {
            let client = client.clone();
            tasks.push(Task::perform(
                async move {
                    let h = avatar(client, &url).await;
                    (url, h)
                },
                move |(url, h)| Msg::Avatar(sid, url, h),
            ));
        }
        Task::batch(tasks)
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

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path_regex};

    #[test]
    fn changing_pages_keeps_a_single_bounded_queue() {
        let mut cache = Cache::default();
        cache.prioritize((0..MAX * 2).map(|i| i.to_string()).collect());
        let active: Vec<_> = std::iter::from_fn(|| cache.next()).collect();
        assert_eq!(active.len(), CONCURRENT);
        assert_eq!(cache.queue.len(), MAX - CONCURRENT);
        cache.prioritize(vec!["new".into(), "new".into(), active[0].clone()]);
        assert!(cache.next().is_none());
        for url in active {
            cache.finish(url, None);
        }
        assert_eq!(cache.loaded.len(), 1);
        assert_eq!(cache.next().as_deref(), Some("new"));
        assert!(cache.next().is_none());
    }

    #[tokio::test]
    async fn sdk_avatar_thumbnail_is_decoded_and_reused() {
        let server = MockServer::start().await;
        Mock::given(path_regex(".*/versions"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({"versions":["v1.11"]})),
            )
            .mount(&server)
            .await;
        let client = Client::builder()
            .homeserver_url(server.uri())
            .build()
            .await
            .unwrap();
        let session:matrix_sdk::authentication::matrix::MatrixSession=serde_json::from_value(
            serde_json::json!({"user_id":"@me:example.org","device_id":"TEST","access_token":"loopback-only"})
        ).unwrap();
        client.restore_session(session).await.unwrap();
        let mut png = std::io::Cursor::new(Vec::new());
        image::RgbImage::new(120, 60)
            .write_to(&mut png, image::ImageFormat::Png)
            .unwrap();
        Mock::given(path_regex(".*/thumbnail/example.org/profile"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(png.into_inner()))
            .expect(1)
            .mount(&server)
            .await;
        let url = "mxc://example.org/profile";
        let h = avatar(client, url).await.unwrap();
        let mut cache = Cache::default();
        cache.prioritize(vec![url.into()]);
        let target = cache.next().unwrap();
        cache.finish(target, Some(h));
        cache.prioritize(vec![url.into()]);
        assert!(cache.next().is_none());
        assert!(cache.get(url).is_some());
    }
}
