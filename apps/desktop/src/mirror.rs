//! The interface's state as this window holds it: the daemon's, followed by
//! a watch, and the facts this window said at the rate it draws, shown at once
//! until the daemon's state has taken them (`NOCTUA.md §12.1`).
//!
//! **The daemon's state is the authority, and this is a copy of it.** Each
//! watch answers the whole state at a revision (`nc_ipc::client::Changed`) —
//! the `shell` of the one object a daemon answers a watch with, beside the
//! graphical environment a connection announced, what came of the
//! daemon's asking for the Leader and how many times a shortcut setting wrote
//! the keybinding configuration ([`watched_shell`], [`watched_keys`]) — and
//! [`Mirror::watched`] reads it strictly — every field the kernel writes
//! taken, of the type it writes it in, every word one of the closed set the
//! kernel writes, and any other field refused — so a state of another shape is
//! never drawn as one it is not: the copy held before stays, and the refusal
//! says what was not read. The rules the kernel holds a state to — a bound, a
//! page every window names — are the kernel's, held where it writes the state;
//! a part one part names and the state does not hold is looked up here as
//! none, never invented.
//!
//! **What moves at the rate a window draws is said, not asked** (`§12.1`):
//! the prompt's draft, where a seat's keyboard is, what its pointer hovers or
//! its keyboard selects, how far a page is scrolled, and the size and the
//! place the system's own gesture gave a window reach the daemon as a note,
//! each fact the arguments of the command that makes the same change —
//! `prompt.set`, `shell.focus`, `shell.hover`, `page.scroll`, `window.resize`
//! and `window.move`. A fact this window said is shown at once
//! ([`Mirror::said`]), over the daemon's state, until the daemon has taken the
//! note that told it ([`Mirror::told`]) and answered a watch past the revision
//! it held then: the state from then on holds the fact, or a later change of
//! someone else's, which is shown instead. A note the daemon refused takes
//! every fact it told back. **One note is in flight at a time, and a fact
//! replaces any said before about the same**, so a drag of the system's,
//! which moves a window's size and place at the rate it draws, tells the
//! daemon the last of them whatever the number of steps between two answers.
//!
//! **A revision is one daemon's** (`nc_ipc::client`): a new connection begins
//! having seen nothing, and [`Mirror::reconnected`] forgets the revision held
//! and every fact said, which the new daemon never heard.
//!
//! # What this answers (`NOCTUA.md §2.4`)
//!
//! A state the daemon sent in a shape this build does not read, drawn as
//! another — refused whole, and the copy before it kept; and a fact said over
//! a state that has moved past it, shown in place of a change someone else
//! made — retired at the first revision past the one held when the daemon took
//! it. **What it does not answer:** a daemon that sends a state it did not
//! hold, which the handshake proved to be the channel's own (`§11.1`).

use std::collections::BTreeMap;

use nc_canon::Value;
use nc_ipc::client::Changed;

/// Why a state the daemon sent was not read: what in it is not what the
/// kernel writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread(String);

impl core::fmt::Display for Unread {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            formatter,
            "the interface's state the daemon sent was not read, so the state held before \
             it is kept: {}",
            self.0
        )
    }
}

impl core::error::Error for Unread {}

/// What a page is: the closed set the kernel writes (`NOCTUA.md §12.9`, §12.12).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// The home page.
    Home,
    /// Settings: the list, or one setting's page.
    Settings,
    /// Help: the list, or one topic.
    Help,
    /// Dev: the list, or one page.
    Dev,
    /// A surface a plugin shows.
    Surface,
    /// The leader menu.
    Leader,
    /// The command list.
    Commands,
    /// The focused page's own shortcuts, the `/` list.
    Shortcuts,
    /// The container actions, the `w` list.
    Actions,
}

impl Kind {
    /// Every one, with the word the kernel writes it as.
    const WORDS: [(Self, &'static str); 9] = [
        (Self::Home, "home"),
        (Self::Settings, "settings"),
        (Self::Help, "help"),
        (Self::Dev, "dev"),
        (Self::Surface, "surface"),
        (Self::Leader, "leader"),
        (Self::Commands, "commands"),
        (Self::Shortcuts, "shortcuts"),
        (Self::Actions, "actions"),
    ];
}

/// The two places a page is shown in: a window's workspace area, or the drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// The workspace area.
    Workspace,
    /// The drawer.
    Drawer,
}

impl Place {
    /// Every one, with the word the kernel writes it as.
    const WORDS: [(Self, &'static str); 2] =
        [(Self::Workspace, "workspace"), (Self::Drawer, "drawer")];
}

/// The part of a window a seat's keyboard is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    /// The workspace area.
    Workspace,
    /// The drawer.
    Drawer,
    /// The prompt line.
    Prompt,
    /// The sidebar.
    Sidebar,
    /// The info line.
    Info,
    /// The modeline.
    Modeline,
}

impl Region {
    /// Every one, with the word the kernel and `shell.focus` write it as.
    const WORDS: [(Self, &'static str); 6] = [
        (Self::Workspace, "workspace"),
        (Self::Drawer, "drawer"),
        (Self::Prompt, "prompt"),
        (Self::Sidebar, "sidebar"),
        (Self::Info, "info"),
        (Self::Modeline, "modeline"),
    ];

    /// The word a fact writes it as: its row of `Region::WORDS`, which is
    /// also the word the page says the keyboard going to it with, and the one
    /// `window.noctua.focus` puts the keyboard there by (`crate::page`).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Workspace => "workspace",
            Self::Drawer => "drawer",
            Self::Prompt => "prompt",
            Self::Sidebar => "sidebar",
            Self::Info => "info",
            Self::Modeline => "modeline",
        }
    }
}

/// What a seat moved last: its pointer, or its keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum By {
    /// The pointer: what it hovers.
    Pointer,
    /// The keyboard: what its selection is on.
    Keyboard,
}

impl By {
    /// Every one, with the word the kernel and `shell.hover` write it as.
    const WORDS: [(Self, &'static str); 2] =
        [(Self::Pointer, "pointer"), (Self::Keyboard, "keyboard")];

    /// The word a fact writes it as: its row of [`By::WORDS`].
    const fn word(self) -> &'static str {
        match self {
            Self::Pointer => "pointer",
            Self::Keyboard => "keyboard",
        }
    }
}

/// The word `value` is, of `words`.
fn word_of<T: Copy>(words: &[(T, &'static str)], value: &str) -> Option<T> {
    words
        .iter()
        .find(|(_, word)| *word == value)
        .map(|(item, _)| *item)
}

/// A window, as the daemon holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Window {
    /// Its identifier.
    pub id: u64,
    /// Whether it is shown.
    pub shown: bool,
    /// Its stack of pages, the workspace area's, by identifier.
    pub pages: Vec<u64>,
    /// The page in front of its stack, when it holds one.
    pub focused: Option<u64>,
    /// Its width and height, once set.
    pub size: Option<(i64, i64)>,
    /// Where its corner is, once placed.
    pub place: Option<(i64, i64)>,
    /// How many Leader taps raised it, none before one did: another count
    /// than the one last read is a tap the window takes the system's focus
    /// at, shown already or not (`NOCTUA.md §12.8`).
    pub raised: u64,
    /// The token of a compositor's activation the last tap that raised it
    /// came with, which the window hands the system as it takes the focus
    /// that raise owes it (`nc_platform::webview::activated`): none where
    /// that tap came with none.
    pub activation: Option<String>,
}

/// A page, as the daemon holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Its identifier.
    pub id: u64,
    /// What it is.
    pub kind: Kind,
    /// Its topic, for a kind that takes one.
    pub topic: Option<String>,
    /// The sub-pages it went into, outermost first.
    pub trail: Vec<String>,
    /// How far it is scrolled.
    pub scroll: u32,
    /// Where a flow of small tasks it holds a person in stands, once one
    /// began on the sub-page it is on (`page.flow`).
    pub flow: Option<Flow>,
}

/// A flow of small tasks a page holds a person in, as the daemon holds it
/// (`NOCTUA.md §10.10`): what brings it back where it was after a reload or a
/// restart.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Flow {
    /// The task it is on, counted from 1.
    pub task: u32,
    /// The tasks done, by their numbers.
    pub done: Vec<u32>,
    /// What each of its controls holds, by the control's name.
    pub draft: Vec<(String, String)>,
}

impl Flow {
    /// What the control `name` holds; nothing where the draft holds none.
    #[must_use]
    pub fn holds(&self, name: &str) -> Option<&str> {
        self.draft
            .iter()
            .find(|(named, _)| named == name)
            .map(|(_, text)| text.as_str())
    }

    /// The flow `value` writes.
    fn written(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("a page's flow", value)?;
        let task = fields.count("task")?;
        let done = fields
            .list("done")?
            .iter()
            .map(|one| match one {
                Value::Integer(one) => u32::try_from(*one).map_err(|_| {
                    Unread("a page's flow's `done` holds what is no task's number".to_owned())
                }),
                _ => Err(Unread(
                    "a page's flow's `done` holds what is no task's number".to_owned(),
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let draft = fields
            .list("draft")?
            .iter()
            .map(|one| {
                let control = || {
                    let mut control = Fields::of("a control of a page's flow", one)?;
                    let name = control.text("name")?;
                    let text = control.text("text")?;
                    control.done()?;
                    Ok::<_, Unread>((name, text))
                };
                control().map_err(|Unread(why)| {
                    Unread(format!(
                        "a page's flow's `draft` holds a control not read: {why}"
                    ))
                })
            })
            .collect::<Result<Vec<_>, Unread>>()?;
        fields.done()?;
        Ok(Self { task, done, draft })
    }
}

/// The drawer, as the daemon holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawer {
    /// The pages open in it, by identifier.
    pub pages: Vec<u64>,
    /// The page in focus in it, when it holds one.
    pub focused: Option<u64>,
    /// Whether it is collapsed.
    pub collapsed: bool,
    /// Where a page opened from the leader menu goes.
    pub toward: Place,
    /// Whether the next page opened goes to the other place, once.
    pub flipped: bool,
    /// Its share of the height it shares with the workspace area, in percent.
    pub share: u32,
}

/// What the prompt asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Asking {
    /// The command list.
    Commands,
    /// A command's parameters.
    Parameters {
        /// The command.
        command: String,
        /// The parameter it asks for, when it asks for one.
        parameter: Option<String>,
    },
}

/// Where a seat's keyboard is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Focus {
    /// The window.
    pub window: u64,
    /// The part of it.
    pub region: Region,
}

/// A seat — one pointer and one keyboard (`NOCTUA.md §12.18`) — as the daemon
/// holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    /// What it moved last.
    pub latest: By,
    /// Where its keyboard is.
    pub focus: Option<Focus>,
    /// What its pointer hovers.
    pub hover: Option<String>,
    /// What its keyboard selection is on.
    pub selection: Option<String>,
    /// What it drags.
    pub drag: Option<String>,
}

/// The language the interface speaks, as its setting says (`NOCTUA.md
/// §10.9`, `§12.15`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    /// The system's: the environment's language where the catalog ships it,
    /// and English otherwise.
    #[default]
    System,
    /// English.
    English,
    /// Brazilian Portuguese.
    Portuguese,
}

impl Language {
    /// Every one, with the word the kernel writes it as: `system`, or a
    /// locale's tag.
    const WORDS: [(Self, &'static str); 3] = [
        (Self::System, "system"),
        (Self::English, nc_catalog::Locale::En.tag()),
        (Self::Portuguese, nc_catalog::Locale::PtBR.tag()),
    ];

    /// The locale a person chose, and none where the system's is followed.
    #[must_use]
    pub const fn chosen(self) -> Option<nc_catalog::Locale> {
        match self {
            Self::System => None,
            Self::English => Some(nc_catalog::Locale::En),
            Self::Portuguese => Some(nc_catalog::Locale::PtBR),
        }
    }
}

/// Whether the footer is always shown, as its setting says (`NOCTUA.md
/// §12.3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Visibility {
    /// Always shown.
    #[default]
    Always,
    /// Hidden until the Leader or the pointer asks for it.
    Hidden,
}

