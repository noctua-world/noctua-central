//! The settings, the help and the dev pages (`NOCTUA.md §12.15`, §12.16):
//! what a page of those three kinds shows, drawn by the design system's
//! components, and what a person's press on one runs.
//!
//! **A page is the state's** (§12.1): its kind, its topic and the sub-pages
//! it went into, as the kernel holds them ([`topic_of`]) — the list, or one
//! setting, one help page or one dev page — and what it shows of this machine
//! is a read of the kernel's, which the window asks when the page is shown
//! ([`read_of`]) and keeps for it, never a state of the window's own.
//!
//! | Page | Shows | A press runs |
//! |---|---|---|
//! | `settings` | the categories the settings are listed under, on the left, and on the right the settings of the one chosen — the first, until another is | `page.into` with a category; `page.open` with a setting |
//! | `settings` on a setting | that one setting, drawn from its set's argument schema over what its read answered ([`fields`]) | its `settings.<setting>.set`, with the read's answer changed where the person changed it |
//! | `settings` on the person's agents | what `agents.list` answered, a table of the agents with a control on each row to grant it a feature and one to revoke it, and one to make an agent; or, gone into one, the flow of small tasks that makes an agent or grants one a feature ([`Flowing`]) | `page.into` with the flow; `agents.revoke` with the row's agent; in a flow, `page.flow`'s fact as a note for each change, and `agents.create` or `agents.grant` with what its controls hold once its last task is finished, or `page.back` to leave it |
//! | `help` | every page an install carries that the help pages list, and every entry's wiki text | `page.open` with the page |
//! | `help` on a page | the page, drawn from the one reader's tree through the design system's `Prose` | `page.open` with a page it links |
//! | `dev` | every read of `dev.` the registry holds, the registries page, and every page generated from a registry | `page.open` with the page |
//! | `dev` on a read | its answer, drawn as the fields and the rows it holds — a page at a time where the read takes `from`, the live log followed | `page.into` with where the next page starts; `page.back` |
//! | `dev` on the registries | the first [`LISTED_MAX`] entries of every registry the prompt's text finds, best first, how many it found where that is more, and where the window is wide enough the entry the keyboard is on whole, in a column on the right | `page.into` with the entry |
//! | `dev` on an entry of a registry | everything the entry holds | `page.back` |
//! | `dev` on a page | the generated page, as help draws one | `page.open` with a page it links |
//!
//! **Each setting is one page, drawn from one command's schema**
//! (`NOCTUA.md §12.15`): a setting is every pair `settings.<setting>.read`
//! and `settings.<setting>.set` the registry holds, listed under the
//! categories its set carries, so a setting the catalog gains is listed and
//! drawn with no code of this window's; and the page is its set's properties,
//! each drawn by what it holds — a closed set of words, a choice among them; a
//! yes or a no, the design system's `Switch`, which says its state either way
//! and is named, in a row, by the row's command; a key or a chord of
//! `nc_schema::keys`' grammar, the
//! design system's `KeyCapture`; the chord modifier, a choice among the
//! grammar's modifiers; a list of objects, a row for each. What is in force is
//! the read's answer, which is the one object the set takes whole, so a press
//! sets that object with the one value the person changed — **and a choice
//! the kernel refuses writes nothing, and is said on the info line** as every
//! refusal of what the window runs is (`crate::host::refused_said`); a chord
//! a key capture recorded that it refuses is said on the capture too, as its
//! refusal, the capture drawn anew over the chord in force ([`Refusal`]).
//!
//! **Every list a page shows is filtered by the prompt's text** (`NOCTUA.md
//! §12.4`, §12.7) while the prompt asks for nothing and opens no list of its
//! own ([`filter_of`]): the settings list's categories and settings, the help
//! list, the dev list and the registries page, each by the one fuzzy core
//! over the names and the tags of its rows in every language at once, best
//! first, each word marking the characters it matched on the row's name and
//! a field it matched elsewhere drawn after the row's second line
//! (`crate::commands::marked`); a list the text leaves empty says nothing
//! matches; and the row the prompt walks, which a send opens, is marked by
//! the window (`crate::host::walked`, [`View::walk`]).
//!
//! **The page of the person's agents** (`NOCTUA.md §12.15`, Stage 15's
//! hand-off): `agents.list` as a table, every agent a row naming its label,
//! its identifier, its budget and what it is granted — a grant past its
//! `valid_until` said as expired, drawn so the moment it passes it, or within
//! [`LAPSES_LOOKED_EVERY`] of the machine waking where it slept through it,
//! with nothing read again ([`Kept::lapsed`]) — with a control that
//! revokes it — `agents.revoke` with no feature, ending every grant it holds —
//! and one that begins the flow granting it a feature, and a control that
//! begins the flow making an agent. **Each flow is the design system's
//! `TaskFlow`** (`NOCTUA.md §10.10`), one control to a task — a label then a
//! budget, or a feature, a time and a reason — and **resumable**: where it
//! stands is the interface's state, the page's flow (`page.flow`), which the
//! window says as a note's fact as a person types and moves through it
//! ([`flow_fact`]), so a window opened again, after a reload or once the
//! daemon started again, draws the flow where it stood. Its last task finished runs
//! `agents.create` or `agents.grant` with what its controls hold, as the
//! person and at the top of a call tree like every command the window runs,
//! and the page goes back from the flow once it ran — a refusal said on the
//! info line, as every refusal of what the window runs is, the flow kept
//! where it stood to be put right.
//!
//! **A help page is drawn from the one reader's tree, never as markup of its
//! own** (`nc_markdown`, `NOCTUA.md §12.16`): each block and each inline is a
//! component of the design system's, inside its `Prose` in its `flow`, every
//! text escaped where it is rendered. A link leads only where its closed form
//! says: to a heading of the page, by an anchor inside the page; to another
//! page an install carries, or an entry's wiki text, by a control that opens
//! it; and to an `https` address by nothing — the webview navigates nowhere
//! (`crate::page::POLICY`), so the address is drawn as text after the link's.
//!
//! **The registries page is documentation, not a launcher** (§12.16): it lists
//! every entry of every registry as the pages generated from them write it
//! ([`registered`]) — so an entry, a field or a registry the catalog gains
//! reaches it with no code of this window's — **filtered from the prompt
//! line**, by the one fuzzy core and coloured per word as the command list is
//! (`crate::commands`), **the first [`LISTED_MAX`] found at a time**, since a
//! filter step draws what it lists within one frame (§12.10), the rest reached
//! by narrowing the text and how many it found said; and shows the entry the
//! system's keyboard is on, or the first listed, whole in a column on its
//! right where the window is wide enough to hold one, the list and the column
//! each scrolling in a box of its own there, so walking the list keeps the
//! entry beside it in view, down to the heights `Listed` names; choosing an
//! entry opens it alone, which is how a narrow window reads one.
//!
//! **A dev page is drawn from its answer, whatever the answer holds**: a field
//! by its name and its value, a list of objects as a table of their fields,
//! so a count, a table or a field the kernel gains reaches the page with no
//! code of this window's. **A read refused is drawn where its answer would
//! be**, its code and its message in the window's locale — the denial a
//! person who may not read the realm, a frozen account, a device or an agent
//! is told (§15.3) — and said nowhere else.
//!
//! **Decided here, where `NOCTUA.md` is silent**: the settings list's
//! category is the sub-page its page went into, the first category until it
//! went into one; a setting chosen opens in the place its list is drawn; a
//! dev read that takes `from` is paged by the sub-pages its page goes into,
//! each where a page of rows starts, so going back is the kernel's
//! `page.back` and Esc's `drawer.back`; **the live log is followed by reading
//! it again from where its last answer ended** every [`FOLLOWS_EVERY`] while
//! its page is shown, its newest `[kernel] dev_page_max` lines kept; a page
//! generated from a registry is a dev page's topic as `docs/<name>`, and a
//! wiki text a help page's as `wiki/<locale>/<registry>/<name>`; a word of a
//! setting is said by the interface's own text for it where the registry holds
//! one, by its locale's own name where it is a locale's tag, and as written
//! otherwise; a field the kernel's answer names is drawn by that name, as
//! written, since it is the answer's and no person's text; **an entry of a
//! registry is what its generated page writes in one of the two shapes the
//! compiler writes an entry in** — a heading that is one name in code, what
//! follows it to the next such heading its fields, or a row of a table opening
//! with one name in code, under no such heading or naming a member of the one
//! it is under — and is chosen by its page and its place among that page's
//! entries, `<page>/<n>`; the prompt's text filters the lists of a page
//! wherever it is drawn, while it opens no list of its own (`;`, `:`) and is
//! not `/`'s, and asks for nothing — a category by its name and its display
//! name in each locale, a setting and a read of the dev pages as `kernel.find`
//! finds their commands, a page an install carries by its title and its name,
//! a wiki text by its entry's display name in each locale, its entry's name
//! and its registry's as a tag, the registries page by its name in each
//! locale, and an entry of a registry by its name and its registry's title;
//! the registries page lists thirty-two entries at once
//! ([`LISTED_MAX`]); and the column is drawn at the design system's `md`
//! breakpoint and wider.

use core::time::Duration;

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::Locale;
use nc_catalog::interface::Text;
use nc_markdown::{Block, Inline, Target};
use noctua_design::{
    Blockquote, Button, ButtonSize, ButtonTone, ButtonVariant, Code, CodeBlock, Divider, Em,
    Heading, HeadingLevel, HeadingSize, IconDrawing, Input, KeyCapture, KeyCaptureKeyboard, List,
    ListItem, ListKind, Log, LogLine, MessageBar, OptionItem, OptionList, Paragraph, ParagraphTone,
    Prose, ProseMeasure, Strong, Switch, Table, TableCell, TableHeaderCell, TableRow, TableSection,
    TableSectionKind, TaskFlow,
};

use crate::commands::{Command, Commands};
use crate::footer::title_of;
use crate::mirror::{Kind, Page, Place};

/// How often the live log is read again from where its last answer ended,
/// while a page shows it: often enough that a line reaches the page within a
/// second of the daemon recording it, and no oftener, since every read is
/// journaled.
pub const FOLLOWS_EVERY: Duration = Duration::from_secs(1);

/// How long the window's loop waits at the most while a grant a page lists
/// is live, for the wall clock to be looked at ([`lapsed_in`]).
///
/// A machine asleep stops the monotonic clock the loop is woken by, on Linux
/// and macOS, and not the wall clock a page draws a grant's time by, so a
/// grant whose time passed while it slept is drawn as expired within this of
/// its waking, asked nothing: a minute, the grain a grant's time is given in.
pub const LAPSES_LOOKED_EVERY: Duration = Duration::from_secs(60);

/// The reads that are followed rather than paged: the live log
/// (`NOCTUA.md §12.16`).
pub const FOLLOWED: [&str; 1] = ["dev.logs.read"];

/// The category a setting is listed under where its set names none.
const UNLISTED: &str = "noctua.settings";

/// The properties of a setting that hold a key or a chord of
/// `nc_schema::keys`' grammar, which the design system's `KeyCapture`
/// records: the Leader, and a binding's key.
pub const CAPTURED: [&str; 2] = ["leader", "key"];

/// The property of a setting that holds the chord modifier, one of the
/// grammar's modifiers by its word, where it is text.
pub const MODIFIER: &str = "chord";

/// The last word of the path of the capture that adds a binding to a table of
/// keys, after the table's: `keys.add`, `chords.add`.
pub const ADD: &str = "add";

/// The interface's own text for a word of a setting, where the registry
/// holds one: by the setting and the word.
const WORDS: [(&str, &str, Text); 6] = [
    ("appearance", "dark", Text::SettingsAppearanceDark),
    ("appearance", "light", Text::SettingsAppearanceLight),
    ("appearance", "system", Text::SettingsAppearanceSystem),
    ("footer", "always", Text::SettingsFooterAlways),
    ("footer", "hidden", Text::SettingsFooterHidden),
    ("language", "system", Text::SettingsLanguageSystem),
];

/// The dev page's topic the registries page is opened on.
pub const REGISTRIES: &str = "registries";

/// The dev page's topic the page of the person's steps is opened on.
pub const HISTORY: &str = "history";

/// The settings page's topic the page of the person's agents is opened on,
/// which the kernel knows wherever it holds [`AGENTS_READ`].
pub const AGENTS: &str = "agents";

/// The read the page of the person's agents shows: every agent they made.
pub const AGENTS_READ: &str = "agents.list";

/// The sub-page the page of the person's agents goes into for the flow that
/// makes an agent.
pub const CREATE: &str = "create";

/// What the sub-page the page of the person's agents goes into for the flow
/// granting an agent a feature opens with, the agent's identifier after it.
pub const GRANTING: &str = "grant.";

/// The read the page of the person's steps shows: the step the next undo
/// takes back and every step an undo can reach, as the kernel and its
/// journal say them (`NOCTUA.md §11.5`).
pub const HISTORY_READ: &str = "kernel.history";

/// The most entries the registries page lists at once: the first that many
/// the prompt's text finds, best first (`NOCTUA.md §12.10`, §12.16).
///
/// **A filter step draws the list again, so the list is what a step costs**:
/// every entry of every registry drawn at each step — 961 when this was
/// written, about 240 KB of markup — was measured at 88 ms and 98 ms at the
/// 95th percentile in the benchmark's release build under `Xvfb`, past the
/// one frame §12.10 holds a filter step to; a hundred at 14 ms; fifty at
/// 11 ms and 12 ms alone and at 14 ms run by the gate, too near the frame to
/// hold on a slower machine; and thirty-two at 10 ms in two runs, below the
/// command list's 81 commands, at 11 ms in the same runs. **The rest are
/// reached by narrowing the text**: every entry is among the first this many
/// found for its own name and its registry's title, which
/// `every_entry_is_found_by_its_name_and_its_registry` holds of every entry
/// the catalog writes; and the page says how many it found beside how many it
/// lists.
pub const LISTED_MAX: usize = 32;

/// What an entry of a registry holds, as the page generated from that
/// registry writes it, each part as its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    /// A field: its name, and what it holds.
    Field(String, String),
    /// What the page says of the entry, in a paragraph of its own.
    Said(String),
    /// A table of the entry's own: its head, and its rows.
    Table(Vec<String>, Vec<Vec<String>>),
    /// A block of code: its kind, and its text.
    Code(String, String),
}

/// One entry of a registry, as the page generated from that registry writes
/// it (`NOCTUA.md §12.16`, §20.4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Registered {
    /// What it is chosen by: the page it is on, a `/` and its place among
    /// that page's entries.
    pub value: String,
    /// Its registry, by the title of the page generated from it.
    pub registry: String,
    /// Its name, as its page writes it in code.
    pub name: String,
    /// Everything it holds, in its page's order.
    pub holds: Vec<Held>,
}

/// The one name `inlines` are, where they are one span of code and nothing
/// else.
fn one_name(inlines: &[Inline]) -> Option<&str> {
    match inlines {
        [Inline::Code(name)] => Some(name),
        _ => None,
    }
}

/// Every entry the page `name`, titled `title`, generated from a registry,
/// writes in `document`, in its order: **a heading of the second level that
/// is one name in code** — everything under it up to the next heading of its
/// level or above its fields, a key's table a field for each row, named by
/// the row and, where the table has more than one column of values, by the
/// column; a paragraph, a table of its own and a block of code each held as
/// written — **and a row of a table whose head opens with a name** that opens
/// with one name in code, under no such heading or naming a member of the one
/// it is under (`<entry>.<member>`), each column of it a field.
#[must_use]
pub fn entries_of(name: &str, title: &str, document: &nc_markdown::Document) -> Vec<Registered> {
    let texts = |cells: &[Vec<Inline>]| cells.iter().map(|cell| plain(cell)).collect::<Vec<_>>();
    let mut found: Vec<Registered> = Vec::new();
    let mut under: Option<usize> = None;
    let entry = |found: &mut Vec<Registered>, named: &str, holds: Vec<Held>| {
        let value = format!("{name}/{}", found.len());
        found.push(Registered {
            value,
            registry: title.to_owned(),
            name: named.to_owned(),
            holds,
        });
        found.len() - 1
    };
    for block in &document.blocks {
        match block {
            Block::Heading { level, text } => {
                if *level <= 2 {
                    under = None;
                }
                if *level == 2
                    && let Some(named) = one_name(text)
                {
                    under = Some(entry(&mut found, named, Vec::new()));
                }
            }
            Block::Table { head, rows } => {
                let head = texts(head);
                let keyed = head.first().is_none_or(String::is_empty);
                match under {
                    Some(at) if keyed => {
                        for row in rows {
                            let row = texts(row);
                            let Some((key, values)) = row.split_first() else {
                                continue;
                            };
                            for (column, value) in head.iter().skip(1).zip(values) {
                                let named = if head.len() > 2 {
                                    format!("{key} ({column})")
                                } else {
                                    key.clone()
                                };
                                found[at].holds.push(Held::Field(named, value.clone()));
                            }
                        }
                    }
                    _ if keyed => {}
                    _ => {
                        let member = under.map(|at| format!("{}.", found[at].name));
                        let mut kept = Vec::new();
                        for row in rows {
                            let named =
                                row.first().and_then(|cell| one_name(cell)).filter(|named| {
                                    member
                                        .as_ref()
                                        .is_none_or(|member| named.starts_with(member))
                                });
                            match named {
                                Some(named) => {
                                    let holds = head
                                        .iter()
                                        .zip(texts(row))
                                        .map(|(column, value)| Held::Field(column.clone(), value))
                                        .collect();
                                    entry(&mut found, named, holds);
                                }
                                None => kept.push(texts(row)),
                            }
                        }
                        if let Some(at) = under
                            && !kept.is_empty()
                        {
                            found[at].holds.push(Held::Table(head, kept));
                        }
                    }
                }
            }
            Block::Paragraph(text) => {
                if let Some(at) = under {
                    found[at].holds.push(Held::Said(plain(text)));
                }
            }
            Block::Code { info, text } => {
                if let Some(at) = under {
                    found[at]
                        .holds
                        .push(Held::Code((*info).to_owned(), text.clone()));
                }
            }
            Block::List { .. } | Block::Quote(_) | Block::Break => {}
        }
    }
    found
}

/// Every entry of every registry, as the pages generated from them write it
/// ([`entries_of`]), the pages in the order an install carries them: read
/// once, since what an install carries never changes while it runs.
#[must_use]
pub fn registered() -> &'static [Registered] {
    /// Every entry, read the first time one is asked for.
    static READ: std::sync::OnceLock<Vec<Registered>> = std::sync::OnceLock::new();
    READ.get_or_init(|| {
        nc_pages::PAGES
            .iter()
            .filter(|page| page.dev)
            .flat_map(|page| {
                let title = page.title().unwrap_or_else(|_| page.name.to_owned());
                page.document()
                    .map(|document| entries_of(page.name, &title, &document))
                    .unwrap_or_default()
            })
            .collect()
    })
}

/// What an entry of a registry is found by: its name, and its registry's
/// title.
fn items() -> &'static [nc_fuzzy::Item] {
    /// Every entry's item, built the first time one is matched.
    static BUILT: std::sync::OnceLock<Vec<nc_fuzzy::Item>> = std::sync::OnceLock::new();
    BUILT.get_or_init(|| {
        registered()
            .iter()
            .map(|entry| {
                nc_fuzzy::Item::new([
                    (nc_fuzzy::Role::Name, entry.name.as_str()),
                    (nc_fuzzy::Role::Tag, entry.registry.as_str()),
                ])
            })
            .collect()
    })
}

/// What the prompt's `draft` filters a list by: the whole of it, unless it
/// opens the command list (`;`, `:`) or is `/`'s, which nothing claims —
/// then nothing, and every entry is listed.
#[must_use]
pub fn filter_of(draft: &str) -> &str {
    if draft.starts_with([';', ':', '/']) {
        ""
    } else {
        draft
    }
}

/// One entry listed on the registries page: the entry, and the characters
/// each word of the query matched, in `MatchText`'s grammar, on its name and
/// on its registry's title, the row's second line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The entry.
    pub entry: Registered,
    /// Its name's hits; nothing for an empty query.
    pub hits: Option<String>,
    /// Its registry's title's hits; nothing where no word marks it.
    pub detail_hits: Option<String>,
    /// Whether the prompt walks it: the row a send of the prompt opens
    /// (`crate::host::walked`).
    pub active: bool,
}

/// The first `most` entries of every registry `typed` finds, best first —
/// every one in their order for an empty query — each with the hits on its
/// name and on its registry's title (`crate::commands::marked`), and how
/// many it finds in all; nothing for a query past the core's bound.
#[must_use]
pub fn found(typed: &str, most: usize) -> (Vec<Found>, usize) {
    let entries = registered();
    let ranked = crate::commands::found_among(typed, items());
    let count = ranked.len();
    let listed = ranked
        .into_iter()
        .take(most)
        .map(|(at, matched)| {
            let entry = &entries[at];
            let marked = crate::commands::marked(
                matched.as_ref(),
                &[entry.name.as_str(), entry.registry.as_str()],
                (&entry.name, Some(&entry.registry)),
            );
            Found {
                hits: marked.hits,
                detail_hits: marked.detail_hits,
                active: false,
                entry: entry.clone(),
            }
        })
        .collect();
    (listed, count)
}

/// Where a help page or a generated dev page comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A page an install carries (`nc_pages::PAGES`), by its name.
    Page(&'static str),
    /// An entry's wiki text, in one locale: drawn from the one reader's tree
    /// where it is written in Markdown, as preformatted text where it is
    /// plain text, and said not drawn where it is written in Typst.
    Wiki(&'static nc_catalog::WikiText, Locale),
}

impl Source {
    /// The page `name` opens, where an install carries one.
    fn page(name: &str) -> Option<Self> {
        nc_pages::page(name).map(|page| Self::Page(page.name))
    }

    /// The wiki text `topic` names, `wiki/<locale>/<registry>/<name>`, in
    /// whichever format it is written.
    fn wiki(topic: &str) -> Option<Self> {
        let rest = topic.strip_prefix("wiki/")?;
        let (tag, rest) = rest.split_once('/')?;
        let (registry, name) = rest.split_once('/')?;
        let locale = Locale::ALL
            .iter()
            .copied()
            .find(|locale| locale.tag() == tag)?;
        nc_catalog::WIKI
            .iter()
            .find(|text| text.registry == registry && text.name == name)
            .map(|text| Self::Wiki(text, locale))
    }

    /// The help page's topic this source is opened by.
    #[must_use]
    pub fn topic(self) -> String {
        match self {
            Self::Page(name) => name.to_owned(),
            Self::Wiki(text, locale) => {
                format!("wiki/{}/{}/{}", locale.tag(), text.registry, text.name)
            }
        }
    }

    /// Its title: the text of its first heading, its name where it has
    /// none; a wiki text's entry's display name in its locale.
    fn title(self) -> String {
        match self {
            Self::Page(name) => nc_pages::page(name)
                .and_then(|page| page.title().ok())
                .unwrap_or_else(|| name.to_owned()),
            Self::Wiki(text, locale) => {
                if text.registry == "commands" {
                    title_of(text.name, locale)
                } else {
                    text.name.to_owned()
                }
            }
        }
    }

    /// Its text, as written.
    fn text(self) -> String {
        match self {
            Self::Page(name) => {
                nc_pages::page(name).map_or_else(String::new, |page| page.text.to_owned())
            }
            Self::Wiki(text, locale) => text.text(locale).to_owned(),
        }
    }

    /// The tree it is drawn from, as [`drawn_from`] reads its text in the
    /// format it is written in — a page an install carries is Markdown —
    /// and its locale, English for a page.
    fn document(self) -> Option<nc_markdown::Document> {
        let (format, locale) = match self {
            Self::Page(_) => (nc_catalog::WikiFormat::Markdown, Locale::En),
            Self::Wiki(text, locale) => (text.format, locale),
        };
        drawn_from(format, &self.text(), locale)
    }
}

/// The tree a text written in `format` is drawn from, in `locale`: the one
/// the one reader reads a Markdown text into — none for a text outside the
/// subset, which the build that embedded it refuses first; a plain text's
/// lines as one block of preformatted text, as written, its last line ended;
/// and for a text written in Typst, which no reader of this window's reads, a
/// paragraph saying it is not drawn ([`Text::HelpNotDrawn`]) — never its
/// source passed off as a page.
fn drawn_from(
    format: nc_catalog::WikiFormat,
    text: &str,
    locale: Locale,
) -> Option<nc_markdown::Document> {
    match format {
        nc_catalog::WikiFormat::Markdown => nc_markdown::parse(text).ok(),
        nc_catalog::WikiFormat::PlainText => {
            let mut text = text.to_owned();
            if !text.ends_with('\n') {
                text.push('\n');
            }
            Some(nc_markdown::Document {
                blocks: vec![Block::Code { info: "", text }],
            })
        }
        nc_catalog::WikiFormat::Typst => Some(nc_markdown::Document {
            blocks: vec![Block::Paragraph(vec![Inline::Text(crate::text::said(
                Text::HelpNotDrawn,
                locale,
            ))])],
        }),
    }
}

/// What a page of the settings, the help or the dev pages is of, read from
/// its kind, its topic and the sub-pages it went into.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Topic {
    /// The settings list, the category it went into last named.
    Settings(Option<String>),
    /// One setting, by its name: `<setting>` of `settings.<setting>.set`.
    Setting(String),
    /// The help list.
    Help,
    /// A help page, or a dev page generated from a registry.
    Text(Source),
    /// The dev list.
    Dev,
    /// The registries page, or the entry of a registry it went into, by
    /// what that entry is chosen by.
    Registries(Option<String>),
    /// The page of the person's steps.
    History,
    /// The page of the person's agents, and the sub-page it went into last:
    /// a flow's, [`CREATE`] or [`GRANTING`] and an agent.
    Agents(Option<String>),
    /// A dev page over a read of `dev.`: the command, and where the page of
    /// rows starts, for a read that takes `from` and a page that went into
    /// one.
    Read {
        /// The command it reads.
        command: String,
        /// Where its rows start.
        from: Option<u64>,
    },
    /// A topic nothing is known by.
    Unknown,
}

/// The setting `command` sets, where it is `settings.<setting>.set`.
fn set_of(command: &str) -> Option<&str> {
    command
        .strip_prefix("settings.")?
        .strip_suffix(".set")
        .filter(|setting| !setting.is_empty() && !setting.contains('.'))
}

/// The read of the dev pages `command` is, by the topic it is opened on:
/// `<topic>` of `dev.<topic>.read`.
fn read_topic_of(command: &str) -> Option<&str> {
    command
        .strip_prefix("dev.")?
        .strip_suffix(".read")
        .filter(|topic| !topic.is_empty() && !topic.contains('.'))
}

/// Every setting the registry holds, each by its set: every
/// `settings.<setting>.set` whose read it holds too, in its order.
#[must_use]
pub fn settings_of(commands: &Commands) -> Vec<&Command> {
    commands
        .list()
        .iter()
        .filter(|command| {
            set_of(&command.name).is_some_and(|setting| {
                commands
                    .named(&format!("settings.{setting}.read"))
                    .is_some()
            })
        })
        .collect()
}

/// The categories the settings `settings` are listed under, each once: the
/// catalog's, in its order, then any other, in the order met.
fn categories_of(settings: &[&Command]) -> Vec<String> {
    let mut named: Vec<String> = Vec::new();
    for setting in settings {
        if setting.categories.is_empty() && !named.iter().any(|one| one == UNLISTED) {
            named.push(UNLISTED.to_owned());
        }
        for category in &setting.categories {
            if !named.contains(category) {
                named.push(category.clone());
            }
        }
    }
    let at = |name: &str| {
        nc_catalog::CATEGORIES
            .iter()
            .position(|category| category.name == name)
            .unwrap_or(usize::MAX)
    };
    named.sort_by_key(|name| at(name));
    named
}

/// Whether `setting` is listed under `category`.
fn is_under(setting: &Command, category: &str) -> bool {
    setting.categories.iter().any(|one| one == category)
        || (setting.categories.is_empty() && category == UNLISTED)
}

/// What `page` is of, over the commands `commands` the registry holds;
/// nothing for a page of another kind.
#[must_use]
pub fn topic_of(page: &Page, commands: &Commands) -> Option<Topic> {
    let topic = page.topic.as_deref();
    Some(match (page.kind, topic) {
        (Kind::Settings, None) => Topic::Settings(page.trail.last().cloned()),
        (Kind::Settings, Some(AGENTS)) => Topic::Agents(page.trail.last().cloned()),
        (Kind::Settings, Some(setting)) => Topic::Setting(setting.to_owned()),
        (Kind::Help, None) => Topic::Help,
        (Kind::Help, Some(topic)) => Source::page(topic)
            .or_else(|| Source::wiki(topic))
            .map_or(Topic::Unknown, Topic::Text),
        (Kind::Dev, None) => Topic::Dev,
        (Kind::Dev, Some(topic)) => {
            let read = format!("dev.{topic}.read");
            if let Some(command) = commands.named(&read) {
                Topic::Read {
                    from: is_paged(command)
                        .then(|| page.trail.last().and_then(|from| from.parse().ok()))
                        .flatten(),
                    command: read,
                }
            } else if topic == REGISTRIES {
                Topic::Registries(page.trail.last().cloned())
            } else if topic == HISTORY {
                Topic::History
            } else {
                topic
                    .strip_prefix("docs/")
                    .and_then(nc_pages::page)
                    .filter(|page| page.dev)
                    .map_or(Topic::Unknown, |page| Topic::Text(Source::Page(page.name)))
            }
        }
        _ => return None,
    })
}

/// Whether a read takes where its page of rows starts: its schema declares
/// `from`.
fn is_paged(command: &Command) -> bool {
    command
        .parameters
        .iter()
        .any(|parameter| parameter.name == "from")
}

/// The read a page of `topic` shows the answer of, with its arguments: a
/// setting's read, and a dev page's from where its rows start; nothing for a
/// page that reads nothing of the kernel's.
#[must_use]
pub fn read_of(topic: &Topic, commands: &Commands) -> Option<(String, Value)> {
    match topic {
        Topic::Setting(setting) => {
            let read = format!("settings.{setting}.read");
            commands
                .named(&format!("settings.{setting}.set"))
                .and(commands.named(&read))
                .map(|_| (read, empty()))
        }
        Topic::Read { command, from } => Some((
            command.clone(),
            from.map_or_else(empty, |from| {
                Value::object([("from", Value::Integer(i64::try_from(from).unwrap_or(0)))])
            }),
        )),
        Topic::History => commands
            .named(HISTORY_READ)
            .map(|_| (HISTORY_READ.to_owned(), empty())),
        Topic::Agents(_) => commands
            .named(AGENTS_READ)
            .map(|_| (AGENTS_READ.to_owned(), empty())),
        _ => None,
    }
}

/// The arguments of a read that takes none.
fn empty() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// Whether `command` is followed rather than paged ([`FOLLOWED`]).
#[must_use]
pub fn is_followed(command: &str) -> bool {
    FOLLOWED.contains(&command)
}

/// The read a followed page asks next: `command` from where the answer it
/// holds, `kept`, ended — its `next` — or from where the read starts.
#[must_use]
pub fn followed_from(command: &str, kept: Option<&Value>) -> (String, Value) {
    let next = kept.and_then(|kept| match kept {
        Value::Object(fields) => match fields.get("next") {
            Some(Value::Integer(next)) => Some(*next),
            _ => None,
        },
        _ => None,
    });
    (
        command.to_owned(),
        next.map_or_else(empty, |next| {
            Value::object([("from", Value::Integer(next))])
        }),
    )
}

/// What a followed page holds once `answer` arrived over what it held,
/// `kept`: every list of rows the answer holds after the same list held
/// before, its newest `[kernel] dev_page_max` rows kept, and every other
/// field the answer's.
#[must_use]
pub fn followed(kept: Option<&Value>, answer: Value) -> Value {
    let Some(Value::Object(before)) = kept else {
        return answer;
    };
    let Some(mut after) = answer.clone().into_object() else {
        return answer;
    };
    let most = usize::try_from(nc_catalog::KERNEL.dev_page_max).unwrap_or(usize::MAX);
    for (name, value) in &mut after {
        if let (Some(Value::Array(earlier)), Value::Array(later)) = (before.get(name), &*value) {
            let mut rows = earlier.clone();
            rows.extend(later.iter().cloned());
            let cut = rows.len().saturating_sub(most);
            *value = Value::Array(rows.split_off(cut));
        }
    }
    Value::Object(after)
}

/// What the window holds of the read one place's page shows: which page,
/// the read it wants, what came of it, and whether it is to be asked.
///
/// **A read is asked when its page is first shown, and again only when what
/// it answers may have moved**: once a command the window ran has ended, once
/// the keys in force were written, the interface's settings moved or a unit
/// of work closed anywhere — a step made from the CLI, an agent's session or
/// a plugin's timer, an agent made or ended elsewhere ([`Kept::stale`]) —
/// and, for a followed read, every [`FOLLOWS_EVERY`] from where its last
/// answer ended — one in flight at a time, so a page never asks faster than
/// its daemon answers. **A grant it lists passing its `valid_until` asks
/// nothing**: `agents.list` answers a grant until it is ended, its time up or
/// not, so what moves then is what its page draws, drawn again at that moment
/// ([`Kept::lapsed`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kept {
    /// The page whose read this is.
    page: Option<u64>,
    /// The read it wants, as its command and its arguments' canonical text.
    wanted: Option<(String, String)>,
    /// What its read came to last.
    answer: Option<Answer>,
    /// Whether a read is in flight.
    waiting: bool,
    /// Whether it is to be read again.
    stale: bool,
    /// When it was last asked.
    asked: Option<std::time::Instant>,
    /// The key capture whose chord the window ran a set for, by its path,
    /// and that set, until the set has ended ([`Kept::capturing`]).
    capturing: Option<(String, String)>,
    /// The chord a key capture recorded that the kernel refused last, while
    /// no chord recorded since was set ([`Kept::ran`]).
    refused: Option<Refusal>,
    /// How many refusals of a capture's chord this page was told of.
    refusals: u64,
    /// The command the last task of a flow the page went into ran, until it
    /// has ended ([`Kept::finishing`]).
    finishing: Option<String>,
    /// When what its page draws next changes with the clock alone: the
    /// earliest moment a grant its answer lists, still live when it was last
    /// drawn, passes its `valid_until` ([`holds_until`]) — on this machine's
    /// monotonic clock, which the loop is woken by ([`Kept::lapses`]), and on
    /// the wall clock, in milliseconds since the Unix epoch, which its page
    /// draws a grant's time by ([`Kept::lapsed`]).
    lapses: Option<(std::time::Instant, u64)>,
}

/// A chord a key capture recorded that the kernel refused: drawn on the
/// capture as its `refusal`, the capture drawn anew so it shows the chord in
/// force again (`NOCTUA.md §12.15`) — **the design system's script draws what
/// it recorded until the caller writes a value**, and a refusal writes the
/// value the read answered before, which is no change of the capture's own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// The capture's path.
    pub path: String,
    /// The refusal, as the info line said it.
    pub said: String,
    /// Which refusal of its page's it is, counted from 1: what draws each one
    /// anew, the same refusal again among them.
    pub count: u64,
}

