//! The footer (`NOCTUA.md §12.3`): its modeline, its info line and its
//! prompt line, each drawn from the interface's state the daemon holds, every
//! part of it a primitive of the design system's — `Footer`, `FooterLine`,
//! `FooterCorner`, `Prompt`, `Button`, `Icon` and `Text` — and nothing written
//! here but how they are composed.
//!
//! **What the footer shows is a function of the state** ([`view`]): the
//! window's state as [`crate::mirror`] holds it, what the window knows of
//! itself — its locale and its channel — and nothing else, so the same state
//! draws the same footer in every window and after every restart (§12.1). The
//! view is drawn as markup ([`markup`]), which the document holds when it is
//! built and the page is brought to whenever it changes ([`Drawing`]).
//!
//! | Line | What it shows | What it runs |
//! |---|---|---|
//! | modeline | the glyph that opens the sidebar, the focused page's glyph and title as the page declares them, then the channel where it is not production, the connection state and the drawer indicator (§12.5) | `sidebar.show`, `drawer.expand` |
//! | info line | the info glyph, then the notice said on it, or what a seat's pointer or keyboard is on; expanded, the notice and every hover, each on a line of its own (§12.6) | `info.expand`, `info.collapse` |
//! | prompt line | the design system's `Prompt` — its chevron, a real text area with a block cursor drawn by the design system's own script, no placeholder, and its send control at its end (§12.7) | `prompt.set`, said as a note; the send control sends as Enter does |
//!
//! **Every control runs a command, named by its command's display name**
//! ([`Action`]): the control's `data-nd-action` is the command's name, the
//! page says it back when the control is activated, and the window runs it as
//! the person — so the CLI does all the footer does (§2.8). A control's name
//! is the display name the catalog gives its command in the window's locale,
//! and the prompt's is `prompt.set`'s, the command its typing is. **The one
//! control that runs no command is the prompt's send control**, the design
//! system's own, which writes no `data-nd-action`: its script says a press
//! of it as it says Enter, and the window does what Enter does
//! (`crate::host::sent_asks`).
//!
//! **What is typed is said, not asked** (§12.1): each change of the prompt's
//! text is a draft the window says as a note, `prompt.set`'s arguments, held
//! to `shell_text_bytes` — a longer text is cut to it, and the page with it.
//! A draft the daemon's state holds is written into the page only when it is
//! not one this window said ([`Typed`]), so the person's own typing is never
//! written back over a later keystroke, and a draft set from elsewhere — the
//! CLI's `prompt.set`, a draft kept over a restart — is.
//!
//! **The footer's lines stay in every window** (§12.19): the footer gives up
//! what the window has no room for — it hides what overflows it, so its least
//! is nothing and the work above it gives way first — and of its three lines
//! the info line alone gives way, down to its one line, its rows scrolling
//! inside it past what it shows, so an info line expanded in the smallest
//! window leaves the modeline and the prompt line where they are. Each is a
//! layout utility on a design system's root or on an element of this
//! module's own, the utilities weighing over the design system's rules
//! (`xtask/src/tailwind.rs`).
//!
//! **Only a notice is announced** (§12.6): the message said on the info line
//! is the design system's `FooterLine` notice, a polite live region of its
//! own, drawn after the info glyph and taking the line while it is there; what
//! a seat's pointer or keyboard is on is the line's content, which no screen
//! reader is told of as it changes — a hover is no notice. **Decided here,
//! where `NOCTUA.md` is silent**: the notice takes the line while it is there,
//! and a hover shows again once it is cleared; of a seat's two hands the one
//! that moved last is shown, or
//! the other where the last holds nothing; the line with one line's room shows
//! the first seat, in the state's order, that is on something; and a hover on
//! a registered command shows its display name and its line, any other
//! target as it was said.
//!
//! **Not drawn yet**, and why: the realm and the person, since no realm exists
//! before Stage 22 and the plan draws them on every page in Stage 24; online, since no
//! realm's server exists before Stage 22 — the modeline shows the connection
//! as offline, the only state there is without one; the focused page's identity, since no
//! page declares one until pages are drawn. **Its own words are the
//! interface's texts** ([`crate::text`]): the footer's name and the info
//! line's for a screen reader, the channel's and the connection's words, a
//! seat's word and the send control's name are said in the window's locale
//! from `catalog/interface.toml`. **Its visibility is the
//! footer's setting** (`settings.footer`, §12.15), read from the state: always
//! shown, or the design system's folding footer, shown as the state says.

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::Locale;
use nc_catalog::interface::Text as Worded;
use nc_channel::Channel;
use noctua_design::{
    Button, ButtonSize, ButtonTone, ButtonVariant, Footer, FooterCorner, FooterCornerSide,
    FooterLine, FooterLineKind, FooterVisibility, Icon, IconDrawing, IconSize, Prompt, Text,
    TextSize, TextTone, TextWeight,
};

use crate::mirror::{By, Seat, Shell, Visibility};

/// The prompt's name, as a script finds it: its root's `data-nd-prompt`, and
/// its text area's id after `nd-prompt-`.
pub const PROMPT: &str = "prompt";

/// What a control of the footer runs, when it is activated: a closed set,
/// each a command of the kernel's that takes no argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// The modeline's first glyph: `sidebar.show` (§12.5, §12.14).
    ShowSidebar,
    /// The drawer indicator: `drawer.expand` (§12.5, §12.11).
    ExpandDrawer,
    /// The info line's chevron, while the line is one line: `info.expand`.
    ExpandInfo,
    /// The info line's chevron, while it is expanded: `info.collapse`.
    CollapseInfo,
}

impl Action {
    /// Every one.
    pub const ALL: [Self; 4] = [
        Self::ShowSidebar,
        Self::ExpandDrawer,
        Self::ExpandInfo,
        Self::CollapseInfo,
    ];

    /// The command it runs, which is also the word its control is found by.
    #[must_use]
    pub const fn command(self) -> &'static str {
        match self {
            Self::ShowSidebar => "sidebar.show",
            Self::ExpandDrawer => "drawer.expand",
            Self::ExpandInfo => "info.expand",
            Self::CollapseInfo => "info.collapse",
        }
    }

    /// The action whose command is `word`; none for any other word.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|action| action.command() == word)
    }

    /// The arguments its command is run with: none.
    #[must_use]
    pub fn arguments(self) -> Value {
        Value::object(Vec::<(&str, Value)>::new())
    }
}

/// The display name the catalog gives `command` in `locale`; the command's
/// own name where the catalog holds no such command.
#[must_use]
pub fn title_of(command: &str, locale: Locale) -> String {
    nc_catalog::command(command)
        .and_then(|entry| nc_catalog::message(entry.title_key, locale))
        .unwrap_or(command)
        .to_owned()
}

/// What a page declares of itself for the modeline: its glyph and its title
/// (§12.5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    /// Its glyph.
    pub glyph: IconDrawing,
    /// Its title, in the window's locale.
    pub title: String,
}

/// The drawer indicator: how many pages are open in the collapsed drawer,
/// and the name of the control that expands it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indicator {
    /// How many pages are open in the drawer.
    pub count: usize,
    /// `drawer.expand`'s display name.
    pub label: String,
}

/// What a target a seat is on is, as the info line says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum About {
    /// A registered command: its display name and its line, in the window's
    /// locale.
    Command {
        /// Its display name.
        title: String,
        /// Its line description.
        line: String,
    },
    /// Anything else, as it was said.
    Said(String),
}

/// What `target` is, in `locale`.
#[must_use]
pub fn about(target: &str, locale: Locale) -> About {
    nc_catalog::command(target)
        .and_then(|entry| {
            Some(About::Command {
                title: nc_catalog::message(entry.title_key, locale)?.to_owned(),
                line: nc_catalog::message(entry.description_key, locale)?.to_owned(),
            })
        })
        .unwrap_or_else(|| About::Said(target.to_owned()))
}

/// What one seat's pointer hovers or its keyboard selection is on, as a row
/// of the info line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hover {
    /// The seat's name in the window's locale — `Seat 2`, `Posto 2` — where
    /// the state holds more than one seat.
    pub seat: Option<String>,
    /// Which of its hands: the pointer, or the keyboard.
    pub by: By,
    /// What it is on.
    pub about: About,
}

/// The info line (§12.6).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    /// Whether it is expanded.
    pub expanded: bool,
    /// The notice said on it, which is announced: the message `info.say`
    /// set. It takes the line from the hovers while the line is one line,
    /// and comes first once it is expanded.
    pub notice: Option<String>,
    /// What seats are on, a row each — never announced: the first seat's
    /// latest while the line is one line, every seat's both hands expanded.
    pub rows: Vec<Hover>,
    /// `info.expand`'s display name, the chevron's while the line is one
    /// line.
    pub expand: String,
    /// `info.collapse`'s display name, the chevron's while it is expanded.
    pub collapse: String,
    /// The line's own name, the word the catalog files its commands under.
    ///
    /// It is `info line` in English and `linha de informações` in
    /// Portuguese: the name of the box its rows scroll in while it is
    /// expanded, when that box is a stop of the keyboard.
    pub named: String,
}

/// What the footer shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The footer's name for a screen reader, in the window's locale.
    pub named: String,
    /// Whether the footer's setting hides it until it is asked for.
    pub folds: bool,
    /// Whether the state shows the footer now.
    pub shown: bool,
    /// `sidebar.show`'s display name, the modeline's first glyph's.
    pub sidebar: String,
    /// The focused page's identity, where it declares one.
    pub page: Option<Identity>,
    /// The channel's word in the window's locale, where it is not
    /// production.
    pub channel: Option<String>,
    /// The connection's word in the window's locale, which names its glyph
    /// for a screen reader: offline, the only state there is without a
    /// realm's server.
    pub connection: String,
    /// The drawer indicator, while the drawer is collapsed with something
    /// open in it.
    pub drawer: Option<Indicator>,
    /// The info line.
    pub info: Info,
    /// `prompt.set`'s display name, the prompt's.
    pub prompt: String,
    /// The name of the prompt's send control, in the window's locale: the
    /// control at its end that sends it as Enter does (§12.7).
    pub send: String,
    /// The list the prompt filters, which it names in `aria-controls`: the
    /// command list's, while the drawer shows it.
    pub controls: Option<String>,
}

/// What the window knows of itself: its locale and its channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context {
    /// The locale it draws in.
    pub locale: Locale,
    /// The channel of the install it is the interface of.
    pub channel: Channel,
}

/// The target `seat`'s hand that moved last is on, or the other's where that
/// one is on nothing.
fn latest(seat: &Seat) -> Option<(By, &str)> {
    let pointer = seat.hover.as_deref().map(|target| (By::Pointer, target));
    let keyboard = seat
        .selection
        .as_deref()
        .map(|target| (By::Keyboard, target));
    match seat.latest {
        By::Pointer => pointer.or(keyboard),
        By::Keyboard => keyboard.or(pointer),
    }
}

/// The info line's hovers: while it is one line, the first seat's latest
/// hover, which the notice puts away while there is one; expanded, every
/// seat's hovers, the pointer's before the keyboard's.
fn rows(shell: &Shell, locale: Locale) -> Vec<Hover> {
    let several = shell.seats.len() > 1;
    let hover = |number: u64, by: By, target: &str| Hover {
        seat: several.then(|| {
            crate::text::said_with(
                Worded::SeatNumbered,
                locale,
                &[("seat", &number.to_string())],
            )
        }),
        by,
        about: about(target, locale),
    };
    let mut rows = Vec::new();
    if shell.expanded {
        for (number, seat) in &shell.seats {
            for (by, target) in [(By::Pointer, &seat.hover), (By::Keyboard, &seat.selection)] {
                if let Some(target) = target {
                    rows.push(hover(*number, by, target));
                }
            }
        }
    } else if let Some((number, (by, target))) = shell
        .seats
        .iter()
        .find_map(|(number, seat)| latest(seat).map(|latest| (*number, latest)))
    {
        rows.push(hover(number, by, target));
    }
    rows
}

/// What the footer shows of `shell` — nothing of it before the daemon has
/// answered — in the window `context` describes.
#[must_use]
pub fn view(shell: Option<&Shell>, context: Context) -> View {
    let locale = context.locale;
    let drawer = shell
        .filter(|shell| shell.drawer.collapsed && !shell.drawer.pages.is_empty())
        .map(|shell| Indicator {
            count: shell.drawer.pages.len(),
            label: title_of(Action::ExpandDrawer.command(), locale),
        });
    View {
        named: crate::text::said(Worded::PartFooter, locale),
        folds: shell.is_some_and(|shell| shell.settings.footer == Visibility::Hidden),
        shown: shell.is_none_or(|shell| shell.footer),
        sidebar: title_of(Action::ShowSidebar.command(), locale),
        page: None,
        channel: match context.channel {
            Channel::Production => None,
            Channel::Staging => Some(crate::text::said(Worded::ChannelStaging, locale)),
            Channel::Development(_) => Some(crate::text::said(Worded::ChannelDevelopment, locale)),
        },
        connection: crate::text::said(Worded::ConnectionOffline, locale),
        drawer,
        info: Info {
            expanded: shell.is_some_and(|shell| shell.expanded),
            notice: shell.and_then(|shell| shell.message.clone()),
            rows: shell.map(|shell| rows(shell, locale)).unwrap_or_default(),
            expand: title_of(Action::ExpandInfo.command(), locale),
            collapse: title_of(Action::CollapseInfo.command(), locale),
            named: crate::text::said(Worded::PartInfoLine, locale),
        },
        prompt: title_of("prompt.set", locale),
        send: crate::text::said(Worded::PromptSend, locale),
        controls: None,
    }
}

/// The footer's markup for `view`: the `<footer>` element, whole.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        TheFooter { view: view.clone() }
    })
}

/// The glyph that tells a pointer's hover from a keyboard's selection.
const fn glyph_of(by: By) -> IconDrawing {
    match by {
        By::Pointer => IconDrawing::MOUSE_POINTER_2,
        By::Keyboard => IconDrawing::KEYBOARD,
    }
}

/// The footer, edge to edge at the bottom of the window: a corner at each
/// end and its three lines between them, top to bottom (`NOCTUA.md §12.3`).
#[component]
pub fn TheFooter(view: View) -> Element {
    let View {
        named,
        folds,
        shown,
        sidebar,
        page,
        channel,
        connection,
        drawer,
        info,
        prompt,
        send,
        controls,
    } = view;
    rsx! {
        Footer {
            class: "overflow-hidden",
            label: named,
            visibility: if folds { FooterVisibility::Auto } else { FooterVisibility::Always },
            shown,
            FooterCorner { side: FooterCornerSide::Start }
            FooterLine { kind: FooterLineKind::Modeline,
                Button {
                    variant: ButtonVariant::Transparent,
                    tone: ButtonTone::Neutral,
                    size: ButtonSize::Small,
                    hide_label: true,
                    icon: IconDrawing::PANEL_LEFT,
                    label: sidebar,
                    action: Action::ShowSidebar.command(),
                }
                if let Some(page) = page {
                    Icon { icon: page.glyph, size: IconSize::Small }
                    Text { size: TextSize::Caption, class: "truncate", "{page.title}" }
                }
                div { class: "flex-1" }
                if let Some(channel) = channel {
                    Text { size: TextSize::Caption, tone: TextTone::Muted, "{channel}" }
                }
                Icon { icon: IconDrawing::CLOUD_OFF, size: IconSize::Small, label: connection }
                if let Some(drawer) = drawer {
                    Button {
                        variant: ButtonVariant::Transparent,
                        tone: ButtonTone::Neutral,
                        size: ButtonSize::Small,
                        hide_label: true,
                        icon: IconDrawing::PANEL_BOTTOM_OPEN,
                        label: drawer.label,
                        action: Action::ExpandDrawer.command(),
                    }
                    Text { size: TextSize::Caption, numeric: true, "{drawer.count}" }
                }
            }
            InfoLine { info }
            FooterLine { kind: FooterLineKind::Prompt,
                Prompt { name: PROMPT, label: prompt, send_label: send, controls }
            }
            FooterCorner { side: FooterCornerSide::End }
        }
    }
}

