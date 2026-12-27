//! Add keyboard focus to Iced buttons, and isolate the background of a modal.
use super::*;
use iced::{
    Event, Length, Padding, Rectangle, Renderer, Theme,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
        widget::{Operation, Tree, operation::focusable::Focusable, tree},
    },
    keyboard::{Key, key::Named},
    widget::button as native,
};

pub(super) struct Button<'a> {
    inner: native::Button<'a, Msg>,
    key: Option<&'a str>,
    msg: Option<Msg>,
}
pub(super) fn button<'a>(child: impl Into<View<'a>>) -> Button<'a> {
    Button {
        inner: native(child),
        key: None,
        msg: None,
    }
}
impl<'a> Button<'a> {
    // Recycled rows must never inherit a different item's pressed state.
    pub(super) fn key(mut self, key: &'a str) -> Self {
        self.key = Some(key);
        self
    }
    pub(super) fn padding(mut self, value: impl Into<Padding>) -> Self {
        self.inner = self.inner.padding(value);
        self
    }
    pub(super) fn width(mut self, value: impl Into<Length>) -> Self {
        self.inner = self.inner.width(value);
        self
    }
    pub(super) fn style(
        mut self,
        style: impl Fn(&Theme, native::Status) -> native::Style + 'a,
    ) -> Self {
        self.inner = self.inner.style(style);
        self
    }
    pub(super) fn on_press(self, msg: Msg) -> Self {
        self.on_press_maybe(Some(msg))
    }
    pub(super) fn on_press_maybe(mut self, msg: Option<Msg>) -> Self {
        self.inner = self.inner.on_press_maybe(msg.clone());
        self.msg = msg;
        self
    }
}
impl<'a> From<Button<'a>> for View<'a> {
    fn from(b: Button<'a>) -> Self {
        Element::new(Frame {
            inner: b.inner.into(),
            key: b.key,
            msg: b.msg,
            blocked: false,
            label: None,
        })
    }
}
pub(super) fn background<'a>(inner: impl Into<View<'a>>, blocked: bool) -> View<'a> {
    Element::new(Frame {
        inner: inner.into(),
        key: None,
        msg: None,
        blocked,
        label: None,
    })
}
pub(super) fn hint(inner: View<'_>, label: String, above: f32, below: f32) -> View<'_> {
    Element::new(Frame {
        inner,
        key: None,
        msg: None,
        blocked: false,
        label: Some((label, above, below)),
    })
}
struct Frame<'a> {
    inner: View<'a>,
    key: Option<&'a str>,
    msg: Option<Msg>,
    blocked: bool,
    label: Option<(String, f32, f32)>,
}
#[derive(Default)]
struct Focus(bool, Option<String>, hint::State);
impl Focusable for Focus {
    fn focus(&mut self) {
        self.0 = true;
    }
    fn unfocus(&mut self) {
        self.0 = false;
    }
    fn is_focused(&self) -> bool {
        self.0
    }
}
impl Widget<Msg, Theme, Renderer> for Frame<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Focus>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Focus(
            false,
            self.key.map(str::to_owned),
            hint::State::default(),
        ))
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.inner)]
    }
    fn diff(&self, tree: &mut Tree) {
        if tree.state.downcast_ref::<Focus>().1.as_deref() != self.key {
            tree.state = self.state();
            tree.children.clear();
        }
        tree.diff_children(std::slice::from_ref(&self.inner));
    }
    fn size(&self) -> Size<Length> {
        self.inner.as_widget().size()
    }
    fn size_hint(&self) -> Size<Length> {
        self.inner.as_widget().size_hint()
    }
    fn layout(&mut self, tree: &mut Tree, r: &Renderer, limits: &layout::Limits) -> layout::Node {
        self.inner
            .as_widget_mut()
            .layout(&mut tree.children[0], r, limits)
    }
    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        r: &Renderer,
        operation: &mut dyn Operation,
    ) {
        if self.blocked {
            return;
        }
        if self.msg.is_some() {
            operation.focusable(None, layout.bounds(), tree.state.downcast_mut::<Focus>());
        }
        self.inner
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, r, operation);
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        r: &Renderer,
    ) -> mouse::Interaction {
        if self.blocked {
            return mouse::Interaction::None;
        }
        self.inner
            .as_widget()
            .mouse_interaction(&tree.children[0], layout, cursor, viewport, r)
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        r: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        if self.blocked && !matches!(event, Event::Window(_)) {
            return;
        }
        let cursor = if self.blocked {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let focus = tree.state.downcast_mut::<Focus>();
        if let Some((label, _, _)) = &self.label {
            let position = cursor
                .position_over(layout.bounds())
                .filter(|point| viewport.contains(*point));
            focus.2.update(label, event, position, shell);
        }
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_)) => focus.unfocus(),
            Event::Keyboard(iced::keyboard::Event::KeyPressed {
                key: Key::Named(Named::Enter | Named::Space),
                repeat: false,
                ..
            }) if focus.0 && !shell.is_event_captured() => {
                if let Some(msg) = self.msg.clone() {
                    shell.publish(msg);
                    shell.capture_event();
                    return;
                }
            }
            _ => {}
        }
        self.inner.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            r,
            clipboard,
            shell,
            viewport,
        )
    }
    fn draw(
        &self,
        tree: &Tree,
        r: &mut Renderer,
        t: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.inner
            .as_widget()
            .draw(&tree.children[0], r, t, style, layout, cursor, viewport);
        if self.msg.is_some() && tree.state.downcast_ref::<Focus>().0 {
            use iced::advanced::Renderer as _;
            r.fill_quad(
                renderer::Quad {
                    bounds: layout.bounds(),
                    border: iced::Border::default()
                        .color(tokens(t).accent)
                        .width(2)
                        .rounded(RADIUS),
                    ..Default::default()
                },
                iced::Color::TRANSPARENT,
            );
        }
    }
    fn overlay<'a>(
        &'a mut self,
        tree: &'a mut Tree,
        layout: Layout<'a>,
        r: &Renderer,
        viewport: &Rectangle,
        translation: iced::Vector,
    ) -> Option<iced::advanced::overlay::Element<'a, Msg, Theme, Renderer>> {
        if self.blocked {
            return None;
        }
        let inner = self.inner.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            r,
            viewport,
            translation,
        );
        inner.or_else(|| {
            let (label, above, below) = self.label.as_ref()?;
            let mut bounds = layout.bounds();
            bounds.y -= above;
            bounds.height += above + below;
            tree.state
                .downcast_mut::<Focus>()
                .2
                .overlay(label, bounds, translation)
        })
    }
}
