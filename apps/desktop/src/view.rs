mod access;
use access::button;
mod actions;
mod attachments;
mod composer;
mod emoji_picker;
mod explore;
mod gif_picker;
mod hint;
mod onboarding;
mod people;
mod player;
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
    widget::{Column, column, container, row, scrollable, space, text, text_input},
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
    fn chat_view(&self) -> View<'_> {
        let p = self.colors();
        let Some(c) = self.current() else {
            return container(
                column![
                    glyph(Icon::Brand, p.accent, 44),
                    title("Your conversations"),
                    text("Choose a room or find a community.")
                        .size(LABEL)
                        .color(p.secondary),
                    row![
                        minor("Find a room", Msg::Quick),
                        minor("Join or create", Msg::Show(Panel::Explore))
                    ]
                    .spacing(SM)
                ]
                .align_x(Center)
                .spacing(MD),
            )
            .center(Fill)
            .into();
        };
        let mut body = column![self.header(c), divider()];
        if self.find {
            body = body.push(
                container(
                    row![
                        text_input("Search loaded messages", &self.query)
                            .id("query")
                            .style(input)
                            .on_input(Msg::Query)
                            .padding(SM),
                        action(Icon::Close, "Close search", Msg::Find, p)
                    ]
                    .spacing(SM)
                    .align_y(Center),
                )
                .padding(SM),
            );
        }
        if self.timeline.is_none() {
            if self.loading {
                body = body.push(
                    container(text("Opening conversation…").color(p.secondary).size(LABEL))
                        .center(Fill),
                )
            } else {
                body =
                    body.push(container(minor("Open room", Msg::Select(c.id.clone()))).center(Fill))
            }
            return body.into();
        }
        body = body.push(self.timeline_view());
        body.push(self.composer()).into()
    }
}