/// The info line: its glyph first, then a row for each of what it shows,
/// and the chevron that expands it and collapses it again (§12.6).
///
/// **The notice is the design system's `FooterLine` notice, and it alone is
/// announced**: the line is `live`, so its notice part is a polite
/// `role="status"` on the page while it is empty, and a notice written into
/// it later is read out; the hovers are the line's content, outside it. The
/// line draws the info glyph before the notice, so the content opens with its
/// own only while no notice is said — one line tall, the notice puts the
/// content away until it is gone, and expanded it comes first, the hovers
/// under it.
///
/// **Expanded, the box its rows scroll in is a stop of the keyboard**, a
/// region named by the line's own name: a window with less room than the
/// line holds scrolls the rest inside it (§12.19), and the system's webview
/// gives a box that scrolls no stop of its own, so without one a person on
/// the keyboard alone would see the first rows and never the others. One
/// line tall it holds one row, cut at its end, and is no stop: the chevron
/// is the way to the rest, and where the line collapses under a keyboard on
/// the box, the page puts the keyboard on the chevron ([`crate::page::SCRIPT`]).
#[component]
fn InfoLine(info: Info) -> Element {
    let Info {
        expanded,
        notice,
        rows,
        expand,
        collapse,
        named,
    } = info;
    let glyph = notice.is_none();
    let action = if expanded {
        Action::CollapseInfo
    } else {
        Action::ExpandInfo
    };
    let (stop, role, label) = if expanded {
        (Some("0"), Some("region"), Some(named))
    } else {
        (None, None, None)
    };
    let first = rows.first().cloned();
    let rest = rows.into_iter().skip(1);
    rsx! {
        FooterLine {
            kind: FooterLineKind::Info,
            class: "shrink",
            expandable: true,
            expanded,
            expand_label: expand,
            collapse_label: collapse,
            action: action.command(),
            live: true,
            notice,
            div {
                class: "max-h-full flex-1 overflow-x-hidden overflow-y-auto",
                tabindex: stop,
                role,
                "aria-label": label,
                if glyph || first.is_some() {
                    InfoRow { expanded,
                        if glyph {
                            Icon { icon: IconDrawing::INFO, size: IconSize::Small }
                        }
                        if let Some(row) = first {
                            Said { row }
                        }
                    }
                }
                for row in rest {
                    InfoRow { expanded,
                        Said { row }
                    }
                }
            }
        }
    }
}

/// One row of the info line: its parts in a row, set apart by the design
/// system's own step of space. One line tall, the row keeps to its line and
/// what does not fit is cut at its end, as the design system's line cuts it;
/// expanded, a part with no room left goes under the one before it.
#[component]
fn InfoRow(expanded: bool, children: Element) -> Element {
    // A class is a literal where it is written (`cargo xtask build --sheet`).
    if expanded {
        rsx! {
            div { class: "flex flex-wrap items-center gap-x-1", {children} }
        }
    } else {
        rsx! {
            div { class: "flex items-center gap-x-1", {children} }
        }
    }
}

/// One hover of the info line, as it is drawn: its seat's name where there
/// are several, its hand's glyph, and what it is on, each a part of its row
/// ([`InfoRow`]).
#[component]
fn Said(row: Hover) -> Element {
    let Hover { seat, by, about } = row;
    rsx! {
        if let Some(seat) = seat {
            Text { size: TextSize::Caption, tone: TextTone::Muted, numeric: true, "{seat}" }
        }
        Icon { icon: glyph_of(by), size: IconSize::Small }
        match about {
            About::Command { title, line } => rsx! {
                Text { size: TextSize::Caption, weight: TextWeight::Medium, "{title}" }
                Text { size: TextSize::Caption, tone: TextTone::Muted, "{line}" }
            },
            About::Said(target) => rsx! {
                Text { size: TextSize::Caption, "{target}" }
            },
        }
    }
}

/// `text` cut to at most `bytes` bytes, at the last character boundary that
/// fits.
#[must_use]
pub fn within(text: &str, bytes: usize) -> &str {
    if text.len() <= bytes {
        return text;
    }
    let mut end = bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// The most a draft holds: the kernel's `shell_text_bytes`, which
/// `prompt.set` is held to.
fn draft_bound() -> usize {
    usize::try_from(nc_catalog::KERNEL.shell_text_bytes).unwrap_or(usize::MAX)
}

/// The most drafts this window remembers having said that the daemon's
/// state has not shown yet; past it the oldest is forgotten.
const UNSHOWN_MAX: usize = 64;

/// What the page's prompt holds, and the drafts this window said that the
/// daemon's state has not shown yet.
///
/// **The daemon's state lags what is typed**: a state answered while a note
/// was on its way holds an older draft, and a state another change moved
/// holds the draft it held. So a draft the state holds is written into the
/// page only when it changed since the state last said one, and is not one of
/// the drafts this window said — its own, older than what the page holds —
/// nor what the page holds already.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Typed {
    /// What the page's prompt holds.
    held: String,
    /// The draft the daemon's state held when it last said one.
    stated: String,
    /// The drafts this window said, oldest first, that the state has not
    /// shown.
    unshown: Vec<String>,
}

impl Typed {
    /// The page's prompt holds `text`, which the person typed: what this
    /// window says — `text`, cut to the bound `prompt.set` is held to — and
    /// what the page is to be written with, where that is less than it holds.
    pub fn typed(&mut self, text: &str) -> (String, Option<String>) {
        let said = within(text, draft_bound()).to_owned();
        if self.unshown.len() >= UNSHOWN_MAX {
            self.unshown.remove(0);
        }
        self.unshown.push(said.clone());
        self.held.clone_from(&said);
        let cut = (said.len() < text.len()).then(|| said.clone());
        (said, cut)
    }

    /// The daemon's state holds `draft`: what the page's prompt is to be
    /// written with, if anything.
    pub fn stated(&mut self, draft: &str) -> Option<String> {
        if draft == self.stated {
            return None;
        }
        draft.clone_into(&mut self.stated);
        if let Some(at) = self.unshown.iter().position(|said| said == draft) {
            self.unshown.drain(..=at);
            return None;
        }
        if draft == self.held {
            return None;
        }
        draft.clone_into(&mut self.held);
        self.unshown.clear();
        Some(draft.to_owned())
    }
}

/// `text` written as a script's string literal: JSON's, which a script reads
/// as the same text.
fn literal(text: &str) -> String {
    Value::text(text).to_canonical()
}

/// The script that brings the page's footer to `markup`.
#[must_use]
pub fn draw(markup: &str) -> String {
    format!("window.noctua.draw({});", literal(markup))
}

/// The script that writes `draft` into the page's prompt.
#[must_use]
pub fn draft(draft: &str) -> String {
    format!("window.noctua.draft({});", literal(draft))
}

/// What the page holds of the footer, and the scripts that bring it to what
/// the state shows: nothing is sent before the document has loaded, and
/// once it has, a footer only when its markup changed, and a draft only when
/// [`Typed`] says to write it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drawing {
    /// Whether the document said it loaded.
    loaded: bool,
    /// The footer's markup the page holds.
    drawn: String,
    /// The footer's markup the state shows.
    wanted: String,
    /// The drawer's markup the page holds.
    drawer_drawn: String,
    /// The drawer's markup the state shows.
    drawer_wanted: String,
    /// The sidebar's markup the page holds.
    sidebar_drawn: String,
    /// The sidebar's markup the state shows.
    sidebar_wanted: String,
    /// The workspace area's markup the page holds.
    workspace_drawn: String,
    /// The workspace area's markup the state shows.
    workspace_wanted: String,
    /// The markup the page holds of what stands over the interface.
    over_drawn: String,
    /// The markup of what stands over the interface now.
    over_wanted: String,
    /// A draft to write into the page once it has loaded.
    waiting: Option<String>,
    /// What the page's prompt holds.
    typed: Typed,
    /// The seats the page was last told ([`crate::seat::script`]).
    seats_drawn: String,
    /// The seats the state holds, as the page is told them.
    seats_wanted: String,
    /// How far each page drawn is scrolled, as the page was last told
    /// (`crate::host::scrolls_told`).
    scrolls_drawn: String,
    /// How far each page drawn is scrolled, as the state holds it, as the
    /// page is told.
    scrolls_wanted: String,
}

impl Drawing {
    /// The page as its document is built: its footer `markup`, and no seat
    /// written on it.
    #[must_use]
    pub fn new(markup: String) -> Self {
        let drawer = crate::drawer::markup(&crate::drawer::View::hidden());
        let sidebar = crate::sidebar::markup(&crate::sidebar::View::hidden());
        let over = crate::over::markup(&crate::over::View::default());
        let workspace = crate::surface::workspace_markup(None, None, None);
        Self {
            workspace_drawn: workspace.clone(),
            workspace_wanted: workspace,
            over_drawn: over.clone(),
            over_wanted: over,
            loaded: false,
            drawn: markup.clone(),
            wanted: markup,
            drawer_drawn: drawer.clone(),
            drawer_wanted: drawer,
            sidebar_drawn: sidebar.clone(),
            sidebar_wanted: sidebar,
            waiting: None,
            typed: Typed::default(),
            seats_drawn: crate::seat::NONE.to_owned(),
            seats_wanted: crate::seat::NONE.to_owned(),
            scrolls_drawn: String::new(),
            scrolls_wanted: String::new(),
        }
    }

    /// How far each page drawn is scrolled, told to the page as `script`
    /// (`crate::host::scrolls_told`): the script, once the document has
    /// loaded, when it differs from what the page was last told — **or when
    /// a part of the page was just `redrawn`**, since a draw may have given a
    /// box another page, or a page more to scroll than it held when it was
    /// told, where the page's script then scrolls it; nothing otherwise.
    pub fn scrolls(&mut self, script: String, redrawn: bool) -> Vec<String> {
        self.scrolls_wanted = script;
        if !self.loaded
            || self.scrolls_wanted.is_empty()
            || (self.scrolls_wanted == self.scrolls_drawn && !redrawn)
        {
            return Vec::new();
        }
        self.scrolls_drawn.clone_from(&self.scrolls_wanted);
        vec![self.scrolls_drawn.clone()]
    }

    /// The state's seats, told to the page as `script`: the script, once the
    /// document has loaded, when it differs from what the page was last told
    /// — or when a part of the page was just `redrawn` and some seat is on
    /// it, since a draw that replaced an element dropped what was written on
    /// it; nothing otherwise.
    pub fn seats(&mut self, script: String, redrawn: bool) -> Vec<String> {
        let again = redrawn && script != crate::seat::NONE;
        self.seats_wanted = script;
        if !self.loaded || (self.seats_wanted == self.seats_drawn && !again) {
            return Vec::new();
        }
        self.seats_drawn.clone_from(&self.seats_wanted);
        vec![self.seats_drawn.clone()]
    }

    /// A digest of what the page holds of the footer, the drawer, the sidebar
    /// and the workspace area: their markup, each ended by a zero byte, under
    /// 64-bit FNV-1a — equal for two windows exactly when, short of a
    /// collision, they draw the same.
    #[must_use]
    pub fn digest(&self) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for part in [
            &self.drawn,
            &self.drawer_drawn,
            &self.sidebar_drawn,
            &self.workspace_drawn,
        ] {
            for byte in part.bytes().chain(core::iter::once(0)) {
                hash ^= u64::from(byte);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
        hash
    }

    /// The footer's markup, and the scripts that bring the page to it.
    fn brought(&mut self) -> Vec<String> {
        let mut scripts = Vec::new();
        if !self.loaded {
            return scripts;
        }
        if self.wanted != self.drawn {
            self.drawn.clone_from(&self.wanted);
            scripts.push(draw(&self.drawn));
        }
        if self.drawer_wanted != self.drawer_drawn {
            self.drawer_drawn.clone_from(&self.drawer_wanted);
            scripts.push(draw(&self.drawer_drawn));
        }
        if self.sidebar_wanted != self.sidebar_drawn {
            self.sidebar_drawn.clone_from(&self.sidebar_wanted);
            scripts.push(draw(&self.sidebar_drawn));
        }
        if self.workspace_wanted != self.workspace_drawn {
            self.workspace_drawn.clone_from(&self.workspace_wanted);
            scripts.push(draw(&self.workspace_drawn));
        }
        if self.over_wanted != self.over_drawn {
            self.over_drawn.clone_from(&self.over_wanted);
            scripts.push(draw(&self.over_drawn));
        }
        if let Some(waiting) = self.waiting.take() {
            scripts.push(draft(&waiting));
        }
        scripts
    }

    /// What stands over the interface is `markup` — the question asked and
    /// the alert line (`crate::over`): the scripts that bring the page to it,
    /// once its document has loaded.
    pub fn over(&mut self, markup: String) -> Vec<String> {
        self.over_wanted = markup;
        self.brought()
    }

    /// The document said it loaded: the scripts that bring it to what the
    /// state shows, its seats and how far its pages are scrolled last.
    pub fn loaded(&mut self) -> Vec<String> {
        self.loaded = true;
        let mut scripts = self.brought();
        let redrawn = !scripts.is_empty();
        scripts.extend(self.seats(self.seats_wanted.clone(), redrawn));
        scripts.extend(self.scrolls(self.scrolls_wanted.clone(), true));
        scripts
    }

    /// The state shows the footer `markup` and the prompt's `draft`: the
    /// scripts that bring the page to them.
    pub fn shows(&mut self, markup: String, draft: &str) -> Vec<String> {
        self.wanted = markup;
        if let Some(written) = self.typed.stated(draft) {
            self.waiting = Some(written);
        }
        self.brought()
    }

    /// The state shows the drawer `drawer`, the sidebar `sidebar`, the
    /// workspace area `workspace` and, where the window holds a state, the
    /// footer and the prompt's draft `footer`: the scripts that bring the page
    /// to all of them at once — **the footer's first**, so a list the drawer
    /// draws finds the prompt that names it in `aria-controls` already naming
    /// it, and the design system's script points the prompt at the list's
    /// active option as it enhances the list.
    pub fn parts(
        &mut self,
        footer: Option<(String, &str)>,
        drawer: String,
        (sidebar, workspace): (String, String),
    ) -> Vec<String> {
        if let Some((markup, draft)) = footer {
            self.wanted = markup;
            if let Some(written) = self.typed.stated(draft) {
                self.waiting = Some(written);
            }
        }
        self.drawer_wanted = drawer;
        self.sidebar_wanted = sidebar;
        self.workspace_wanted = workspace;
        self.brought()
    }

    /// The window wrote `text` into the prompt — a parameter or a value
    /// completed: the draft this window says, as if typed, and the scripts
    /// that write it into the page.
    pub fn written(&mut self, text: &str) -> (String, Vec<String>) {
        let (said, _) = self.typed.typed(text);
        self.waiting = Some(said.clone());
        (said, self.brought())
    }

    /// The person typed `text` into the page's prompt: the draft this window
    /// says, and the scripts that bring the page to it.
    pub fn typed(&mut self, text: &str) -> (String, Vec<String>) {
        let (said, cut) = self.typed.typed(text);
        if cut.is_some() {
            self.waiting = cut;
        }
        (said, self.brought())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use nc_catalog::Locale;
    use nc_channel::Channel;

    use super::{
        About, Action, Context, Drawing, Hover, Identity, Info, Typed, View, about, draft, draw,
        markup, title_of, view, within,
    };
    use crate::mirror::{By, Drawer, Place, Seat, Shell};

    /// How a row of the info line opens while the line is one line tall: its
    /// parts set apart by the design system's own step of space.
    const ROW: &str = "<div class=\"flex items-center gap-x-1\">";

    /// How a row of the info line opens once the line is expanded: a part
    /// with no room left goes under the one before it.
    const ROWS: &str = "<div class=\"flex flex-wrap items-center gap-x-1\">";

    /// The first run's state as the footer reads it: the drawer and the
    /// sidebar empty, the footer shown and nothing said.
    fn first_run() -> Shell {
        Shell {
            windows: Vec::new(),
            pages: BTreeMap::new(),
            drawer: Drawer {
                pages: Vec::new(),
                focused: None,
                collapsed: false,
                toward: Place::Workspace,
                flipped: false,
                share: 33,
            },
            sidebar: false,
            footer: true,
            expanded: false,
            message: None,
            draft: String::new(),
            asking: None,
            seats: BTreeMap::new(),
            settings: crate::mirror::Settings::default(),
            next: 2,
        }
    }

    /// A seat, its hands on `hover` and `selection`, the `latest` the one
    /// that moved last.
    fn seat(latest: By, hover: Option<&str>, selection: Option<&str>) -> Seat {
        Seat {
            latest,
            focus: None,
            hover: hover.map(str::to_owned),
            selection: selection.map(str::to_owned),
            drag: None,
        }
    }

    /// A development checkout's channel.
    fn development() -> Channel {
        Channel::Development(nc_channel::Checkout::parse("0123abcd").expect("a checkout"))
    }

    /// A window drawing in `locale`, of the production channel.
    fn production(locale: Locale) -> Context {
        Context {
            locale,
            channel: Channel::Production,
        }
    }

    /// What lies between `open` and the `close` that ends the element `open`
    /// begins, the first time it does, counting elements of its own name
    /// opened inside it.
    fn element<'a>(written: &'a str, open: &str) -> &'a str {
        let start = written
            .find(open)
            .unwrap_or_else(|| panic!("no `{open}` in {written}"));
        let name: String = open
            .trim_start_matches('<')
            .chars()
            .take_while(char::is_ascii_alphanumeric)
            .collect();
        let (opening, closing) = (format!("<{name}"), format!("</{name}>"));
        let mut depth = 0_usize;
        let mut at = start;
        loop {
            let next_open = written[at + 1..].find(&opening).map(|found| found + at + 1);
            let next_close = written[at..].find(&closing).map_or_else(
                || panic!("`{open}` is never closed in {written}"),
                |found| found + at,
            );
            match next_open {
                Some(opened) if opened < next_close => {
                    depth += 1;
                    at = opened;
                }
                _ => {
                    if depth == 0 {
                        return &written[start..next_close + closing.len()];
                    }
                    depth -= 1;
                    at = next_close + 1;
                }
            }
        }
    }

