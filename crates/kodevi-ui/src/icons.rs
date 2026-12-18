//! Lucide icons (ISC license), drawn from SVG and tinted with theme colors.

use iced::widget::{Svg, svg};
use iced::{Color, Theme};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Files,
    Search,
    Workflow,
    CircleAlert,
    CircleCheck,
    Settings,
    FilePlus,
    FolderOpen,
    FileCode,
    ChevronDown,
    ChevronRight,
    Terminal,
    Lightbulb,
    Close,
    House,
    Variable,
    Braces,
    Download,
    Refresh,
    ArrowUp,
    ArrowDown,
    Folder,
    File,
    Play,
    Save,
    Square,
    Plus,
    Minus,
    Undo,
    Redo,
    Trash,
    Maximize,
    Code,
    StepForward,
    FastForward,
    BookOpen,
    ChevronLeft,
    GraduationCap,
    /// ☰: the menu.
    Menu,
    Pencil,
    Send,
    /// "i" in a circle: Kodevi hakkında.
    Info,
}

impl Icon {
    fn bytes(self) -> &'static [u8] {
        match self {
            Icon::Files => include_bytes!("../../../assets/icons/files.svg"),
            Icon::Search => include_bytes!("../../../assets/icons/search.svg"),
            Icon::Workflow => include_bytes!("../../../assets/icons/workflow.svg"),
            Icon::CircleAlert => include_bytes!("../../../assets/icons/circle-alert.svg"),
            Icon::Info => include_bytes!("../../../assets/icons/info.svg"),
            Icon::CircleCheck => include_bytes!("../../../assets/icons/circle-check.svg"),
            Icon::Settings => include_bytes!("../../../assets/icons/settings.svg"),
            Icon::FilePlus => include_bytes!("../../../assets/icons/file-plus.svg"),
            Icon::FolderOpen => include_bytes!("../../../assets/icons/folder-open.svg"),
            Icon::FileCode => include_bytes!("../../../assets/icons/file-code.svg"),
            Icon::ChevronDown => include_bytes!("../../../assets/icons/chevron-down.svg"),
            Icon::ChevronRight => include_bytes!("../../../assets/icons/chevron-right.svg"),
            Icon::Terminal => include_bytes!("../../../assets/icons/terminal.svg"),
            Icon::Lightbulb => include_bytes!("../../../assets/icons/lightbulb.svg"),
            Icon::Close => include_bytes!("../../../assets/icons/x.svg"),
            Icon::Menu => include_bytes!("../../../assets/icons/menu.svg"),
            Icon::Pencil => include_bytes!("../../../assets/icons/pencil.svg"),
            Icon::Send => include_bytes!("../../../assets/icons/corner-down-left.svg"),
            Icon::House => include_bytes!("../../../assets/icons/house.svg"),
            Icon::Variable => include_bytes!("../../../assets/icons/variable.svg"),
            Icon::Braces => include_bytes!("../../../assets/icons/braces.svg"),
            Icon::Download => include_bytes!("../../../assets/icons/download.svg"),
            Icon::Refresh => include_bytes!("../../../assets/icons/refresh-cw.svg"),
            Icon::ArrowUp => include_bytes!("../../../assets/icons/arrow-up.svg"),
            Icon::ArrowDown => include_bytes!("../../../assets/icons/arrow-down.svg"),
            Icon::Folder => include_bytes!("../../../assets/icons/folder.svg"),
            Icon::File => include_bytes!("../../../assets/icons/file.svg"),
            Icon::Play => include_bytes!("../../../assets/icons/play.svg"),
            Icon::Save => include_bytes!("../../../assets/icons/save.svg"),
            Icon::Square => include_bytes!("../../../assets/icons/square.svg"),
            Icon::Plus => include_bytes!("../../../assets/icons/plus.svg"),
            Icon::Minus => include_bytes!("../../../assets/icons/minus.svg"),
            Icon::Undo => include_bytes!("../../../assets/icons/undo-2.svg"),
            Icon::Redo => include_bytes!("../../../assets/icons/redo-2.svg"),
            Icon::Trash => include_bytes!("../../../assets/icons/trash-2.svg"),
            Icon::Maximize => include_bytes!("../../../assets/icons/maximize.svg"),
            Icon::Code => include_bytes!("../../../assets/icons/code.svg"),
            Icon::StepForward => include_bytes!("../../../assets/icons/step-forward.svg"),
            Icon::FastForward => include_bytes!("../../../assets/icons/fast-forward.svg"),
            Icon::BookOpen => include_bytes!("../../../assets/icons/book-open.svg"),
            Icon::ChevronLeft => include_bytes!("../../../assets/icons/chevron-left.svg"),
            Icon::GraduationCap => include_bytes!("../../../assets/icons/graduation-cap.svg"),
        }
    }
}

/// An icon of the given size, tinted with one color.
pub fn icon(which: Icon, size: f32, color: Color) -> Svg<'static, Theme> {
    svg(svg::Handle::from_memory(which.bytes()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
}
