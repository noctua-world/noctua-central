//! The surfaces a plugin shows (`NOCTUA.md §11.6`, §12.20): the tree the
//! kernel kept for each, drawn by the design system's components and by
//! nothing of the window's own but layout utilities.
//!
//! **The kinds the kernel keeps, and nothing else** ([`Kind`]): a tree is
//! read strictly ([`View::read`]) — every node one of the closed set
//! `crates/nc-kernel/src/ui.rs` names, holding every key its kind must and no
//! key its kind does not, each of the shape the kernel judged it to, within
//! the kernel's count of nodes and depth — and a tree holding anything else
//! is refused whole, so the window never draws a kind the kernel does not
//! keep, nor a part of a tree it could not read. The set, and the words of
//! each closed choice, are the kernel's own table, which a test of this
//! module reads and holds this one to.
//!
//! | `node` | Drawn as |
//! |---|---|
//! | `column` | its children in a column, by layout utilities |
//! | `row` | its children in a row, wrapping where the row has no room, by layout utilities |
//! | `text` | `Paragraph`, quieter where its tone is `muted`, every line break kept |
//! | `heading` | `Heading`, at its level and that level's size |
//! | `button` | `Button`, disabled where the node says so |
//! | `toggle` | `Switch`, on where the node is checked |
//! | `input` | `Input`, or `NumberInput` for an integer and `Textarea` for several lines, with its value and its bound |
//! | `list` | `List`, an item for each of its nodes — or, holding none, its `empty` text, quieter |
//! | `image` | `Image`, its picture asked for by its blob's hash through the window's own protocol (`crate::assets::blob_of`) and its `alt` the words that stand in for it |
//! | `divider` | `Divider` |
//!
//! **Every text is the plugin's, and is drawn as text** (§11.6): what a
//! node says, and the surface's title, which names its region for a screen
//! reader, are escaped where they are rendered, so a text holding markup
//! shows that markup and is never read as any.
//!
//! **A control names its node, never what the node runs** ([`hook`]): a
//! `button` and a `toggle` are found by their surface and the JSON pointer
//! to their node in the tree, `<surface>#<pointer>` — the pointer a refusal
//! of the tree names the node by, `/` for its root — which no registered
//! command is spelled as, so the footer's and the drawer's closed sets read
//! it as nothing. What a node runs, and with which arguments, is read from
//! the tree the kernel kept, never from the window (`surfaces.activate`,
//! §11.6); the window keeps neither, and writes neither into the page.
//!
//! **Decided here, where `NOCTUA.md` is silent**: a heading's size is its
//! level's, so the levels read as an outline; an input's field is named
//! `<surface>-<name>` in the page, since the design system derives every id
//! of a field from its name, and two surfaces may name an input alike; a
//! toggle's two values are `true` and `false`, the words `checked` is
//! written in; and a surface of every kind — a panel, a document, an overlay
//! or a node placed in a 3D scene — draws its tree alike, since where a
//! surface is placed is the pages' and the layout modes'.
//!
//! A column's or a row's `gap` is a step of the design system's spacing
//! scale, by the utility its Tailwind bridge maps onto it — `small` its
//! second step, `medium` its fourth, `large` its eighth, and `none` no
//! utility at all — and a text's four tones are `Paragraph`'s four.
//!
//! **A surface is drawn where a page shows it** ([`TheWorkspace`], and the
//! drawer's content, `crate::drawer`): the page in front of the window's
//! workspace area, and the one in focus in the drawer, where it is a page of
//! the `surface` kind, its topic the surface it shows — read by
//! `surfaces.read` ([`answered`]) when it is first shown and again each time
//! the kernel says what the surfaces show moved (`crate::host`). **A press is
//! `surfaces.activate`** ([`activation`]): the page says the control it was
//! by its hook ([`hook_of`]) and the text of each field of its surface, and
//! the window asks the kernel to activate that node with the inputs it binds
//! — never the command it runs — so a refusal, the one for a tree an agent
//! rendered among them, is said on the info line as any command's is.
//!
//! **A picture is asked for, never handed over**: an `image` is the design
//! system's `Image` whose source is `blob/<hash>` under the document's root,
//! which the window answers by `surfaces.image.read` asked of the daemon as
//! the person — a blob only a tree the kernel keeps shows, of a closed set of
//! kinds and bounded — so the page names no address and no file, and a
//! picture refused or not on this machine is a broken picture its `alt`
//! stands in for (`crate::assets::Imaging`).

use std::collections::BTreeMap;

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::interface::Text;
use nc_catalog::{KERNEL, Locale};
use noctua_design::{
    Button, Divider, Heading, HeadingLevel, HeadingSize, Input, List, ListItem, NumberInput,
    Paragraph, ParagraphTone, Switch, Textarea,
};

/// Why a surface was not read: where in its tree, and what the window does
/// not read there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    /// Where, as a JSON pointer into the tree; empty for the surface itself.
    pub at: String,
    /// What is there.
    pub why: String,
}

impl core::fmt::Display for Unread {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        if self.at.is_empty() {
            write!(formatter, "the surface is not read: it {}", self.why)
        } else {
            write!(
                formatter,
                "the surface's tree is not read at `{}`: it {}",
                self.at, self.why
            )
        }
    }
}

impl core::error::Error for Unread {}

/// `why`, said of `at`.
fn unread<T>(at: &str, why: impl Into<String>) -> Result<T, Unread> {
    Err(Unread {
        at: at.to_owned(),
        why: why.into(),
    })
}

/// A kind of node a tree may hold: the kernel's closed set (`KINDS` in
/// `crates/nc-kernel/src/ui.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Its children, in a column.
    Column,
    /// Its children, in a row.
    Row,
    /// A text.
    Text,
    /// A heading.
    Heading,
    /// A button that runs a command.
    Button,
    /// A switch that runs a command.
    Toggle,
    /// A field a person types into.
    Input,
    /// A list of nodes.
    List,
    /// A picture, by its blob.
    Image,
    /// A rule between two parts.
    Divider,
}

impl Kind {
    /// Every one, in the kernel's order.
    pub const ALL: [Self; 10] = [
        Self::Column,
        Self::Row,
        Self::Text,
        Self::Heading,
        Self::Button,
        Self::Toggle,
        Self::Input,
        Self::List,
        Self::Image,
        Self::Divider,
    ];

    /// Its word, the node's `node`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Column => "column",
            Self::Row => "row",
            Self::Text => "text",
            Self::Heading => "heading",
            Self::Button => "button",
            Self::Toggle => "toggle",
            Self::Input => "input",
            Self::List => "list",
            Self::Image => "image",
            Self::Divider => "divider",
        }
    }

    /// The keys a node of it holds beside `node`, always.
    #[must_use]
    pub const fn holds(self) -> &'static [&'static str] {
        match self {
            Self::Column | Self::Row => &["children"],
            Self::Text => &["text"],
            Self::Heading => &["text", "level"],
            Self::Button => &["label", "command"],
            Self::Toggle => &["label", "checked", "command"],
            Self::Input => &["name", "label"],
            Self::List => &["items"],
            Self::Image => &["blob", "alt"],
            Self::Divider => &[],
        }
    }

    /// The keys a node of it may hold beside those.
    #[must_use]
    pub const fn may_hold(self) -> &'static [&'static str] {
        match self {
            Self::Column | Self::Row => &["gap"],
            Self::Text => &["tone"],
            Self::Button => &["args", "bind", "disabled"],
            Self::Toggle => &["args", "bind"],
            Self::Input => &["value", "kind", "max_length"],
            Self::List => &["empty"],
            Self::Heading | Self::Image | Self::Divider => &[],
        }
    }

    /// The kind whose word is `word`; none for any other.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

/// A key whose value is one of a closed set of words (`CHOICES` in
/// `crates/nc-kernel/src/ui.rs`).
pub trait Choice: Copy + 'static {
    /// The key.
    const KEY: &'static str;
    /// Every word it may be, in the kernel's order, each beside what it is
    /// read as.
    const WORDS: &'static [(&'static str, Self)];
    /// The value a node that leaves the key out holds.
    const UNSAID: Self;
}

/// How far apart a column's or a row's children are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gap {
    /// Touching.
    None,
    /// A little.
    Small,
    /// More.
    Medium,
    /// Most.
    Large,
}

impl Choice for Gap {
    const KEY: &'static str = "gap";
    const WORDS: &'static [(&'static str, Self)] = &[
        ("none", Self::None),
        ("small", Self::Small),
        ("medium", Self::Medium),
        ("large", Self::Large),
    ];
    const UNSAID: Self = Self::None;
}

/// How a text reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// As any text.
    Normal,
    /// Quieter, for text that supports the text around it.
    Muted,
    /// Saying something went wrong.
    Danger,
    /// Saying something went well.
    Success,
}

impl Choice for Tone {
    const KEY: &'static str = "tone";
    const WORDS: &'static [(&'static str, Self)] = &[
        ("normal", Self::Normal),
        ("muted", Self::Muted),
        ("danger", Self::Danger),
        ("success", Self::Success),
    ];
    const UNSAID: Self = Self::Normal;
}

