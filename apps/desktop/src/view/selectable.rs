//! Keep pointer selection and native copy shortcuts without trapping scroll
//! events in an editor or making event bodies writable.
use super::*;
use iced::{
    Event, Length, Rectangle, Renderer, Theme,
    advanced::{
        Clipboard, Layout, Shell, Widget, layout, mouse, renderer,
        widget::{Tree, tree},
    },
    widget::text_editor,
};

struct ReadOnly<'a>(View<'a>);
impl Widget<Msg, Theme, Renderer> for ReadOnly<'_> {
    fn tag(&self) -> tree::Tag {
        self.0.as_widget().tag()
    }
    fn state(&self) -> tree::State {
        self.0.as_widget().state()
    }
    fn size(&self) -> Size<Length> {
        self.0.as_widget().size()
    }
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.0.as_widget_mut().layout(tree, renderer, limits)
    }
    fn mouse_interaction(
        &self,
        _: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Text
        } else {
            mouse::Interaction::None
        }
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        if !matches!(
            event,
            Event::Mouse(mouse::Event::WheelScrolled { .. }) | Event::InputMethod(_)
        ) {
            self.0.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.0
            .as_widget()
            .draw(tree, renderer, theme, style, layout, cursor, viewport);
    }
}
pub fn body<'a>(d: &'a history::Display, id: &'a ItemId, interactive: bool) -> View<'a> {
    // A platform text paragraph remains the source of visible glyphs. The
    // transparent editor supplies hit testing and paints only the selection.
    let paragraph = text(&d.body)
        .font(SANS)
        .size(15.36)
        .line_height(text::LineHeight::Relative(1.43))
        .style(|t| text::Style {
            color: Some(tokens(t).message),
        })
        .width(Fill)
        .wrapping(text::Wrapping::WordOrGlyph);
    if !interactive {
        return paragraph.into();
    }
    let content = d
        .content
        .get_or_init(|| text_editor::Content::with_text(&d.body));
    let editor = text_editor(content)
        .height(iced::Shrink)
        .padding(0)
        .font(SANS)
        .size(15.36)
        .line_height(text::LineHeight::Relative(1.43))
        .wrapping(text::Wrapping::WordOrGlyph)
        .on_action(move |a| Msg::SelectText(id.clone(), a))
        .key_binding(|press| {
            use text_editor::Binding::*;
            match text_editor::Binding::from_key_press(press)? {
                b @ (Copy | SelectAll | Select(_) | Move(_) | SelectWord | SelectLine) => Some(b),
                _ => None,
            }
        })
        .style(|t, _| {
            let p = tokens(t);
            text_editor::Style {
                background: iced::Color::TRANSPARENT.into(),
                border: Default::default(),
                placeholder: p.muted,
                value: iced::Color::TRANSPARENT,
                selection: p.accent.scale_alpha(0.38),
            }
        });
    stack![paragraph, Element::new(ReadOnly(editor.into()))].into()
}