impl Kept {
    /// What its read came to last.
    #[must_use]
    pub const fn answer(&self) -> Option<&Answer> {
        self.answer.as_ref()
    }

    /// It is to be read again: what it answers may have moved.
    pub const fn stale(&mut self) {
        self.stale = true;
    }

    /// When its page is to be drawn again with no read: the moment the
    /// earliest grant its answer lists, still live when the page was last
    /// drawn, passes its `valid_until`, from which its page draws that grant
    /// as expired ([`agents_of`]), on this machine's monotonic clock; none
    /// where its answer lists no grant still live.
    #[must_use]
    pub const fn lapses(&self) -> Option<std::time::Instant> {
        match self.lapses {
            Some((lapses, _)) => Some(lapses),
            None => None,
        }
    }

    /// Whether its page is to be drawn again at `now`, which the wall clock
    /// reads as `now_ms`, because a grant its answer lists has passed its
    /// `valid_until` since the page was last drawn ([`Kept::lapses`]) — the
    /// next such moment then held, among the grants still live at `now_ms`
    /// alone. **Nothing is read again for it**: `agents.list` answers a grant
    /// until it is ended, its time up or not, so a read asked as a grant
    /// lapses answers what is held, and one asked while a grant held is past
    /// its time would be asked again each time it answered, for as long as
    /// its page is in front, each a dispatch the journal records. **Either
    /// clock reaching that moment draws it**: a machine asleep stops the
    /// monotonic clock and not the wall clock the page draws a grant's time
    /// by, so a grant whose time passed while it slept is drawn as expired at
    /// the first turn after it woke ([`LAPSES_LOOKED_EVERY`]), not once the
    /// monotonic clock has made up the time it slept — and a wall clock set
    /// back draws the page as it stands, the moment then held anew.
    pub fn lapsed(&mut self, now_ms: u64, now: std::time::Instant) -> bool {
        if self
            .lapses
            .is_none_or(|(lapses, until)| now < lapses && now_ms < until)
        {
            return false;
        }
        self.lapses = self.lapse_after(now_ms, now);
        true
    }

    /// When the earliest grant its answer lists still live at `now_ms` — the
    /// moment `now` on this machine's monotonic clock — passes its
    /// `valid_until`, on the monotonic clock and on the wall clock; none
    /// where it lists none, or one this machine's clock cannot reach.
    fn lapse_after(
        &self,
        now_ms: u64,
        now: std::time::Instant,
    ) -> Option<(std::time::Instant, u64)> {
        match &self.answer {
            Some(Answer::Answered(value)) => holds_until(value, now_ms).and_then(|until| {
                now.checked_add(Duration::from_millis(until - now_ms))
                    .map(|lapses| (lapses, until))
            }),
            _ => None,
        }
    }

    /// The chord a key capture recorded that the kernel refused last, while
    /// no chord recorded since was set.
    #[must_use]
    pub const fn refusal(&self) -> Option<&Refusal> {
        self.refused.as_ref()
    }

    /// The window ran `command`, a set, for the chord the key capture at
    /// `path` recorded: what comes of it is that capture's.
    pub fn capturing(&mut self, path: &str, command: &str) {
        self.capturing = Some((path.to_owned(), command.to_owned()));
    }

    /// The page whose read this is.
    #[must_use]
    pub const fn page(&self) -> Option<u64> {
        self.page
    }

    /// The window ran `command` for the last task of a flow the page went
    /// into: once it ended unrefused, the page goes back from the flow
    /// ([`Kept::ran`]).
    pub fn finishing(&mut self, command: &str) {
        self.finishing = Some(command.to_owned());
    }

    /// What `word`, said on `view` — the page whose read this holds — runs:
    /// the command [`runs`] finds over the answer held, a key capture's set
    /// noted as that capture's ([`Kept::capturing`]) and a flow's last task's
    /// command as the flow's ([`Kept::finishing`]). **A flow's last task
    /// finished again while the command its finish ran has not ended runs
    /// nothing**: two Enters, or Enter and a press of Continue, said before
    /// the first ran and the page went back from the flow, make one agent and
    /// one grant, not two — and a finish the kernel refused, which ends that
    /// command, may be said again once put right.
    pub fn word_runs(&mut self, view: &View, word: &Word) -> Option<(String, Value)> {
        let finish = matches!(
            word,
            Word::Flow {
                act: Flowed::Finish(_),
                ..
            }
        );
        if finish && self.finishing.is_some() {
            return None;
        }
        let (command, arguments) = runs(view, self.answer(), word)?;
        if let Word::Captured { path, .. } = word {
            self.capturing(path, &command);
        }
        if finish {
            self.finishing(&command);
        }
        Some((command, arguments))
    }

    /// A command the window ran, `command`, has ended — refused, as the info
    /// line said, where `refused` holds what it said: it is stale, since what
    /// it answers may have moved; and where it was the set a key capture's
    /// chord ran, the refusal is that capture's, or none stands once the set
    /// was not refused. **Whether a binding was added**: the set the capture
    /// that adds one ran, not refused — which the page then goes back from
    /// the command it chose, so the row that adds is ready for the next —
    /// **and whether a flow was finished**: the command its last task ran,
    /// not refused, which the page goes back from as well, a refused one
    /// leaving the flow where it stood to be put right.
    pub fn ran(&mut self, command: &str, refused: Option<&str>) -> bool {
        self.stale();
        if self
            .finishing
            .take_if(|finishing| finishing == command)
            .is_some()
        {
            return refused.is_none();
        }
        let Some((path, _)) = self.capturing.take_if(|(_, set)| set == command) else {
            return false;
        };
        let added = refused.is_none() && path.ends_with(&format!(".{ADD}"));
        self.refused = refused.map(|said| {
            self.refusals += 1;
            Refusal {
                path,
                said: said.to_owned(),
                count: self.refusals,
            }
        });
        added
    }

    /// What to ask now for `page`, whose read is `wanted`, at `now`: the read
    /// where the page or the read it wants is not the one held, or it is
    /// stale; for a followed read, the read from where its last answer ended,
    /// once it was asked [`FOLLOWS_EVERY`] ago or it is stale — **never from
    /// its start again while it holds an answer**, which would draw every line
    /// it holds a second time; and nothing while one is in flight, or for a
    /// page that wants none — which forgets what was held.
    pub fn next(
        &mut self,
        page: Option<u64>,
        wanted: Option<(String, Value)>,
        now: std::time::Instant,
    ) -> Option<(String, Value)> {
        let Some((command, arguments)) = wanted else {
            *self = Self::default();
            return None;
        };
        let key = (command.clone(), arguments.to_canonical());
        if self.page != page || self.wanted.as_ref() != Some(&key) {
            *self = Self {
                page,
                wanted: Some(key),
                ..Self::default()
            };
        } else {
            let followed_due = is_followed(&command)
                && self
                    .asked
                    .is_some_and(|asked| now.duration_since(asked) >= FOLLOWS_EVERY);
            if self.waiting || !(self.stale || self.asked.is_none() || followed_due) {
                return None;
            }
        }
        let asked = if is_followed(&command) {
            let kept = match &self.answer {
                Some(Answer::Answered(value)) => Some(value),
                _ => None,
            };
            followed_from(&command, kept)
        } else {
            (command, arguments)
        };
        self.waiting = true;
        self.stale = false;
        self.asked = Some(now);
        Some(asked)
    }

    /// What the read of `command` for `page` came to: `answer`, or none where
    /// no daemon answered, which asks it again; whether it is the read held,
    /// and so changes what the page draws.
    pub fn answered(&mut self, page: u64, command: &str, answer: Option<Answer>) -> bool {
        if self.page != Some(page)
            || self
                .wanted
                .as_ref()
                .is_none_or(|(wanted, _)| wanted != command)
        {
            return false;
        }
        self.waiting = false;
        let Some(answer) = answer else {
            self.stale = true;
            return false;
        };
        self.answer = Some(match (answer, self.answer.take()) {
            (Answer::Answered(value), Some(Answer::Answered(before))) if is_followed(command) => {
                Answer::Answered(followed(Some(&before), value))
            }
            (answer, _) => answer,
        });
        self.lapses = self.lapse_after(crate::host::now_ms(), std::time::Instant::now());
        true
    }
}

/// What the clock alone moved of the reads the window holds for its pages
/// ([`lapsed_in`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lapsed {
    /// Whether the window draws its pages again now: a grant one of them
    /// lists passed its `valid_until` since it was last drawn.
    pub draws: bool,
    /// When the event loop is to wake next, at the latest, for a grant one of
    /// them lists still live: none where none is.
    pub due: Option<std::time::Instant>,
}

/// What the clock alone moved of `pages`, the reads each place's page holds,
/// at `now`, which the wall clock reads as `now_ms` — **the window's step of
/// its loop for a grant passing its time** (`crate::host`): whether it draws
/// its pages again, one of them having lapsed ([`Kept::lapsed`]) — every page
/// asked, none skipped once one lapsed, so each holds its own next moment —
/// and when the loop is woken next for one ([`Kept::lapses`]), the earliest
/// among them, and no later than [`LAPSES_LOOKED_EVERY`] from `now`, so a
/// grant whose time passed while the machine slept is met by the wall clock
/// soon after it woke. Nothing is read for either.
#[must_use]
pub fn lapsed_in(pages: &mut [Kept], now_ms: u64, now: std::time::Instant) -> Lapsed {
    let mut draws = false;
    for kept in pages.iter_mut() {
        draws |= kept.lapsed(now_ms, now);
    }
    Lapsed {
        draws,
        due: pages.iter().filter_map(Kept::lapses).min().map(|due| {
            now.checked_add(LAPSES_LOOKED_EVERY)
                .map_or(due, |looked| due.min(looked))
        }),
    }
}

/// The earliest moment after `now_ms` that `answer` names a grant live until
/// — every `valid_until` it holds, at any depth, read as `nc_authz::datetime`
/// writes one ([`moment_ms`]) — in milliseconds since the Unix epoch; none
/// where it names none still ahead, **a moment already past counting for
/// nothing**, so a grant held past its time never comes due again.
#[must_use]
pub fn holds_until(answer: &Value, now_ms: u64) -> Option<u64> {
    match answer {
        Value::Object(fields) => fields
            .iter()
            .filter_map(|(name, value)| match (name.as_str(), value) {
                ("valid_until", Value::Text(moment)) => {
                    moment_ms(moment).filter(|until| *until > now_ms)
                }
                (_, value) => holds_until(value, now_ms),
            })
            .min(),
        Value::Array(values) => values
            .iter()
            .filter_map(|value| holds_until(value, now_ms))
            .min(),
        _ => None,
    }
}

/// A moment as `nc_authz::datetime` writes one — RFC 3339 in UTC,
/// `YYYY-MM-DDTHH:MM:SS`, a `.` and its milliseconds where it writes them,
/// and `Z` — in milliseconds since the Unix epoch; none for any other text,
/// or a moment before the epoch, which no grant holds.
///
/// The calendar is Howard Hinnant's days-from-civil, the inverse of the one
/// `nc_authz::datetime` writes by.
#[must_use]
pub fn moment_ms(moment: &str) -> Option<u64> {
    let digits = |text: &str| -> Option<u64> {
        (!text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .then(|| text.parse().ok())
            .flatten()
    };
    let rest = moment.strip_suffix('Z')?;
    let (date, time) = rest.split_once('T')?;
    let (time, millis) = match time.split_once('.') {
        Some((time, millis)) if millis.len() == 3 => (time, digits(millis)?),
        Some(_) => return None,
        None => (time, 0),
    };
    let [year, month, day] = date.split('-').collect::<Vec<_>>()[..] else {
        return None;
    };
    let [hours, minutes, seconds] = time.split(':').collect::<Vec<_>>()[..] else {
        return None;
    };
    if year.len() < 4
        || [month, day, hours, minutes, seconds]
            .iter()
            .any(|two| two.len() != 2)
    {
        return None;
    }
    let (year, month, day) = (digits(year)?, digits(month)?, digits(day)?);
    let (hours, minutes, seconds) = (digits(hours)?, digits(minutes)?, digits(seconds)?);
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hours > 23
        || minutes > 59
        || seconds > 59
    {
        return None;
    }
    let shifted = if month <= 2 {
        year.checked_sub(1)?
    } else {
        year
    };
    let era = shifted / 400;
    let of_era = shifted - era * 400;
    let of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = of_era * 365 + of_era / 4 - of_era / 100 + of_year;
    let days = (era * 146_097 + day_of_era).checked_sub(719_468)?;
    let within = ((hours * 60 + minutes) * 60 + seconds) * 1_000 + millis;
    days.checked_mul(86_400_000)?.checked_add(within)
}

/// What a read the window asked came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// The kernel answered this.
    Answered(Value),
    /// The kernel refused it, as the window says the refusal: its code and
    /// its message in the window's locale.
    Refused(String),
}

/// One entry of a list a page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// What it is, as the page's events carry it.
    pub value: String,
    /// Its name.
    pub label: String,
    /// Its second line.
    pub detail: Option<String>,
    /// Whether it is the one the list holds as chosen.
    pub selected: bool,
    /// Each word's hits on its name, in `MatchText`'s grammar; none while nothing is filtered.
    pub hits: Option<String>,
    /// The characters of its second line each word matched: a field a word
    /// matched elsewhere, drawn there (`crate::commands::marked`).
    pub detail_hits: Option<String>,
    /// Whether the prompt walks it: the row a send of the prompt opens
    /// (`crate::host::walked`).
    pub active: bool,
}

/// An entry of a list a page shows, and the fields it is found by, each with
/// its role: its names in every language, and its tags.
type Findable = (Entry, Vec<(nc_fuzzy::Role, String)>);

/// The entries of `listed` the prompt's text `typed` finds ([`filter_of`]).
///
/// The list gives them in its order; they are found best first, each with
/// the characters every word matched on its name and every field a word
/// matched elsewhere drawn after its second line (`crate::commands::marked`)
/// — by the one fuzzy core, as every list the prompt filters is (`NOCTUA.md
/// §12.4`) — and every one, in their order and unmarked, for an empty text.
fn filtered(listed: &[Findable], typed: &str) -> Vec<Entry> {
    let items: Vec<nc_fuzzy::Item> = listed
        .iter()
        .map(|(_, fields)| {
            nc_fuzzy::Item::new(fields.iter().map(|(role, text)| (*role, text.as_str())))
        })
        .collect();
    crate::commands::found_among(typed, &items)
        .into_iter()
        .filter_map(|(at, matched)| {
            let (entry, fields) = listed.get(at)?;
            let texts: Vec<&str> = fields.iter().map(|(_, text)| text.as_str()).collect();
            let marked = crate::commands::marked(
                matched.as_ref(),
                &texts,
                (&entry.label, entry.detail.as_deref()),
            );
            Some(Entry {
                hits: marked.hits,
                detail: marked.detail,
                detail_hits: marked.detail_hits,
                ..entry.clone()
            })
        })
        .collect()
}

/// The fields `command` is found by, as `kernel.find` finds it: its dotted
/// name, its display name in each locale and its tags in each
/// (`crate::commands::fields_of`).
fn command_fields(command: &Command) -> Vec<(nc_fuzzy::Role, String)> {
    crate::commands::fields_of(command)
        .into_iter()
        .map(|(role, text)| (role, text.to_owned()))
        .collect()
}

/// One field of a setting's page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Field {
    /// One of a closed set of words.
    Choice {
        /// Where it is in the read's answer: its property, or a row's.
        path: String,
        /// What it is called.
        label: String,
        /// Each word, and what it is called.
        choices: Vec<(String, String)>,
        /// The word in force.
        chosen: Option<String>,
    },
    /// A yes or a no.
    Toggle {
        /// Where it is.
        path: String,
        /// What it is called.
        label: String,
        /// Whether it is on.
        on: bool,
    },
    /// A key or a chord, recorded by pressing it.
    Capture {
        /// Where it is.
        path: String,
        /// What it is called.
        label: String,
        /// The chord or the key in force.
        value: String,
        /// Whether recording none takes the row it is in away.
        removable: bool,
        /// The refusal of the chord it recorded last, as said, and which
        /// refusal of its page's it is ([`Refusal`]); none where none stands.
        refused: Option<(String, u64)>,
        /// What each warning the keys in force raise about it says, drawn
        /// under it (`warned_on`).
        warned: Vec<String>,
    },
    /// What a field holds that a person does not change here.
    Shown {
        /// What it is called.
        label: String,
        /// What it holds.
        value: String,
    },
    /// A list of objects, each a row of its own fields.
    Rows {
        /// Where it is in the read's answer: its property.
        path: String,
        /// What it is called.
        label: String,
        /// Each row: what it is called, and its fields.
        rows: Vec<(String, Vec<Self>)>,
        /// Where it is a table of keys, the row that adds a binding to it
        /// (`adding_to`).
        add: Option<Box<Adding>>,
    },
    /// What each warning the keys in force raise says that the page has no
    /// capture or row for, drawn after its fields (`warned_on`).
    Warnings(Vec<String>),
}

/// The row that adds a binding to a table of keys (`NOCTUA.md §12.15`): a
/// command chosen from a list the prompt filters, then the key a capture
/// records for it, and the table set whole with the new binding after its
/// last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Adding {
    /// The commands a binding may be added for, the first [`LISTED_MAX`] the
    /// prompt's text finds, the one chosen marked.
    pub commands: Vec<Entry>,
    /// How many the prompt's text finds in all.
    pub found: usize,
    /// The command chosen, by its name: the sub-page the setting's page went
    /// into last, where it is one of them.
    pub chosen: Option<String>,
    /// Whether a row of the table says whether the chord modifier is held as
    /// well, which a row added does not.
    pub with_chord: bool,
    /// The capture that records the key, once a command is chosen.
    pub capture: Option<Box<Field>>,
}

/// What one page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shows {
    /// The settings list.
    Settings {
        /// Its heading.
        heading: String,
        /// The categories list's name.
        label: String,
        /// The categories, the one chosen marked.
        categories: Vec<Entry>,
        /// The settings list's name: the chosen category's.
        listed: String,
        /// The settings of the category chosen.
        settings: Vec<Entry>,
    },
    /// One setting.
    Setting {
        /// Its name, its set's display name.
        title: String,
        /// Its set's line.
        line: String,
        /// Its fields, once its read answered; the refusal, where it was
        /// refused.
        form: Option<Result<Vec<Field>, String>>,
        /// What it says of the labels its keys are drawn with, where it
        /// records a key and the layout gave the window none for some
        /// ([`View::labelled`]).
        labels: Option<String>,
    },
    /// A list of pages: the help list or the dev list.
    Listed {
        /// The kind of page an entry opens: `help` or `dev`.
        kind: &'static str,
        /// Its heading.
        heading: String,
        /// The pages.
        entries: Vec<Entry>,
    },
    /// A help page, or a generated dev page.
    Text(Source),
    /// The registries page.
    Registries {
        /// Its heading, and its list's name.
        heading: String,
        /// The entries it lists: the first [`LISTED_MAX`] the prompt's text
        /// finds, best first.
        found: Vec<Found>,
        /// How many entries the prompt's text finds in all.
        count: usize,
        /// The entry drawn whole beside the list, where the window is wide
        /// enough: the one the system's keyboard is on, or the first listed.
        whole: Option<Registered>,
    },
    /// One entry of a registry, alone.
    Registered(Registered),
    /// The page of the person's steps.
    History {
        /// Its heading.
        heading: String,
        /// What it shows of the steps, once `kernel.history` answered; the
        /// refusal, where it was refused.
        steps: Option<Result<Stepped, String>>,
    },
    /// The page of the person's agents.
    Agents {
        /// Its heading.
        heading: String,
        /// Every agent they made, once `agents.list` answered; the refusal,
        /// where it was refused.
        listed: Option<Result<Vec<Agent>, String>>,
        /// The flow the page went into, where it went into one.
        flowing: Option<Flowing>,
    },
    /// A dev page over a read.
    Read {
        /// Its read's display name.
        title: String,
        /// Its answer, once it answered; the refusal, where it was refused.
        answer: Option<Result<Value, String>>,
        /// Whether it is followed.
        follows: bool,
        /// Where the next page of rows starts, for a paged read whose answer
        /// filled its page.
        next: Option<u64>,
        /// Whether the page went into a page of rows it can go back from.
        back: bool,
    },
    /// Nothing known.
    Unknown(String),
}

/// One page of the settings, the help or the dev pages, as one place draws it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// Where it is drawn.
    pub place: Place,
    /// The page.
    pub page: u64,
    /// Its kind.
    pub kind: Kind,
    /// The locale it is drawn in.
    pub locale: Locale,
    /// The setting it is of, where it is one setting's.
    pub setting: Option<String>,
    /// Whether the prompt's text filters its lists: they then say that
    /// nothing matches, where nothing does.
    pub filtering: bool,
    /// What it shows.
    pub shows: Shows,
}

/// What a word of `setting` is called in `locale` ([`WORDS`]).
fn word_said(setting: &str, word: &str, locale: Locale) -> String {
    if let Some((.., text)) = WORDS
        .iter()
        .find(|(named, written, _)| *named == setting && *written == word)
    {
        return crate::text::said(*text, locale);
    }
    Locale::ALL
        .iter()
        .find(|one| one.tag() == word)
        .map_or_else(|| word.to_owned(), |one| one.name().to_owned())
}

/// The texts of `command` in `locale`: its display name and its line, its
/// name where the registry gives none.
fn texts_of(command: Option<&Command>, name: &str, locale: Locale) -> (String, String) {
    command
        .and_then(|command| command.texts(locale))
        .map_or_else(
            || (name.to_owned(), String::new()),
            |texts| (texts.title.clone(), texts.line.clone()),
        )
}

/// The fields of `setting`'s page: each property of its set's argument
/// schema, `schema`, over what its read answered, `answer`, named in
/// `locale` — `label` naming a field of the whole object.
#[must_use]
pub fn fields(
    setting: &str,
    schema: &Value,
    answer: &Value,
    (label, locale): (&str, Locale),
) -> Vec<Field> {
    let Some(Value::Object(properties)) = field(schema, "properties") else {
        return Vec::new();
    };
    properties
        .iter()
        .map(|(name, property)| {
            drawn_as(
                setting,
                (name, property),
                field(answer, name),
                (name.as_str(), label, locale),
            )
        })
        .collect()
}

/// The field `key` of `value`, where it is an object holding one.
fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(fields) => fields.get(key),
        _ => None,
    }
}

/// What a value is, as text: a word as written, a number, true or false;
/// anything else as canonical JSON writes it.
fn text_of(value: Option<&Value>) -> String {
    match value {
        None | Some(Value::Null) => String::new(),
        Some(Value::Text(text)) => text.clone(),
        Some(Value::Integer(number)) => number.to_string(),
        Some(Value::Bool(on)) => on.to_string(),
        Some(other) => other.to_canonical(),
    }
}