/// What an input is typed as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// One line of text.
    Text,
    /// A whole number.
    Integer,
    /// Several lines of text.
    Multiline,
}

impl Choice for Field {
    const KEY: &'static str = "kind";
    const WORDS: &'static [(&'static str, Self)] = &[
        ("text", Self::Text),
        ("integer", Self::Integer),
        ("multiline", Self::Multiline),
    ];
    const UNSAID: Self = Self::Text;
}

/// One node of a surface's tree, as the window draws it: what it shows, and
/// for a control the pointer it is found by — never the command it runs,
/// nor that command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Node {
    /// Its children, in a column.
    Column {
        /// How far apart they are.
        gap: Gap,
        /// The children.
        children: Vec<Self>,
    },
    /// Its children, in a row.
    Row {
        /// How far apart they are.
        gap: Gap,
        /// The children.
        children: Vec<Self>,
    },
    /// A text.
    Text {
        /// What it says.
        text: String,
        /// How it reads.
        tone: Tone,
    },
    /// A heading.
    Heading {
        /// What it says.
        text: String,
        /// Its level, from 1 to 3.
        level: u8,
    },
    /// A button.
    Button {
        /// What it says.
        label: String,
        /// Whether it is disabled.
        disabled: bool,
        /// The inputs whose text its command is given.
        binds: Vec<String>,
        /// The pointer to its node.
        at: String,
    },
    /// A switch.
    Toggle {
        /// What it switches.
        label: String,
        /// Whether it is on.
        checked: bool,
        /// The inputs whose text its command is given.
        binds: Vec<String>,
        /// The pointer to its node.
        at: String,
    },
    /// A field a person types into.
    Input {
        /// Its name in the tree, which a control binds.
        name: String,
        /// What it asks for.
        label: String,
        /// What it holds before anything is typed.
        value: Option<String>,
        /// What it is typed as.
        field: Field,
        /// The most characters it takes.
        max_length: Option<u64>,
    },
    /// A list of nodes.
    List {
        /// Its items.
        items: Vec<Self>,
        /// What it says when it holds none.
        empty: Option<String>,
    },
    /// A picture.
    Image {
        /// The BLAKE3 hash of the blob it shows.
        blob: String,
        /// What it shows, in words.
        alt: String,
    },
    /// A rule.
    Divider,
}

/// What one surface shows: its identifier, its title and the tree the kernel
/// kept for it, none until one is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// Its identifier, as the kernel minted it.
    pub surface: String,
    /// Its title.
    pub title: String,
    /// Its tree.
    pub tree: Option<Node>,
}

impl View {
    /// The surface `surface`, titled `title`, showing `tree`, the tree as the
    /// kernel kept it.
    ///
    /// # Errors
    ///
    /// An [`Unread`] for an identifier the kernel does not mint —
    /// `surface-` and its number — and for a tree that holds a node of a kind
    /// outside [`Kind`], a key its kind does not hold, a key it must hold
    /// left out, a value of another shape than the kernel judges it to, or
    /// more nodes or more depth than the kernel lets a tree hold.
    pub fn read(surface: &str, title: &str, tree: Option<&Value>) -> Result<Self, Unread> {
        let number = surface.strip_prefix("surface-").unwrap_or_default();
        if number.is_empty()
            || number.len() > 20
            || !number.bytes().all(|byte| byte.is_ascii_digit())
        {
            return unread("", "is named as no surface the kernel opens");
        }
        let tree = match tree {
            Some(tree) => Some(Reading { nodes: 0 }.node(tree, "/", 1)?),
            None => None,
        };
        Ok(Self {
            surface: surface.to_owned(),
            title: title.to_owned(),
            tree,
        })
    }

    /// Whether its tree shows the picture of the blob `hash`: an `image`
    /// node naming it, at any depth.
    #[must_use]
    pub fn pictures(&self, hash: &str) -> bool {
        /// Whether `node`, or a node it holds, is an `image` of `hash`.
        fn holds(node: &Node, hash: &str) -> bool {
            match node {
                Node::Image { blob, .. } => blob == hash,
                Node::Column { children, .. } | Node::Row { children, .. } => {
                    children.iter().any(|child| holds(child, hash))
                }
                Node::List { items, .. } => items.iter().any(|item| holds(item, hash)),
                Node::Text { .. }
                | Node::Heading { .. }
                | Node::Button { .. }
                | Node::Toggle { .. }
                | Node::Input { .. }
                | Node::Divider => false,
            }
        }
        self.tree.as_ref().is_some_and(|tree| holds(tree, hash))
    }
}

/// The pointer to the node `at` of the list `key` of the node `parent`.
fn under(parent: &str, key: &str, at: usize) -> String {
    let parent = if parent == "/" { "" } else { parent };
    format!("{parent}/{key}/{at}")
}

/// What a control of `surface` at `at` is found by in the page.
#[must_use]
pub fn hook(surface: &str, at: &str) -> String {
    format!("{surface}#{at}")
}

/// The most characters the pointer to a node is written in: the kernel's own
/// bound on the one `surfaces.activate` names (`NODE_CHARS` in
/// `crates/nc-kernel/src/ui.rs`), which a test holds this to.
pub const POINTER_CHARS: usize = 512;

/// Whether `surface` is an identifier the kernel mints for a surface:
/// `surface-` and a number of at most twenty digits.
fn is_a_surface(surface: &str) -> bool {
    surface.strip_prefix("surface-").is_some_and(|number| {
        !number.is_empty() && number.len() <= 20 && number.bytes().all(|byte| byte.is_ascii_digit())
    })
}

/// Whether `at` is a pointer this window writes to a node: `/` for the root,
/// or each list a node holds its nodes in — `children` or `items` — and an
/// index into it, written as JSON's pointer writes one, with no leading zero.
fn is_a_pointer(at: &str) -> bool {
    if at == "/" {
        return true;
    }
    if at.len() > POINTER_CHARS {
        return false;
    }
    let Some(rest) = at.strip_prefix('/') else {
        return false;
    };
    let segments: Vec<&str> = rest.split('/').collect();
    segments.len().is_multiple_of(2)
        && segments.chunks(2).all(|pair| {
            let (list, index) = (pair[0], pair[1]);
            matches!(list, "children" | "items")
                && !index.is_empty()
                && index.bytes().all(|byte| byte.is_ascii_digit())
                && (index == "0" || !index.starts_with('0'))
        })
}

/// The surface and the pointer to the node the page names a control by,
/// where `word` is one [`hook`] writes; nothing for any other word — a
/// command's name among them, since no hook is spelled as one.
#[must_use]
pub fn hook_of(word: &str) -> Option<(String, String)> {
    let (surface, at) = word.split_once('#')?;
    (is_a_surface(surface) && is_a_pointer(at)).then(|| (surface.to_owned(), at.to_owned()))
}

/// The control of `node` at `at` and every node beneath it: its disabled
/// flag and the inputs it binds — a `button`, or a `toggle`, which nothing
/// disables.
fn control_at<'a>(node: &'a Node, at: &str) -> Option<(bool, &'a [String])> {
    match node {
        Node::Button {
            disabled,
            binds,
            at: here,
            ..
        } if here == at => Some((*disabled, binds)),
        Node::Toggle {
            binds, at: here, ..
        } if here == at => Some((false, binds)),
        Node::Column { children, .. } | Node::Row { children, .. } => {
            children.iter().find_map(|child| control_at(child, at))
        }
        Node::List { items, .. } => items.iter().find_map(|item| control_at(item, at)),
        _ => None,
    }
}

/// What a press of the control at `node` of the surface `view` draws asks of
/// `surfaces.activate`, the page's fields of that surface holding `typed` —
/// each field by its input's name and the text it holds: the surface, the
/// node, and the text of each input the node binds, in the order it binds
/// them; nothing where `view` draws no control at `node`, or a button
/// disabled, which a person cannot press.
///
/// **What the node runs is never sent, nor read here**: the kernel reads its
/// command and its arguments from the tree it kept (`NOCTUA.md §11.6`), and
/// refuses one an agent's call tree rendered, which the window says on its
/// info line as any refusal. An input the node does not bind is left out, as
/// the kernel would refuse it.
#[must_use]
pub fn activation(view: &View, node: &str, typed: &[(String, String)]) -> Option<Value> {
    let (disabled, binds) = control_at(view.tree.as_ref()?, node)?;
    if disabled {
        return None;
    }
    let inputs = binds
        .iter()
        .filter_map(|bind| {
            typed
                .iter()
                .find(|(name, _)| name == bind)
                .map(|(name, text)| {
                    Value::object([
                        ("name", Value::text(name.as_str())),
                        ("value", Value::text(text.as_str())),
                    ])
                })
        })
        .collect();
    Some(Value::object([
        ("surface", Value::text(view.surface.as_str())),
        ("node", Value::text(node)),
        ("inputs", Value::Array(inputs)),
    ]))
}

