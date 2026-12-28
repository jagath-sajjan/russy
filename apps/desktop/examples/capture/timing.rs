// Native redraw intervals. Never subscribes to frames in the desktop binary.
use super::*;
use iced::widget::text_editor::{Action, Edit};

#[derive(Debug, Clone)]
enum Event {
    App(Box<Msg>),
    Frame(Instant),
}

struct Run {
    app: App,
    frames: Vec<Instant>,
    samples: usize,
    offsets: usize,
}

fn wrap(msg: Msg) -> Event {
    Event::App(Box::new(msg))
}

impl Run {
    fn view(&self) -> iced::Element<'_, Event> {
        self.app.view().map(wrap)
    }

    fn update(&mut self, event: Event) -> Task<Event> {
        let stamp = match event {
            Event::App(msg) => {
                if matches!(*msg, Msg::AtLatest(_)) {
                    self.offsets += 1;
                }
                return self.app.update(*msg).map(wrap);
            }
            Event::Frame(stamp) => stamp,
        };
        // Move off the bottom once and allow the jump button to appear.
        let n = self.frames.len();
        self.frames.push(stamp);
        if n == 2 {
            return scroll(100.);
        }
        if n < 8 {
            return Task::none();
        }
        if n == 8 {
            eprintln!(
                "Stayed away from latest after one scroll: {}",
                self.app.history.away
            );
        }
        let i = n - 8;
        let step = i % self.samples;
        if step == 0 && i > 0 {
            let label = ["scroll", "type", "hover"][i / self.samples - 1];
            let mut ms = self.frames[n - self.samples..=n]
                .windows(2)
                .map(|pair| pair[1].duration_since(pair[0]).as_secs_f64() * 1000.)
                .collect::<Vec<_>>();
            ms.sort_by(f64::total_cmp);
            eprintln!(
                "{label}: {} intervals, median {:.2} ms, p95 {:.2} ms, scroll notifications {}",
                ms.len(),
                ms[ms.len() / 2],
                ms[(95 * ms.len()).div_ceil(100) - 1],
                self.offsets
            );
            self.offsets = 0;
        }
        match i / self.samples {
            0 => scroll(100. + (step % 40) as f32 * 17.),
            1 => self
                .app
                .update(Msg::Draft(Action::Edit(Edit::Insert('x'))))
                .map(wrap),
            2 => {
                let id = self.app.lines[self.app.lines.len() - 1 - step % 6]
                    .id
                    .clone();
                self.app.update(Msg::Hover(id, true)).map(wrap)
            }
            _ => iced::exit(),
        }
    }
}

fn scroll(y: f32) -> Task<Event> {
    operation::scroll_to("history", operation::AbsoluteOffset { x: 0., y })
}

pub(super) fn measure(
    boot: impl Fn() -> (App, Task<Msg>) + 'static,
    size: Size,
    light: bool,
    samples: usize,
) -> iced::Result {
    iced::application(
        move || {
            let (mut app, task) = boot();
            app.prefs.no_typing = true;
            assert!(app.lines.len() >= 60 && app.rights.send);
            (
                Run {
                    app,
                    frames: Vec::new(),
                    samples,
                    offsets: 0,
                },
                task.map(wrap),
            )
        },
        Run::update,
        Run::view,
    )
    .subscription(|_| window::frames().map(Event::Frame))
    .window_size(size)
    .settings(design::typography())
    .theme(move |_: &Run| design::theme(light))
    .run()
}