impl Visibility {
    /// Every one, with the word the kernel writes it as.
    const WORDS: [(Self, &'static str); 2] = [(Self::Always, "always"), (Self::Hidden, "hidden")];
}

/// The mode the interface is drawn in, as its setting says (`NOCTUA.md
/// §9.6`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Appearance {
    /// The system's.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl Appearance {
    /// Every one, with the word the kernel writes it as.
    const WORDS: [(Self, &'static str); 3] = [
        (Self::System, "system"),
        (Self::Light, "light"),
        (Self::Dark, "dark"),
    ];
}

/// The three settings of how the interface is shown, which the state holds
/// (`NOCTUA.md §12.15`): each its default until a person chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Settings {
    /// The language the interface speaks.
    pub language: Language,
    /// Whether the footer is always shown.
    pub footer: Visibility,
    /// The mode it is drawn in.
    pub appearance: Appearance,
}

impl Settings {
    /// The settings `value` writes, each a word of its own list.
    fn read(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("the settings", value)?;
        let settings = Self {
            language: fields.word("language", &Language::WORDS)?,
            footer: fields.word("visibility", &Visibility::WORDS)?,
            appearance: fields.word("mode", &Appearance::WORDS)?,
        };
        fields.done()?;
        Ok(settings)
    }
}

/// The interface's state, as the daemon sent it (`NOCTUA.md §12.1`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shell {
    /// Every window, in the order the daemon holds them.
    pub windows: Vec<Window>,
    /// Every page open anywhere, by identifier.
    pub pages: BTreeMap<u64, Page>,
    /// The drawer.
    pub drawer: Drawer,
    /// Whether the sidebar is shown.
    pub sidebar: bool,
    /// Whether the footer is shown now.
    pub footer: bool,
    /// Whether the info line is expanded.
    pub expanded: bool,
    /// What the info line says, when it says something.
    pub message: Option<String>,
    /// What the prompt holds.
    pub draft: String,
    /// What the prompt asks for, when it asks for something.
    pub asking: Option<Asking>,
    /// Every seat, by number.
    pub seats: BTreeMap<u64, Seat>,
    /// The three settings of how the interface is shown.
    pub settings: Settings,
    /// The identifier the next window or page is given.
    pub next: u64,
}

/// The fields of one object, each taken once, the rest refused.
struct Fields<'a> {
    /// What the object is, for a refusal.
    what: &'static str,
    /// The fields not taken yet.
    left: BTreeMap<&'a str, &'a Value>,
}

impl<'a> Fields<'a> {
    /// The fields of `value`, which is one object.
    fn of(what: &'static str, value: &'a Value) -> Result<Self, Unread> {
        let Value::Object(fields) = value else {
            return Err(Unread(format!("{what} is not one object")));
        };
        Ok(Self {
            what,
            left: fields
                .iter()
                .map(|(key, value)| (key.as_str(), value))
                .collect(),
        })
    }