/// The surface `id` as `surfaces.read` answered it, `answer`: its title and
/// the tree the kernel kept, read as [`View::read`] reads one; nothing for an
/// answer naming another surface, or of another shape, or a tree the window
/// does not read.
#[must_use]
pub fn answered(id: &str, answer: &Value) -> Option<View> {
    let Value::Object(fields) = answer else {
        return None;
    };
    if fields.get("id") != Some(&Value::text(id)) {
        return None;
    }
    let Some(Value::Text(title)) = fields.get("title") else {
        return None;
    };
    let tree = match fields.get("tree") {
        Some(Value::Null) | None => None,
        Some(tree) => Some(tree),
    };
    View::read(id, title, tree).ok()
}

/// The workspace area's region: its own id, which the page's script finds it
/// by.
pub const WORKSPACE: &str = "noctua-workspace";

/// The workspace area's markup, holding the surface of `shown` where the page
/// in front of the window's workspace area is a surface the window read, or
/// `page` where it is a settings, a help or a dev page, and named in its
/// locale, the page in front `front`: its region, whole.
#[must_use]
pub fn workspace_markup(
    shown: Option<(&View, Locale)>,
    page: Option<(&crate::pages::View, Locale)>,
    front: Option<u64>,
) -> String {
    dioxus_ssr::render_element(rsx! {
        TheWorkspace {
            shown: shown.map(|(view, locale)| (view.clone(), locale)),
            page: page.map(|(view, locale)| (view.clone(), locale)),
            front,
        }
    })
}

/// The workspace area, beside the sidebar and above the footer: the surface
/// the page in front of it shows, where it is one, the settings, help or dev
/// page in front of it (`crate::pages`), where it is one of those, and
/// nothing otherwise.
///
/// **A surface or a page it holds is a stop of the keyboard**, since the area scrolls
/// what is taller than it and the system's webview gives a box that scrolls
/// no stop of its own, so a keyboard alone reaches all of it (§12.19) — **a
/// region named by the interface's own text for it**, in the window's locale,
/// so a screen reader says what the stop it reaches is, as it does of the
/// expanded info line's box and the drawer's content; an area that holds
/// nothing is no stop and no region, and the keyboard given up to it is on
/// nothing in the page.
///
/// **And it says which page it scrolls** (`data-noctua-scrolls`), the page in
/// front, `front`, while it holds one, so the page's script says how far it
/// settled and scrolls it where the state holds it (`crate::page::SCRIPT`,
/// as `NOCTUA.md §12.1` says).
#[component]
pub fn TheWorkspace(
    shown: Option<(View, Locale)>,
    page: Option<(crate::pages::View, Locale)>,
    #[props(default)] front: Option<u64>,
) -> Element {
    let locale = shown
        .as_ref()
        .map(|(_, locale)| *locale)
        .or_else(|| page.as_ref().map(|(_, locale)| *locale));
    let (stop, region, named) = locale.map_or((None, None, None), |locale| {
        (
            Some("0"),
            Some("region"),
            Some(crate::text::said(Text::PartWorkspace, locale)),
        )
    });
    let scrolls = front
        .filter(|_| locale.is_some())
        .map(|front| front.to_string());
    rsx! {
        div { id: WORKSPACE, class: "flex-1 overflow-y-auto", tabindex: stop, role: region,
            "aria-label": named, "data-noctua-scrolls": scrolls,
            if let Some((view, _)) = shown {
                TheSurface { view }
            } else if let Some((view, _)) = page {
                crate::pages::ThePage { view }
            }
        }
    }
}

/// One read of a tree: how many nodes it has met.
struct Reading {
    nodes: u32,
}

/// A node's keys and values.
type Fields = BTreeMap<String, Value>;

impl Reading {
    /// The node `value` at `at`, `depth` nodes deep, and every node beneath
    /// it.
    fn node(&mut self, value: &Value, at: &str, depth: u32) -> Result<Node, Unread> {
        let Value::Object(fields) = value else {
            return unread(at, "is not a node: an object holding `node`");
        };
        self.nodes = self.nodes.saturating_add(1);
        if self.nodes > KERNEL.ui_tree_nodes {
            return unread(at, "is a node past the most a tree holds");
        }
        if depth > KERNEL.ui_tree_depth {
            return unread(at, "nests deeper than a tree may");
        }
        let Some(kind) = (match fields.get("node") {
            Some(Value::Text(word)) => Kind::of(word),
            _ => None,
        }) else {
            return unread(at, "names no kind of node the kernel keeps");
        };
        for key in fields.keys() {
            if key != "node"
                && !kind.holds().contains(&key.as_str())
                && !kind.may_hold().contains(&key.as_str())
            {
                return unread(at, format!("holds a key a `{}` does not", kind.word()));
            }
        }
        if let Some(key) = kind.holds().iter().find(|key| !fields.contains_key(**key)) {
            return unread(at, format!("is a `{}` without its `{key}`", kind.word()));
        }
        Ok(match kind {
            Kind::Column => Node::Column {
                gap: choice(fields, at)?,
                children: self.nodes_of(fields, "children", at, depth)?,
            },
            Kind::Row => Node::Row {
                gap: choice(fields, at)?,
                children: self.nodes_of(fields, "children", at, depth)?,
            },
            Kind::Text => Node::Text {
                text: text(fields, "text", at)?,
                tone: choice(fields, at)?,
            },
            Kind::Heading => Node::Heading {
                text: text(fields, "text", at)?,
                level: level(fields, at)?,
            },
            Kind::Button => {
                commanded(fields, at)?;
                Node::Button {
                    label: text(fields, "label", at)?,
                    disabled: flag(fields, "disabled", at)?,
                    binds: binds(fields, at)?,
                    at: at.to_owned(),
                }
            }
            Kind::Toggle => {
                commanded(fields, at)?;
                Node::Toggle {
                    label: text(fields, "label", at)?,
                    checked: flag(fields, "checked", at)?,
                    binds: binds(fields, at)?,
                    at: at.to_owned(),
                }
            }
            Kind::Input => Node::Input {
                name: named(fields, at)?,
                label: text(fields, "label", at)?,
                value: maybe_text(fields, "value", at)?,
                field: choice(fields, at)?,
                max_length: max_length(fields, at)?,
            },
            Kind::List => Node::List {
                items: self.nodes_of(fields, "items", at, depth)?,
                empty: maybe_text(fields, "empty", at)?,
            },
            Kind::Image => Node::Image {
                blob: blob(fields, at)?,
                alt: text(fields, "alt", at)?,
            },
            Kind::Divider => Node::Divider,
        })
    }

    /// The nodes the list `key` of the node `fields` at `at` holds, each a
    /// node deeper.
    fn nodes_of(
        &mut self,
        fields: &Fields,
        key: &str,
        at: &str,
        depth: u32,
    ) -> Result<Vec<Node>, Unread> {
        let Some(Value::Array(nodes)) = fields.get(key) else {
            return unread(at, format!("holds a `{key}` that is not a list of nodes"));
        };
        nodes
            .iter()
            .enumerate()
            .map(|(index, node)| self.node(node, &under(at, key, index), depth.saturating_add(1)))
            .collect()
    }
}

/// The level of the heading `fields` at `at`: 1, 2 or 3.
fn level(fields: &Fields, at: &str) -> Result<u8, Unread> {
    match fields.get("level") {
        Some(Value::Integer(level @ 1..=3)) => Ok(u8::try_from(*level).unwrap_or(1)),
        _ => unread(at, "holds a `level` that is not 1, 2 or 3"),
    }
}

/// The most characters the input `fields` at `at` takes, where it says: at
/// least one, and at most the bytes a text holds.
fn max_length(fields: &Fields, at: &str) -> Result<Option<u64>, Unread> {
    match fields.get("max_length") {
        None => Ok(None),
        Some(Value::Integer(most))
            if u64::try_from(*most)
                .is_ok_and(|most| (1..=KERNEL.ui_text_bytes).contains(&most)) =>
        {
            Ok(u64::try_from(*most).ok())
        }
        Some(_) => unread(at, "holds a `max_length` past what a text holds"),
    }
}

/// The blob the image `fields` at `at` shows: a BLAKE3 hash, in 64 lower-case
/// hexadecimal digits.
fn blob(fields: &Fields, at: &str) -> Result<String, Unread> {
    match fields.get("blob") {
        Some(Value::Text(hash))
            if hash.len() == 64
                && hash
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) =>
        {
            Ok(hash.clone())
        }
        _ => unread(at, "holds a `blob` that is no BLAKE3 hash"),
    }
}

/// The text `key` of the node `fields` at `at`, which it holds.
fn text(fields: &Fields, key: &str, at: &str) -> Result<String, Unread> {
    maybe_text(fields, key, at)?.map_or_else(|| unread(at, format!("is without its `{key}`")), Ok)
}

/// The text `key` of the node `fields` at `at`, where it holds one.
fn maybe_text(fields: &Fields, key: &str, at: &str) -> Result<Option<String>, Unread> {
    match fields.get(key) {
        None => Ok(None),
        Some(Value::Text(text)) => Ok(Some(text.clone())),
        Some(_) => unread(at, format!("holds a `{key}` that is not text")),
    }
}

