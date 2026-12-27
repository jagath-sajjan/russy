//! Hover hints are passive overlays. Use the entire control as an exclusion
//! zone, with the scroll translation applied in window coordinates.
use super::*;
use iced::{
    Event, Point, Rectangle, Renderer, Theme, Vector,
    advanced::{Layout, Shell, layout, mouse, overlay, renderer, widget::Tree},
    window,
};
use std::time::Duration;

#[derive(Default)]
pub(super) struct State {
    pending: Option<(Instant, Point)>,
    shown: Option<Box<Shown>>,
}

struct Shown {
    label: String,
    body: View<'static>,
    tree: Tree,
}

impl State {
    pub fn update(
        &mut self,
        label: &str,
        event: &Event,
        position: Option<Point>,
        shell: &mut Shell<'_, Msg>,
    ) {
        match (event, position) {
            (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(here)) => {
                self.clear(shell);
                let deadline = Instant::now() + Duration::from_millis(HINT_DELAY_MS);
                self.pending = Some((deadline, here));
                shell.request_redraw_at(deadline);
            }
            (Event::Window(window::Event::RedrawRequested(now)), Some(here)) => {
                if let Some((deadline, anchor)) = self.pending {
                    if here != anchor {
                        self.clear(shell);
                    } else if *now < deadline {
                        shell.request_redraw_at(deadline);
                    } else {
                        self.pending = None;
                        let body: View = container(
                            text(label.to_owned())
                                .size(CAPTION)
                                .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
                        )
                        .style(panel)
                        .padding([XS, SM])
                        .into();
                        self.shown = Some(Box::new(Shown {
                            label: label.to_owned(),
                            tree: Tree::new(&body),
                            body,
                        }));
                        shell.invalidate_layout();
                    }
                }
            }
            _ => self.clear(shell),
        }
    }
    fn clear(&mut self, shell: &mut Shell<'_, Msg>) {
        self.pending = None;
        if self.shown.take().is_some() {
            shell.request_redraw();
        }
    }

    pub fn overlay(
        &mut self,
        label: &str,
        bounds: Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'_, Msg, Theme, Renderer>> {
        let shown = self.shown.as_mut()?;
        if shown.label != label {
            return None;
        }
        Some(overlay::Element::new(Box::new(Bubble {
            anchor: bounds + translation,
            shown,
        })))
    }
}

fn place(target: Rectangle, size: Size, window: Size) -> Option<Point> {
    let right = window.width - size.width - SM;
    let bottom = window.height - size.height - SM;
    if right < SM || bottom < SM {
        return None;
    }
    let x = (target.center_x() - size.width / 2.).clamp(SM, right);
    let y = (target.center_y() - size.height / 2.).clamp(SM, bottom);
    let above = Point::new(x, target.y - size.height - SM);
    let below = Point::new(x, target.y + target.height + SM);
    let after = Point::new(target.x + target.width + SM, y);
    let before = Point::new(target.x - size.width - SM, y);
    // Keep vertical travel along the community rail clear.
    let options = if target.x + target.width <= RAIL as f32 {
        [after, above, below, before]
    } else if target.height > 2. * target.width {
        [below, above, after, before]
    } else {
        [above, below, after, before]
    };
    options
        .into_iter()
        .find(|p| p.x >= SM && p.x <= right && p.y >= SM && p.y <= bottom)
}

struct Bubble<'a> {
    anchor: Rectangle,
    shown: &'a mut Shown,
}

impl overlay::Overlay<Msg, Theme, Renderer> for Bubble<'_> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let max = Size::new(
            (bounds.width - 2. * SM).clamp(0., HINT_WIDTH),
            bounds.height,
        );
        let body = self.shown.body.as_widget_mut().layout(
            &mut self.shown.tree,
            renderer,
            &layout::Limits::new(Size::ZERO, max),
        );
        // If all four sides are occupied, suppress the hint instead of
        // snapping it back across the target.
        match place(self.anchor, body.size(), bounds) {
            Some(pos) => body.move_to(pos),
            None => layout::Node::new(Size::ZERO),
        }
    }
    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
    ) {
        if layout.bounds().width > 0. {
            self.shown.body.as_widget().draw(
                &self.shown.tree,
                renderer,
                theme,
                style,
                layout,
                mouse::Cursor::Unavailable,
                &layout.bounds(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hints_never_clamp_over_a_control_even_at_window_edges() {
        for window in [Size::new(369., 354.), Size::new(1140., 760.)] {
            for x in [0., 32., window.width / 2., window.width - 32.] {
                for y in [0., SM, window.height / 2., window.height - 32.] {
                    let target = Rectangle::new(Point::new(x, y), Size::new(32., 32.));
                    for size in [Size::new(80., 24.), Size::new(281., 104.)] {
                        let position = place(target, size, window).unwrap();
                        let hint = Rectangle::new(position, size);
                        assert!(!target.intersects(&hint));
                        assert!(hint.x >= SM && hint.x + hint.width <= window.width - SM);
                        assert!(hint.y >= SM && hint.y + hint.height <= window.height - SM);
                    }
                }
            }
            let full = Rectangle::with_size(window);
            assert!(place(full, Size::new(42., 24.), window).is_none());
        }
    }

    #[test]
    fn requires_dwell_and_closes_on_motion_press_or_loss_of_focus() {
        let mut state = State::default();
        let mut messages = vec![];
        let mut shell = Shell::new(&mut messages);
        let position = Point::new(10., 12.);
        let moved = Event::Mouse(mouse::Event::CursorMoved { position });
        for cancel in [
            moved.clone(),
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)),
            Event::Window(window::Event::Unfocused),
        ] {
            state.update("Copy", &moved, Some(position), &mut shell);
            let deadline = state.pending.unwrap().0;
            state.update(
                "Copy",
                &Event::Window(window::Event::RedrawRequested(
                    deadline - Duration::from_millis(1),
                )),
                Some(position),
                &mut shell,
            );
            assert!(state.shown.is_none());
            state.update(
                "Copy",
                &Event::Window(window::Event::RedrawRequested(deadline)),
                Some(position),
                &mut shell,
            );
            assert!(state.shown.is_some());
            state.update("Copy", &cancel, Some(position), &mut shell);
            assert!(state.shown.is_none());
            assert!(!shell.is_event_captured());
        }
    }
}