/// How the property `name` of `setting`'s schema, `property`, is drawn over
/// what is in force, `held`: at `path`, called `label` in `locale`.
fn drawn_as(
    setting: &str,
    (name, property): (&str, &Value),
    held: Option<&Value>,
    (path, label, locale): (&str, &str, Locale),
) -> Field {
    let kind = field(property, "type");
    let words = match field(property, "enum") {
        Some(Value::Array(words)) => words
            .iter()
            .filter_map(|word| match word {
                Value::Text(word) => Some(word.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    match kind {
        Some(Value::Text(kind)) if kind == "boolean" => Field::Toggle {
            path: path.to_owned(),
            label: label.to_owned(),
            on: matches!(held, Some(Value::Bool(true))),
        },
        Some(Value::Text(kind)) if kind == "string" && !words.is_empty() => Field::Choice {
            path: path.to_owned(),
            label: label.to_owned(),
            choices: words
                .iter()
                .map(|word| (word.clone(), word_said(setting, word, locale)))
                .collect(),
            chosen: Some(text_of(held)).filter(|word| words.contains(word)),
        },
        Some(Value::Text(kind)) if kind == "string" && CAPTURED.contains(&name) => Field::Capture {
            path: path.to_owned(),
            label: label.to_owned(),
            value: text_of(held),
            removable: path.contains('.'),
            refused: None,
            warned: Vec::new(),
        },
        Some(Value::Text(kind)) if kind == "string" && name == MODIFIER => Field::Choice {
            path: path.to_owned(),
            label: label.to_owned(),
            choices: nc_schema::keys::Modifier::ALL
                .iter()
                .map(|modifier| {
                    (
                        modifier.word().to_owned(),
                        modifier.written_for(crate::keys::keyboard()).to_owned(),
                    )
                })
                .collect(),
            chosen: Some(text_of(held)),
        },
        Some(Value::Text(kind)) if kind == "array" => Field::Rows {
            path: path.to_owned(),
            label: label.to_owned(),
            rows: rows_of(setting, property, held, (path, locale)),
            add: None,
        },
        _ => Field::Shown {
            label: label.to_owned(),
            value: text_of(held),
        },
    }
}

/// Each row of the list of objects `held` holds, drawn from the schema of
/// its items in `property`: what it is called — the display name of the
/// command it binds, where it names one — and its fields, each at its path
/// under `path`, in `locale`.
fn rows_of(
    setting: &str,
    property: &Value,
    held: Option<&Value>,
    (path, locale): (&str, Locale),
) -> Vec<(String, Vec<Field>)> {
    let items = field(property, "items")
        .and_then(|items| field(items, "properties"))
        .cloned()
        .and_then(Value::into_object);
    let (Some(Value::Array(rows)), Some(properties)) = (held, items) else {
        return Vec::new();
    };
    rows.iter()
        .enumerate()
        .map(|(at, row)| {
            let command = text_of(field(row, "command"));
            let named = if command.is_empty() {
                at.to_string()
            } else {
                title_of(&command, locale)
            };
            // **The row's command first**, so whatever else the row holds is
            // read after what it binds, and a yes or a no named by it.
            let mut ordered: Vec<(&String, &Value)> = properties.iter().collect();
            ordered.sort_by_key(|(inner, _)| *inner != "command");
            let cells = ordered
                .into_iter()
                .map(|(inner, schema)| {
                    if inner == "command" {
                        return Field::Shown {
                            label: named.clone(),
                            value: command.clone(),
                        };
                    }
                    let called = if field(schema, "type") == Some(&Value::text("boolean")) {
                        crate::text::said_with(
                            Text::SettingsWithChord,
                            locale,
                            &[("command", &named)],
                        )
                    } else {
                        named.clone()
                    };
                    drawn_as(
                        setting,
                        (inner, schema),
                        field(row, inner),
                        (&format!("{path}.{at}.{inner}"), &called, locale),
                    )
                })
                .collect();
            (named, cells)
        })
        .collect()
}

/// What `topic` shows, as `page` drawn in `place` and in `locale`, with the
/// commands `commands` the registry holds, what its read came to, `answer`,
/// the refusal of a key capture's chord that stands on it, `refusal`, what
/// the prompt filters a list by, `typed` ([`filter_of`]), and what the
/// system's keyboard is on, `selected`.
#[must_use]
pub fn view(
    (page, topic): (&Page, &Topic),
    place: Place,
    commands: &Commands,
    (answer, refusal): (Option<&Answer>, Option<&Refusal>),
    (typed, selected): (&str, Option<&str>),
    locale: Locale,
) -> View {
    let refused = |answer: Option<&Answer>| match answer {
        Some(Answer::Refused(said)) => Some(Err(said.clone())),
        Some(Answer::Answered(value)) => Some(Ok(value.clone())),
        None => None,
    };
    let mut setting = None;
    let shows = match topic {
        Topic::Settings(within) => settings_shown(within.as_deref(), commands, typed, locale),
        Topic::Setting(name) => {
            setting = Some(name.clone());
            let set = commands.named(&format!("settings.{name}.set"));
            let (title, line) = texts_of(set, name, locale);
            let schema = set
                .and_then(|set| nc_canon::parse(&set.schema).ok())
                .unwrap_or(Value::Null);
            Shows::Setting {
                form: refused(answer).map(|read| {
                    read.map(|value| {
                        let mut drawn = fields(name, &schema, &value, (&title, locale));
                        warned_on(&mut drawn, &warnings_of(&value, locale));
                        adding_to(
                            &mut drawn,
                            &schema,
                            (commands, typed, page.trail.last().map(String::as_str)),
                            locale,
                        );
                        if let Some(standing) = refusal {
                            marked(&mut drawn, standing);
                        }
                        drawn
                    })
                }),
                title,
                line,
                labels: None,
            }
        }
        Topic::Help => help_shown(typed, locale),
        Topic::Dev => dev_shown(commands, typed, locale),
        Topic::Text(source) => Shows::Text(*source),
        Topic::Registries(None) => {
            let (found, count) = found(typed, LISTED_MAX);
            let whole = found
                .iter()
                .find(|one| Some(one.entry.value.as_str()) == selected)
                .or_else(|| found.first())
                .map(|one| one.entry.clone());
            Shows::Registries {
                heading: crate::text::said(Text::PageRegistries, locale),
                found,
                count,
                whole,
            }
        }
        Topic::Registries(Some(value)) => registered()
            .iter()
            .find(|entry| entry.value == *value)
            .map_or_else(
                || Shows::Unknown(crate::text::said(Text::PageNothing, locale)),
                |entry| Shows::Registered(entry.clone()),
            ),
        Topic::Read { command, from } => {
            let paged = commands.named(command).is_some_and(is_paged) && !is_followed(command);
            let answer = refused(answer);
            let next = match &answer {
                Some(Ok(value)) if paged => match field(value, "next") {
                    Some(Value::Integer(next)) if filled(value, *from) => u64::try_from(*next).ok(),
                    _ => None,
                },
                _ => None,
            };
            Shows::Read {
                title: texts_of(commands.named(command), command, locale).0,
                answer,
                follows: is_followed(command),
                next,
                back: paged && from.is_some(),
            }
        }
        Topic::History => Shows::History {
            heading: crate::text::said(Text::PageHistory, locale),
            steps: refused(answer).map(|read| read.map(|value| stepped(&value, locale))),
        },
        Topic::Agents(within) => agents_shown(
            (within.as_deref(), page.flow.as_ref()),
            refused(answer),
            commands,
            locale,
        ),
        Topic::Unknown => Shows::Unknown(crate::text::said(Text::PageNothing, locale)),
    };
    View {
        place,
        page: page.id,
        kind: page.kind,
        locale,
        setting,
        filtering: filters(typed),
        shows,
    }
}

/// Whether the prompt's text `typed` filters a list: it holds a word, or is
/// past the core's bound, which finds nothing.
#[must_use]
pub fn filters(typed: &str) -> bool {
    !nc_fuzzy::Query::parse(typed).is_ok_and(|query| query.is_empty())
}

/// What the lists a page draws are, to the prompt that filters them, and the
/// row it walks among them (`crate::host::walked`).
impl View {
    /// Every list it draws.
    ///
    /// Each by its name and the values of its rows in their order: the
    /// settings list's categories and settings, the help or the dev list's
    /// pages, and the registries page's entries.
    #[must_use]
    pub fn lists(&self) -> Vec<(String, Vec<String>)> {
        let values = |entries: &[Entry]| entries.iter().map(|entry| entry.value.clone()).collect();
        match &self.shows {
            Shows::Settings {
                categories,
                settings,
                ..
            } => vec![
                (list_name(self.place, &Part::Categories), values(categories)),
                (list_name(self.place, &Part::Settings), values(settings)),
            ],
            Shows::Listed { entries, .. } => {
                vec![(list_name(self.place, &Part::Pages), values(entries))]
            }
            Shows::Registries { found, .. } => vec![(
                list_name(self.place, &Part::Registries),
                found.iter().map(|one| one.entry.value.clone()).collect(),
            )],
            Shows::Setting {
                form: Some(Ok(fields)),
                ..
            } => fields
                .iter()
                .filter_map(|field| match field {
                    Field::Rows {
                        path,
                        add: Some(add),
                        ..
                    } => Some((
                        list_name(self.place, &Part::Adding(path.clone())),
                        values(&add.commands),
                    )),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    /// The row `value` of its list named `list` marked as the one the prompt
    /// walks, and no other row of it.
    pub fn walk(&mut self, list: &str, value: &str) {
        let walked = |entries: &mut [Entry]| {
            for entry in entries {
                entry.active = entry.value == value;
            }
        };
        let place = self.place;
        match &mut self.shows {
            Shows::Settings {
                categories,
                settings,
                ..
            } => {
                if list == list_name(place, &Part::Categories) {
                    walked(categories);
                } else if list == list_name(place, &Part::Settings) {
                    walked(settings);
                }
            }
            Shows::Listed { entries, .. } if list == list_name(place, &Part::Pages) => {
                walked(entries);
            }
            Shows::Registries { found, .. } if list == list_name(place, &Part::Registries) => {
                for one in found {
                    one.active = one.entry.value == value;
                }
            }
            Shows::Setting {
                form: Some(Ok(fields)),
                ..
            } => {
                for field in fields {
                    if let Field::Rows {
                        path,
                        add: Some(add),
                        ..
                    } = field
                        && list == list_name(place, &Part::Adding(path.clone()))
                    {
                        walked(&mut add.commands);
                    }
                }
            }
            _ => {}
        }
    }

    /// What the page says, where it records a key, of the labels its keys
    /// are drawn with, as `labels` — what the window read of the keyboard's
    /// layout — leaves them ([`labels_said`]).
    pub fn labelled(&mut self, labels: &nc_platform::keyboard::Labels) {
        let locale = self.locale;
        if let Shows::Setting {
            form: Some(Ok(fields)),
            labels: said,
            ..
        } = &mut self.shows
            && records_a_key(fields)
        {
            *said = labels_said(labels, locale);
        }
    }
}

/// What the page `view` draws declares of itself for the modeline
/// (`NOCTUA.md §12.5`): its kind's glyph, and its title — its heading, a
/// setting's or a read's display name, or the title of the page it draws —
/// and nothing for a topic nothing is known by.
#[must_use]
pub fn identity(view: &View) -> Option<crate::footer::Identity> {
    let title = match &view.shows {
        Shows::Settings { heading, .. }
        | Shows::Listed { heading, .. }
        | Shows::Registries { heading, .. }
        | Shows::History { heading, .. }
        | Shows::Agents { heading, .. } => heading.clone(),
        Shows::Registered(entry) => entry.name.clone(),
        Shows::Setting { title, .. } | Shows::Read { title, .. } => title.clone(),
        Shows::Text(source) => source.title(),
        Shows::Unknown(_) => return None,
    };
    Some(crate::footer::Identity {
        glyph: crate::drawer::glyph_of(view.kind),
        title,
    })
}

/// The settings list: the categories the settings the registry holds,
/// `commands`, are listed under, the one chosen — `within`, the category the
/// page went into, where it is one of them, else the first — and the
/// settings listed under it, in `locale`, each list the prompt's text
/// `typed` finds of it ([`filtered`]): a category by its name and its display
/// name in each locale, and a setting as `kernel.find` finds its set.
fn settings_shown(within: Option<&str>, commands: &Commands, typed: &str, locale: Locale) -> Shows {
    let settings = settings_of(commands);
    let categories = categories_of(&settings);
    let chosen = within
        .filter(|within| categories.iter().any(|one| one == within))
        .map(str::to_owned)
        .or_else(|| categories.first().cloned());
    let category_in = |name: &str, locale: Locale| {
        nc_catalog::CATEGORIES
            .iter()
            .find(|category| category.name == name)
            .and_then(|category| nc_catalog::message(category.title_key, locale))
            .unwrap_or(name)
            .to_owned()
    };
    let category_said = |name: &str| category_in(name, locale);
    Shows::Settings {
        heading: crate::text::said(Text::PageSettings, locale),
        label: crate::text::said(Text::PageCategories, locale),
        categories: filtered(
            &categories
                .iter()
                .map(|name| {
                    (
                        Entry {
                            value: name.clone(),
                            label: category_said(name),
                            selected: Some(name) == chosen.as_ref(),
                            ..Entry::default()
                        },
                        core::iter::once((nc_fuzzy::Role::Name, name.clone()))
                            .chain(
                                Locale::ALL
                                    .iter()
                                    .map(|one| (nc_fuzzy::Role::Name, category_in(name, *one))),
                            )
                            .collect(),
                    )
                })
                .collect::<Vec<_>>(),
            typed,
        ),
        listed: chosen.as_deref().map_or_else(String::new, category_said),
        settings: filtered(
            &settings
                .iter()
                .filter(|command| {
                    chosen
                        .as_deref()
                        .is_some_and(|chosen| is_under(command, chosen))
                })
                .filter_map(|command| {
                    let (title, line) = texts_of(Some(command), &command.name, locale);
                    set_of(&command.name).map(|name| {
                        (
                            Entry {
                                value: name.to_owned(),
                                label: title,
                                detail: Some(line),
                                ..Entry::default()
                            },
                            command_fields(command),
                        )
                    })
                })
                .chain(agents_row(chosen.as_deref(), commands, locale))
                .collect::<Vec<_>>(),
            typed,
        ),
    }
}

/// The settings list's row of the page of the person's agents, under the
/// category `agents.list` is listed under, where the registry holds it: named
/// by the page's heading, its second line `agents.list`'s line, found by the
/// heading in every language and as `kernel.find` finds `agents.list`.
fn agents_row(chosen: Option<&str>, commands: &Commands, locale: Locale) -> Option<Findable> {
    let list = commands.named(AGENTS_READ)?;
    chosen.filter(|chosen| is_under(list, chosen))?;
    let mut fields: Vec<(nc_fuzzy::Role, String)> = Locale::ALL
        .iter()
        .map(|one| {
            (
                nc_fuzzy::Role::Name,
                crate::text::said(Text::PageAgents, *one),
            )
        })
        .collect();
    fields.extend(command_fields(list));
    Some((
        Entry {
            value: AGENTS.to_owned(),
            label: crate::text::said(Text::PageAgents, locale),
            detail: Some(texts_of(Some(list), AGENTS_READ, locale).1),
            ..Entry::default()
        },
        fields,
    ))
}

/// The page of the person's agents: what `agents.list` came to, `listed`,
/// and the flow it went into, `within`, standing where `flow` says, over the
/// commands `commands` the registry holds, in `locale` — **a grant past its
/// `valid_until` as the wall clock reads now drawn as expired**
/// ([`agents_of`]), which is why the window draws the page again the moment
/// one passes it ([`Kept::lapsed`]).
fn agents_shown(
    (within, flow): (Option<&str>, Option<&crate::mirror::Flow>),
    listed: Option<Result<Value, String>>,
    commands: &Commands,
    locale: Locale,
) -> Shows {
    let now_ms = crate::host::now_ms();
    let listed = listed.map(|read| read.map(|value| agents_of(&value, now_ms)));
    let known = match &listed {
        Some(Ok(agents)) => agents.as_slice(),
        _ => &[],
    };
    Shows::Agents {
        heading: crate::text::said(Text::PageAgents, locale),
        flowing: within.and_then(|within| flowing(within, flow, known, commands, locale)),
        listed,
    }
}

/// A task of a flow as it is declared: its name, its control, what the
/// control is called, and whether it holds a whole number.
type Declared = (Text, &'static str, Text, bool);

/// One agent the person made, as the page of their agents lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Agent {
    /// Its identifier, which `agents.grant` and `agents.revoke` name it by.
    pub agent: String,
    /// Its label.
    pub label: String,
    /// Its budget, as written.
    pub budget: String,
    /// Every grant it holds, in the order listed.
    pub granted: Vec<Granted>,
}

/// A grant an agent holds, as the page of the person's agents lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Granted {
    /// The feature it is on.
    pub feature: String,
    /// Whether its `valid_until` had passed when the page was drawn: **drawn
    /// as expired**, since `agents.list` answers a grant until it is ended,
    /// its time up or not, and a grant past its time lets the agent do
    /// nothing.
    pub expired: bool,
}

/// Every agent `agents.list`'s answer, `value`, lists, in its order, each
/// grant it holds expired where its `valid_until` ([`moment_ms`]) is at or
/// before `now_ms`, in milliseconds since the Unix epoch; an agent whose
/// identifier is no word is left out, since nothing could name it back.
#[must_use]
pub fn agents_of(value: &Value, now_ms: u64) -> Vec<Agent> {
    let Some(Value::Array(agents)) = field(value, "agents") else {
        return Vec::new();
    };
    agents
        .iter()
        .filter_map(|agent| {
            let named = text_of(field(agent, "agent"));
            is_a_name(&named).then(|| Agent {
                label: text_of(field(agent, "label")),
                budget: text_of(field(agent, "budget")),
                granted: match field(agent, "grants") {
                    Some(Value::Array(grants)) => grants
                        .iter()
                        .map(|grant| Granted {
                            feature: text_of(field(grant, "feature")),
                            expired: matches!(
                                field(grant, "valid_until"),
                                Some(Value::Text(until)) if moment_ms(until)
                                    .is_some_and(|until| until <= now_ms)
                            ),
                        })
                        .collect(),
                    _ => Vec::new(),
                },
                agent: named,
            })
        })
        .collect()
}

/// Whether `name` is what an agent, a feature or a control is named by in a
/// word a page says: letters, digits and `-_.:`, of at most 64.
fn is_a_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte))
}

/// One task of a flow of the page of the person's agents: its name, and the
/// one control it asks for, an argument of the command the flow ends in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    /// Its name, the task's heading.
    pub name: String,
    /// Its control's name: the argument it fills.
    pub control: String,
    /// What its control is called.
    pub label: String,
    /// Whether its control holds a whole number.
    pub number: bool,
    /// The most characters its control takes, from the command's schema.
    pub most: Option<u64>,
}

/// A flow of small tasks the page of the person's agents went into
/// (`NOCTUA.md §10.10`): the command it ends in, its tasks, and where it
/// stands — the task it is on, the tasks done and what each control holds —
/// as the interface's state holds it, or on its first task with nothing done
/// where the state holds none yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flowing {
    /// The command its last task runs: `agents.create` or `agents.grant`.
    pub command: String,
    /// Its heading.
    pub title: String,
    /// The agent it grants a feature, where it grants one.
    pub agent: Option<String>,
    /// Its tasks, in order.
    pub tasks: Vec<Task>,
    /// Where it stands.
    pub stands: crate::mirror::Flow,
}

/// The flow the sub-page `within` of the page of the person's agents is,
/// standing where `flow` says, over the agents `known` lists, the commands
/// `commands` the registry holds, in `locale`; nothing for a sub-page that is
/// no flow, or one whose command the registry does not hold.
fn flowing(
    within: &str,
    flow: Option<&crate::mirror::Flow>,
    known: &[Agent],
    commands: &Commands,
    locale: Locale,
) -> Option<Flowing> {
    let (command, agent, tasks): (&str, Option<String>, &[Declared]) = if within == CREATE {
        (
            "agents.create",
            None,
            &[
                (
                    Text::AgentsTaskLabel,
                    "label",
                    Text::AgentsFieldLabel,
                    false,
                ),
                (
                    Text::AgentsTaskBudget,
                    "budget",
                    Text::AgentsFieldBudget,
                    true,
                ),
            ],
        )
    } else {
        let agent = within
            .strip_prefix(GRANTING)
            .filter(|agent| is_a_name(agent))?;
        (
            "agents.grant",
            Some(agent.to_owned()),
            &[
                (
                    Text::AgentsTaskFeature,
                    "feature",
                    Text::AgentsFieldFeature,
                    false,
                ),
                (
                    Text::AgentsTaskMinutes,
                    "minutes",
                    Text::AgentsFieldMinutes,
                    true,
                ),
                (
                    Text::AgentsTaskReason,
                    "reason",
                    Text::AgentsFieldReason,
                    false,
                ),
            ],
        )
    };
    let schema = commands
        .named(command)
        .and_then(|declared| nc_canon::parse(&declared.schema).ok())?;
    let most = |control: &str, number: bool| {
        let property =
            field(&schema, "properties").and_then(|properties| field(properties, control));
        let bound = property
            .and_then(|property| field(property, if number { "maximum" } else { "maxLength" }));
        match bound {
            Some(Value::Integer(bound)) if number => u64::try_from(bound.to_string().len()).ok(),
            Some(Value::Integer(bound)) => u64::try_from(*bound).ok(),
            _ => None,
        }
    };
    let title = match &agent {
        None => texts_of(commands.named(command), command, locale).0,
        Some(agent) => crate::text::said_with(
            Text::AgentsGrantFor,
            locale,
            &[(
                "label",
                known
                    .iter()
                    .find(|one| one.agent == *agent)
                    .map_or(agent.as_str(), |one| one.label.as_str()),
            )],
        ),
    };
    Some(Flowing {
        command: command.to_owned(),
        title,
        agent,
        tasks: tasks
            .iter()
            .map(|(name, control, label, number)| Task {
                name: crate::text::said(*name, locale),
                control: (*control).to_owned(),
                label: crate::text::said(*label, locale),
                number: *number,
                most: most(control, *number),
            })
            .collect(),
        stands: flow.cloned().unwrap_or(crate::mirror::Flow {
            task: 1,
            done: Vec::new(),
            draft: Vec::new(),
        }),
    })
}

impl Flowing {
    /// The task it is on, counted from 1, held to its tasks.
    #[must_use]
    pub fn task(&self) -> u32 {
        let total = u32::try_from(self.tasks.len()).unwrap_or(u32::MAX);
        self.stands.task.clamp(1, total.max(1))
    }

    /// Its draft with the control of the task it is on holding `typed`'s
    /// text for it, where `typed` names that control; nothing where `typed`
    /// names any other control.
    fn with_typed(&self, typed: &[(String, String)]) -> Option<Vec<(String, String)>> {
        let control = &self
            .tasks
            .get(usize::try_from(self.task()).ok()?.checked_sub(1)?)?
            .control;
        let mut draft = self.stands.draft.clone();
        for (name, text) in typed {
            if name != control {
                return None;
            }
            match draft.iter_mut().find(|(named, _)| named == name) {
                Some(held) => held.1.clone_from(text),
                None => draft.push((name.clone(), text.clone())),
            }
        }
        Some(draft)
    }

    /// The arguments its command runs with: each task's control as its
    /// draft holds it — a whole number written as one as a number, every
    /// other text as written, for the kernel to judge — and the agent it
    /// grants a feature to.
    fn arguments(&self, draft: &[(String, String)]) -> Value {
        let mut fields: Vec<(&str, Value)> = self
            .tasks
            .iter()
            .map(|task| {
                let text = draft
                    .iter()
                    .find(|(name, _)| *name == task.control)
                    .map_or("", |(_, text)| text.as_str());
                let value = match text.parse::<i64>() {
                    Ok(number) if task.number => Value::Integer(number),
                    _ => Value::text(text),
                };
                (task.control.as_str(), value)
            })
            .collect();
        if let Some(agent) = &self.agent {
            fields.push(("agent", Value::text(agent.as_str())));
        }
        Value::object(fields)
    }
}

/// Where the flow `view` draws stands once `word` is taken — what a note
/// says as `page.flow`'s fact (`crate::mirror::Fact::Flow`), as a person types
/// in it and moves through it: a control of its task changed, the control
/// holding what was typed; its task finished, but for its last, the next task
/// on with this one done; or a task done or the one before gone back to,
/// what was typed kept. Nothing for any other word, a flow `view` does not
/// draw, or a control its task does not hold.
///
/// **A fact, never a command, so the flow moves in the order it was said**:
/// a note's facts about one page each replace the one before it on its way
/// (`crate::mirror`), where a command sent after a note still in flight could
/// be taken first and the note put the flow back on the task before it. The
/// CLI reaches the same change by `page.flow`.
#[must_use]
pub fn flow_fact(view: &View, word: &Word) -> Option<crate::mirror::Fact> {
    let Shows::Agents {
        flowing: Some(flowing),
        ..
    } = &view.shows
    else {
        return None;
    };
    let Word::Flow { act, .. } = word else {
        return None;
    };
    let task = flowing.task();
    let stands = match act {
        Flowed::Draft(typed) => crate::mirror::Flow {
            task,
            done: flowing.stands.done.clone(),
            draft: flowing.with_typed(typed)?,
        },
        Flowed::Finish(typed) if usize::try_from(task).ok()? < flowing.tasks.len() => {
            let mut done = flowing.stands.done.clone();
            if !done.contains(&task) {
                done.push(task);
                done.sort_unstable();
            }
            crate::mirror::Flow {
                task: task + 1,
                done,
                draft: flowing.with_typed(typed)?,
            }
        }
        Flowed::Go(to) if *to >= 1 && (*to < task || flowing.stands.done.contains(to)) => {
            crate::mirror::Flow {
                task: *to,
                ..flowing.stands.clone()
            }
        }
        _ => return None,
    };
    Some(crate::mirror::Fact::Flow {
        page: view.page,
        flow: stands,
    })
}

/// What finishing the last task of the flow `flowing`, its control holding
/// `typed`, runs: its command with what every control holds; nothing for a
/// task before its last, which moves the flow by a fact ([`flow_fact`]).
fn finished(flowing: &Flowing, typed: &[(String, String)]) -> Option<(String, Value)> {
    if usize::try_from(flowing.task()).ok()? < flowing.tasks.len() {
        return None;
    }
    let draft = flowing.with_typed(typed)?;
    Some((flowing.command.clone(), flowing.arguments(&draft)))
}

/// The help list, in `locale`: every page an install carries that help
/// lists, by its title, then every entry's wiki text, in whichever format it
/// is written, in that locale, by its entry's display name — what the prompt's text `typed`
/// finds of it ([`filtered`]): a page by its title and its name, a wiki text
/// by its entry's display name in each locale, its entry's name and, as a
/// tag, its registry's.
fn help_shown(typed: &str, locale: Locale) -> Shows {
    let name = |text: &str| (nc_fuzzy::Role::Name, text.to_owned());
    Shows::Listed {
        kind: "help",
        heading: crate::text::said(Text::PageHelp, locale),
        entries: filtered(
            &nc_pages::PAGES
                .iter()
                .filter(|page| page.help)
                .map(|page| {
                    let title = page.title().unwrap_or_else(|_| page.name.to_owned());
                    (
                        Entry {
                            value: page.name.to_owned(),
                            label: title.clone(),
                            ..Entry::default()
                        },
                        vec![name(&title), name(page.name)],
                    )
                })
                .chain(nc_catalog::WIKI.iter().map(|text| {
                    (
                        Entry {
                            value: Source::Wiki(text, locale).topic(),
                            label: Source::Wiki(text, locale).title(),
                            detail: Some(text.name.to_owned()),
                            ..Entry::default()
                        },
                        Locale::ALL
                            .iter()
                            .map(|one| name(&Source::Wiki(text, *one).title()))
                            .chain([
                                name(text.name),
                                (nc_fuzzy::Role::Tag, text.registry.to_owned()),
                            ])
                            .collect(),
                    )
                }))
                .collect::<Vec<_>>(),
            typed,
        ),
    }
}

/// The dev list, in `locale`: every read of `dev.` the registry holds,
/// `commands`, by its display name and its line, then the registries page,
/// then every page generated from a registry, by its title — what the
/// prompt's text `typed` finds of it ([`filtered`]): a read as `kernel.find`
/// finds its command, the registries page by its name in each locale and its
/// topic, and a generated page by its title and its name.
fn dev_shown(commands: &Commands, typed: &str, locale: Locale) -> Shows {
    let name = |text: &str| (nc_fuzzy::Role::Name, text.to_owned());
    Shows::Listed {
        kind: "dev",
        heading: crate::text::said(Text::PageDev, locale),
        entries: filtered(
            &commands
                .list()
                .iter()
                .filter_map(|command| {
                    read_topic_of(&command.name).map(|topic| {
                        let (title, line) = texts_of(Some(command), &command.name, locale);
                        (
                            Entry {
                                value: topic.to_owned(),
                                label: title,
                                detail: Some(line),
                                ..Entry::default()
                            },
                            command_fields(command),
                        )
                    })
                })
                .chain([(
                    Entry {
                        value: HISTORY.to_owned(),
                        label: crate::text::said(Text::PageHistory, locale),
                        detail: commands
                            .named(HISTORY_READ)
                            .map(|command| texts_of(Some(command), HISTORY_READ, locale).1),
                        ..Entry::default()
                    },
                    Locale::ALL
                        .iter()
                        .map(|one| name(&crate::text::said(Text::PageHistory, *one)))
                        .chain([name(HISTORY)])
                        .chain(
                            commands
                                .named(HISTORY_READ)
                                .map(command_fields)
                                .unwrap_or_default(),
                        )
                        .collect(),
                )])
                .chain([(
                    Entry {
                        value: REGISTRIES.to_owned(),
                        label: crate::text::said(Text::PageRegistries, locale),
                        ..Entry::default()
                    },
                    Locale::ALL
                        .iter()
                        .map(|one| name(&crate::text::said(Text::PageRegistries, *one)))
                        .chain([name(REGISTRIES)])
                        .collect(),
                )])
                .chain(nc_pages::PAGES.iter().filter(|page| page.dev).map(|page| {
                    let title = page.title().unwrap_or_else(|_| page.name.to_owned());
                    (
                        Entry {
                            value: format!("docs/{}", page.name),
                            label: title.clone(),
                            ..Entry::default()
                        },
                        vec![name(&title), name(page.name)],
                    )
                }))
                .collect::<Vec<_>>(),
            typed,
        ),
    }
}

/// Whether a page of rows `value` answered from `from` has a page after it:
/// its next start is past where it started, and it holds a row.
fn filled(value: &Value, from: Option<u64>) -> bool {
    let rows = match value {
        Value::Object(fields) => fields
            .values()
            .any(|value| matches!(value, Value::Array(rows) if !rows.is_empty())),
        _ => false,
    };
    let next = match field(value, "next") {
        Some(Value::Integer(next)) => u64::try_from(*next).ok(),
        _ => None,
    };
    rows && next.is_some_and(|next| from.is_none_or(|from| next > from))
}

/// A part of a page that a person chooses in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// The settings list's categories.
    Categories,
    /// The settings of the category chosen.
    Settings,
    /// A list of pages: the help list or the dev list.
    Pages,
    /// The registries page's entries.
    Registries,
    /// A setting's field of a closed set of words, by its path.
    Field(String),
    /// The commands a binding may be added for to a setting's table of keys,
    /// by the table's path.
    Adding(String),
}

/// A press of a page's control, other than a list's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Press {
    /// A setting's toggle, by its path.
    Toggle(String),
    /// The next page of rows.
    Next,
    /// The page of rows before.
    Back,
    /// A help page a page links, by its topic.
    Open(String),
    /// The flow that makes an agent, begun.
    Make,
    /// The flow granting an agent a feature, begun: the agent.
    Grant(String),
    /// Every grant an agent holds, ended: the agent.
    Revoke(String),
}

/// What a person did in a flow of small tasks a page draws, as the design
/// system's `TaskFlow` says it (`task-flow.js`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Flowed {
    /// A control of the task it is on changed: what the controls hold, each
    /// by its name.
    Draft(Vec<(String, String)>),
    /// The task it is on was finished, its controls holding this.
    Finish(Vec<(String, String)>),
    /// A task done, or the one before, was gone back to: its number.
    Go(u32),
}

/// What the page says a person did on a page of these three kinds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Word {
    /// An entry of a list was chosen.
    Picked {
        /// Where.
        place: Place,
        /// In which part.
        part: Part,
        /// The entry's value.
        value: String,
    },
    /// The keyboard walked to an entry of a list, by its value.
    Walked(String),
    /// A control was pressed.
    Pressed {
        /// Where.
        place: Place,
        /// Which.
        press: Press,
    },
    /// A key capture recorded a chord: none, for one emptied.
    Captured {
        /// Where.
        place: Place,
        /// Its field's path.
        path: String,
        /// What it recorded.
        chord: String,
    },
    /// A person acted in a flow of small tasks.
    Flow {
        /// Where.
        place: Place,
        /// What they did.
        act: Flowed,
    },
}

/// The name a flow of small tasks a page drawn in `place` is given: what its
/// events carry it by, and what its controls' ids open with.
#[must_use]
pub fn flow_name(place: Place) -> String {
    format!("noctua-{}-flow", letter(place))
}

/// The place a flow named `name` is drawn in; nothing for any other name.
#[must_use]
pub fn flow_of(name: &str) -> Option<Place> {
    place_of(name.strip_prefix("noctua-")?.strip_suffix("-flow")?)
}

/// The name a control of a flow drawn in `place` is given in the page, for
/// the argument `control`: the place's letter before it, so the two places a
/// page may be drawn in never share an element's id.
#[must_use]
pub fn control_name(place: Place, control: &str) -> String {
    format!("{}-{control}", letter(place))
}

/// The argument a control of a flow drawn in `place` named `name` in the
/// page fills; nothing for a name of another place or no name at all.
#[must_use]
pub fn control_of(place: Place, name: &str) -> Option<String> {
    name.strip_prefix(&format!("{}-", letter(place)))
        .filter(|control| is_a_name(control))
        .map(str::to_owned)
}

/// The letter a place is written with in a name the page carries.
const fn letter(place: Place) -> char {
    match place {
        Place::Workspace => 'w',
        Place::Drawer => 'd',
    }
}

/// The place `letter` writes.
fn place_of(letter: &str) -> Option<Place> {
    match letter {
        "w" => Some(Place::Workspace),
        "d" => Some(Place::Drawer),
        _ => None,
    }
}

/// Whether `path` is a field's path as a page writes one: words of a
/// property's name — lower-case letters and `_` — or a row's number,
/// joined by `.`, opening with a word.
fn is_a_path(path: &str) -> bool {
    !path.is_empty()
        && path.len() <= 64
        && path.split('.').enumerate().all(|(at, part)| {
            !part.is_empty()
                && if at == 0 {
                    part.bytes()
                        .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
                } else {
                    part.bytes().all(|byte| byte.is_ascii_digit())
                        || part
                            .bytes()
                            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
                }
        })
}

/// The name of a list a page holds, drawn in `place`: what the page's events
/// carry it by, and its id in the document.
#[must_use]
pub fn list_name(place: Place, part: &Part) -> String {
    let named = match part {
        Part::Categories => "categories".to_owned(),
        Part::Settings => "settings".to_owned(),
        Part::Pages => "pages".to_owned(),
        Part::Registries => "registries".to_owned(),
        Part::Field(path) => format!("field-{path}"),
        Part::Adding(path) => format!("adding-{path}"),
    };
    format!("noctua-{}-{named}", letter(place))
}

/// The place and the part a list a page holds is named for, `name`; nothing
/// for any other name.
#[must_use]
pub fn listed(name: &str) -> Option<(Place, Part)> {
    let rest = name.strip_prefix("noctua-")?;
    let (letter, part) = rest.split_once('-')?;
    let place = place_of(letter)?;
    let part = match part {
        "categories" => Part::Categories,
        "settings" => Part::Settings,
        "pages" => Part::Pages,
        "registries" => Part::Registries,
        _ if part.starts_with("adding-") => Part::Adding(
            part.strip_prefix("adding-")
                .filter(|path| is_a_path(path))?
                .to_owned(),
        ),
        _ => Part::Field(
            part.strip_prefix("field-")
                .filter(|path| is_a_path(path))?
                .to_owned(),
        ),
    };
    Some((place, part))
}

/// The word a control of a page drawn in `place` writes in its
/// `data-nd-action`, for `press`.
#[must_use]
pub fn press_word(place: Place, press: &Press) -> String {
    let pressed = match press {
        Press::Toggle(path) => format!("toggle:{path}"),
        Press::Next => "next".to_owned(),
        Press::Back => "back".to_owned(),
        Press::Open(topic) => format!("open:{topic}"),
        Press::Make => "make".to_owned(),
        Press::Grant(agent) => format!("grant:{agent}"),
        Press::Revoke(agent) => format!("revoke:{agent}"),
    };
    format!("page:{}:{pressed}", letter(place))
}

/// The press `word`, a control's `data-nd-action`, names; nothing for any
/// other word.
#[must_use]
pub fn pressed_of(word: &str) -> Option<(Place, Press)> {
    let rest = word.strip_prefix("page:")?;
    let (letter, press) = rest.split_once(':')?;
    let place = place_of(letter)?;
    let press = match press {
        "next" => Press::Next,
        "back" => Press::Back,
        "make" => Press::Make,
        _ => {
            if let Some(agent) = press.strip_prefix("grant:") {
                Press::Grant(Some(agent).filter(|agent| is_a_name(agent))?.to_owned())
            } else if let Some(agent) = press.strip_prefix("revoke:") {
                Press::Revoke(Some(agent).filter(|agent| is_a_name(agent))?.to_owned())
            } else if let Some(path) = press.strip_prefix("toggle:") {
                Press::Toggle(Some(path).filter(|path| is_a_path(path))?.to_owned())
            } else {
                let topic = press.strip_prefix("open:")?;
                Press::Open(
                    Some(topic)
                        .filter(|topic| {
                            Source::page(topic)
                                .or_else(|| Source::wiki(topic))
                                .is_some()
                        })?
                        .to_owned(),
                )
            }
        }
    };
    Some((place, press))
}

/// The name a setting's key capture drawn in `place` is given for the field
/// at `path`: what its event carries.
#[must_use]
pub fn capture_name(place: Place, path: &str) -> String {
    format!("{}.{path}", letter(place))
}

/// The place and the path a key capture's `name` is given for; nothing for
/// any other name.
#[must_use]
pub fn captured_of(name: &str) -> Option<(Place, String)> {
    let (letter, path) = name.split_once('.')?;
    Some((place_of(letter)?, path.to_owned())).filter(|(_, path)| is_a_path(path))
}

/// Whether `chord` is a chord as a key capture writes one: empty, or the
/// grammar's words and codes joined by `+`, within the longest a setting's
/// schema takes.
#[must_use]
pub fn is_a_chord(chord: &str) -> bool {
    chord.len() <= 64
        && chord
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+')
}

/// `fields` with `refusal` drawn on the key capture at its path, wherever
/// among them it is.
fn marked(fields: &mut [Field], refusal: &Refusal) {
    for field in fields {
        match field {
            Field::Capture { path, refused, .. } if *path == refusal.path => {
                *refused = Some((refusal.said.clone(), refusal.count));
            }
            Field::Rows { rows, add, .. } => {
                for (_, cells) in rows {
                    marked(cells, refusal);
                }
                if let Some(capture) = add.as_mut().and_then(|add| add.capture.as_mut()) {
                    marked(core::slice::from_mut(capture.as_mut()), refusal);
                }
            }
            _ => {}
        }
    }
}

/// The field at `path` among `fields`.
fn field_at<'a>(fields: &'a [Field], path: &str) -> Option<&'a Field> {
    fields.iter().find_map(|field| match field {
        Field::Choice { path: at, .. }
        | Field::Toggle { path: at, .. }
        | Field::Capture { path: at, .. }
            if at == path =>
        {
            Some(field)
        }
        Field::Rows { rows, add, .. } => rows
            .iter()
            .find_map(|(_, cells)| field_at(cells, path))
            .or_else(|| {
                add.as_ref()
                    .and_then(|add| add.capture.as_deref())
                    .and_then(|capture| field_at(core::slice::from_ref(capture), path))
            }),
        _ => None,
    })
}

/// Whether the row that adds a binding to the table of keys at `path`, among
/// `fields`, offers the command `value`.
fn offers(fields: &[Field], path: &str, value: &str) -> bool {
    fields.iter().any(|field| {
        matches!(field, Field::Rows { path: at, add: Some(add), .. }
            if at == path && add.commands.iter().any(|entry| entry.value == value))
    })
}

/// The table of keys whose capture that adds a binding is at `path`, by its
/// path, and its row that adds; none where `path` is no such capture.
fn added_at<'a>(fields: &'a [Field], path: &str) -> Option<(&'a str, &'a Adding)> {
    fields.iter().find_map(|field| match field {
        Field::Rows {
            path: list,
            add: Some(add),
            ..
        } if add.capture.as_deref().is_some_and(
            |capture| matches!(capture, Field::Capture { path: at, .. } if at == path),
        ) =>
        {
            Some((list.as_str(), add.as_ref()))
        }
        _ => None,
    })
}

/// `value` with `row` after the last of the list at `path`; nothing where
/// `path` names no list `value` holds.
#[must_use]
pub fn appended(value: &Value, path: &str, row: Value) -> Option<Value> {
    let Value::Array(rows) = field(value, path)? else {
        return None;
    };
    let mut rows = rows.clone();
    rows.push(row);
    edited(value, path, Value::Array(rows))
}

/// What a shortcut setting's read answers beside the one object its set
/// takes whole, which the set takes none of: the warnings the keys in force
/// raise (`NOCTUA.md §12.15`).
pub const WARNINGS: &str = "warnings";

/// What a set is asked with, over what its read answered, `answered`: the
/// answer without [`WARNINGS`], which only a read says.
fn settable(answered: &Value) -> Value {
    match answered {
        Value::Object(fields) => {
            let mut fields = fields.clone();
            fields.remove(WARNINGS);
            Value::Object(fields)
        }
        other => other.clone(),
    }
}

/// One warning a shortcut setting answered (`NOCTUA.md §12.8`), as the page
/// and the info line say it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warned {
    /// The binding it is about, as the grammar writes it; none for the
    /// Leader itself.
    pub binding: Option<String>,
    /// Its code, as the catalog writes it.
    pub code: String,
    /// What it says, in the window's locale.
    pub said: String,
}

/// Every warning `answer`, a shortcut setting's read or set answer, holds
/// beside its field, each said in `locale` by the interface's own text for
/// it: **a chord a system keeps named with that system and the chord as its
/// keyboard labels it**, the command a binding runs named by its display
/// name, and a binding on the Leader's own key named with that key. A
/// warning of a code no text says, or of another shape, is passed over.
#[must_use]
pub fn warnings_of(answer: &Value, locale: Locale) -> Vec<Warned> {
    let Some(Value::Array(warnings)) = field(answer, WARNINGS) else {
        return Vec::new();
    };
    warnings
        .iter()
        .filter_map(|warning| {
            let text = |name: &str| match field(warning, name) {
                Some(Value::Text(text)) => Some(text.as_str()),
                _ => None,
            };
            let code = text("code")?;
            let binding = text("binding");
            let command = || {
                text("command").map_or_else(
                    || binding.unwrap_or_default().to_owned(),
                    |command| title_of(command, locale),
                )
            };
            let said = if code == nc_catalog::ErrorCode::ChannelKeyTheSystemUses.code() {
                let keyboard = nc_schema::keys::Keyboard::of_word(text("keyboard")?)?;
                let shortcut = nc_schema::keys::Chord::parse(text("shortcut")?)
                    .ok()?
                    .written_for(keyboard);
                let system = text("system")?;
                match binding {
                    None => crate::text::said_with(
                        Text::SettingsWarningLeaderKept,
                        locale,
                        &[("system", system), ("shortcut", &shortcut)],
                    ),
                    Some(_) => crate::text::said_with(
                        Text::SettingsWarningBindingKept,
                        locale,
                        &[
                            ("command", &command()),
                            ("shortcut", &shortcut),
                            ("system", system),
                        ],
                    ),
                }
            } else if code == nc_catalog::ErrorCode::ChannelKeyUnpressable.code() {
                let key = nc_schema::keys::Binding::parse(binding?)
                    .ok()?
                    .key
                    .written_for(crate::keys::keyboard());
                crate::text::said_with(
                    Text::SettingsWarningBindingUnpressable,
                    locale,
                    &[("command", &command()), ("key", key)],
                )
            } else {
                return None;
            };
            Some(Warned {
                binding: binding.map(str::to_owned),
                code: code.to_owned(),
                said,
            })
        })
        .collect()
}

/// What the info line says of the warnings the answer of `command`,
/// `answer`, holds — each by its code and what it says, in `locale`, the
/// whole held to what the info line takes — where `command` is a setting's
/// set and the answer holds any; none otherwise (`NOCTUA.md §12.8`).
#[must_use]
pub fn warned_said(command: &str, answer: &Value, locale: Locale) -> Option<String> {
    set_of(command)?;
    let said: Vec<String> = warnings_of(answer, locale)
        .into_iter()
        .map(|warned| format!("[{}] {}", warned.code, warned.said))
        .collect();
    let bound = usize::try_from(nc_catalog::KERNEL.shell_text_bytes).unwrap_or(usize::MAX);
    (!said.is_empty()).then(|| crate::footer::within(&said.join(" "), bound).to_owned())
}

/// The binding the row `cells` of a table of keys is, as the grammar writes
/// it: its key held with the Leader — and the chord modifier, where its
/// switch says so — where the row says whether the chord modifier is held,
/// and pressed in the leader menu otherwise.
fn binding_of(cells: &[Field]) -> Option<String> {
    let key = cells.iter().find_map(|cell| match cell {
        Field::Capture { value, .. } => Some(value.clone()),
        _ => None,
    })?;
    let held = cells.iter().find_map(|cell| match cell {
        Field::Toggle { path, on, .. } if path.ends_with(&format!(".{MODIFIER}")) => Some(*on),
        _ => None,
    });
    Some(match held {
        None => format!("Leader {key}"),
        Some(false) => format!("Leader+{key}"),
        Some(true) => format!("Leader+Chord+{key}"),
    })
}

/// `fields` with each of `warnings` drawn where it is about: **the Leader's
/// own under the capture that records the Leader**, a binding's under the
/// capture of the row that is that binding, and every other after the
/// fields, together.
fn warned_on(fields: &mut Vec<Field>, warnings: &[Warned]) {
    let mut left: Vec<String> = Vec::new();
    for warning in warnings {
        let placed = match &warning.binding {
            None => fields.iter_mut().find_map(|field| match field {
                Field::Capture { path, warned, .. } if path == "leader" => Some(warned),
                _ => None,
            }),
            Some(binding) => fields.iter_mut().find_map(|field| match field {
                Field::Rows { rows, .. } => rows.iter_mut().find_map(|(_, cells)| {
                    (binding_of(cells).as_deref() == Some(binding.as_str()))
                        .then(|| {
                            cells.iter_mut().find_map(|cell| match cell {
                                Field::Capture { warned, .. } => Some(warned),
                                _ => None,
                            })
                        })
                        .flatten()
                }),
                _ => None,
            }),
        };
        match placed {
            Some(warned) => warned.push(warning.said.clone()),
            None => left.push(warning.said.clone()),
        }
    }
    if !left.is_empty() {
        fields.push(Field::Warnings(left));
    }
}