/// The flag `key` of the node `fields` at `at`: false where it holds none.
fn flag(fields: &Fields, key: &str, at: &str) -> Result<bool, Unread> {
    match fields.get(key) {
        None => Ok(false),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(_) => unread(
            at,
            format!("holds a `{key}` that is neither true nor false"),
        ),
    }
}

/// The word of the choice `T` the node `fields` at `at` holds, or the one a
/// node that leaves it out holds.
fn choice<T: Choice>(fields: &Fields, at: &str) -> Result<T, Unread> {
    match fields.get(T::KEY) {
        None => Ok(T::UNSAID),
        Some(Value::Text(word)) => T::WORDS
            .iter()
            .find(|(written, _)| written == word)
            .map(|(_, choice)| *choice)
            .map_or_else(
                || unread(at, format!("holds a `{}` of no word it may be", T::KEY)),
                Ok,
            ),
        Some(_) => unread(at, format!("holds a `{}` that is not a word", T::KEY)),
    }
}

/// Holds the node `fields` at `at` to what an interaction is: a command named
/// as text and its arguments as an object, neither of which the window keeps.
fn commanded(fields: &Fields, at: &str) -> Result<(), Unread> {
    if !matches!(fields.get("command"), Some(Value::Text(_))) {
        return unread(at, "names its `command` as something other than text");
    }
    if !matches!(fields.get("args"), None | Some(Value::Object(_))) {
        return unread(at, "holds `args` that are not an object");
    }
    Ok(())
}

/// The inputs the node `fields` at `at` binds.
fn binds(fields: &Fields, at: &str) -> Result<Vec<String>, Unread> {
    match fields.get("bind") {
        None => Ok(Vec::new()),
        Some(Value::Array(names)) => names
            .iter()
            .map(|name| match name {
                Value::Text(name) if is_a_name(name) => Ok(name.clone()),
                _ => unread(at, "binds something that is not an input's name"),
            })
            .collect(),
        Some(_) => unread(at, "holds a `bind` that is not a list"),
    }
}

/// The name of the input `fields` at `at`.
fn named(fields: &Fields, at: &str) -> Result<String, Unread> {
    match fields.get("name") {
        Some(Value::Text(name)) if is_a_name(name) => Ok(name.clone()),
        _ => unread(
            at,
            "is named as no input is: a lower-case word, `_` allowed",
        ),
    }
}

/// Whether `name` is an input's name as the kernel holds one: a lower-case
/// letter, then letters, digits and `_`, at most 64 bytes.
pub(crate) fn is_a_name(name: &str) -> bool {
    name.len() <= 64
        && name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|rest| rest.is_ascii_lowercase() || rest.is_ascii_digit() || rest == '_')
}

/// The surface's markup for `view`: its region, whole.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        TheSurface { view: view.clone() }
    })
}

/// A surface: a region named by its title, holding its tree.
#[component]
pub fn TheSurface(view: View) -> Element {
    let View {
        surface,
        title,
        tree,
    } = view;
    rsx! {
        section { id: "noctua-{surface}", "aria-label": "{title}", class: "flex flex-col",
            if let Some(node) = tree {
                Drawn { node, surface: surface.clone() }
            }
        }
    }
}

/// The design system's tone for a text of `tone`: `Paragraph`'s own of the
/// same name, and its default for `normal`.
const fn tone_of(tone: Tone) -> ParagraphTone {
    match tone {
        Tone::Normal => ParagraphTone::Default,
        Tone::Muted => ParagraphTone::Muted,
        Tone::Danger => ParagraphTone::Danger,
        Tone::Success => ParagraphTone::Success,
    }
}

/// The size a heading of `level` is drawn at: its level's.
const fn size_of(level: u8) -> HeadingSize {
    match level {
        1 => HeadingSize::H1,
        2 => HeadingSize::H2,
        _ => HeadingSize::H3,
    }
}