    /// The line of `kind` in `written`.
    fn line<'a>(written: &'a str, kind: &str) -> &'a str {
        let kind = format!("\" data-nd-kind=\"{kind}\"");
        let at = written
            .find(&kind)
            .unwrap_or_else(|| panic!("no line {kind} in {written}"));
        let start = written[..at]
            .rfind("<div class=\"nd-footer-line")
            .unwrap_or_else(|| panic!("the line {kind} is no footer line: {written}"));
        element(&written[start..], "<div class=\"nd-footer-line")
    }

    /// The value of every `name="…"` in `written`, in order.
    fn values<'a>(written: &'a str, name: &str) -> Vec<&'a str> {
        written
            .split(&format!(" {name}=\""))
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(value, _)| value))
            .collect()
    }

    /// Every glyph `written` draws, by the design system's name for it.
    fn glyphs(written: &str) -> Vec<&str> {
        values(written, "data-nd-icon")
    }

    /// The footer `shell` shows in `context`, as markup.
    fn drawn(shell: &Shell, context: Context) -> String {
        markup(&view(Some(shell), context))
    }

    // -- §12.3 the footer ---------------------------------------------------

    /// Three lines, top to bottom — the modeline, the info line and the
    /// prompt line — between a corner at each end, in one footer named for a
    /// screen reader.
    #[test]
    fn the_footer_is_three_lines_between_two_corners() {
        for shell in [None, Some(&first_run())] {
            let written = markup(&view(shell, production(Locale::En)));
            assert!(written.starts_with("<footer"), "{written}");
            assert_eq!(written.matches("<footer").count(), 1, "{written}");
            assert_eq!(
                values(&written, "data-nd-kind"),
                ["modeline", "info", "prompt"],
                "{written}"
            );
            assert_eq!(
                values(&written, "data-nd-side"),
                ["start", "end"],
                "{written}"
            );
            let first_corner = written.find("data-nd-side=\"start\"").expect("a corner");
            let first_line = written.find("data-nd-kind=\"modeline\"").expect("a line");
            let last_line = written.find("data-nd-kind=\"prompt\"").expect("a line");
            let last_corner = written.find("data-nd-side=\"end\"").expect("a corner");
            assert!(
                first_corner < first_line && last_line < last_corner,
                "{written}"
            );
            assert!(
                written.contains("role=\"group\"")
                    && written.contains(&format!(
                        "aria-label=\"{}\"",
                        crate::text::said(nc_catalog::interface::Text::PartFooter, Locale::En)
                    )),
                "{written}"
            );
        }
    }

    /// The corners do nothing yet: each is empty.
    #[test]
    fn the_corners_do_nothing_yet() {
        let written = drawn(&first_run(), production(Locale::En));
        for side in ["start", "end"] {
            let corner = element(
                &written,
                &format!("<div class=\"nd-footer-corner\" data-nd-side=\"{side}\""),
            );
            assert!(corner.ends_with("></div>"), "{corner}");
            assert_eq!(corner.matches('<').count(), 2, "{corner}");
        }
    }

    /// The footer's visibility is its setting's: always shown until a
    /// person hides it, then the design system's folding footer — and the
    /// state's own "shown now" is written on it either way.
    #[test]
    fn the_footers_visibility_is_its_settings() {
        let mut shell = first_run();
        for (setting, visibility) in [
            (crate::mirror::Visibility::Always, "always"),
            (crate::mirror::Visibility::Hidden, "auto"),
        ] {
            shell.settings.footer = setting;
            for shown in [true, false] {
                shell.footer = shown;
                let written = drawn(&shell, production(Locale::En));
                assert_eq!(values(&written, "data-nd-visibility"), [visibility]);
                assert_eq!(
                    values(&written, "data-nd-shown"),
                    [if shown { "true" } else { "false" }]
                );
            }
        }
        let before = markup(&view(None, production(Locale::En)));
        assert_eq!(values(&before, "data-nd-shown"), ["true"], "{before}");
    }

    /// Every glyph the footer draws is a design-system `Icon`, and nothing in
    /// it is given a colour, a size or a border of the window's own: no
    /// inline style, and no class but the design system's and the layout
    /// utilities the sheet holds.
    #[test]
    fn every_glyph_is_an_icon_and_every_shade_a_token() {
        let mut shell = everything();
        shell.expanded = true;
        let written = drawn(&shell, production(Locale::PtBR));
        assert!(written.matches("<svg").count() >= 6, "{written}");
        assert_eq!(
            written.matches("<svg").count(),
            written.matches("<svg class=\"nd-icon-glyph").count(),
            "{written}"
        );
        assert_eq!(written.matches("<svg").count(), glyphs(&written).len());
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

    // -- §12.5 the modeline -------------------------------------------------

    /// A state holding everything the footer shows: a message, the drawer
    /// collapsed with two pages, and two seats on something.
    fn everything() -> Shell {
        let mut shell = first_run();
        shell.message = Some("Saved.".to_owned());
        shell.drawer.collapsed = true;
        shell.drawer.pages = vec![3, 4];
        shell.seats.insert(
            1,
            seat(By::Keyboard, Some("drawer.expand"), Some("info.expand")),
        );
        shell
            .seats
            .insert(2, seat(By::Pointer, Some("an item"), None));
        shell
    }

    /// The modeline opens with the glyph that opens the sidebar — a control
    /// that runs `sidebar.show`, named by its display name in the window's
    /// locale — before anything the state holds, and with nothing held.
    #[test]
    fn the_modeline_opens_with_the_sidebars_glyph() {
        for locale in Locale::ALL {
            for shell in [None, Some(everything())] {
                let written = markup(&view(shell.as_ref(), production(*locale)));
                let modeline = line(&written, "modeline");
                let content = modeline
                    .split_once("<div class=\"nd-footer-line-content\">")
                    .map(|(_, content)| content)
                    .expect("its content");
                assert!(content.starts_with("<button"), "{content}");
                let first = element(content, "<button");
                assert_eq!(values(first, "data-nd-action"), ["sidebar.show"]);
                assert_eq!(values(first, "data-nd-icon"), ["panel-left"]);
                assert_eq!(
                    values(first, "aria-label"),
                    [title_of("sidebar.show", *locale).as_str()]
                );
            }
        }
        assert_eq!(title_of("sidebar.show", Locale::En), "Show the sidebar");
        assert_eq!(
            title_of("sidebar.show", Locale::PtBR),
            "Mostrar a barra lateral"
        );
    }

    /// The focused page follows the sidebar's glyph, its glyph and its title
    /// as it declares them, before anything at the line's end; a page that
    /// declares nothing draws nothing there.
    #[test]
    fn the_focused_page_follows_the_sidebars_glyph() {
        let mut declared = view(Some(&everything()), production(Locale::En));
        assert_eq!(declared.page, None, "no page declares an identity yet");
        let without = markup(&declared);
        declared.page = Some(Identity {
            glyph: noctua_design::IconDrawing::SETTINGS,
            title: "Footer & <prompt>".to_owned(),
        });
        let written = markup(&declared);
        let modeline = line(&written, "modeline");
        assert_eq!(
            glyphs(modeline),
            ["panel-left", "settings", "cloud-off", "panel-bottom-open"]
        );
        let title = modeline
            .find("Footer &#38; &#60;prompt&#62;")
            .expect("its title, escaped");
        let glyph = modeline
            .find("data-nd-icon=\"settings\"")
            .expect("its glyph");
        let spacer = modeline
            .find("<div class=\"flex-1\"")
            .expect("the line's middle");
        assert!(glyph < title && title < spacer, "{modeline}");
        assert_eq!(
            glyphs(line(&without, "modeline")),
            ["panel-left", "cloud-off", "panel-bottom-open"]
        );
    }

    /// The line's end, in order: no realm and no person, since none exists;
    /// the channel's word where it is not production; the connection state,
    /// offline, a glyph a screen reader is told as the connection's word in
    /// the window's locale; and the drawer indicator last, a glyph and the
    /// number of pages open in the collapsed drawer, the control
    /// `drawer.expand`.
    #[test]
    fn the_modelines_end_is_the_channel_the_connection_and_the_drawer() {
        let shell = everything();
        for (channel, locale, word, offline) in [
            (Channel::Production, Locale::En, None, "Offline"),
            (Channel::Staging, Locale::En, Some("Staging"), "Offline"),
            (development(), Locale::En, Some("Development"), "Offline"),
            (
                Channel::Staging,
                Locale::PtBR,
                Some("Homologação"),
                "Sem conexão",
            ),
            (
                development(),
                Locale::PtBR,
                Some("Desenvolvimento"),
                "Sem conexão",
            ),
        ] {
            let written = drawn(&shell, Context { locale, channel });
            let modeline = line(&written, "modeline");
            let end = modeline
                .split_once("<div class=\"flex-1\"></div>")
                .map(|(_, end)| end)
                .expect("the line's end");
            let connection = end.find("data-nd-icon=\"cloud-off\"").expect("offline");
            let drawer = end
                .find("data-nd-action=\"drawer.expand\"")
                .expect("the drawer");
            let count = end.find(">2</span>").expect("its count");
            assert!(connection < drawer && drawer < count, "{end}");
            assert_eq!(glyphs(end), ["cloud-off", "panel-bottom-open"], "{end}");
            assert_eq!(
                end.matches("<span").count(),
                1 + usize::from(word.is_some()),
                "the count, and the channel where it is not production: {end}"
            );
            match word {
                None => assert!(!end.contains("Staging") && !end.contains("Development")),
                Some(word) => {
                    let at = end.find(&format!(">{word}</span>")).expect("the channel");
                    assert!(at < connection, "{end}");
                }
            }
            assert_eq!(
                values(end, "aria-label"),
                [offline, title_of("drawer.expand", locale).as_str()]
            );
            let glyph = element(&end[..drawer], "<svg");
            assert_eq!(values(glyph, "role"), ["img"], "{glyph}");
            assert!(!glyph.contains("aria-hidden"), "{glyph}");
            assert!(end.trim_end().ends_with("</span></div></div>"), "{end}");
        }
    }

    /// The drawer indicator is shown only while the drawer is collapsed with
    /// something open in it.
    #[test]
    fn the_drawer_indicator_shows_only_while_the_drawer_is_collapsed_with_pages() {
        for (collapsed, pages, shown) in [
            (true, vec![3], true),
            (true, vec![], false),
            (false, vec![3, 4], false),
            (false, vec![], false),
        ] {
            let mut shell = first_run();
            shell.drawer.collapsed = collapsed;
            shell.drawer.pages.clone_from(&pages);
            let built = view(Some(&shell), production(Locale::En));
            assert_eq!(
                built.drawer.as_ref().map(|indicator| indicator.count),
                shown.then_some(pages.len()),
                "{collapsed} {pages:?}"
            );
            let written = markup(&built);
            assert_eq!(
                written.contains("data-nd-action=\"drawer.expand\""),
                shown,
                "{collapsed} {pages:?}"
            );
        }
        assert_eq!(view(None, production(Locale::En)).drawer, None);
    }

    // -- §12.6 the info line ------------------------------------------------

    /// The info line always opens with the info glyph: with nothing to say,
    /// with a notice, and with a hover — the notice's, which the line draws
    /// before it, or the content's own where no notice is said.
    #[test]
    fn the_info_line_opens_with_the_info_glyph() {
        let mut said = first_run();
        said.message = Some("Saved.".to_owned());
        let mut hovered = first_run();
        hovered.seats.insert(1, seat(By::Pointer, Some("x"), None));
        let mut both = said.clone();
        both.seats.insert(1, seat(By::Pointer, Some("x"), None));
        for shell in [
            None,
            Some(first_run()),
            Some(said),
            Some(hovered),
            Some(both),
        ] {
            let noticed = shell.as_ref().is_some_and(|shell| shell.message.is_some());
            let written = markup(&view(shell.as_ref(), production(Locale::En)));
            let info = line(&written, "info");
            assert_eq!(glyphs(info).first(), Some(&"info"), "{info}");
            let content = info
                .split_once("<div class=\"nd-footer-line-content\">")
                .map(|(_, content)| content)
                .expect("the line's content");
            assert_eq!(
                glyphs(content).first() == Some(&"info"),
                !noticed,
                "the content opens with the info glyph where no notice is said: {info}"
            );
            if !noticed {
                assert!(
                    content.starts_with(
                        "<div class=\"max-h-full flex-1 overflow-x-hidden overflow-y-auto\"><div class=\"flex items-center gap-x-1\"><svg"
                    ),
                    "{content}"
                );
            }
        }
    }

    /// Only a notice is announced (§12.6): the message said on the line is
    /// the design system's notice, in a polite live region that is on the page
    /// while it is empty, so a notice written later is read out; what a seat
    /// is on is the line's content, which no live region holds, so a hover is
    /// never read out as it changes.
    #[test]
    fn a_notice_is_announced_and_a_hover_never_is() {
        const STATUS: &str = "<div class=\"nd-footer-line-notice\" role=\"status\">";
        let mut said = everything();
        said.expanded = false;
        let mut hovered = everything();
        hovered.message = None;
        for (shell, notice) in [
            (said.clone(), Some("Saved.")),
            (hovered, None),
            (first_run(), None),
        ] {
            for expanded in [false, true] {
                let mut shell = shell.clone();
                shell.expanded = expanded;
                let built = view(Some(&shell), production(Locale::En));
                assert_eq!(built.info.notice.as_deref(), notice);
                let written = markup(&built);
                let info = line(&written, "info");
                assert_eq!(info.matches("role=\"status\"").count(), 1, "{info}");
                assert!(!info.contains("aria-live"), "{info}");
                let (_, status) = info.split_once(STATUS).expect("the line's notice, live");
                let (status, content) = status
                    .split_once("<div class=\"nd-footer-line-content\">")
                    .expect("the content after the notice");
                assert_eq!(
                    status.contains("Saved."),
                    notice.is_some(),
                    "the notice is said in the live region: {info}"
                );
                assert!(
                    !content.contains("Saved.") && !content.contains("role=\"status\""),
                    "the content holds no notice and no live region: {info}"
                );
                assert_eq!(
                    info.contains("data-nd-notice=\"true\""),
                    notice.is_some(),
                    "{info}"
                );
                let hands = |written: &str| {
                    glyphs(written)
                        .iter()
                        .any(|glyph| ["mouse-pointer-2", "keyboard"].contains(glyph))
                };
                assert_eq!(
                    hands(content),
                    !shell.seats.is_empty(),
                    "the hovers are the content's: {info}"
                );
                assert!(!hands(status), "{info}");
            }
        }
    }

    /// The info line takes what the window leaves the footer and scrolls
    /// what it cannot show, so the footer's lines stay inside the smallest
    /// window however much the line holds expanded (§12.19): the footer gives
    /// up what it does not fit — it hides what overflows it, so its least is
    /// nothing — the info line alone of the three gives way, and its rows are
    /// as tall as the line at most, scrolling past it.
    #[test]
    fn the_info_line_gives_way_and_scrolls_inside_the_footer() {
        let mut expanded = first_run();
        expanded.expanded = true;
        expanded.message = Some("Saved.".to_owned());
        let written = markup(&view(Some(&expanded), production(Locale::En)));
        assert!(
            written.starts_with("<footer class=\"nd-footer overflow-hidden\""),
            "{written}"
        );
        assert!(
            line(&written, "info").starts_with("<div class=\"nd-footer-line shrink\""),
            "{written}"
        );
        for kind in ["modeline", "prompt"] {
            assert!(
                line(&written, kind).starts_with("<div class=\"nd-footer-line\""),
                "the {kind} keeps its height: {written}"
            );
        }
        assert!(
            line(&written, "info").contains(
                "<div class=\"max-h-full flex-1 overflow-x-hidden overflow-y-auto\" tabindex=\"0\""
            ),
            "{written}"
        );
    }

    /// Expanded, the box the info line's rows scroll in is a stop of the keyboard.
    ///
    /// The box is then a region named by the line's own name in the window's
    /// locale, so a keyboard alone reaches every row a small window scrolls
    /// past what it shows (§12.19); one line tall it is no stop, the chevron
    /// being the way to the rest.
    #[test]
    fn the_info_line_expanded_is_a_stop_of_the_keyboard_named_by_the_line() {
        for (locale, named) in [
            (Locale::En, "Info line"),
            (Locale::PtBR, "Linha de informações"),
        ] {
            for expanded in [true, false] {
                let mut shell = first_run();
                shell.expanded = expanded;
                shell.seats.insert(1, seat(By::Pointer, Some("x"), None));
                let written = markup(&view(Some(&shell), production(locale)));
                let scroller = if expanded {
                    format!(
                        "<div class=\"max-h-full flex-1 overflow-x-hidden overflow-y-auto\" \
                         tabindex=\"0\" role=\"region\" aria-label=\"{named}\">{ROWS}<svg"
                    )
                } else {
                    "<div class=\"max-h-full flex-1 overflow-x-hidden overflow-y-auto\"><div class=\"flex items-center gap-x-1\"><svg"
                        .to_owned()
                };
                assert!(
                    line(&written, "info").contains(&scroller),
                    "{locale:?} expanded={expanded}: {written}"
                );
            }
        }
    }

    /// What the info line shows: the notice said on it — which puts any
    /// hover away while it is one line — and otherwise what a seat's pointer
    /// hovers or its keyboard selection is on, a registered command by its
    /// display name and its line in the window's locale, anything else as it
    /// was said.
    #[test]
    fn the_info_line_shows_the_message_or_what_a_seat_is_on() {
        let mut shell = first_run();
        shell.message = Some("Saved <now>.".to_owned());
        shell
            .seats
            .insert(1, seat(By::Pointer, Some("drawer.expand"), None));
        let built = view(Some(&shell), production(Locale::PtBR));
        assert_eq!(built.info.notice.as_deref(), Some("Saved <now>."));
        let written = markup(&built);
        let info = line(&written, "info");
        assert!(
            info.contains("Saved &#60;now&#62;.") && !info.contains("<now>"),
            "{info}"
        );
        assert!(
            info.contains("data-nd-notice=\"true\""),
            "the notice puts the hover away: {info}"
        );
        shell.message = None;
        for (locale, title) in [
            (Locale::En, "Expand the drawer"),
            (Locale::PtBR, "Expandir a gaveta"),
        ] {
            let built = view(Some(&shell), production(locale));
            assert_eq!(built.info.notice, None);
            let Some(hover) = built.info.rows.first() else {
                panic!("a hover: {:?}", built.info.rows);
            };
            assert_eq!(hover.about, about("drawer.expand", locale));
            let About::Command {
                title: said,
                line: described,
            } = &hover.about
            else {
                panic!("a command: {:?}", hover.about);
            };
            assert_eq!(said, title);
            let written = markup(&built);
            let info = line(&written, "info");
            assert!(
                info.contains(said.as_str()) && info.contains(described.as_str()),
                "{info}"
            );
        }
        assert_eq!(
            about("not a command", Locale::En),
            About::Said("not a command".to_owned())
        );
    }

    /// A pointer's hover and a keyboard's selection are told apart by glyph,
    /// and the line shows the hand that moved last — the other where the last
    /// is on nothing.
    #[test]
    fn the_info_line_shows_the_latest_hand_by_its_glyph() {
        for (latest, hover, selection, by, glyph) in [
            (
                By::Pointer,
                Some("a"),
                Some("b"),
                By::Pointer,
                "mouse-pointer-2",
            ),
            (By::Keyboard, Some("a"), Some("b"), By::Keyboard, "keyboard"),
            (By::Pointer, None, Some("b"), By::Keyboard, "keyboard"),
            (
                By::Keyboard,
                Some("a"),
                None,
                By::Pointer,
                "mouse-pointer-2",
            ),
        ] {
            let mut shell = first_run();
            shell.seats.insert(1, seat(latest, hover, selection));
            let built = view(Some(&shell), production(Locale::En));
            let expected = if by == By::Pointer { hover } else { selection };
            assert_eq!(
                built.info.rows,
                [Hover {
                    seat: None,
                    by,
                    about: About::Said(expected.expect("a target").to_owned()),
                }],
                "{latest:?} {hover:?} {selection:?}"
            );
            let written = markup(&built);
            assert_eq!(
                glyphs(line(&written, "info")),
                ["info", glyph, "chevron-up"]
            );
        }
        let mut idle = first_run();
        idle.seats.insert(1, seat(By::Pointer, None, None));
        idle.seats
            .insert(2, seat(By::Keyboard, None, Some("second")));
        for (locale, named) in [(Locale::En, "Seat 2"), (Locale::PtBR, "Posto 2")] {
            let built = view(Some(&idle), production(locale));
            assert_eq!(
                built.info.rows,
                [Hover {
                    seat: Some(named.to_owned()),
                    by: By::Keyboard,
                    about: About::Said("second".to_owned()),
                }],
                "the first seat on something, named in the window's locale"
            );
            let written = markup(&built);
            assert!(
                line(&written, "info").contains(&format!(">{named}</span>")),
                "{written}"
            );
        }
    }

    /// One line by default: one row at most, whatever the state holds.
    #[test]
    fn the_info_line_is_one_line_by_default() {
        let built = view(Some(&everything()), production(Locale::En));
        assert!(!built.info.expanded);
        assert_eq!(built.info.rows.len(), 1, "{:?}", built.info.rows);
        let written = markup(&built);
        let info = line(&written, "info");
        assert_eq!(info.matches(ROW).count(), 1, "{info}");
        assert!(!info.contains("data-nd-expanded"), "{info}");
    }

    /// The chevron at the line's end runs `info.expand` while the line is one
    /// line and `info.collapse` once it is expanded, each named by its
    /// display name; expanded, the line shows the notice and then both hovers
    /// of every seat, each on a line of its own with its glyph.
    #[test]
    fn the_chevron_expands_the_info_line_to_every_hover() {
        for locale in Locale::ALL {
            let mut shell = everything();
            for expanded in [false, true] {
                shell.expanded = expanded;
                let written = drawn(&shell, production(*locale));
                let info = line(&written, "info");
                let toggle = element(info, "<button class=\"nd-footer-line-toggle\"");
                let (action, label) = if expanded {
                    ("info.collapse", title_of("info.collapse", *locale))
                } else {
                    ("info.expand", title_of("info.expand", *locale))
                };
                assert_eq!(values(toggle, "data-nd-action"), [action]);
                assert_eq!(values(toggle, "aria-label"), [label.as_str()]);
                assert_eq!(
                    values(toggle, "aria-expanded"),
                    [if expanded { "true" } else { "false" }]
                );
                assert_eq!(Action::of(action).map(Action::command), Some(action));
            }
            let built = view(Some(&shell), production(*locale));
            assert_eq!(built.info.notice.as_deref(), Some("Saved."));
            assert_eq!(built.info.rows.len(), 3, "{:?}", built.info.rows);
            let written = markup(&built);
            let info = line(&written, "info");
            assert_eq!(info.matches(ROWS).count(), 3, "{info}");
            let notice = info.find("Saved.").expect("the notice");
            let hover = info
                .find("data-nd-icon=\"mouse-pointer-2\"")
                .expect("a hover");
            assert!(notice < hover, "the notice comes first: {info}");
            assert_eq!(
                glyphs(info),
                [
                    "info",
                    "mouse-pointer-2",
                    "keyboard",
                    "mouse-pointer-2",
                    "chevron-up"
                ]
            );
            assert!(info.contains("data-nd-expanded=\"true\""), "{info}");
        }
    }

    /// With several seats each hover row names its seat, by the seat's word
    /// and its number in the window's locale; with one it names none.
    #[test]
    fn each_hover_row_names_its_seat_where_there_are_several() {
        let mut shell = everything();
        shell.message = None;
        shell.expanded = true;
        for (locale, word) in [(Locale::En, "Seat"), (Locale::PtBR, "Posto")] {
            let rows = view(Some(&shell), production(locale)).info.rows;
            let seats: Vec<Option<String>> = rows.iter().map(|hover| hover.seat.clone()).collect();
            let named = |number: u64| Some(format!("{word} {number}"));
            assert_eq!(seats, [named(1), named(1), named(2)]);
            let written = drawn(&shell, production(locale));
            let info = line(&written, "info");
            for number in ["1", "2"] {
                assert!(
                    info.contains(&format!("data-nd-numeric=\"true\">{word} {number}</span>")),
                    "{info}"
                );
            }
        }
        shell.seats.remove(&2);
        let rows = view(Some(&shell), production(Locale::En)).info.rows;
        assert!(rows.iter().all(|hover| hover.seat.is_none()), "{rows:?}");
    }

    // -- §12.7 the prompt line ----------------------------------------------

    /// The prompt line is the design system's `Prompt`: it opens with its
    /// chevron, is a real text area named by `prompt.set`'s display name, and
    /// shows no placeholder.
    #[test]
    fn the_prompt_opens_with_its_glyph_ends_in_its_send_control_and_has_no_placeholder() {
        for (locale, send) in [(Locale::En, "Send"), (Locale::PtBR, "Enviar")] {
            let written = drawn(&first_run(), production(locale));
            let prompt = line(&written, "prompt");
            assert_eq!(glyphs(prompt), ["chevron-right", "send"], "{prompt}");
            assert_eq!(values(prompt, "data-nd-prompt"), [super::PROMPT]);
            let area = element(prompt, "<textarea");
            assert_eq!(
                values(area, "aria-label"),
                [title_of("prompt.set", locale).as_str()]
            );
            assert!(!prompt.contains("placeholder"), "{prompt}");
            assert!(
                prompt.find("chevron-right") < prompt.find("<textarea"),
                "{prompt}"
            );
            // The send control, named in the locale, after the text: the
            // design system's own, which sends as Enter does, and runs no
            // command of its own — the page reads it only as a send.
            let control = element(
                &prompt[prompt.find("</textarea>").expect("a text area")..],
                "<button",
            );
            assert_eq!(values(control, "aria-label"), [send], "{control}");
            assert!(control.contains("nd-prompt-send"), "{control}");
            assert!(!control.contains("data-nd-action"), "{control}");
        }
    }

    // -- every bullet, held ------------------------------------------------

    /// How a bullet of `NOCTUA.md` the interface answers to is held.
    #[derive(Debug, Clone, Copy)]
    enum Held {
        /// By this test.
        By(fn()),
        /// By this test, but for what is said, which arrives later.
        Partly(fn(), &'static str),
        /// By a test of another crate of this repository, or a suite of this
        /// crate's that starts a process: its file, from the repository's
        /// root, and its name.
        Elsewhere(&'static str, &'static str),
        /// By such a test, but for what is said, which arrives later.
        ElsewherePartly(&'static str, &'static str, &'static str),
        /// By the design system's own suite: the primitive's, as it says.
        Design(&'static str),
        /// Not yet: what builds it.
        Later(&'static str),
        /// By nothing, since it claims nothing a test could hold: why.
        Unclaimed(&'static str),
    }

    /// The sections of `NOCTUA.md §12` Stage 16 builds: every one but the
    /// workspaces' and the layout modes' (§12.12, §12.13), which are Stage
    /// 17's, and what a page can be and the terminals (§12.20, §12.21),
    /// which are later stages'.
    const SECTIONS: [&str; 17] = [
        "12.1", "12.2", "12.3", "12.4", "12.5", "12.6", "12.7", "12.8", "12.9", "12.10", "12.11",
        "12.14", "12.15", "12.16", "12.17", "12.18", "12.19",
    ];

    /// Every bullet of the sections of `NOCTUA.md §12` Stage 16 builds
    /// ([`SECTIONS`]), by its section and the first 32 characters of its text
    /// with its emphasis taken out, and how each is held.
    const BULLETS: [(&str, &str, Held); 99] = [
        (
            "12.1",
            "Closing the interface stops noth",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.1",
            "Opening it again shows everythin",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.1",
            "Several interface windows may at",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.1",
            "Every action the interface perfo",
            Held::Partly(
                every_act_of_the_window_is_a_command,
                "the person's answer to a call held for them, which is no command, held by the \
                 suite in which a real daemon starts the window (`the_window_answers_what_waits.rs`)",
            ),
        ),
        (
            "12.2",
            "No title bar and no system butto",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_opens_hidden.rs",
                "the_window_opens_hidden_paints_its_theme_first_and_closes",
            ),
        ),
        (
            "12.2",
            "The first time the app opens, it",
            Held::By(crate::page::tests::the_first_run_shows_the_footer_alone),
        ),
        (
            "12.2",
            "\"No buttons\" is a visual decisio",
            Held::Partly(
                the_window_hides_closes_moves_and_resizes_by_command,
                "the system's own gestures: the requests a window manager makes for a move, a \
                 resize and a close, by the real window's suite \
                 (`the_window_answers_what_waits.rs`), and a compositor's own gesture on the list \
                 kept by hand at the Stage's close",
            ),
        ),
        (
            "12.2",
            "Under a tiling window manager th",
            Held::Unclaimed(
                "how a compositor arranges an undecorated window is the system's, on the list kept \
                 by hand at the Stage's close",
            ),
        ),
        (
            "12.3",
            "Backgrounds. The modeline and th",
            Held::By(every_glyph_is_an_icon_and_every_shade_a_token),
        ),
        (
            "12.3",
            "The corners are squares as tall ",
            Held::Partly(
                the_corners_do_nothing_yet,
                "the corners' shape: not square as built, a rail being as wide as one line is \
                 tall and half as wide again — a departure §12.3's as-built paragraph names for \
                 the owner to keep or veto",
            ),
        ),
        (
            "12.3",
            "Visibility is a setting (§12.15)",
            Held::Partly(
                the_footers_visibility_is_its_settings,
                "a tap's reveal and its end once no \
                 keyboard is on the footer or the drawer are the kernel's \
                 (`crates/nc-kernel/src/shell.rs`, \
                 a_hidden_footer_shown_by_a_tap_hides_again_once_no_keyboard_holds_it), and a \
                 pointer opening the folded footer is the design system's own suite's",
            ),
        ),
        (
            "12.3",
            "Every glyph the interface draws ",
            Held::By(every_glyph_is_an_icon_and_every_shade_a_token),
        ),
        (
            "12.3",
            "The line height, the corners' si",
            Held::By(every_glyph_is_an_icon_and_every_shade_a_token),
        ),
        (
            "12.4",
            "The query is split into words at",
            Held::By(crate::drawer::tests::a_row_one_word_cannot_match_is_not_listed),
        ),
        (
            "12.4",
            "The text matched is the item's n",
            Held::By(crate::drawer::tests::a_word_found_in_either_language_lists_its_row),
        ),
        (
            "12.4",
            "Matched characters are coloured ",
            Held::By(crate::drawer::tests::a_rows_name_is_coloured_per_word),
        ),
        (
            "12.4",
            "the first word's characters take",
            Held::Partly(
                crate::drawer::tests::the_third_and_every_later_word_share_one_tone,
                "the shade of each word's mark is the design system's `MatchText`, from the colour \
                 system's match contexts",
            ),
        ),
        (
            "12.4",
            "the second word's take a softer ",
            Held::Partly(
                crate::drawer::tests::the_third_and_every_later_word_share_one_tone,
                "the shade of each word's mark is the design system's `MatchText`, from the colour \
                 system's match contexts",
            ),
        ),
        (
            "12.4",
            "the third and every later word's",
            Held::Partly(
                crate::drawer::tests::the_third_and_every_later_word_share_one_tone,
                "the shade of each word's mark is the design system's `MatchText`, from the colour \
                 system's match contexts",
            ),
        ),
        (
            "12.4",
            "The selected item keeps its matc",
            Held::Partly(
                crate::drawer::tests::the_selected_row_keeps_its_match_colours,
                "that the selected row's background leaves its marks legible is `OptionItem`'s and \
                 `MatchText`'s, in the design system's suite",
            ),
        ),
        (
            "12.4",
            "Ranking favours matches at word ",
            Held::Elsewhere(
                "crates/nc-fuzzy/src/align.rs",
                "a_run_at_a_word_start_outranks_a_run_inside_a_word",
            ),
        ),
        (
            "12.4",
            "Case and accents are folded one ",
            Held::Elsewhere(
                "crates/nc-fuzzy/src/fold.rs",
                "a_letter_folds_to_its_lower_case_base_letter",
            ),
        ),
        (
            "12.4",
            "Separators — every space, and `-",
            Held::Elsewhere(
                "crates/nc-fuzzy/src/query.rs",
                "separators_inside_a_word_are_dropped_and_a_word_of_separators_is_no_word",
            ),
        ),
        (
            "12.4",
            "Each word is matched on its own.",
            Held::Partly(
                crate::drawer::tests::a_word_on_a_tag_or_the_dotted_name_draws_that_field_marked,
                "two words claiming one character, drawn in the first word's tone, by \
                 `two_words_claiming_one_character_draw_it_in_the_first_words_tone`; each word \
                 matched alone, and the words in another order changing only the colours, are \
                 the fuzzy core's: `two_words_may_claim_the_same_characters` in \
                 `crates/nc-fuzzy/src/rank.rs`",
            ),
        ),
        (
            "12.4",
            "Ranking: a word typed whole, the",
            Held::Elsewhere(
                "crates/nc-fuzzy/tests/the_corpus_is_the_rule.rs",
                "every_order_row_ranks_as_it_says",
            ),
        ),
        (
            "12.4",
            "Positions are character indices ",
            Held::By(crate::drawer::tests::a_position_is_a_character_and_a_cluster_is_marked_whole),
        ),
        (
            "12.4",
            "A query is read to `nc_fuzzy::QU",
            Held::Elsewhere(
                "crates/nc-fuzzy/src/query.rs",
                "a_query_longer_than_its_bound_is_refused",
            ),
        ),
        (
            "12.4",
            "The daemon filters through `kern",
            Held::Elsewhere(
                "crates/nc-kernel/src/find.rs",
                "an_english_query_finds_a_command_through_its_english_display_name",
            ),
        ),
        (
            "12.5",
            "At its start, a fixed glyph that",
            Held::By(the_modeline_opens_with_the_sidebars_glyph),
        ),
        (
            "12.5",
            "Then the focused page of the wor",
            Held::By(
                crate::host::tests::the_window_names_its_surface_in_front_and_filters_its_sidebar_by_the_prompt,
            ),
        ),
        (
            "12.5",
            "At its end, in this order, the l",
            Held::By(the_modelines_end_is_the_channel_the_connection_and_the_drawer),
        ),
        (
            "12.5",
            "the realm and the person acting,",
            Held::Partly(
                the_modelines_end_is_the_channel_the_connection_and_the_drawer,
                "the realm and the person, which the plan draws on every page (Stage 24)",
            ),
        ),
        (
            "12.5",
            "the channel, whenever it is not ",
            Held::By(the_modelines_end_is_the_channel_the_connection_and_the_drawer),
        ),
        (
            "12.5",
            "the connection state — online or",
            Held::Partly(
                the_modelines_end_is_the_channel_the_connection_and_the_drawer,
                "online, once a realm's server exists (Stage 22)",
            ),
        ),
        (
            "12.5",
            "the drawer indicator, last — a g",
            Held::By(the_drawer_indicator_shows_only_while_the_drawer_is_collapsed_with_pages),
        ),
        (
            "12.6",
            "What it shows:",
            Held::By(the_info_line_shows_the_message_or_what_a_seat_is_on),
        ),
        (
            "12.6",
            "information about what the point",
            Held::By(the_info_line_says_what_the_systems_own_pointer_is_over),
        ),
        (
            "12.6",
            "information about what the keybo",
            Held::By(the_info_line_says_what_the_systems_own_keyboard_is_on),
        ),
        (
            "12.6",
            "momentary notifications.",
            Held::By(a_notice_is_announced_and_a_hover_never_is),
        ),
        (
            "12.6",
            "Pointer and keyboard are told ap",
            Held::By(the_info_line_shows_the_latest_hand_by_its_glyph),
        ),
        (
            "12.6",
            "One line by default. Content lon",
            Held::By(the_info_line_is_one_line_by_default),
        ),
        (
            "12.6",
            "Hovering the line or giving it k",
            Held::By(the_chevron_expands_the_info_line_to_every_hover),
        ),
        (
            "12.6",
            "With several seats (§12.18), eac",
            Held::By(each_hover_row_names_its_seat_where_there_are_several),
        ),
        (
            "12.7",
            "It starts with a prompt glyph, a",
            Held::By(the_prompt_opens_with_its_glyph_ends_in_its_send_control_and_has_no_placeholder),
        ),
        (
            "12.7",
            "It grows as the text no longer f",
            Held::Design(
                "the prompt's growth to `--noctua-shell-prompt-max` and its scrollbar are \
                 `Prompt`'s and its script's, `prompt.js`",
            ),
        ),
        (
            "12.7",
            "A blinking block cursor, like a ",
            Held::Design(
                "the block, its blinking and `prefers-reduced-motion`, selection, composition, \
                 the clipboard and the text area's name are `Prompt`'s and its script's, \
                 `prompt.js`; that the window runs that script on its prompt is held by \
                 `--probe` in `apps/desktop/tests/the_window_opens_hidden.rs`",
            ),
        ),
        (
            "12.7",
            "What typing does depends on the ",
            Held::By(crate::drawer::tests::the_command_list_holds_what_the_query_finds_with_its_hits),
        ),
        (
            "12.7",
            "`;` or `:` in an empty prompt li",
            Held::Partly(
                crate::drawer::tests::the_command_list_holds_what_the_query_finds_with_its_hits,
                "the list opened in the drawer is the kernel's `prompt.set`, held in \
                 `crates/nc-kernel/src/shell.rs`",
            ),
        ),
        (
            "12.7",
            "`/` as the first character is re",
            Held::Partly(
                crate::drawer::tests::the_w_list_holds_the_windows_actions_and_nothing_else_is_listed,
                "nothing claims it: the kernel's `prompt.set` opens no list for it, and the \
                 drawer lists nothing the state does not open",
            ),
        ),
        (
            "12.7",
            "Any other text filters the focus",
            Held::Partly(
                crate::host::tests::the_prompt_filters_every_list_a_page_or_the_sidebar_shows,
                "the focused page alone: the keyboard is on the prompt while it is typed into, so \
                 every list drawn is filtered — the sidebar's while it is shown, then the \
                 workspace area's page's and the drawer's — and the prompt walks the first \
                 holding a row, a departure §12.7's as-built paragraph names for the owner to \
                 keep or veto",
            ),
        ),
        (
            "12.7",
            "Send (the control, or Enter) act",
            Held::By(crate::host::tests::a_send_opens_the_walked_or_first_row_of_a_list_the_prompt_filters),
        ),
        (
            "12.7",
            "The Leader focuses it (§12.8).",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.8",
            "Wayland delivers a global key on",
            Held::Elsewhere(
                "crates/nc-ipc/src/leader.rs",
                "a_hotkey_is_registered_a_binding_asks_nothing_and_a_refusal_is_told",
            ),
        ),
        (
            "12.8",
            "X11, Windows and macOS offer a g",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "the_delivery_is_read_from_the_system_and_the_session",
            ),
        ),
        (
            "12.8",
            "Neither the portal nor Windows' ",
            Held::By(crate::keys::tests::a_press_without_the_keyboard_is_a_tap_and_with_it_a_hold),
        ),
        (
            "12.8",
            "One interface, `nc_platform::lea",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "a_registration_is_refused_where_the_session_delivers_none",
            ),
        ),
        (
            "12.8",
            "Each system is asked for a physi",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "every_key_has_the_code_each_systems_list_gives_it",
            ),
        ),
        (
            "12.8",
            "X11 by this repository's own cli",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "this_system_grants_the_chord_hears_it_and_gives_it_back",
            ),
        ),
        (
            "12.8",
            "Windows by `RegisterHotKey` with",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "this_system_grants_the_chord_hears_it_and_gives_it_back",
            ),
        ),
        (
            "12.8",
            "macOS by Carbon's `RegisterEvent",
            Held::ElsewherePartly(
                "crates/nc-platform/src/leader.rs",
                "this_system_grants_the_chord_hears_it_and_gives_it_back",
                "a press of the chord on macOS, which no test may send there, on the list kept by \
                 hand at the Stage's close",
            ),
        ),
        (
            "12.8",
            "A chord another program holds is",
            Held::Elsewhere(
                "crates/nc-platform/src/leader.rs",
                "a_chord_another_program_holds_is_taken_on_each_system",
            ),
        ),
        (
            "12.8",
            "Not claimed: that macOS refuses ",
            Held::Unclaimed("it says what the Leader's delivery does not claim"),
        ),
        (
            "12.8",
            "GNOME and KDE bind Alt+Space by ",
            Held::Later("the installer, which frees the chord (Stage 19)"),
        ),
        (
            "12.8",
            "The staging and development Lead",
            Held::Later("those channels' installers, which free the chords (Stage 19)"),
        ),
        (
            "12.9",
            "It fills the drawer's width in c",
            Held::By(crate::drawer::tests::the_leader_menu_is_its_keys_and_names_in_columns),
        ),
        (
            "12.9",
            "Pressing an entry's key closes t",
            Held::Partly(
                an_entry_acts_and_the_direction_control_shows_where_it_opens,
                "the flip is the kernel's `leader.tap` and the direction kept the kernel's \
                 `drawer.toward`, held in `crates/nc-kernel/src/shell.rs`",
            ),
        ),
        (
            "12.9",
            "Every entry acts or opens its ta",
            Held::Partly(
                crate::keys::tests::the_menu_is_the_menu_tables_bindings_in_force,
                "the workspaces' Tab and digits and `w`'s page and group actions, with the \
                 workspaces (Stage 17)",
            ),
        ),
        (
            "12.9",
            "It lists every command — the cat",
            Held::By(crate::commands::tests::the_registrys_listings_make_one_command_of_each_locales_texts),
        ),
        (
            "12.9",
            "Each row shows the command's dis",
            Held::By(crate::drawer::tests::the_command_list_holds_what_the_query_finds_with_its_hits),
        ),
        (
            "12.9",
            "What follows the `;` filters it ",
            Held::Partly(
                crate::host::tests::the_prompts_list_chooses_completes_and_runs,
                "the arrows' walk is the design system's `option-list.js`, and the send control \
                 sends as Enter does by its `prompt.js`",
            ),
        ),
        (
            "12.9",
            "Parameters are optional where th",
            Held::By(crate::host::tests::a_command_chosen_runs_or_asks_for_its_parameters),
        ),
        (
            "12.11",
            "Its height is capped by a token,",
            Held::Partly(
                crate::drawer::tests::the_drawer_is_drawn_at_the_share_the_state_holds,
                "the cap is `Drawer`'s `--noctua-shell-drawer-share-max`, a share of the room \
                 the footer leaves, which the window's layout lets act — a drawer at its \
                 share, shorter than the workspace area, is held in a real webview by \
                 `--probe` in `apps/desktop/tests/the_window_opens_hidden.rs`; that no share \
                 passes the cap is the design system's and its browser suite's, and that the \
                 state keeps none past it is \
                 `the_states_bound_on_the_share_is_the_design_systems_cap`",
            ),
        ),
        (
            "12.11",
            "Several pages can be open in it ",
            Held::By(crate::drawer::tests::a_tabs_rail_lists_the_pages_only_while_several_are_open),
        ),
        (
            "12.11",
            "Whenever something is open in it",
            Held::By(a_controls_rail_holds_its_two_and_the_pages_own),
        ),
        (
            "12.11",
            "collapse — hide the whole drawer",
            Held::By(crate::drawer::tests::every_control_and_tab_runs_its_command),
        ),
        (
            "12.11",
            "close — close the drawer page th",
            Held::By(crate::drawer::tests::every_control_and_tab_runs_its_command),
        ),
        (
            "12.11",
            "Both rails are exactly as wide a",
            Held::Design(
                "`DrawerRail` is `--noctua-shell-rail` wide, as `FooterCorner` is, and a rail's \
                 `Toolbar` and `Tabs` hold each control to `--noctua-target-min`",
            ),
        ),
        (
            "12.11",
            "Esc closes the drawer page that ",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_draws_its_pages.rs",
                "the_window_draws_its_settings_help_and_dev_pages_and_writes_a_setting",
            ),
        ),
        (
            "12.11",
            "Collapsing the drawer with somet",
            Held::By(a_collapsed_drawer_keeps_its_pages_and_the_modeline_counts_them),
        ),
        (
            "12.14",
            "It opens from the modeline's fir",
            Held::Partly(
                the_sidebar_opens_from_the_modeline_and_slides_shut,
                "show, focus and hide are the kernel's `sidebar.cycle`, held in \
                 `crates/nc-kernel/src/shell.rs`, and Leader Space the catalog's binding; the \
                 window putting the keyboard on the sidebar is held in a real window by \
                 `the_window_follows_its_daemon.rs`",
            ),
        ),
        (
            "12.14",
            "Choosing an entry focuses it; th",
            Held::Partly(
                crate::host::tests::the_window_names_its_surface_in_front_and_filters_its_sidebar_by_the_prompt,
                "while the sidebar has focus: it is filtered while it is shown, the keyboard on \
                 the prompt as it is typed into, a departure §12.14's as-built paragraph names \
                 for the owner to keep or veto; choosing an entry is `page.focus`, held by \
                 `crate::sidebar::tests::choosing_an_entry_focuses_its_page`",
            ),
        ),
        (
            "12.15",
            "On the left, a list of categorie",
            Held::By(crate::pages::tests::the_categories_are_on_the_left_each_a_word_and_never_a_button),
        ),
        (
            "12.15",
            "Choosing a category lists, in a ",
            Held::By(crate::pages::tests::choosing_a_category_lists_its_settings_on_the_right),
        ),
        (
            "12.15",
            "Each one opens a page for exactl",
            Held::By(crate::pages::tests::each_setting_opens_a_page_of_its_own_drawn_from_its_schema),
        ),
        (
            "12.16",
            "Live logs — every log and error ",
            Held::Partly(
                crate::pages::tests::the_live_log_is_followed_from_where_its_last_answer_ended,
                "the central log, read from its own store where the stack exists (§15.4), which \
                 no page reads yet: the live log is this machine's own ring, and the central \
                 log reaches the page once the realm's stack is deployed (Stage 22)",
            ),
        ),
        (
            "12.16",
            "The registries page — documentat",
            Held::By(
                crate::pages::tests::the_registries_page_is_filtered_by_the_prompt_and_shows_the_entry_chosen_whole,
            ),
        ),
        (
            "12.16",
            "The minimum §15.3 sets: every er",
            Held::By(crate::pages::tests::the_minimum_dev_pages_are_every_read_and_every_generated_page),
        ),
        (
            "12.17",
            "It says that the local server is",
            Held::By(crate::over::tests::the_line_is_what_the_client_decided),
        ),
        (
            "12.17",
            "It offers restore now, which sta",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_answers_what_waits.rs",
                "the_desktop_its_daemon_started_answers_what_waits_and_restores_it",
            ),
        ),
        (
            "12.17",
            "It shows a countdown; if the dae",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_answers_what_waits.rs",
                "the_desktop_its_daemon_started_answers_what_waits_and_restores_it",
            ),
        ),
        (
            "12.17",
            "An explicit stop is respected. W",
            Held::By(crate::over::tests::the_line_is_what_the_client_decided),
        ),
        (
            "12.17",
            "When the daemon returns, the lin",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.18",
            "A seat is one pointer with one k",
            Held::Partly(
                every_part_of_a_seat_is_its_own,
                "each seat's own focus, hover, selection and drag in the kernel's state is held \
                 by `each_seat_keeps_its_own_focus_hover_selection_and_drag` in \
                 `crates/nc-kernel/src/shell.rs`",
            ),
        ),
        (
            "12.18",
            "The system's own seat uses the n",
            Held::Elsewhere(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
            ),
        ),
        (
            "12.18",
            "How each system delivers several",
            Held::Elsewhere(
                "crates/nc-ipc/src/leader.rs",
                "a_press_is_a_tap_of_the_systems_own_seat",
            ),
        ),
        (
            "12.18",
            "tap, long-press and drag on a to",
            Held::ElsewherePartly(
                "apps/desktop/tests/the_window_follows_its_daemon.rs",
                "the_window_shows_hides_and_comes_back_from_its_daemon_with_a_second_seat",
                "a tap is the engine's click, which every control runs on and which no runner's \
                 screen can make; a long press and a drag, with what a person holds and drags — \
                 pages and groups (Stage 17)",
            ),
        ),
        (
            "12.18",
            "two-finger scrolling;",
            Held::ElsewherePartly(
                "apps/desktop/tests/the_window_opens_hidden.rs",
                "the_window_opens_hidden_paints_its_theme_first_and_closes",
                "the scroll a touchpad's two fingers make is the engine's own, over the drawer's \
                 content the probe holds scrolling in place, and no runner can make it — on the \
                 list kept by hand at the Stage's close",
            ),
        ),
        (
            "12.18",
            "pinch to zoom in the infinite an",
            Held::Later("the infinite and 3D layout modes (Stage 17)"),
        ),
        (
            "12.18",
            "swipes to move along the scroll ",
            Held::Later("the scroll mode and the workspaces (Stage 17)"),
        ),
    ];

    /// An entry of the leader menu closes it first unless it opens a page,
    /// and the direction control shows where that page goes (§12.9).
    fn an_entry_acts_and_the_direction_control_shows_where_it_opens() {
        crate::host::tests::an_entry_closes_the_menu_first_unless_it_opens_a_page();
        crate::drawer::tests::the_leader_menus_direction_control_shows_where_the_next_page_goes();
    }

    /// The drawer's controls rail holds collapse and close, and beneath them
    /// the page in focus's own controls (§12.11).
    fn a_controls_rail_holds_its_two_and_the_pages_own() {
        crate::drawer::tests::a_controls_rail_holds_collapse_and_close_whenever_something_is_open();
        crate::drawer::tests::the_leader_menus_direction_control_shows_where_the_next_page_goes();
    }

    /// A collapsed drawer keeps what is open in it, and the modeline counts
    /// it (§12.11).
    fn a_collapsed_drawer_keeps_its_pages_and_the_modeline_counts_them() {
        crate::drawer::tests::a_collapsed_drawer_keeps_what_is_open_in_it();
        the_drawer_indicator_shows_only_while_the_drawer_is_collapsed_with_pages();
    }

    /// Every act of the window is a command: each control of the footer, of
    /// the drawer's rail and of a surface — a press of which is
    /// `surfaces.activate` — and each word the page says, read only as one of
    /// the closed set it runs (§12.1).
    fn every_act_of_the_window_is_a_command() {
        every_action_is_a_command_without_arguments();
        crate::drawer::tests::every_control_and_tab_runs_its_command();
        crate::host::tests::only_the_closed_set_is_read_from_the_webview();
        crate::host::tests::a_press_of_a_surfaces_control_is_read_as_its_hook_and_its_fields();
        crate::surface::tests::every_control_is_found_by_its_node_and_never_by_its_command();
        crate::surface::tests::a_press_is_the_node_and_the_inputs_it_binds_and_never_what_it_runs();
    }

    /// The window hides, closes, moves and resizes by command: the `w` list
    /// holds its four actions, a close the system asks for is
    /// `window.close`, a size or a place the state asks is applied, and one
    /// its system gives it is said back as those commands' facts, never one
    /// the window asked for itself (§12.2).
    fn the_window_hides_closes_moves_and_resizes_by_command() {
        crate::drawer::tests::the_w_list_holds_the_windows_actions_and_nothing_else_is_listed();
        crate::host::tests::a_close_is_window_close_naming_the_window();
        crate::host::tests::a_size_or_a_place_is_applied_once_per_change();
        crate::host::tests::a_size_or_a_place_the_system_gave_is_said_as_its_commands_fact();
        crate::host::tests::a_report_of_what_the_window_asked_is_its_own();
    }

    /// The info line says what the system's own pointer is over: the window
    /// says it as seat 1's hover, once per target, from what the page says
    /// whenever the pointer moves onto another (§12.6).
    fn the_info_line_says_what_the_systems_own_pointer_is_over() {
        the_info_line_shows_the_message_or_what_a_seat_is_on();
        crate::host::tests::the_systems_own_pointer_is_said_once_per_target();
        crate::host::tests::the_pointer_and_the_witness_are_read_in_one_shape();
    }

    /// The info line says what the system's own keyboard selection is on:
    /// the window says it as seat 1's selection, from what the page says as
    /// the keyboard walks a list (§12.6).
    fn the_info_line_says_what_the_systems_own_keyboard_is_on() {
        the_info_line_shows_the_latest_hand_by_its_glyph();
        crate::host::tests::the_systems_own_selection_is_said_as_its_keyboards();
    }

    /// Every seat's focus, hover, selection and drag is its own: each seat
    /// but the system's own is drawn as the state holds it, and each names
    /// its hovers on the info line (§12.18).
    fn every_part_of_a_seat_is_its_own() {
        crate::seat::tests::every_seat_but_the_systems_own_is_told_to_the_page();
        crate::seat::tests::the_seats_are_told_as_one_call();
        each_hover_row_names_its_seat_where_there_are_several();
    }

    /// The modeline's first glyph opens the sidebar, which lists what is
    /// open, and a hidden sidebar is the design system's drawer collapsed
    /// (§12.14).
    fn the_sidebar_opens_from_the_modeline_and_slides_shut() {
        the_modeline_opens_with_the_sidebars_glyph();
        crate::sidebar::tests::the_sidebar_lists_the_workspace_and_its_pages();
        crate::sidebar::tests::a_hidden_sidebar_is_collapsed_and_none_is_drawn_before_the_state();
    }

    /// The bullets of the sections `BULLETS` answers to in `reference`, the
    /// text of `NOCTUA.md`, each by its section and its opening as `BULLETS`
    /// writes it.
    fn bullets_of(reference: &str) -> Vec<(String, String)> {
        let mut found = Vec::new();
        let mut section: Option<&str> = None;
        for text in reference.lines() {
            if let Some(heading) = text.strip_prefix("### ") {
                section = heading
                    .split(' ')
                    .next()
                    .filter(|number| SECTIONS.contains(number));
                continue;
            }
            if text.starts_with("## ") {
                section = None;
            }
            let Some(section) = section else { continue };
            let Some(bullet) = text
                .strip_prefix("- ")
                .or_else(|| text.strip_prefix("  - "))
            else {
                continue;
            };
            let opening: String = bullet.replace("**", "").chars().take(32).collect();
            found.push((section.to_owned(), opening));
        }
        found
    }

    /// The workspace this repository is in, where there is one: the
    /// directory holding the workspace's marker, with this repository inside
    /// its `repos/` (`NOCTUA.md §3.5`) — a marker anywhere else above it is
    /// somebody else's, and its documents are not this repository's.
    fn workspace() -> Option<std::path::PathBuf> {
        let repository = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()?
            .parent()?;
        let repos = repository.parent()?;
        let workspace = repos.parent()?;
        (repos.file_name()? == "repos" && workspace.join(".noctua-workspace").is_file())
            .then(|| workspace.to_path_buf())
    }

    /// The repository this crate is in.
    fn repository() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("the repository is there")
    }

    /// Whether the file `file` of the repository declares the test `test`: a
    /// function of that name under a `#[test]` or a `#[tokio::test]`, among
    /// the attributes right above it.
    fn declares(file: &str, test: &str) -> bool {
        let Ok(source) = std::fs::read_to_string(repository().join(file)) else {
            return false;
        };
        let lines: Vec<&str> = source.lines().collect();
        lines.iter().enumerate().any(|(at, line)| {
            let declared = line
                .trim_start()
                .trim_start_matches("pub(crate) ")
                .trim_start_matches("async ")
                .starts_with(&format!("fn {test}("));
            declared
                && lines[..at]
                    .iter()
                    .rev()
                    .map(|above| above.trim())
                    .take_while(|above| {
                        !above.is_empty()
                            && !above.starts_with("//")
                            && !above.ends_with('}')
                            && !above.ends_with(';')
                    })
                    .any(|above| above == "#[test]" || above.starts_with("#[tokio::test"))
        })
    }

    /// Every bullet of the sections Stage 16 builds is a row of `BULLETS`,
    /// and every row a bullet, in order — read from `NOCTUA.md` where this
    /// repository is in its workspace, and said to be skipped where it is
    /// not; and each row says how it is held — a test of this crate, which
    /// passes, a test elsewhere in this repository, which its file declares,
    /// the design system's own, what builds it, or why nothing could.
    #[test]
    #[expect(
        clippy::print_stdout,
        reason = "a test that cannot read the reference says so on the harness's own output, \
                  as every skip of this tree's is said"
    )]
    fn every_bullet_of_the_interfaces_sections_is_held() {
        for (section, opening, held) in BULLETS {
            assert_eq!(opening.chars().count().min(32), opening.chars().count());
            assert!(SECTIONS.contains(&section), "{section} {opening}");
            match held {
                Held::By(test) => test(),
                Held::Partly(test, said) => {
                    test();
                    assert!(!said.trim().is_empty(), "{section} {opening}");
                }
                Held::Elsewhere(file, test) => {
                    assert!(
                        declares(file, test),
                        "{section} {opening}: `{file}` declares no test `{test}`"
                    );
                }
                Held::ElsewherePartly(file, test, said) => {
                    assert!(
                        declares(file, test),
                        "{section} {opening}: `{file}` declares no test `{test}`"
                    );
                    assert!(!said.trim().is_empty(), "{section} {opening}");
                }
                Held::Design(said) | Held::Later(said) | Held::Unclaimed(said) => {
                    assert!(!said.trim().is_empty(), "{section} {opening}");
                }
            }
        }
        let Some(workspace) = workspace() else {
            println!(
                "skipped: this repository is in no workspace's `repos/` (§3.5), so the bullets \
                 of `NOCTUA.md` were not read"
            );
            return;
        };
        let reference = std::fs::read_to_string(workspace.join("NOCTUA.md"))
            .expect("the workspace's NOCTUA.md is readable");
        let found = bullets_of(&reference);
        let rows: Vec<(String, String)> = BULLETS
            .iter()
            .map(|(section, opening, _)| ((*section).to_owned(), (*opening).to_owned()))
            .collect();
        assert_eq!(
            found, rows,
            "a bullet of a section Stage 16 builds changed: each is a row of `BULLETS`, held by \
             a test, or said to be the design system's, still to come or claiming nothing"
        );
    }

    /// What a row of `BULLETS` says arrives later, or why it claims nothing:
    /// the text of its `Held`, where it has one.
    const fn said_of(held: Held) -> Option<&'static str> {
        match held {
            Held::Partly(_, said)
            | Held::ElsewherePartly(_, _, said)
            | Held::Design(said)
            | Held::Later(said)
            | Held::Unclaimed(said) => Some(said),
            Held::By(_) | Held::Elsewhere(_, _) => None,
        }
    }

    /// The text of the section `section` of `reference`, from its `### `
    /// heading to the next `### ` or `## `, its whitespace made single
    /// spaces, so a phrase the prose wraps is read whole.
    fn section_text(reference: &str, section: &str) -> String {
        let mut inside = false;
        let mut text = Vec::new();
        for line in reference.lines() {
            if line.starts_with("### ") || line.starts_with("## ") {
                inside = line
                    .strip_prefix("### ")
                    .and_then(|heading| heading.split(' ').next())
                    == Some(section);
                continue;
            }
            if inside {
                text.push(line);
            }
        }
        text.join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Every section of `NOCTUA.md` that `BULLETS` answers to and that writes
    /// a departure as built has a row of `BULLETS` saying it, and every row
    /// saying one is in a section that writes it — so no bullet the build
    /// departs from is said held whole.
    ///
    /// **§12.3 wrote that the corners are not square, as built — a departure
    /// for the owner to keep or veto — while its bullet's row said it was
    /// held whole** by a test that reads the corners empty and nothing of
    /// their shape. So each side is read for the word `departure`, as the
    /// reference writes every departure and as the rows of §12.7 and §12.14
    /// say theirs: in a section's text with its whitespace made single, and
    /// in a row's said text. **Read so and no other way**: a departure
    /// written without the word is not read, nor one written in a section
    /// that `BULLETS` does not answer to.
    #[test]
    #[expect(
        clippy::print_stdout,
        reason = "a test that cannot read the reference says so on the harness's own output, \
                  as every skip of this tree's is said"
    )]
    fn a_departure_written_in_a_section_is_said_by_a_row_of_that_section() {
        let rows: std::collections::BTreeSet<&str> = BULLETS
            .iter()
            .filter(|(_, _, held)| said_of(*held).is_some_and(|said| said.contains("departure")))
            .map(|(section, _, _)| *section)
            .collect();
        assert!(!rows.is_empty(), "no row of `BULLETS` says a departure");
        let Some(workspace) = workspace() else {
            println!(
                "skipped: this repository is in no workspace's `repos/` (§3.5), so the \
                 departures `NOCTUA.md` writes were not read"
            );
            return;
        };
        let reference = std::fs::read_to_string(workspace.join("NOCTUA.md"))
            .expect("the workspace's NOCTUA.md is readable");
        let written: std::collections::BTreeSet<&str> = SECTIONS
            .iter()
            .copied()
            .filter(|section| section_text(&reference, section).contains("departure"))
            .collect();
        assert_eq!(
            written, rows,
            "the sections of `NOCTUA.md` that write a departure, left, and those with a row of \
             `BULLETS` saying one, right: a bullet the build departs from is held partly, and \
             its row says the departure"
        );
    }

    /// The stages after this one that `text` names: each the number written
    /// after the word `Stage`, its punctuation taken off either side.
    fn later_stages(text: &str) -> std::collections::BTreeSet<u32> {
        let words: Vec<&str> = text.split_whitespace().collect();
        words
            .windows(2)
            .filter(|pair| pair[0].trim_start_matches(|c: char| !c.is_alphanumeric()) == "Stage")
            .filter_map(|pair| {
                pair[1]
                    .trim_end_matches(|c: char| !c.is_ascii_digit())
                    .parse()
                    .ok()
            })
            .filter(|stage| *stage > 16)
            .collect()
    }

    /// Each stage of `plan`, by its number: the lines from the heading that
    /// opens `## Stage <n> — ` to the next `## `.
    fn stages_of(plan: &str) -> std::collections::BTreeMap<u32, Vec<&str>> {
        let mut stages = std::collections::BTreeMap::new();
        let mut current: Option<u32> = None;
        for line in plan.lines() {
            if line.starts_with("## ") {
                current = line
                    .strip_prefix("## Stage ")
                    .and_then(|rest| rest.split_once(" — "))
                    .and_then(|(number, _)| number.parse().ok());
                if let Some(stage) = current {
                    stages.insert(stage, Vec::new());
                }
                continue;
            }
            if let Some(lines) = current.and_then(|stage| stages.get_mut(&stage)) {
                lines.push(line);
            }
        }
        stages
    }

    /// The bold opening of the block in which the plan says what Stage 16
    /// hands a stage.
    const HANDED: &str = "**What Stage 16 hands this stage.**";

    /// What Stage 16 hands the stage of `lines`.
    ///
    /// The lines from [`HANDED`] to the next block a stage is handed or the
    /// next `### `, whitespace made single — empty where it hands nothing.
    fn handed_to(lines: &[&str]) -> String {
        let Some(start) = lines.iter().position(|line| line.starts_with(HANDED)) else {
            return String::new();
        };
        let end = lines[start + 1..]
            .iter()
            .position(|line| line.starts_with("**What Stage ") || line.starts_with("### "))
            .map_or(lines.len(), |end| start + 1 + end);
        lines[start..end]
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The text a row of `BULLETS` says for the bullet of `section` opening
    /// with `opening`.
    fn said_for(section: &str, opening: &str) -> String {
        BULLETS
            .iter()
            .find(|(at, opens, _)| *at == section && opens.starts_with(opening))
            .and_then(|(_, _, held)| said_of(*held))
            .map_or_else(
                || panic!("`BULLETS` says something for {section} {opening}"),
                str::to_owned,
            )
    }

    /// Each stage after this one a row of `BULLETS` names is a stage of the
    /// plan that Stage 16 hands something to, and the plan's criterion 5 —
    /// every bullet a test — names those stages and no other; the row of the
    /// realm and the person names the stage whose scope draws them in the
    /// modeline, and the live log's row the stage the central log is handed
    /// to.
    ///
    /// **Criterion 5 said the realm and the person were Stage 22's, as the
    /// row did, while Stage 22's hand-off gave them to Stage 24**, whose
    /// scope draws them; **and the central log on the live-log page was
    /// handed to no stage at all**. So the stages are read off each side, in
    /// these forms and no others: in a row's said text and in criterion 5's
    /// row, the line opening `| 5 |` after the plan's heading of the twelve,
    /// the number after the word `Stage`; a stage by its `## Stage <n> — `
    /// heading, to the next `## `; what Stage 16 hands it by [`HANDED`]; the
    /// stage that draws the realm and the person as the one whose text
    /// says `the realm and the person shown in the modeline`; and the
    /// central log's as the one whose hand-off names `central log`. A stage
    /// named in other words is not read.
    #[test]
    #[expect(
        clippy::print_stdout,
        reason = "a test that cannot read the plan says so on the harness's own output, as \
                  every skip of this tree's is said"
    )]
    fn the_later_stages_the_rows_name_are_the_plans() {
        let named: std::collections::BTreeSet<u32> = BULLETS
            .iter()
            .filter_map(|(_, _, held)| said_of(*held))
            .flat_map(later_stages)
            .collect();
        assert!(!named.is_empty(), "no row of `BULLETS` names a later stage");
        let realm = said_for("12.5", "the realm and the person acting");
        let central = said_for("12.16", "Live logs");
        let Some(workspace) = workspace() else {
            println!(
                "skipped: this repository is in no workspace's `repos/` (§3.5), so the stages \
                 the plan hands Stage 16's bullets to were not read"
            );
            return;
        };
        let plan = std::fs::read_to_string(workspace.join("NOCTUA-PLAN.md"))
            .expect("the workspace's NOCTUA-PLAN.md is readable");
        let lines: Vec<&str> = plan.lines().collect();
        let twelve = lines
            .iter()
            .position(|line| line.starts_with("### The twelve, as the code cites them"))
            .expect("the plan writes Stage 16's criteria as the code cites them");
        let fifth = lines[twelve..]
            .iter()
            .find(|line| line.starts_with("| 5 |"))
            .expect("the plan's twelve hold a fifth criterion");
        assert_eq!(
            later_stages(fifth),
            named,
            "the stages criterion 5 names, left, and those the rows of `BULLETS` name, right"
        );
        let stages = stages_of(&plan);
        for stage in &named {
            let handed = stages.get(stage).map(|lines| handed_to(lines));
            assert!(
                handed.is_some_and(|handed| !handed.is_empty()),
                "a row of `BULLETS` names Stage {stage}, and the plan says nothing Stage 16 \
                 hands it"
            );
        }
        let drawing: std::collections::BTreeSet<u32> = stages
            .iter()
            .filter(|(_, lines)| {
                lines
                    .join(" ")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ")
                    .contains("the realm and the person shown in the modeline")
            })
            .map(|(stage, _)| *stage)
            .collect();
        assert_eq!(
            drawing.len(),
            1,
            "the stages whose text says the realm and the person are shown in the modeline: \
             {drawing:?}"
        );
        assert_eq!(
            drawing,
            later_stages(&realm),
            "the stage whose scope draws the realm and the person in the modeline, left, and \
             the one their row names, right"
        );
        let logging: std::collections::BTreeSet<u32> = stages
            .iter()
            .filter(|(_, lines)| handed_to(lines).contains("central log"))
            .map(|(stage, _)| *stage)
            .collect();
        assert_eq!(
            logging.len(),
            1,
            "the stages Stage 16 hands the central log to: {logging:?}"
        );
        assert_eq!(
            logging,
            later_stages(&central),
            "the stage Stage 16 hands the central log to, left, and the one the live log's row \
             names, right"
        );
    }

    /// Every stage of the plan still to come names the protocol this build
    /// speaks wherever it names one by number, written as `` `PROTOCOL` ``
    /// or `` `nc_ipc::PROTOCOL` ``, then whitespace — a line's wrap among it —
    /// and the number. Read so and no other way — a protocol named in words
    /// is not read — and in the stages alone, so the table of the completed
    /// stages keeps the number each spoke.
    ///
    /// **Stage 19 was told that the daemon and the CLI speak `PROTOCOL` 3**
    /// once Stage 16 had made it 4 and given it a third speaker, this desktop.
    #[test]
    #[expect(
        clippy::print_stdout,
        reason = "a test that cannot read the plan says so on the harness's own output, as \
                  every skip of this tree's is said"
    )]
    fn the_plans_stages_name_the_protocol_this_build_speaks() {
        let Some(workspace) = workspace() else {
            println!(
                "skipped: this repository is in no workspace's `repos/` (§3.5), so the protocol \
                 the plan names was not read"
            );
            return;
        };
        let plan = std::fs::read_to_string(workspace.join("NOCTUA-PLAN.md"))
            .expect("the workspace's NOCTUA-PLAN.md is readable");
        let mut named = Vec::new();
        for (stage, lines) in stages_of(&plan) {
            let text = lines
                .join(" ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            for written in ["`PROTOCOL` ", "`nc_ipc::PROTOCOL` "] {
                for (at, _) in text.match_indices(written) {
                    let number: String = text[at + written.len()..]
                        .chars()
                        .take_while(char::is_ascii_digit)
                        .collect();
                    if let Ok(number) = number.parse::<u32>() {
                        named.push((stage, number));
                    }
                }
            }
        }
        assert!(
            !named.is_empty(),
            "no stage of the plan names the protocol by number"
        );
        for (stage, number) in named {
            assert_eq!(
                number,
                nc_ipc::PROTOCOL,
                "Stage {stage} of the plan names `PROTOCOL` {number}, and this build speaks {}",
                nc_ipc::PROTOCOL
            );
        }
    }

    /// What `AGENTS.md` says of the alert line's control is what the suite
    /// that `BULLETS` holds §12.17's restore now by does: that suite presses
    /// the line's control in a real window — restore now, and start after an
    /// explicit stop — the guarantees' account of the line says so, and
    /// nothing it says no suite holds is a press.
    ///
    /// **The account said a press of the line's control was held by no
    /// suite** once the window's suite pressed both of its offers, while the
    /// suite's own account in the same file said it pressed them. So the
    /// suite is read for its presses and the account for what it says each
    /// side of `not held by any suite`, and a suite that stopped pressing
    /// fails here as the account that went on saying it did.
    #[test]
    fn the_alert_lines_press_is_said_held_by_the_suite_that_presses_it() {
        let Some((_, _, Held::Elsewhere(suite, _))) =
            BULLETS.iter().find(|(section, opening, _)| {
                *section == "12.17" && opening.starts_with("It offers restore now")
            })
        else {
            panic!("§12.17's restore now is held by a suite that starts a process");
        };
        let source = std::fs::read_to_string(repository().join(suite))
            .unwrap_or_else(|error| panic!("`{suite}` is readable: {error}"));
        for control in ["restore_now", "start"] {
            assert!(
                source.contains(&format!(".click({control})")),
                "`{suite}` no longer presses the alert line's `{control}`, which `AGENTS.md` \
                 says it presses"
            );
        }
        let manual =
            std::fs::read_to_string(repository().join("AGENTS.md")).expect("AGENTS.md is readable");
        let account = manual
            .split("\n- ")
            .find(|bullet| {
                bullet.contains("**The desktop draws that line and runs what it decides**")
            })
            .expect("`AGENTS.md` says what the desktop draws of the alert line")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        let (held, unheld) = account
            .split_once("**not held by any suite**")
            .expect("and what of it no suite holds");
        let file = suite.rsplit('/').next().unwrap_or(suite);
        assert!(
            held.contains(&format!(
                "`{file}` presses the line's control in a real window"
            )),
            "`AGENTS.md` does not say `{file}` presses the alert line's control: {held}"
        );
        assert!(
            !unheld.contains("press"),
            "`AGENTS.md` says a press of the alert line's control is held by no suite, and \
             `{file}` presses it: {unheld}"
        );
    }

    /// What `AGENTS.md` says restores the development daemon names the
    /// desktop among what does: the suite `BULLETS` holds §12.17's countdown
    /// by is the desktop's own, the desktop starts what the countdown answers
    /// through `host::started`, and the bullet of "What is deliberately not
    /// claimed" that says which restorers there are names that start, says
    /// of no restorer that it alone restores or that nothing runs it, and
    /// says the tray arrives with the stage the plan builds it in.
    ///
    /// **That bullet said only the service manager restored the daemon, the
    /// countdown run by nothing until the desktop interface was built**, once
    /// the desktop ran the countdown and its suite held it restoring a daemon,
    /// while the guarantees' account of the alert line in the same file said
    /// the desktop starts the install's own daemon as a restorer does; and it
    /// said the tray arrived with Stages 16 and 17, which the plan builds it
    /// after.
    #[test]
    #[expect(
        clippy::print_stdout,
        reason = "a test that cannot read the plan says so on the harness's own output, as \
                  every skip of this tree's is said"
    )]
    fn the_desktop_is_named_among_the_restorers_it_is_one_of() {
        let Some((_, _, Held::Elsewhere(suite, _))) =
            BULLETS.iter().find(|(section, opening, _)| {
                *section == "12.17" && opening.starts_with("It shows a countdown")
            })
        else {
            panic!("§12.17's countdown is held by a suite that starts a process");
        };
        assert!(
            suite.starts_with("apps/desktop/"),
            "§12.17's countdown is held by `{suite}`, no suite of the desktop's"
        );
        let started: fn(
            &nc_ipc::alert::Run,
            &nc_channel::Layout,
        ) -> std::io::Result<nc_platform::process::Detached> = crate::host::started;
        let _ = started;
        let manual =
            std::fs::read_to_string(repository().join("AGENTS.md")).expect("AGENTS.md is readable");
        let restorers = manual
            .split("\n- ")
            .find(|bullet| bullet.starts_with("**Only the development channel has a restorer"))
            .expect("`AGENTS.md` says which restorers the development channel has")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        assert!(
            restorers.contains("`host::started`"),
            "`AGENTS.md` does not name the desktop's start, `host::started`, among the \
             restorers: {restorers}"
        );
        let (heading, _) = restorers
            .split_once("**:")
            .expect("the bullet opens with its claim in bold");
        assert!(
            !heading.contains("only the service manager") && !restorers.contains("run by nothing"),
            "`AGENTS.md` says the service manager alone restores the daemon, and the desktop's \
             countdown restores it: {restorers}"
        );
        let Some(workspace) = workspace() else {
            println!(
                "skipped: this repository is in no workspace's `repos/` (§3.5), so the stage \
                 the plan builds the tray in was not read"
            );
            return;
        };
        let plan = std::fs::read_to_string(workspace.join("NOCTUA-PLAN.md"))
            .expect("the workspace's NOCTUA-PLAN.md is readable");
        let stage = plan
            .lines()
            .find_map(|line| {
                let (stage, title) = line.strip_prefix("## Stage ")?.split_once(" — ")?;
                title.starts_with("Tray").then_some(stage)
            })
            .expect("the plan names the stage that builds the tray");
        assert!(
            restorers.contains(&format!("arrive with stage {stage}.")),
            "`AGENTS.md` does not say the tray arrives with Stage {stage}, the plan's: \
             {restorers}"
        );
    }

    // -- what the page is sent ----------------------------------------------

    /// Each action's command is a registered command that takes no argument,
    /// with a display name in every locale, and no other word is an action.
    #[test]
    fn every_action_is_a_command_without_arguments() {
        for action in Action::ALL {
            let entry = nc_catalog::command(action.command()).expect("registered");
            assert!(entry.arguments.is_empty(), "{}", action.command());
            assert_eq!(Action::of(action.command()), Some(action));
            assert_eq!(
                action.arguments(),
                nc_canon::Value::object(Vec::<(&str, _)>::new())
            );
            for locale in Locale::ALL {
                assert_ne!(title_of(action.command(), *locale), action.command());
            }
        }
        for word in [
            "",
            "sidebar",
            "sidebar.show ",
            "window.close",
            "Sidebar.show",
        ] {
            assert_eq!(Action::of(word), None, "{word:?}");
        }
        assert_eq!(title_of("not.a.command", Locale::En), "not.a.command");
    }

    /// A draft is cut to the bound at a character boundary, never inside one.
    #[test]
    fn a_draft_is_cut_at_a_character_boundary() {
        assert_eq!(within("abc", 3), "abc");
        assert_eq!(within("abcd", 3), "abc");
        assert_eq!(within("aé", 2), "a");
        assert_eq!(within("aé", 3), "aé");
        assert_eq!(within("", 0), "");
        let bound = usize::try_from(nc_catalog::KERNEL.shell_text_bytes).expect("small");
        let mut typed = Typed::default();
        let long = "é".repeat(bound);
        let (said, cut) = typed.typed(&long);
        assert_eq!(said.len(), bound);
        assert_eq!(cut.as_deref(), Some(said.as_str()));
        let (said, cut) = typed.typed("short");
        assert_eq!((said.as_str(), cut), ("short", None));
    }

    /// The state's draft is written into the page when it is someone else's,
    /// and never when it is one this window said, nor what the page holds,
    /// nor the draft the state held already.
    #[test]
    fn only_a_draft_this_window_did_not_say_is_written() {
        let mut typed = Typed::default();
        assert_eq!(typed.stated(""), None, "the first run's empty draft");
        assert_eq!(
            typed.stated("kept"),
            Some("kept".to_owned()),
            "a draft kept"
        );
        typed.typed("keptx");
        typed.typed("kept");
        typed.typed("kep");
        assert_eq!(typed.stated("keptx"), None, "an echo of an older draft");
        assert_eq!(typed.stated("keptx"), None, "the same state again");
        assert_eq!(typed.stated("kept"), None, "a later echo");
        assert_eq!(typed.stated("kep"), None, "the page holds it");
        assert_eq!(typed.stated("set"), Some("set".to_owned()), "the CLI's");
        assert_eq!(typed.stated("set"), None);
        assert_eq!(
            typed.stated("kept"),
            Some("kept".to_owned()),
            "older, but no echo"
        );
        typed.typed("a");
        typed.typed("");
        assert_eq!(typed.stated("other"), Some("other".to_owned()));
        assert_eq!(
            typed.stated(""),
            Some(String::new()),
            "cleared from elsewhere"
        );
        let mut typed = Typed::default();
        typed.typed("a");
        assert_eq!(
            typed.stated(""),
            None,
            "a state another change moved, still holding the draft it held"
        );
    }

    /// Past [`super::UNSHOWN_MAX`] drafts the state has not shown, the
    /// oldest is forgotten, and the state holding it is then written.
    #[test]
    fn the_oldest_unshown_draft_is_forgotten_past_the_bound() {
        let mut typed = Typed::default();
        for typed_now in 0..=super::UNSHOWN_MAX {
            typed.typed(&typed_now.to_string());
        }
        let mut forgotten = typed.clone();
        assert_eq!(forgotten.stated("0"), Some("0".to_owned()));
        assert_eq!(typed.stated("1"), None);
    }

    /// Nothing is sent before the document has loaded; once it has, the
    /// footer is sent only when its markup changed, and a draft only when it
    /// is to be written, each as the call the page's script answers.
    #[test]
    fn the_page_is_sent_only_what_changed_once_it_loaded() {
        let first = markup(&view(None, production(Locale::En)));
        let mut drawing = Drawing::new(first.clone());
        let shell = everything();
        let shown = drawn(&shell, production(Locale::En));
        assert_ne!(shown, first);
        assert_eq!(drawing.shows(shown.clone(), "kept"), Vec::<String>::new());
        assert_eq!(drawing.loaded(), [draw(&shown), draft("kept")]);
        assert_eq!(drawing.shows(shown.clone(), "kept"), Vec::<String>::new());
        assert_eq!(drawing.shows(first.clone(), "kept"), [draw(&first)]);
        let (said, sent) = drawing.typed("kepty");
        assert_eq!((said.as_str(), sent), ("kepty", Vec::new()));
        assert_eq!(drawing.shows(first.clone(), "kept"), Vec::<String>::new());
        assert_eq!(
            drawing.shows(first, "from elsewhere"),
            [draft("from elsewhere")]
        );
        assert_eq!(
            draw("<footer a=\"b\">\u{2028}</footer>"),
            "window.noctua.draw(\"<footer a=\\\"b\\\">\u{2028}</footer>\");"
        );
        assert_eq!(draft("a\nb"), "window.noctua.draft(\"a\\nb\");");
    }

    /// The seats are told nothing before the document has loaded and, once it
    /// has, the seats the state held meanwhile; then again only when they
    /// change, or when a part was redrawn while some seat is on the page —
    /// never the empty list again after a redraw.
    #[test]
    fn the_seats_are_told_once_loaded_when_they_change_and_after_a_redraw() {
        let none = crate::seat::NONE.to_owned();
        let one = "window.noctua.seats([{\"seat\":\"2\"}]);".to_owned();
        let other = "window.noctua.seats([{\"seat\":\"3\"}]);".to_owned();
        let mut drawing = Drawing::new(markup(&view(None, production(Locale::En))));
        assert_eq!(drawing.seats(one.clone(), true), Vec::<String>::new());
        assert_eq!(
            drawing.loaded(),
            [one.as_str()],
            "held until the document loaded"
        );
        assert_eq!(drawing.seats(one.clone(), false), Vec::<String>::new());
        assert_eq!(drawing.seats(one.clone(), true), [one.as_str()], "redrawn");
        assert_eq!(drawing.seats(other.clone(), false), [other]);
        assert_eq!(drawing.seats(none.clone(), false), [none.as_str()]);
        assert_eq!(drawing.seats(none.clone(), true), Vec::<String>::new());
        let mut fresh = Drawing::new(markup(&view(None, production(Locale::En))));
        assert_eq!(
            fresh.loaded(),
            Vec::<String>::new(),
            "no seat, nothing told"
        );
    }

    /// How far each page drawn is scrolled is told once the document loaded.
    ///
    /// Nothing is told before it has loaded and, once it has, what the state
    /// held meanwhile; then again when it changes, **and after every redraw**,
    /// since a draw may have given a box another page, or a page more to
    /// scroll than it held when it was told (`NOCTUA.md §12.1`).
    #[test]
    pub(crate) fn how_far_each_page_is_scrolled_is_told_once_loaded_and_after_a_redraw() {
        let one = "window.noctua.scrolled({\"3\":40});".to_owned();
        let other = "window.noctua.scrolled({\"3\":80});".to_owned();
        let mut drawing = Drawing::new(markup(&view(None, production(Locale::En))));
        assert_eq!(drawing.scrolls(one.clone(), true), Vec::<String>::new());
        assert_eq!(
            drawing.loaded(),
            [one.as_str()],
            "held until the document loaded"
        );
        assert_eq!(drawing.scrolls(one.clone(), false), Vec::<String>::new());
        assert_eq!(
            drawing.scrolls(one.clone(), true),
            [one.as_str()],
            "redrawn"
        );
        assert_eq!(drawing.scrolls(other.clone(), false), [other]);
        assert_eq!(
            Drawing::new(markup(&view(None, production(Locale::En)))).loaded(),
            Vec::<String>::new(),
            "nothing told before the state held anything"
        );
    }

    /// What stands over the interface is brought to the page once its
    /// document has loaded, and only where its markup changed.
    #[test]
    pub(crate) fn what_stands_over_is_drawn_once_loaded_and_only_where_it_changed() {
        let mut drawing = Drawing::new(markup(&view(None, production(Locale::En))));
        let none = crate::over::markup(&crate::over::View::default());
        let line = crate::over::markup(&crate::over::view(
            None,
            false,
            None,
            Some(nc_ipc::alert::Line {
                said: nc_ipc::alert::Said::Stopped,
                offer: nc_ipc::alert::Offer::Start,
                deadline_ms: None,
            }),
            Locale::En,
        ));
        assert_eq!(
            drawing.over(line.clone()),
            Vec::<String>::new(),
            "before it loaded"
        );
        assert_eq!(drawing.loaded(), [draw(&line)], "once it loaded");
        assert_eq!(drawing.over(line), Vec::<String>::new(), "unchanged");
        assert_eq!(drawing.over(none.clone()), [draw(&none)], "taken away");
    }

    /// Two drawings that hold the same markup have one digest, and a change
    /// of the footer, the drawer, the sidebar or the workspace area changes
    /// it.
    #[test]
    fn the_digest_is_of_every_part_the_page_holds() {
        let first = markup(&view(None, production(Locale::En)));
        let mut drawing = Drawing::new(first.clone());
        let again = Drawing::new(first);
        assert_eq!(drawing.digest(), again.digest());
        let held = drawing.digest();
        drawing.loaded();
        assert_eq!(drawing.digest(), held, "loading draws nothing new");
        drawing.shows(drawn(&everything(), production(Locale::En)), "");
        assert_ne!(drawing.digest(), held);
        let footer = drawing.digest();
        let hidden = crate::sidebar::markup(&crate::sidebar::View::hidden());
        let empty = crate::surface::workspace_markup(None, None, None);
        drawing.parts(
            None,
            "<div id=\"noctua-drawer\">x</div>".to_owned(),
            (hidden, empty.clone()),
        );
        assert_ne!(drawing.digest(), footer);
        let drawer = drawing.digest();
        drawing.parts(
            None,
            "<div id=\"noctua-drawer\">x</div>".to_owned(),
            ("<div id=\"noctua-sidebar\">x</div>".to_owned(), empty),
        );
        assert_ne!(drawing.digest(), drawer);
        let sidebar = drawing.digest();
        drawing.parts(
            None,
            "<div id=\"noctua-drawer\">x</div>".to_owned(),
            (
                "<div id=\"noctua-sidebar\">x</div>".to_owned(),
                "<div id=\"noctua-workspace\">x</div>".to_owned(),
            ),
        );
        assert_ne!(drawing.digest(), sidebar);
    }

    /// The parts are brought together and the footer first, so the prompt
    /// names the list the drawer draws before the list is enhanced; a part
    /// that did not change is not sent.
    #[test]
    fn the_footer_is_brought_before_the_drawer_it_names_a_list_of() {
        let first = markup(&view(None, production(Locale::En)));
        let mut drawing = Drawing::new(first.clone());
        drawing.loaded();
        let footer = drawn(&everything(), production(Locale::En));
        let drawer = "<div id=\"noctua-drawer\">x</div>".to_owned();
        let sidebar = "<div id=\"noctua-sidebar\">x</div>".to_owned();
        let workspace = "<div id=\"noctua-workspace\">x</div>".to_owned();
        let others = (sidebar.clone(), workspace.clone());
        assert_eq!(
            drawing.parts(Some((footer.clone(), "")), drawer.clone(), others.clone()),
            [
                draw(&footer),
                draw(&drawer),
                draw(&sidebar),
                draw(&workspace)
            ]
        );
        assert_eq!(
            drawing.parts(Some((first.clone(), "")), drawer.clone(), others.clone()),
            [draw(&first)],
            "only what changed"
        );
        assert_eq!(
            drawing.parts(None, drawer, others),
            Vec::<String>::new(),
            "no state, no footer"
        );
    }

    /// The view of no state: the footer shown, nothing said and nothing
    /// open, the controls named in the window's locale.
    #[test]
    fn before_the_daemon_answers_the_footer_holds_its_controls_alone() {
        let built = view(None, production(Locale::PtBR));
        assert_eq!(
            built,
            View {
                named: "Rodapé".to_owned(),
                folds: false,
                shown: true,
                sidebar: "Mostrar a barra lateral".to_owned(),
                page: None,
                channel: None,
                connection: "Sem conexão".to_owned(),
                drawer: None,
                info: Info {
                    expanded: false,
                    notice: None,
                    rows: Vec::new(),
                    expand: title_of("info.expand", Locale::PtBR),
                    collapse: title_of("info.collapse", Locale::PtBR),
                    named: "Linha de informações".to_owned(),
                },
                prompt: title_of("prompt.set", Locale::PtBR),
                send: "Enviar".to_owned(),
                controls: None,
            }
        );
    }
}
