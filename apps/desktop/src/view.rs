mod actions;
mod attachments;
mod composer;
mod people;
mod security;
mod selectable;
mod timeline;
use super::*;
mod components;
mod navigation;
mod shell;
use chat::Delivery;
use components::*;
use iced::widget::{mouse_area, opaque, stack};
use iced::{
    Center, Element, Fill,
    widget::{
        Column, button, column, container, row, rule, scrollable, space, text, text_input, tooltip,
    },
};
use icons::Icon;

type View<'a> = Element<'a, Msg>;
use design::*;
fn minor(label: &str, msg: Msg) -> View<'_> {
    button(text(label).size(LABEL))
        .style(control(Kind::Soft))
        .padding([7, 11])
        .on_press(msg)
        .into()
}

fn title(s: &str) -> View<'_> {
    text(s).font(BOLD).size(HEADING).into()
}

fn short(s: &str, max: usize) -> String {
    let mut value: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(max + 1)
        .collect();
    if value.chars().count() > max {
        value.pop();
        value.push('…')
    }
    value
}

impl App {
    fn login_view(&self) -> View<'_> {
        let mut form = column![
            text("R U S S Y").size(BODY).font(BOLD).style(text::primary),
            text("Welcome").size(34).font(BOLD)
        ]
        .spacing(LG);
        if self.busy {
            form = form.push(text(if self.methods.is_some() {
                "Signing in… Complete any browser prompts."
            } else {
                "Connecting…"
            }));
        } else if self.restore_error {
            form=form.push(minor("Retry restore",Msg::Restore)).push(text("Forgetting removes access to local keys and messages. Check your backup first.")).push(button("Forget local session").style(control(Kind::Danger)).on_press(Msg::Forget));
        } else if let Some(m) = &self.methods {
            form = form
                .push(text("Confirm your Matrix homeserver"))
                .push(text(&m.url).font(BOLD));
            if m.sso {
                form = form.push(
                    button("Continue in browser")
                        .padding(12)
                        .width(Fill)
                        .on_press(Msg::Login(true)),
                )
            }
            if m.password {
                form = form
                    .push(
                        text_input("@you:server or username", &self.user)
                            .style(input)
                            .on_input(Msg::User)
                            .on_submit(Msg::Tab(false))
                            .padding(12),
                    )
                    .push(
                        text_input("Password", &self.secret)
                            .style(input)
                            .secure(true)
                            .on_input(Msg::Secret)
                            .on_submit(Msg::Login(false))
                            .padding(12),
                    )
                    .push(
                        button("Sign in")
                            .width(Fill)
                            .padding(12)
                            .on_press(Msg::Login(false)),
                    );
            } else if !m.sso {
                form = form.push(text("This server offers no supported sign-in method."))
            }
            form = form.push(minor("Change server", Msg::Reset));
        } else {
            form = form
                .push(text("Enter your Matrix server name or HTTPS URL."))
                .push(
                    text_input("matrix.org", &self.server)
                        .style(input)
                        .on_input(Msg::Server)
                        .on_submit(Msg::Discover)
                        .padding(12),
                )
                .push(
                    button("Continue")
                        .style(control(Kind::Primary))
                        .padding(12)
                        .width(Fill)
                        .on_press(Msg::Discover),
                );
        }
        if !self.notice.is_empty() {
            form = form.push(text(self.notice).style(text::danger))
        }
        form = form.push(text("Desktop alpha   /   One session on this device").size(CAPTION));
        container(container(form).max_width(428).padding(XL).style(panel))
            .center(Fill)
            .into()
    }

    fn account_view<'a>(&'a self, client: &'a Client) -> View<'a> {
        let tabs = row![
            minor("Account", Msg::Settings(Page::Account)),
            minor("Devices", Msg::Settings(Page::Devices)),
            minor("Recovery", Msg::Settings(Page::Recovery)),
            minor("Close", Msg::Back)
        ]
        .spacing(SM)
        .wrap();
        let body: View = match self.page {
            Page::Devices => self.security_view(true),
            Page::Recovery => self.security_view(false),
            Page::Account => column![
                title("My account"),
                text(client.user_id().map_or("", |u| u.as_str())),
                text(client.homeserver().to_string()),
                minor("Switch appearance", Msg::Theme),
                minor(
                    if self.newline {
                        "Enter inserts a line"
                    } else {
                        "Enter sends"
                    },
                    Msg::ToggleEnter
                ),
                minor("Sign out…", Msg::Menu(Menu::Logout))
            ]
            .spacing(LG)
            .into(),
        };
        list(column![tabs, body].spacing(XL)).into()
    }
    fn explore(&self) -> View<'_> {
        let mut body = column![
            row![
                title("Explore Matrix"),
                space::horizontal(),
                minor("Close", Msg::Back)
            ],
            text_input("Name, #alias:server or !room:server", &self.field)
                .style(input)
                .on_input(Msg::Field)
                .padding(10),
            row![
                minor("Search directory", Msg::Search),
                minor("Join address", Msg::Join(self.field.clone()))
            ]
            .spacing(SM),
            rule::horizontal(1),
            text("Create a private, unencrypted room or Space using the name above."),
            text(if matches!(self.section, Section::Space(_)) {
                "Will be linked under the selected Space."
            } else {
                "No parent Space."
            }),
            row![
                minor("Create room", Msg::Create(false)),
                minor("Create Space", Msg::Create(true))
            ]
            .spacing(SM),
            rule::horizontal(1)
        ]
        .spacing(14);
        for (name, address) in &self.results {
            body = body.push(row![
                column![text(name), text(address).size(CAPTION)].width(Fill),
                minor("Join", Msg::Join(address.clone()))
            ]);
        }
        scrollable(body).into()
    }

    fn chat_view(&self) -> View<'_> {
        let Some(c) = self.current() else {
            return container(
                column![
                    title("Your conversations"),
                    text("Pick a room or browse a Space from the left.")
                ]
                .spacing(MD),
            )
            .center(Fill)
            .into();
        };
        let mut body = column![self.header(c), divider()];
        if self.find {
            body = body.push(
                container(
                    text_input("Search loaded messages", &self.query)
                        .id("query")
                        .style(input)
                        .on_input(Msg::Query)
                        .padding(SM),
                )
                .padding(SM),
            );
        }
        if self.timeline.is_none() {
            if self.loading {
                body = body.push(text("Opening conversation…"))
            } else {
                body = body.push(minor("Open room", Msg::Select(c.id.clone())))
            }
            return body.into();
        }
        body = body.push(self.timeline_view());
        body.push(self.composer()).into()
    }
}
