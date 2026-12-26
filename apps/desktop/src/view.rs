mod access;
use access::button;
mod actions;
mod attachments;
mod composer;
mod onboarding;
mod people;
mod security;
mod selectable;
mod settings;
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
    widget::{Column, column, container, row, rule, scrollable, space, text, text_input, tooltip},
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
