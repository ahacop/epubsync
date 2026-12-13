use epubsync_core::metadata::normalize_tag;
use epubsync_core::query::TagCount;
use iced::widget::{
    self, button, center, column, container, mouse_area, opaque, row, scrollable, space, stack,
    text, text_input,
};
use iced::{Center, Element, Fill, Task, padding};

use crate::Message;
use crate::theme::{self, BODY, SANS_MEDIUM, SANS_SEMIBOLD};

const WIDTH: f32 = 220.0;
const ROW_HEIGHT: f32 = 28.0;
const INSET: f32 = 14.0;
const DIALOG_WIDTH: f32 = 440.0;

pub struct Rename {
    pub tag: String,
    pub input: String,
    pub error: Option<String>,
}

impl Rename {
    pub fn new(tag: String) -> Rename {
        Rename {
            input: tag.clone(),
            tag,
            error: None,
        }
    }

    pub fn new_tag(&self) -> Option<String> {
        Some(normalize_tag(&self.input)).filter(|new| !new.is_empty() && *new != self.tag)
    }
}

fn input_id() -> widget::Id {
    widget::Id::new("rename-tag")
}

pub fn focus_input() -> Task<Message> {
    widget::operation::focus(input_id())
}

pub fn view<'a>(
    tags: &'a [TagCount],
    selected: Option<&'a String>,
    can_rename: bool,
) -> Element<'a, Message> {
    let rename = selected.map(|_| {
        Element::from(
            button(text("Rename…").size(12))
                .on_press_maybe(can_rename.then_some(Message::AskRename))
                .padding([2, 7])
                .style(theme::action),
        )
    });
    let header = container(
        row![
            theme::label("Tags").style(theme::text_color(|c| c.muted)),
            space().width(Fill),
        ]
        .extend(rename)
        .align_y(Center),
    )
    .width(Fill)
    .height(theme::HEADER)
    .align_y(Center)
    .padding(padding::horizontal(INSET))
    .style(theme::ground(|c| c.window));
    let rows = column(
        tags.iter()
            .map(|tag| tag_row(tag, selected == Some(&tag.tag))),
    );
    let pane = column![header, theme::hline(), scrollable(rows).height(Fill)];
    row![
        container(pane)
            .width(WIDTH)
            .height(Fill)
            .style(theme::ground(|c| c.surface)),
        theme::vline(),
    ]
    .into()
}

fn tag_row(tag: &TagCount, selected: bool) -> Element<'_, Message> {
    let name = container(text(&tag.tag).size(BODY).wrapping(text::Wrapping::None))
        .width(Fill)
        .clip(true);
    let count = text(tag.count.to_string())
        .size(12)
        .style(theme::text_color(|c| c.muted));
    button(row![name, count].spacing(8).align_y(Center).height(Fill))
        .on_press(Message::Tag(tag.tag.clone()))
        .width(Fill)
        .height(ROW_HEIGHT)
        .padding(padding::horizontal(INSET))
        .style(theme::row(selected))
        .into()
}

fn title(tag: &str) -> String {
    format!("Rename the tag \u{201C}{tag}\u{201D}")
}

fn effect(rename: &Rename, tags: &[TagCount]) -> String {
    let Some(new) = rename.new_tag() else {
        return "Type a new name. A tag is stored in lower case with dashes.".to_string();
    };
    let count = |tag: &str| tags.iter().find(|t| t.tag == tag).map_or(0, |t| t.count);
    let books = match count(&rename.tag) {
        1 => "1 book gets".to_string(),
        n => format!("{n} books get"),
    };
    let joins = if count(&new) > 0 {
        " That tag is in use, so the two become one tag."
    } else {
        ""
    };
    format!(
        "{books} the tag \u{201C}{new}\u{201D}.{joins} Each book file is written again, and \
         the next sync sends it to the Kobo."
    )
}

pub fn over<'a>(
    window: Element<'a, Message>,
    rename: &'a Rename,
    tags: &'a [TagCount],
    has_library: bool,
) -> Element<'a, Message> {
    let confirm = (has_library && rename.new_tag().is_some()).then_some(Message::ConfirmRename);
    let input = text_input("New name", &rename.input)
        .id(input_id())
        .on_input(Message::RenameInput)
        .on_submit_maybe(confirm.clone())
        .size(13)
        .padding([5, 10])
        .style(theme::filter);
    let cancel = button(text("Cancel").size(13))
        .on_press(Message::CancelRename)
        .padding([6, 14])
        .style(theme::action);
    let apply = button(text("Rename").size(13).font(SANS_MEDIUM))
        .on_press_maybe(confirm)
        .padding([6, 14])
        .style(theme::primary);
    let error = rename
        .error
        .as_deref()
        .map(|why| Element::from(text(why).size(12.5).style(theme::text_color(|c| c.danger))));
    let dialog = container(
        column![
            text(title(&rename.tag))
                .size(17)
                .font(SANS_SEMIBOLD)
                .line_height(1.3),
            input,
            text(effect(rename, tags))
                .size(BODY)
                .line_height(1.45)
                .style(theme::text_color(|c| c.ink_2)),
        ]
        .extend(error)
        .push(row![space().width(Fill), cancel, apply].spacing(10))
        .spacing(14)
        .padding(22),
    )
    .width(DIALOG_WIDTH)
    .style(theme::dialog);
    let layer =
        mouse_area(center(opaque(dialog)).style(theme::scrim)).on_press(Message::CancelRename);
    stack([window, opaque(layer)]).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn counts() -> Vec<TagCount> {
        [("humor", 2), ("satire", 1)]
            .into_iter()
            .map(|(tag, count)| TagCount {
                tag: tag.to_string(),
                count,
            })
            .collect()
    }

    fn typed(tag: &str, input: &str) -> Rename {
        Rename {
            input: input.to_string(),
            ..Rename::new(tag.to_string())
        }
    }

    #[test]
    fn the_new_tag_is_the_input_in_lower_case_with_dashes() {
        assert_eq!(Rename::new("satire".to_string()).new_tag(), None);
        assert_eq!(typed("satire", "  ").new_tag(), None);
        assert_eq!(typed("satire", "SATIRE").new_tag(), None);
        assert_eq!(
            typed("satire", "Dark Comedy").new_tag().as_deref(),
            Some("dark-comedy")
        );
    }

    #[test]
    fn the_effect_counts_the_books_and_says_when_two_tags_become_one() {
        let tags = counts();
        assert_eq!(
            effect(&typed("satire", "Dark Comedy"), &tags),
            "1 book gets the tag “dark-comedy”. Each book file is written again, and the next \
             sync sends it to the Kobo."
        );
        assert_eq!(
            effect(&typed("humor", "satire"), &tags),
            "2 books get the tag “satire”. That tag is in use, so the two become one tag. Each \
             book file is written again, and the next sync sends it to the Kobo."
        );
        assert_eq!(
            effect(&typed("humor", ""), &tags),
            "Type a new name. A tag is stored in lower case with dashes."
        );
    }
}
