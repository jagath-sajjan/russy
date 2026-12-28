//! Native visual regression harness. Uses an ephemeral Matrix account and
//! loopback server. Does not open the credential store.
mod desktop {
    include!("../src/main.rs");
    mod pointer {
        include!("capture/pointer.rs");
    }
    mod playback {
        include!("capture/playback.rs");
    }
    mod navigation {
        include!("capture/navigation.rs");
    }
    mod timing {
        include!("capture/timing.rs");
    }
    use iced::window;
    use serde_json::json;
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path_regex};
    async fn scene() -> (MockServer, Client) {
        let server = MockServer::start().await;
        let animation = std::env::var("SCENE")
            .ok()
            .filter(|s| s.starts_with("gif-"))
            .map(|_| playback::movement());
        Mock::given(path_regex(".*/versions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"versions":["v1.11"]})))
            .mount(&server)
            .await;
        let client = Client::builder()
            .homeserver_url(server.uri())
            .build()
            .await
            .unwrap();
        let session: matrix_sdk::authentication::matrix::MatrixSession = serde_json::from_value(
            json!({"user_id":"@me:example.org","device_id":"DEMO","access_token":"loopback-only"}),
        )
        .unwrap();
        client.restore_session(session).await.unwrap();
        let mut rooms = serde_json::Map::new();
        for (i, name) in [
            "General",
            "Design",
            "Engineering",
            "Field notes",
            "Introductions",
            "Music",
            "Weekend plans",
            "Orbit Studio",
            "Paper Club",
            "Northwind",
            "Campfire",
        ]
        .iter()
        .enumerate()
        {
            let mut state = vec![
                json!({"type":"m.room.name","content":{"name":name},"state_key":"","sender":"@me:example.org","event_id":format!("$name{i}"),"origin_server_ts":1}),
                json!({"type":"m.room.topic","content":{"topic":"Work in progress, feedback and ideas"},"state_key":"","sender":"@me:example.org","event_id":format!("$topic{i}"),"origin_server_ts":2}),
            ];
            for (u, n) in [
                ("me", "Jamie Chen"),
                ("nina", "Nina Patel"),
                ("oli", "Oliver Reed"),
                ("lea", "Léa Park"),
                ("sam", "Sam Brooks"),
            ] {
                state.push(json!({"type":"m.room.member","content":{"membership":"join","displayname":n},"state_key":format!("@{u}:example.org"),"sender":format!("@{u}:example.org"),"event_id":format!("$join{i}{u}"),"origin_server_ts":3}));
            }
            if i >= 7 {
                state.push(json!({"type":"m.room.create","content":{"type":"m.space","creator":"@me:example.org"},"state_key":"","sender":"@me:example.org","event_id":format!("$space{i}"),"origin_server_ts":1}));
            }
            let mut events = vec![];
            if i == 1 {
                for (j,(u,body)) in [
 ("nina","Morning! How did the first round of interviews go?"),
 ("oli","We spoke with six people yesterday. Everyone found the shared folder, but a few people missed the comments."),
 ("oli","I’ve added the notes to the project brief."),
 ("me","Could we bring the discussion closer to the sketches?"),
 ("nina","I like that. A small thread under each option could work."),
 ("nina","I’ll try both layouts before lunch."),
 ("lea","Here’s the reference from the workshop."),
 ("oli","Thanks! Let’s review together at three.")
 ].iter().enumerate(){
 let mut content=json!({"msgtype":"m.text","body":body});
 if j==4 {content["m.relates_to"]=json!({"m.in_reply_to":{"event_id":"$m3"}});}
 if j==6 {content=if let Some(gif) = &animation {
     json!({"msgtype":"m.image","body":"Orbit.gif","url":"mxc://example.org/workshop","info":{"size":gif.len(),"w":288,"h":160,"mimetype":"image/gif"}})
 } else {json!({"msgtype":"m.image","body":"Workshop.png","url":"mxc://example.org/workshop","info":{"size":49010,"w":640,"h":320,"mimetype":"image/png"}})};}
 events.push(json!({"type":"m.room.message","content":content,"sender":format!("@{u}:example.org"),"event_id":format!("$m{j}"),"origin_server_ts":1798257600000_u64+j as u64*60000}));
 }
                events.push(json!({"type":"m.reaction","content":{"m.relates_to":{"rel_type":"m.annotation","event_id":"$m2","key":"👍"}},"sender":"@nina:example.org","event_id":"$react","origin_server_ts":1798258200000_u64}));
            }
            rooms.insert(
                format!("!r{i}:example.org"),
                json!({"state":{"events":state},"timeline":{"events":events,"prev_batch":"prev"}}),
            );
        }
        Mock::given(path_regex(".*/sync"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"next_batch":"demo","rooms":{"join":rooms}})),
            )
            .mount(&server)
            .await;
        let mut png = Vec::new();
        let sample = image::RgbImage::from_fn(640, 320, |x, y| {
            let x = x as f32;
            let y = y as f32;
            let rgb = if y > 246. + 30. * (x / 120.).sin() {
                [43, 64, 76]
            } else if y > 202. + 48. * (x / 110. + 2.).cos() {
                [70, 110, 125]
            } else if y > 152. + 52. * (x / 79.).cos() {
                [118, 150, 164]
            } else if (x - 396.).powi(2) + (y - 117.).powi(2) < 54. * 54. {
                [255, 231, 166]
            } else {
                [230, 181, 160]
            };
            image::Rgb(rgb)
        });
        image::ImageEncoder::write_image(
            image::codecs::png::PngEncoder::new(&mut png),
            &sample,
            640,
            320,
            image::ExtendedColorType::Rgb8,
        )
        .unwrap();
        Mock::given(path_regex(".*/(thumbnail|download)/example.org/workshop"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(animation.unwrap_or(png)))
            .mount(&server)
            .await;
        Mock::given(path_regex(".*/members$"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"chunk":[]})))
            .mount(&server)
            .await;
        (server, client)
    }
    pub fn capture() -> iced::Result {
        #[cfg(target_os = "macos")]
        launcher::dock_icon();
        let _production_entry = main as fn() -> iced::Result;
        let rt = tokio::runtime::Runtime::new().unwrap();
        let login = std::env::var("LOGIN").is_ok();
        let (_server, client) = rt.block_on(scene());
        let (state, rooms) = rt.block_on(sync::poll(client.clone(), Connection::Starting));
        assert_eq!(state, Connection::Online);
        let room = rooms
            .iter()
            .find(|r| r.name == "Design")
            .unwrap()
            .room
            .clone();
        let t = rt.block_on(chat::open(room)).unwrap();
        let lines =
            rt.block_on(async { Box::pin(chat::watch(t.clone()).await).next().await.unwrap() });
        let opt = |key: &str| std::env::var_os(key).is_some();
        let path = std::env::var("SHOT").unwrap_or_else(|_| "target/capture.png".into());
        let tiny = opt("TINY");
        let small = tiny || opt("SMALL");
        let members = opt("MEMBERS");
        let size = if tiny {
            Size::new(369., 354.)
        } else if small {
            Size::new(520., 580.)
        } else if members {
            Size::new(1280., 800.)
        } else {
            Size::new(1140., 760.)
        };
        let rights = rt.block_on(community::rights(t.room().clone()));
        let people = rt
            .block_on(community::members(t.room().clone()))
            .unwrap_or_default();
        eprintln!(
            "{} messages, {} members, can send {}",
            lines.len(),
            people.len(),
            rights.send
        );
        let light = opt("LIGHT");
        let mode = std::env::var("SCENE").unwrap_or_default();
        let samples = std::env::var("PERF_FRAMES")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .map(|n| n.clamp(10, 240));
        let room_count = std::env::var("PERF_ROOMS")
            .ok()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or_default()
            .min(10_000);
        let pointer = *pointer::POINTER;
        let keyboard = mode == "keyboard";
        let status = Arc::new(rt.block_on(crypto::status(client.clone())));
        let start = Instant::now();
        let boot = move || {
            let mut app = App {
                server: "matrix.org".into(),
                ..Default::default()
            };
            app.zone = Some(jiff::tz::TimeZone::system());
            app.security = status.clone();
            app.width = size.width;
            app.height = size.height;
            app.hidden = small;
            app.prefs.appearance = if light {
                design::Appearance::Light
            } else {
                design::Appearance::Dark
            };
            let mut tasks = vec![];
            if !login {
                app.client = Some(client.clone());
                app.rooms = rooms.clone();
                if room_count > app.rooms.len() {
                    let mut template = app.rooms.iter().find(|room| !room.space).unwrap().clone();
                    template.avatar = None;
                    for n in app.rooms.len()..room_count {
                        template.name = format!("Channel {n:04}");
                        template.id = format!("!sample{n}:example.org");
                        app.rooms.push(template.clone());
                    }
                    eprintln!("{} sidebar entries", app.rooms.len());
                }
                app.index_rooms();
                app.connection = state;
                app.timeline = Some(t.clone());
                app.selected = "!r1:example.org".into();
                app.account.name = Some("Jamie Chen".into());
                app.rights = rights;
                app.members = people.clone();
                app.people = members;
                let mut fixture = lines.clone();
                if mode == "first" {
                    fixture.truncate(6);
                }
                if mode == "stress" || samples.is_some() {
                    fixture = (0..500)
                        .map(|n| {
                            let mut l = lines[n % 5].clone();
                            l.id = ItemId::EventId(
                                matrix_sdk::ruma::EventId::parse(format!("$e{n}")).unwrap(),
                            );
                            l.time = 1798257600000 + n as u64 * 60000;
                            l
                        })
                        .collect();
                }

                if mode == "warning" {
                    fixture.truncate(5);
                    fixture[0].locked = true;
                    fixture[0].body = "This device cannot decrypt this message yet.".into();
                    fixture[1].warning = Some(crypto::Warning {
                        serious: true,
                        reason: "The sender’s previously verified identity has changed. Verify it again.",
                    });
                }
                if mode == "long" {
                    fixture.truncate(2);
                    fixture[0].body =
                        "Long text wrapped across the conversation width. ".repeat(14);
                }
                tasks.push(app.update(Msg::Lines(0, fixture)));
                match mode.as_str() {
                    "keyboard" => {
                        app.prefs.no_typing = true;
                        tasks.push(app.update(Msg::Quick));
                        tasks.push(app.update(Msg::Filter("desi".into())));
                        tasks.push(app.update(Msg::First));
                        assert_eq!(app.selected, "!r1:example.org");
                        assert!(app.loading);
                    }
                    "details" => tasks.push(app.update(Msg::Show(Panel::Room))),
                    "access" => tasks.push(app.update(Msg::Settings(Page::Accessibility))),
                    "empty" => app.clear_room(),
                    "explore" | "create" => {
                        tasks.push(app.update(Msg::Show(Panel::Explore)));
                        if mode == "create" {
                            tasks.push(app.update(Msg::Explore(directory::Event::Switch(
                                directory::Mode::Create,
                            ))));
                        }
                    }
                    "context" => {
                        app.picked = Some(lines[3].id.clone());
                        app.menu = Some(Menu::Message);
                    }
                    "scroll-rooms" => {
                        navigation::exercise(&app);
                        tasks.push(operation::scroll_to(
                            "rooms",
                            operation::AbsoluteOffset {
                                x: 0.,
                                y: design::ROW_STEP * 1080.,
                            },
                        ));
                    }
                    "rooms" => {
                        app.hidden = false;
                    }
                    "settings" => {
                        app.panel = Panel::Account;
                        app.page = Page::Appearance;
                    }
                    "security" => {
                        app.panel = Panel::Account;
                        app.page = Page::Recovery;
                    }
                    "actions" => app.picked = Some(lines[3].id.clone()),
                    "reply" => tasks.push(app.update(Msg::For(lines[2].id.clone(), Intent::Reply))),
                    "edit" => tasks.push(app.update(Msg::For(lines[3].id.clone(), Intent::Edit))),
                    "emoji" => tasks.push(app.update(Msg::For(lines[1].id.clone(), Intent::React))),
                    "emoji-search" | "emoji-people" | "emoji-tones" | "emoji-insert" => {
                        app.prefs.no_typing = true;
                        app.prefs.tone = 4;
                        tasks.push(app.update(Msg::Menu(Menu::Emoji(None))));
                        let event = match mode.as_str() {
                            "emoji-search" => emoji::Event::Search("heart".into()),
                            "emoji-tones" => emoji::Event::ShowTones,
                            "emoji-insert" => emoji::Event::Choose(emojis::get("👍").unwrap()),
                            _ => emoji::Event::Category(Some(emojis::Group::PeopleAndBody)),
                        };
                        tasks.push(app.update(Msg::Emoji(event)));
                        if mode == "emoji-insert" {
                            assert_eq!(app.draft.content.text(), "👍🏾");
                        }
                    }
                    "emoji-suggest" => {
                        app.prefs.no_typing = true;
                        for c in "Love it :hea".chars() {
                            tasks.push(app.update(Msg::Draft(
                                iced::widget::text_editor::Action::Edit(
                                    iced::widget::text_editor::Edit::Insert(c),
                                ),
                            )));
                        }
                        assert!(app.draft.suggestions.is_some());
                        tasks.push(operation::focus("composer"));
                    }
                    "pack" | "pack-two" | "pack-search" | "pack-preview" | "pack-picked"
                    | "pack-mine" | "pack-paused" => {
                        app.prefs.reduce_motion = mode == "pack-paused";
                        tasks.push(app.update(Msg::Menu(Menu::Gifs)));
                        let page = app.gifs.version;
                        let event = match mode.as_str() {
                            "pack-two" => Some(gifs::Event::Page(1)),
                            "pack-search" => Some(gifs::Event::Query("rocket".into())),
                            "pack-picked" | "pack-paused" => Some(gifs::Event::Choose(page, 1)),
                            "pack-preview" => Some(gifs::Event::Hover(page, 0, true)),
                            "pack-mine" => {
                                // Drop the real load task before it can read a personal list.
                                drop(app.update(Msg::Gifs(gifs::Event::Switch(gifs::Shelf::Mine))));
                                let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                                    .join("assets/gifs");
                                let paths = ["launch.gif", "sad.gif", "typing.gif", "missing.gif"]
                                    .map(|name| root.join(name))
                                    .to_vec();
                                Some(gifs::Event::Bookmarks(app.gifs.version, Ok(paths)))
                            }
                            _ => None,
                        };
                        if let Some(event) = event {
                            tasks.push(app.update(Msg::Gifs(event)));
                        }
                    }
                    "online" | "online-missing" | "klipy-live" => {
                        tasks.push(app.update(Msg::Menu(Menu::Gifs)));
                        tasks.push(app.update(Msg::Gifs(gifs::Event::Switch(gifs::Shelf::Online))));
                        if mode != "online" {
                            tasks.push(app.update(Msg::Gifs(gifs::Event::Query("aurora".into()))));
                            if mode == "online-missing" {
                                drop(app.update(Msg::Gifs(gifs::Event::Search)));
                                tasks.push(app.update(Msg::Gifs(gifs::Event::Results(
                                    app.gifs.version,
                                    Err(gifs::klipy::MISSING),
                                ))));
                            } else {
                                tasks.push(app.update(Msg::Gifs(gifs::Event::Search)));
                            }
                        }
                    }
                    "gif-play" | "gif-pause" => {
                        let play = Msg::Transfer(transfer::Event::Play(lines[6].id.clone()));
                        tasks.push(app.update(play.clone()));
                        if mode == "gif-pause" {
                            tasks.push(app.update(play));
                        }
                    }
                    "gif-reduced" | "gif-viewer" => {
                        app.prefs.reduce_motion = mode == "gif-reduced";
                        tasks.push(
                            app.update(Msg::Transfer(transfer::Event::Open(lines[6].id.clone()))),
                        );
                    }
                    "viewer" => tasks.push(
                        app.update(Msg::Transfer(transfer::Event::Open(lines[6].id.clone()))),
                    ),
                    _ => {}
                }
                let now = Instant::now();
                for _ in 0..100 {
                    std::hint::black_box(app.view());
                }
                eprintln!("100 view constructions in {:?}", now.elapsed());
            }
            if samples.is_some() {
                return (app, Task::batch(tasks));
            }
            let path = path.clone();
            let motion = mode
                .starts_with("gif-")
                .then_some(matches!(mode.as_str(), "gif-play" | "gif-viewer"));
            let delay = if mode == "klipy-live" {
                10000
            } else if pointer.is_some() {
                1600
            } else if mode.starts_with("pack") {
                1400
            } else {
                800
            };
            let shot = Task::perform(
                async move { tokio::time::sleep(std::time::Duration::from_millis(delay)).await },
                |_| (),
            )
            .then(|_| window::oldest())
            .and_then(window::screenshot)
            .then(move |s| {
                eprintln!("capture at {:?}", start.elapsed());
                image::save_buffer(
                    &path,
                    &s.rgba,
                    s.size.width,
                    s.size.height,
                    image::ColorType::Rgba8,
                )
                .unwrap();
                if let Some(expected) = motion {
                    playback::compare(s, path.clone(), expected)
                } else {
                    iced::exit()
                }
            });
            tasks.push(shot);
            (app, Task::batch(tasks))
        };
        if let Some(samples) = samples {
            return timing::measure(boot, size, light, samples);
        }
        iced::application(
            boot,
            move |app: &mut App, msg| match msg {
                Msg::Opened(..) | Msg::Rights(..) | Msg::Lines(..) if keyboard => {
                    let task = app.update(msg);
                    if app.lines.is_empty() || !app.rights.send || app.draft.reply.is_some() {
                        return task;
                    }
                    let step = app.update(Msg::Step(-1));
                    let id = app.picked.clone().unwrap();
                    let context = app.update(Msg::Context);
                    assert!(matches!(app.menu, Some(Menu::Message)));
                    let close = app.update(Msg::Back);
                    let reply = app.update(Msg::For(id.clone(), Intent::Reply));
                    assert_eq!(app.draft.reply, Some(id));
                    let draft = app.update(Msg::Insert("I’ll bring the notes.".into()));
                    assert!(app.draft.ready());
                    eprintln!("Room switch, selection, message menu and reply draft passed");
                    Task::batch([task, step, context, close, reply, draft])
                }
                Msg::Menu(Menu::Emoji(_) | Menu::Gifs) | Msg::Emoji(..) | Msg::Hover(..)
                    if pointer.is_some() =>
                {
                    app.update(msg)
                }
                Msg::Gifs(..)
                | Msg::RoomsScrolled(_)
                | Msg::Transfer(transfer::Event::Preview(..)) => app.update(msg),
                _ => Task::none(),
            },
            pointer::view,
        )
        .window_size(size)
        .settings(design::typography())
        .theme(move |_: &App| design::theme(light))
        .run()
    }
}
fn main() -> iced::Result {
    desktop::capture()
}