/// `fields` with the row that adds a binding to each table of keys among
/// them — a list of objects whose items, by `schema`, name a command and a
/// key — offering every command of `commands` a binding may name and a
/// page's topic can hold, the prompt's text `typed` filtering them, the one
/// `chosen` marked, and a capture for its key once one is (`NOCTUA.md
/// §12.15`), named in `locale`.
///
/// **A binding carries no argument** (`NOCTUA.md §12.9`), so a command that
/// requires one is not offered; and the chosen command is the sub-page the
/// page went into, so it is the state's and Escape goes back from it.
fn adding_to(
    fields: &mut [Field],
    schema: &Value,
    (commands, typed, chosen): (&Commands, &str, Option<&str>),
    locale: Locale,
) {
    let topic_max = 64;
    for one in fields.iter_mut() {
        let Field::Rows { path, add, .. } = one else {
            continue;
        };
        let items = field_of_path(schema, path)
            .and_then(|property| field(property, "items"))
            .and_then(|items| field(items, "properties"));
        let (Some(Value::Object(items)), None) = (items, add.as_ref()) else {
            continue;
        };
        if !items.contains_key("command") || !items.contains_key("key") {
            continue;
        }
        let offered: Vec<Findable> = commands
            .list()
            .iter()
            .filter(|command| {
                command.name.chars().count() <= topic_max
                    && command
                        .parameters
                        .iter()
                        .all(|parameter| !parameter.required)
            })
            .map(|command| {
                let (title, line) = texts_of(Some(command), &command.name, locale);
                (
                    Entry {
                        value: command.name.clone(),
                        label: title,
                        detail: Some(line),
                        selected: Some(command.name.as_str()) == chosen,
                        ..Entry::default()
                    },
                    command_fields(command),
                )
            })
            .collect();
        let found = filtered(&offered, typed);
        let chosen = chosen
            .filter(|chosen| offered.iter().any(|(entry, _)| entry.value == *chosen))
            .map(str::to_owned);
        let capture = chosen.as_ref().map(|command| {
            Box::new(Field::Capture {
                path: format!("{path}.{ADD}"),
                label: crate::text::said_with(
                    Text::SettingsAddKey,
                    locale,
                    &[("command", &title_of(command, locale))],
                ),
                value: String::new(),
                removable: false,
                refused: None,
                warned: Vec::new(),
            })
        });
        *add = Some(Box::new(Adding {
            found: found.len(),
            commands: found.into_iter().take(LISTED_MAX).collect(),
            chosen,
            with_chord: items.contains_key(MODIFIER),
            capture,
        }));
    }
}

/// The property `path` of the schema `schema`'s properties.
fn field_of_path<'a>(schema: &'a Value, path: &str) -> Option<&'a Value> {
    field(schema, "properties").and_then(|properties| field(properties, path))
}

/// Whether `fields` record a key: a key capture among them, a row's or the
/// row's that adds a binding.
fn records_a_key(fields: &[Field]) -> bool {
    fields.iter().any(|field| match field {
        Field::Capture { .. } => true,
        Field::Rows { rows, add, .. } => {
            rows.iter().any(|(_, cells)| records_a_key(cells))
                || add.as_ref().is_some_and(|add| add.capture.is_some())
        }
        _ => false,
    })
}

/// What a page that records a key says of the labels its keys are drawn
/// with, as the window read the keyboard's layout, `labels`, in `locale`:
/// that every key is labelled as a US board labels it, and why — a Wayland
/// session, or a layout not read — or that some are, the layout giving them
/// no character the window shows; and nothing where the layout labelled
/// every key.
#[must_use]
pub fn labels_said(labels: &nc_platform::keyboard::Labels, locale: Locale) -> Option<String> {
    use nc_platform::keyboard::Unread;
    let text = match labels.why_unread() {
        Some(Unread::Wayland) => Text::SettingsLabelsWayland,
        Some(Unread::NoSession | Unread::Failed(_)) => Text::SettingsLabelsUnread,
        None if labels.unlabelled() > 0 => Text::SettingsLabelsSome,
        None => return None,
    };
    Some(crate::text::said(text, locale))
}

/// `value` with what is at `path` replaced by `new`; nothing where `path`
/// names nothing `value` holds.
#[must_use]
pub fn edited(value: &Value, path: &str, new: Value) -> Option<Value> {
    let (head, rest) = match path.split_once('.') {
        Some((head, rest)) => (head, Some(rest)),
        None => (path, None),
    };
    match value {
        Value::Object(fields) => {
            let mut fields = fields.clone();
            let slot = fields.get_mut(head)?;
            *slot = match rest {
                Some(rest) => edited(slot, rest, new)?,
                None => new,
            };
            Some(Value::Object(fields))
        }
        Value::Array(rows) => {
            let at: usize = head.parse().ok()?;
            let mut rows = rows.clone();
            let slot = rows.get_mut(at)?;
            *slot = match rest {
                Some(rest) => edited(slot, rest, new)?,
                None => new,
            };
            Some(Value::Array(rows))
        }
        _ => None,
    }
}

/// `value` without the row `path` names: a list's property and the row's
/// number; nothing where it names no row.
#[must_use]
pub fn removed(value: &Value, path: &str) -> Option<Value> {
    let (list, at) = path.split_once('.')?;
    let at: usize = at.parse().ok()?;
    let Value::Array(rows) = field(value, list)? else {
        return None;
    };
    (at < rows.len()).then_some(())?;
    let mut rows = rows.clone();
    rows.remove(at);
    edited(value, list, Value::Array(rows))
}

/// The place's name, as a page's commands write it.
const fn place_word(place: Place) -> &'static str {
    match place {
        Place::Workspace => "workspace",
        Place::Drawer => "drawer",
    }
}

/// A page's identifier, as a command's argument.
fn identifier(page: u64) -> Value {
    Value::Integer(i64::try_from(page).unwrap_or(i64::MAX))
}

/// What `word` runs on `view`, the page drawn where it was said, over what
/// that page's read answered, `answer`: the command and its arguments — and
/// nothing where the word names nothing `view` drew, so the page can run
/// only what the person could choose on it.
#[must_use]
pub fn runs(view: &View, answer: Option<&Answer>, word: &Word) -> Option<(String, Value)> {
    let open = |kind: &str, topic: &str| {
        (
            "page.open".to_owned(),
            Value::object([
                ("kind", Value::text(kind)),
                ("topic", Value::text(topic)),
                ("in", Value::text(place_word(view.place))),
            ]),
        )
    };
    let into = |topic: &str| {
        (
            "page.into".to_owned(),
            Value::object([
                ("page", identifier(view.page)),
                ("topic", Value::text(topic)),
            ]),
        )
    };
    let holds = |entries: &[Entry], value: &str| entries.iter().any(|entry| entry.value == value);
    let answered = match answer {
        Some(Answer::Answered(value)) => Some(value),
        _ => None,
    };
    match (word, &view.shows) {
        (
            Word::Picked {
                part: Part::Categories,
                value,
                ..
            },
            Shows::Settings { categories, .. },
        ) if holds(categories, value) => Some(into(value)),
        (
            Word::Picked {
                part: Part::Settings,
                value,
                ..
            },
            Shows::Settings { settings, .. },
        ) if holds(settings, value) => Some(open("settings", value)),
        (
            Word::Picked {
                part: Part::Pages,
                value,
                ..
            },
            Shows::Listed { kind, entries, .. },
        ) if holds(entries, value) => Some(open(kind, value)),
        (
            Word::Picked {
                part: Part::Registries,
                value,
                ..
            },
            Shows::Registries { found, .. },
        ) if found.iter().any(|one| one.entry.value == *value) => Some(into(value)),
        (
            _,
            Shows::Setting {
                form: Some(Ok(fields)),
                ..
            },
        ) => changed(view, fields, answered.map(settable).as_ref(), word),
        (
            Word::Pressed {
                press: Press::Next, ..
            },
            Shows::Read {
                next: Some(next), ..
            },
        ) => Some(into(&next.to_string())),
        (
            Word::Pressed {
                press: Press::Back, ..
            },
            Shows::Read { back: true, .. } | Shows::Registered(_),
        ) => Some((
            "page.back".to_owned(),
            Value::object([("page", identifier(view.page))]),
        )),
        (
            Word::Pressed {
                press: Press::Open(topic),
                ..
            },
            Shows::Text(source),
        ) if links(*source).contains(topic) => Some(open("help", topic)),
        (
            word,
            Shows::Agents {
                listed, flowing, ..
            },
        ) => agents_run(view.page, listed.as_ref(), flowing.as_ref(), word),
        _ => None,
    }
}

/// What `word` runs on the page of the person's agents `page`, listing the
/// agents `listed` and in the flow `flowing` where it went into one: from the
/// table, a flow begun or an agent revoked — for an agent it lists alone; in
/// a flow, its last task finished ([`finished`]) or the flow left
/// (`page.back`); nothing else — a flow moves through its other tasks by a
/// fact ([`flow_fact`]).
fn agents_run(
    page: u64,
    listed: Option<&Result<Vec<Agent>, String>>,
    flowing: Option<&Flowing>,
    word: &Word,
) -> Option<(String, Value)> {
    let into = |topic: &str| {
        (
            "page.into".to_owned(),
            Value::object([("page", identifier(page)), ("topic", Value::text(topic))]),
        )
    };
    let lists = |agent: &str| matches!(listed, Some(Ok(agents)) if agents.iter().any(|one| one.agent == agent));
    match (word, flowing) {
        (
            Word::Pressed {
                press: Press::Make, ..
            },
            None,
        ) if matches!(listed, Some(Ok(_))) => Some(into(CREATE)),
        (
            Word::Pressed {
                press: Press::Grant(agent),
                ..
            },
            None,
        ) if lists(agent) => Some(into(&format!("{GRANTING}{agent}"))),
        (
            Word::Pressed {
                press: Press::Revoke(agent),
                ..
            },
            None,
        ) if lists(agent) => Some((
            "agents.revoke".to_owned(),
            Value::object([("agent", Value::text(agent.as_str()))]),
        )),
        (
            Word::Pressed {
                press: Press::Back, ..
            },
            Some(_),
        ) => Some((
            "page.back".to_owned(),
            Value::object([("page", identifier(page))]),
        )),
        (
            Word::Flow {
                act: Flowed::Finish(typed),
                ..
            },
            Some(flowing),
        ) => finished(flowing, typed),
        _ => None,
    }
}

/// What `word` sets on the setting `view` shows, whose fields are `fields`
/// over what its read answered, `answered`: its set, with that answer
/// changed where the word changes it — the word a choice holds, a toggle
/// turned over, the chord a capture recorded, the row a capture emptied
/// taken away, or a row the capture that adds one recorded added — or, for a
/// command chosen to bind, the page gone into it (`page.into`), which asks
/// nothing of what the read answered, so a send of the prompt chooses one as
/// a press does; and nothing where the word names no field of these, or
/// where it changes the read's answer and none is held.
fn changed(
    view: &View,
    fields: &[Field],
    answered: Option<&Value>,
    word: &Word,
) -> Option<(String, Value)> {
    let set = |value: Value| {
        view.setting
            .as_ref()
            .map(|setting| (format!("settings.{setting}.set"), value))
    };
    if let Word::Picked {
        part: Part::Adding(path),
        value,
        ..
    } = word
    {
        return offers(fields, path, value).then(|| {
            (
                "page.into".to_owned(),
                Value::object([
                    ("page", identifier(view.page)),
                    ("topic", Value::text(value)),
                ]),
            )
        });
    }
    let answered = answered?;
    match word {
        Word::Picked {
            part: Part::Field(path),
            value,
            ..
        } => match field_at(fields, path) {
            Some(Field::Choice { choices, .. })
                if choices.iter().any(|(word, _)| word == value) =>
            {
                set(edited(answered, path, Value::text(value))?)
            }
            _ => None,
        },
        Word::Pressed {
            press: Press::Toggle(path),
            ..
        } => match field_at(fields, path) {
            Some(Field::Toggle { on, .. }) => set(edited(answered, path, Value::Bool(!on))?),
            _ => None,
        },
        Word::Captured { path, chord, .. }
            if !chord.is_empty() && added_at(fields, path).is_some() =>
        {
            let (list, add) = added_at(fields, path)?;
            let mut row = vec![
                ("command", Value::text(add.chosen.as_deref()?)),
                ("key", Value::text(chord)),
            ];
            if add.with_chord {
                row.push(("chord", Value::Bool(false)));
            }
            set(appended(answered, list, Value::object(row))?)
        }
        Word::Captured { path, chord, .. } => match field_at(fields, path) {
            Some(Field::Capture {
                removable: true, ..
            }) if chord.is_empty() => {
                let row = path.rsplit_once('.').map_or(path.as_str(), |(row, _)| row);
                set(removed(answered, row)?)
            }
            Some(Field::Capture { .. }) if !chord.is_empty() => {
                set(edited(answered, path, Value::text(chord))?)
            }
            _ => None,
        },
        _ => None,
    }
}

/// Every help page's topic `source`'s text links, as [`Source::topic`]
/// writes it.
fn links(source: Source) -> Vec<String> {
    let mut found = Vec::new();
    if let Some(document) = source.document() {
        for block in &document.blocks {
            linked_in(block, &mut found);
        }
    }
    found
}

/// Every topic `block` links, into `found`.
fn linked_in(block: &Block, found: &mut Vec<String>) {
    let mut inlines = |inlines: &[Inline]| {
        for inline in inlines {
            inline_links(inline, found);
        }
    };
    match block {
        Block::Heading { text, .. } | Block::Paragraph(text) => inlines(text),
        Block::List { items, .. } => {
            for item in items {
                for block in item {
                    linked_in(block, found);
                }
            }
        }
        Block::Quote(blocks) => {
            for block in blocks {
                linked_in(block, found);
            }
        }
        Block::Table { head, rows } => {
            for cell in head.iter().chain(rows.iter().flatten()) {
                inlines(cell);
            }
        }
        Block::Code { .. } | Block::Break => {}
    }
}

/// Every topic `inline` links, into `found`.
fn inline_links(inline: &Inline, found: &mut Vec<String>) {
    match inline {
        Inline::Link { text, target } => {
            if let Some(topic) = opened_by(target) {
                found.push(topic);
            }
            for inline in text {
                inline_links(inline, found);
            }
        }
        Inline::Emphasis(held) | Inline::Strong(held) => {
            for inline in held {
                inline_links(inline, found);
            }
        }
        Inline::Text(_) | Inline::Code(_) => {}
    }
}

/// The help page's topic a link's `target` opens, where it is a page an
/// install carries or a wiki text, by the extension its format is written
/// under.
fn opened_by(target: &Target) -> Option<String> {
    let Target::Page { path, .. } = target else {
        return None;
    };
    if let Some(rest) = path.strip_prefix("../catalog/wiki/") {
        let (file, extension) = rest.rsplit_once('.')?;
        return Source::wiki(&format!("wiki/{file}"))
            .filter(|source| {
                matches!(source, Source::Wiki(text, _) if text.format.extension() == extension)
            })
            .map(Source::topic);
    }
    Source::page(path.strip_suffix(".md")?).map(Source::topic)
}

/// The anchor a heading of `text` is linked by, as a forge writes one:
/// lower-case letters and digits, each space a `-`, and nothing else.
#[must_use]
pub fn slug_of(text: &str) -> String {
    text.chars()
        .filter_map(|character| match character {
            ' ' | '-' => Some('-'),
            character if character.is_ascii_alphanumeric() => Some(character.to_ascii_lowercase()),
            _ => None,
        })
        .collect()
}

/// What `inlines` say with every mark taken away.
fn plain(inlines: &[Inline]) -> String {
    inlines
        .iter()
        .map(|inline| match inline {
            Inline::Text(text) | Inline::Code(text) => text.clone(),
            Inline::Emphasis(held) | Inline::Strong(held) | Inline::Link { text: held, .. } => {
                plain(held)
            }
        })
        .collect()
}

/// The markup of `view`, alone: its section, whole.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        ThePage { view: view.clone() }
    })
}

/// One page of the settings, the help or the dev pages: a section named by
/// what it is, holding what it shows.
///
/// **The registries page is as tall as the area it is drawn in**, from the
/// design system's `md` breakpoint on, so its list and the entry drawn whole
/// beside it each scroll in a box of their own ([`Listed`]) — the workspace
/// area, or the drawer's content, which a tab panel fills with no space of its
/// own above the page where the drawer holds other pages too
/// (`crate::drawer`), so the page is as tall there as in a drawer holding it
/// alone; every other page is as tall as what it holds, the area around it
/// scrolling it.
#[component]
pub fn ThePage(view: View) -> Element {
    let View {
        place,
        page,
        locale,
        filtering,
        shows,
        ..
    } = view;
    let id = format!("noctua-page-{}", letter(place));
    let said = shown_as(&shows);
    let filled = matches!(shows, Shows::Registries { .. });
    let empty = crate::text::said(
        if filtering {
            Text::ListNothingMatches
        } else {
            Text::PageNothing
        },
        locale,
    );
    rsx! {
        if filled {
            section { id, class: "box-border flex flex-col gap-4 p-4 md:h-full", "data-noctua-page": said,
                Showing { place, page, locale, empty, shows }
            }
        } else {
            section { id, class: "flex flex-col gap-4 p-4", "data-noctua-page": said,
                Showing { place, page, locale, empty, shows }
            }
        }
    }
}

/// What one page shows, inside its section, its lists saying `empty` where
/// they hold nothing.
#[component]
fn Showing(place: Place, page: u64, locale: Locale, empty: String, shows: Shows) -> Element {
    rsx! {
        match shows {
            Shows::Settings { heading, label, categories, listed, settings } => rsx! {
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{heading}" }
                div { class: "flex flex-row flex-wrap gap-8",
                    Entries { place, empty: empty.clone(), part: Part::Categories, label, entries: categories }
                    div { class: "flex-1",
                        Entries { place, empty, part: Part::Settings, label: listed, entries: settings }
                    }
                }
            },
            Shows::Setting { title, line, form, labels } => rsx! {
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{title}" }
                Paragraph { tone: ParagraphTone::Muted, "{line}" }
                if let Some(labels) = labels {
                    div { "data-noctua-labels": "us",
                        Paragraph { tone: ParagraphTone::Muted, "{labels}" }
                    }
                }
                match form {
                    Some(Ok(fields)) => rsx! {
                        Form { place, locale, fields }
                    },
                    Some(Err(said)) => rsx! {
                        Paragraph { tone: ParagraphTone::Danger, "{said}" }
                    },
                    None => rsx! {},
                }
            },
            Shows::Listed { heading, entries, .. } => rsx! {
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{heading}" }
                Entries { place, empty, part: Part::Pages, label: heading, entries }
            },
            Shows::Text(source) => rsx! {
                Written { place, locale, source }
            },
            Shows::Registries { heading, found, count, whole } => rsx! {
                Listed { place, page, locale, empty, heading, found, count, whole }
            },
            Shows::Registered(entry) => rsx! {
                Whole { place, entry, beside: false }
                div { class: "flex flex-row flex-wrap gap-2",
                    Button {
                        variant: ButtonVariant::Outline,
                        tone: ButtonTone::Neutral,
                        size: ButtonSize::Small,
                        label: crate::text::said(Text::PageBack, locale),
                        action: press_word(place, &Press::Back),
                    }
                }
            },
            Shows::Read { title, answer, follows, next, back } => rsx! {
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{title}" }
                match answer {
                    Some(Ok(value)) if follows => rsx! {
                        Followed { place, locale, title: title.clone(), value }
                    },
                    Some(Ok(value)) => rsx! {
                        Answered { place, locale, at: String::new(), value }
                    },
                    Some(Err(said)) => rsx! {
                        Paragraph { tone: ParagraphTone::Danger, "{said}" }
                    },
                    None => rsx! {},
                }
                if back || next.is_some() {
                    div { class: "flex flex-row flex-wrap gap-2",
                        if back {
                            Button {
                                variant: ButtonVariant::Outline,
                                tone: ButtonTone::Neutral,
                                size: ButtonSize::Small,
                                label: crate::text::said(Text::PagePrevious, locale),
                                action: press_word(place, &Press::Back),
                            }
                        }
                        if next.is_some() {
                            Button {
                                variant: ButtonVariant::Outline,
                                tone: ButtonTone::Neutral,
                                size: ButtonSize::Small,
                                label: crate::text::said(Text::PageNext, locale),
                                action: press_word(place, &Press::Next),
                            }
                        }
                    }
                }
            },
            Shows::History { heading, steps } => rsx! {
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{heading}" }
                match steps {
                    Some(Ok(stepped)) => rsx! {
                        Steps { place, locale, stepped }
                    },
                    Some(Err(said)) => rsx! {
                        Paragraph { tone: ParagraphTone::Danger, "{said}" }
                    },
                    None => rsx! {},
                }
            },
            Shows::Agents { heading, listed, flowing } => rsx! {
                match flowing {
                    Some(flowing) => rsx! {
                        InFlow { place, locale, flowing }
                    },
                    None => rsx! {
                        Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{heading}" }
                        Agents { place, locale, listed }
                    },
                }
            },
            Shows::Unknown(said) => rsx! {
                Paragraph { tone: ParagraphTone::Muted, "{said}" }
            },
        }
    }
}

