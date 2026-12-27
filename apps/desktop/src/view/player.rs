//! GIF redraws are local to the visible player. A frame advances in widget
//! state, without a timer subscription or a message rebuilding the chat.
use super::*;
use animation::{Clip, Preview};
use iced::{
    ContentFit, Event, Length, Rectangle, Renderer, Size, Theme,
    advanced::{
        Clipboard, Layout, Shell, Widget,
        image::Id,
        layout, mouse, renderer,
        widget::{Tree, tree},
    },
    widget::image,
    window,
};

pub(super) fn picture(
    preview: &Preview,
    playing: bool,
    width: impl Into<Length>,
    height: impl Into<Length>,
    radius: f32,
) -> View<'_> {
    let width = width.into();
    let height = height.into();
    match &preview.clip {
        Some(clip) => Element::new(Player {
            clip,
            playing,
            width,
            height,
            radius,
        }),
        None => image(preview.image.clone())
            .width(width)
            .height(height)
            .border_radius(radius)
            .content_fit(ContentFit::ScaleDown)
            .into(),
    }
}

struct Player<'a> {
    clip: &'a Clip,
    playing: bool,
    width: Length,
    height: Length,
    radius: f32,
}

struct Playback {
    id: Id,
    frame: usize,
    next: Option<Instant>,
    unfocused: bool,
}
impl Playback {
    fn tick(&mut self, clip: &Clip, now: Instant, active: bool) -> Option<Instant> {
        if self.unfocused || !active {
            self.next = None;
            return None;
        }
        if self.next.is_some_and(|t| now >= t) {
            self.frame = (self.frame + 1) % clip.frames.len();
            self.next = None;
        }
        // Never run a backlog of missed frames after a slow draw or sleep.
        Some(*self.next.get_or_insert(now + clip.frames[self.frame].delay))
    }
}

impl Widget<Msg, Theme, Renderer> for Player<'_> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Playback>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(Playback {
            id: self.clip.frames[0].handle.id(),
            frame: 0,
            next: None,
            unfocused: false,
        })
    }
    fn diff(&self, tree: &mut Tree) {
        if tree.state.downcast_ref::<Playback>().id != self.clip.frames[0].handle.id() {
            tree.state = self.state();
        }
    }
    fn size(&self) -> Size<Length> {
        Size::new(self.width, self.height)
    }
    fn layout(
        &mut self,
        _: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        image::layout(
            renderer,
            limits,
            &self.clip.frames[0].handle,
            self.width,
            self.height,
            None,
            ContentFit::ScaleDown,
            Default::default(),
            false,
        )
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<Playback>();
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                let visible = self.playing && viewport.intersects(&layout.bounds());
                if let Some(deadline) = state.tick(self.clip, *now, visible) {
                    shell.request_redraw_at(deadline);
                }
            }
            Event::Window(window::Event::Unfocused) => {
                state.unfocused = true;
                state.next = None;
            }
            Event::Window(window::Event::Focused) => {
                state.unfocused = false;
                if self.playing {
                    shell.request_redraw();
                }
            }
            _ => {}
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _: &Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        if !viewport.intersects(&layout.bounds()) {
            return;
        }
        let index = tree.state.downcast_ref::<Playback>().frame;
        image::draw(
            renderer,
            layout,
            &self.clip.frames[index].handle,
            None,
            self.radius.into(),
            ContentFit::ScaleDown,
            Default::default(),
            Default::default(),
            1.,
            1.,
        );
    }
}

#[test]
fn playback_pauses_without_queueing_missed_frames() {
    use animation::Frame;
    use std::time::Duration;
    let delay = Duration::from_millis(100);
    let frames = (0..3)
        .map(|_| Frame {
            handle: image::Handle::from_rgba(1, 1, vec![255; 4]),
            delay,
        })
        .collect();
    let clip = Clip { frames };
    let mut clock = Playback {
        id: clip.frames[0].handle.id(),
        frame: 0,
        next: None,
        unfocused: false,
    };
    let start = Instant::now();
    assert_eq!(clock.tick(&clip, start, true), Some(start + delay));
    assert_eq!(clock.tick(&clip, start + delay, false), None);
    assert_eq!(clock.frame, 0);
    clock.tick(&clip, start + 10 * delay, true);
    clock.tick(&clip, start + 12 * delay, true);
    assert_eq!(clock.frame, 1);
    clock.unfocused = true;
    assert_eq!(clock.tick(&clip, start + 13 * delay, true), None);
}
