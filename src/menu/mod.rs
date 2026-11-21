//! The `vmanager pin` menu as a pure state machine; terminal I/O lives in `commands::pin`.

mod press;
mod render;

#[cfg(test)]
mod tests;

pub use press::press;
pub use render::render;

/// One version a tool can be pinned to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VersionChoice {
    pub name: String,
    /// Only a `.vmversion` on disk; picking it unpacks it when the pins are saved.
    pub archived: bool,
}

/// One registered tool and the version it is pinned to, if any.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolChoice {
    /// The registered folder's name, the key in `.vmanagerversions`.
    pub name: String,
    /// Oldest first, the same order `vmanager list` uses.
    pub versions: Vec<VersionChoice>,
    pub pinned: Option<String>,
}

/// Which screen is showing, and where its cursor is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    /// The tool list; the row after the last tool is "save and exit".
    Tools { cursor: usize },
    /// One tool's versions; the row after the last version is "not pinned".
    Versions { tool: usize, cursor: usize },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Menu {
    pub tools: Vec<ToolChoice>,
    pub screen: Screen,
}

/// The keys the menu understands; the terminal driver maps real keys onto these.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Enter,
    Back,
    Save,
    Quit,
}

/// What a key press leads to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Keep the menu open in this state.
    Open(Menu),
    /// Write these choices to the pin file.
    Save(Vec<ToolChoice>),
    /// Leave without writing anything.
    Quit,
}

/// One line of the drawn menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    /// Under the cursor; drawn highlighted.
    pub selected: bool,
    /// Secondary text (archived versions, key hints); drawn dimmed.
    pub dimmed: bool,
}

/// A menu opened on the tool list.
pub fn open(tools: Vec<ToolChoice>) -> Menu {
    Menu {
        tools,
        screen: Screen::Tools { cursor: 0 },
    }
}