    /// The field `key`, or nothing where the object does not hold it.
    fn optional(&mut self, key: &str) -> Option<&'a Value> {
        self.left.remove(key)
    }

    /// The field `key`, which the object holds.
    fn take(&mut self, key: &str) -> Result<&'a Value, Unread> {
        self.optional(key)
            .ok_or_else(|| Unread(format!("{} holds no `{key}`", self.what)))
    }

    /// The field `key`, a whole number.
    fn integer(&mut self, key: &str) -> Result<i64, Unread> {
        match self.take(key)? {
            Value::Integer(number) => Ok(*number),
            _ => Err(Unread(format!(
                "{}'s `{key}` is not a whole number",
                self.what
            ))),
        }
    }

    /// The field `key`, an identifier: a whole number, one at least.
    fn id(&mut self, key: &str) -> Result<u64, Unread> {
        let number = self.integer(key)?;
        u64::try_from(number)
            .ok()
            .filter(|id| *id >= 1)
            .ok_or_else(|| {
                Unread(format!(
                    "{}'s `{key}` is {number}, not an identifier",
                    self.what
                ))
            })
    }

    /// The field `key`, an identifier, or nothing where the object does not
    /// hold it.
    fn optional_id(&mut self, key: &str) -> Result<Option<u64>, Unread> {
        if self.left.contains_key(key) {
            self.id(key).map(Some)
        } else {
            Ok(None)
        }
    }

    /// The field `key`, a whole number that fits 32 bits.
    fn count(&mut self, key: &str) -> Result<u32, Unread> {
        let number = self.integer(key)?;
        u32::try_from(number).map_err(|_| {
            Unread(format!(
                "{}'s `{key}` is {number}, out of its range",
                self.what
            ))
        })
    }

    /// The field `key`, true or false.
    fn boolean(&mut self, key: &str) -> Result<bool, Unread> {
        match self.take(key)? {
            Value::Bool(value) => Ok(*value),
            _ => Err(Unread(format!(
                "{}'s `{key}` is not true or false",
                self.what
            ))),
        }
    }

    /// The field `key`, a text.
    fn text(&mut self, key: &str) -> Result<String, Unread> {
        match self.take(key)? {
            Value::Text(text) => Ok(text.clone()),
            _ => Err(Unread(format!("{}'s `{key}` is not a text", self.what))),
        }
    }

    /// The field `key`, a text, or nothing where the object does not hold it.
    fn optional_text(&mut self, key: &str) -> Result<Option<String>, Unread> {
        if self.left.contains_key(key) {
            self.text(key).map(Some)
        } else {
            Ok(None)
        }
    }

    /// The field `key`, one of `words`.
    fn word<T: Copy>(&mut self, key: &str, words: &[(T, &'static str)]) -> Result<T, Unread> {
        let text = self.text(key)?;
        word_of(words, &text).ok_or_else(|| {
            Unread(format!(
                "{}'s `{key}` is `{}`, which is none of the words it is written as",
                self.what,
                text.escape_debug()
            ))
        })
    }

    /// The field `key`, a list of identifiers.
    fn ids(&mut self, key: &str) -> Result<Vec<u64>, Unread> {
        let Value::Array(items) = self.take(key)? else {
            return Err(Unread(format!("{}'s `{key}` is not a list", self.what)));
        };
        items
            .iter()
            .map(|item| match item {
                Value::Integer(number) => u64::try_from(*number).ok().filter(|id| *id >= 1),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| {
                Unread(format!(
                    "{}'s `{key}` holds what is not an identifier",
                    self.what
                ))
            })
    }

    /// The field `key`, a list of objects.
    fn list(&mut self, key: &str) -> Result<&'a [Value], Unread> {
        match self.take(key)? {
            Value::Array(items) => Ok(items),
            _ => Err(Unread(format!("{}'s `{key}` is not a list", self.what))),
        }
    }

    /// The two fields `first` and `second`, both whole numbers, or neither.
    fn pair(&mut self, first: &str, second: &str) -> Result<Option<(i64, i64)>, Unread> {
        match (
            self.left.contains_key(first),
            self.left.contains_key(second),
        ) {
            (false, false) => Ok(None),
            (true, true) => Ok(Some((self.integer(first)?, self.integer(second)?))),
            _ => Err(Unread(format!(
                "{} holds one of `{first}` and `{second}` without the other",
                self.what
            ))),
        }
    }

    /// Nothing is left that was not taken.
    fn done(self) -> Result<(), Unread> {
        match self.left.keys().next() {
            None => Ok(()),
            Some(key) => Err(Unread(format!(
                "{} holds `{}`, which this build does not read",
                self.what,
                key.escape_debug()
            ))),
        }
    }
}

impl Window {
    /// The window `value` writes.
    fn read(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("a window", value)?;
        let window = Self {
            id: fields.id("id")?,
            shown: fields.boolean("shown")?,
            pages: fields.ids("pages")?,
            focused: fields.optional_id("focused")?,
            size: fields.pair("width", "height")?,
            place: fields.pair("x", "y")?,
            raised: fields.optional_id("raised")?.unwrap_or(0),
            activation: fields.optional_text("activation")?,
        };
        if let Some(token) = &window.activation
            && !nc_platform::leader::is_activation(token)
        {
            return Err(Unread(format!(
                "a window's `activation` is `{}`, which is not a token of a compositor's \
                 activation",
                token.escape_debug()
            )));
        }
        fields.done()?;
        Ok(window)
    }
}

impl Page {
    /// The page `value` writes.
    fn read(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("a page", value)?;
        let id = fields.id("id")?;
        let kind = fields.word("kind", &Kind::WORDS)?;
        let topic = fields.optional_text("topic")?;
        let trail = fields
            .list("trail")?
            .iter()
            .map(|step| match step {
                Value::Text(text) => Ok(text.clone()),
                _ => Err(Unread(
                    "a page's `trail` holds what is not a text".to_owned(),
                )),
            })
            .collect::<Result<Vec<_>, _>>()?;
        let scroll = fields.count("scroll")?;
        let flow = match fields.optional("flow") {
            None => None,
            Some(flow) => Some(Flow::written(flow)?),
        };
        fields.done()?;
        Ok(Self {
            id,
            kind,
            topic,
            trail,
            scroll,
            flow,
        })
    }
}

impl Drawer {
    /// The drawer `value` writes.
    fn read(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("the drawer", value)?;
        let drawer = Self {
            pages: fields.ids("pages")?,
            focused: fields.optional_id("focused")?,
            collapsed: fields.boolean("collapsed")?,
            toward: fields.word("toward", &Place::WORDS)?,
            flipped: fields.boolean("flipped")?,
            share: fields.count("share")?,
        };
        fields.done()?;
        Ok(drawer)
    }
}

impl Asking {
    /// What the prompt asks for, as `value` writes it.
    fn read(value: &Value) -> Result<Self, Unread> {
        let mut fields = Fields::of("what the prompt asks for", value)?;
        let asking = match fields.text("for")?.as_str() {
            "commands" => Self::Commands,
            "parameters" => Self::Parameters {
                command: fields.text("command")?,
                parameter: fields.optional_text("parameter")?,
            },
            other => {
                return Err(Unread(format!(
                    "the prompt asks, by its `for`, for `{}`, which is neither the command \
                     list nor a command's parameters",
                    other.escape_debug()
                )));
            }
        };
        fields.done()?;
        Ok(asking)
    }
}

impl Seat {
    /// The seat `value` writes, and its number.
    fn read(value: &Value) -> Result<(u64, Self), Unread> {
        let mut fields = Fields::of("a seat", value)?;
        let id = fields.id("seat")?;
        let latest = fields.word("latest", &By::WORDS)?;
        let focus = match fields.optional("focus") {
            None => None,
            Some(focus) => {
                let mut focus = Fields::of("a seat's focus", focus)?;
                let read = Focus {
                    window: focus.id("window")?,
                    region: focus.word("region", &Region::WORDS)?,
                };
                focus.done()?;
                Some(read)
            }
        };
        let seat = Self {
            latest,
            focus,
            hover: fields.optional_text("hover")?,
            selection: fields.optional_text("selection")?,
            drag: fields.optional_text("drag")?,
        };
        fields.done()?;
        Ok((id, seat))
    }
}

/// The pages `listed` writes, each under its identifier, which no two share.
fn pages_of(listed: &[Value]) -> Result<BTreeMap<u64, Page>, Unread> {
    let mut pages = BTreeMap::new();
    for page in listed {
        let page = Page::read(page)?;
        if let Some(twice) = pages.insert(page.id, page) {
            return Err(Unread(format!("two pages are page {}", twice.id)));
        }
    }
    Ok(pages)
}

/// Whether `value` is `{"shown": <bool>}`, and which, for `what`.
fn shown(what: &'static str, value: &Value) -> Result<bool, Unread> {
    let mut fields = Fields::of(what, value)?;
    let shown = fields.boolean("shown")?;
    fields.done()?;
    Ok(shown)
}

impl Shell {
    /// The state `value` writes, read as the kernel writes it.
    ///
    /// # Errors
    ///
    /// [`Unread`], saying which part is not what the kernel writes: a field
    /// missing or of another type, a word outside its closed set, a field this
    /// build does not read, or two pages or two seats under one identifier.
    pub fn read(value: &Value) -> Result<Self, Unread> {
        let mut top = Fields::of("the state", value)?;
        let windows = top
            .list("windows")?
            .iter()
            .map(Window::read)
            .collect::<Result<Vec<_>, _>>()?;
        let pages = pages_of(top.list("pages")?)?;
        let drawer = Drawer::read(top.take("drawer")?)?;
        let sidebar = shown("the sidebar", top.take("sidebar")?)?;
        let footer = shown("the footer", top.take("footer")?)?;
        let mut info = Fields::of("the info line", top.take("info")?)?;
        let expanded = info.boolean("expanded")?;
        let message = info.optional_text("message")?;
        info.done()?;
        let mut prompt = Fields::of("the prompt", top.take("prompt")?)?;
        let draft = prompt.text("draft")?;
        let asking = prompt.optional("asking").map(Asking::read).transpose()?;
        prompt.done()?;
        let mut seats = BTreeMap::new();
        for seat in top.list("seats")? {
            let (id, seat) = Seat::read(seat)?;
            if seats.insert(id, seat).is_some() {
                return Err(Unread(format!("two seats are seat {id}")));
            }
        }
        let settings = Settings::read(top.take("settings")?)?;
        let next = top.id("next")?;
        top.done()?;
        Ok(Self {
            windows,
            pages,
            drawer,
            sidebar,
            footer,
            expanded,
            message,
            draft,
            asking,
            seats,
            settings,
            next,
        })
    }
}

/// The interface's state a watch's answer holds, read as the daemon writes
/// the one object it answers a watch with: `shell`, the kernel's state, once
/// the daemon holds one; `display`, the graphical environment a connection
/// announced last, each variable of the ones `nc_ipc::Graphical` names as a
/// text; and `leader`, what came of the daemon's asking for the Leader —
/// held, or refused with a code and a sentence; `keys`, how many times a
/// shortcut setting wrote the keybinding configuration, a whole number above
/// zero read by [`watched_keys`]; `confirmations`, the serials of the calls
/// the kernel holds for the person's confirmation, read by [`held_in`];
/// `surfaces`, how many times what the surfaces show has moved, read by
/// [`surfaces_in`]; and `steps`, how many units of work have closed, read by
/// [`steps_in`] — and no other field.
///
/// # Errors
///
/// [`Unread`] for an answer of another shape, a field this build does not
/// read among them, or a state [`Shell::read`] refuses.
pub fn watched_shell(value: &Value) -> Result<Option<Shell>, Unread> {
    let mut top = Fields::of("what a watch answered", value)?;
    if let Some(held) = top.optional("confirmations") {
        serials(held)?;
    }
    if let Some(count) = top.optional("surfaces") {
        moves_counted(count, SURFACES_MOVED)?;
    }
    if let Some(count) = top.optional("steps") {
        moves_counted(count, UNITS_CLOSED)?;
    }
    if let Some(display) = top.optional("display") {
        let Value::Object(variables) = display else {
            return Err(Unread(
                "the graphical environment a watch answered is not one object".to_owned(),
            ));
        };
        if let Some((name, _)) = variables.iter().find(|(name, value)| {
            !nc_ipc::Graphical::NAMES.contains(&name.as_str()) || !matches!(value, Value::Text(_))
        }) {
            return Err(Unread(format!(
                "the graphical environment a watch answered holds `{}`, which is not a variable \
                 it names, as a text",
                name.escape_debug()
            )));
        }
    }
    if let Some(leader) = top.optional("leader") {
        let mut asked = Fields::of("what came of asking for the Leader", leader)?;
        match (asked.optional("held"), asked.optional("refused")) {
            (Some(Value::Bool(true)), None) => {}
            (None, Some(refused)) => {
                let mut refused = Fields::of("the Leader's refusal", refused)?;
                refused.text("code")?;
                refused.text("sentence")?;
                refused.done()?;
            }
            _ => {
                return Err(Unread(
                    "what came of asking for the Leader is neither held nor refused".to_owned(),
                ));
            }
        }
        asked.done()?;
    }
    if let Some(keys) = top.optional("keys")
        && !matches!(keys, Value::Integer(count) if *count > 0)
    {
        return Err(Unread(
            "how many times the keybinding configuration was written is not a whole number \
             above zero"
                .to_owned(),
        ));
    }
    let shell = top.optional("shell").map(Shell::read).transpose()?;
    top.done()?;
    Ok(shell)
}

/// How many times a shortcut setting wrote the channel's keybinding
/// configuration since the daemon started, as the object a watch is answered
/// with says it — `keys`, which the daemon writes only once there is one, so
/// none is zero.
///
/// **Compared for being another number, never for being later**: the count
/// turns to zero as a revision does, and is one daemon's. Whoever holds the
/// keys in force reads the file again when it is another.
#[must_use]
pub fn watched_keys(value: &Value) -> u64 {
    match value {
        Value::Object(fields) => match fields.get("keys") {
            Some(Value::Integer(count)) => u64::try_from(*count).unwrap_or(0),
            _ => 0,
        },
        _ => 0,
    }
}

/// The serials `held` lists: an array of whole numbers none below zero, each
/// once, in the order written.
fn serials(held: &Value) -> Result<Vec<u64>, Unread> {
    let unread = || {
        Unread("the calls a watch answered as held are not a list of serials, each once".to_owned())
    };
    let Value::Array(listed) = held else {
        return Err(unread());
    };
    let mut read = Vec::with_capacity(listed.len());
    for serial in listed {
        let Value::Integer(serial) = serial else {
            return Err(unread());
        };
        let serial = u64::try_from(*serial).map_err(|_| unread())?;
        if read.contains(&serial) {
            return Err(unread());
        }
        read.push(serial);
    }
    Ok(read)
}

/// The serials of the calls the kernel holds for the person's confirmation,
/// as the object a watch is answered with lists them under `confirmations`;
/// none where it holds no such field, which a daemon writes only while a
/// call is held.
///
/// # Errors
///
/// [`Unread`] for a list of another shape.
pub fn held_in(value: &Value) -> Result<Vec<u64>, Unread> {
    match value {
        Value::Object(fields) => fields.get("confirmations").map_or(Ok(Vec::new()), serials),
        _ => Ok(Vec::new()),
    }
}

/// What a watch counts the moves of what the surfaces show as, in what it
/// refuses.
const SURFACES_MOVED: &str = "how many times the surfaces moved";

/// What a watch counts the units of work closed as, in what it refuses.
const UNITS_CLOSED: &str = "how many units closed";

/// The count `count` is, of `what` — [`SURFACES_MOVED`] or [`UNITS_CLOSED`]:
/// a whole number above zero, since a daemon writes none until something a
/// surface shows has moved, or a unit has closed.
fn moves_counted(count: &Value, what: &str) -> Result<u64, Unread> {
    match count {
        Value::Integer(count) if *count > 0 => {
            u64::try_from(*count).map_err(|_| Unread(format!("{what} is not a count")))
        }
        _ => Err(Unread(format!(
            "{what}, as a watch answered it, is not a whole number above zero"
        ))),
    }
}

/// How many units of work have closed, as the object a watch is answered with
/// counts it under `steps`; none where it holds no such field, which a daemon
/// writes only once one closed. **Compared only for being another count**, as
/// [`surfaces_in`]'s is: a window showing a person's steps or agents reads
/// them again when it moves, since a step made anywhere — the CLI, an agent's
/// session, a plugin's timer — may have moved what they show.
///
/// # Errors
///
/// [`Unread`] for a count of another shape.
pub fn steps_in(value: &Value) -> Result<Option<u64>, Unread> {
    match value {
        Value::Object(fields) => fields
            .get("steps")
            .map(|count| moves_counted(count, UNITS_CLOSED))
            .transpose(),
        _ => Ok(None),
    }
}

/// How many times what the surfaces show has moved, as the object a watch is
/// answered with counts it under `surfaces`; none where it holds no such
/// field, which a daemon writes only once one moved. **Compared only for
/// being another count**, as a revision is: the kernel's turns back after the
/// last whole number the wire writes.
///
/// # Errors
///
/// [`Unread`] for a count of another shape.
pub fn surfaces_in(value: &Value) -> Result<Option<u64>, Unread> {
    match value {
        Value::Object(fields) => fields
            .get("surfaces")
            .map(|count| moves_counted(count, SURFACES_MOVED))
            .transpose(),
        _ => Ok(None),
    }
}

/// A fact this window says at the rate it draws, as the arguments of the
/// command that makes the same change (`NOCTUA.md §12.1`).
///
/// **Each names what it is about in full** — the seat, the window, the page —
/// so the daemon defaults nothing for it, and the mirror shows it over the
/// state as it was said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fact {
    /// What the prompt holds: `prompt.set`.
    Draft(String),
    /// Where a seat's keyboard is: `shell.focus`.
    Focus {
        /// The seat.
        seat: u64,
        /// Where its keyboard is.
        on: Focus,
    },
    /// That a seat's keyboard left a window, which lost the system's focus:
    /// `shell.focus` naming no part, which takes it off that window where it
    /// was on it (`NOCTUA.md §12.8`). Said under the same name as
    /// [`Fact::Focus`], and about the same, so either replaces the other.
    Away {
        /// The seat.
        seat: u64,
        /// The window it left.
        window: u64,
    },
    /// What a seat's pointer hovers or its keyboard selects, or nothing:
    /// `shell.hover`.
    Hover {
        /// The seat.
        seat: u64,
        /// The pointer, or the keyboard.
        by: By,
        /// What it is on, or nothing.
        target: Option<String>,
    },
    /// How far a page is scrolled: `page.scroll`.
    Scroll {
        /// The page.
        page: u64,
        /// How far.
        to: u32,
    },
    /// Where a page's flow of small tasks stands as a person types in it:
    /// `page.flow`.
    Flow {
        /// The page.
        page: u64,
        /// Where it stands.
        flow: Flow,
    },
    /// The size a window's page is, in CSS pixels, as its system's own
    /// gesture left it: `window.resize`.
    Size {
        /// The window.
        window: u64,
        /// Its width and its height.
        size: (i64, i64),
    },
    /// Where a window's corner is, in the system's logical pixels, as its
    /// system's own gesture left it: `window.move`.
    Place {
        /// The window.
        window: u64,
        /// Across and down.
        at: (i64, i64),
    },
}

/// What a fact is about, so a later one about the same replaces it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum About {
    /// The prompt's draft.
    Draft,
    /// A seat's keyboard.
    Focus(u64),
    /// A seat's pointer, or its keyboard selection.
    Hover(u64, Hand),
    /// A page's scroll.
    Scroll(u64),
    /// A page's flow.
    Flow(u64),
    /// A window's size.
    Size(u64),
    /// A window's place.
    Place(u64),
}

/// Which of a seat's two hands a hover fact is about: [`By`], ordered, for a
/// key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Hand {
    /// The pointer.
    Pointer,
    /// The keyboard.
    Keyboard,
}