/// What an agent is granted, `granted`, as its row says it in `locale`: each
/// feature in the order listed, one whose grant is past its time said as
/// expired.
fn granted_said(granted: &[Granted], locale: Locale) -> String {
    granted
        .iter()
        .map(|one| {
            if one.expired {
                crate::text::said_with(Text::AgentsExpired, locale, &[("feature", &one.feature)])
            } else {
                one.feature.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// The person's agents, as `agents.list` answered them: the control that
/// begins the flow making one, then a table of every agent — its label, its
/// identifier, its budget and the features it is granted, one past its time
/// said as expired ([`granted_said`]) — each row ending in the control that
/// begins the flow granting it a feature and the one that revokes it, each
/// named by the agent's label; the refusal where the read was refused.
#[component]
fn Agents(place: Place, locale: Locale, listed: Option<Result<Vec<Agent>, String>>) -> Element {
    let make = title_of("agents.create", locale);
    let columns = [
        Text::AgentsColumnLabel,
        Text::AgentsColumnAgent,
        Text::AgentsColumnBudget,
        Text::AgentsColumnGranted,
    ]
    .map(|text| crate::text::said(text, locale));
    match listed {
        None => rsx! {},
        Some(Err(said)) => rsx! {
            Paragraph { tone: ParagraphTone::Danger, "{said}" }
        },
        Some(Ok(agents)) => rsx! {
            div { class: "flex flex-row flex-wrap gap-2",
                Button {
                    variant: ButtonVariant::Outline,
                    tone: ButtonTone::Neutral,
                    size: ButtonSize::Small,
                    label: make,
                    action: press_word(place, &Press::Make),
                }
            }
            if agents.is_empty() {
                Paragraph { tone: ParagraphTone::Muted, {crate::text::said(Text::AgentsNone, locale)} }
            } else {
                Table {
                    name: format!("noctua-{}-agents", letter(place)),
                    caption: crate::text::said(Text::PageAgents, locale),
                    hide_caption: true,
                    TableSection { kind: TableSectionKind::Head,
                        TableRow {
                            for column in columns {
                                TableHeaderCell { "{column}" }
                            }
                            TableHeaderCell {}
                        }
                    }
                    TableSection { kind: TableSectionKind::Body,
                        for agent in agents {
                            TableRow {
                                TableCell { "{agent.label}" }
                                TableCell { Code { "{agent.agent}" } }
                                TableCell { "{agent.budget}" }
                                TableCell { {granted_said(&agent.granted, locale)} }
                                TableCell {
                                    div { class: "flex flex-row flex-wrap gap-2",
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            tone: ButtonTone::Neutral,
                                            size: ButtonSize::Small,
                                            label: crate::text::said_with(Text::AgentsGrantFor, locale, &[("label", &agent.label)]),
                                            action: press_word(place, &Press::Grant(agent.agent.clone())),
                                        }
                                        Button {
                                            variant: ButtonVariant::Outline,
                                            tone: ButtonTone::Danger,
                                            size: ButtonSize::Small,
                                            label: crate::text::said_with(Text::AgentsRevokeFor, locale, &[("label", &agent.label)]),
                                            action: press_word(place, &Press::Revoke(agent.agent.clone())),
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        },
    }
}

/// A flow of small tasks the page of the person's agents went into: its
/// heading, the design system's `TaskFlow` on the task it stands on — its one
/// control holding what the state holds of it, named so the two places a page
/// is drawn in never share an id ([`control_name`]) — and the control that
/// leaves it, `page.back`.
#[component]
fn InFlow(place: Place, locale: Locale, flowing: Flowing) -> Element {
    let task = flowing.task();
    let names: Vec<String> = flowing.tasks.iter().map(|task| task.name.clone()).collect();
    let done = flowing
        .stands
        .done
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let asked = usize::try_from(task)
        .ok()
        .and_then(|at| at.checked_sub(1))
        .and_then(|at| flowing.tasks.get(at))
        .cloned();
    rsx! {
        Heading { level: HeadingLevel::_1, size: HeadingSize::H2, "{flowing.title}" }
        TaskFlow {
            name: flow_name(place),
            tasks: names.join("\n"),
            current: task.to_string(),
            done,
            list_label: crate::text::said(Text::FlowTasks, locale),
            progress_label: crate::text::said(Text::FlowProgress, locale),
            done_label: crate::text::said(Text::FlowDone, locale),
            pending_label: crate::text::said(Text::FlowPending, locale),
            continue_label: crate::text::said(Text::FlowContinue, locale),
            back_label: crate::text::said(Text::FlowBack, locale),
            if let Some(asked) = asked {
                Input {
                    name: control_name(place, &asked.control),
                    label: asked.label,
                    value: flowing.stands.holds(&asked.control).unwrap_or_default().to_owned(),
                    required: true,
                    maxlength: asked.most.map(|most| most.to_string()),
                    pattern: asked.number.then(|| "[0-9]+".to_owned()),
                    autocomplete: "off",
                }
            }
        }
        div { class: "flex flex-row flex-wrap gap-2",
            Button {
                variant: ButtonVariant::Transparent,
                tone: ButtonTone::Neutral,
                size: ButtonSize::Small,
                label: crate::text::said(Text::FlowCancel, locale),
                action: press_word(place, &Press::Back),
            }
        }
    }
}

/// What a page says it shows, on its section, for a test's witness to read:
/// its kind, and how its read stands or the page it draws — **the page of the
/// person's steps how many it lists, and the page of their agents how many it
/// lists and how many grants it draws as expired, or the flow it stands in**,
/// so a step or an agent made elsewhere is seen reaching the page, and a grant
/// passing its time seen drawn as expired by the window alone
/// ([`Kept::lapsed`]).
fn shown_as(shows: &Shows) -> String {
    let read = |answered: bool, refused: bool| {
        if refused {
            "refused"
        } else if answered {
            "answered"
        } else {
            "waiting"
        }
    };
    match shows {
        Shows::Settings { .. } => "settings:-".to_owned(),
        Shows::Setting { form, .. } => format!(
            "setting:{}",
            read(matches!(form, Some(Ok(_))), matches!(form, Some(Err(_))))
        ),
        Shows::Listed { kind, .. } => format!("{kind}:-"),
        Shows::Text(source) => format!("text:{}", source.topic()),
        Shows::Registries { count, whole, .. } => format!(
            "registries:{count}:{}",
            whole
                .as_ref()
                .map_or_else(|| "-".to_owned(), |entry| entry.value.clone())
        ),
        Shows::Registered(entry) => format!("entry:{}", entry.value),
        Shows::Read { answer, .. } => format!(
            "read:{}",
            read(
                matches!(answer, Some(Ok(_))),
                matches!(answer, Some(Err(_)))
            )
        ),
        Shows::History { steps, .. } => match steps {
            Some(Ok(stepped)) => format!("history:answered:{}", stepped.steps.len()),
            _ => format!("history:{}", read(false, matches!(steps, Some(Err(_))))),
        },
        Shows::Agents {
            listed, flowing, ..
        } => {
            let read = read(
                matches!(listed, Some(Ok(_))),
                matches!(listed, Some(Err(_))),
            );
            match flowing {
                Some(flowing) => format!(
                    "agents:{read}:{}:{}",
                    if flowing.agent.is_some() {
                        "grant"
                    } else {
                        "create"
                    },
                    flowing.task()
                ),
                None => match listed {
                    Some(Ok(agents)) => format!(
                        "agents:{read}:{}:{}",
                        agents.len(),
                        agents
                            .iter()
                            .flat_map(|agent| &agent.granted)
                            .filter(|granted| granted.expired)
                            .count()
                    ),
                    _ => format!("agents:{read}"),
                },
            }
        }
        Shows::Unknown(_) => "unknown:-".to_owned(),
    }
}

/// The registries page: its heading, how many entries the prompt's text
/// found where it lists fewer than that, the entries it lists, and the one
/// drawn whole beside them.
///
/// **The list and the entry drawn whole each scroll in a box of their own**,
/// from the design system's `md` breakpoint on, where the page is as tall as
/// the area it is drawn in ([`ThePage`]): a keyboard walking the list down
/// scrolls the list alone, so the entry it is on stays in view beside it,
/// however far down the list it walked. The heading and what the page says of
/// what it found scroll with the list, so an area too short for them still
/// holds the list and the column whole beside them. **The list's heading and
/// the entry's name each open their box with no space above them** ([`Whole`]),
/// and **the column opens at its top for each entry it comes to hold**,
/// however far a person scrolled it for the one before, the page's script
/// reading which entry it holds off `data-noctua-whole`
/// (`crate::page::SCRIPT`). **And the column is never shorter than the
/// entry's name**, however many lines the name breaks onto in it: the list
/// asks the row for no height of its own (`contain-size`) and the column for
/// the name's alone, what the entry holds below the name standing in a box of
/// no height whose overflow the column scrolls ([`Whole`]), and the row is no
/// shorter than what it holds asks. So the column holds the entry's name
/// whole wherever its area holds the name below the page's own space. With
/// the footer at its least, its info line folded and its prompt one line,
/// that is in the workspace area at every height the window takes, the
/// sidebar shown or not and the drawer open below it or not, for a name of
/// two lines at most — as the catalog's longest are where the column is
/// narrowest, the window at the `md` breakpoint and the sidebar shown — and
/// in the drawer, at the share it keeps until a person sets one, from a
/// window 270 pixels tall, alone in it or among other pages. A taller footer
/// — the info line expanded over a long message, a prompt of several lines —
/// takes what it grew from the room the two share (`crate::drawer`), so each
/// holds it from a window taller by as much. The window's suite reads the
/// workspace area's at the least height, scrolled and walked, and there the
/// catalog's eight longest names with the sidebar shown in the narrowest
/// window that draws the column, and walks the drawer's at 270, on Linux
/// alone, where it presses keys: under `Xvfb` the drawer was measured holding
/// it from 250, and no suite measures it on macOS or Windows. In a window
/// shorter than the one the drawer holds it from, below 250 pixels under
/// `Xvfb`, the drawer is still taller than the column, but not than the
/// column and the page's own space above it, so the column, as tall as the
/// name still, runs past the drawer's bottom until the drawer's own box is
/// scrolled to it, which holds the name whole there too. The column is a
/// stop of the keyboard, named by the entry's name, since the system's
/// webview gives a box that scrolls no stop of its own and an entry may be
/// taller than the column. Narrower, the column is not drawn, the page is as
/// tall as what it holds and the area around it scrolls it, and the entry
/// chosen opens alone.
#[component]
fn Listed(
    place: Place,
    page: u64,
    locale: Locale,
    empty: String,
    heading: String,
    found: Vec<Found>,
    count: usize,
    whole: Option<Registered>,
) -> Element {
    let more = (count > found.len()).then(|| {
        crate::text::said_with(
            Text::PageListed,
            locale,
            &[
                ("shown", &found.len().to_string()),
                ("found", &count.to_string()),
            ],
        )
    });
    rsx! {
        div { class: "flex flex-row gap-8 md:flex-1",
            div { class: "flex flex-1 flex-col gap-4 md:contain-size md:overflow-y-auto",
                "data-noctua-scrolls": "{page}",
                Heading { level: HeadingLevel::_1, size: HeadingSize::H2, class: "mbs-0", "{heading}" }
                if let Some(more) = more {
                    Paragraph { tone: ParagraphTone::Muted, "{more}" }
                }
                OptionList { name: list_name(place, &Part::Registries), label: heading,
                    empty_label: empty,
                    for one in found {
                        OptionItem {
                            value: one.entry.value,
                            label: one.entry.name,
                            hits: one.hits,
                            detail: one.entry.registry,
                            detail_hits: one.detail_hits,
                            active: one.active,
                        }
                    }
                }
            }
            if let Some(entry) = whole {
                div { class: "hidden md:flex md:flex-col flex-1 md:overflow-y-auto",
                    tabindex: "0",
                    role: "region",
                    "aria-label": "{entry.name}",
                    "data-noctua-whole": "{entry.value}",
                    Whole { place, entry: entry.clone(), beside: true }
                }
            }
        }
    }
}

/// An entry of a registry whole: its name and its registry, then everything
/// it holds in its page's order — a field a paragraph of its own, its name
/// strong before what it holds, and each paragraph, table and block of code
/// as written.
///
/// **Drawn `beside` the list, its name opens the column with no space above
/// it**: the design system's heading holds a space of its own above it,
/// about as tall as the heading, with which a column the drawer's share
/// leaves short drew the entry's name out of view ([`Listed`]). **And with
/// none below it**, everything else it holds in a box of no height after it,
/// which the column's scroll reaches as it reaches any of its overflow: so
/// what the column asks of the row it stands in is the name's height alone,
/// however many lines the name breaks onto, and the row is never shorter
/// than the name. Drawn alone, it opens its page as every page's heading
/// does.
#[component]
fn Whole(place: Place, entry: Registered, beside: bool) -> Element {
    let Registered {
        value,
        registry,
        name,
        holds,
    } = entry;
    let at = value.replace('/', "-");
    let rest = rsx! {
        Paragraph { tone: ParagraphTone::Muted, "{registry}" }
        for (index, held) in holds.into_iter().enumerate() {
            match held {
                Held::Field(field, text) => rsx! {
                    Paragraph { Strong { "{field}" } " " "{text}" }
                },
                Held::Said(text) => rsx! {
                    Paragraph { "{text}" }
                },
                Held::Table(head, rows) => rsx! {
                    Table {
                        name: format!("noctua-{}-whole-{at}-{index}", letter(place)),
                        caption: head.join(", "),
                        hide_caption: true,
                        TableSection { kind: TableSectionKind::Head,
                            TableRow {
                                for cell in head {
                                    TableHeaderCell { "{cell}" }
                                }
                            }
                        }
                        TableSection { kind: TableSectionKind::Body,
                            for row in rows {
                                TableRow {
                                    for cell in row {
                                        TableCell { "{cell}" }
                                    }
                                }
                            }
                        }
                    }
                },
                Held::Code(info, text) => rsx! {
                    CodeBlock { code: text, language: (!info.is_empty()).then_some(info) }
                },
            }
        }
    };
    rsx! {
        if beside {
            Heading { level: HeadingLevel::_2, size: HeadingSize::H3, class: "mbs-0 mbe-0", Code { "{name}" } }
            div { class: "h-0",
                div { class: "flex flex-col gap-2 pbs-8", {rest} }
            }
        } else {
            Heading { level: HeadingLevel::_2, size: HeadingSize::H3, Code { "{name}" } }
            {rest}
        }
    }
}

/// A list a page holds: the design system's `OptionList`.
///
/// Each entry an option, the one chosen its answer, each word of the prompt's
/// text marking the characters it matched and the one the prompt walks
/// active, and what it says where it holds nothing, `empty`.
#[component]
fn Entries(place: Place, empty: String, part: Part, label: String, entries: Vec<Entry>) -> Element {
    rsx! {
        OptionList { name: list_name(place, &part), label,
            empty_label: empty,
            for entry in entries {
                OptionItem {
                    value: entry.value,
                    label: entry.label,
                    hits: entry.hits,
                    detail: entry.detail,
                    detail_hits: entry.detail_hits,
                    selected: entry.selected,
                    active: entry.active,
                }
            }
        }
    }
}

/// A setting's fields.
#[component]
fn Form(place: Place, locale: Locale, fields: Vec<Field>) -> Element {
    rsx! {
        div { class: "flex flex-col gap-4",
            for field in fields {
                Drawn { place, locale, field }
            }
        }
    }
}

/// One field of a setting, drawn as what it holds.
#[component]
fn Drawn(place: Place, locale: Locale, field: Field) -> Element {
    match field {
        Field::Choice {
            path,
            label,
            choices,
            chosen,
        } => rsx! {
            OptionList { name: list_name(place, &Part::Field(path)), label,
                for (word, said) in choices {
                    OptionItem {
                        selected: chosen.as_deref() == Some(word.as_str()),
                        value: word,
                        label: said,
                    }
                }
            }
        },
        // **A yes or a no is the design system's `Switch`**, which says
        // its state either way — `aria-checked`, and its knob — where a
        // pressed button says only that it is pressed. Its own script is not
        // loaded: a press is said by its group, the page's press word, and
        // it shows what the read says until the read answers again.
        Field::Toggle { path, label, on } => rsx! {
            Switch {
                name: press_word(place, &Press::Toggle(path)),
                label,
                on: "true",
                off: "false",
                checked: on,
            }
        },
        Field::Capture {
            path,
            label,
            value,
            removable,
            refused,
            warned,
        } => {
            // **A refusal draws the capture anew**, by a count of its own:
            // the design system's script draws the chord it recorded until
            // the caller writes a value, and the value the read answers again
            // is the one in force before — the same refusal twice among it.
            let (refusal, count) = refused.map_or((None, None), |(said, count)| {
                (Some(said), Some(count.to_string()))
            });
            let named = capture_name(place, &path);
            let warns = (!warned.is_empty()).then(|| named.clone());
            rsx! {
                div { "data-noctua-refused": count, "data-noctua-warned": warns,
                    KeyCapture {
                        name: named,
                        label,
                        value,
                        keyboard: match crate::keys::keyboard() {
                            nc_schema::keys::Keyboard::Linux => KeyCaptureKeyboard::Linux,
                            nc_schema::keys::Keyboard::Windows => KeyCaptureKeyboard::Windows,
                            nc_schema::keys::Keyboard::Mac => KeyCaptureKeyboard::Mac,
                        },
                        capture_label: crate::text::said(Text::SettingsCaptureListening, locale),
                        empty_label: crate::text::said(Text::SettingsCaptureNone, locale),
                        clear_label: removable.then(|| crate::text::said(Text::SettingsCaptureRemove, locale)),
                        refusal,
                    }
                    Warnings { warned }
                }
            }
        }
        Field::Warnings(warned) => rsx! {
            div { "data-noctua-warned": "page",
                Warnings { warned }
            }
        },
        Field::Shown { label, value } => rsx! {
            Paragraph { "{label} " Code { "{value}" } }
        },
        Field::Rows {
            path,
            label,
            rows,
            add,
        } => rsx! {
            Heading { level: HeadingLevel::_2, size: HeadingSize::H3, "{label}" }
            for (_, cells) in rows {
                div { class: "flex flex-row flex-wrap items-center gap-4",
                    for field in cells {
                        Drawn { place, locale, field }
                    }
                }
            }
            if let Some(add) = add {
                Add { place, locale, path, add: *add }
            }
        },
    }
}

/// What each warning about a key or a page's keys says, each in the design
/// system's `MessageBar` in its warning tone, under what it is about.
#[component]
fn Warnings(warned: Vec<String>) -> Element {
    rsx! {
        for said in warned {
            MessageBar { tone: "warning", icon: IconDrawing::WARNING, "{said}" }
        }
    }
}

/// The row that adds a binding to the table of keys at `path`: its heading,
/// once a command is chosen the capture that records its key — first, so it
/// stands beside the rows it adds to, however long the list — and the
/// commands it offers as a list the prompt filters, how many it found said
/// where it lists fewer.
#[component]
fn Add(place: Place, locale: Locale, path: String, add: Adding) -> Element {
    let Adding {
        commands,
        found,
        capture,
        ..
    } = add;
    let more = (found > commands.len()).then(|| {
        crate::text::said_with(
            Text::PageListed,
            locale,
            &[
                ("shown", &commands.len().to_string()),
                ("found", &found.to_string()),
            ],
        )
    });
    let empty = crate::text::said(Text::ListNothingMatches, locale);
    rsx! {
        Heading { level: HeadingLevel::_3, size: HeadingSize::H4,
            {crate::text::said(Text::SettingsAddHeading, locale)}
        }
        if let Some(capture) = capture {
            Drawn { place, locale, field: *capture }
        }
        if let Some(more) = more {
            Paragraph { tone: ParagraphTone::Muted, "{more}" }
        }
        Entries {
            place,
            empty,
            part: Part::Adding(path),
            label: crate::text::said(Text::SettingsAddCommands, locale),
            entries: commands,
        }
    }
}

/// A page, drawn from the tree it is read into ([`drawn_from`]) inside the
/// design system's `Prose`, in its flow.
#[component]
fn Written(place: Place, locale: Locale, source: Source) -> Element {
    let blocks = source
        .document()
        .map(|document| document.blocks)
        .unwrap_or_default();
    rsx! {
        Blocks { place, locale, blocks }
    }
}

/// Each of `blocks` with the anchor a heading of it is linked by — its
/// text's slug, and a number after it for each heading of the same slug
/// before it, as a forge numbers them — and its place among them.
fn anchored(blocks: Vec<Block>) -> Vec<(Block, Option<String>, usize)> {
    let mut slugs: Vec<String> = Vec::new();
    blocks
        .into_iter()
        .enumerate()
        .map(|(at, block)| {
            let anchor = match &block {
                Block::Heading { text, .. } => {
                    let slug = slug_of(&plain(text));
                    let seen = slugs.iter().filter(|one| **one == slug).count();
                    slugs.push(slug.clone());
                    Some(if seen == 0 {
                        slug
                    } else {
                        format!("{slug}-{seen}")
                    })
                }
                _ => None,
            };
            (block, anchor, at)
        })
        .collect()
}

/// The blocks of a page, inside the design system's `Prose`, in its flow.
#[component]
fn Blocks(place: Place, locale: Locale, blocks: Vec<Block>) -> Element {
    rsx! {
        Prose { measure: ProseMeasure::None, flow: true,
            for (block, anchor, at) in anchored(blocks) {
                Blocked { place, locale, block, anchor, at }
            }
        }
    }
}

/// One block of a page, and every block it holds; `anchor`, a heading's.
#[component]
fn Blocked(
    place: Place,
    locale: Locale,
    block: Block,
    anchor: Option<String>,
    at: usize,
) -> Element {
    match block {
        Block::Heading { level, text } => {
            let id = anchor.map(|anchor| format!("noctua-{}-{anchor}", letter(place)));
            rsx! {
                Heading {
                    level: HeadingLevel::ALL.get(level.saturating_sub(1)).copied().unwrap_or_default(),
                    size: match level {
                        1 => HeadingSize::H2,
                        2 => HeadingSize::H3,
                        _ => HeadingSize::H4,
                    },
                    span { id }
                    Inlines { place, locale, inlines: text }
                }
            }
        }
        Block::Paragraph(text) => rsx! {
            Paragraph {
                Inlines { place, locale, inlines: text }
            }
        },
        Block::Code { info, text } => rsx! {
            CodeBlock { code: text, language: (!info.is_empty()).then(|| info.to_owned()) }
        },
        Block::List { start, items } => rsx! {
            List { kind: if start.is_some() { ListKind::Ordered } else { ListKind::Unordered },
                for item in items {
                    ListItem {
                        for (inner, block) in item.into_iter().enumerate() {
                            Blocked { place, locale, block, anchor: None, at: inner }
                        }
                    }
                }
            }
        },
        Block::Quote(blocks) => rsx! {
            Blockquote {
                for (inner, block) in blocks.into_iter().enumerate() {
                    Blocked { place, locale, block, anchor: None, at: inner }
                }
            }
        },
        Block::Table { head, rows } => rsx! {
            Table {
                name: format!("noctua-{}-table-{at}", letter(place)),
                caption: head.iter().map(|cell| plain(cell)).collect::<Vec<_>>().join(", "),
                hide_caption: true,
                TableSection { kind: TableSectionKind::Head,
                    TableRow {
                        for cell in head {
                            TableHeaderCell {
                                Inlines { place, locale, inlines: cell }
                            }
                        }
                    }
                }
                TableSection { kind: TableSectionKind::Body,
                    for row in rows {
                        TableRow {
                            for cell in row {
                                TableCell {
                                    Inlines { place, locale, inlines: cell }
                                }
                            }
                        }
                    }
                }
            }
        },
        Block::Break => rsx! {
            Divider {}
        },
    }
}

/// The inlines of a block, each drawn as the design system draws its mark.
#[component]
fn Inlines(place: Place, locale: Locale, inlines: Vec<Inline>) -> Element {
    rsx! {
        for inline in inlines {
            match inline {
                Inline::Text(text) => rsx! { "{text}" },
                Inline::Code(text) => rsx! {
                    Code { "{text}" }
                },
                Inline::Emphasis(held) => rsx! {
                    Em {
                        Inlines { place, locale, inlines: held }
                    }
                },
                Inline::Strong(held) => rsx! {
                    Strong {
                        Inlines { place, locale, inlines: held }
                    }
                },
                Inline::Link { text, target } => rsx! {
                    Linked { place, locale, text, target }
                },
            }
        }
    }
}

/// A link: to a heading of the page, an anchor; to a page an install
/// carries, a control that opens it; to an address of the web, its text and
/// the address, which the webview leads nowhere.
#[component]
fn Linked(place: Place, locale: Locale, text: Vec<Inline>, target: Target) -> Element {
    match (&target, opened_by(&target)) {
        (_, Some(topic)) => rsx! {
            Button {
                variant: ButtonVariant::Link,
                label: plain(&text),
                action: press_word(place, &Press::Open(topic)),
            }
        },
        (Target::Anchor(anchor), None) => rsx! {
            noctua_design::Link { href: format!("#noctua-{}-{anchor}", letter(place)),
                Inlines { place, locale, inlines: text }
            }
        },
        (Target::Web(address), None) => rsx! {
            Inlines { place, locale, inlines: text }
            " "
            Code { "{address}" }
        },
        (Target::Page { .. }, None) => rsx! {
            Inlines { place, locale, inlines: text }
        },
    }
}

/// A dev page's answer, or a part of one at `at`: each field by its name and
/// what it holds, a list of objects as a table of their fields.
#[component]
fn Answered(place: Place, locale: Locale, at: String, value: Value) -> Element {
    match &value {
        Value::Object(fields) => {
            let fields: Vec<(String, Value)> = fields
                .iter()
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect();
            rsx! {
                div { class: "flex flex-col gap-2",
                    for (name, value) in fields {
                        match &value {
                            Value::Array(rows) if rows.iter().all(|row| matches!(row, Value::Object(_))) => rsx! {
                                Heading { level: HeadingLevel::_2, size: HeadingSize::H4, Code { "{name}" } }
                                Rows { place, locale, at: format!("{at}-{name}"), rows: rows.clone() }
                            },
                            Value::Object(_) => rsx! {
                                Heading { level: HeadingLevel::_2, size: HeadingSize::H4, Code { "{name}" } }
                                Answered { place, locale, at: format!("{at}-{name}"), value: value.clone() }
                            },
                            other => rsx! {
                                Paragraph { Code { "{name}" } " " {text_of(Some(other))} }
                            },
                        }
                    }
                }
            }
        }
        Value::Array(rows) => rsx! {
            Rows { place, locale, at, rows: rows.clone() }
        },
        other => rsx! {
            Paragraph { {text_of(Some(other))} }
        },
    }
}

/// A list of objects as a table: a column for each field any of them holds,
/// in the order met, and a row for each; nothing to show, where it holds none.
#[component]
fn Rows(place: Place, locale: Locale, at: String, rows: Vec<Value>) -> Element {
    let mut columns: Vec<String> = Vec::new();
    for row in &rows {
        if let Value::Object(fields) = row {
            for name in fields.keys() {
                if !columns.contains(name) {
                    columns.push(name.clone());
                }
            }
        }
    }
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            columns
                .iter()
                .map(|name| text_of(field(row, name)))
                .collect()
        })
        .collect();
    if cells.is_empty() {
        return rsx! {
            Paragraph { tone: ParagraphTone::Muted, {crate::text::said(Text::PageNothing, locale)} }
        };
    }
    rsx! {
        Table {
            name: format!("noctua-{}-rows{at}", letter(place)),
            caption: columns.join(", "),
            hide_caption: true,
            TableSection { kind: TableSectionKind::Head,
                TableRow {
                    for name in columns.clone() {
                        TableHeaderCell { Code { "{name}" } }
                    }
                }
            }
            TableSection { kind: TableSectionKind::Body,
                for row in cells {
                    TableRow {
                        for cell in row {
                            TableCell { "{cell}" }
                        }
                    }
                }
            }
        }
    }
}

/// The person's steps, as the page of them draws what `kernel.history`
/// answered (`NOCTUA.md §11.5`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stepped {
    /// The step the next undo takes back, and the agent that made it where
    /// one did — or that there is nothing to undo — as the info line says it
    /// before an undo runs (`crate::over::step_said`).
    pub said: String,
    /// What else stands of that step: that an undo stops at it, and that
    /// the journal does not record it as kept, which an undo refuses.
    pub marks: Vec<String>,
    /// Every step an undo can reach, newest first: its label, who made it,
    /// whether it stands or was undone, and where an undo stops at it or
    /// refuses it — empty where neither.
    pub steps: Vec<[String; 4]>,
}

/// What the page of the person's steps draws of `answered`, `kernel.history`'s
/// answer, in `locale`: the next undo named, and each step listed by who made
/// it — the person, or the agent by its identifier — whether it stands, and
/// where an undo stops at it or refuses it. A field it does not hold is drawn
/// as nothing, never guessed.
#[must_use]
pub fn stepped(answered: &Value, locale: Locale) -> Stepped {
    let said = crate::over::step_said(answered, locale).unwrap_or_default();
    let steps: Vec<&Value> = match field(answered, "steps") {
        Some(Value::Array(steps)) => steps.iter().collect(),
        _ => Vec::new(),
    };
    let is = |step: &Value, name: &str, value: &Value| field(step, name) == Some(value);
    let mut marks = Vec::new();
    if let Some(next) = field(answered, "undo").filter(|next| matches!(next, Value::Object(_))) {
        if is(next, "barrier", &Value::Bool(true)) {
            marks.push(crate::text::said(Text::HistoryBarrier, locale));
        }
        let unrecorded = steps.iter().any(|step| {
            field(step, "unit") == field(next, "unit") && is(step, "recorded", &Value::Bool(false))
        });
        if unrecorded {
            marks.push(crate::text::said(Text::HistoryUnrecorded, locale));
        }
    }
    let steps = steps
        .into_iter()
        .map(|step| {
            let by = match field(step, "agent") {
                Some(Value::Text(agent)) => {
                    crate::text::said_with(Text::HistoryByAgent, locale, &[("agent", agent)])
                }
                _ => crate::text::said(Text::HistoryByYou, locale),
            };
            let undone = is(step, "state", &Value::text("undone"));
            let state = if undone {
                crate::text::said(Text::HistoryUndone, locale)
            } else {
                crate::text::said(Text::HistoryDone, locale)
            };
            let undo = if is(step, "recorded", &Value::Bool(false)) {
                crate::text::said(Text::HistoryNotRecorded, locale)
            } else if !undone && is(step, "barrier", &Value::Bool(true)) {
                crate::text::said(Text::HistoryStops, locale)
            } else {
                String::new()
            };
            [text_of(field(step, "label")), by, state, undo]
        })
        .collect();
    Stepped { said, marks, steps }
}

/// The page of the person's steps: the next undo named, what else stands of
/// it, and a table of every step an undo can reach, its columns named in the
/// window's locale.
#[component]
fn Steps(place: Place, locale: Locale, stepped: Stepped) -> Element {
    let columns = [
        Text::HistoryColumnStep,
        Text::HistoryColumnBy,
        Text::HistoryColumnState,
        Text::HistoryColumnUndo,
    ]
    .map(|column| crate::text::said(column, locale));
    let Stepped { said, marks, steps } = stepped;
    rsx! {
        Paragraph { "{said}" }
        for mark in marks {
            MessageBar { tone: "warning", icon: IconDrawing::WARNING, "{mark}" }
        }
        if steps.is_empty() {
            Paragraph { tone: ParagraphTone::Muted, {crate::text::said(Text::PageNothing, locale)} }
        } else {
            Table {
                name: format!("noctua-{}-steps", letter(place)),
                caption: columns.join(", "),
                hide_caption: true,
                TableSection { kind: TableSectionKind::Head,
                    TableRow {
                        for column in columns.clone() {
                            TableHeaderCell { "{column}" }
                        }
                    }
                }
                TableSection { kind: TableSectionKind::Body,
                    for [label, by, state, undo] in steps {
                        TableRow {
                            TableCell { Code { "{label}" } }
                            TableCell { "{by}" }
                            TableCell { "{state}" }
                            TableCell { "{undo}" }
                        }
                    }
                }
            }
        }
    }
}

/// The live log, followed: the design system's `Log`, a line for each the
/// answer holds, newest last, kept in view as they arrive.
#[component]
fn Followed(place: Place, locale: Locale, title: String, value: Value) -> Element {
    let lines: Vec<String> = match field(&value, "lines") {
        Some(Value::Array(lines)) => lines
            .iter()
            .map(|line| text_of(field(line, "line").or(Some(line))))
            .collect(),
        _ => Vec::new(),
    };
    rsx! {
        Log {
            name: format!("noctua-{}-log", letter(place)),
            label: title,
            resume_label: crate::text::said(Text::PageNewest, locale),
            for line in lines {
                LogLine { "{line}" }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::time::{Duration, Instant};

    use dioxus::prelude::*;
    use nc_canon::Value;
    use nc_catalog::Locale;
    use nc_catalog::interface::Text;

    use super::{
        AGENTS, Answer, Blocks, Entry, FOLLOWS_EVERY, Field, Flowed, Held, Kept, Part, Press,
        Registered, Shows, Source, Topic, View, Word, edited, entries_of, fields, flow_fact,
        followed, markup, read_of, registered, removed, runs, settings_of, slug_of, topic_of, view,
    };
    use crate::commands::{Command, Commands, Texts};
    use crate::mirror::{Kind, Page, Place};

    /// A page of `kind` numbered 4, on `topic`, gone into `trail`.
    fn page(kind: Kind, topic: Option<&str>, trail: &[&str]) -> Page {
        Page {
            id: 4,
            kind,
            topic: topic.map(str::to_owned),
            trail: trail.iter().map(|one| (*one).to_owned()).collect(),
            scroll: 0,
            flow: None,
        }
    }

    /// What `page` shows in the workspace area, over the catalog's commands,
    /// its read come to `answer`, in `locale`.
    fn shown(page: &Page, answer: Option<&Answer>, locale: Locale) -> View {
        let commands = Commands::from_catalog();
        let topic = topic_of(page, &commands).expect("a page of the three kinds");
        view(
            (page, &topic),
            Place::Workspace,
            &commands,
            (answer, None),
            ("", None),
            locale,
        )
    }

    /// An answer of the shape `schema` declares: each property's first word,
    /// no, a key of the grammar, nothing, or one row of its items.
    fn shaped(schema: &Value) -> Value {
        let field = |value: &Value, key: &str| match value {
            Value::Object(fields) => fields.get(key).cloned(),
            _ => None,
        };
        let Some(properties) = field(schema, "properties").and_then(Value::into_object) else {
            return Value::object(Vec::<(&str, Value)>::new());
        };
        Value::Object(
            properties
                .iter()
                .map(|(name, property)| {
                    let kind = match field(property, "type") {
                        Some(Value::Text(ref kind)) => kind.clone(),
                        _ => String::new(),
                    };
                    let words = field(property, "enum").and_then(Value::into_array);
                    let value = match (kind.as_str(), words) {
                        (_, Some(words)) => words.first().cloned().unwrap_or(Value::Null),
                        ("boolean", _) => Value::Bool(false),
                        ("array", _) => Value::Array(vec![shaped(
                            &field(property, "items").unwrap_or(Value::Null),
                        )]),
                        ("integer", _) => Value::Integer(0),
                        _ if name == "command" => Value::text("page.settings"),
                        _ if name == "chord" => Value::text("Shift"),
                        _ => Value::text("KeyS"),
                    };
                    (name.clone(), value)
                })
                .collect(),
        )
    }

    /// The field `path` of the form `view` shows.
    fn form(view: &View) -> Vec<Field> {
        match &view.shows {
            Shows::Setting {
                form: Some(Ok(fields)),
                ..
            } => fields.clone(),
            other => panic!("no form: {other:?}"),
        }
    }

    /// Each value of `name` the markup `written` writes, in order.
    fn values<'a>(written: &'a str, name: &str) -> Vec<&'a str> {
        let opening = format!(" {name}=\"");
        written
            .match_indices(&opening)
            .filter_map(|(at, _)| {
                let rest = &written[at + opening.len()..];
                rest.split_once('"').map(|(value, _)| value)
            })
            .collect()
    }

    /// On the left, the categories, each a word and never a button: the
    /// settings list draws the categories its settings are listed under as an
    /// option list before the list of settings, each category by its display
    /// name in the window's locale, the one chosen its answer, and nothing in
    /// it drawn as a button (`NOCTUA.md §12.15`).
    #[test]
    pub(crate) fn the_categories_are_on_the_left_each_a_word_and_never_a_button() {
        for (locale, named) in [(Locale::En, "Settings"), (Locale::PtBR, "Configurações")] {
            let drawn = shown(&page(Kind::Settings, None, &[]), None, locale);
            let Shows::Settings { categories, .. } = &drawn.shows else {
                panic!("not the settings list: {drawn:?}");
            };
            assert_eq!(
                categories,
                &[Entry {
                    value: "noctua.settings".to_owned(),
                    label: named.to_owned(),
                    detail: None,
                    selected: true,
                    ..Entry::default()
                }]
            );
            let written = markup(&drawn);
            let left = written
                .find("id=\"noctua-w-categories\"")
                .expect("the categories");
            let right = written
                .find("id=\"noctua-w-settings\"")
                .expect("the settings");
            assert!(left < right, "the categories come first: {written}");
            assert!(!written.contains("<button"), "{written}");
            assert!(
                written[left..right].contains("aria-selected=\"true\""),
                "{written}"
            );
            assert_eq!(
                values(&written, "aria-label")[0],
                crate::text::said(Text::PageCategories, locale)
            );
        }
    }

    /// Choosing a category lists its settings on the right, in the
    /// larger space: a category chosen runs `page.into` on the list with it,
    /// and the list gone into a category lists every setting the registry
    /// holds under it — each a word of the same list, by its set's display
    /// name — while a category the list does not hold runs nothing, and one
    /// gone into that the registry does not hold lists the first (§12.15).
    #[test]
    pub(crate) fn choosing_a_category_lists_its_settings_on_the_right() {
        let list = shown(&page(Kind::Settings, None, &[]), None, Locale::En);
        let chose = |value: &str| {
            runs(
                &list,
                None,
                &Word::Picked {
                    place: Place::Workspace,
                    part: Part::Categories,
                    value: value.to_owned(),
                },
            )
        };
        assert_eq!(
            chose("noctua.settings"),
            Some((
                "page.into".to_owned(),
                Value::object([
                    ("page", Value::Integer(4)),
                    ("topic", Value::text("noctua.settings"))
                ])
            ))
        );
        assert_eq!(chose("noctua.other"), None);
        let commands = Commands::from_catalog();
        let every: Vec<String> = settings_of(&commands)
            .iter()
            .map(|set| set.name.clone())
            .collect();
        assert_eq!(every.len(), 8, "{every:?}");
        for trail in [&["noctua.settings"][..], &["nothing.here"]] {
            let gone = shown(&page(Kind::Settings, None, trail), None, Locale::En);
            let Shows::Settings { settings, .. } = &gone.shows else {
                panic!("not the settings list");
            };
            // Every setting, then the page of the person's agents, listed
            // under the category `agents.list` is.
            let (agents, listed) = settings.split_last().expect("the list holds rows");
            assert_eq!(agents.value, AGENTS);
            assert_eq!(agents.label, "Your agents");
            assert_eq!(
                listed
                    .iter()
                    .map(|entry| format!("settings.{}.set", entry.value))
                    .collect::<Vec<_>>(),
                every
            );
            assert!(settings.iter().all(|entry| !entry.label.is_empty()));
            let written = markup(&gone);
            let larger = written.find("class=\"flex-1\"").expect("the larger space");
            assert!(
                larger
                    < written
                        .find("id=\"noctua-w-settings\"")
                        .expect("the settings"),
                "{written}"
            );
        }
    }

    /// Each setting opens a page of its own, drawn from its schema: a
    /// setting chosen runs `page.open` on it, where its list is drawn; and the
    /// page of every setting the catalog holds is that one setting, its set's
    /// display name its heading and each property of its set's schema a field
    /// drawn by what it holds — and nothing written for any one setting
    /// (§12.15, §10.10).
    #[test]
    pub(crate) fn each_setting_opens_a_page_of_its_own_drawn_from_its_schema() {
        let list = shown(&page(Kind::Settings, None, &[]), None, Locale::En);
        assert_eq!(
            runs(
                &list,
                None,
                &Word::Picked {
                    place: Place::Workspace,
                    part: Part::Settings,
                    value: "appearance".to_owned()
                }
            ),
            Some((
                "page.open".to_owned(),
                Value::object([
                    ("kind", Value::text("settings")),
                    ("topic", Value::text("appearance")),
                    ("in", Value::text("workspace"))
                ])
            ))
        );
        let commands = Commands::from_catalog();
        for set in settings_of(&commands) {
            let setting = set
                .name
                .strip_prefix("settings.")
                .and_then(|rest| rest.strip_suffix(".set"))
                .expect("a set");
            let schema = nc_canon::parse(&set.schema).expect("a schema");
            let answer = Answer::Answered(shaped(&schema));
            let drawn = shown(
                &page(Kind::Settings, Some(setting), &[]),
                Some(&answer),
                Locale::En,
            );
            let fields = form(&drawn);
            let Some(properties) = (match &schema {
                Value::Object(fields) => fields.get("properties").cloned(),
                _ => None,
            })
            .and_then(Value::into_object) else {
                panic!("{setting}: no properties");
            };
            assert_eq!(fields.len(), properties.len(), "{setting}: {fields:?}");
            for (field, (name, property)) in fields.iter().zip(&properties) {
                let kind = match property {
                    Value::Object(property) => property.get("type").cloned(),
                    _ => None,
                };
                let is = match field {
                    Field::Choice { .. } => "a choice",
                    Field::Toggle { .. } => "a toggle",
                    Field::Capture { .. } => "a capture",
                    Field::Rows { .. } => "rows",
                    Field::Shown { .. } => "shown",
                    Field::Warnings(_) => "warnings",
                };
                let expected = match (name.as_str(), kind.as_ref()) {
                    ("leader", _) => "a capture",
                    (_, Some(Value::Text(kind))) if kind == "boolean" => "a toggle",
                    (_, Some(Value::Text(kind))) if kind == "array" => "rows",
                    _ => "a choice",
                };
                assert_eq!(is, expected, "{setting}.{name}");
                if let Field::Choice { chosen, .. } = field {
                    assert!(chosen.is_some(), "{setting}.{name}: the word in force");
                }
            }
            let written = markup(&drawn);
            assert_eq!(written.matches("<h1").count(), 1, "{setting}: {written}");
            let title = &set.texts(Locale::En).expect("its texts").title;
            assert!(
                written.contains(&title.replace('\'', "&#39;")),
                "{setting}: {written}"
            );
        }
        // **A yes or a no says its state either way**: MCP off is a switch
        // whose state is written `false`, and on one written `true`.
        for (on, checked) in [(false, "false"), (true, "true")] {
            let answer = Answer::Answered(Value::object([("on", Value::Bool(on))]));
            let written = markup(&shown(
                &page(Kind::Settings, Some("mcp"), &[]),
                Some(&answer),
                Locale::En,
            ));
            assert_eq!(values(&written, "role"), ["switch"], "{written}");
            assert_eq!(values(&written, "aria-checked"), [checked], "{written}");
            assert_eq!(
                values(&written, "data-nd-group"),
                ["page:w:toggle:on"],
                "{written}"
            );
        }
    }

    /// A word of a setting is said by the interface's own text for it, by
    /// its locale's own name where it is a locale's tag, and as written
    /// otherwise, in the window's locale.
    #[test]
    fn a_word_of_a_setting_is_said_by_its_text_its_locales_name_or_as_written() {
        for (setting, word, locale, said) in [
            ("appearance", "dark", Locale::En, "Dark"),
            ("appearance", "dark", Locale::PtBR, "Escuro"),
            (
                "footer",
                "hidden",
                Locale::PtBR,
                "Oculto até ser necessário",
            ),
            ("language", "system", Locale::En, "The system's language"),
            ("language", "pt-BR", Locale::En, "Português do Brasil"),
            ("language", "en", Locale::PtBR, "English"),
            ("other", "dark", Locale::En, "dark"),
        ] {
            assert_eq!(super::word_said(setting, word, locale), said);
        }
    }

    /// A choice, a toggle and a capture run their setting's set with the
    /// answer its read gave changed in the one place the person changed it —
    /// a capture emptied taking its row away — and a word naming nothing the
    /// page drew runs nothing.
    #[test]
    pub(crate) fn a_press_on_a_setting_runs_its_set_with_that_one_change() {
        let answer = |text: &str| Answer::Answered(nc_canon::parse(text).expect("an answer"));
        let set = |setting: &str, text: &str| {
            Some((
                format!("settings.{setting}.set"),
                nc_canon::parse(text).expect("arguments"),
            ))
        };
        let on = |setting: &str, read: &Answer, word: Word| {
            let drawn = shown(
                &page(Kind::Settings, Some(setting), &[]),
                Some(read),
                Locale::En,
            );
            runs(&drawn, Some(read), &word)
        };
        let picked = |path: &str, value: &str| Word::Picked {
            place: Place::Workspace,
            part: Part::Field(path.to_owned()),
            value: value.to_owned(),
        };
        let captured = |path: &str, chord: &str| Word::Captured {
            place: Place::Workspace,
            path: path.to_owned(),
            chord: chord.to_owned(),
        };
        let appearance = answer(r#"{"mode":"system"}"#);
        assert_eq!(
            on("appearance", &appearance, picked("mode", "dark")),
            set("appearance", r#"{"mode":"dark"}"#)
        );
        assert_eq!(on("appearance", &appearance, picked("mode", "sepia")), None);
        assert_eq!(on("appearance", &appearance, picked("other", "dark")), None);
        let mcp = answer(r#"{"on":false}"#);
        assert_eq!(
            on(
                "mcp",
                &mcp,
                Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Toggle("on".to_owned())
                }
            ),
            set("mcp", r#"{"on":true}"#)
        );
        let leader = answer(r#"{"leader":"Control+Alt+Space"}"#);
        assert_eq!(
            on("leader", &leader, captured("leader", "Control+Alt+KeyK")),
            set("leader", r#"{"leader":"Control+Alt+KeyK"}"#)
        );
        assert_eq!(
            on("leader", &leader, captured("leader", "")),
            None,
            "a Leader is never taken away"
        );
        let keys = answer(
            r#"{"keys":[{"command":"page.settings","key":"KeyS"},{"command":"page.help","key":"KeyH"}]}"#,
        );
        assert_eq!(
            on("menu-keys", &keys, captured("keys.1.key", "KeyJ")),
            set(
                "menu-keys",
                r#"{"keys":[{"command":"page.settings","key":"KeyS"},{"command":"page.help","key":"KeyJ"}]}"#
            )
        );
        assert_eq!(
            on("menu-keys", &keys, captured("keys.0.key", "")),
            set(
                "menu-keys",
                r#"{"keys":[{"command":"page.help","key":"KeyH"}]}"#
            )
        );
        assert_eq!(on("menu-keys", &keys, captured("keys.2.key", "KeyJ")), None);
        let chords = answer(r#"{"chords":[{"command":"page.close","key":"KeyQ","chord":false}]}"#);
        assert_eq!(
            on(
                "chords",
                &chords,
                Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Toggle("chords.0.chord".to_owned())
                }
            ),
            set(
                "chords",
                r#"{"chords":[{"chord":true,"command":"page.close","key":"KeyQ"}]}"#
            )
        );
        let chord = answer(r#"{"chord":"Shift"}"#);
        assert_eq!(
            on("chord", &chord, picked("chord", "Control")),
            set("chord", r#"{"chord":"Control"}"#)
        );
        assert_eq!(on("chord", &chord, picked("chord", "Hyper")), None);
        let refused = Answer::Refused(format!(
            "[{}] no",
            nc_catalog::ErrorCode::PolicyDenied.code()
        ));
        assert_eq!(on("appearance", &refused, picked("mode", "dark")), None);
    }

    /// The shortcut settings' pages draw the design system's key capture for
    /// the Leader and for each key a table binds, its row's command named and
    /// a row's capture able to take the row away, the chord modifier as a
    /// choice among the grammar's modifiers; every text the interface's own,
    /// in the window's locale.
    #[test]
    pub(crate) fn the_shortcut_pages_record_a_key_by_the_key_capture() {
        for locale in Locale::ALL {
            let leader = Answer::Answered(
                nc_canon::parse(r#"{"leader":"Control+Alt+Space"}"#).expect("an answer"),
            );
            let written = markup(&shown(
                &page(Kind::Settings, Some("leader"), &[]),
                Some(&leader),
                *locale,
            ));
            assert_eq!(values(&written, "data-nd-key-capture"), ["w.leader"]);
            assert!(
                values(&written, "data-nd-value").contains(&"Control+Alt+Space"),
                "{written}"
            );
            assert_eq!(
                values(&written, "data-nd-capture-label"),
                [crate::text::said(Text::SettingsCaptureListening, *locale)]
            );
            assert!(!written.contains("nd-key-capture-clear"), "{written}");
            let keys = Answer::Answered(
                nc_canon::parse(r#"{"keys":[{"command":"page.settings","key":"KeyS"}]}"#)
                    .expect("an answer"),
            );
            let written = markup(&shown(
                &page(Kind::Settings, Some("menu-keys"), &[]),
                Some(&keys),
                *locale,
            ));
            assert_eq!(values(&written, "data-nd-key-capture"), ["w.keys.0.key"]);
            assert!(
                written.contains(&crate::footer::title_of("page.settings", *locale)),
                "{written}"
            );
            assert_eq!(
                values(&written, "aria-label")
                    .iter()
                    .filter(
                        |label| **label == crate::text::said(Text::SettingsCaptureRemove, *locale)
                    )
                    .count(),
                1,
                "{written}"
            );
            let chord =
                Answer::Answered(nc_canon::parse(r#"{"chord":"Shift"}"#).expect("an answer"));
            let drawn = shown(
                &page(Kind::Settings, Some("chord"), &[]),
                Some(&chord),
                *locale,
            );
            let fields = form(&drawn);
            let [
                Field::Choice {
                    choices, chosen, ..
                },
            ] = fields.as_slice()
            else {
                panic!("the chord modifier is no choice");
            };
            assert_eq!(
                choices
                    .iter()
                    .map(|(word, _)| word.as_str())
                    .collect::<Vec<_>>(),
                ["Control", "Alt", "Shift", "Super"]
            );
            assert_eq!(chosen.as_deref(), Some("Shift"));
        }
    }

    /// Each row of the chords' page draws its yes or no as the design
    /// system's switch, in either state, named by the row's command and read
    /// after the command it binds, in the window's locale.
    #[test]
    pub(crate) fn a_rows_yes_or_no_is_a_switch_named_by_its_command() {
        for locale in Locale::ALL {
            let chords = Answer::Answered(
                nc_canon::parse(
                    r#"{"chords":[{"command":"page.close","key":"KeyQ","chord":true},{"command":"page.next","key":"KeyN","chord":false}]}"#,
                )
                .expect("an answer"),
            );
            let written = markup(&shown(
                &page(Kind::Settings, Some("chords"), &[]),
                Some(&chords),
                *locale,
            ));
            assert_eq!(
                values(&written, "data-nd-group"),
                [
                    "page:w:toggle:chords.0.chord",
                    "page:w:toggle:chords.1.chord"
                ]
            );
            assert_eq!(written.matches(" role=\"switch\"").count(), 2, "{written}");
            assert_eq!(values(&written, "aria-checked"), ["true", "false"]);
            assert_eq!(values(&written, "aria-pressed"), Vec::<&str>::new());
            for (at, command) in ["page.close", "page.next"].into_iter().enumerate() {
                let title = crate::footer::title_of(command, *locale);
                let named = crate::text::said_with(
                    Text::SettingsWithChord,
                    *locale,
                    &[("command", title.as_str())],
                );
                assert!(named.contains(&title), "{named}");
                let switch = written
                    .find(&format!("page:w:toggle:chords.{at}.chord"))
                    .expect("the row's switch");
                assert!(
                    written[switch..].contains(&named),
                    "the switch of {command} is named by it: {written}"
                );
                assert!(
                    written[..switch].contains(&format!(">{command}</code>")),
                    "{command} comes before its switch: {written}"
                );
            }
        }
    }

    /// A chord a key capture recorded that the kernel refuses stands on that
    /// capture as its refusal, as the info line said it — the set it ran
    /// refused, and no other command — the capture drawn anew at each
    /// refusal, the same one again among them, over the chord in force; and
    /// none stands once a chord recorded there is set.
    #[test]
    pub(crate) fn a_refused_chord_is_drawn_on_its_capture_anew_until_one_is_set() {
        let commands = Commands::from_catalog();
        let drawn = |setting: &str, kept: &Kept| {
            let shown = page(Kind::Settings, Some(setting), &[]);
            let topic = topic_of(&shown, &commands).expect("a setting's page");
            markup(&view(
                (&shown, &topic),
                Place::Workspace,
                &commands,
                (kept.answer(), kept.refusal()),
                ("", None),
                Locale::En,
            ))
        };
        let read = |kept: &mut Kept, setting: &str, answer: &str| {
            let command = format!("settings.{setting}.read");
            kept.next(
                Some(4),
                Some((command.clone(), Value::object(Vec::<(&str, Value)>::new()))),
                Instant::now(),
            )
            .expect("asked when shown");
            assert!(kept.answered(
                4,
                &command,
                Some(Answer::Answered(
                    nc_canon::parse(answer).expect("an answer")
                ))
            ));
        };
        let said = |code: nc_catalog::ErrorCode| format!("[{}] refused", code.code());
        let collides = said(nc_catalog::ErrorCode::ChannelShortcutLeaderCollides);
        let mut kept = Kept::default();
        read(&mut kept, "leader", r#"{"leader":"Control+Alt+Space"}"#);
        assert!(!drawn("leader", &kept).contains("data-noctua-refused"));
        kept.capturing("leader", "settings.leader.set");
        kept.ran(
            "page.open",
            Some(&said(nc_catalog::ErrorCode::KernelShellUnknown)),
        );
        assert_eq!(kept.refusal(), None, "another command's refusal");
        kept.ran("settings.leader.set", Some(collides.as_str()));
        let refusal = kept.refusal().expect("the refusal stands").clone();
        assert_eq!(
            (refusal.path.as_str(), refusal.said.as_str(), refusal.count),
            ("leader", collides.as_str(), 1)
        );
        let once = drawn("leader", &kept);
        assert_eq!(values(&once, "data-noctua-refused"), ["1"], "{once}");
        assert_eq!(values(&once, "data-nd-refused"), ["true"], "{once}");
        assert!(once.contains(&collides), "{once}");
        assert!(
            values(&once, "data-nd-value").contains(&"Control+Alt+Space"),
            "{once}"
        );
        kept.capturing("leader", "settings.leader.set");
        kept.ran("settings.leader.set", Some(collides.as_str()));
        let twice = drawn("leader", &kept);
        assert_eq!(values(&twice, "data-noctua-refused"), ["2"], "{twice}");
        assert_ne!(once, twice, "the same refusal again is drawn anew");
        kept.capturing("leader", "settings.leader.set");
        kept.ran("settings.leader.set", None);
        assert_eq!(kept.refusal(), None, "a chord set");
        assert!(!drawn("leader", &kept).contains("data-noctua-refused"));
        // **On the capture of its row alone**, in a table of keys.
        let mut kept = Kept::default();
        read(
            &mut kept,
            "menu-keys",
            r#"{"keys":[{"command":"page.settings","key":"KeyS"},{"command":"page.help","key":"KeyH"}]}"#,
        );
        kept.capturing("keys.1.key", "settings.menu-keys.set");
        kept.ran(
            "settings.menu-keys.set",
            Some(&said(nc_catalog::ErrorCode::ChannelShortcutKeyBoundTwice)),
        );
        let rows = drawn("menu-keys", &kept);
        assert_eq!(values(&rows, "data-noctua-refused"), ["1"], "{rows}");
        let refused_at = rows
            .find("data-noctua-refused")
            .expect("the refused capture");
        assert!(
            rows[refused_at..].contains("w.keys.1.key")
                && !rows[refused_at..].contains("w.keys.0.key"),
            "{rows}"
        );
    }

    /// The help list holds every page an install carries that help lists,
    /// then every entry's wiki text in the window's locale, and an entry chosen runs `page.open` of help on it (§12.16).
    #[test]
    pub(crate) fn the_help_list_holds_the_pages_help_lists_and_every_wiki_text() {
        for locale in Locale::ALL {
            let drawn = shown(&page(Kind::Help, None, &[]), None, *locale);
            let Shows::Listed { kind, entries, .. } = &drawn.shows else {
                panic!("not a list");
            };
            assert_eq!(*kind, "help");
            let pages: Vec<&str> = nc_pages::PAGES
                .iter()
                .filter(|page| page.help)
                .map(|page| page.name)
                .collect();
            let wiki: Vec<String> = nc_catalog::WIKI
                .iter()
                .map(|text| Source::Wiki(text, *locale).topic())
                .collect();
            assert_eq!(
                entries
                    .iter()
                    .map(|entry| entry.value.as_str())
                    .collect::<Vec<_>>(),
                pages
                    .iter()
                    .copied()
                    .chain(wiki.iter().map(String::as_str))
                    .collect::<Vec<_>>()
            );
            assert!(pages.contains(&nc_pages::WHATS_NEW) && !wiki.is_empty());
            for entry in entries {
                assert!(
                    topic_of(
                        &page(Kind::Help, Some(&entry.value), &[]),
                        &Commands::from_catalog()
                    )
                    .is_some_and(|topic| matches!(topic, Topic::Text(_))),
                    "{entry:?}"
                );
            }
            let picked = |value: &str| {
                runs(
                    &drawn,
                    None,
                    &Word::Picked {
                        place: Place::Workspace,
                        part: Part::Pages,
                        value: value.to_owned(),
                    },
                )
            };
            assert_eq!(
                picked("errors"),
                Some((
                    "page.open".to_owned(),
                    Value::object([
                        ("kind", Value::text("help")),
                        ("topic", Value::text("errors")),
                        ("in", Value::text("workspace"))
                    ])
                ))
            );
            assert_eq!(picked("limits"), None, "a page help does not list");
        }
    }

    /// A help page is drawn from the reader's tree, never as markup of its
    /// own: inside the design system's `Prose` in its flow, each block a
    /// component of the design system's and every text escaped — a text that
    /// holds markup shows it — a heading reached by its anchor, a link to an
    /// address of the web drawn as its text and the address and leading
    /// nowhere, and every page an install carries drawn so.
    #[test]
    pub(crate) fn a_help_page_is_drawn_from_the_readers_tree_and_never_as_markup_of_its_own() {
        let document = nc_markdown::parse(
            "# A &lt;b&gt;title\n\nA `<script>` *shown* **whole** and [a link](https://example.org/x).\n\n\
             See [the title](#a-btitle).\n\n- one\n- two\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n---\n",
        )
        .expect("of the subset");
        let written = dioxus_ssr::render_element(rsx! {
            Blocks { place: Place::Drawer, locale: Locale::En, blocks: document.blocks }
        });
        assert!(written.contains("data-nd-flow=\"true\""), "{written}");
        for drawn in [
            "A &#60;b&#62;title",
            "&#60;script&#62;",
            "nd-code",
            "<em",
            "<strong",
            "https://example.org/x",
            "id=\"noctua-d-a-btitle\"",
            "href=\"#noctua-d-a-btitle\"",
            "<li",
            "<table",
            "nd-divider",
        ] {
            assert!(written.contains(drawn), "{drawn}: {written}");
        }
        for never in ["<b>", "<script>", "href=\"https"] {
            assert!(!written.contains(never), "{never}: {written}");
        }
        for page in nc_pages::PAGES {
            let drawn = markup(&shown(
                &Page {
                    id: 4,
                    kind: Kind::Help,
                    topic: Some(page.name.to_owned()),
                    trail: Vec::new(),
                    scroll: 0,
                    flow: None,
                },
                None,
                Locale::PtBR,
            ));
            assert!(drawn.contains("nd-prose-block"), "{}", page.name);
            assert!(
                drawn.contains(&format!("data-noctua-page=\"text:{}\"", page.name)),
                "{}",
                page.name
            );
        }
        assert_eq!(slug_of("The `cli` page, 2 ways"), "the-cli-page-2-ways");
    }

    /// A link leads only where its closed form says: to another page an
    /// install carries, or an entry's wiki text, by a control that opens it,
    /// which runs `page.open` of help on that page alone.
    #[test]
    pub(crate) fn a_link_opens_only_a_page_its_page_links() {
        let commands = page(Kind::Help, Some("commands"), &[]);
        let drawn = shown(&commands, None, Locale::En);
        let written = markup(&drawn);
        let actions = values(&written, "data-nd-action");
        let linked = "page:w:open:wiki/en/commands/kernel.undo";
        assert!(actions.contains(&linked), "{actions:?}");
        let opened = |topic: &str| {
            runs(
                &drawn,
                None,
                &Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Open(topic.to_owned()),
                },
            )
        };
        assert_eq!(
            opened("wiki/en/commands/kernel.undo"),
            Some((
                "page.open".to_owned(),
                Value::object([
                    ("kind", Value::text("help")),
                    ("topic", Value::text("wiki/en/commands/kernel.undo")),
                    ("in", Value::text("workspace"))
                ])
            ))
        );
        assert_eq!(opened("errors"), None, "a page this page does not link");
        assert_eq!(
            super::pressed_of(linked),
            Some((
                Place::Workspace,
                Press::Open("wiki/en/commands/kernel.undo".to_owned())
            ))
        );
        assert_eq!(super::pressed_of("page:w:open:nowhere"), None);
    }

    /// The dev list holds every read of `dev.` the registry holds and
    /// every page generated from a registry — so a read the catalog gains
    /// reaches the list with no code of the window's — and a dev page over a
    /// read is drawn from its answer, whatever it holds: every field by its
    /// name and what it holds, every list of objects a table of their fields
    /// (§12.16, §15.3).
    #[test]
    pub(crate) fn the_minimum_dev_pages_are_every_read_and_every_generated_page() {
        let mut list: Vec<Command> = Commands::from_catalog().list().to_vec();
        list.push(Command {
            name: "dev.gained.read".to_owned(),
            texts: Locale::ALL
                .iter()
                .map(|_| Texts {
                    title: "Show what was gained".to_owned(),
                    line: "A read the catalog gained.".to_owned(),
                    tags: vec!["gained".to_owned()],
                })
                .collect(),
            parameters: Vec::new(),
            categories: Vec::new(),
            schema: r#"{"type":"object","properties":{},"additionalProperties":false}"#.to_owned(),
        });
        let commands = Commands::new(list);
        let dev = page(Kind::Dev, None, &[]);
        let topic = topic_of(&dev, &commands).expect("the dev list");
        let drawn = view(
            (&dev, &topic),
            Place::Workspace,
            &commands,
            (None, None),
            ("", None),
            Locale::En,
        );
        let Shows::Listed { kind, entries, .. } = &drawn.shows else {
            panic!("not a list");
        };
        assert_eq!(*kind, "dev");
        let values: Vec<&str> = entries.iter().map(|entry| entry.value.as_str()).collect();
        for read in [
            "limits",
            "plugins",
            "sessions",
            "agents",
            "policy",
            "logs",
            "journal",
            "gained",
            super::REGISTRIES,
        ] {
            assert!(values.contains(&read), "{read}: {values:?}");
        }
        for generated in nc_pages::PAGES.iter().filter(|page| page.dev) {
            assert!(values.contains(&format!("docs/{}", generated.name).as_str()));
        }
        for minimum in [
            "docs/errors",
            "docs/notifications",
            "docs/emails",
            "docs/limits",
            "docs/commands",
        ] {
            assert!(values.contains(&minimum), "{minimum}");
        }
        let gained = page(Kind::Dev, Some("gained"), &[]);
        let topic = topic_of(&gained, &commands).expect("a read");
        assert_eq!(
            read_of(&topic, &commands),
            Some((
                "dev.gained.read".to_owned(),
                Value::object(Vec::<(&str, Value)>::new())
            ))
        );
        let answer = Answer::Answered(
            nc_canon::parse(
                r#"{"counts":[{"limit":"log.lines","max":10,"used":3},{"limit":"new.count","max":2,"used":null}],"epoch":7,"pack":"family@1"}"#,
            )
            .expect("an answer"),
        );
        let written = markup(&view(
            (&gained, &topic),
            Place::Workspace,
            &commands,
            (Some(&answer), None),
            ("", None),
            Locale::En,
        ));
        for drawn in [
            "<table",
            "log.lines",
            "new.count",
            "family@1",
            "epoch",
            "Show what was gained",
        ] {
            assert!(written.contains(drawn), "{drawn}: {written}");
        }
    }

    /// A read that takes `from` is paged by the sub-pages its page goes
    /// into: its read asks from the last, a page of rows whose answer says
    /// where the next starts offers to go on there, by `page.into`, and a
    /// page gone into offers to go back, by `page.back`; a page with no row,
    /// or a next start not past its own, offers nothing more.
    #[test]
    pub(crate) fn a_paged_read_goes_on_and_back_by_its_sub_pages() {
        let journal = page(Kind::Dev, Some("journal"), &["40"]);
        let commands = Commands::from_catalog();
        let topic = topic_of(&journal, &commands).expect("a read");
        assert_eq!(
            read_of(&topic, &commands),
            Some((
                "dev.journal.read".to_owned(),
                Value::object([("from", Value::Integer(40))])
            ))
        );
        let answered = |text: &str| Answer::Answered(nc_canon::parse(text).expect("an answer"));
        let full = answered(r#"{"entries":[{"sequence":40}],"head":90,"next":41,"unreadable":[]}"#);
        let drawn = shown(&journal, Some(&full), Locale::En);
        let press = |press: Press| Word::Pressed {
            place: Place::Workspace,
            press,
        };
        assert_eq!(
            runs(&drawn, Some(&full), &press(Press::Next)),
            Some((
                "page.into".to_owned(),
                Value::object([("page", Value::Integer(4)), ("topic", Value::text("41"))])
            ))
        );
        assert_eq!(
            runs(&drawn, Some(&full), &press(Press::Back)),
            Some((
                "page.back".to_owned(),
                Value::object([("page", Value::Integer(4))])
            ))
        );
        let written = markup(&drawn);
        assert_eq!(
            values(&written, "data-nd-action"),
            ["page:w:back", "page:w:next"]
        );
        for empty in [
            r#"{"entries":[],"head":90,"next":40,"unreadable":[]}"#,
            r#"{"entries":[{"sequence":40}],"head":90,"next":40,"unreadable":[]}"#,
        ] {
            let ended = shown(&journal, Some(&answered(empty)), Locale::En);
            assert_eq!(runs(&ended, None, &press(Press::Next)), None, "{empty}");
        }
        let first = shown(
            &page(Kind::Dev, Some("journal"), &[]),
            Some(&full),
            Locale::En,
        );
        assert_eq!(runs(&first, None, &press(Press::Back)), None);
    }

    /// The live log is followed: its read is asked when its page is
    /// first shown, then from where its last answer ended once
    /// [`FOLLOWS_EVERY`] has passed, never while one is in flight; each
    /// answer's lines are kept after the ones before it, the newest
    /// `[kernel] dev_page_max` of them; and the page is the design system's
    /// `Log`, a line for each (§12.16).
    #[test]
    pub(crate) fn the_live_log_is_followed_from_where_its_last_answer_ended() {
        let now = Instant::now();
        let mut kept = Kept::default();
        let wanted = || {
            Some((
                "dev.logs.read".to_owned(),
                Value::object(Vec::<(&str, Value)>::new()),
            ))
        };
        let asked = kept.next(Some(4), wanted(), now).expect("asked when shown");
        assert_eq!(asked.1.to_canonical(), "{}");
        assert_eq!(
            kept.next(Some(4), wanted(), now + FOLLOWS_EVERY),
            None,
            "in flight"
        );
        let lines = |from: i64, count: i64, next: i64| {
            nc_canon::parse(&format!(
                r#"{{"held":9,"lines":[{}],"next":{next}}}"#,
                (from..from + count)
                    .map(|serial| format!(r#"{{"line":"l{serial}","serial":{serial}}}"#))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
            .expect("an answer")
        };
        assert!(kept.answered(4, "dev.logs.read", Some(Answer::Answered(lines(0, 2, 2)))));
        assert_eq!(
            kept.next(Some(4), wanted(), now + Duration::from_millis(10)),
            None
        );
        let again = kept
            .next(Some(4), wanted(), now + FOLLOWS_EVERY)
            .expect("asked again");
        assert_eq!(again.1.to_canonical(), r#"{"from":2}"#);
        assert!(kept.answered(4, "dev.logs.read", Some(Answer::Answered(lines(2, 1, 3)))));
        let Some(Answer::Answered(held)) = kept.answer() else {
            panic!("nothing kept");
        };
        assert_eq!(
            held.to_canonical(),
            lines(0, 3, 3).to_canonical(),
            "each answer's lines after the ones before"
        );
        // **A stale page goes on from where its answer ended too**: a command
        // the window ran, the keys written or the settings moved make every
        // page stale, and a followed page read from its start again would
        // draw every line it holds once more.
        kept.stale();
        let stale = kept
            .next(
                Some(4),
                wanted(),
                now + FOLLOWS_EVERY + Duration::from_millis(10),
            )
            .expect("asked again once stale");
        assert_eq!(stale.1.to_canonical(), r#"{"from":3}"#);
        assert!(kept.answered(4, "dev.logs.read", Some(Answer::Answered(lines(3, 1, 4)))));
        let Some(Answer::Answered(held)) = kept.answer() else {
            panic!("nothing kept");
        };
        assert_eq!(
            held.to_canonical(),
            lines(0, 4, 4).to_canonical(),
            "no line drawn twice"
        );
        assert!(
            !kept.answered(5, "dev.logs.read", Some(Answer::Refused("no".to_owned()))),
            "another page's"
        );
        let most = i64::from(nc_catalog::KERNEL.dev_page_max);
        let bounded = followed(Some(&lines(0, most, most)), lines(most, 2, most + 2));
        assert_eq!(
            bounded.to_canonical(),
            lines(2, most, most + 2).to_canonical()
        );
        let drawn = shown(
            &page(Kind::Dev, Some("logs"), &[]),
            Some(&Answer::Answered(lines(0, 2, 2))),
            Locale::PtBR,
        );
        assert!(matches!(drawn.shows, Shows::Read { follows: true, .. }));
        let written = markup(&drawn);
        assert!(written.contains("nd-log"), "{written}");
        assert_eq!(
            written.matches("class=\"nd-log-line\">").count(),
            2,
            "{written}"
        );
        assert!(written.contains("l1"), "{written}");
        assert!(
            written.contains(&crate::text::said(Text::PageNewest, Locale::PtBR)),
            "{written}"
        );
    }

    /// A read refused is drawn where its answer would be, for whoever
    /// the kernel refuses it: its code and its message in the window's
    /// locale, in the danger tone — the one refusal a person who may not read
    /// the realm, a frozen account, a device and an agent are each given
    /// (`crates/nc-kernel/tests/the_decision_point.rs`).
    #[test]
    pub(crate) fn a_denial_is_drawn_where_the_answer_would_be() {
        let refusal = nc_ipc::Refusal {
            code: nc_catalog::ErrorCode::PolicyDenied,
            kind: nc_ipc::RefusalKind::Denied,
            sentence: "denied".to_owned(),
        };
        for locale in Locale::ALL {
            let said = crate::host::refused_said(&refusal, *locale);
            let drawn = shown(
                &page(Kind::Dev, Some("logs"), &[]),
                Some(&Answer::Refused(said.clone())),
                *locale,
            );
            let written = markup(&drawn);
            assert!(
                written.contains(nc_catalog::ErrorCode::PolicyDenied.code()),
                "{written}"
            );
            assert!(written.contains(&said), "{written}");
            assert!(written.contains("data-nd-tone=\"danger\""), "{written}");
            assert!(
                written.contains("data-noctua-page=\"read:refused\""),
                "{written}"
            );
        }
    }

    /// The page of the person's steps is a dev page that reads
    /// `kernel.history`, listed in the dev list, and draws what it answered:
    /// the next undo named before it is taken, with the agent that made it,
    /// that an undo stops at it or refuses it where it does, and every step
    /// listed newest first with who made it, whether it stands, and where an
    /// undo stops at it or refuses it — each in the window's locale, a step
    /// made by no agent as the person's own. A refusal is drawn where the
    /// answer would be, and nothing answered yet draws no step.
    #[test]
    pub(crate) fn the_history_page_names_the_next_undo_and_whose_each_step_is() {
        let commands = Commands::from_catalog();
        let history = page(Kind::Dev, Some(super::HISTORY), &[]);
        let topic = topic_of(&history, &commands).expect("the history page");
        assert_eq!(topic, Topic::History);
        assert_eq!(
            read_of(&topic, &commands),
            Some((
                super::HISTORY_READ.to_owned(),
                Value::object(Vec::<(&str, Value)>::new())
            ))
        );
        let listed = shown(&page(Kind::Dev, None, &[]), None, Locale::En);
        let Shows::Listed { entries, .. } = &listed.shows else {
            panic!("the dev list");
        };
        assert!(
            entries.iter().any(|entry| entry.value == super::HISTORY),
            "{entries:?}"
        );
        let answer = answered(
            r#"{"steps":[{"agent":"ana-assistant","barrier":true,"committed_at_ms":2,"label":"reference.compensated.post","recorded":true,"state":"committed","unit":"B"},{"agent":null,"barrier":false,"committed_at_ms":1,"label":"reference.note.put","recorded":false,"state":"undone","unit":"A"}],"undo":{"agent":"ana-assistant","barrier":true,"committed_at_ms":2,"label":"reference.compensated.post","unit":"B"}}"#,
        );
        for locale in Locale::ALL {
            let said = |text| crate::text::said(text, *locale);
            let drawn = shown(&history, Some(&answer), *locale);
            let Shows::History {
                heading,
                steps: Some(Ok(stepped)),
            } = &drawn.shows
            else {
                panic!("the steps: {:?}", drawn.shows);
            };
            assert_eq!(*heading, said(Text::PageHistory));
            assert_eq!(
                stepped.said,
                crate::text::said_with(
                    Text::HistoryUndoOfAnAgent,
                    *locale,
                    &[
                        ("step", "reference.compensated.post"),
                        ("agent", "ana-assistant")
                    ]
                )
            );
            assert_eq!(stepped.marks, [said(Text::HistoryBarrier)]);
            assert_eq!(
                stepped.steps,
                [
                    [
                        "reference.compensated.post".to_owned(),
                        crate::text::said_with(
                            Text::HistoryByAgent,
                            *locale,
                            &[("agent", "ana-assistant")]
                        ),
                        said(Text::HistoryDone),
                        said(Text::HistoryStops),
                    ],
                    [
                        "reference.note.put".to_owned(),
                        said(Text::HistoryByYou),
                        said(Text::HistoryUndone),
                        said(Text::HistoryNotRecorded),
                    ],
                ]
            );
            let written = markup(&drawn);
            for text in [
                said(Text::HistoryColumnBy),
                said(Text::HistoryBarrier),
                said(Text::HistoryNotRecorded),
            ] {
                assert!(written.contains(&text), "{text}: {written}");
            }
            assert!(
                written.contains("data-noctua-page=\"history:answered:2\""),
                "{written}"
            );
            assert_eq!(
                super::identity(&drawn).map(|identity| identity.title),
                Some(said(Text::PageHistory))
            );
        }
    }

    /// The page of the person's steps says, of the next undo, that the
    /// journal does not record it where it does not, and that there is
    /// nothing to undo where there is no step; a refusal is drawn where the
    /// answer would be — the page's denial case — and nothing answered yet
    /// draws no step.
    #[test]
    pub(crate) fn the_history_page_says_an_unrecorded_step_nothing_to_undo_and_a_refusal() {
        let history = page(Kind::Dev, Some(super::HISTORY), &[]);
        let unrecorded = answered(
            r#"{"steps":[{"agent":null,"barrier":false,"committed_at_ms":1,"label":"reference.note.put","recorded":false,"state":"committed","unit":"A"}],"undo":{"agent":null,"barrier":false,"committed_at_ms":1,"label":"reference.note.put","unit":"A"}}"#,
        );
        let drawn = shown(&history, Some(&unrecorded), Locale::En);
        let Shows::History {
            steps: Some(Ok(stepped)),
            ..
        } = &drawn.shows
        else {
            panic!("the steps");
        };
        assert_eq!(
            (stepped.said.as_str(), stepped.marks.as_slice()),
            (
                crate::text::said_with(
                    Text::HistoryUndoTakesBack,
                    Locale::En,
                    &[("step", "reference.note.put")]
                )
                .as_str(),
                &[crate::text::said(Text::HistoryUnrecorded, Locale::En)][..]
            ),
            "a step of the person's own that the journal does not record"
        );
        let nothing = shown(
            &history,
            Some(&answered(r#"{"steps":[],"undo":null}"#)),
            Locale::PtBR,
        );
        let Shows::History {
            steps: Some(Ok(stepped)),
            ..
        } = &nothing.shows
        else {
            panic!("the steps");
        };
        assert_eq!(
            (
                stepped.said.clone(),
                stepped.marks.len(),
                stepped.steps.len()
            ),
            (
                crate::text::said(Text::HistoryNothingToUndo, Locale::PtBR),
                0,
                0
            )
        );
        let denied = format!("{} denied", nc_catalog::ErrorCode::PolicyDenied.code());
        let refused = shown(&history, Some(&Answer::Refused(denied.clone())), Locale::En);
        let written = markup(&refused);
        assert!(
            written.contains(&denied) && written.contains("data-noctua-page=\"history:refused\""),
            "{written}"
        );
        assert!(matches!(
            shown(&history, None, Locale::En).shows,
            Shows::History { steps: None, .. }
        ));
    }

    /// A wiki text is drawn in the format it is written in: Markdown from
    /// the one reader's tree, plain text as one block of preformatted text as
    /// written, its last line ended, and Typst said not drawn in the window's
    /// locale, its source never drawn as a page; a link to a wiki text names
    /// the extension its format is written under.
    #[test]
    pub(crate) fn a_wiki_text_is_drawn_in_the_format_it_is_written_in() {
        use nc_catalog::WikiFormat;
        use nc_markdown::{Block, Inline, Target};
        assert_eq!(
            super::drawn_from(WikiFormat::PlainText, "one\n  two", Locale::En),
            Some(nc_markdown::Document {
                blocks: vec![Block::Code {
                    info: "",
                    text: "one\n  two\n".to_owned()
                }]
            })
        );
        assert_eq!(
            super::drawn_from(WikiFormat::PlainText, "*kept* as written\n", Locale::En)
                .map(|document| document.blocks),
            Some(vec![Block::Code {
                info: "",
                text: "*kept* as written\n".to_owned()
            }])
        );
        for locale in Locale::ALL {
            assert_eq!(
                super::drawn_from(WikiFormat::Typst, "= A heading", *locale),
                Some(nc_markdown::Document {
                    blocks: vec![Block::Paragraph(vec![Inline::Text(crate::text::said(
                        Text::HelpNotDrawn,
                        *locale
                    ))])]
                })
            );
        }
        assert_eq!(
            super::drawn_from(WikiFormat::Markdown, "# A\n", Locale::En),
            nc_markdown::parse("# A\n").ok()
        );
        let text = nc_catalog::WIKI
            .iter()
            .find(|text| text.format == WikiFormat::Markdown)
            .expect("a wiki text written in Markdown");
        let link = |extension: &str| Target::Page {
            path: format!(
                "../catalog/wiki/en/{}/{}.{extension}",
                text.registry, text.name
            ),
            anchor: None,
        };
        assert_eq!(
            super::opened_by(&link("md")),
            Some(Source::Wiki(text, Locale::En).topic())
        );
        for other in ["txt", "typ"] {
            assert_eq!(super::opened_by(&link(other)), None, "{other}");
        }
    }

    /// A read is asked when its page is first shown and again only once it
    /// is stale, one in flight at a time; a page that wants another read, or
    /// another page, is asked anew, and a place that shows none forgets
    /// what it held.
    #[test]
    pub(crate) fn a_read_is_asked_when_shown_and_again_only_once_stale() {
        let now = Instant::now();
        let mut kept = Kept::default();
        let wanted = |command: &str| {
            Some((
                command.to_owned(),
                Value::object(Vec::<(&str, Value)>::new()),
            ))
        };
        assert!(
            kept.next(Some(4), wanted("settings.mcp.read"), now)
                .is_some()
        );
        assert!(kept.answered(
            4,
            "settings.mcp.read",
            Some(Answer::Answered(Value::object([(
                "on",
                Value::Bool(false)
            )])))
        ));
        assert_eq!(
            kept.next(
                Some(4),
                wanted("settings.mcp.read"),
                now + FOLLOWS_EVERY * 9
            ),
            None
        );
        kept.stale();
        assert!(
            kept.next(Some(4), wanted("settings.mcp.read"), now)
                .is_some()
        );
        assert!(kept.answered(
            4,
            "settings.mcp.read",
            Some(Answer::Answered(Value::object([("on", Value::Bool(true))])))
        ));
        assert_eq!(
            kept.next(Some(4), wanted("settings.mcp.read"), now),
            None,
            "read again once"
        );
        kept.stale();
        assert!(
            kept.next(Some(4), wanted("settings.mcp.read"), now)
                .is_some()
        );
        assert!(!kept.answered(4, "settings.other.read", None));
        assert!(
            !kept.answered(4, "settings.mcp.read", None),
            "no daemon answered"
        );
        assert!(
            kept.next(Some(4), wanted("settings.mcp.read"), now)
                .is_some(),
            "asked again"
        );
        assert!(
            kept.next(Some(5), wanted("settings.mcp.read"), now)
                .is_some(),
            "another page"
        );
        assert!(
            kept.next(Some(5), wanted("settings.leader.read"), now)
                .is_some(),
            "another read"
        );
        assert_eq!(kept.next(Some(5), None, now), None);
        assert_eq!(kept.answer(), None, "forgotten");
    }

    /// What a press changes is written where its path says, and a row taken
    /// away by its path; a path naming nothing changes nothing.
    #[test]
    fn a_path_names_one_place_in_an_answer() {
        let answer =
            nc_canon::parse(r#"{"keys":[{"key":"KeyS"},{"key":"KeyH"}],"on":true}"#).expect("one");
        assert_eq!(
            edited(&answer, "keys.1.key", Value::text("KeyJ")).map(|value| value.to_canonical()),
            Some(r#"{"keys":[{"key":"KeyS"},{"key":"KeyJ"}],"on":true}"#.to_owned())
        );
        assert_eq!(
            edited(&answer, "on", Value::Bool(false)).map(|value| value.to_canonical()),
            Some(r#"{"keys":[{"key":"KeyS"},{"key":"KeyH"}],"on":false}"#.to_owned())
        );
        for nowhere in ["keys.2.key", "off", "keys.x", "on.on"] {
            assert_eq!(edited(&answer, nowhere, Value::Null), None, "{nowhere}");
        }
        assert_eq!(
            removed(&answer, "keys.0").map(|value| value.to_canonical()),
            Some(r#"{"keys":[{"key":"KeyH"}],"on":true}"#.to_owned())
        );
        assert_eq!(removed(&answer, "keys.2"), None);
        assert_eq!(removed(&answer, "on.0"), None);
        let _ = fields;
    }

    /// The names a page's lists, controls and key captures carry are read
    /// back to the place and the part they were written for, and no other
    /// name is one.
    #[test]
    pub(crate) fn every_name_a_page_writes_is_read_back_and_nothing_else() {
        for place in [Place::Workspace, Place::Drawer] {
            for part in [
                Part::Categories,
                Part::Settings,
                Part::Pages,
                Part::Registries,
                Part::Field("mode".to_owned()),
            ] {
                assert_eq!(
                    super::listed(&super::list_name(place, &part)),
                    Some((place, part))
                );
            }
            for press in [
                Press::Toggle("chords.3.chord".to_owned()),
                Press::Next,
                Press::Back,
                Press::Open("errors".to_owned()),
            ] {
                assert_eq!(
                    super::pressed_of(&super::press_word(place, &press)),
                    Some((place, press))
                );
            }
            assert_eq!(
                super::captured_of(&super::capture_name(place, "keys.0.key")),
                Some((place, "keys.0.key".to_owned()))
            );
        }
        for other in [
            "noctua-x-settings",
            "noctua-w-sidebar",
            "noctua-w-field-",
            "noctua-w-field-Mode",
            "noctua-w-field-.mode",
            "noctua-w-field-1",
            "leader",
            "noctua-w",
        ] {
            assert_eq!(super::listed(other), None, "{other}");
        }
        for other in [
            "page:x:next",
            "page:w:toggle:",
            "page:w:open:",
            "page:w",
            "page.close",
            "page:w:up",
        ] {
            assert_eq!(super::pressed_of(other), None, "{other}");
        }
        for other in ["x.leader", "w.", "leader", "w.Leader", "w.keys..key"] {
            assert_eq!(super::captured_of(other), None, "{other}");
        }
        assert!(super::is_a_chord("Control+Alt+KeyK") && super::is_a_chord(""));
        assert!(!super::is_a_chord("Control Alt") && !super::is_a_chord(&"K".repeat(65)));
    }

    /// A page declares its glyph and its title for the modeline: its
    /// kind's glyph, and its heading, its setting's or its read's display
    /// name, or the title of the page it draws, in the window's locale — and
    /// a topic nothing is known by declares nothing (§12.5).
    #[test]
    pub(crate) fn a_page_declares_its_glyph_and_its_title() {
        for (page, glyph, title) in [
            (
                page(Kind::Settings, None, &[]),
                crate::drawer::glyph_of(Kind::Settings),
                crate::text::said(Text::PageSettings, Locale::PtBR),
            ),
            (
                page(Kind::Settings, Some("appearance"), &[]),
                crate::drawer::glyph_of(Kind::Settings),
                crate::footer::title_of("settings.appearance.set", Locale::PtBR),
            ),
            (
                page(Kind::Help, Some("errors"), &[]),
                crate::drawer::glyph_of(Kind::Help),
                nc_pages::page("errors")
                    .and_then(|page| page.title().ok())
                    .expect("a title"),
            ),
            (
                page(Kind::Help, Some("wiki/pt-BR/commands/kernel.undo"), &[]),
                crate::drawer::glyph_of(Kind::Help),
                crate::footer::title_of("kernel.undo", Locale::PtBR),
            ),
            (
                page(Kind::Dev, Some("journal"), &[]),
                crate::drawer::glyph_of(Kind::Dev),
                crate::footer::title_of("dev.journal.read", Locale::PtBR),
            ),
        ] {
            let identity = super::identity(&shown(&page, None, Locale::PtBR)).expect("an identity");
            assert_eq!((identity.glyph, identity.title), (glyph, title), "{page:?}");
        }
        assert_eq!(
            super::identity(&shown(
                &page(Kind::Help, Some("nowhere"), &[]),
                None,
                Locale::En
            )),
            None
        );
    }

    /// The entries the registries page lists of the page generated from
    /// `registry`, by their names.
    fn names_in(registry: &str) -> Vec<String> {
        registered()
            .iter()
            .filter(|entry| entry.value.split_once('/').map(|(page, _)| page) == Some(registry))
            .map(|entry| entry.name.clone())
            .collect()
    }

    /// Every entry of every registry is listed, read from the page generated
    /// from it, by its name — every command, error code, category and set of
    /// them, capability and interface given to every plugin, log event,
    /// bounded table and limit, external identifier, interface text,
    /// notification and email — each chosen by a value of its own, and no
    /// log event's field among them (§12.16, §20.4).
    #[test]
    fn every_entry_of_every_registry_is_listed_from_its_page() {
        let must = |registry: &str, names: &[&str]| {
            let found = names_in(registry);
            for name in names {
                assert!(
                    found.iter().any(|one| one == name),
                    "{registry}: {name} is not listed"
                );
            }
        };
        must(
            "commands",
            &nc_catalog::COMMANDS
                .iter()
                .map(|command| command.name)
                .collect::<Vec<_>>(),
        );
        let mut categories: Vec<&str> = nc_catalog::CATEGORY_SETS
            .iter()
            .map(|set| set.name)
            .collect();
        categories.extend(nc_catalog::CATEGORIES.iter().map(|category| category.name));
        must("categories", &categories);
        must(
            "errors",
            &nc_catalog::ErrorCode::ALL
                .iter()
                .map(|code| code.code())
                .collect::<Vec<_>>(),
        );
        let mut capabilities: Vec<&str> = nc_catalog::CAPABILITIES
            .iter()
            .map(|capability| capability.name)
            .collect();
        capabilities.extend(nc_catalog::UNGATED.iter().map(|ungated| ungated.interface));
        must("capabilities", &capabilities);
        must(
            "log-events",
            &nc_catalog::EVENTS
                .iter()
                .map(|event| event.name)
                .collect::<Vec<_>>(),
        );
        let mut limits: Vec<&str> = nc_catalog::TABLES.iter().map(|table| table.name).collect();
        limits.extend(["payload_bytes", "pump_every_ms", "dev_page_max"]);
        must("limits", &limits);
        must(
            "external-identifiers",
            &nc_catalog::EXTERNAL_IDENTIFIERS
                .iter()
                .map(|identifier| identifier.name)
                .collect::<Vec<_>>(),
        );
        must(
            "interface",
            &nc_catalog::interface::Text::ALL
                .iter()
                .map(|text| text.id())
                .collect::<Vec<_>>(),
        );
        must(
            "notifications",
            &nc_catalog::Notification::ALL
                .iter()
                .map(|one| one.id())
                .collect::<Vec<_>>(),
        );
        must(
            "emails",
            &nc_catalog::Email::ALL
                .iter()
                .map(|one| one.id())
                .collect::<Vec<_>>(),
        );
        let events = names_in("log-events");
        for event in nc_catalog::EVENTS {
            for field in event.fields {
                assert!(
                    !events.iter().any(|one| one == field.name)
                        || nc_catalog::EVENTS.iter().any(|one| one.name == field.name),
                    "the field `{}` of `{}` was listed as an entry",
                    field.name,
                    event.name
                );
            }
        }
        let values: std::collections::BTreeSet<&str> = registered()
            .iter()
            .map(|entry| entry.value.as_str())
            .collect();
        assert_eq!(
            values.len(),
            registered().len(),
            "two entries share a value"
        );
        assert!(
            values.iter().all(|value| crate::host::is_target(value)),
            "a value no selection can name"
        );
    }

    /// What an entry holds is what its page writes of it, under its
    /// registry's title: a command's fields, its texts in each locale and its
    /// schema; a log event's fields a table of its own; a set's categories
    /// entries of their own and never a table of the set's; and an error
    /// code's columns.
    #[test]
    fn what_an_entry_holds_is_what_its_page_writes_of_it() {
        let entry = |registry: &str, name: &str| -> &'static Registered {
            registered()
                .iter()
                .find(|entry| {
                    entry.value.starts_with(&format!("{registry}/")) && entry.name == name
                })
                .unwrap_or_else(|| panic!("{registry}: {name}"))
        };
        let undo = entry("commands", "kernel.undo");
        assert_eq!(undo.registry, "Commands");
        assert!(
            undo.holds
                .contains(&Held::Field("Action".to_owned(), "Write".to_owned())),
            "{undo:?}"
        );
        assert!(
            undo.holds.iter().any(|held| matches!(held,
                Held::Field(named, text) if named == "Display name (pt-BR)" && !text.is_empty())),
            "{undo:?}"
        );
        assert!(
            undo.holds
                .iter()
                .any(|held| matches!(held, Held::Code(info, _) if info == "json")),
            "{undo:?}"
        );
        let stuck = entry("log-events", "daemon.prune_stuck");
        assert!(
            stuck.holds.iter().any(|held| matches!(held,
                Held::Table(head, rows) if head.first().map(String::as_str) == Some("Field")
                    && rows.iter().any(|row| row.first().map(String::as_str) == Some("pumps")))),
            "{stuck:?}"
        );
        let apple = entry("categories", "apple");
        assert!(
            !apple
                .holds
                .iter()
                .any(|held| matches!(held, Held::Table(..))),
            "a set's categories are entries of their own: {apple:?}"
        );
        let first = nc_catalog::ErrorCode::ALL[0];
        let code = entry("errors", first.code());
        assert_eq!(code.registry, "Error codes");
        assert!(
            code.holds
                .contains(&Held::Field("Severity".to_owned(), "warning".to_owned())),
            "{code:?}"
        );
    }

    /// An entry, a field and a registry the catalog gains reach the
    /// registries page with no code of the window's: each is what its
    /// generated page writes, in either of the two shapes the compiler writes
    /// an entry in, and nothing else of the page is one.
    #[test]
    fn a_registry_entry_the_catalog_gains_is_listed_with_no_code_of_its_own() {
        let page = "# Gains\n\nWhat was gained.\n\n## `gained.one`\n\nWhat the first is.\n\n\
                    | | |\n|---|---|\n| Weight | 3 |\n| A field gained | yes |\n\n\
                    | | en | pt-BR |\n|---|---|---|\n| Display name | One | Um |\n\n\
                    | Part | Kind |\n|---|---|\n| `size` | number |\n| `gained.one.member` | a member |\n\n\
                    ```json\n{}\n```\n\n## Rows\n\n| Name | Weight |\n|---|---|\n\
                    | `gained.two` | 4 |\n| written plainly | 5 |\n";
        let document = nc_markdown::parse(page).expect("a page of the subset");
        let found = entries_of("gains", "Gains", &document);
        let names: Vec<&str> = found.iter().map(|entry| entry.name.as_str()).collect();
        assert_eq!(names, ["gained.one", "gained.one.member", "gained.two"]);
        assert_eq!(
            found
                .iter()
                .map(|entry| entry.value.as_str())
                .collect::<Vec<_>>(),
            ["gains/0", "gains/1", "gains/2"]
        );
        assert_eq!(
            found[0].holds,
            [
                Held::Said("What the first is.".to_owned()),
                Held::Field("Weight".to_owned(), "3".to_owned()),
                Held::Field("A field gained".to_owned(), "yes".to_owned()),
                Held::Field("Display name (en)".to_owned(), "One".to_owned()),
                Held::Field("Display name (pt-BR)".to_owned(), "Um".to_owned()),
                Held::Table(
                    vec!["Part".to_owned(), "Kind".to_owned()],
                    vec![vec!["size".to_owned(), "number".to_owned()]]
                ),
                Held::Code("json".to_owned(), "{}\n".to_owned()),
            ]
        );
        assert_eq!(
            found[1].holds,
            [
                Held::Field("Part".to_owned(), "gained.one.member".to_owned()),
                Held::Field("Kind".to_owned(), "a member".to_owned()),
            ]
        );
        assert_eq!(
            found[2].holds,
            [
                Held::Field("Name".to_owned(), "gained.two".to_owned()),
                Held::Field("Weight".to_owned(), "4".to_owned()),
            ]
        );
        assert!(found.iter().all(|entry| entry.registry == "Gains"));
    }

    /// The registries page lists the first [`super::LISTED_MAX`] entries the
    /// prompt's text finds, best first and coloured per word, says how many
    /// it found where it lists fewer, and draws the entry the system's
    /// keyboard is on — or the first listed — whole in a column drawn where
    /// there is room, the list and the column each scrolling in a box of its
    /// own there; a text that opens the command list, or is `/`'s, filters
    /// nothing (§12.7, §12.10, §12.16).
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one page, in order: what it lists, what it says of what it found, what it \
                  draws whole, and the markup that draws them"
    )]
    pub(crate) fn the_registries_page_is_filtered_by_the_prompt_and_shows_the_entry_chosen_whole() {
        let commands = Commands::from_catalog();
        let page = page(Kind::Dev, Some(super::REGISTRIES), &[]);
        let topic = topic_of(&page, &commands).expect("the registries page");
        assert_eq!(topic, Topic::Registries(None));
        let drawn = |typed: &str, selected: Option<&str>| {
            view(
                (&page, &topic),
                Place::Workspace,
                &commands,
                (None, None),
                (super::filter_of(typed), selected),
                Locale::En,
            )
        };
        let listed = |view: &View| match &view.shows {
            Shows::Registries { found, whole, .. } => (
                found
                    .iter()
                    .map(|one| (one.entry.name.clone(), one.hits.clone()))
                    .collect::<Vec<_>>(),
                whole.as_ref().map(|entry| entry.value.clone()),
            ),
            other => panic!("not the registries page: {other:?}"),
        };
        let counted = |view: &View| match &view.shows {
            Shows::Registries { count, .. } => *count,
            other => panic!("not the registries page: {other:?}"),
        };
        assert!(
            registered().len() > super::LISTED_MAX,
            "the catalog writes more entries than the page lists at once"
        );
        let (every, first) = listed(&drawn("", None));
        assert_eq!(every.len(), super::LISTED_MAX);
        assert_eq!(
            every
                .iter()
                .map(|(name, _)| name.as_str())
                .collect::<Vec<_>>(),
            registered()[..super::LISTED_MAX]
                .iter()
                .map(|entry| entry.name.as_str())
                .collect::<Vec<_>>(),
            "an empty text lists the first entries in their order"
        );
        assert_eq!(counted(&drawn("", None)), registered().len());
        assert!(every.iter().all(|(_, hits)| hits.is_none()));
        assert_eq!(first, Some(registered()[0].value.clone()));
        for opener in [";pump", ":pump", "/pump"] {
            assert_eq!(
                counted(&drawn(opener, None)),
                registered().len(),
                "{opener}"
            );
        }
        let (pumps, whole) = listed(&drawn("pump every", None));
        let found = counted(&drawn("pump every", None));
        assert!(
            !pumps.is_empty() && pumps.len() == found && found < registered().len(),
            "{pumps:?}"
        );
        assert_eq!(pumps[0].0, "pump_every_ms", "{pumps:?}");
        assert_eq!(pumps[0].1.as_deref(), Some("0-3|5-9"));
        let pump = registered()
            .iter()
            .find(|entry| entry.name == "pump_every_ms")
            .expect("the pump's limit");
        assert_eq!(whole.as_deref(), Some(pump.value.as_str()));
        let last = &registered()[super::LISTED_MAX - 1];
        assert_ne!(first.as_deref(), Some(last.value.as_str()));
        assert_eq!(
            listed(&drawn("", Some(&last.value))).1.as_deref(),
            Some(last.value.as_str()),
            "the entry the keyboard is on is drawn whole"
        );
        assert_eq!(
            listed(&drawn("pump every", Some(&last.value))).1.as_deref(),
            Some(pump.value.as_str()),
            "an entry the text does not find is not drawn whole"
        );
        let past = &registered()[super::LISTED_MAX];
        assert_eq!(
            listed(&drawn("", Some(&past.value))).1,
            first,
            "an entry found past those listed is not drawn whole"
        );
        assert_eq!(
            listed(&drawn(&past.name, Some(&past.value))).1.as_deref(),
            Some(past.value.as_str()),
            "and is, once the text narrowed to it"
        );
        let written = markup(&drawn("pump every", None));
        for part in [
            "noctua-w-registries",
            "class=\"box-border flex flex-col gap-4 p-4 md:h-full\"",
            // The row is as tall as the entry's name at least: the list
            // asks it for no height of its own, and the column for the name's
            // alone.
            "class=\"flex flex-row gap-8 md:flex-1\"",
            "class=\"flex flex-1 flex-col gap-4 md:contain-size md:overflow-y-auto\" \
             data-noctua-scrolls=\"4\"",
            "class=\"hidden md:flex md:flex-col flex-1 md:overflow-y-auto\" \
             tabindex=\"0\" role=\"region\" aria-label=\"pump_every_ms\"",
            &format!("data-noctua-whole=\"{}\"", pump.value),
            // The list's heading and the entry's name each open their box
            // with no space above them: the column starts with the name, and
            // the name leaves no space below it either, what the entry holds
            // after it standing in a box of no height.
            "data-noctua-scrolls=\"4\"><h1 class=\"nd-heading mbs-0\"",
            &format!(
                "data-noctua-whole=\"{}\"><h2 class=\"nd-heading mbs-0 mbe-0\"",
                pump.value
            ),
            "</h2><div class=\"h-0\"><div class=\"flex flex-col gap-2 pbs-8\"><p",
            "Limits",
            &format!(
                "data-noctua-page=\"registries:{}:{}\"",
                pumps.len(),
                pump.value
            ),
        ] {
            assert!(written.contains(part), "{part}: {written}");
        }
        assert!(
            !written.contains("entries found are listed"),
            "a page listing all it found says nothing of how many: {written}"
        );
        // **What it found beyond what it lists is said**, in the window's
        // locale, and only the entries it lists are drawn.
        let every = markup(&drawn("", None));
        assert!(
            every.contains(&format!(
                "The first {} of the {} entries found are listed",
                super::LISTED_MAX,
                registered().len()
            )),
            "{every}"
        );
        assert_eq!(
            every.matches("role=\"option\"").count(),
            super::LISTED_MAX,
            "{every}"
        );
        // **Every other page is as tall as what it holds**, the area around
        // it scrolling it.
        let help = markup(&shown(
            &super::tests::page(Kind::Help, None, &[]),
            None,
            Locale::En,
        ));
        assert!(
            help.contains("class=\"flex flex-col gap-4 p-4\"") && !help.contains("md:h-full"),
            "{help}"
        );
    }

    /// Every list a page shows is filtered by the prompt's text.
    ///
    /// The settings list's categories and settings, the help list and the dev
    /// list, each by the one fuzzy core over the names and the tags of its rows
    /// in every language, best first, a field a word matched elsewhere drawn
    /// after the row's line (§12.7, §12.4); a list the text leaves empty says
    /// nothing matches, in the window's locale, and one it does not filter
    /// says only that there is nothing to show; the lists a page draws are
    /// what a send opens a row of, and the row walked is marked alone.
    #[test]
    pub(crate) fn every_list_a_page_shows_is_filtered_by_the_prompts_text() {
        let commands = Commands::from_catalog();
        let drawn = |kind: Kind, typed: &str, locale: Locale| {
            let page = page(kind, None, &[]);
            let topic = topic_of(&page, &commands).expect("a list");
            view(
                (&page, &topic),
                Place::Workspace,
                &commands,
                (None, None),
                (super::filter_of(typed), None),
                locale,
            )
        };
        let settings = drawn(Kind::Settings, "lang", Locale::En);
        let lists = settings.lists();
        assert_eq!(
            lists
                .iter()
                .map(|(name, rows)| (name.as_str(), rows.first().map(String::as_str)))
                .collect::<Vec<_>>(),
            [
                ("noctua-w-categories", None),
                ("noctua-w-settings", Some("language"))
            ]
        );
        let Shows::Settings {
            settings: listed, ..
        } = &settings.shows
        else {
            panic!("the settings list: {settings:?}");
        };
        assert!(
            listed[0]
                .detail
                .as_deref()
                .is_some_and(|line| line.ends_with(" · settings.language.set"))
                && listed[0].detail_hits.is_some(),
            "a word that matched the dotted name draws it after the line: {listed:?}"
        );
        let written = markup(&settings);
        assert!(
            written.contains("<span class=\"nd-option-list-empty\">Nothing matches</span>")
                && written.contains("<mark class=\"nd-match\""),
            "{written}"
        );
        assert!(
            markup(&drawn(Kind::Settings, "qqqq", Locale::PtBR))
                .contains("<span class=\"nd-option-list-empty\">Nada corresponde</span>")
        );
        let every = drawn(Kind::Settings, "", Locale::En);
        assert!(every.lists()[1].1.len() > lists[1].1.len());
        let unfiltered = markup(&every);
        assert!(
            !unfiltered.contains("<mark") && !unfiltered.contains("Nothing matches"),
            "{unfiltered}"
        );
        for opener in [";lang", ":lang", "/lang"] {
            assert_eq!(
                drawn(Kind::Settings, opener, Locale::En).lists(),
                every.lists()
            );
        }
        assert_eq!(
            drawn(Kind::Help, "keybind", Locale::En).lists()[0]
                .1
                .first()
                .map(String::as_str),
            Some("keybindings")
        );
        assert_eq!(
            drawn(Kind::Dev, "limits", Locale::En).lists()[0]
                .1
                .iter()
                .take(2)
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["docs/limits", "limits"]
        );
        let mut walked = settings.clone();
        walked.walk("noctua-w-settings", "language");
        let written = markup(&walked);
        assert!(
            written.contains("data-nd-value=\"language\" data-nd-active=\"true\"")
                && written.matches("data-nd-active").count() == 1,
            "{written}"
        );
        walked.walk("noctua-w-categories", "language");
        assert_eq!(
            markup(&walked).matches("data-nd-active").count(),
            1,
            "a row another list does not hold walks nothing there"
        );
        assert!(super::filters("x") && super::filters(&"a".repeat(65)));
        assert!(!super::filters("") && !super::filters("  ") && !super::filters("-"));
    }

    /// Every entry the registries page holds is listed for its own name and
    /// its registry's title.
    ///
    /// It is among the first [`super::LISTED_MAX`] found for them, so
    /// narrowing the prompt's text reaches each, however many entries the
    /// catalog writes and the page lists at once (§12.16).
    #[test]
    fn every_entry_is_found_by_its_name_and_its_registry() {
        let unlisted: Vec<String> = registered()
            .iter()
            .filter_map(|entry| {
                let typed = format!("{} {}", entry.name, entry.registry);
                let (listed, _) = super::found(&typed, super::LISTED_MAX);
                (!listed.iter().any(|one| one.entry.value == entry.value))
                    .then(|| format!("{typed:?} ({})", entry.value))
            })
            .collect();
        assert!(
            unlisted.is_empty(),
            "{} entr(ies) are not among the first {} found for their name and their registry's \
             title, so no text the prompt holds lists them: {unlisted:#?}",
            unlisted.len(),
            super::LISTED_MAX
        );
    }

    /// Choosing an entry the registries page lists opens it alone, and only
    /// one it lists, and so does a send of the prompt that filters it, for
    /// the entry drawn whole; the entry alone shows everything it holds,
    /// sends nothing and goes back by `page.back`; and an entry no page lists
    /// is a topic nothing is known by.
    #[test]
    fn an_entry_chosen_opens_alone_and_goes_back() {
        let commands = Commands::from_catalog();
        let page = page(Kind::Dev, Some(super::REGISTRIES), &[]);
        let topic = topic_of(&page, &commands).expect("the registries page");
        let view = view(
            (&page, &topic),
            Place::Workspace,
            &commands,
            (None, None),
            ("pump every", None),
            Locale::En,
        );
        let entry = |name: &str| {
            registered()
                .iter()
                .find(|entry| entry.name == name)
                .expect("an entry")
        };
        let (pump, undo) = (entry("pump_every_ms"), entry("kernel.undo"));
        let picked = |value: &str| Word::Picked {
            place: Place::Workspace,
            part: Part::Registries,
            value: value.to_owned(),
        };
        assert_eq!(
            runs(&view, None, &picked(&pump.value)),
            Some((
                "page.into".to_owned(),
                Value::object([
                    ("page", Value::Integer(4)),
                    ("topic", Value::text(&pump.value)),
                ])
            ))
        );
        assert_eq!(runs(&view, None, &picked(&undo.value)), None, "not listed");
        assert_eq!(
            view.lists()
                .first()
                .and_then(|(list, values)| Some((list.as_str(), values.first()?.as_str()))),
            Some(("noctua-w-registries", pump.value.as_str())),
            "the list a send opens a row of, the entry drawn whole first (`crate::host::walked`)"
        );
        let opened = super::tests::page(Kind::Dev, Some(super::REGISTRIES), &[&pump.value]);
        let alone = shown(&opened, None, Locale::PtBR);
        assert_eq!(alone.shows, Shows::Registered(pump.clone()));
        assert_eq!(alone.lists(), Vec::new(), "an entry alone is no list");
        let written = markup(&alone);
        for part in ["pump_every_ms", "Limits", "Voltar", "page:w:back"] {
            assert!(written.contains(part), "{part}: {written}");
        }
        // Alone, its name opens its page as every page's heading does, the
        // design system's space above it kept.
        assert!(
            written.contains("<h2 class=\"nd-heading\"")
                && !written.contains("mbs-0")
                && !written.contains("class=\"h-0\""),
            "{written}"
        );
        assert_eq!(
            runs(
                &alone,
                None,
                &Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Back
                }
            ),
            Some((
                "page.back".to_owned(),
                Value::object([("page", Value::Integer(4))])
            ))
        );
        let nowhere = shown(
            &super::tests::page(Kind::Dev, Some(super::REGISTRIES), &["nowhere/0"]),
            None,
            Locale::En,
        );
        assert_eq!(
            nowhere.shows,
            Shows::Unknown(crate::text::said(Text::PageNothing, Locale::En))
        );
    }

    /// A topic nothing is known by says so, in the window's locale.
    #[test]
    fn a_topic_nothing_is_known_by_says_so() {
        for (kind, topic) in [
            (Kind::Help, "nowhere"),
            (Kind::Dev, "nowhere"),
            (Kind::Dev, "docs/whats-new"),
        ] {
            let drawn = shown(&page(kind, Some(topic), &[]), None, Locale::PtBR);
            assert_eq!(
                drawn.shows,
                Shows::Unknown(crate::text::said(Text::PageNothing, Locale::PtBR)),
                "{topic}"
            );
        }
        assert_eq!(
            topic_of(&page(Kind::Leader, None, &[]), &Commands::from_catalog()),
            None
        );
    }

    /// What `page` shows in the workspace area, over the catalog's commands,
    /// its read come to `answer` and the prompt holding `typed`, in `locale`.
    fn typed_on(page: &Page, answer: Option<&Answer>, typed: &str, locale: Locale) -> View {
        let commands = Commands::from_catalog();
        let topic = topic_of(page, &commands).expect("a page of the three kinds");
        view(
            (page, &topic),
            Place::Workspace,
            &commands,
            (answer, None),
            (typed, None),
            locale,
        )
    }

    /// An answer `text` is.
    fn answered(text: &str) -> Answer {
        Answer::Answered(nc_canon::parse(text).expect("an answer"))
    }

    /// What `agents.list` answers for two agents, the first granted the
    /// interface until [`LIVE`].
    const TWO_AGENTS: &str = r#"{"agents":[{"agent":"agaaaaaaaaaa","budget":10,"grants":[{"feature":"interface","grant":"g1","reason":"r","valid_from":"2026-01-01T00:00:00Z","valid_until":"2999-01-02T00:00:00Z"}],"label":"Helper <one>"},{"agent":"agbbbbbbbbbb","budget":3,"grants":[],"label":"Second"}]}"#;

    /// The moment [`TWO_AGENTS`]'s grant is live until, past any run.
    const LIVE: &str = "2999-01-02T00:00:00Z";

    /// A moment already past, as `nc_authz::datetime` writes one to the
    /// second.
    const PAST: &str = "2026-01-02T00:00:00Z";

    /// The moment the first grant of [`two_live`] is live until, in
    /// milliseconds since the Unix epoch.
    const FIRST: u64 = 32_472_144_000_000;

    /// The moment the second grant of [`two_live`] is live until.
    const LAST: u64 = 32_503_593_600_000;

    /// What `agents.list` answers for [`TWO_AGENTS`] with each granted a
    /// feature live past any run: the first the interface until [`FIRST`],
    /// the second naming until [`LAST`].
    fn two_live() -> String {
        TWO_AGENTS
            .replace(
                r#""grants":[]"#,
                r#""grants":[{"feature":"naming","grant":"g2","reason":"r","valid_from":"2026-01-01T00:00:00Z","valid_until":"2999-12-31T00:00:00.000Z"}]"#,
            )
            .replace(LIVE, "2999-01-01T00:00:00.000Z")
    }

    /// The reads of the window's two places, answered at once.
    ///
    /// Each asked at `now`: the workspace area's page lists a grant
    /// live until [`FIRST`] and one until [`LAST`], the drawer's one
    /// until [`LAST`].
    fn both_places(now: Instant) -> [Kept; 2] {
        let held = |page: u64, text: &str| {
            let mut kept = Kept::default();
            let wanted = Some((
                "agents.list".to_owned(),
                Value::object(Vec::<(&str, Value)>::new()),
            ));
            assert!(kept.next(Some(page), wanted, now).is_some());
            assert!(kept.answered(page, "agents.list", Some(answered(text))));
            kept
        };
        [
            held(4, &two_live()),
            held(5, &TWO_AGENTS.replace(LIVE, "2999-12-31T00:00:00.000Z")),
        ]
    }

    /// The page of the person's agents lists every agent `agents.list`
    /// answered, a table naming each agent's label, its identifier, its
    /// budget and what it is granted, each row ending in the control that
    /// begins the flow granting it a feature and the one that revokes it,
    /// each named by its label — and a press of either, or of the control
    /// that begins the flow making one, runs what it names for an agent the
    /// table lists alone.
    #[test]
    fn the_agents_page_lists_every_agent_and_runs_what_its_controls_name() {
        let list = page(Kind::Settings, Some(AGENTS), &[]);
        let commands = Commands::from_catalog();
        assert_eq!(topic_of(&list, &commands), Some(Topic::Agents(None)));
        assert_eq!(
            read_of(&Topic::Agents(None), &commands),
            Some((
                "agents.list".to_owned(),
                Value::object(Vec::<(&str, Value)>::new())
            ))
        );
        let answer = answered(TWO_AGENTS);
        for (locale, grant, revoke) in [
            (
                Locale::En,
                "Grant Second a feature",
                "Revoke Second&#39;s access",
            ),
            (
                Locale::PtBR,
                "Conceder um recurso a Second",
                "Revogar o acesso de Second",
            ),
        ] {
            let drawn = shown(&list, Some(&answer), locale);
            let written = markup(&drawn);
            assert!(
                written.contains("data-noctua-page=\"agents:answered:2:0\""),
                "{written}"
            );
            for said in [
                "Helper &#60;one&#62;",
                "agaaaaaaaaaa",
                ">10<",
                ">interface<",
                "data-nd-action=\"page:w:grant:agbbbbbbbbbb\"",
                "data-nd-action=\"page:w:revoke:agaaaaaaaaaa\"",
                "data-nd-action=\"page:w:make\"",
                grant,
            ] {
                assert!(written.contains(said), "{said}: {written}");
            }
            assert!(
                written.contains(revoke) || written.contains(&revoke.replace("&#39;", "'")),
                "{revoke}: {written}"
            );
        }
        let drawn = shown(&list, Some(&answer), Locale::En);
        let press = |press: Press| {
            runs(
                &drawn,
                Some(&answer),
                &Word::Pressed {
                    place: Place::Workspace,
                    press,
                },
            )
        };
        let into = |topic: &str| {
            Some((
                "page.into".to_owned(),
                Value::object([("page", Value::Integer(4)), ("topic", Value::text(topic))]),
            ))
        };
        assert_eq!(press(Press::Make), into("create"));
        assert_eq!(
            press(Press::Grant("agbbbbbbbbbb".to_owned())),
            into("grant.agbbbbbbbbbb")
        );
        assert_eq!(
            press(Press::Revoke("agaaaaaaaaaa".to_owned())),
            Some((
                "agents.revoke".to_owned(),
                Value::object([("agent", Value::text("agaaaaaaaaaa"))])
            ))
        );
        assert_eq!(press(Press::Revoke("agzzzzzzzzzz".to_owned())), None);
        assert_eq!(press(Press::Grant("agzzzzzzzzzz".to_owned())), None);
        let none = shown(&list, Some(&answered(r#"{"agents":[]}"#)), Locale::PtBR);
        assert!(
            markup(&none).contains("Você ainda não criou nenhum agente."),
            "{}",
            markup(&none)
        );
        let denied = format!("[{}] no", nc_catalog::ErrorCode::PolicyDenied.code());
        let refused = shown(&list, Some(&Answer::Refused(denied.clone())), Locale::En);
        assert!(markup(&refused).contains(&denied));
        assert_eq!(
            runs(
                &refused,
                None,
                &Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Make
                }
            ),
            None,
            "nothing is begun over a refused list"
        );
    }

    /// A grant that lapses draws its page again and reads nothing.
    ///
    /// **`agents.list` answers a grant until it is ended, its time up or
    /// not**, so the page of the person's agents is never read again for a
    /// grant passing its `valid_until`: an answer holding a grant already
    /// past asks nothing more, however long its page stays in front, where
    /// asking again at a moment already past asked once a second for as
    /// long; and a grant still live comes due once, at its `valid_until`, as
    /// a draw ([`Kept::lapsed`]), the next one live then held, none after the
    /// last, and nothing asked for any.
    #[test]
    fn a_grant_that_lapses_draws_its_page_again_and_reads_nothing() {
        let Answer::Answered(past) = answered(&TWO_AGENTS.replace(LIVE, PAST)) else {
            panic!("an answer");
        };
        assert_eq!(super::holds_until(&past, 0), Some(1_767_312_000_000));
        assert_eq!(
            super::holds_until(&past, 1_767_311_999_999),
            Some(1_767_312_000_000)
        );
        assert_eq!(
            super::holds_until(&past, 1_767_312_000_000),
            None,
            "a moment at or before now counts for nothing"
        );
        assert_eq!(
            super::holds_until(&nc_canon::parse(r#"{"agents":[]}"#).expect("an answer"), 0),
            None
        );
        let wanted = || {
            Some((
                "agents.list".to_owned(),
                Value::object(Vec::<(&str, Value)>::new()),
            ))
        };
        let now = Instant::now();
        let step = FOLLOWS_EVERY + Duration::from_millis(5);
        // A minute of turns a second apart, each read asked answered at once
        // with what the daemon answered before, as `agents.list` does.
        let asked_in_a_minute = |kept: &mut Kept| {
            let held = kept.answer().cloned();
            (1..=60_u32)
                .filter(|turn| {
                    let asked = kept.next(Some(4), wanted(), now + step * *turn).is_some();
                    if asked {
                        kept.answered(4, "agents.list", held.clone());
                    }
                    asked
                })
                .count()
        };
        // A grant already past: asked once, and nothing more for a minute of
        // turns a second apart, nor any draw due.
        let mut kept = Kept::default();
        assert!(kept.next(Some(4), wanted(), now).is_some());
        assert!(kept.answered(4, "agents.list", Some(Answer::Answered(past))));
        assert_eq!(kept.lapses(), None, "a grant already past lapses no more");
        let asked = asked_in_a_minute(&mut kept);
        assert_eq!(
            asked, 0,
            "agents.list asked {asked} times in a minute of an answer that cannot change"
        );
        assert!(!kept.lapsed(crate::host::now_ms(), now + step * 60));
        // Two grants still live: each lapses once, as a draw.
        let mut kept = Kept::default();
        assert!(kept.next(Some(4), wanted(), now).is_some());
        assert!(kept.answered(4, "agents.list", Some(answered(&two_live()))));
        let first = kept.lapses().expect("a grant still live lapses");
        assert!(
            !kept.lapsed(crate::host::now_ms(), Instant::now()),
            "not yet"
        );
        assert!(
            kept.lapsed(FIRST, first),
            "the first grant lapsed, drawn again"
        );
        let second = kept.lapses().expect("the second grant still live");
        assert_eq!(
            second.duration_since(first),
            Duration::from_millis(LAST - FIRST),
            "the next moment held is the second grant's"
        );
        assert!(!kept.lapsed(FIRST, first), "drawn once for the first");
        assert!(kept.lapsed(LAST, second), "the second grant lapsed");
        assert_eq!(kept.lapses(), None, "none after the last");
        assert!(!kept.lapsed(LAST, second + FOLLOWS_EVERY * 3_600));
        assert_eq!(
            asked_in_a_minute(&mut kept),
            0,
            "a grant lapsing asks nothing"
        );
    }

    /// A lapse draws the window's pages again and wakes its loop at the next.
    ///
    /// **The window's step of its loop for a grant passing its time**
    /// (`super::lapsed_in`), over the reads of its two places: nothing drawn
    /// before the earliest grant either lists lapses, and the loop woken
    /// then, or [`super::LAPSES_LOOKED_EVERY`] on where that is sooner; drawn
    /// at it, each place's next moment held; drawn once for it; and, both
    /// places lapsing at one turn, both asked — one skipped once the other
    /// lapsed would hold a moment already drawn, and wake the loop at once
    /// for it, turn after turn — and nothing woken for once no grant is live.
    #[test]
    fn a_lapse_draws_the_pages_again_and_wakes_the_loop_at_the_next() {
        let now = Instant::now();
        let mut pages = both_places(now);
        let first = pages[0]
            .lapses()
            .expect("the workspace area's grant is live");
        let drawers = pages[1].lapses().expect("the drawer's grant is live");
        assert!(first < drawers);
        assert_eq!(
            super::lapsed_in(&mut pages, crate::host::now_ms(), now),
            super::Lapsed {
                draws: false,
                due: Some(now + super::LAPSES_LOOKED_EVERY)
            },
            "nothing lapsed yet, and the loop woken to look at the wall clock, \
             the earliest grant far off"
        );
        let short = first
            .checked_sub(Duration::from_secs(1))
            .expect("a second before a moment centuries on");
        assert_eq!(
            super::lapsed_in(&mut pages, FIRST - 1_000, short),
            super::Lapsed {
                draws: false,
                due: Some(first)
            },
            "nothing lapsed a second short of it, and the loop woken at the earliest grant"
        );
        let lapsed = super::lapsed_in(&mut pages, FIRST, first);
        let second = first + Duration::from_millis(LAST - FIRST);
        assert_eq!(pages[0].lapses(), Some(second), "the next moment held");
        assert_eq!(pages[1].lapses(), Some(drawers));
        assert_eq!(
            lapsed,
            super::Lapsed {
                draws: true,
                due: Some(first + super::LAPSES_LOOKED_EVERY)
            },
            "the first grant lapsed: drawn again"
        );
        assert!(
            !super::lapsed_in(&mut pages, FIRST, first).draws,
            "drawn once for it"
        );
        assert_eq!(
            super::lapsed_in(&mut pages, LAST, second.max(drawers)),
            super::Lapsed {
                draws: true,
                due: None
            },
            "both places lapsed at one turn, each asked: {:?}",
            pages.iter().map(Kept::lapses).collect::<Vec<_>>()
        );
        assert_eq!(
            super::lapsed_in(&mut pages, LAST, second.max(drawers) + FOLLOWS_EVERY),
            super::Lapsed {
                draws: false,
                due: None
            },
            "no grant live, nothing drawn nor woken for"
        );
    }

    /// Either clock reaching a lapse draws its page.
    ///
    /// **The moment a grant lapses is held on both clocks** ([`Kept::lapsed`],
    /// over the window's two places by `super::lapsed_in`). **A machine that
    /// slept through a grant's time**, its monotonic clock short of the moment
    /// and the wall clock past it, draws the page at its first turn after it
    /// woke, the next moment held from the wall clock — on the monotonic clock
    /// alone it was drawn as live once the machine woke, for up to what was
    /// left of its time as it went to sleep. **And a wall clock set back**,
    /// the monotonic clock at the moment and the wall clock short of it, draws
    /// the page as it stands and holds the moment anew from the wall clock, so
    /// the loop is not woken at once for it — on the wall clock alone the
    /// moment already past stayed held, and woke the loop at once for it, turn
    /// after turn, until the wall clock reached the grant's time.
    #[test]
    fn either_clock_reaching_a_lapse_draws_its_page() {
        // The machine slept through the first grant's time: its wall clock
        // is past it and its monotonic clock, stopped while it slept, short of
        // it. Its first turn draws the page, and holds the next moment from
        // the wall clock.
        let mut pages = both_places(Instant::now());
        let first = pages[0]
            .lapses()
            .expect("the workspace area's grant is live");
        let woke = Instant::now();
        assert!(woke < first);
        assert_eq!(
            super::lapsed_in(&mut pages, FIRST, woke),
            super::Lapsed {
                draws: true,
                due: Some(woke + super::LAPSES_LOOKED_EVERY)
            },
            "a grant whose time passed while the machine slept is drawn at its first turn"
        );
        assert_eq!(
            pages[0].lapses(),
            Some(woke + Duration::from_millis(LAST - FIRST)),
            "the next moment held from the wall clock"
        );
        assert!(
            !super::lapsed_in(&mut pages, FIRST, woke).draws,
            "drawn once for it"
        );
        // The wall clock was set back an hour: the monotonic clock reaches
        // the first grant's moment with the wall clock short of it. That turn
        // draws the page as it stands, and holds the moment anew from the
        // wall clock, an hour on, so the loop is not woken at once for it.
        let mut pages = both_places(Instant::now());
        let first = pages[0]
            .lapses()
            .expect("the workspace area's grant is live");
        let set_back = FIRST - 3_600_000;
        let lapsed = super::lapsed_in(&mut pages, set_back, first);
        assert_eq!(
            lapsed,
            super::Lapsed {
                draws: true,
                due: Some(first + super::LAPSES_LOOKED_EVERY)
            },
            "a moment the monotonic clock reached is drawn, the wall clock set back, \
             and the loop not woken at once for it"
        );
        assert_eq!(
            pages[0].lapses(),
            Some(first + Duration::from_millis(FIRST - set_back)),
            "the moment held anew from the wall clock"
        );
        let next = first + Duration::from_millis(5);
        assert_eq!(
            super::lapsed_in(&mut pages, set_back + 5, next),
            super::Lapsed {
                draws: false,
                due: Some(next + super::LAPSES_LOOKED_EVERY)
            },
            "drawn once for it, and the loop not woken at once"
        );
    }

    /// A moment is read as a grant's is written.
    ///
    /// **As `nc_authz::datetime` writes one**, RFC 3339 in UTC to the
    /// millisecond or to the second, and nothing else: a leap day counted,
    /// and a moment of any other shape read as none.
    #[test]
    fn a_moment_is_read_as_a_grants_is_written() {
        assert_eq!(super::moment_ms("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(
            super::moment_ms("2026-08-26T00:00:00.000Z"),
            Some(1_787_702_400_000)
        );
        assert_eq!(
            super::moment_ms("2026-08-26T00:00:00Z"),
            Some(1_787_702_400_000)
        );
        assert_eq!(
            super::moment_ms("2024-02-29T23:59:59.999Z"),
            Some(1_709_251_199_999),
            "a leap day"
        );
        for other in [
            "",
            "2026-08-26",
            "2026-08-26T00:00:00",
            "2026-08-26T00:00:00.00Z",
            "2026-13-01T00:00:00Z",
            "2026-08-26T24:00:00Z",
            "26-08-26T00:00:00Z",
            "2026-08-26 00:00:00Z",
            "+026-08-26T00:00:00Z",
        ] {
            assert_eq!(super::moment_ms(other), None, "{other:?}");
        }
        assert_eq!(super::moment_ms("2999-01-01T00:00:00.000Z"), Some(FIRST));
        assert_eq!(super::moment_ms("2999-12-31T00:00:00.000Z"), Some(LAST));
    }

    /// A grant at or past its time is drawn as expired.
    ///
    /// **The page of the person's agents draws what `agents.list` answers
    /// against the wall clock**: a grant whose `valid_until` is at or before
    /// now said as expired, in both locales, and one still live by its
    /// feature alone — and the page says how many it draws as expired, which
    /// a test's witness reads (`super::shown_as`).
    #[test]
    fn a_grant_at_or_past_its_time_is_drawn_as_expired() {
        let Answer::Answered(value) = answered(&two_live()) else {
            panic!("an answer");
        };
        let features = |now_ms: u64| {
            super::agents_of(&value, now_ms)
                .into_iter()
                .flat_map(|agent| agent.granted)
                .map(|granted| (granted.feature, granted.expired))
                .collect::<Vec<_>>()
        };
        let grant = |feature: &str, expired: bool| (feature.to_owned(), expired);
        assert_eq!(
            features(FIRST - 1),
            [grant("interface", false), grant("naming", false)]
        );
        assert_eq!(
            features(FIRST),
            [grant("interface", true), grant("naming", false)]
        );
        assert_eq!(
            features(LAST),
            [grant("interface", true), grant("naming", true)]
        );
        let list = page(Kind::Settings, Some(AGENTS), &[]);
        for (locale, expired) in [
            (Locale::En, ">interface (expired)<"),
            (Locale::PtBR, ">interface (prazo vencido)<"),
        ] {
            let written = markup(&shown(
                &list,
                Some(&answered(&TWO_AGENTS.replace(LIVE, PAST))),
                locale,
            ));
            assert!(written.contains(expired), "{expired}: {written}");
            assert!(
                written.contains("data-noctua-page=\"agents:answered:2:1\""),
                "{written}"
            );
            let written = markup(&shown(&list, Some(&answered(TWO_AGENTS)), locale));
            assert!(written.contains(">interface<"), "{written}");
            assert!(!written.contains(expired), "{written}");
            assert!(
                written.contains("data-noctua-page=\"agents:answered:2:0\""),
                "{written}"
            );
        }
    }

    /// A flow's last task finished twice, back to back, runs its command
    /// once.
    ///
    /// **Said again before the first ran**, as two Enters or Enter and a
    /// press of Continue a few milliseconds apart are, the second finish runs
    /// nothing, and the agent is made once; once the first has ended
    /// refused, the flow left on its task to be put right, a finish runs the
    /// command again; and once it ended unrefused, the page going back from
    /// the flow, the next flow's finish runs as the first did.
    #[test]
    fn a_flows_last_task_finished_twice_runs_its_command_once() {
        let mut making = page(Kind::Settings, Some(AGENTS), &["create"]);
        making.flow = Some(crate::mirror::Flow {
            task: 2,
            done: vec![1],
            draft: vec![("label".to_owned(), "dup".to_owned())],
        });
        let answer = answered(TWO_AGENTS);
        let drawn = shown(&making, Some(&answer), Locale::En);
        let mut kept = Kept::default();
        let now = Instant::now();
        let wanted = || {
            Some((
                "agents.list".to_owned(),
                Value::object(Vec::<(&str, Value)>::new()),
            ))
        };
        assert!(kept.next(Some(4), wanted(), now).is_some());
        assert!(kept.answered(4, "agents.list", Some(answer.clone())));
        let finished = Word::Flow {
            place: Place::Workspace,
            act: Flowed::Finish(vec![("budget".to_owned(), "5".to_owned())]),
        };
        let made = Some((
            "agents.create".to_owned(),
            Value::object([("label", Value::text("dup")), ("budget", Value::Integer(5))]),
        ));
        assert_eq!(kept.word_runs(&drawn, &finished), made);
        assert_eq!(
            kept.word_runs(&drawn, &finished),
            None,
            "a finish said again while the first's command runs makes a second agent"
        );
        assert!(!kept.ran("agents.create", Some("the budget is refused")));
        assert_eq!(
            kept.word_runs(&drawn, &finished),
            made,
            "a refused finish, put right, runs again"
        );
        assert!(kept.ran("agents.create", None), "the page goes back");
        assert_eq!(kept.word_runs(&drawn, &finished), made);
    }

    /// A flow of the agents page moves by a fact and its last task runs its
    /// command.
    ///
    /// **Where the state holds it, the flow is drawn**: the task it stands
    /// on, the tasks done, and its control holding what the draft holds —
    /// what makes it resumable. A change typed is the fact of the flow with
    /// that control holding it; a task finished is the fact on the next, this
    /// one done; a task done gone back to, the fact on it, nothing typed lost;
    /// a control its task does not hold moves nothing; the last task finished
    /// runs `agents.create` or `agents.grant` with every control's text, a
    /// whole number as one; and the control that leaves runs `page.back`.
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one flow, through each of its steps in turn, and the grant's after it"
    )]
    fn a_flow_moves_by_its_facts_and_its_last_task_runs_its_command() {
        use crate::mirror::{Fact, Flow};
        let typed = |name: &str, text: &str| vec![(name.to_owned(), text.to_owned())];
        let mut making = page(Kind::Settings, Some(AGENTS), &["create"]);
        let answer = answered(TWO_AGENTS);
        let drawn = shown(&making, Some(&answer), Locale::En);
        let written = markup(&drawn);
        assert!(
            written.contains("data-noctua-page=\"agents:answered:create:1\"")
                && written.contains("data-nd-task-flow=\"noctua-w-flow\"")
                && written.contains("name=\"w-label\"")
                && written.contains("Name it")
                && written.contains("Make an agent"),
            "{written}"
        );
        let fact = |view: &View, act: Flowed| {
            flow_fact(
                view,
                &Word::Flow {
                    place: Place::Workspace,
                    act,
                },
            )
        };
        let flow = |task: u32, done: &[u32], draft: &[(&str, &str)]| Flow {
            task,
            done: done.to_vec(),
            draft: draft
                .iter()
                .map(|(name, text)| ((*name).to_owned(), (*text).to_owned()))
                .collect(),
        };
        assert_eq!(
            fact(&drawn, Flowed::Draft(typed("label", "Ana"))),
            Some(Fact::Flow {
                page: 4,
                flow: flow(1, &[], &[("label", "Ana")]),
            })
        );
        assert_eq!(fact(&drawn, Flowed::Draft(typed("budget", "3"))), None);
        assert_eq!(
            fact(&drawn, Flowed::Finish(typed("label", "Ana"))),
            Some(Fact::Flow {
                page: 4,
                flow: flow(2, &[1], &[("label", "Ana")]),
            })
        );
        assert_eq!(fact(&drawn, Flowed::Go(2)), None, "a task not reached yet");
        assert_eq!(
            runs(
                &drawn,
                Some(&answer),
                &Word::Flow {
                    place: Place::Workspace,
                    act: Flowed::Finish(typed("label", "Ana")),
                }
            ),
            None,
            "a task before the last runs no command"
        );
        // **Resumed where the state holds it**: on its last task, the first
        // done, its control drawn holding what the draft holds.
        making.flow = Some(flow(2, &[1], &[("label", "Ana"), ("budget", "12")]));
        let resumed = shown(&making, Some(&answer), Locale::En);
        let written = markup(&resumed);
        assert!(
            written.contains("data-noctua-page=\"agents:answered:create:2\"")
                && written.contains("data-nd-current=\"2\"")
                && written.contains("data-nd-done=\"1\"")
                && written.contains("name=\"w-budget\"")
                && written.contains("value=\"12\""),
            "{written}"
        );
        assert_eq!(
            fact(&resumed, Flowed::Go(1)),
            Some(Fact::Flow {
                page: 4,
                flow: flow(1, &[1], &[("label", "Ana"), ("budget", "12")]),
            })
        );
        let ran = |view: &View, word: Word| runs(view, Some(&answer), &word);
        assert_eq!(
            ran(
                &resumed,
                Word::Flow {
                    place: Place::Workspace,
                    act: Flowed::Finish(typed("budget", "40")),
                }
            ),
            Some((
                "agents.create".to_owned(),
                Value::object([
                    ("label", Value::text("Ana")),
                    ("budget", Value::Integer(40)),
                ])
            ))
        );
        assert_eq!(
            fact(&resumed, Flowed::Finish(typed("budget", "40"))),
            None,
            "the last task moves the flow by no fact"
        );
        assert_eq!(
            ran(
                &resumed,
                Word::Flow {
                    place: Place::Workspace,
                    act: Flowed::Finish(typed("budget", "many")),
                }
            )
            .map(|(_, arguments)| arguments.to_canonical()),
            Some(r#"{"budget":"many","label":"Ana"}"#.to_owned()),
            "a text that is no whole number is the kernel's to refuse"
        );
        assert_eq!(
            ran(
                &resumed,
                Word::Pressed {
                    place: Place::Workspace,
                    press: Press::Back,
                }
            ),
            Some((
                "page.back".to_owned(),
                Value::object([("page", Value::Integer(4))])
            ))
        );
        // **Granting**: named by the agent's label, its last task running
        // `agents.grant` with the agent.
        let mut granting = page(Kind::Settings, Some(AGENTS), &["grant.agbbbbbbbbbb"]);
        granting.flow = Some(flow(
            3,
            &[1, 2],
            &[("feature", "interface"), ("minutes", "60")],
        ));
        let drawn = shown(&granting, Some(&answer), Locale::En);
        assert!(
            markup(&drawn).contains("Grant Second a feature"),
            "{}",
            markup(&drawn)
        );
        assert_eq!(
            ran(
                &drawn,
                Word::Flow {
                    place: Place::Workspace,
                    act: Flowed::Finish(typed("reason", "to help")),
                }
            ),
            Some((
                "agents.grant".to_owned(),
                Value::object([
                    ("feature", Value::text("interface")),
                    ("minutes", Value::Integer(60)),
                    ("reason", Value::text("to help")),
                    ("agent", Value::text("agbbbbbbbbbb")),
                ])
            ))
        );
        // **A flow's last task, its command ended**: the page goes back from
        // the flow once it ran unrefused, and stays where it stood refused.
        let invalid = format!(
            "[{}] no",
            nc_catalog::ErrorCode::ValidationArgumentsInvalid.code()
        );
        for (refused, back) in [(None, true), (Some(invalid.as_str()), false)] {
            let mut kept = Kept::default();
            kept.finishing("agents.create");
            assert!(!kept.ran("page.flow", None), "another command ended");
            assert_eq!(kept.ran("agents.create", refused), back);
            assert!(!kept.ran("agents.create", None), "once");
        }
    }

    /// The code a chord a system keeps is warned of with, and a binding on
    /// the Leader's own key.
    fn codes() -> (String, String) {
        (
            nc_catalog::ErrorCode::ChannelKeyTheSystemUses
                .code()
                .to_owned(),
            nc_catalog::ErrorCode::ChannelKeyUnpressable
                .code()
                .to_owned(),
        )
    }

    /// Every warning the keys of a development channel raise on a page of
    /// its chords, as the kernel answers them: GNOME's chord on the arrow
    /// held with the Leader, and the Leader's own key held with it.
    fn chords_warned() -> String {
        let (kept, unpressable) = codes();
        format!(
            r#"{{"chords":[{{"chord":false,"command":"page.previous","key":"ArrowLeft"}},{{"chord":false,"command":"page.close","key":"Space"}}],"warnings":[{{"binding":"Leader+ArrowLeft","code":"{kept}","command":"page.previous","keyboard":"linux","shortcut":"Alt+Super+ArrowLeft","source":"https://example.invalid/gnome","system":"GNOME"}},{{"binding":"Leader+Space","code":"{unpressable}","command":"page.close"}}]}}"#
        )
    }

    /// The Leader's page of the same keys: macOS's chord as the Leader, and
    /// the arrow's, which no capture of the page is.
    fn leader_warned() -> String {
        let (kept, _) = codes();
        format!(
            r#"{{"leader":"Alt+Super+Space","warnings":[{{"code":"{kept}","keyboard":"mac","shortcut":"Alt+Super+Space","source":"https://example.invalid/apple","system":"macOS"}},{{"binding":"Leader+ArrowLeft","code":"{kept}","command":"page.previous","keyboard":"linux","shortcut":"Alt+Super+ArrowLeft","source":"https://example.invalid/gnome","system":"GNOME"}}]}}"#
        )
    }

    /// Each capture's warnings among `fields`, by its path, and the
    /// warnings the page has no place for.
    fn warned_in(fields: &[Field]) -> (Vec<(String, Vec<String>)>, Vec<String>) {
        let mut placed = Vec::new();
        let mut left = Vec::new();
        for field in fields {
            match field {
                Field::Capture { path, warned, .. } if !warned.is_empty() => {
                    placed.push((path.clone(), warned.clone()));
                }
                Field::Rows { rows, .. } => {
                    for (_, cells) in rows {
                        let (inner, _) = warned_in(cells);
                        placed.extend(inner);
                    }
                }
                Field::Warnings(said) => left.extend(said.iter().cloned()),
                _ => {}
            }
        }
        (placed, left)
    }

    /// A warning the keys in force raise is drawn under what it is
    /// about (`NOCTUA.md §12.8`): the Leader's own under the Leader's
    /// capture, naming the system and its chord as that system's keyboard
    /// labels it; a binding's under the capture of its row, naming the
    /// command it runs; and one the page has no capture for after its
    /// fields — in each locale, the window's.
    #[test]
    pub(crate) fn a_warning_is_drawn_under_what_it_is_about() {
        for &locale in Locale::ALL {
            let leader = typed_on(
                &page(Kind::Settings, Some("leader"), &[]),
                Some(&answered(&leader_warned())),
                "",
                locale,
            );
            let (placed, left) = warned_in(&form(&leader));
            assert_eq!(placed.len(), 1, "{placed:?}");
            assert_eq!(placed[0].0, "leader");
            let own = &placed[0].1[0];
            assert!(
                own.contains("macOS") && own.contains("Option+Command+Space"),
                "{locale:?}: the system and its chord as its keyboard labels it: {own}"
            );
            assert_eq!(left.len(), 1, "the arrow's has no capture here: {left:?}");
            let previous = crate::footer::title_of("page.previous", locale);
            assert!(
                left[0].contains("GNOME")
                    && left[0].contains("Alt+Super+Left")
                    && left[0].contains(&previous),
                "{locale:?}: {left:?}"
            );
            let chords = typed_on(
                &page(Kind::Settings, Some("chords"), &[]),
                Some(&answered(&chords_warned())),
                "",
                locale,
            );
            let (placed, left) = warned_in(&form(&chords));
            assert_eq!(left, Vec::<String>::new(), "each binding's has its row");
            let paths: Vec<&str> = placed.iter().map(|(path, _)| path.as_str()).collect();
            assert_eq!(paths, ["chords.0.key", "chords.1.key"]);
            assert!(placed[0].1[0].contains("GNOME"), "{placed:?}");
            assert!(
                placed[1].1[0].contains(&crate::footer::title_of("page.close", locale))
                    && placed[1].1[0].contains("Space"),
                "{placed:?}"
            );
            let written = markup(&chords);
            assert_eq!(
                written.matches("data-noctua-warned=").count(),
                2,
                "{written}"
            );
            assert_eq!(
                written.matches("data-nd-tone=\"warning\"").count(),
                2,
                "{written}"
            );
        }
    }

    /// The warnings a setting's set answered are said on the info line,
    /// each by its code and what it says, in the window's locale; a read is
    /// said nowhere, and neither is a set that raised none.
    #[test]
    pub(crate) fn the_warnings_a_set_answered_are_said_on_the_info_line() {
        let answer = nc_canon::parse(&chords_warned()).expect("an answer");
        for &locale in Locale::ALL {
            let said =
                super::warned_said("settings.chords.set", &answer, locale).expect("warnings said");
            assert!(
                said.starts_with(&format!("[{}] ", codes().0))
                    && said.contains(&format!(" [{}] ", codes().1)),
                "{said}"
            );
            assert!(said.contains("GNOME"), "{said}");
        }
        assert_eq!(
            super::warned_said("settings.chords.read", &answer, Locale::En),
            None
        );
        assert_eq!(
            super::warned_said(
                "settings.chords.set",
                &nc_canon::parse(r#"{"chords":[]}"#).expect("an answer"),
                Locale::En
            ),
            None
        );
        let unknown = nc_canon::parse(&format!(
            r#"{{"leader":"Alt+KeyK","warnings":[{{"code":"{}"}}]}}"#,
            nc_catalog::ErrorCode::PolicyDenied.code()
        ))
        .expect("an answer");
        assert_eq!(
            super::warned_said("settings.leader.set", &unknown, Locale::En),
            None,
            "a warning of a code no text says is passed over"
        );
    }

    /// A set takes none of the warnings its read answered: a press on a
    /// page that draws them sets the one object the set takes whole.
    #[test]
    fn a_set_takes_none_of_the_warnings_its_read_answered() {
        let leader = answered(&leader_warned());
        let drawn = typed_on(
            &page(Kind::Settings, Some("leader"), &[]),
            Some(&leader),
            "",
            Locale::En,
        );
        assert_eq!(
            runs(
                &drawn,
                Some(&leader),
                &Word::Captured {
                    place: Place::Workspace,
                    path: "leader".to_owned(),
                    chord: "Control+Alt+KeyK".to_owned(),
                }
            ),
            Some((
                "settings.leader.set".to_owned(),
                nc_canon::parse(r#"{"leader":"Control+Alt+KeyK"}"#).expect("arguments")
            ))
        );
    }

    /// The row that adds a binding of the page `drawn`, of the table at
    /// `path`.
    fn adding(drawn: &View, path: &str) -> super::Adding {
        form(drawn)
            .into_iter()
            .find_map(|field| match field {
                Field::Rows {
                    path: at,
                    add: Some(add),
                    ..
                } if at == path => Some(*add),
                _ => None,
            })
            .unwrap_or_else(|| panic!("no row that adds to `{path}`"))
    }

    /// A table of keys gets a row that adds a binding (`NOCTUA.md
    /// §12.15`): every command a binding may name — none that requires an
    /// argument, since a binding carries none — the prompt's text filtering
    /// them as every list it filters, by the one fuzzy core; and choosing one
    /// goes into it (`page.into`), a command not offered going nowhere.
    #[test]
    pub(crate) fn a_binding_is_added_by_choosing_a_command_and_recording_its_key() {
        let keys = answered(r#"{"keys":[{"command":"page.settings","key":"KeyS"}]}"#);
        let menu = page(Kind::Settings, Some("menu-keys"), &[]);
        let drawn = typed_on(&menu, Some(&keys), "", Locale::En);
        let add = adding(&drawn, "keys");
        let offered: Vec<&str> = add
            .commands
            .iter()
            .map(|entry| entry.value.as_str())
            .collect();
        assert!(offered.contains(&"page.help"), "{offered:?}");
        assert!(
            !offered.contains(&"page.open") && !offered.contains(&"info.say"),
            "a command that requires an argument is not offered: {offered:?}"
        );
        assert!(offered.len() <= super::LISTED_MAX && add.found >= offered.len());
        assert_eq!((add.chosen.clone(), add.capture.is_none()), (None, true));
        let picked = |value: &str| Word::Picked {
            place: Place::Workspace,
            part: Part::Adding("keys".to_owned()),
            value: value.to_owned(),
        };
        assert_eq!(
            runs(&drawn, Some(&keys), &picked("page.help")),
            Some((
                "page.into".to_owned(),
                nc_canon::parse(r#"{"page":4,"topic":"page.help"}"#).expect("arguments")
            ))
        );
        assert_eq!(
            runs(&drawn, None, &picked("page.help")),
            runs(&drawn, Some(&keys), &picked("page.help")),
            "a send of the prompt chooses as a press does, asking nothing of the read"
        );
        assert_eq!(runs(&drawn, Some(&keys), &picked("page.open")), None);
        let filtered = typed_on(&menu, Some(&keys), "help", Locale::En);
        let found = adding(&filtered, "keys");
        assert_eq!(
            found.commands.first().map(|entry| entry.value.as_str()),
            Some("page.help"),
            "the prompt's text filters the commands"
        );
        assert!(found.found < add.found);
        let lists = filtered.lists();
        assert!(
            lists
                .iter()
                .any(|(name, values)| name == "noctua-w-adding-keys" && values[0] == "page.help"),
            "{lists:?}"
        );
        assert_eq!(
            super::listed("noctua-w-adding-keys"),
            Some((Place::Workspace, Part::Adding("keys".to_owned())))
        );
        let appearance = typed_on(
            &page(Kind::Settings, Some("appearance"), &[]),
            Some(&answered(r#"{"mode":"system"}"#)),
            "",
            Locale::En,
        );
        assert!(
            form(&appearance)
                .iter()
                .all(|field| !matches!(field, Field::Rows { add: Some(_), .. })),
            "a setting with no table of keys adds nothing"
        );
    }

    /// A command chosen to bind gets the capture that records its key,
    /// named by the command, and the chord it records sets the table whole
    /// with the binding after its last — a chord's held without the chord
    /// modifier; a capture emptied adds nothing, and a sub-page that is no
    /// command offered chooses none.
    #[test]
    pub(crate) fn a_command_chosen_gets_a_capture_whose_key_adds_its_binding() {
        let keys = answered(r#"{"keys":[{"command":"page.settings","key":"KeyS"}]}"#);
        let chosen = page(Kind::Settings, Some("menu-keys"), &["page.help"]);
        let drawn = typed_on(&chosen, Some(&keys), "", Locale::PtBR);
        let add = adding(&drawn, "keys");
        assert_eq!(add.chosen.as_deref(), Some("page.help"));
        let Some(capture) = add.capture.as_deref() else {
            panic!("a capture once a command is chosen");
        };
        let Field::Capture {
            path,
            label,
            removable,
            ..
        } = capture
        else {
            panic!("a capture: {capture:?}");
        };
        assert_eq!((path.as_str(), *removable), ("keys.add", false));
        assert!(
            label.contains(&crate::footer::title_of("page.help", Locale::PtBR)),
            "{label}"
        );
        let recorded = |path: &str, chord: &str| Word::Captured {
            place: Place::Workspace,
            path: path.to_owned(),
            chord: chord.to_owned(),
        };
        assert_eq!(
            runs(&drawn, Some(&keys), &recorded("keys.add", "KeyJ")),
            Some((
                "settings.menu-keys.set".to_owned(),
                nc_canon::parse(
                    r#"{"keys":[{"command":"page.settings","key":"KeyS"},{"command":"page.help","key":"KeyJ"}]}"#
                )
                .expect("arguments")
            ))
        );
        assert_eq!(runs(&drawn, Some(&keys), &recorded("keys.add", "")), None);
        let chords = answered(r#"{"chords":[]}"#);
        let held = typed_on(
            &page(Kind::Settings, Some("chords"), &["page.next"]),
            Some(&chords),
            "",
            Locale::En,
        );
        assert_eq!(
            runs(&held, Some(&chords), &recorded("chords.add", "KeyN")),
            Some((
                "settings.chords.set".to_owned(),
                nc_canon::parse(
                    r#"{"chords":[{"chord":false,"command":"page.next","key":"KeyN"}]}"#
                )
                .expect("arguments")
            ))
        );
        let unoffered = typed_on(
            &page(Kind::Settings, Some("menu-keys"), &["page.open"]),
            Some(&keys),
            "",
            Locale::En,
        );
        assert_eq!(
            adding(&unoffered, "keys").chosen,
            None,
            "a sub-page that is no command offered chooses none"
        );
    }

    /// A binding added — the set the capture that adds one ran, not refused —
    /// is said by the page's read, which its page then goes back from; a
    /// refused one, and a row's capture, are not.
    #[test]
    fn a_binding_added_is_said_once_its_set_ran() {
        let mut kept = Kept::default();
        let _ = kept.next(
            Some(4),
            Some(("settings.menu-keys.read".to_owned(), nc_canon::Value::Null)),
            Instant::now(),
        );
        assert_eq!(kept.page(), Some(4));
        kept.capturing("keys.add", "settings.menu-keys.set");
        assert!(kept.ran("settings.menu-keys.set", None));
        kept.capturing("keys.add", "settings.menu-keys.set");
        assert!(!kept.ran("settings.menu-keys.set", Some("refused")));
        kept.capturing("keys.0.key", "settings.menu-keys.set");
        assert!(!kept.ran("settings.menu-keys.set", None));
        assert!(
            !kept.ran("settings.menu-keys.set", None),
            "nothing captured"
        );
    }

    /// A page that records a key says where its keys are labelled as a US
    /// board labels them, and why: a Wayland session, a layout not read,
    /// or keys the layout gave no label; and nothing where the layout
    /// labelled every key, or on a page that records none.
    #[test]
    pub(crate) fn a_page_that_records_a_key_says_where_its_labels_are_a_us_boards() {
        use nc_platform::keyboard::{Labels, Unread};
        use nc_schema::keys::Key;

        let every = Labels::of(Key::ALL.map(|key| (key, Some("x".to_owned()))));
        let some = Labels::of([(Key::KeyA, Some("a".to_owned()))]);
        let said_on = |setting: &str, read: &str, labels: &Labels| {
            let mut drawn = typed_on(
                &page(Kind::Settings, Some(setting), &[]),
                Some(&answered(read)),
                "",
                Locale::PtBR,
            );
            drawn.labelled(labels);
            match drawn.shows {
                Shows::Setting { labels, .. } => labels,
                other => panic!("no setting: {other:?}"),
            }
        };
        let leader = r#"{"leader":"Alt+Super+Space"}"#;
        for (labels, text) in [
            (
                Labels::unread(Unread::Wayland),
                Some(Text::SettingsLabelsWayland),
            ),
            (
                Labels::unread(Unread::NoSession),
                Some(Text::SettingsLabelsUnread),
            ),
            (
                Labels::unread(Unread::Failed("no".to_owned())),
                Some(Text::SettingsLabelsUnread),
            ),
            (some, Some(Text::SettingsLabelsSome)),
            (every.clone(), None),
        ] {
            assert_eq!(
                said_on("leader", leader, &labels),
                text.map(|text| crate::text::said(text, Locale::PtBR)),
                "{labels:?}"
            );
        }
        assert_eq!(
            said_on(
                "appearance",
                r#"{"mode":"system"}"#,
                &Labels::unread(Unread::Wayland)
            ),
            None,
            "a page that records no key"
        );
        assert_eq!(said_on("leader", leader, &every), None);
    }
}
