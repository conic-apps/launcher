use super::*;

/// The window's key shortcuts, which `app.slint`'s `FocusScope` binds.
///
/// Slint's `Control` is the command key on macOS and the control key everywhere
/// else, which is what iced's [`Modifiers::command`](iced::keyboard::Modifiers::command)
/// is too. `⌘Q` is bound here as well as on the platform's terminate hook: an
/// unpackaged run has no application menu, so AppKit never sees the key.
pub(super) fn on_key(
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Message> {
    use iced::keyboard::Key;
    use iced::keyboard::key::Named;

    if modifiers.command() {
        match key.as_ref() {
            Key::Character("/") => {
                return Some(Message::TitleBar(title_bar::Message::OpenSearch));
            }
            Key::Character("w" | "W" | "q" | "Q") => return Some(Message::QuitRequested),
            _ => {}
        }
    }

    match key.as_ref() {
        Key::Named(Named::Escape) => Some(Message::Escape),
        Key::Named(Named::Enter) => Some(Message::DialogConfirm),
        Key::Character(c) if !modifiers.command() && !modifiers.control() && !modifiers.alt() => {
            let mut chars = c.chars();
            match (chars.next(), chars.next()) {
                (Some(digit @ '1'..='9'), None) => {
                    Some(Message::DialogShortcut((digit as u8 - b'0') as usize))
                }
                _ => None,
            }
        }
        Key::Named(Named::ArrowUp) => Some(Message::MoveSelection(-1)),
        Key::Named(Named::ArrowDown) => Some(Message::MoveSelection(1)),
        _ => None,
    }
}

/// The pointer, for the background's parallax: its position while it is inside the
/// window, and `None` once it leaves — leaving is a target of zero, not a position,
/// so the picture eases back rather than snapping.
pub(super) fn on_pointer(
    event: iced::Event,
    _status: iced::event::Status,
    _window: iced::window::Id,
) -> Option<Message> {
    use crate::services::background::Message as Background;

    match event {
        iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => Some(
            Message::Background(Background::Pointer(Some((position.x, position.y)))),
        ),
        iced::Event::Mouse(iced::mouse::Event::CursorLeft) => {
            Some(Message::Background(Background::Pointer(None)))
        }
        _ => None,
    }
}