impl Fact {
    /// The name a note says it under: `nc_kernel`'s facts.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Draft(_) => "draft",
            Self::Focus { .. } | Self::Away { .. } => "focus",
            Self::Hover { .. } => "hover",
            Self::Scroll { .. } => "scroll",
            Self::Flow { .. } => "flow",
            Self::Size { .. } => "size",
            Self::Place { .. } => "place",
        }
    }

    /// The arguments of the command it is the equivalent of.
    #[must_use]
    pub fn arguments(&self) -> Value {
        let id = |id: u64| Value::Integer(i64::try_from(id).unwrap_or(i64::MAX));
        match self {
            Self::Draft(text) => Value::object([("text", Value::text(text.as_str()))]),
            Self::Focus { seat, on } => Value::object([
                ("seat", id(*seat)),
                ("window", id(on.window)),
                ("region", Value::text(on.region.word())),
            ]),
            Self::Away { seat, window } => {
                Value::object([("seat", id(*seat)), ("window", id(*window))])
            }
            Self::Hover { seat, by, target } => {
                let mut fields = vec![("seat", id(*seat)), ("by", Value::text(by.word()))];
                if let Some(target) = target {
                    fields.push(("target", Value::text(target.as_str())));
                }
                Value::object(fields)
            }
            Self::Scroll { page, to } => {
                Value::object([("page", id(*page)), ("to", Value::Integer(i64::from(*to)))])
            }
            Self::Flow { page, flow } => Value::object([
                ("page", id(*page)),
                ("task", Value::Integer(i64::from(flow.task))),
                (
                    "done",
                    Value::Array(
                        flow.done
                            .iter()
                            .map(|one| Value::Integer(i64::from(*one)))
                            .collect(),
                    ),
                ),
                (
                    "draft",
                    Value::Array(
                        flow.draft
                            .iter()
                            .map(|(name, text)| {
                                Value::object([
                                    ("name", Value::text(name.as_str())),
                                    ("text", Value::text(text.as_str())),
                                ])
                            })
                            .collect(),
                    ),
                ),
            ]),
            Self::Size {
                window,
                size: (width, height),
            } => Value::object([
                ("window", id(*window)),
                ("width", Value::Integer(*width)),
                ("height", Value::Integer(*height)),
            ]),
            Self::Place { window, at: (x, y) } => Value::object([
                ("window", id(*window)),
                ("x", Value::Integer(*x)),
                ("y", Value::Integer(*y)),
            ]),
        }
    }

    /// What it is about.
    const fn about(&self) -> About {
        match self {
            Self::Draft(_) => About::Draft,
            Self::Focus { seat, .. } | Self::Away { seat, .. } => About::Focus(*seat),
            Self::Hover { seat, by, .. } => About::Hover(
                *seat,
                match by {
                    By::Pointer => Hand::Pointer,
                    By::Keyboard => Hand::Keyboard,
                },
            ),
            Self::Scroll { page, .. } => About::Scroll(*page),
            Self::Flow { page, .. } => About::Flow(*page),
            Self::Size { window, .. } => About::Size(*window),
            Self::Place { window, .. } => About::Place(*window),
        }
    }
}

/// Where a fact said is, on its way to the daemon's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Said, and in no note yet: its place in the order facts were said, or
    /// the place of the one it was said in place of ([`Mirror::said`]).
    Said(u64),
    /// In a note the daemon has not answered.
    Told,
    /// Taken by the daemon while the mirror held the revision here: the
    /// state from the next revision on holds it.
    Taken(Option<u64>),
}

/// How a watch moved the mirror.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moved {
    /// The state is the one held: the wait ended with nothing changed.
    Unchanged,
    /// The state is the one at this revision, held now.
    To(u64),
}

/// The interface's state as this window holds it.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Mirror {
    /// The revision held, which the next watch names as seen.
    revision: Option<u64>,
    /// The state at that revision.
    shell: Option<Shell>,
    /// The serials of the calls held for the person's confirmation at that
    /// revision.
    held: Vec<u64>,
    /// How many times what the surfaces show had moved at that revision,
    /// once one had.
    surfaces: Option<u64>,
    /// How many units of work had closed at that revision, once one had.
    steps: Option<u64>,
    /// The facts said, each by what it is about, with where it is.
    said: BTreeMap<About, (Fact, Stage)>,
    /// How many times the daemon said the keybinding configuration was
    /// written, as the last state read said it.
    keys: u64,
    /// Whether a note is in flight: told, and not answered yet.
    flying: bool,
    /// How many facts were said, which numbers each in the order said.
    saying: u64,
}

impl Mirror {
    /// How many times a shortcut setting wrote the channel's keybinding
    /// configuration, as the last state the daemon answered says it
    /// ([`watched_keys`]): another number than the one last seen is the
    /// file to read again.
    #[must_use]
    pub const fn keys(&self) -> u64 {
        self.keys
    }

    /// A mirror holding nothing: what a window holds before the daemon
    /// answered its first watch.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The revision held, which the next watch names as seen.
    #[must_use]
    pub const fn revision(&self) -> Option<u64> {
        self.revision
    }

    /// The daemon's state, as the last watch answered it.
    #[must_use]
    pub const fn shell(&self) -> Option<&Shell> {
        self.shell.as_ref()
    }

    /// The serials of the calls the kernel holds for the person's
    /// confirmation, as the last watch answered them, the oldest first.
    #[must_use]
    pub fn held(&self) -> &[u64] {
        &self.held
    }

    /// How many times what the surfaces show had moved, as the last watch
    /// answered it; none before one moved, or since a daemon was reached
    /// anew. A window reads what it draws of a surface again whenever this
    /// is another count.
    #[must_use]
    pub const fn surfaces(&self) -> Option<u64> {
        self.surfaces
    }

    /// How many units of work had closed, as the last watch answered it;
    /// none before one closed, or since a daemon was reached anew. A window
    /// reads the pages it shows again whenever this is another count
    /// ([`steps_in`]).
    #[must_use]
    pub const fn steps(&self) -> Option<u64> {
        self.steps
    }

    /// Takes what a watch answered.
    ///
    /// An answer holding a state replaces the one held — once it is read, as
    /// [`watched_shell`] reads the object a watch is answered with — and
    /// retires every fact the daemon took before it; one whose object holds
    /// no interface's state yet keeps the state held, at the revision it
    /// answered; one holding nothing says the state is the one held.
    ///
    /// # Errors
    ///
    /// [`Unread`] for a state this build does not read, and the mirror is
    /// left as it was.
    pub fn watched(&mut self, changed: Changed) -> Result<Moved, Unread> {
        let Some(state) = changed.state else {
            return Ok(Moved::Unchanged);
        };
        let shell = watched_shell(&state)?;
        self.held = held_in(&state)?;
        self.surfaces = surfaces_in(&state)?;
        self.steps = steps_in(&state)?;
        self.keys = watched_keys(&state);
        self.revision = Some(changed.revision);
        if let Some(shell) = shell {
            self.shell = Some(shell);
        }
        self.said.retain(|_, (_, stage)| match stage {
            Stage::Taken(held) => held.is_some_and(|held| changed.revision <= held),
            Stage::Said(_) | Stage::Told => true,
        });
        Ok(Moved::To(changed.revision))
    }

    /// Takes `fact`, which this window says: shown at once, over the state,
    /// in place of anything said before about the same — one in the note in
    /// flight among them, which the daemon's answer to that note then does
    /// not retire, since the fact shown is a later one, told by the next.
    ///
    /// **In place of one in no note yet, it keeps that one's place in the
    /// order said**, so what was asked behind the earlier waits for the one
    /// that carries its value now ([`Self::unsent`]), and a note takes it
    /// as soon as it would have taken the earlier ([`Self::to_tell`]).
    pub fn said(&mut self, fact: Fact) {
        let order = if let Some((_, Stage::Said(order))) = self.said.get(&fact.about()) {
            *order
        } else {
            self.saying += 1;
            self.saying
        };
        self.said.insert(fact.about(), (fact, Stage::Said(order)));
    }

    /// The place in the order said of the last fact this window said in a
    /// place of its own.
    ///
    /// One said in place of a fact in no note yet keeps that fact's
    /// ([`Self::said`]), so what is asked now is behind every fact placed up
    /// to it, one said later in the place of such a fact included, and behind
    /// no other said after it ([`Self::unsent`]).
    #[must_use]
    pub const fn last_said(&self) -> u64 {
        self.saying
    }

    /// Whether a fact said up to the `through`th ([`Self::last_said`]) waits
    /// for a note: in none yet, held back while the note in flight is
    /// unanswered ([`Self::to_tell`]) — **so an ask sent now would reach the
    /// daemon ahead of it**, and one told already is ahead of whatever is
    /// asked after it. A fact placed after the `through`th is not counted, so
    /// a fact said after an ask holds it only where it was said in the place
    /// of one up to it still in no note, whose place it keeps
    /// ([`Self::said`]) — for as long as that one would have, in the note
    /// that one would have gone in.
    #[must_use]
    pub fn unsent(&self, through: u64) -> bool {
        self.said
            .values()
            .any(|(_, stage)| matches!(stage, Stage::Said(order) if *order <= through))
    }

