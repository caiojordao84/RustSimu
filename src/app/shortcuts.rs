//! Atalhos de teclado.
//!
//! Regra: uma letra sozinha escolhe uma ferramenta ou age sobre a seleção;
//! `Ctrl` é para ficheiro e área de transferência; `F5`–`F7` são da simulação.
//! O que se usa pouco fica só no menu.

use super::*;

pub(super) fn map_keyboard_shortcut(
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Message> {
    use iced::keyboard::key::Named;
    use iced::keyboard::Key;

    let ctrl = modifiers.command() || modifiers.control();
    let shift = modifiers.shift();
    let alt = modifiers.alt();
    let plain = !ctrl && !alt;
    let step = if shift { 5 } else { 1 };

    match key {
        Key::Named(Named::Escape) => Some(Message::CancelAction),
        Key::Named(Named::F1) => Some(Message::OpenShortcutsModal),
        Key::Named(Named::F5) => Some(Message::SimStartStop),
        Key::Named(Named::F6) => Some(Message::PauseSimulation),
        Key::Named(Named::F7) => Some(Message::StepSimulation),
        Key::Named(Named::Delete) if plain => Some(Message::DeleteSelected),
        Key::Named(Named::Backspace) if plain => Some(Message::BackspacePressed),
        Key::Named(Named::Enter) if plain => Some(Message::InsertLastElement),
        Key::Named(Named::PageDown) if ctrl => Some(Message::NextFolio),
        Key::Named(Named::PageUp) if ctrl => Some(Message::PrevFolio),
        Key::Named(Named::ArrowLeft) if plain => Some(Message::NudgeSelection(-step, 0)),
        Key::Named(Named::ArrowRight) if plain => Some(Message::NudgeSelection(step, 0)),
        Key::Named(Named::ArrowUp) if plain => Some(Message::NudgeSelection(0, -step)),
        Key::Named(Named::ArrowDown) if plain => Some(Message::NudgeSelection(0, step)),
        Key::Character(ref s) => {
            let lower = s.to_ascii_lowercase();
            if ctrl {
                return match lower.as_str() {
                    "n" => Some(Message::NewDocument),
                    "o" => Some(Message::OpenFileDialog),
                    "s" if shift => Some(Message::SaveFileDialog),
                    "s" if alt => Some(Message::SaveCopyDialog),
                    "s" => Some(Message::SaveDocument),
                    "w" => Some(Message::CloseDocument),
                    "p" => Some(Message::OpenPrintModal),
                    "e" => Some(Message::OpenExportModal),
                    "z" if shift => Some(Message::Redo),
                    "y" => Some(Message::Redo),
                    "z" => Some(Message::Undo),
                    "x" => Some(Message::Cut),
                    "c" if alt => Some(Message::CopyElementInfo),
                    "c" => Some(Message::Copy),
                    "v" if shift => Some(Message::PasteAtOriginalPos),
                    "v" if alt => Some(Message::PasteElementInfo),
                    "v" => Some(Message::Paste),
                    "d" => Some(Message::Duplicate),
                    "a" if shift => Some(Message::DeselectAll),
                    "a" => Some(Message::SelectAll),
                    "g" if shift => Some(Message::UngroupSelected),
                    "g" => Some(Message::GroupSelected),
                    "t" if !shift => Some(Message::AddPageAfter(usize::MAX)),
                    "8" => Some(Message::ZoomContent),
                    "9" => Some(Message::FitToPage),
                    "0" => Some(Message::ZoomReset),
                    "+" | "=" => Some(Message::ZoomIn),
                    "-" => Some(Message::ZoomOut),
                    _ => None,
                };
            }
            if alt {
                return None;
            }
            match lower.as_str() {
                "w" => Some(Message::SelectTool(EditorTool::DrawWire(4000))),
                "p" => Some(Message::SelectTool(EditorTool::DrawWire(
                    crate::model::TUBO,
                ))),
                "t" => Some(Message::SelectTool(EditorTool::PlaceText)),
                "/" => Some(Message::FocusPartSearch),
                "r" if shift => Some(Message::RotateCounterClockwise),
                "r" => Some(Message::RotateClockwise),
                "h" => Some(Message::MirrorHorizontal),
                "v" => Some(Message::MirrorVertical),
                "f" => Some(Message::FitToPage),
                _ => None,
            }
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};

    fn ch(c: &str, m: Modifiers) -> Option<Message> {
        map_keyboard_shortcut(Key::Character(c.into()), m)
    }

    #[test]
    fn letras_sozinhas_e_teclas_de_funcao() {
        let none = Modifiers::empty();
        assert!(matches!(
            ch("w", none),
            Some(Message::SelectTool(EditorTool::DrawWire(4000)))
        ));
        assert!(matches!(ch("/", none), Some(Message::FocusPartSearch)));
        assert!(matches!(ch("h", none), Some(Message::MirrorHorizontal)));
        assert!(matches!(ch("v", none), Some(Message::MirrorVertical)));
        assert!(matches!(ch("f", none), Some(Message::FitToPage)));
        assert!(matches!(
            ch("R", Modifiers::SHIFT),
            Some(Message::RotateCounterClockwise)
        ));
        assert!(matches!(
            map_keyboard_shortcut(Key::Named(Named::F5), none),
            Some(Message::SimStartStop)
        ));
        assert!(matches!(
            map_keyboard_shortcut(Key::Named(Named::Enter), none),
            Some(Message::InsertLastElement)
        ));
        assert!(matches!(
            map_keyboard_shortcut(Key::Named(Named::ArrowLeft), Modifiers::SHIFT),
            Some(Message::NudgeSelection(-5, 0))
        ));
    }

    #[test]
    fn ctrl_nao_se_confunde_com_letras_sozinhas() {
        assert!(matches!(ch("v", Modifiers::CTRL), Some(Message::Paste)));
        assert!(matches!(
            ch("w", Modifiers::CTRL),
            Some(Message::CloseDocument)
        ));
        assert!(matches!(
            ch("g", Modifiers::CTRL | Modifiers::SHIFT),
            Some(Message::UngroupSelected)
        ));
        // Retirados: ficam só no menu.
        assert!(ch("i", Modifiers::CTRL).is_none());
        assert!(ch("t", Modifiers::CTRL | Modifiers::SHIFT).is_none());
        assert!(map_keyboard_shortcut(
            Key::Named(Named::Backspace),
            Modifiers::CTRL | Modifiers::SHIFT
        )
        .is_none());
    }
}