/// One node of `surface`'s tree, and every node beneath it.
#[component]
fn Drawn(node: Node, surface: String) -> Element {
    match node {
        Node::Column { gap, children } => {
            let children = rsx! {
                for child in children {
                    Drawn { node: child, surface: surface.clone() }
                }
            };
            // A class is a literal where it is written, so each gap is a
            // box of its own (`cargo xtask build --sheet`).
            match gap {
                Gap::None => rsx! {
                    div { class: "flex flex-col", {children} }
                },
                Gap::Small => rsx! {
                    div { class: "flex flex-col gap-2", {children} }
                },
                Gap::Medium => rsx! {
                    div { class: "flex flex-col gap-4", {children} }
                },
                Gap::Large => rsx! {
                    div { class: "flex flex-col gap-8", {children} }
                },
            }
        }
        Node::Row { gap, children } => {
            let children = rsx! {
                for child in children {
                    Drawn { node: child, surface: surface.clone() }
                }
            };
            match gap {
                Gap::None => rsx! {
                    div { class: "flex flex-row flex-wrap", {children} }
                },
                Gap::Small => rsx! {
                    div { class: "flex flex-row flex-wrap gap-2", {children} }
                },
                Gap::Medium => rsx! {
                    div { class: "flex flex-row flex-wrap gap-4", {children} }
                },
                Gap::Large => rsx! {
                    div { class: "flex flex-row flex-wrap gap-8", {children} }
                },
            }
        }
        Node::Text { text, tone } => {
            let lines: Vec<(bool, String)> = text
                .split('\n')
                .enumerate()
                .map(|(index, line)| (index > 0, line.to_owned()))
                .collect();
            rsx! {
                Paragraph { tone: tone_of(tone),
                    for (broken, line) in lines {
                        if broken {
                            br {}
                        }
                        "{line}"
                    }
                }
            }
        }
        Node::Heading { text, level } => rsx! {
            Heading {
                level: HeadingLevel::ALL
                    .get(usize::from(level).saturating_sub(1))
                    .copied()
                    .unwrap_or_default(),
                size: size_of(level),
                "{text}"
            }
        },
        Node::Button {
            label,
            disabled,
            at,
            ..
        } => rsx! {
            Button { label, disabled, action: hook(&surface, &at) }
        },
        Node::Toggle {
            label, checked, at, ..
        } => rsx! {
            Switch { name: hook(&surface, &at), label, on: "true", off: "false", checked }
        },
        Node::Input {
            name,
            label,
            value,
            field,
            max_length,
        } => {
            let name = format!("{surface}-{name}");
            let maxlength = max_length.map(|most| most.to_string());
            match field {
                Field::Text => rsx! {
                    Input { name, label, value, maxlength }
                },
                Field::Integer => rsx! {
                    NumberInput { name, label, value, maxlength }
                },
                Field::Multiline => rsx! {
                    Textarea { name, label, value, maxlength }
                },
            }
        }
        Node::List { items, empty } => {
            if items.is_empty() {
                rsx! {
                    if let Some(empty) = empty {
                        Paragraph { tone: ParagraphTone::Muted, "{empty}" }
                    }
                }
            } else {
                rsx! {
                    List {
                        for item in items {
                            ListItem {
                                Drawn { node: item, surface: surface.clone() }
                            }
                        }
                    }
                }
            }
        }
        Node::Image { blob, alt } => rsx! {
            noctua_design::Image {
                src: format!("{}{blob}", crate::assets::BLOB),
                alt,
                fit: noctua_design::ImageFit::Contain,
                loading: noctua_design::ImageLoading::Eager,
            }
        },
        Node::Divider => rsx! {
            Divider {}
        },
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_canon::Value;
    use nc_catalog::KERNEL;

    use super::{Choice, Field, Gap, Kind, Node, Tone, View, hook, markup};

    /// The kernel's module of surfaces, whose tables the window is held to.
    const KERNEL_UI: &str = include_str!("../../../crates/nc-kernel/src/ui.rs");

    /// The kernel's suite whose plugin renders a tree through
    /// `reference.ui.show`.
    const KERNEL_SUITE: &str =
        include_str!("../../../crates/nc-kernel/tests/the_rest_of_the_world.rs");

    /// The tree `reference.ui.show` renders and the kernel keeps in its own
    /// suite (`a_ui_interaction_naming_an_unregistered_command_is_refused`):
    /// an input and a button binding it.
    pub(crate) const SHOWN: &str = r#"{"children":[{"label":"Text","name":"text","node":"input"},{"args":{"note":"photo"},"bind":["text"],"command":"reference.note.put","label":"Save","node":"button"}],"node":"column"}"#;

    /// The tree of every kind the kernel keeps in its own unit test
    /// (`every_kind_of_node_is_kept_as_its_canonical_text`), read from it.
    fn every() -> Value {
        let (_, after) = KERNEL_UI
            .split_once("fn every_kind_of_node_is_kept_as_its_canonical_text() {")
            .expect("the kernel keeps a tree of every kind");
        let (_, tree) = after.split_once("let tree = r#\"").expect("its tree");
        let (tree, _) = tree.split_once("\"#;").expect("its tree, closed");
        nc_canon::parse(&tree.replace('\n', "")).expect("a tree the kernel keeps")
    }

    /// The text of the kernel's table `name`, between its `= [` and its `];`,
    /// with every space taken out.
    fn table(name: &str) -> String {
        let (_, after) = KERNEL_UI
            .split_once(&format!("const {name}:"))
            .unwrap_or_else(|| panic!("the kernel declares {name}"));
        let (_, body) = after.split_once("= [").expect("a table");
        let (body, _) = body.split_once("];").expect("a table, closed");
        body.chars()
            .filter(|character| !character.is_whitespace())
            .collect()
    }

    /// Every string literal of `text`, in order.
    fn literals(text: &str) -> Vec<String> {
        text.split('"')
            .skip(1)
            .step_by(2)
            .map(str::to_owned)
            .collect()
    }

    /// Each row of a table of tuples, written without spaces, split at the
    /// `,&[` that opens each list it holds.
    fn rows(body: &str) -> Vec<Vec<Vec<String>>> {
        body.trim_start_matches('(')
            .trim_end_matches(',')
            .trim_end_matches(')')
            .split("),(")
            .map(|row| row.split(",&[").map(literals).collect())
            .collect()
    }

    /// The surface `surface-1`, titled `Notes`, showing `tree`, read.
    fn shown(tree: &str) -> View {
        View::read(
            "surface-1",
            "Notes",
            Some(&nc_canon::parse(tree).expect("a tree")),
        )
        .expect("a tree the window reads")
    }

    /// Why `tree` is not read, as `surface-1` showing it.
    fn refused(tree: &str) -> String {
        View::read(
            "surface-1",
            "Notes",
            Some(&nc_canon::parse(tree).expect("canonical JSON")),
        )
        .expect_err(tree)
        .to_string()
    }

    /// The value of every `name="…"` in `written`, in order.
    fn values<'a>(written: &'a str, name: &str) -> Vec<&'a str> {
        written
            .split(&format!(" {name}=\""))
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(value, _)| value))
            .collect()
    }

    /// Every kind of node of `node`'s tree, each once, in the order met.
    fn kinds(node: &Node, met: &mut Vec<Kind>) {
        let (kind, below) = match node {
            Node::Column { children, .. } => (Kind::Column, children.as_slice()),
            Node::Row { children, .. } => (Kind::Row, children.as_slice()),
            Node::Text { .. } => (Kind::Text, &[][..]),
            Node::Heading { .. } => (Kind::Heading, &[][..]),
            Node::Button { .. } => (Kind::Button, &[][..]),
            Node::Toggle { .. } => (Kind::Toggle, &[][..]),
            Node::Input { .. } => (Kind::Input, &[][..]),
            Node::List { items, .. } => (Kind::List, items.as_slice()),
            Node::Image { .. } => (Kind::Image, &[][..]),
            Node::Divider => (Kind::Divider, &[][..]),
        };
        if !met.contains(&kind) {
            met.push(kind);
        }
        for child in below {
            kinds(child, met);
        }
    }

    /// The key of the choice `T` and its words, in order.
    fn words<T: Choice>() -> (String, Vec<String>) {
        (
            T::KEY.to_owned(),
            T::WORDS
                .iter()
                .map(|(written, _)| (*written).to_owned())
                .collect(),
        )
    }

    /// The window's kinds are the kernel's — each word, the keys it holds
    /// and the keys it may hold, in the kernel's order — and the words of
    /// each closed choice are the kernel's, read from `KINDS` and `CHOICES`
    /// in `crates/nc-kernel/src/ui.rs`, so a kind or a word the kernel
    /// comes to keep fails here until the window draws it.
    #[test]
    fn every_kind_the_kernel_keeps_is_one_the_window_draws() {
        let kernels: Vec<(String, Vec<String>, Vec<String>)> = rows(&table("KINDS"))
            .into_iter()
            .map(|row| {
                let [word, holds, may_hold] =
                    <[Vec<String>; 3]>::try_from(row).expect("three parts");
                (word.concat(), holds, may_hold)
            })
            .collect();
        let windows: Vec<(String, Vec<String>, Vec<String>)> = Kind::ALL
            .iter()
            .map(|kind| {
                let owned = |keys: &[&str]| keys.iter().map(|key| (*key).to_owned()).collect();
                (
                    kind.word().to_owned(),
                    owned(kind.holds()),
                    owned(kind.may_hold()),
                )
            })
            .collect();
        assert_eq!(windows, kernels);
        assert_eq!(kernels.len(), 10, "{kernels:?}");
        for kind in Kind::ALL {
            assert_eq!(Kind::of(kind.word()), Some(kind));
        }
        assert_eq!(Kind::of("script"), None);
        let kernels: Vec<(String, Vec<String>)> = rows(&table("CHOICES"))
            .into_iter()
            .map(|row| {
                let [key, words] = <[Vec<String>; 2]>::try_from(row).expect("two parts");
                (key.concat(), words)
            })
            .collect();
        assert_eq!(
            vec![words::<Gap>(), words::<Tone>(), words::<Field>()],
            kernels
        );
        assert_eq!(
            (Gap::UNSAID, Tone::UNSAID, Field::UNSAID),
            (Gap::None, Tone::Normal, Field::Text),
            "the first word of each, as a node that leaves it out is drawn"
        );
    }

    /// The trees drawn here are the kernel's own: the one its suite renders
    /// through `reference.ui.show` and keeps, and the one of every kind its
    /// unit test keeps.
    #[test]
    fn the_trees_drawn_here_are_the_ones_the_kernels_suites_keep() {
        assert!(
            KERNEL_SUITE.contains(&format!("let valid = r#\"{SHOWN}\"#;")),
            "the kernel's suite renders {SHOWN} through `reference.ui.show`"
        );
        assert!(KERNEL_SUITE.contains("fixture.ana(\"reference.ui.show\", &into(valid))"));
        let mut met = Vec::new();
        kinds(
            View::read("surface-1", "Notes", Some(&every()))
                .expect("read")
                .tree
                .as_ref()
                .expect("a tree"),
            &mut met,
        );
        met.sort_by_key(|kind| Kind::ALL.iter().position(|each| each == kind));
        assert_eq!(met, Kind::ALL, "the tree holds every kind");
    }

    /// The tree `reference.ui.show` renders is drawn as a column holding the
    /// design system's `Input`, named by its surface and its name, and its
    /// `Button`, found by its node.
    #[test]
    fn the_tree_reference_ui_show_renders_is_its_input_and_its_button() {
        let view = shown(SHOWN);
        assert_eq!(
            view.tree,
            Some(Node::Column {
                gap: Gap::None,
                children: vec![
                    Node::Input {
                        name: "text".to_owned(),
                        label: "Text".to_owned(),
                        value: None,
                        field: Field::Text,
                        max_length: None,
                    },
                    Node::Button {
                        label: "Save".to_owned(),
                        disabled: false,
                        binds: vec!["text".to_owned()],
                        at: "/children/1".to_owned(),
                    },
                ],
            })
        );
        let written = markup(&view);
        assert!(
            written.starts_with(
                "<section id=\"noctua-surface-1\" aria-label=\"Notes\" class=\"flex flex-col\">\
                 <div class=\"flex flex-col\">"
            ),
            "{written}"
        );
        assert_eq!(
            values(&written, "data-nd-input"),
            ["surface-1-text"],
            "{written}"
        );
        assert!(
            written.contains("id=\"nd-input-surface-1-text\""),
            "{written}"
        );
        assert!(written.contains(">Text</label>"), "{written}");
        assert_eq!(
            values(&written, "data-nd-action"),
            ["surface-1#/children/1"]
        );
        assert!(written.contains(">Save</span>"), "{written}");
    }

    /// Every kind is drawn by the design system's component for it: the
    /// tree of every kind the kernel keeps holds each one's root.
    #[test]
    fn every_kind_is_drawn_by_a_design_component() {
        let written = markup(&View::read("surface-1", "Notes", Some(&every())).expect("read"));
        for (root, count) in [
            ("<div class=\"flex flex-col gap-2\"", 1),
            ("<div class=\"flex flex-row flex-wrap\"", 1),
            ("<h1 class=\"nd-heading\" data-nd-size=\"h1\"", 1),
            ("<h3 class=\"nd-heading\" data-nd-size=\"h3\"", 1),
            (
                "<p class=\"nd-paragraph\" data-nd-size=\"body\" data-nd-tone=\"muted\">one<br/>two</p>",
                1,
            ),
            ("<hr class=\"nd-divider\"", 1),
            ("<div class=\"nd-number-input\" ", 1),
            ("<button class=\"nd-button\"", 1),
            ("<button class=\"nd-switch\"", 1),
            (">Nothing yet</p>", 1),
            ("<img class=\"nd-image nd-image-media\"", 1),
            ("alt=\"A picture\"", 1),
        ] {
            assert_eq!(written.matches(root).count(), count, "{root} in {written}");
        }
        assert!(written.contains("aria-checked=\"false\""), "{written}");
        assert!(
            written.contains(" disabled"),
            "the button the node disables: {written}"
        );
        assert!(
            !written.contains("<ul"),
            "an empty list draws its text: {written}"
        );
        assert!(
            written.contains(&format!(
                "src=\"{}{}\"",
                crate::assets::BLOB,
                "0".repeat(64)
            )),
            "the picture is asked of the window by its blob's hash: {written}"
        );
    }

    /// Each tree a window does not read, where it is refused, and what the
    /// refusal says.
    const REFUSED: [(&str, &str, &str); 32] = [
        (r#"{"node":"script","text":"x"}"#, "/", "no kind of node"),
        (r#"{"text":"x"}"#, "/", "no kind of node"),
        (r#"{"node":3}"#, "/", "no kind of node"),
        ("[1]", "/", "is not a node"),
        (
            r#"{"node":"text","text":"x","style":"color:red"}"#,
            "/",
            "a key a `text` does not",
        ),
        (
            r#"{"node":"heading","text":"x"}"#,
            "/",
            "without its `level`",
        ),
        (
            r#"{"node":"heading","text":"x","level":0}"#,
            "/",
            "not 1, 2 or 3",
        ),
        (
            r#"{"node":"heading","text":"x","level":4}"#,
            "/",
            "not 1, 2 or 3",
        ),
        (
            r#"{"node":"heading","text":"x","level":"1"}"#,
            "/",
            "not 1, 2 or 3",
        ),
        (
            r#"{"node":"text","text":3}"#,
            "/",
            "`text` that is not text",
        ),
        (
            r#"{"node":"text","text":"x","tone":"loud"}"#,
            "/",
            "`tone` of no word",
        ),
        (
            r#"{"node":"text","text":"x","tone":1}"#,
            "/",
            "`tone` that is not a word",
        ),
        (
            r#"{"node":"row","children":{"node":"divider"}}"#,
            "/",
            "not a list of nodes",
        ),
        (
            r#"{"node":"row","children":[{"node":"text","text":"x"},{"node":"embed"}]}"#,
            "/children/1",
            "no kind",
        ),
        (
            r#"{"node":"list","items":[{"node":"divider","x":1}]}"#,
            "/items/0",
            "a key a `divider`",
        ),
        (
            r#"{"node":"button","label":"x","command":3}"#,
            "/",
            "`command` as something other than text",
        ),
        (
            r#"{"node":"button","label":"x","command":"a.b","args":[]}"#,
            "/",
            "`args` that are not an object",
        ),
        (
            r#"{"node":"button","label":"x","command":"a.b","disabled":"yes"}"#,
            "/",
            "neither true nor false",
        ),
        (
            r#"{"node":"button","label":"x","command":"a.b","bind":"text"}"#,
            "/",
            "`bind` that is not a list",
        ),
        (
            r#"{"node":"button","label":"x","command":"a.b","bind":[1]}"#,
            "/",
            "not an input's name",
        ),
        (
            r#"{"node":"button","label":"x","command":"a.b","bind":["A"]}"#,
            "/",
            "not an input's name",
        ),
        (
            r#"{"node":"toggle","label":"x","checked":"no","command":"a.b"}"#,
            "/",
            "neither true nor false",
        ),
        (
            r#"{"node":"input","name":"A","label":"x"}"#,
            "/",
            "as no input is",
        ),
        (
            r#"{"node":"input","name":"a b","label":"x"}"#,
            "/",
            "as no input is",
        ),
        (
            r#"{"node":"input","name":"1a","label":"x"}"#,
            "/",
            "as no input is",
        ),
        (
            r#"{"node":"input","name":"a","label":"x","kind":"date"}"#,
            "/",
            "`kind` of no word",
        ),
        (
            r#"{"node":"input","name":"a","label":"x","max_length":0}"#,
            "/",
            "`max_length`",
        ),
        (
            r#"{"node":"input","name":"a","label":"x","max_length":"8"}"#,
            "/",
            "`max_length`",
        ),
        (
            r#"{"node":"image","blob":"https://a.b/c.png","alt":"x"}"#,
            "/",
            "no BLAKE3 hash",
        ),
        (
            r#"{"node":"image","blob":"000000000000000000000000000000000000000000000000000000000000000g","alt":"x"}"#,
            "/",
            "no BLAKE3 hash",
        ),
        (
            r#"{"node":"image","blob":"abc","alt":"x"}"#,
            "/",
            "no BLAKE3 hash",
        ),
        (
            r#"{"node":"column","gap":"huge","children":[]}"#,
            "/",
            "`gap` of no word",
        ),
    ];

    /// A tree holding a node of no kind the kernel keeps, a key its kind does
    /// not hold, a key it must hold left out, or a value of another shape is
    /// refused whole, saying where.
    #[test]
    fn a_tree_holding_anything_else_is_refused_whole() {
        for (tree, at, saying) in REFUSED {
            let said = refused(tree);
            assert!(
                said.contains(&format!("at `{at}`")) && said.contains(saying),
                "{tree}: {said}"
            );
        }
        let longest = format!(
            r#"{{"node":"input","name":"{}","label":"x"}}"#,
            "a".repeat(64)
        );
        assert!(
            View::read(
                "surface-1",
                "x",
                Some(&nc_canon::parse(&longest).expect("a tree"))
            )
            .is_ok()
        );
        assert!(
            refused(&format!(
                r#"{{"node":"input","name":"{}","label":"x"}}"#,
                "a".repeat(65)
            ))
            .contains("as no input is")
        );
        let bound = KERNEL.ui_text_bytes;
        assert!(
            View::read(
                "surface-1",
                "x",
                Some(
                    &nc_canon::parse(&format!(
                        r#"{{"node":"input","name":"a","label":"x","max_length":{bound}}}"#
                    ))
                    .expect("a tree")
                )
            )
            .is_ok(),
            "a bound of exactly a text's"
        );
        assert!(
            refused(&format!(
                r#"{{"node":"input","name":"a","label":"x","max_length":{}}}"#,
                bound + 1
            ))
            .contains("`max_length`")
        );
    }

    /// A tree is read within the kernel's count of nodes and its depth, and a
    /// tree past either is refused at the node that goes past it.
    #[test]
    fn a_tree_is_read_within_the_kernels_count_of_nodes_and_depth() {
        let most = usize::try_from(KERNEL.ui_tree_nodes).expect("fits");
        let wide = |nodes: usize| {
            format!(
                r#"{{"node":"column","children":[{}]}}"#,
                vec![r#"{"node":"divider"}"#; nodes - 1].join(",")
            )
        };
        assert!(
            View::read(
                "surface-1",
                "x",
                Some(&nc_canon::parse(&wide(most)).expect("a tree"))
            )
            .is_ok()
        );
        let said = refused(&wide(most + 1));
        assert!(
            said.contains(&format!("at `/children/{}`", most - 1))
                && said.contains("past the most"),
            "{said}"
        );
        let deep = |depth: u32| {
            let mut tree = r#"{"node":"divider"}"#.to_owned();
            for _ in 1..depth {
                tree = format!(r#"{{"node":"row","children":[{tree}]}}"#);
            }
            tree
        };
        assert!(
            View::read(
                "surface-1",
                "x",
                Some(&nc_canon::parse(&deep(KERNEL.ui_tree_depth)).expect("a tree"))
            )
            .is_ok(),
            "exactly the depth"
        );
        // **One node deeper is past what `nc_canon` parses**, so the window's
        // own bound is asked of a value built without it.
        let mut value = Value::object([("node", Value::text("divider"))]);
        for _ in 0..KERNEL.ui_tree_depth {
            value = Value::object([
                ("node", Value::text("row")),
                ("children", Value::Array(vec![value])),
            ]);
        }
        let said = View::read("surface-1", "x", Some(&value))
            .expect_err("too deep")
            .to_string();
        assert!(said.contains("nests deeper"), "{said}");
    }

    /// A control is found by its surface and the pointer to its node — `/`
    /// for the root, and each list and index down to it — and never by the
    /// command its node runs, which no word of the page holds, nor any of its
    /// arguments; no word it is found by is a command's name, so neither the
    /// footer's nor the drawer's closed set reads one.
    #[test]
    pub(crate) fn every_control_is_found_by_its_node_and_never_by_its_command() {
        let root = shown(r#"{"node":"button","label":"Go","command":"sidebar.show"}"#);
        assert_eq!(values(&markup(&root), "data-nd-action"), ["surface-1#/"]);
        let nested = shown(
            r#"{"node":"column","children":[{"node":"row","children":[{"node":"text","text":"x"},{"node":"toggle","label":"On","checked":true,"command":"info.expand","args":{"x":"secret-argument"}}]},{"node":"list","items":[{"node":"divider"},{"node":"button","label":"Go","command":"drawer.collapse"}]}]}"#,
        );
        let written = markup(&nested);
        assert_eq!(
            values(&written, "data-nd-group"),
            ["surface-1#/children/0/children/1"]
        );
        assert_eq!(
            values(&written, "data-nd-action"),
            ["surface-1#/children/1/items/1"]
        );
        assert!(written.contains("aria-checked=\"true\""), "{written}");
        assert_eq!(
            (
                values(&written, "data-nd-on"),
                values(&written, "data-nd-off")
            ),
            (vec!["true"], vec!["false"]),
            "a toggle's two values are the words `checked` is written in"
        );
        for never in [
            "sidebar.show",
            "info.expand",
            "drawer.collapse",
            "secret-argument",
        ] {
            assert!(
                !markup(&root).contains(never) && !written.contains(never),
                "the page holds {never}: {written}"
            );
        }
        for word in values(&written, "data-nd-action")
            .into_iter()
            .chain(values(&written, "data-nd-group"))
            .chain(values(&markup(&root), "data-nd-action"))
        {
            assert!(
                !nc_schema::descriptor::command_name_is_well_formed(word),
                "{word}"
            );
            assert_eq!(crate::footer::Action::of(word), None, "{word}");
            assert_eq!(crate::drawer::Control::of(word), None, "{word}");
        }
        assert_eq!(hook("surface-12", "/items/3"), "surface-12#/items/3");
    }

    /// A hook is read back as the surface and the pointer it was written
    /// from, and no other word is one: a command's name, a surface the
    /// kernel mints no identifier like, a pointer into any list but a node's
    /// own, an index written with a leading zero, and a pointer past the
    /// kernel's own bound on the one `surfaces.activate` names.
    #[test]
    pub(crate) fn a_hook_is_read_back_as_its_surface_and_its_node_and_nothing_else_is() {
        for (surface, at) in [
            ("surface-1", "/"),
            ("surface-12", "/children/0"),
            ("surface-3", "/children/10/items/2/children/0"),
            (&format!("surface-{}", u64::MAX), "/items/0"),
        ] {
            assert_eq!(
                super::hook_of(&hook(surface, at)),
                Some((surface.to_owned(), at.to_owned())),
                "{surface} {at}"
            );
        }
        let deepest = "/children/0".repeat(super::POINTER_CHARS / "/children/0".len());
        assert!(super::hook_of(&hook("surface-1", &deepest)).is_some());
        let past = format!("{deepest}/children/0");
        assert!(past.len() > super::POINTER_CHARS);
        for word in [
            "sidebar.show",
            "surface-1",
            "surface-1#",
            "surface-#/",
            "surface-x#/",
            "panel-1#/",
            "surface-1#children/0",
            "surface-1#/children",
            "surface-1#/children/",
            "surface-1#/children/01",
            "surface-1#/children/-1",
            "surface-1#/label/0",
            "surface-1#/children/0/",
            "surface-1#//",
            "surface-1#/ ",
            &format!("surface-{}#/", "1".repeat(21)),
            &hook("surface-1", &past),
        ] {
            assert_eq!(super::hook_of(word), None, "{word:?}");
        }
        assert!(
            KERNEL_UI.contains(&format!(
                "pub(crate) const NODE_CHARS: usize = {};",
                super::POINTER_CHARS
            )),
            "the window's bound on a pointer is not the kernel's"
        );
    }

    /// A press asks `surfaces.activate` for the surface and the node the
    /// window drew, with the text of each input the node binds, in the order
    /// it binds them, and nothing of what the node runs; and asks nothing
    /// for a node the window drew no control at, or a button disabled.
    #[test]
    pub(crate) fn a_press_is_the_node_and_the_inputs_it_binds_and_never_what_it_runs() {
        let view = View::read(
            "surface-4",
            "Notes",
            Some(
                &nc_canon::parse(
                    r#"{"node":"column","children":[{"node":"input","name":"title","label":"Title"},{"node":"input","name":"body","label":"Body"},{"node":"button","label":"Save","command":"reference.note.put","args":{"note":"secret-argument"},"bind":["body","title"]},{"node":"button","label":"Off","command":"a.b","disabled":true},{"node":"list","items":[{"node":"toggle","label":"On","checked":false,"command":"a.c"}]},{"node":"text","text":"x"}]}"#,
                )
                .expect("a tree"),
            ),
        )
        .expect("read");
        let typed = [
            ("title".to_owned(), "A title".to_owned()),
            ("body".to_owned(), "line\nnext".to_owned()),
            ("other".to_owned(), "not bound".to_owned()),
        ];
        let asked = super::activation(&view, "/children/2", &typed).expect("a button");
        assert_eq!(
            asked.to_canonical(),
            r#"{"inputs":[{"name":"body","value":"line\nnext"},{"name":"title","value":"A title"}],"node":"/children/2","surface":"surface-4"}"#
        );
        assert!(!asked.to_canonical().contains("secret-argument"));
        assert!(!asked.to_canonical().contains("reference.note.put"));
        assert_eq!(
            super::activation(&view, "/children/4/items/0", &typed)
                .expect("a toggle")
                .to_canonical(),
            r#"{"inputs":[],"node":"/children/4/items/0","surface":"surface-4"}"#
        );
        assert_eq!(
            super::activation(&view, "/children/2", &[])
                .expect("a button with nothing typed")
                .to_canonical(),
            r#"{"inputs":[],"node":"/children/2","surface":"surface-4"}"#
        );
        for none in [
            "/children/3",
            "/children/5",
            "/children/0",
            "/",
            "/children/9",
        ] {
            assert_eq!(super::activation(&view, none, &typed), None, "{none}");
        }
        let empty = View::read("surface-4", "Notes", None).expect("read");
        assert_eq!(super::activation(&empty, "/", &typed), None);
    }

    /// What `surfaces.read` answers is read as the surface it names, its
    /// title and its tree — none until one is kept — and nothing else is: an
    /// answer naming another surface, without a title, or holding a tree the
    /// window does not read.
    #[test]
    pub(crate) fn what_surfaces_read_answers_is_drawn_as_its_surface() {
        let answer = |id: &str, title: Value, tree: Value| {
            Value::object([
                ("id", Value::text(id)),
                ("kind", Value::text("panel")),
                ("title", title),
                ("plugin", Value::text("noctua:reference")),
                ("rendered_by", Value::Null),
                ("tree", tree),
            ])
        };
        let tree = nc_canon::parse(SHOWN).expect("a tree");
        let read = super::answered(
            "surface-2",
            &answer("surface-2", Value::text("Notes"), tree.clone()),
        )
        .expect("read");
        assert_eq!(
            read,
            View::read("surface-2", "Notes", Some(&tree)).expect("read")
        );
        assert_eq!(
            super::answered(
                "surface-2",
                &answer("surface-2", Value::text("Notes"), Value::Null)
            ),
            Some(View::read("surface-2", "Notes", None).expect("read"))
        );
        for refused in [
            answer("surface-3", Value::text("Notes"), tree.clone()),
            answer("surface-2", Value::Integer(1), tree),
            answer(
                "surface-2",
                Value::text("Notes"),
                Value::object([("node", Value::text("script"))]),
            ),
            Value::Array(Vec::new()),
        ] {
            assert_eq!(super::answered("surface-2", &refused), None, "{refused:?}");
        }
    }

    /// The workspace area holds the surface the page in front of it shows,
    /// and is then a stop of the keyboard, since it scrolls what is taller
    /// than it — a region named by the interface's own text for it, in the
    /// window's locale, saying which page it scrolls; holding nothing, it is
    /// no stop and no region, and scrolls no page.
    #[test]
    pub(crate) fn the_workspace_area_holds_its_surface_and_is_then_a_stop() {
        assert_eq!(
            super::workspace_markup(None, None, Some(3)),
            "<div id=\"noctua-workspace\" class=\"flex-1 overflow-y-auto\"></div>"
        );
        let view = shown(SHOWN);
        for locale in nc_catalog::Locale::ALL.iter().copied() {
            let named = crate::text::said(nc_catalog::interface::Text::PartWorkspace, locale);
            assert!(!named.is_empty() && !named.starts_with("part."), "{named}");
            let written = super::workspace_markup(Some((&view, locale)), None, Some(3));
            assert!(
                written.starts_with(&format!(
                    "<div id=\"noctua-workspace\" class=\"flex-1 overflow-y-auto\" \
                     tabindex=\"0\" role=\"region\" aria-label=\"{named}\" \
                     data-noctua-scrolls=\"3\">"
                )),
                "{written}"
            );
            assert!(written.contains(&markup(&view)), "{written}");
        }
        assert!(
            crate::sheet::SHEET.contains(".overflow-y-auto{"),
            "the area scrolls by a utility the sheet holds"
        );
    }

    /// Every text a plugin gives is drawn as text: a title, a node's text,
    /// label, value, empty text and alt text holding markup show that markup,
    /// escaped, and the page is handed no element of it.
    #[test]
    fn every_text_is_drawn_as_text() {
        let markup_of = "<script>alert(1)</script><img src=x onerror=\\\"y\\\">&amp;'";
        let tree = format!(
            r#"{{"node":"column","children":[{{"node":"text","text":"{markup_of}"}},{{"node":"heading","text":"{markup_of}","level":2}},{{"node":"button","label":"{markup_of}","command":"a.b"}},{{"node":"toggle","label":"{markup_of}","checked":false,"command":"a.b"}},{{"node":"input","name":"a","label":"{markup_of}","value":"{markup_of}"}},{{"node":"input","name":"b","label":"x","value":"{markup_of}","kind":"multiline"}},{{"node":"list","items":[],"empty":"{markup_of}"}},{{"node":"image","blob":"{}","alt":"{markup_of}"}}]}}"#,
            "0".repeat(64)
        );
        let view = View::read(
            "surface-1",
            "<b>\"Notes\"</b>",
            Some(&nc_canon::parse(&tree).expect("a tree")),
        )
        .expect("read");
        let written = markup(&view);
        for element in ["<script", "<img src=x", "<b>", "onerror=\""] {
            assert!(!written.contains(element), "{element} in {written}");
        }
        assert_eq!(
            written.matches("<img").count(),
            1,
            "the image's own picture, and no element of the plugin's: {written}"
        );
        assert!(
            written
                .matches("&#60;script&#62;alert(1)&#60;/script&#62;")
                .count()
                >= 8,
            "{written}"
        );
        assert!(
            written.contains("aria-label=\"&#60;b&#62;&#34;Notes&#34;&#60;/b&#62;\""),
            "{written}"
        );
    }

    /// An image is the design system's picture, asked for by its blob's hash
    /// under the document's root — the path the window answers
    /// (`crate::assets::blob_of`) — with its `alt` the words that stand in
    /// for it, and no address of anywhere else.
    #[test]
    fn an_image_is_the_picture_its_blob_holds_asked_of_the_window() {
        let hash = "ab".repeat(32);
        let tree = format!(r#"{{"node":"image","blob":"{hash}","alt":"A dot"}}"#);
        let view = View::read(
            "surface-1",
            "Notes",
            Some(&nc_canon::parse(&tree).expect("a tree")),
        )
        .expect("read");
        let written = markup(&view);
        let source = format!("{}{hash}", crate::assets::BLOB);
        assert!(
            written.contains(&format!("src=\"{source}\"")) && written.contains("alt=\"A dot\""),
            "{written}"
        );
        assert_eq!(
            crate::assets::blob_of(&format!("/{source}")),
            Some(hash.as_str())
        );
        assert!(
            written.contains("nd-image"),
            "the design system's Image: {written}"
        );
        assert!(!written.contains("://"), "no address: {written}");
    }

    /// A text keeps every line break it holds, and is drawn in its tone:
    /// the design system's default where it is `normal`, and `muted`,
    /// `danger` and `success` as the design system's own of that name.
    #[test]
    fn a_text_keeps_its_line_breaks_and_is_drawn_in_its_tone() {
        for (tone, drawn) in [
            ("normal", "default"),
            ("muted", "muted"),
            ("danger", "danger"),
            ("success", "success"),
        ] {
            let written = markup(&shown(&format!(
                r#"{{"node":"text","text":"a\nb\n\nc","tone":"{tone}"}}"#
            )));
            assert!(
                written.contains(&format!(
                    "<p class=\"nd-paragraph\" data-nd-size=\"body\" data-nd-tone=\"{drawn}\">a<br/>b<br/><br/>c</p>"
                )),
                "{tone}: {written}"
            );
        }
        let plain = markup(&shown(r#"{"node":"text","text":"a"}"#));
        assert!(plain.contains("data-nd-tone=\"default\">a</p>"), "{plain}");
    }

    /// A column's and a row's children are set apart by their `gap`: a step
    /// of the design system's spacing scale for each of `small`, `medium`
    /// and `large`, each wider than the last, and no utility where it is
    /// `none` or unsaid — and every step is one the design system's tokens
    /// hold, by the rule the sheet gives its utility.
    #[test]
    fn a_column_and_a_row_set_their_children_apart_by_their_gap() {
        for (node, layout) in [
            ("column", "flex flex-col"),
            ("row", "flex flex-row flex-wrap"),
        ] {
            for (gap, step) in [
                (None, None),
                (Some("none"), None),
                (Some("small"), Some(2)),
                (Some("medium"), Some(4)),
                (Some("large"), Some(8)),
            ] {
                let said = gap.map_or_else(String::new, |gap| format!(r#","gap":"{gap}""#));
                let written = markup(&shown(&format!(
                    r#"{{"node":"{node}"{said},"children":[]}}"#
                )));
                let classes =
                    step.map_or_else(|| layout.to_owned(), |step| format!("{layout} gap-{step}"));
                assert!(
                    written.contains(&format!("<div class=\"{classes}\">")),
                    "{node} {gap:?}: {written}"
                );
                if let Some(step) = step {
                    assert!(
                        crate::sheet::SHEET
                            .contains(&format!(".gap-{step}{{gap:var(--noctua-space-{step})}}")),
                        "the sheet's `gap-{step}` is not the design system's step"
                    );
                }
            }
        }
    }

    /// A heading is drawn at its level, and at that level's size.
    #[test]
    fn a_heading_is_drawn_at_its_level() {
        for level in 1..=3 {
            let written = markup(&shown(&format!(
                r#"{{"node":"heading","text":"T","level":{level}}}"#
            )));
            assert!(
                written.contains(&format!(
                    "<h{level} class=\"nd-heading\" data-nd-size=\"h{level}\""
                )),
                "{written}"
            );
        }
    }

    /// An input is drawn as its field — one line, a whole number or several
    /// lines — with its label, the value it holds before anything is typed,
    /// and its bound where the field takes one, named by its surface and its
    /// name.
    #[test]
    fn an_input_is_drawn_as_its_field_with_its_value_and_its_bound() {
        let line = markup(&shown(
            r#"{"node":"input","name":"title","label":"Title","value":"Draft","max_length":12}"#,
        ));
        assert!(line.contains("class=\"nd-input"), "{line}");
        assert!(line.contains("name=\"surface-1-title\""), "{line}");
        assert!(line.contains("value=\"Draft\""), "{line}");
        assert!(line.contains("maxlength=\"12\""), "{line}");
        let number = markup(&shown(
            r#"{"node":"input","name":"n","label":"N","value":"3","kind":"integer","max_length":4}"#,
        ));
        assert!(number.contains("class=\"nd-number-input"), "{number}");
        assert!(number.contains("maxlength=\"4\""), "{number}");
        assert!(
            number.contains("name=\"surface-1-n\"") && number.contains("value=\"3\""),
            "{number}"
        );
        let lines = markup(&shown(
            r#"{"node":"input","name":"body","label":"Body","value":"x","kind":"multiline","max_length":40}"#,
        ));
        assert!(lines.contains("class=\"nd-textarea"), "{lines}");
        assert!(
            lines.contains("name=\"surface-1-body\"") && lines.contains("maxlength=\"40\""),
            "{lines}"
        );
        let bare = markup(&shown(r#"{"node":"input","name":"a","label":"A"}"#));
        assert!(
            !bare.contains("maxlength") && !bare.contains("value="),
            "{bare}"
        );
    }

    /// A list holds an item for each of its nodes, drawn as any node is, and
    /// its `empty` text, quieter, only while it holds none.
    #[test]
    fn a_list_holds_an_item_of_each_node_or_says_it_is_empty() {
        let full = markup(&shown(
            r#"{"node":"list","items":[{"node":"text","text":"one"},{"node":"text","text":"two"}],"empty":"None"}"#,
        ));
        assert_eq!(
            full.matches("<li class=\"nd-list-item\"").count(),
            2,
            "{full}"
        );
        assert!(full.contains("<ul class=\"nd-list\""), "{full}");
        assert!(!full.contains("None"), "{full}");
        let empty = markup(&shown(r#"{"node":"list","items":[],"empty":"None"}"#));
        assert!(empty.contains("data-nd-tone=\"muted\">None</p>"), "{empty}");
        assert!(!empty.contains("<ul"), "{empty}");
        let silent = markup(&shown(r#"{"node":"list","items":[]}"#));
        assert_eq!(
            silent,
            "<section id=\"noctua-surface-1\" aria-label=\"Notes\" class=\"flex flex-col\"></section>"
        );
    }

    /// A surface is a region named by its title, empty until a tree is kept
    /// for it, and only a surface named as the kernel names one is read.
    #[test]
    fn a_surface_is_a_region_named_by_its_title() {
        let empty = View::read("surface-7", "Notes", None).expect("read");
        assert_eq!(
            markup(&empty),
            "<section id=\"noctua-surface-7\" aria-label=\"Notes\" class=\"flex flex-col\"></section>"
        );
        for named in [
            "surface-",
            "surface-x",
            "panel-1",
            "surface-1 ",
            "",
            &format!("surface-{}", "1".repeat(21)),
        ] {
            let said = View::read(named, "Notes", None)
                .expect_err(named)
                .to_string();
            assert!(said.contains("named as no surface"), "{said}");
        }
        assert!(View::read(&format!("surface-{}", u64::MAX), "Notes", None).is_ok());
    }

    /// Nothing a surface draws is given a colour, a size or a border of the
    /// window's own: no inline style, and no class but the design system's
    /// and the layout utilities the sheet holds.
    #[test]
    fn nothing_is_drawn_but_the_design_systems_components_and_the_sheets_utilities() {
        let written = markup(&View::read("surface-1", "Notes", Some(&every())).expect("read"));
        assert!(!written.contains("style="), "{written}");
        for classes in values(&written, "class") {
            for class in classes.split_whitespace() {
                assert!(
                    class.starts_with("nd-")
                        || crate::sheet::SHEET.contains(&format!(".{class}{{")),
                    "`{class}` is neither the design system's nor a utility of the sheet"
                );
            }
        }
    }
}
