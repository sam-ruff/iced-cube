use iced::widget::{column, container, text};
use iced::{Element, Length};
use iced_cube::button;
use iced_cube::icon_button::icon_button;
use iced_cube::lucide;
use iced_cube::overlay::dialog::{Size, dialog};
use iced_cube::primitives::button::Variant;
use iced_cube::textarea::{self, textarea};

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Close,
    Toggle,
    Edit(textarea::Action),
}

#[derive(Debug)]
pub struct Example {
    open: bool,
    expanded: bool,
    notes: textarea::Content,
}

impl Default for Example {
    fn default() -> Self {
        Self {
            open: true,
            expanded: false,
            notes: textarea::Content::with_text(
                "Agenda\n- Review last sprint\n- Pick the goal\n- Capacity check",
            ),
        }
    }
}

impl Example {
    pub fn update(&mut self, message: Message) {
        match message {
            Message::Open => self.open = true,
            Message::Close => self.open = false,
            Message::Toggle => self.expanded = !self.expanded,
            Message::Edit(action) => self.notes.perform(action),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let (glyph, label, width) = if self.expanded {
            (lucide!(Minimize2), "Shrink", 680.0)
        } else {
            (lucide!(Maximize2), "Expand", Size::Md.width())
        };
        let toggle = icon_button(glyph).label(label).on_press(Message::Toggle);
        let notes = textarea(&self.notes)
            .on_action(Message::Edit)
            .height(Length::Fixed(120.0));
        let base = button("Edit note")
            .variant(Variant::Outline)
            .on_press(Message::Open);

        dialog(container(base).padding(24))
            .open(self.open)
            .title("Edit note")
            .header_action(toggle)
            .width(width)
            .body(column![text("Notes").size(14), notes].spacing(8))
            .action(
                button("Cancel")
                    .variant(Variant::Outline)
                    .on_press(Message::Close),
            )
            .action(button("Save").on_press(Message::Close))
            .on_dismiss(Message::Close)
            .into()
    }
}