    /// The facts said and not yet in a note, one of each name — the most a
    /// note carries — **the earliest said of each name first**, marked told,
    /// as the one note that tells them.
    ///
    /// **Nothing while a note is unanswered**, so one note is in flight at a
    /// time and the daemon's answer to it says which facts it took — a fact
    /// said meanwhile, about the same as one in it or not, waits for the next.
    /// **The earliest first**, so facts of a name said after one of that name
    /// never keep it out of a note: taken in the order of what they are
    /// about, a fact about a page said again before every note kept one
    /// about a page numbered higher out of each, and an ask behind that one
    /// waited for as long as it was said again.
    ///
    /// # Errors
    ///
    /// The note's own refusal, for facts whose arguments are past
    /// `ipc_note_max_bytes`; every fact in it is then taken back.
    pub fn to_tell(&mut self) -> Option<Result<nc_ipc::Note, nc_ipc::IpcError>> {
        if self.flying {
            return None;
        }
        let mut waiting: Vec<(u64, About)> = self
            .said
            .iter()
            .filter_map(|(about, (_, stage))| match stage {
                Stage::Said(order) => Some((*order, *about)),
                Stage::Told | Stage::Taken(_) => None,
            })
            .collect();
        waiting.sort_unstable();
        let mut names: Vec<&'static str> = Vec::new();
        let mut detail: Vec<(&'static str, Value)> = Vec::new();
        for (_, about) in waiting {
            if let Some((fact, stage)) = self.said.get_mut(&about)
                && !names.contains(&fact.name())
            {
                names.push(fact.name());
                detail.push((fact.name(), fact.arguments()));
                *stage = Stage::Told;
            }
        }
        if detail.is_empty() {
            return None;
        }
        self.flying = true;
        let note = nc_ipc::Note::new(Value::object(detail));
        if note.is_err() {
            self.told(false);
        }
        Some(note)
    }

    /// Takes the daemon's answer to the note in flight: `taken`, and every
    /// fact it told and not said again since is held over the state until a
    /// watch answers past the revision held now; refused, and every one of
    /// them is taken back. A fact said after the note was told is no fact of
    /// it, and waits for the next.
    pub fn told(&mut self, taken: bool) {
        self.flying = false;
        let held = self.revision;
        self.said
            .retain(|_, (_, stage)| *stage != Stage::Told || taken);
        for (_, stage) in self.said.values_mut() {
            if *stage == Stage::Told {
                *stage = Stage::Taken(held);
            }
        }
    }

    /// Forgets the revision held, the calls held and every fact said: a
    /// connection to a daemon begins having seen nothing, and the new daemon
    /// heard none of them and holds no call the last one held. The state is
    /// kept, to draw until the new daemon answers.
    pub fn reconnected(&mut self) {
        self.revision = None;
        self.held.clear();
        self.surfaces = None;
        self.steps = None;
        self.said.clear();
        self.flying = false;
    }

    /// What the prompt holds: the draft this window said, or the state's.
    #[must_use]
    pub fn draft(&self) -> Option<&str> {
        match self.said.get(&About::Draft) {
            Some((Fact::Draft(text), _)) => Some(text),
            _ => self.shell.as_ref().map(|shell| shell.draft.as_str()),
        }
    }

    /// How far `page` is scrolled: as this window said, or as the state
    /// holds it; nothing for a page neither names.
    #[must_use]
    pub fn scroll(&self, page: u64) -> Option<u32> {
        match self.said.get(&About::Scroll(page)) {
            Some((Fact::Scroll { to, .. }, _)) => Some(*to),
            _ => self
                .shell
                .as_ref()
                .and_then(|shell| shell.pages.get(&page))
                .map(|page| page.scroll),
        }
    }

    /// Where `page`'s flow of small tasks stands: as this window said, or as
    /// the state holds it; nothing where neither holds one.
    #[must_use]
    pub fn flow(&self, page: u64) -> Option<&Flow> {
        match self.said.get(&About::Flow(page)) {
            Some((Fact::Flow { flow, .. }, _)) => Some(flow),
            _ => self
                .shell
                .as_ref()
                .and_then(|shell| shell.pages.get(&page))
                .and_then(|page| page.flow.as_ref()),
        }
    }

    /// Where `seat`'s keyboard is: as this window said, or as the state
    /// holds it — on nothing where this window said it left the window it
    /// was on.
    #[must_use]
    pub fn focus(&self, seat: u64) -> Option<Focus> {
        match self.said.get(&About::Focus(seat)) {
            Some((Fact::Focus { on, .. }, _)) => Some(*on),
            Some((Fact::Away { .. }, _)) => None,
            _ => self
                .shell
                .as_ref()
                .and_then(|shell| shell.seats.get(&seat))
                .and_then(|seat| seat.focus),
        }
    }

    /// The size `window`'s page is, in CSS pixels: as this window said, or as
    /// the state holds it; nothing for a window neither names a size of.
    #[must_use]
    pub fn size(&self, window: u64) -> Option<(i64, i64)> {
        match self.said.get(&About::Size(window)) {
            Some((Fact::Size { size, .. }, _)) => Some(*size),
            _ => self.window(window).and_then(|window| window.size),
        }
    }

    /// Where `window`'s corner is, in the system's logical pixels: as this
    /// window said, or as the state holds it; nothing for a window neither
    /// names a place of.
    #[must_use]
    pub fn place(&self, window: u64) -> Option<(i64, i64)> {
        match self.said.get(&About::Place(window)) {
            Some((Fact::Place { at, .. }, _)) => Some(*at),
            _ => self.window(window).and_then(|window| window.place),
        }
    }

    /// The window `id` as the state holds it.
    fn window(&self, id: u64) -> Option<&Window> {
        self.shell
            .as_ref()
            .and_then(|shell| shell.windows.iter().find(|window| window.id == id))
    }

    /// What `seat`'s pointer hovers, or its keyboard selects, by `by`: as
    /// this window said, or as the state holds it.
    #[must_use]
    pub fn hovered(&self, seat: u64, by: By) -> Option<&str> {
        let hand = match by {
            By::Pointer => Hand::Pointer,
            By::Keyboard => Hand::Keyboard,
        };
        match self.said.get(&About::Hover(seat, hand)) {
            Some((Fact::Hover { target, .. }, _)) => target.as_deref(),
            _ => self
                .shell
                .as_ref()
                .and_then(|shell| shell.seats.get(&seat))
                .and_then(|seat| match by {
                    By::Pointer => seat.hover.as_deref(),
                    By::Keyboard => seat.selection.as_deref(),
                }),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_canon::Value;
    use nc_ipc::client::Changed;

    use super::{Asking, By, Fact, Focus, Kind, Mirror, Moved, Place, Region, Shell, Unread};

    /// The three settings, as the kernel writes them.
    fn settings_of(language: &str, mode: &str, visibility: &str) -> Value {
        Value::object([
            ("language", Value::text(language)),
            ("mode", Value::text(mode)),
            ("visibility", Value::text(visibility)),
        ])
    }

    /// The first run's state, as the kernel writes it, its windows `windows`.
    pub(crate) fn a_state_with_windows(windows: Vec<Value>) -> Value {
        Value::object([
            ("windows", Value::Array(windows)),
            ("pages", Value::Array(Vec::new())),
            (
                "drawer",
                Value::object([
                    ("pages", Value::Array(Vec::new())),
                    ("collapsed", Value::Bool(false)),
                    ("toward", Value::text("workspace")),
                    ("flipped", Value::Bool(false)),
                    ("share", Value::Integer(33)),
                ]),
            ),
            ("sidebar", Value::object([("shown", Value::Bool(false))])),
            ("footer", Value::object([("shown", Value::Bool(true))])),
            ("info", Value::object([("expanded", Value::Bool(false))])),
            ("prompt", Value::object([("draft", Value::text(""))])),
            ("seats", Value::Array(Vec::new())),
            ("settings", settings_of("system", "system", "always")),
            ("next", Value::Integer(2)),
        ])
    }

    /// The first run's state, as the kernel writes it: one window, hidden.
    fn first_run() -> Value {
        a_state_with_windows(vec![Value::object([
            ("id", Value::Integer(1)),
            ("shown", Value::Bool(false)),
            ("pages", Value::Array(Vec::new())),
        ])])
    }

    /// A flow of small tasks on its second task, its first done, its draft
    /// one control's text.
    fn a_flow() -> Value {
        Value::object([
            ("task", Value::Integer(2)),
            ("done", Value::Array(vec![Value::Integer(1)])),
            (
                "draft",
                Value::Array(vec![Value::object([
                    ("name", Value::text("label")),
                    ("text", Value::text("Ana")),
                ])]),
            ),
        ])
    }

    /// A page of `kind` numbered `id`, on no topic, scrolled nowhere and
    /// holding no flow.
    fn a_bare_page(id: i64, kind: &str) -> Value {
        Value::object([
            ("id", Value::Integer(id)),
            ("kind", Value::text(kind)),
            ("trail", Value::Array(Vec::new())),
            ("scroll", Value::Integer(0)),
        ])
    }

    /// A state holding every field the kernel writes, each at a value the
    /// first run's state does not hold, so a field read wrongly cannot pass
    /// for its default.
    fn varied() -> Value {
        let ids = |ids: &[i64]| Value::Array(ids.iter().map(|id| Value::Integer(*id)).collect());
        Value::object([
            (
                "windows",
                Value::Array(vec![
                    Value::object([
                        ("id", Value::Integer(1)),
                        ("shown", Value::Bool(true)),
                        ("pages", ids(&[3, 4])),
                        ("focused", Value::Integer(4)),
                        ("width", Value::Integer(800)),
                        ("height", Value::Integer(600)),
                        ("x", Value::Integer(-20)),
                        ("y", Value::Integer(40)),
                        ("raised", Value::Integer(7)),
                        ("activation", Value::text("dGVzdA0123")),
                    ]),
                    Value::object([
                        ("id", Value::Integer(2)),
                        ("shown", Value::Bool(false)),
                        ("pages", ids(&[])),
                    ]),
                ]),
            ),
            (
                "pages",
                Value::Array(vec![
                    Value::object([
                        ("id", Value::Integer(3)),
                        ("kind", Value::text("settings")),
                        ("topic", Value::text("mcp")),
                        ("trail", Value::Array(vec![Value::text("on")])),
                        ("scroll", Value::Integer(120)),
                        ("flow", a_flow()),
                    ]),
                    a_bare_page(4, "home"),
                    a_bare_page(5, "leader"),
                ]),
            ),
            (
                "drawer",
                Value::object([
                    ("pages", ids(&[5])),
                    ("focused", Value::Integer(5)),
                    ("collapsed", Value::Bool(true)),
                    ("toward", Value::text("drawer")),
                    ("flipped", Value::Bool(true)),
                    ("share", Value::Integer(49)),
                ]),
            ),
            ("sidebar", Value::object([("shown", Value::Bool(true))])),
            ("footer", Value::object([("shown", Value::Bool(false))])),
            (
                "info",
                Value::object([
                    ("expanded", Value::Bool(true)),
                    ("message", Value::text("said")),
                ]),
            ),
            (
                "prompt",
                Value::object([
                    ("draft", Value::text(";set")),
                    (
                        "asking",
                        Value::object([
                            ("for", Value::text("parameters")),
                            ("command", Value::text("settings.mcp.set")),
                            ("parameter", Value::text("on")),
                        ]),
                    ),
                ]),
            ),
            (
                "seats",
                Value::Array(vec![Value::object([
                    ("seat", Value::Integer(2)),
                    ("latest", Value::text("keyboard")),
                    (
                        "focus",
                        Value::object([
                            ("window", Value::Integer(1)),
                            ("region", Value::text("modeline")),
                        ]),
                    ),
                    ("hover", Value::text("pointed")),
                    ("selection", Value::text("chosen")),
                    ("drag", Value::text("dragged")),
                ])]),
            ),
            ("settings", settings_of("pt-BR", "dark", "hidden")),
            ("next", Value::Integer(6)),
        ])
    }

    fn read(value: &Value) -> Shell {
        Shell::read(value).expect("the state is read")
    }

    /// `value` with the object at `path` changed by `edit`.
    fn edited(value: &Value, path: &[&str], edit: impl FnOnce(&mut Value)) -> Value {
        let mut value = value.clone();
        let mut at = &mut value;
        for step in path {
            at = match at {
                Value::Object(fields) => fields.get_mut(*step).expect("the path is there"),
                Value::Array(items) => items
                    .get_mut(step.parse::<usize>().expect("an index"))
                    .expect("the index is there"),
                _ => panic!("the path leads through a leaf"),
            };
        }
        edit(at);
        value
    }

    /// `value` with `key` set in the object at `path`.
    fn with(value: &Value, path: &[&str], key: &str, set: Value) -> Value {
        edited(value, path, |at| {
            let Value::Object(fields) = at else {
                panic!("the path leads to an object")
            };
            fields.insert(key.to_owned(), set);
        })
    }

    /// `value` without `key` in the object at `path`.
    fn without(value: &Value, path: &[&str], key: &str) -> Value {
        edited(value, path, |at| {
            let Value::Object(fields) = at else {
                panic!("the path leads to an object")
            };
            assert!(fields.remove(key).is_some(), "{key} was there");
        })
    }

    /// The first run's state reads as the first run: one window, hidden,
    /// nothing open, the footer shown.
    #[test]
    fn the_first_run_reads_as_one_window_hidden_and_the_footer_shown() {
        let shell = read(&first_run());
        assert_eq!(shell.windows.len(), 1);
        let window = &shell.windows[0];
        assert_eq!((window.id, window.shown), (1, false));
        assert!(window.pages.is_empty() && window.focused.is_none());
        assert_eq!((window.size, window.place), (None, None));
        assert!(shell.pages.is_empty() && shell.drawer.pages.is_empty());
        assert!(shell.footer && !shell.sidebar && !shell.expanded);
        assert_eq!((shell.draft.as_str(), shell.asking.clone()), ("", None));
        assert_eq!(shell.drawer.toward, Place::Workspace);
        assert_eq!((shell.drawer.share, shell.next), (33, 2));
        assert_eq!(shell.settings, super::Settings::default());
        assert_eq!(
            (
                shell.settings.language,
                shell.settings.footer,
                shell.settings.appearance
            ),
            (
                super::Language::System,
                super::Visibility::Always,
                super::Appearance::System
            )
        );
        assert_eq!(shell.settings.language.chosen(), None);
    }

    /// Every field the kernel writes is read as itself, at a value the first
    /// run's state does not hold.
    #[test]
    fn every_field_is_read_as_itself() {
        let shell = read(&varied());
        let first = &shell.windows[0];
        assert_eq!((first.id, first.shown), (1, true));
        assert_eq!((first.pages.clone(), first.focused), (vec![3, 4], Some(4)));
        assert_eq!(
            (first.size, first.place),
            (Some((800, 600)), Some((-20, 40)))
        );
        assert_eq!(first.raised, 7, "the count of its raises");
        assert_eq!(
            first.activation.as_deref(),
            Some("dGVzdA0123"),
            "the token its last raise came with"
        );
        assert_eq!((shell.windows[1].id, shell.windows[1].raised), (2, 0));
        assert_eq!(shell.windows[1].activation, None);
        let settings = &shell.pages[&3];
        assert_eq!(settings.kind, Kind::Settings);
        assert_eq!(settings.topic.as_deref(), Some("mcp"));
        assert_eq!(settings.trail, vec!["on".to_owned()]);
        assert_eq!(settings.scroll, 120);
        assert_eq!(
            settings.flow,
            Some(super::Flow {
                task: 2,
                done: vec![1],
                draft: vec![("label".to_owned(), "Ana".to_owned())],
            })
        );
        assert_eq!(
            shell.pages[&3]
                .flow
                .as_ref()
                .and_then(|flow| flow.holds("label")),
            Some("Ana")
        );
        assert_eq!(shell.pages[&4].flow, None);
        assert_eq!(
            (shell.pages[&4].kind, shell.pages[&5].kind),
            (Kind::Home, Kind::Leader)
        );
        assert_eq!(shell.pages[&4].topic, None);
        let drawer = &shell.drawer;
        assert_eq!((drawer.pages.clone(), drawer.focused), (vec![5], Some(5)));
        assert!(drawer.collapsed && drawer.flipped);
        assert_eq!((drawer.toward, drawer.share), (Place::Drawer, 49));
        assert!(shell.sidebar && !shell.footer && shell.expanded);
        assert_eq!(
            shell.settings,
            super::Settings {
                language: super::Language::Portuguese,
                footer: super::Visibility::Hidden,
                appearance: super::Appearance::Dark,
            }
        );
        assert_eq!(
            shell.settings.language.chosen(),
            Some(nc_catalog::Locale::PtBR)
        );
        assert_eq!(shell.message.as_deref(), Some("said"));
        assert_eq!(shell.draft, ";set");
        assert_eq!(
            shell.asking,
            Some(Asking::Parameters {
                command: "settings.mcp.set".to_owned(),
                parameter: Some("on".to_owned()),
            })
        );
        let seat = &shell.seats[&2];
        assert_eq!(seat.latest, By::Keyboard);
        assert_eq!(
            seat.focus,
            Some(Focus {
                window: 1,
                region: Region::Modeline,
            })
        );
        assert_eq!(seat.hover.as_deref(), Some("pointed"));
        assert_eq!(seat.selection.as_deref(), Some("chosen"));
        assert_eq!(seat.drag.as_deref(), Some("dragged"));
        assert_eq!(shell.next, 6);
        let asking = with(
            &first_run(),
            &["prompt"],
            "asking",
            Value::object([("for", Value::text("commands"))]),
        );
        assert_eq!(read(&asking).asking, Some(Asking::Commands));
    }

    /// Every word of a closed set is read, as the kernel writes it.
    #[test]
    fn every_word_of_each_closed_set_is_read() {
        for (kind, word) in Kind::WORDS {
            let state = with(&varied(), &["pages", "1"], "kind", Value::text(word));
            assert_eq!(read(&state).pages[&4].kind, kind, "{word}");
        }
        for (region, word) in Region::WORDS {
            assert_eq!(
                region.word(),
                word,
                "a fact writes the word the state is read by"
            );
            let state = with(
                &varied(),
                &["seats", "0", "focus"],
                "region",
                Value::text(word),
            );
            let focus = read(&state).seats[&2].focus.expect("a focus");
            assert_eq!(focus.region, region, "{word}");
        }
        for (by, word) in By::WORDS {
            assert_eq!(
                by.word(),
                word,
                "a fact writes the word the state is read by"
            );
            let state = with(&varied(), &["seats", "0"], "latest", Value::text(word));
            assert_eq!(read(&state).seats[&2].latest, by, "{word}");
        }
        for (place, word) in Place::WORDS {
            let state = with(&varied(), &["drawer"], "toward", Value::text(word));
            assert_eq!(read(&state).drawer.toward, place, "{word}");
        }
    }

    /// A field this build does not read is refused, wherever it is.
    #[test]
    fn a_field_this_build_does_not_read_is_refused_wherever_it_is() {
        for path in [
            &[][..],
            &["windows", "0"],
            &["pages", "0"],
            &["drawer"],
            &["sidebar"],
            &["footer"],
            &["settings"],
            &["info"],
            &["prompt"],
            &["prompt", "asking"],
            &["seats", "0"],
            &["seats", "0", "focus"],
        ] {
            let state = with(&varied(), path, "alert", Value::Bool(true));
            let refused = Shell::read(&state).expect_err("an unread field is refused");
            assert!(
                refused.to_string().contains("`alert`"),
                "{path:?}: {refused}"
            );
        }
    }

    /// A field the kernel always writes is refused when it is missing.
    #[test]
    fn a_field_the_kernel_always_writes_is_refused_missing() {
        for (path, key) in [
            (&[][..], "windows"),
            (&[], "pages"),
            (&[], "drawer"),
            (&[], "sidebar"),
            (&[], "footer"),
            (&[], "info"),
            (&[], "prompt"),
            (&[], "seats"),
            (&[], "settings"),
            (&["settings"], "language"),
            (&["settings"], "mode"),
            (&["settings"], "visibility"),
            (&[], "next"),
            (&["windows", "0"], "id"),
            (&["windows", "0"], "shown"),
            (&["windows", "0"], "pages"),
            (&["pages", "0"], "id"),
            (&["pages", "0"], "kind"),
            (&["pages", "0"], "trail"),
            (&["pages", "0"], "scroll"),
            (&["drawer"], "pages"),
            (&["drawer"], "collapsed"),
            (&["drawer"], "toward"),
            (&["drawer"], "flipped"),
            (&["drawer"], "share"),
            (&["sidebar"], "shown"),
            (&["footer"], "shown"),
            (&["info"], "expanded"),
            (&["prompt"], "draft"),
            (&["prompt", "asking"], "for"),
            (&["prompt", "asking"], "command"),
            (&["seats", "0"], "seat"),
            (&["seats", "0"], "latest"),
            (&["seats", "0", "focus"], "window"),
            (&["seats", "0", "focus"], "region"),
        ] {
            let state = without(&varied(), path, key);
            let refused = Shell::read(&state).expect_err("a missing field is refused");
            assert!(
                refused.to_string().contains(&format!("`{key}`")),
                "{path:?} {key}: {refused}"
            );
        }
    }

    /// A field of another type, a word outside its set, an identifier below
    /// one, a size or a place half written and two parts under one
    /// identifier are each refused.
    #[test]
    fn a_value_of_another_shape_is_refused() {
        let refused = |state: &Value| Shell::read(state).expect_err("refused");
        for (path, key, set) in [
            (&["windows", "0"][..], "shown", Value::text("true")),
            (&["windows", "0"], "id", Value::Integer(0)),
            (
                &["windows", "0"],
                "pages",
                Value::Array(vec![Value::text("3")]),
            ),
            (&["windows", "0"], "focused", Value::Integer(-1)),
            (&["windows", "0"], "raised", Value::Integer(-1)),
            (&["windows", "0"], "raised", Value::text("7")),
            (&["windows", "0"], "activation", Value::Integer(7)),
            (&["windows", "0"], "activation", Value::text("a b")),
            (&["windows", "0"], "activation", Value::text("")),
            (&["pages", "0"], "kind", Value::text("terminal")),
            (&["pages", "0"], "scroll", Value::Integer(-1)),
            (&["pages", "0"], "scroll", Value::Integer(1 << 32)),
            (&["pages", "0", "flow"], "task", Value::Integer(-1)),
            (
                &["pages", "0", "flow"],
                "done",
                Value::Array(vec![Value::text("1")]),
            ),
            (
                &["pages", "0", "flow"],
                "draft",
                Value::Array(vec![Value::object([("name", Value::text("a"))])]),
            ),
            (
                &["pages", "0"],
                "trail",
                Value::Array(vec![Value::Integer(1)]),
            ),
            (&["pages", "0"], "topic", Value::Integer(1)),
            (&["drawer"], "toward", Value::text("sidebar")),
            (&["drawer"], "share", Value::Bool(true)),
            (&["info"], "message", Value::Null),
            (&["prompt"], "draft", Value::Integer(0)),
            (&["prompt", "asking"], "for", Value::text("everything")),
            (&["seats", "0"], "latest", Value::text("touch")),
            (&["seats", "0", "focus"], "region", Value::text("footer")),
            (&[], "next", Value::Integer(0)),
            (&[], "windows", Value::object([("id", Value::Integer(1))])),
        ] {
            let state = with(&varied(), path, key, set);
            let said = refused(&state).to_string();
            assert!(said.contains(&format!("`{key}`")), "{path:?} {key}: {said}");
        }
        for half in [["width"], ["height"], ["x"], ["y"]] {
            let state = without(&varied(), &["windows", "0"], half[0]);
            let said = refused(&state).to_string();
            assert!(said.contains("without the other"), "{half:?}: {said}");
        }
        let twice = edited(&varied(), &["pages"], |pages| {
            let Value::Array(items) = pages else {
                panic!("a list")
            };
            items.push(items[0].clone());
        });
        assert!(refused(&twice).to_string().contains("two pages are page 3"));
        let twice = edited(&varied(), &["seats"], |seats| {
            let Value::Array(items) = seats else {
                panic!("a list")
            };
            items.push(items[0].clone());
        });
        assert!(refused(&twice).to_string().contains("two seats are seat 2"));
        assert!(
            refused(&Value::Array(Vec::new()))
                .to_string()
                .contains("not one object")
        );
    }

    /// What a watch answered at `revision`: the object a daemon answers one
    /// with, holding `state` as its interface's state, or nothing.
    fn changed(revision: u64, state: Option<Value>) -> Changed {
        Changed {
            revision,
            state: state.map(as_watched),
        }
    }

    /// `state`, as the one object a daemon answers a watch with holds it.
    pub(crate) fn as_watched(state: Value) -> Value {
        Value::object([("shell", state)])
    }

    /// A watch's count of the writes of the keybinding configuration is read
    /// as the daemon writes it — a whole number above zero, or no field at
    /// all, which is none — and is the mirror's from the state read last.
    ///
    /// **Another shape refuses the state whole**, the copy held and its count
    /// kept: zero, which the daemon never writes, a negative number and a
    /// text.
    #[test]
    fn a_watchs_count_of_the_keys_written_is_read_as_the_daemon_writes_it() {
        let with = |keys: Value| Value::object([("shell", first_run()), ("keys", keys)]);
        assert_eq!(super::watched_keys(&with(Value::Integer(3))), 3);
        assert_eq!(super::watched_keys(&as_watched(first_run())), 0);
        assert_eq!(super::watched_keys(&Value::Null), 0);
        let mut mirror = Mirror::new();
        assert_eq!(mirror.keys(), 0);
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        assert_eq!(mirror.keys(), 0, "a state that names no count");
        assert_eq!(
            mirror.watched(Changed {
                revision: 2,
                state: Some(with(Value::Integer(3))),
            }),
            Ok(Moved::To(2))
        );
        assert_eq!(mirror.keys(), 3);
        assert_eq!(mirror.shell(), Some(&read(&first_run())));
        for keys in [
            Value::Integer(0),
            Value::Integer(-1),
            Value::text("1"),
            Value::Null,
        ] {
            let refused = mirror
                .watched(Changed {
                    revision: 3,
                    state: Some(with(keys.clone())),
                })
                .expect_err("refused");
            assert!(
                refused
                    .to_string()
                    .contains("not a whole number above zero"),
                "{keys:?}: {refused}"
            );
            assert_eq!((mirror.keys(), mirror.revision()), (3, Some(2)), "{keys:?}");
        }
        mirror
            .watched(Changed {
                revision: 4,
                state: Some(Value::object([(
                    "display",
                    Value::object(Vec::<(&str, Value)>::new()),
                )])),
            })
            .expect("read");
        assert_eq!(
            mirror.keys(),
            0,
            "a daemon that says no count has written none"
        );
    }

    /// The object a watch is answered with holds the interface's state as
    /// its `shell`, beside the graphical environment a connection announced,
    /// what came of asking for the Leader, the count of the keybinding
    /// configuration's writes, the calls held, the count of what the
    /// surfaces show moved and the count of the units closed, each read
    /// strictly and optional; an object holding
    /// no state keeps the one held, and one holding anything else is refused
    /// whole — as the daemon writes it (`Watched::state` in
    /// `apps/daemon/src/server.rs`).
    #[test]
    fn a_watch_is_answered_with_the_state_beside_the_environment_and_the_leader() {
        let environment = Value::object([
            ("DISPLAY", Value::text(":7")),
            ("XDG_RUNTIME_DIR", Value::text("/run/user/1000")),
        ]);
        let held = Value::object([("held", Value::Bool(true))]);
        let refused = Value::object([(
            "refused",
            Value::object([
                (
                    "code",
                    Value::text(nc_catalog::ErrorCode::ValidationArgumentsInvalid.code()),
                ),
                ("sentence", Value::text("taken")),
            ]),
        )]);
        for leader in [held.clone(), refused] {
            let answered = Value::object([
                ("display", environment.clone()),
                ("shell", first_run()),
                ("leader", leader),
                ("keys", Value::Integer(2)),
                (
                    "confirmations",
                    Value::Array(vec![Value::Integer(3), Value::Integer(5)]),
                ),
                ("surfaces", Value::Integer(4)),
                ("steps", Value::Integer(6)),
            ]);
            assert_eq!(
                super::watched_shell(&answered),
                Ok(Some(read(&first_run())))
            );
            assert_eq!(
                (
                    super::watched_keys(&answered),
                    super::held_in(&answered),
                    super::surfaces_in(&answered),
                    super::steps_in(&answered)
                ),
                (2, Ok(vec![3, 5]), Ok(Some(4)), Ok(Some(6)))
            );
        }
        assert_eq!(
            super::watched_shell(&Value::object([("leader", held.clone())])),
            Ok(None)
        );
        let mut mirror = Mirror::new();
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        assert_eq!(
            mirror.watched(Changed {
                revision: 2,
                state: Some(Value::object([("display", environment.clone())])),
            }),
            Ok(Moved::To(2))
        );
        assert_eq!(
            mirror.shell(),
            Some(&read(&first_run())),
            "the state held is kept"
        );
    }

    /// An object a watch is answered with holding anything this build does
    /// not read — the state itself, unwrapped, a part it does not know, a
    /// variable the protocol does not announce or one that is no text, an
    /// environment that is no object, or what came of asking for the Leader
    /// in another shape — is refused whole.
    #[test]
    fn a_watch_holding_what_this_build_does_not_read_is_refused_whole() {
        for (answered, said) in [
            (first_run(), "holds `drawer`"),
            (
                Value::object([("shell", first_run()), ("alert", Value::Bool(true))]),
                "holds `alert`",
            ),
            (
                Value::object([("display", Value::object([("HOME", Value::text("/"))]))]),
                "`HOME`",
            ),
            (
                Value::object([("display", Value::object([("DISPLAY", Value::Integer(1))]))]),
                "`DISPLAY`",
            ),
            (
                Value::object([("display", Value::text(":7"))]),
                "not one object",
            ),
            (
                Value::object([("leader", Value::object([("held", Value::Bool(false))]))]),
                "neither held nor refused",
            ),
            (
                Value::object([(
                    "leader",
                    Value::object([("held", Value::Bool(true)), ("refused", Value::Null)]),
                )]),
                "neither held nor refused",
            ),
            (
                Value::object([(
                    "leader",
                    Value::object([(
                        "refused",
                        Value::object([(
                            "code",
                            Value::text(nc_catalog::ErrorCode::ValidationArgumentsInvalid.code()),
                        )]),
                    )]),
                )]),
                "holds no `sentence`",
            ),
            (
                Value::object([(
                    "leader",
                    Value::object([("held", Value::Bool(true)), ("why", Value::Null)]),
                )]),
                "holds `why`",
            ),
        ] {
            let refused = super::watched_shell(&answered).expect_err("refused");
            assert!(refused.to_string().contains(said), "{said}: {refused}");
        }
    }

    /// The calls held for the person are the serials a watch lists under
    /// `confirmations`, in its order; none where it lists none; a list of
    /// another shape — no list, a serial that is no whole number or below
    /// zero, one written twice — refuses the whole answer; and a daemon
    /// reached anew holds none of the last one's.
    #[test]
    pub(crate) fn the_calls_held_are_the_serials_a_watch_lists() {
        let listing =
            |held: Value| Value::object([("shell", first_run()), ("confirmations", held)]);
        let serials =
            |listed: &[i64]| Value::Array(listed.iter().map(|one| Value::Integer(*one)).collect());
        assert_eq!(super::held_in(&listing(serials(&[9, 3]))), Ok(vec![9, 3]));
        assert_eq!(super::held_in(&as_watched(first_run())), Ok(Vec::new()));
        for refused in [
            Value::Integer(1),
            Value::Array(vec![Value::text("1")]),
            serials(&[-1]),
            serials(&[2, 2]),
        ] {
            let answered = listing(refused);
            assert!(super::held_in(&answered).is_err(), "{answered:?}");
            assert!(super::watched_shell(&answered).is_err(), "{answered:?}");
        }
        let mut mirror = Mirror::new();
        let held = Changed {
            revision: 1,
            state: Some(listing(serials(&[9, 3]))),
        };
        assert_eq!(mirror.watched(held.clone()), Ok(Moved::To(1)));
        assert_eq!(mirror.held(), [9, 3]);
        assert_eq!(mirror.shell(), Some(&read(&first_run())));
        assert_eq!(
            mirror.watched(changed(2, Some(first_run()))),
            Ok(Moved::To(2))
        );
        assert_eq!(mirror.held(), [0_u64; 0], "a watch listing none holds none");
        assert_eq!(mirror.watched(held), Ok(Moved::To(1)));
        mirror.reconnected();
        assert_eq!(
            mirror.held(),
            [0_u64; 0],
            "another daemon holds none of them"
        );
    }

    /// A watch that holds a state moves the mirror to it; one that holds none
    /// leaves it; one this build does not read leaves the state and the
    /// revision held before it, saying why.
    #[test]
    fn a_watch_moves_the_mirror_to_a_state_it_reads_and_to_nothing_else() {
        let mut mirror = Mirror::new();
        assert_eq!((mirror.revision(), mirror.shell()), (None, None));
        assert_eq!(
            mirror.watched(changed(4, Some(first_run()))),
            Ok(Moved::To(4))
        );
        assert_eq!(mirror.revision(), Some(4));
        assert_eq!(mirror.shell(), Some(&read(&first_run())));
        assert_eq!(mirror.watched(changed(4, None)), Ok(Moved::Unchanged));
        assert_eq!(mirror.revision(), Some(4));
        let unread = with(&varied(), &[], "alert", Value::Bool(true));
        let refused: Unread = mirror
            .watched(changed(5, Some(unread)))
            .expect_err("refused");
        assert!(
            refused
                .to_string()
                .contains("the state held before it is kept"),
            "{refused}"
        );
        assert_eq!(mirror.revision(), Some(4));
        assert_eq!(mirror.shell(), Some(&read(&first_run())));
        assert_eq!(mirror.watched(changed(6, Some(varied()))), Ok(Moved::To(6)));
        assert_eq!(mirror.shell(), Some(&read(&varied())));
    }

    /// Each fact is said as the arguments of the command that makes the same
    /// change, under the name a note says it by.
    #[test]
    fn each_fact_is_the_arguments_of_its_command() {
        let focus = Fact::Focus {
            seat: 1,
            on: Focus {
                window: 2,
                region: Region::Prompt,
            },
        };
        for (fact, name, arguments) in [
            (Fact::Draft("x".to_owned()), "draft", r#"{"text":"x"}"#),
            (focus, "focus", r#"{"region":"prompt","seat":1,"window":2}"#),
            (
                Fact::Hover {
                    seat: 3,
                    by: By::Keyboard,
                    target: Some("row".to_owned()),
                },
                "hover",
                r#"{"by":"keyboard","seat":3,"target":"row"}"#,
            ),
            (
                Fact::Hover {
                    seat: 3,
                    by: By::Pointer,
                    target: None,
                },
                "hover",
                r#"{"by":"pointer","seat":3}"#,
            ),
            (
                Fact::Scroll { page: 7, to: 900 },
                "scroll",
                r#"{"page":7,"to":900}"#,
            ),
            (
                Fact::Flow {
                    page: 7,
                    flow: super::Flow {
                        task: 2,
                        done: vec![1],
                        draft: vec![("label".to_owned(), "Ana".to_owned())],
                    },
                },
                "flow",
                r#"{"done":[1],"draft":[{"name":"label","text":"Ana"}],"page":7,"task":2}"#,
            ),
            (
                Fact::Size {
                    window: 2,
                    size: (640, 480),
                },
                "size",
                r#"{"height":480,"width":640,"window":2}"#,
            ),
            (
                Fact::Place {
                    window: 2,
                    at: (-12, 34),
                },
                "place",
                r#"{"window":2,"x":-12,"y":34}"#,
            ),
            (
                Fact::Away { seat: 1, window: 2 },
                "focus",
                r#"{"seat":1,"window":2}"#,
            ),
        ] {
            assert_eq!(fact.name(), name);
            assert_eq!(fact.arguments().to_canonical(), arguments, "{name}");
        }
    }

    /// A fact said is shown over the state at once, and the state's own
    /// value is shown where nothing was said.
    #[test]
    fn a_fact_said_is_shown_over_the_state_at_once() {
        let mut mirror = Mirror::new();
        assert_eq!(mirror.draft(), None);
        mirror.watched(changed(1, Some(varied()))).expect("read");
        assert_eq!(mirror.draft(), Some(";set"));
        assert_eq!(mirror.scroll(3), Some(120));
        assert_eq!(mirror.scroll(9), None);
        assert_eq!(mirror.hovered(2, By::Pointer), Some("pointed"));
        assert_eq!(mirror.hovered(2, By::Keyboard), Some("chosen"));
        let on = Focus {
            window: 1,
            region: Region::Prompt,
        };
        mirror.said(Fact::Draft("typed".to_owned()));
        mirror.said(Fact::Scroll { page: 3, to: 7 });
        mirror.said(Fact::Focus { seat: 2, on });
        mirror.said(Fact::Hover {
            seat: 2,
            by: By::Pointer,
            target: None,
        });
        assert_eq!(mirror.draft(), Some("typed"));
        assert_eq!(mirror.scroll(3), Some(7));
        assert_eq!(mirror.focus(2), Some(on));
        assert_eq!(
            mirror.hovered(2, By::Pointer),
            None,
            "said: nothing hovered"
        );
        assert_eq!(mirror.hovered(2, By::Keyboard), Some("chosen"), "not said");
        // **A keyboard said to have left a window is on nothing**, and a
        // focus said after it replaces it, as either replaces the other.
        mirror.said(Fact::Away { seat: 2, window: 1 });
        assert_eq!(mirror.focus(2), None, "said: on nothing");
        mirror.said(Fact::Focus { seat: 2, on });
        assert_eq!(mirror.focus(2), Some(on), "said again: on the prompt");
        mirror.said(Fact::Draft("typed more".to_owned()));
        assert_eq!(
            mirror.draft(),
            Some("typed more"),
            "the later said replaces"
        );
        // **A window's size and place**: the state's, each window its own,
        // until this window says another — a later one replacing it, as a
        // drag's last step replaces every step before it.
        assert_eq!(
            (mirror.size(1), mirror.place(1)),
            (Some((800, 600)), Some((-20, 40)))
        );
        assert_eq!((mirror.size(2), mirror.place(2)), (None, None));
        assert_eq!((mirror.size(9), mirror.place(9)), (None, None));
        for (width, x) in [(700, 5), (720, 6)] {
            mirror.said(Fact::Size {
                window: 1,
                size: (width, 500),
            });
            mirror.said(Fact::Place {
                window: 1,
                at: (x, 7),
            });
        }
        assert_eq!(
            (mirror.size(1), mirror.place(1)),
            (Some((720, 500)), Some((6, 7)))
        );
        assert_eq!((mirror.size(2), mirror.place(2)), (None, None));
    }

    /// How many times what the surfaces show has moved is read beside the
    /// state, a whole number above zero and nothing else, and forgotten with
    /// a daemon.
    #[test]
    fn what_the_surfaces_show_is_counted_beside_the_state() {
        let counted = |count: Value| Value::object([("shell", first_run()), ("surfaces", count)]);
        assert_eq!(super::surfaces_in(&counted(Value::Integer(3))), Ok(Some(3)));
        assert_eq!(
            super::surfaces_in(&Value::object([("shell", first_run())])),
            Ok(None)
        );
        assert_eq!(
            super::watched_shell(&counted(Value::Integer(3))),
            Ok(Some(read(&first_run())))
        );
        for refused in [
            Value::Integer(0),
            Value::Integer(-1),
            Value::text("3"),
            Value::Null,
        ] {
            let answered = counted(refused);
            assert!(super::surfaces_in(&answered).is_err(), "{answered:?}");
            assert!(super::watched_shell(&answered).is_err(), "{answered:?}");
        }
        let mut mirror = Mirror::new();
        assert_eq!(mirror.surfaces(), None);
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(counted(Value::Integer(4))),
            })
            .expect("read");
        assert_eq!(mirror.surfaces(), Some(4));
        mirror.watched(changed(1, None)).expect("unchanged");
        assert_eq!(mirror.surfaces(), Some(4), "a wait that moved nothing");
        mirror
            .watched(Changed {
                revision: 2,
                state: Some(counted(Value::Integer(1))),
            })
            .expect("read");
        assert_eq!(
            mirror.surfaces(),
            Some(1),
            "another count, not a larger one"
        );
        mirror.reconnected();
        assert_eq!(mirror.surfaces(), None, "another daemon counts its own");
    }

    /// How many units of work have closed is read beside the state, a whole
    /// number above zero and nothing else, and forgotten with a daemon.
    #[test]
    fn the_units_closed_are_counted_beside_the_state() {
        let counted = |count: Value| Value::object([("shell", first_run()), ("steps", count)]);
        assert_eq!(super::steps_in(&counted(Value::Integer(3))), Ok(Some(3)));
        assert_eq!(
            super::steps_in(&Value::object([("shell", first_run())])),
            Ok(None)
        );
        assert_eq!(
            super::watched_shell(&counted(Value::Integer(3))),
            Ok(Some(read(&first_run())))
        );
        for refused in [
            Value::Integer(0),
            Value::Integer(-1),
            Value::text("3"),
            Value::Null,
        ] {
            let answered = counted(refused);
            assert!(super::steps_in(&answered).is_err(), "{answered:?}");
            assert!(super::watched_shell(&answered).is_err(), "{answered:?}");
        }
        let mut mirror = Mirror::new();
        assert_eq!(mirror.steps(), None);
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(counted(Value::Integer(4))),
            })
            .expect("read");
        assert_eq!(mirror.steps(), Some(4));
        mirror.watched(changed(1, None)).expect("unchanged");
        assert_eq!(mirror.steps(), Some(4), "a wait that moved nothing");
        mirror
            .watched(Changed {
                revision: 2,
                state: Some(counted(Value::Integer(1))),
            })
            .expect("read");
        assert_eq!(mirror.steps(), Some(1), "another count, not a larger one");
        mirror.reconnected();
        assert_eq!(mirror.steps(), None, "another daemon counts its own");
    }

    /// One note tells one fact of each name, and none is told while a note
    /// is unanswered; a fact said waits for a note until one tells it, or
    /// until a daemon reached anew forgot it.
    #[test]
    fn one_note_tells_one_fact_of_each_name_and_one_note_is_in_flight() {
        let mut mirror = Mirror::new();
        assert!(mirror.to_tell().is_none(), "nothing said");
        assert!(!mirror.unsent(mirror.last_said()), "nothing waits");
        mirror.said(Fact::Draft("a".to_owned()));
        mirror.said(Fact::Scroll { page: 3, to: 1 });
        mirror.said(Fact::Scroll { page: 4, to: 2 });
        let all = mirror.last_said();
        assert_eq!(all, 3);
        assert!(mirror.unsent(all), "three facts wait for a note");
        assert!(!mirror.unsent(0), "none said before the first");
        let note = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            note.detail().to_canonical(),
            r#"{"draft":{"text":"a"},"scroll":{"page":3,"to":1}}"#
        );
        assert!(!mirror.unsent(all - 1), "the first two are in it");
        assert!(mirror.unsent(all), "the second scroll waits for the next");
        assert!(mirror.to_tell().is_none(), "a note is in flight");
        mirror.told(true);
        assert!(mirror.unsent(all), "until the next is sent");
        let note = mirror
            .to_tell()
            .expect("the second scroll")
            .expect("within its bound");
        assert_eq!(
            note.detail().to_canonical(),
            r#"{"scroll":{"page":4,"to":2}}"#
        );
        assert!(!mirror.unsent(all), "every fact is in a note");
        mirror.said(Fact::Draft("b".to_owned()));
        assert!(
            mirror.unsent(mirror.last_said()),
            "said while a note is in flight"
        );
        assert!(!mirror.unsent(all), "said after the third");
        mirror.reconnected();
        assert!(
            !mirror.unsent(mirror.last_said()),
            "forgotten with the daemon"
        );
    }

