// Generated from the pinned main-window edit context menu.
use ported_runtime::desktop_locale::DesktopMessages;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuRole {
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
}

impl MenuRole {
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Self::Undo => "undo",
            Self::Redo => "redo",
            Self::Cut => "cut",
            Self::Copy => "copy",
            Self::Paste => "paste",
            Self::SelectAll => "selectAll",
        }
    }

    pub(crate) fn caption(self, messages: &DesktopMessages) -> &'static str {
        match self {
            Self::Undo => messages.undo,
            Self::Redo => messages.redo,
            Self::Cut => messages.cut,
            Self::Copy => messages.copy,
            Self::Paste => messages.paste,
            Self::SelectAll => messages.selectAll,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuEntry {
    Command(MenuRole),
    Separator,
}

const EDITABLE: &[MenuEntry] = &[
    MenuEntry::Command(MenuRole::Undo),
    MenuEntry::Command(MenuRole::Redo),
    MenuEntry::Separator,
    MenuEntry::Command(MenuRole::Cut),
    MenuEntry::Command(MenuRole::Copy),
    MenuEntry::Command(MenuRole::Paste),
    MenuEntry::Separator,
    MenuEntry::Command(MenuRole::SelectAll),
];
const SELECTED: &[MenuEntry] = &[
    MenuEntry::Command(MenuRole::Copy),
];

pub(crate) fn entries(editable: bool, has_selection: bool) -> &'static [MenuEntry] {
    if editable {
        EDITABLE
    } else if has_selection {
        SELECTED
    } else {
        &[]
    }
}
