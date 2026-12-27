use super::*;
use iced::widget::{Row, column};

const PAGES: [(Page, &str); 10] = [
    (Page::Account, "My account"),
    (Page::Appearance, "Appearance"),
    (Page::Notifications, "Notifications"),
    (Page::Privacy, "Privacy and security"),
    (Page::Devices, "Devices"),
    (Page::Recovery, "Encryption and recovery"),
    (Page::Accessibility, "Accessibility"),
    (Page::Network, "Network"),
    (Page::Advanced, "Advanced"),
    (Page::About, "About Russy"),
];

fn choice(label: &str, selected: bool, msg: Msg) -> View<'_> {
    button(text(label).size(LABEL))
        .padding([SM, MD])
        .style(control(if selected { Kind::Selected } else { Kind::Soft }))
        .on_press(msg)
        .into()
}
fn toggle(label: &str, on: bool, msg: Msg) -> View<'_> {
    row![
        text(label).width(Fill),
        choice(if on { "On" } else { "Off" }, on, msg)
    ]
    .spacing(MD)
    .align_y(Center)
    .into()
}
impl App {
    pub(super) fn account_view<'a>(&'a self, client: &'a Client) -> View<'a> {
        let p = self.colors();
        let pref = self.prefs;
        let name = PAGES.iter().find(|e| e.0 == self.page).unwrap().1;
        let mut body = column![title(name), divider()].spacing(LG);
        let note = |label: &'static str| text(label).size(LABEL).color(p.secondary);
        match self.page {
            Page::Account => {
                let id = client.user_id().map_or("", |id| id.as_str());
                let name = self
                    .account
                    .name
                    .as_deref()
                    .unwrap_or_else(|| client.user_id().map_or("Account", |u| u.localpart()));
                body = body
                    .push(self.face(name, id, self.account.avatar.as_deref(), 64))
                    .push(text(name).font(BOLD).size(19))
                    .push(text(id).color(p.secondary))
                    .push(minor("Copy Matrix ID", Msg::Copy(id.into())))
                    .push(note("Signed in on"))
                    .push(text(client.homeserver().to_string()))
                    .push(divider())
                    .push(minor("Sign out…", Msg::Menu(Menu::Logout)));
            }
            Page::Appearance => {
                let mut palette = Row::new().spacing(SM);
                for (name, mode) in [
                    ("System", Appearance::System),
                    ("Light", Appearance::Light),
                    ("Dark", Appearance::Dark),
                ] {
                    palette = palette.push(choice(name, pref.appearance == mode, Msg::Theme(mode)));
                }
                body = body
                    .push(text("Theme").font(BOLD))
                    .push(palette.wrap())
                    .push(note("System follows your desktop appearance."))
                    .push(divider())
                    .push(toggle(
                        "Compact message spacing",
                        pref.compact,
                        Msg::Density,
                    ));
            }
            Page::Notifications => {
                body = body
                    .push(toggle("Room unread counts", !pref.hide_counts, Msg::Counts))
                    .push(note(
                        "Mention badges stay visible. These controls affect this desktop only.",
                    ));
            }
            Page::Privacy => {
                let privacy = "Russy sends a public receipt when you choose Mark read. Your homeserver handles media requests.";
                body = body
                    .push(toggle(
                        "Share when I’m typing",
                        !pref.no_typing,
                        Msg::TypingPreference,
                    ))
                    .push(toggle(
                        "Load image previews automatically",
                        !pref.no_images,
                        Msg::Images,
                    ))
                    .push(note(privacy))
                    .push(entry(
                        Icon::Lock,
                        "Encryption and recovery",
                        Msg::Settings(Page::Recovery),
                        p,
                    ))
                    .push(entry(
                        Icon::Settings,
                        "Review devices",
                        Msg::Settings(Page::Devices),
                        p,
                    ));
            }
            Page::Devices | Page::Recovery => {
                body = column![self.security_view(self.page == Page::Devices)];
            }
            Page::Accessibility => {
                let zoom = |label, step, enabled: bool| {
                    button(label)
                        .style(control(Kind::Soft))
                        .padding(MD)
                        .on_press_maybe(enabled.then_some(Msg::Zoom(step)))
                };
                let size = row![
                    zoom("−", -1, pref.zoom > -1),
                    text(format!("{:.0}%", pref.scale() * 100.)),
                    zoom("+", 1, pref.zoom < 3)
                ]
                .spacing(LG)
                .align_y(Center);
                body = body
                    .push(text("Text and interface size").font(BOLD))
                    .push(size)
                    .push(toggle("Reduce motion", pref.reduce_motion, Msg::ReduceMotion))
                    .push(note("GIFs in chat wait for Play. Reduce motion also pauses previews and the image viewer."));
                for hint in [
                    "Tab and Shift+Tab move between controls. Escape dismisses the current action.",
                    "Ctrl or Command with K finds a room, F searches messages and comma opens settings.",
                    "Alt+Up and Alt+Down select messages. Shift+F10 opens message actions.",
                    "Ctrl or Command with E opens emoji and G opens GIFs. Type :smile: or press Tab on a suggestion.",
                ] {
                    body = body.push(note(hint));
                }
            }
            Page::Network => {
                let status = match self.connection {
                    Connection::Online => "Connected".into(),
                    Connection::Retry(_) => format!(
                        "Retry delay · {} seconds",
                        self.connection.delay().as_secs()
                    ),
                    _ => "Syncing…".into(),
                };
                let queue = "Sync resumes automatically. Queued messages can be sent after reconnecting or restarting.";
                body = body
                    .push(note("Homeserver"))
                    .push(text(client.homeserver().to_string()))
                    .push(text(status))
                    .push(note(queue));
            }
            Page::Advanced => {
                let drafts = "Search covers up to 500 loaded messages. Drafts remain in memory until sign-out or exit.";
                body = body
                    .push(toggle("Send with Enter", !pref.newline, Msg::ToggleEnter))
                    .push(note(
                        "Shift+Enter always adds a line. Command or Ctrl+Enter sends.",
                    ))
                    .push(note(drafts));
            }
            Page::About => {
                let description =
                    "An independent, open-source Matrix desktop client built with Rust and Iced.";
                let copy = Msg::Copy(env!("CARGO_PKG_REPOSITORY").into());
                body = body
                    .push(glyph(Icon::Brand, p.accent, 44))
                    .push(text(concat!("Russy ", env!("CARGO_PKG_VERSION"))).font(BOLD))
                    .push(note(description))
                    .push(note("Emoji names and shortcodes · emojis crate and Unicode data · MIT and Unicode-3.0"))
                    .push(note("Experimental build · GPL-3.0-only"))
                    .push(minor("Copy repository URL", copy));
            }
        }
        let heading = row![
            text("Settings").font(BOLD).width(Fill),
            action(Icon::Close, "Close settings", Msg::Back, p)
        ]
        .align_y(Center);
        let nav = |page, label| {
            button(text(label).size(LABEL))
                .padding([SM, MD])
                .on_press(Msg::Settings(page))
                .style(control(if self.page == page {
                    Kind::Selected
                } else {
                    Kind::Quiet
                }))
        };
        if self.narrow() {
            let tabs = Row::with_children(
                PAGES
                    .into_iter()
                    .map(|(page, label)| nav(page, label).into()),
            )
            .wrap();
            return list(
                column![heading, tabs, divider(), body]
                    .spacing(MD)
                    .padding(MD),
            )
            .height(Fill)
            .into();
        }
        let tabs = Column::with_children(
            PAGES
                .into_iter()
                .map(|(page, label)| nav(page, label).width(Fill).into()),
        )
        .spacing(XS);
        let menu = container(list(column![heading, tabs].spacing(MD)))
            .width(248)
            .padding(LG)
            .height(Fill)
            .style(move |_| surface(p.side, 0.));
        row![
            menu,
            container(list(container(body).max_width(620).padding(XL)).height(Fill)).center_x(Fill)
        ]
        .height(Fill)
        .into()
    }
}