    /// A note tells the earliest fact said of each name first, and a fact
    /// said in place of one in no note yet keeps that one's place in the
    /// order; one said in place of a fact in flight is said anew.
    ///
    /// **Taken in the order of what they are about**, a fact said after one
    /// of its name went before it whenever it was about a page numbered
    /// lower, and one said again before every note kept the other out of
    /// each — so what was asked behind the earlier waited for as long as the
    /// later was said again.
    #[test]
    fn a_note_tells_the_earliest_fact_of_a_name_first() {
        let mut mirror = Mirror::new();
        mirror.said(Fact::Scroll { page: 4, to: 1 });
        let asked = mirror.last_said();
        mirror.said(Fact::Scroll { page: 3, to: 1 });
        mirror.said(Fact::Scroll { page: 4, to: 2 });
        assert_eq!(mirror.last_said(), asked + 1, "said in place of page 4's");
        assert!(mirror.unsent(asked), "its value is page 4's now");
        let note = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            note.detail().to_canonical(),
            r#"{"scroll":{"page":4,"to":2}}"#,
            "the earliest said first"
        );
        assert!(!mirror.unsent(asked), "in the note in flight");
        assert!(mirror.unsent(mirror.last_said()), "page 3's waits");
        mirror.said(Fact::Scroll { page: 4, to: 3 });
        assert_eq!(mirror.last_said(), asked + 2, "in place of one in flight");
        mirror.told(true);
        let note = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            note.detail().to_canonical(),
            r#"{"scroll":{"page":3,"to":1}}"#,
            "said before page 4's again"
        );
        mirror.told(true);
        let note = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            note.detail().to_canonical(),
            r#"{"scroll":{"page":4,"to":3}}"#
        );
    }

    /// A fact the daemon took is shown until a watch answers past the
    /// revision held when it took it; one in a note the daemon refused is
    /// taken back at once.
    #[test]
    fn a_fact_taken_retires_past_its_revision_and_one_refused_is_taken_back() {
        let mut mirror = Mirror::new();
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        mirror.said(Fact::Draft("taken".to_owned()));
        let _ = mirror.to_tell();
        mirror.told(true);
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        assert_eq!(
            mirror.draft(),
            Some("taken"),
            "the revision held when it was taken"
        );
        let later = with(
            &first_run(),
            &["prompt"],
            "draft",
            Value::text("someone else's"),
        );
        mirror.watched(changed(2, Some(later))).expect("read");
        assert_eq!(
            mirror.draft(),
            Some("someone else's"),
            "retired past its revision"
        );
        mirror.said(Fact::Draft("refused".to_owned()));
        let _ = mirror.to_tell();
        assert_eq!(mirror.draft(), Some("refused"), "shown while in flight");
        mirror.told(false);
        assert_eq!(mirror.draft(), Some("someone else's"), "taken back");
        mirror.said(Fact::Draft("said".to_owned()));
        mirror.watched(changed(9, Some(first_run()))).expect("read");
        assert_eq!(
            mirror.draft(),
            Some("said"),
            "a fact not told is not retired"
        );
    }

    /// A fact said while the note telling one about the same is in flight
    /// stays shown, and is told by the next note: the answer to the first
    /// takes nothing of it, so a state holding the first fact — the daemon's
    /// answer to that note — never shows in place of the later one, as a
    /// drag's earlier step would in place of its last.
    #[test]
    fn a_fact_said_while_its_note_flies_is_told_by_the_next_and_shown_meanwhile() {
        let mut mirror = Mirror::new();
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        let at = |x: i64| Fact::Place {
            window: 1,
            at: (x, 0),
        };
        mirror.said(at(80));
        let first = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            first.detail().to_canonical(),
            r#"{"place":{"window":1,"x":80,"y":0}}"#
        );
        mirror.said(at(110));
        assert!(mirror.to_tell().is_none(), "a note is in flight");
        assert_eq!(mirror.place(1), Some((110, 0)));
        mirror.told(true);
        let past = with(&first_run(), &["windows", "0"], "x", Value::Integer(80));
        let past = with(&past, &["windows", "0"], "y", Value::Integer(0));
        mirror.watched(changed(2, Some(past))).expect("read");
        assert_eq!(
            mirror.place(1),
            Some((110, 0)),
            "the answer to the first note retired the later fact"
        );
        let second = mirror.to_tell().expect("a note").expect("within its bound");
        assert_eq!(
            second.detail().to_canonical(),
            r#"{"place":{"window":1,"x":110,"y":0}}"#
        );
        mirror.said(at(120));
        mirror.told(false);
        assert_eq!(
            mirror.place(1),
            Some((120, 0)),
            "a refusal of a note takes back no fact said after it"
        );
    }

    /// A fact taken before the daemon answered any watch retires at the first
    /// state that arrives.
    #[test]
    fn a_fact_taken_before_any_state_retires_at_the_first() {
        let mut mirror = Mirror::new();
        mirror.said(Fact::Draft("early".to_owned()));
        let _ = mirror.to_tell();
        mirror.told(true);
        assert_eq!(mirror.draft(), Some("early"));
        mirror.watched(changed(1, Some(first_run()))).expect("read");
        assert_eq!(mirror.draft(), Some(""));
    }

    /// A connection made again forgets the revision and every fact said, and
    /// keeps the state to draw until the new daemon answers.
    #[test]
    fn a_connection_made_again_forgets_the_revision_and_the_facts() {
        let mut mirror = Mirror::new();
        mirror.watched(changed(5, Some(varied()))).expect("read");
        mirror.said(Fact::Draft("unheard".to_owned()));
        mirror.reconnected();
        assert_eq!(mirror.revision(), None);
        assert_eq!(mirror.draft(), Some(";set"));
        assert!(mirror.to_tell().is_none(), "nothing is left to tell");
        assert_eq!(mirror.shell(), Some(&read(&varied())));
    }

    /// A note past its bound is refused, and every fact in it taken back.
    #[test]
    fn a_note_past_its_bound_is_refused_and_its_facts_taken_back() {
        let mut mirror = Mirror::new();
        let long =
            "x".repeat(usize::try_from(nc_catalog::DAEMON.ipc_note_max_bytes).expect("a size"));
        mirror.said(Fact::Draft(long));
        assert!(mirror.to_tell().expect("a note").is_err());
        assert_eq!(mirror.draft(), None, "taken back");
        assert!(mirror.to_tell().is_none());
    }
}
