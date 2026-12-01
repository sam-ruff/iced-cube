//! Keyboard focus that moves between the stops of one group, such as an
//! accordion's headers, with keys rather than only with Tab.
//!
//! Each stop is a [`keyed`](super::keyed) widget built with `.roving()`,
//! which reports its scope to operations. While one of them has keys, the
//! group resolves its step keys first and hands focus to the target stop.

use std::any::Any;

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, Widget};
use iced::advanced::{Clipboard, Shell, overlay, renderer};
use iced::keyboard::{self, Key, Modifiers};
use iced::{Element, Event, Length, Rectangle, Renderer, Size, Theme, Vector, mouse};

use super::keyed::Scope;

/// Where a key sends focus within a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Next,
    Previous,
    First,
    Last,
}

impl Step {
    /// The stop focus lands on from `current` among `len` stops, wrapping.
    fn target(self, current: usize, len: usize) -> usize {
        match self {
            Step::Next => (current + 1) % len,
            Step::Previous => (current + len - 1) % len,
            Step::First => 0,
            Step::Last => len - 1,
        }
    }
}

/// Reported by a group, so the stops of a group nested in its content are
/// left to that group.
struct Group;

/// Visits the scope of every stop in a group, in tree order.
struct Stops<F> {
    visit: F,
    skip: bool,
}

impl<F: FnMut(&mut Scope) + Send> Operation for Stops<F> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if std::mem::take(&mut self.skip) {
            return;
        }
        operate(self);
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        if state.is::<Group>() {
            self.skip = true;
            return;
        }
        if let Some(scope) = state.downcast_mut::<Scope>() {
            (self.visit)(scope);
        }
    }
}

type ToStep<'a> = Box<dyn Fn(&Key, Modifiers) -> Option<Step> + 'a>;

/// Wraps a group whose stops are `keyed(..).roving()` widgets.
pub(crate) struct Roving<'a, Message> {
    content: Element<'a, Message>,
    to_step: ToStep<'a>,
}

/// Moves focus between the stops in `content` for the keys `to_step` turns
/// into a [`Step`], while one of them has keys.
pub(crate) fn roving<'a, Message>(
    content: impl Into<Element<'a, Message>>,
    to_step: impl Fn(&Key, Modifiers) -> Option<Step> + 'a,
) -> Roving<'a, Message> {
    Roving {
        content: content.into(),
        to_step: Box::new(to_step),
    }
}

impl<Message> Roving<'_, Message> {
    fn visit(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        visit: impl FnMut(&mut Scope) + Send,
    ) {
        let mut stops = Stops { visit, skip: false };
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, &mut stops);
    }

    /// Hands focus on from the stop with keys. Returns whether it moved.
    fn step(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        step: Step,
    ) -> bool {
        let mut keys = Vec::new();
        self.visit(tree, layout, renderer, |scope| keys.push(scope.has_keys()));
        let Some(current) = keys.iter().position(|has| *has) else {
            return false;
        };
        let target = step.target(current, keys.len());
        let mut index = 0;
        self.visit(tree, layout, renderer, |scope| {
            scope.unfocus();
            if index == target {
                scope.focus();
            }
            index += 1;
        });
        true
    }
}

impl<Message> Widget<Message, Theme, Renderer> for Roving<'_, Message> {
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.content
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.custom(None, layout.bounds(), &mut Group);
        self.content
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
            && !shell.is_event_captured()
            && let Some(step) = (self.to_step)(key, *modifiers)
            && self.step(tree, layout, renderer, step)
        {
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        self.content.as_widget_mut().overlay(
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<Roving<'a, Message>> for Element<'a, Message> {
    fn from(roving: Roving<'a, Message>) -> Self {
        Element::new(roving)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_wrap_and_jump_to_the_ends() {
        assert_eq!(Step::Next.target(0, 3), 1);
        assert_eq!(Step::Next.target(2, 3), 0);
        assert_eq!(Step::Previous.target(0, 3), 2);
        assert_eq!(Step::Previous.target(2, 3), 1);
        assert_eq!(Step::First.target(2, 3), 0);
        assert_eq!(Step::Last.target(0, 3), 2);
        assert_eq!(Step::Next.target(0, 1), 0);
    }

    #[test]
    fn stops_skip_a_nested_group() {
        let mut seen = 0;
        {
            let mut stops = Stops {
                visit: |_: &mut Scope| seen += 1,
                skip: false,
            };
            let bounds = Rectangle::default();
            stops.custom(None, bounds, &mut Scope::default());
            stops.custom(None, bounds, &mut Group);
            stops.traverse(&mut |operation| {
                operation.custom(None, bounds, &mut Scope::default());
            });
            stops.traverse(&mut |operation| {
                operation.custom(None, bounds, &mut Scope::default());
            });
        }
        assert_eq!(seen, 2, "the nested group's stop is left out");
    }
}
