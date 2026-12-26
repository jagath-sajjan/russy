use super::*;
use directory::{Event, Mode};
use iced::widget::column;

impl App {
    pub(super) fn explore(&self) -> View<'_> {
        let p = self.colors();
        let form = &self.directory;
        let mut tabs = row![].spacing(XS);
        for (mode, label) in [
            (Mode::Browse, "Directory"),
            (Mode::Join, "Join"),
            (Mode::Create, "Create"),
        ] {
            tabs = tabs.push(
                button(text(label).size(LABEL))
                    .padding([SM, MD])
                    .style(control(if form.mode == mode {
                        Kind::Selected
                    } else {
                        Kind::Quiet
                    }))
                    .on_press_maybe(
                        (!form.busy || form.mode == Mode::Browse)
                            .then_some(Msg::Explore(Event::Switch(mode))),
                    ),
            );
        }
        let (help, placeholder) = match form.mode {
            Mode::Browse => (
                "Find public rooms on your homeserver.",
                "Search by name or topic",
            ),
            Mode::Join => ("Enter a room alias or Matrix room ID.", "#room:example.org"),
            Mode::Create => ("Name a new private room or Space.", "Name"),
        };
        let mut input_field = text_input(placeholder, &form.input)
            .id("directory")
            .style(input)
            .padding(MD);
        let ready = !form.input.trim().is_empty() && !form.busy;
        let join = Event::Join(form.input.clone());
        if !form.busy {
            input_field = input_field.on_input(|v| Msg::Explore(Event::Input(v)));
            input_field = match form.mode {
                Mode::Browse => input_field.on_submit(Msg::Explore(Event::Search)),
                Mode::Join if ready => input_field.on_submit(Msg::Explore(join.clone())),
                _ => input_field,
            };
        }
        let mut body = column![
            row![
                title("Explore Matrix"),
                space::horizontal(),
                action(Icon::Close, "Close · Esc", Msg::Back, p)
            ]
            .align_y(Center),
            tabs,
            divider(),
            text(help).color(p.secondary).size(LABEL),
            input_field
        ]
        .spacing(LG);
        let submit = |label, event, enabled: bool| {
            button(text(label).size(LABEL).font(BOLD))
                .style(control(Kind::Primary))
                .padding([SM, MD])
                .on_press_maybe(enabled.then_some(Msg::Explore(event)))
        };
        match form.mode {
            Mode::Browse => {
                body = body.push(submit("Search directory", Event::Search, !form.busy));
                for (name, address) in &form.results {
                    body = body.push(divider()).push(
                        row![
                            column![
                                text(name).font(BOLD),
                                text(address).size(CAPTION).color(p.secondary)
                            ]
                            .spacing(XS)
                            .width(Fill),
                            button("Join")
                                .padding([SM, MD])
                                .style(control(Kind::Soft))
                                .on_press_maybe(
                                    (!form.busy)
                                        .then(|| Msg::Explore(Event::Join(address.clone())))
                                )
                        ]
                        .spacing(MD)
                        .align_y(Center),
                    );
                }
            }
            Mode::Join => body = body.push(submit("Join", join, ready)),
            Mode::Create => {
                if let Some(parent) = self.parent() {
                    body = body.push(
                        text(format!("Under {}", parent.name))
                            .size(LABEL)
                            .color(p.secondary),
                    );
                }
                body = body
                    .push(
                        row![
                            glyph(Icon::Alert, p.warning, ICON),
                            text("End-to-end encryption will be off.")
                                .size(LABEL)
                                .color(p.warning)
                        ]
                        .spacing(SM),
                    )
                    .push(
                        row![
                            submit("Create room", Event::Create(false), ready),
                            submit("Create Space", Event::Create(true), ready)
                        ]
                        .spacing(SM),
                    );
            }
        }
        container(list(body).height(Fill)).max_width(580).into()
    }
}
