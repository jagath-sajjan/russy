use super::*;
use iced::widget::{column, image};
use std::sync::LazyLock;

static MEADOW: LazyLock<image::Handle> = LazyLock::new(|| {
    image::Handle::from_bytes(include_bytes!("../../assets/meadow.webp").as_slice())
});
static MIDNIGHT: LazyLock<image::Handle> = LazyLock::new(|| {
    image::Handle::from_bytes(include_bytes!("../../assets/midnight.webp").as_slice())
});

fn primary(label: &str, msg: Option<Msg>) -> View<'_> {
    button(text(label).width(Fill).center().font(BOLD).size(15))
        .padding(MD)
        .style(control(Kind::Primary))
        .width(Fill)
        .on_press_maybe(msg)
        .into()
}
impl App {
    pub(super) fn login_view(&self) -> View<'_> {
        let p = self.colors();
        let brand = row![
            logo(44).rotation(iced::Radians(-6_f32.to_radians())),
            text("Russy").font(WORDMARK).size(34)
        ]
        .spacing(9)
        .align_y(Center);
        let mut form = column![brand, space::vertical().height(SM)].spacing(MD);
        if self.busy {
            form = form
                .push(title(if self.methods.is_some() {
                    "Signing in…"
                } else if self.restore_error {
                    "Restoring session…"
                } else {
                    "Connecting…"
                }))
                .push(
                    text("Follow any prompts in your browser or system credential store.")
                        .color(p.secondary),
                );
        } else if self.restore_error {
            let warning = "Forgetting this session removes access to local keys and message history. Check your backup first.";
            form = form
                .push(title("Unlock your session"))
                .push(text("Unlock your system credential store and try again.").color(p.secondary))
                .push(primary("Retry restore", Some(Msg::Restore)))
                .push(divider())
                .push(text(warning).size(LABEL).color(p.warning))
                .push(minor("Forget local session…", Msg::Menu(Menu::Forget)));
        } else if let Some(m) = &self.methods {
            form = form
                .push(title("Sign in to Matrix"))
                .push(
                    text("Check the server address before continuing.")
                        .color(p.secondary)
                        .size(LABEL),
                )
                .push(text(&m.url).font(BOLD).size(LABEL));
            if m.sso {
                form = form.push(primary("Continue in browser", Some(Msg::Login(true))));
            }
            if m.password {
                let valid = !self.user.trim().is_empty() && !self.secret.is_empty();
                form = form
                    .push(text("Username or Matrix ID").size(LABEL))
                    .push(
                        text_input("@you:example.org", &self.user)
                            .style(input)
                            .padding(MD)
                            .id("user")
                            .on_input(Msg::User)
                            .on_submit(Msg::Tab(false)),
                    )
                    .push(text("Password").size(LABEL))
                    .push(
                        text_input("Enter your password", &self.secret)
                            .style(input)
                            .padding(MD)
                            .secure(true)
                            .on_input(Msg::Secret)
                            .on_submit(Msg::Login(false)),
                    )
                    .push(primary("Sign in", valid.then_some(Msg::Login(false))));
            } else if !m.sso {
                form = form.push(
                    text("This server offers neither password nor browser sign-in.")
                        .color(p.warning),
                );
            }
            form = form.push(minor("Change server", Msg::Reset));
        } else {
            let welcome = "Use your Matrix account to join your communities and conversations.";
            let hint =
                "Use the part after @name: in your Matrix ID, or enter the full HTTPS address.";
            let server = text_input("matrix.org", &self.server)
                .style(input)
                .on_input(Msg::Server)
                .id("server")
                .on_submit(Msg::Discover)
                .padding(MD);
            form = form
                .push(text("Welcome to Russy").size(30).font(BOLD))
                .push(text(welcome).size(BODY).color(p.secondary))
                .push(space::vertical().height(XS))
                .push(text("Homeserver").size(LABEL).font(BOLD))
                .push(server)
                .push(text(hint).size(LABEL).color(p.muted))
                .push(primary(
                    "Continue",
                    (!self.server.trim().is_empty()).then_some(Msg::Discover),
                ));
        }
        if !self.notice.is_empty() {
            form = form.push(text(self.notice).size(LABEL).color(p.error));
        }
        form = form
            .push(space::vertical().height(SM))
            .push(divider())
            .push(
                row![
                    glyph(Icon::Lock, p.muted, 16),
                    text("Your session stays in your system credential store.")
                        .size(CAPTION)
                        .color(p.muted)
                ]
                .spacing(SM)
                .align_y(Center),
            );
        let content = container(
            container(form)
                .max_width(448)
                .style(move |_| surface(p.side, LG))
                .padding(XL),
        )
        .padding(MD)
        .center_x(Fill);
        let scene = if self.prefs.appearance.resolve(self.system) {
            MEADOW.clone()
        } else {
            MIDNIGHT.clone()
        };
        let page = stack![
            image(scene)
                .width(Fill)
                .height(Fill)
                .content_fit(iced::ContentFit::Cover),
            container(list(content)).center(Fill)
        ];
        if let Some(menu) = &self.menu {
            stack![
                access::background(page, true),
                self.dialog(self.menu_view(menu))
            ]
            .into()
        } else {
            page.into()
        }
    }
}
