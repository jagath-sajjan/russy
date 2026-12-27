// Inject a stationary pointer into the isolated window. This never moves
// the desktop cursor or clicks outside the example.
use super::*;
use iced::{
    Element, Event, Length, Point, Rectangle, Renderer, Theme, Vector,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, mouse, overlay, renderer,
        widget::{Operation, Tree, tree},
    },
};

pub static POINTER: std::sync::LazyLock<Option<Pointer>> = std::sync::LazyLock::new(Pointer::read);
pub fn view(app: &App) -> Element<'_, Msg> {
    if let Some(pointer) = *POINTER {
        pointer.view(app)
    } else {
        app.view()
    }
}

#[derive(Clone, Copy)]
pub struct Pointer {
    at: Point,
    click: bool,
}
impl Pointer {
    pub fn read() -> Option<Self> {
        let value = std::env::var("HOVER").ok()?;
        let (x, y) = value.split_once(',').expect("HOVER=x,y");
        Some(Self {
            at: Point::new(x.parse().unwrap(), y.parse().unwrap()),
            click: std::env::var_os("CLICK").is_some(),
        })
    }
    pub fn view(self, app: &App) -> Element<'_, Msg> {
        Element::new(Replay {
            pointer: self,
            inner: app.view(),
        })
    }
}
struct Replay<'a> {
    pointer: Pointer,
    inner: Element<'a, Msg>,
}
#[derive(Default)]
struct State {
    start: Option<Instant>,
    moved: bool,
    clicked: bool,
}
impl Widget<Msg, Theme, Renderer> for Replay<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }
    fn diff(&self, t: &mut Tree) {
        t.diff_children(std::slice::from_ref(&self.inner));
    }
    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }
    fn layout(&mut self, t: &mut Tree, r: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.inner
            .as_widget_mut()
            .layout(&mut t.children[0], r, limits)
    }
    fn operate(&mut self, t: &mut Tree, layout: Layout<'_>, r: &Renderer, op: &mut dyn Operation) {
        self.inner
            .as_widget_mut()
            .operate(&mut t.children[0], layout, r, op);
    }
    fn update(
        &mut self,
        t: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        r: &Renderer,
        c: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        vp: &Rectangle,
    ) {
        use std::time::Duration;
        if matches!(event, Event::Mouse(_)) {
            return;
        }
        let state = t.state.downcast_mut::<State>();
        let position = self.pointer.at;
        let cursor = mouse::Cursor::Available(position);
        let widget = self.inner.as_widget_mut();
        let tree = &mut t.children[0];
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let start = *state.start.get_or_insert(*now);
            let hover = start + Duration::from_millis(300);
            let press = hover + Duration::from_millis(850);
            if !state.moved {
                if *now >= hover {
                    widget.update(
                        tree,
                        &Event::Mouse(mouse::Event::CursorMoved { position }),
                        layout,
                        cursor,
                        r,
                        c,
                        shell,
                        vp,
                    );
                    state.moved = true;
                } else {
                    shell.request_redraw_at(hover);
                }
            }
            if self.pointer.click && !state.clicked {
                if *now >= press {
                    for event in [
                        mouse::Event::ButtonPressed(mouse::Button::Left),
                        mouse::Event::ButtonReleased(mouse::Button::Left),
                    ] {
                        let mut messages = vec![];
                        let mut child = Shell::new(&mut messages);
                        widget.update(
                            tree,
                            &Event::Mouse(event),
                            layout,
                            cursor,
                            r,
                            c,
                            &mut child,
                            vp,
                        );
                        for msg in messages {
                            shell.publish(msg);
                        }
                    }
                    state.clicked = true;
                    shell.request_redraw();
                } else {
                    shell.request_redraw_at(press);
                }
            }
        }
        widget.update(tree, event, layout, cursor, r, c, shell, vp);
    }
    fn draw(
        &self,
        t: &Tree,
        r: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        vp: &Rectangle,
    ) {
        self.inner.as_widget().draw(
            &t.children[0],
            r,
            theme,
            style,
            layout,
            mouse::Cursor::Available(self.pointer.at),
            vp,
        );
    }
    fn overlay<'a>(
        &'a mut self,
        t: &'a mut Tree,
        layout: Layout<'a>,
        r: &Renderer,
        vp: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'a, Msg, Theme, Renderer>> {
        self.inner
            .as_widget_mut()
            .overlay(&mut t.children[0], layout, r, vp, translation)
    }
}
