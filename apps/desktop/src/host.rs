//! The window and the webview in it, and the event loop they run on
//! (`NOCTUA.md §12.2`, §4): hosted directly on `tao` and `wry`, with the one
//! call each system makes its own way in `nc_platform::webview`.
//!
//! **A window is built hidden and without decorations**, never smaller than
//! `shell_window_min_width` × `shell_window_min_height` CSS pixels (§12.19) —
//! the least the system's own gestures may make it, and the least this
//! process ever asks for ([`at_least`]) — its webview handed the document
//! [`crate::page`] builds, so the expensive step — making a webview — is done
//! before anybody asks to see it (§12.10). **Its theme is decided before the
//! webview exists** ([`crate::theme`]): the system's mode resolved, the
//! window told it, the webview's own background the page's as the design
//! system gives it for that mode, and the document stamped with it.
//!
//! **Everything the webview loads is the custom protocol's**
//! ([`crate::assets`]): the document is loaded from its root, and its policy
//! ([`crate::page::POLICY`]) refuses every load from anywhere else; a
//! navigation to any address outside it is refused, a new window is never
//! opened, and a download never starts. **And it keeps nothing of its own**:
//! its store is ephemeral, and where a system's webview keeps a folder even
//! so, it is the install's `webview` directory (`nc_platform::webview::Kept`).
//!
//! **It is shown and hidden by the interface's state alone, and shown only
//! once its document has loaded** ([`Showing`]): the daemon's first window,
//! as [`crate::mirror`] holds it, says whether it is shown — `leader.tap`
//! shows it, `window.hide` hides it — and a show it asks for before the
//! document and every sheet it links have loaded waits for them, so the
//! first frame a person sees is the page in its theme (§9.6). A close the
//! system asks for is `window.close` dispatched as the person, which hides
//! the last window and which the state then says (§12.1, §12.2) — the window
//! never decides it alone.
//!
//! **Its footer is the state's, drawn again whenever the state moves it**
//! ([`crate::footer`]): each state the daemon answers is drawn as the
//! footer's markup, and the page is brought to it — once its document has
//! loaded, and only where the markup changed. What the page says the person
//! did is what any client could do: a control activated is its command,
//! dispatched as the person, its refusal said on the info line as a key's or
//! a list's is ([`action_asks`]), and an edit of the prompt is a
//! draft this window says ([`Fact::Draft`]), told to the daemon as a note on
//! the asking connection, one in flight at a time, and taken back when the
//! daemon refuses it.
//!
//! **Its size and its place are the state's** ([`asked_anew`]): a size the
//! state asks that the window has not applied — `window.resize` — sizes it so
//! its page is that many CSS pixels, through the one door that never makes
//! it less than its least ([`Opened::size_to`]), and a place — `window.move`
//! — puts its corner there, each once per change, so a window started again
//! comes back at the size and the place the state holds. **And a size or a
//! place its system gives it is said back** ([`size_said`], [`place_said`]):
//! the size its page says it is and the corner the system reports, said as
//! `window.resize`'s and `window.move`'s facts in a note while the window is
//! shown, within what each command takes, and never one the window asked for
//! itself and has not heard reported yet ([`Echo`]), so a gesture of the
//! person's — through a window manager or a compositor — is what the state
//! then holds. **A plugin's surface is drawn where a page shows it**
//! ([`surfaces_shown`], [`crate::surface`]): read by `surfaces.read` when it
//! is first shown and again each time the watch counts what the surfaces
//! show moved ([`to_read`]), and a press of one of its controls is
//! `surfaces.activate`, its refusal said on the info line as any command's.
//! **A settings, a help or a dev page is drawn where a page shows it**
//! ([`front_page`], [`crate::pages`]): the read it shows asked when it is
//! first shown, and again once a command the window ran has ended, the keys
//! were written or the interface's settings moved — the live log every
//! [`crate::pages::FOLLOWS_EVERY`] from where its last answer ended — and what
//! a person does on it run as the command it names on the page as drawn, its
//! refusal said on the info line. **Every list drawn is filtered by the
//! prompt's text** while the prompt asks for nothing (`typed_by`) — the
//! sidebar's while it is shown, and the lists of the pages the workspace area
//! and the drawer show — and the row the prompt walks, the one the
//! keyboard walked to or else the first, is marked and named in the prompt's
//! `aria-controls`, so a send opens it ([`walked`], [`chosen_in`]); the page
//! in front of the workspace area, a page of these kinds or a plugin's
//! surface, declares its glyph and its title to the modeline ([`declared`]).
//! **How far a page is scrolled is said, and drawn again**
//! ([`scroll_said`], [`scrolls_told`]): the box a page scrolls in says where
//! its scroll settled, `page.scroll`'s fact in a note for a page the window
//! draws scrolled, and after every draw the page is told where each page it
//! draws is, as this window said it or as the state holds it, so a window
//! opened again shows each page where it was (`NOCTUA.md §12.1`). **And the
//! window follows the interface's settings** ([`locale_of`], [`mode_of`]): it speaks the language the setting
//! says — the environment's, as the CLI reads it, where the person left it to
//! the system — and is drawn in the mode it says, the system's as it preferred
//! when the window opened where left to it, the window, the webview and the
//! document's root told it when it moves.
//! **What the system's own pointer is over is said, and every other seat
//! drawn**
//! ([`hover_said`], [`crate::seat`]): the system's own pointer as seat 1's
//! hover, a note told once per target it moves onto, and every other seat the
//! state holds written onto the page after every draw as the design system's
//! seat attributes.
//!
//! **The keys are run here** ([`crate::keys`]): the Leader is asked of the
//! system on this thread where the desktop is its listener — never for a
//! test's install — and a refusal, or a registration lost, is said on the
//! info line by `info.say` in the window's locale, each time a daemon is
//! reached, never dropped ([`refused_said`], [`bound_said`]). A press, a key
//! held with the Leader, an entry of the leader menu and a row of a list each
//! run the command it names, dispatched as the person, and a refusal of one
//! is said on the info line too.
//!
//! **It attaches as the desktop its daemon started, and answers what waits
//! for the person** ([`crate::client::Standing`], [`crate::over`]): the
//! secret its standard input holds is read on a thread of its own, since an
//! input nobody closes never ends, and proven on the asking connection, which
//! runs on a runtime of its own between two requests, so the protocol's ping
//! keeps it, and the attach, alive while nothing is asked; a call the watched
//! state lists as held is read by `confirmations.read` and asked in the
//! design system's alert dialog, by an attached window alone, the window
//! shown for it where the state says it is hidden ([`show_asks`]), and the
//! page's word for the person's own press there ([`Said::Answer`]) is sent as
//! a confirm or a decline for the call being asked about and no other, from a
//! question that has stood to be read ([`crate::over::answered`]) — which no
//! command, key, list, control or surface reaches. **A call the window makes
//! itself is asked in it too** ([`lets_run_aside`]): a command waits on the
//! connection it was lent, and the read that draws a held call's question
//! and the answer to one never wait behind it, nor does what the window asks
//! after them. A window whose secret a daemon refuses was another daemon's:
//! it gives the Leader's chord back, then announces where it runs, and ends.
//! **Before an undo, the info line says what it takes back**
//! ([`SHOWN_BEFORE`], `crate::client::Asker::run`): `kernel.history`'s next
//! step, and the agent that made it.
//!
//! **It outlives its daemon, says so, and restores it** (§12.17,
//! `nc_ipc::alert`): once following the daemon says it is lost, the window
//! asks the client's alert at each look ([`LOOKS_EVERY`]) what the line says,
//! draws it as the design system's line below everything, starts the
//! install's own daemon as a restorer does when the countdown says to
//! ([`started`]), runs the install's own CLI for the line's control, and
//! takes the line away once a daemon is reached, drawing its state again.
//!
//! **The event loop is the main thread's**, as macOS requires and GTK
//! expects, and the two connections to the daemon run on two threads of
//! their own ([`crate::client`]), handing what they hear to the loop through
//! its proxy.
//!
//! **`--probe` asks whether this system can host the interface at all**
//! ([`probe`]): with no daemon, a window is opened as the interface opens
//! one, in the light and then in the dark, asked to show at once, and
//! watched — whether it stayed hidden until its document loaded, what its
//! first frame and a settled frame painted, how large its page is when it is
//! asked to be smaller than the least, and whether its footer and its drawer
//! do what they are for in the system's own webview ([`Exercised`]) — the
//! drawer standing below the footer inside the window however much it holds
//! — and closed, so an
//! installer or a test can ask it of any machine with a display.
//!
//! **`--bench` is the interface measured** ([`bench()`], [`crate::bench`]):
//! for a test's install alone, the page handed the benchmark's half of it,
//! the first frame drawn after each show with the keyboard on the prompt
//! said — a witness waiting for it, so
//! its own work is never inside that frame — and the steps the standard input
//! asks for taken by the page and each one said.
//!
//! # What this answers (`NOCTUA.md §2.4`)
//!
//! The webview's message channel carries a closed set of messages
//! ([`said`]) and anything else is read as nothing; the webview loads the
//! one document this build wrote, from bytes this build embeds, loads and
//! connects to nothing else (`crate::page::POLICY`), is let to navigate
//! nowhere else, and writes nothing under the person's own directories. What the page says it shows ([`Witnessed`]) is
//! of a closed shape as well, runs nothing, and is printed for a test's
//! install alone. **What it does not answer:** a process running
//! as the same user, which can drive the interface through the CLI as the
//! person can, or inject into this one.

use core::time::Duration;
use std::time::Instant;

use nc_channel::found::Found;
use noctua_design::model::Mode;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};
use tao::platform::run_return::EventLoopExtRunReturn as _;
use tao::window::{Window, WindowBuilder};

use nc_ipc::alert::{Absence, Line, Offer, Run};

use crate::client::{Asker, Flow, Heard, Standing};
use crate::commands::Commands;
use crate::drawer::{Control, List};
use crate::footer::{Action, Context, Drawing};
use crate::keys::{Act, Keymap, key_of};
use crate::mirror::{Fact, Mirror, Region, Shell};
use crate::over::Pending;
use crate::theme::Theme;
use nc_schema::keys::Key;

/// The window's title, which a window list shows though the window draws no
/// title bar.
pub const TITLE: &str = "Noctua";

/// What the document says through the webview's message channel: a closed
/// set, each written one way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    /// `loaded`: the document and every sheet it links have loaded.
    Loaded,
    /// `drew`: the page drew a frame while its window was drawn out of
    /// sight, every face it asked for settled before it — said once, asked
    /// by `window.noctua.unseen` ([`draws_unseen`]).
    Drew,
    /// `scale <thousandths>`: how many device pixels one CSS pixel of the
    /// page is, in thousandths.
    Scale(u32),
    /// `first-frame <r> <g> <b> <a>`: what the page's background was at its
    /// first frame, read back as a pixel — said by a probe's observer alone.
    FirstFrame([u8; 4]),
    /// `settled <r> <g> <b> <a>`: the same, once everything has loaded and
    /// two more frames have been drawn — said by a probe's observer alone.
    Settled([u8; 4]),
    /// `viewport <width> <height>`: the page's size in CSS pixels once it
    /// changed — said by a probe's observer alone.
    Viewport(u32, u32),
    /// `action <command>`: a control was activated, the footer's
    /// [`Action`] whose command it names.
    Action(Action),
    /// `action <command>`: a control of the drawer's controls rail was
    /// activated, the [`Control`] whose command it names.
    Control(Control),
    /// `draft <text>`: an edit changed the prompt's text, which is
    /// everything after the word and its one space.
    Draft(String),
    /// `exercised <enhanced> <kept> <written> <rails> <capped> <pointed>
    /// <refused> <lined> <stayed> <asked>`, each `1` or `0`: what a probe's
    /// exercise of the footer, the drawer and what stands over them found
    /// (`EXERCISE`) — said by a probe's exercise alone.
    Exercised([bool; 10]),
    /// `leader down`: the page saw the Leader's chord go down.
    LeaderDown,
    /// `leader up`: one of the Leader's modifiers was let go while it was
    /// held, or the page was told of a hold whose modifiers were.
    LeaderUp,
    /// `key held <code> <chord>`: a key went down with the Leader's
    /// modifiers held, and the chord modifier as well where `1`.
    Held(Key, bool),
    /// `key menu <code>`: a key of the menu's table went down alone on the
    /// leader menu.
    InMenu(Key),
    /// `choose <list> <value>`: an option of a list was chosen — Enter, Space
    /// or a press.
    Choose(List, String),
    /// `send`, or `send <value>` with the option the keyboard is on in the
    /// list the prompt filters: the prompt was sent.
    Send(Option<String>),
    /// `active <list> <value>`: the keyboard moved to an option of a list.
    Active(List, String),
    /// `focus <region>`: the keyboard went to a part of the window — the
    /// prompt, the drawer, the sidebar, the info line or the modeline — or,
    /// given up to nothing, to the workspace area.
    Focus(Region),
    /// `escape`: Esc on the drawer, or on a prompt that filters a list.
    Escape,
    /// `hover <target>`, or `hover` alone: the system's own pointer moved
    /// onto what names that target, or onto nothing that names one.
    Hover(Option<String>),
    /// `scroll <page> <to>`: the box a page scrolls in settled this many CSS
    /// pixels from its top, the page by its identifier
    /// (`data-noctua-scrolls`).
    Scroll(u64, u32),
    /// `seen …`: what the page shows, as its witness says it — asked of a
    /// test's install alone ([`Witnessed`]).
    Seen(Witnessed),
    /// `answer <serial> confirm` or `answer <serial> decline`: the person's
    /// own press answered the question asked for the call held as that
    /// serial — confirmed where `true`.
    Answer(u64, bool),
    /// `action <word>`: the alert line's control was activated, the
    /// [`Offer`] its word names.
    Offer(Offer),
    /// `choose <page list> <value>`, `active <page list> <value>`,
    /// `action page:<place>:<press>` or `capture <name> [<chord>]`: a person
    /// chose in a list of a settings, a help or a dev page, walked to an
    /// entry of one, pressed one of its controls, or recorded a chord in one
    /// of its key captures (`crate::pages`).
    Page(crate::pages::Word),
    /// `activate <hook> <name>=<text>…`: a control of a plugin's surface was
    /// pressed — the surface and the pointer to its node its hook names
    /// ([`crate::surface::hook_of`]) — with the text each field of that
    /// surface held, by its input's name, each written as
    /// `encodeURIComponent` writes it.
    Activate {
        /// The surface.
        surface: String,
        /// The pointer to the node.
        node: String,
        /// Each field's input's name and its text.
        typed: Vec<(String, String)>,
    },
    /// `framed …`, `step …` or `stepped …`: what the page's half of the
    /// benchmark says, in a run with `--bench` alone ([`crate::bench`]).
    Bench(crate::bench::Heard),
}

/// What a page says it shows when the window asks it (`window.noctua.witness`
/// in [`crate::page::SCRIPT`]): asked, and printed, only for a test's install.
#[derive(Debug, Clone, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four facts a witness says of a page, each independent of the others: there is \
              no state they move through, so no machine to write"
)]
pub struct Witnessed {
    /// Its width and height in CSS pixels.
    pub page: (u32, u32),
    /// Whether every element drawn stands inside the window, or inside
    /// something that clips it, each way — **and whether every element of the
    /// question open holds all of what it draws across its own width**, none
    /// cutting off or scrolling sideways what it says, since what a question
    /// asks about is read whole or confirmed unread (`NOCTUA.md §11.1`): a box
    /// that clips sideways holds what it cuts off inside it, so the first
    /// half alone would count a call's arguments cut off as fitting.
    pub fits: bool,
    /// Whether every line of the footer stands wholly inside the window and
    /// inside every box that clips it: the footer's lines stay (§12.19).
    pub lines: bool,
    /// Whether every control can be reached, by a touch and by the keyboard.
    ///
    /// Every control drawn is at least `--noctua-target-min` each way, and
    /// every box that scrolls what it holds past what it shows is a stop of
    /// the keyboard or holds one.
    pub reachable: bool,
    /// Whether every seat's attribute changes how the element it is on is
    /// drawn, where the system's own seat is not in that state there.
    pub styled: bool,
    /// The part the system's own keyboard is in: `prompt`, `drawer`,
    /// `sidebar`, `info`, `modeline`, `workspace`, `elsewhere`, or `-` for
    /// none — on nothing, or on an element that can no longer take it, which
    /// the system's webview drops it from a moment later.
    pub keyboard: String,
    /// The parts that draw anything, of `footer`, `drawer`, `sidebar` and
    /// `workspace`, in that order.
    pub shows: Vec<String>,
    /// The question open, while one is: the serial of the call it asks
    /// about, and the middle of its control that confirms, in CSS pixels from
    /// the page's corner — which call it is, and where a test's own pointer
    /// presses it.
    pub asked: Option<(u64, (i32, i32))>,
    /// Whether the question open bears the mark of a call that cannot be
    /// undone.
    pub marked: bool,
    /// Every control of a plugin's surface the page draws, by its hook
    /// ([`crate::surface::hook`]), and its middle in CSS pixels from the
    /// page's corner — where a test's own pointer presses it.
    pub pressable: Vec<(String, (i32, i32))>,
    /// The document root's language and mode, as `<lang>/<mode>`: what the
    /// language and the appearance settings made it (`NOCTUA.md §12.15`).
    pub root: String,
    /// Every settings, help or dev page drawn, as `<place>:<what>`: the
    /// place's letter, `w` or `d`, and what the page says it shows
    /// (`crate::pages`).
    ///
    /// After a page that draws an entry whole beside its list comes `:1`
    /// where that column and its start stand wholly in view, `:0` where they
    /// do not, and `:-` where the column is not drawn; and after a column
    /// drawn, how far it is scrolled from its top and how far it can be, each
    /// as `:<pixels>` in CSS pixels.
    pub paged: Vec<String>,
    /// Every control of those pages, by what it is found by — an option as
    /// `<list>=<value>`, a `*` after it where it is the list's answer; a
    /// button by its action; a key capture as `capture=<name>` — and its
    /// middle in CSS pixels from the page's corner, below zero where a box
    /// scrolled it above the page or left of it.
    pub pageable: Vec<(String, (i32, i32))>,
    /// Every box drawn that scrolls a page, by the page it says it scrolls
    /// (`data-noctua-scrolls`) and how far from its top it is, in CSS pixels,
    /// in the order the page holds them.
    pub scrolled: Vec<(u64, u32)>,
    /// Every key the page draws by its label, and what a page says of its
    /// keys' labels and its warnings, each as `<kind>:<name>=<said>`: a
    /// leader menu's entry by the command it runs and its key's label, `menu`;
    /// a page's key capture by its name and each key cap's label in force,
    /// joined by `+`, `capture`, each label written as the hexadecimal code
    /// points of its characters joined by `.`; a page's capture, or the page,
    /// with how many warnings are drawn under it, `warned`; and a page that
    /// says its keys are labelled as a US board labels them, `labels:page=us`
    /// (`NOCTUA.md §12.8`, §12.9).
    pub labelled: Vec<String>,
    /// Every seat's state on the page, as `<seat>:<state>:<where>`: the
    /// seat's number, `hover`, `focus`, `active` or `drag`, and the target the
    /// element it is on names, or the part that element is in.
    pub seats: Vec<String>,
}

/// The parts of the page a witness says draw anything, in their order.
const PARTS: [&str; 6] = [
    "footer",
    "drawer",
    "sidebar",
    "workspace",
    "alert",
    "question",
];

/// The parts the system's own keyboard may be said to be in: one the state
/// names, the question asked or the alert line's control, which stand over
/// every part, or anywhere else, or nothing.
const KEYBOARDS: [&str; 10] = [
    "prompt",
    "drawer",
    "sidebar",
    "info",
    "modeline",
    "workspace",
    "question",
    "alert",
    "elsewhere",
    "-",
];

/// The states a seat may be said to be in.
const STATES: [&str; 5] = ["hover", "focus", "active", "drag", "option"];

/// A middle in CSS pixels, written `<across>,<down>`.
///
/// **Each is below zero where it is left of the page's corner or above it**,
/// as the middle of a control a box scrolled out of view is: a list walked
/// down, its first options above the page's top.
fn middle_of(written: &str) -> Option<(i32, i32)> {
    let (across, down) = written.split_once(',')?;
    Some((signed(across)?, signed(down)?))
}

/// A whole number as [`number`] reads one, with a `-` before it where it is
/// below zero.
fn signed(word: &str) -> Option<i32> {
    match word.strip_prefix('-') {
        Some(digits) => number::<i32>(digits).map(|magnitude| -magnitude),
        None => number(word),
    }
}

/// The controls of the surfaces a witness says the page draws, written
/// `<hook>@<across>,<down>` and joined by `;`, or `-` for none: each hook one
/// [`crate::surface::hook_of`] reads, and no more of them than a tree holds
/// nodes.
fn pressable_of(written: &str) -> Option<Vec<(String, (i32, i32))>> {
    if written == "-" {
        return Some(Vec::new());
    }
    let pressable = written
        .split(';')
        .map(|one| {
            let (hook, middle) = one.split_once('@')?;
            crate::surface::hook_of(hook)?;
            Some((hook.to_owned(), middle_of(middle)?))
        })
        .collect::<Option<Vec<_>>>()?;
    (u32::try_from(pressable.len()).ok()? <= nc_catalog::KERNEL.ui_tree_nodes).then_some(pressable)
}

/// The document root's language and mode, as a witness writes them, where
/// they are a locale's tag and `light` or `dark`.
fn root_of(written: &str) -> Option<String> {
    let (lang, mode) = written.split_once('/')?;
    (nc_catalog::Locale::ALL
        .iter()
        .any(|locale| locale.tag() == lang)
        && ["light", "dark"].contains(&mode))
    .then(|| written.to_owned())
}

/// Whether `word` is what a page's control is found by, as a witness writes
/// it: letters, digits and `._:/=*+-`, of at most 160.
fn is_pageable(word: &str) -> bool {
    !word.is_empty()
        && word.len() <= 160
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._:/=*+-".contains(&byte))
}

/// The most controls of the pages a witness says the page draws.
///
/// It stands above what any list of the catalog's draws, as
/// `a_witness_reads_every_control_a_list_of_the_catalogs_draws` holds of
/// each.
const PAGEABLE_MAX: usize = 1024;

/// The pages a witness says the page draws, and the controls of them, each
/// by what it is found by and its middle.
type Paged = (Vec<String>, Vec<(String, (i32, i32))>);

/// The pages a witness says the page draws, written `<place>:<what>` and
/// joined by `,`, or `-` for none, and the controls of them, written
/// `<found by>@<across>,<down>` and joined by `;`, or `-`.
fn paged_of(paged: &str, pageable: &str) -> Option<Paged> {
    let paged: Vec<String> = if paged == "-" {
        Vec::new()
    } else {
        paged
            .split(',')
            .map(|one| {
                let (place, what) = one.split_once(':')?;
                (["w", "d"].contains(&place) && is_target(what)).then(|| one.to_owned())
            })
            .collect::<Option<Vec<_>>>()?
    };
    let pageable: Vec<(String, (i32, i32))> = if pageable == "-" {
        Vec::new()
    } else {
        pageable
            .split(';')
            .map(|one| {
                let (found, middle) = one.rsplit_once('@')?;
                is_pageable(found).then_some(())?;
                Some((found.to_owned(), middle_of(middle)?))
            })
            .collect::<Option<Vec<_>>>()?
    };
    (paged.len() <= 2 && pageable.len() <= PAGEABLE_MAX).then_some((paged, pageable))
}

/// What a witness's words say, where they are what one says: its size, four
/// bits, the keyboard, the parts, the question open — its serial and the
/// middle of its confirming control — or `-`, the controls of the surfaces
/// drawn, and at most five states of each seat the kernel allows, each word
/// of its closed shape.
fn witnessed(words: &[&str]) -> Option<Witnessed> {
    let [
        width,
        height,
        fits,
        lines,
        reachable,
        styled,
        keyboard,
        shows,
        asked,
        pressable,
        root,
        paged,
        pageable,
        scrolled,
        labelled,
        seats @ ..,
    ] = words
    else {
        return None;
    };
    let root = root_of(root)?;
    let scrolled = scrolled_of(scrolled)?;
    let labelled = labelled_of(labelled)?;
    let (paged, pageable) = paged_of(paged, pageable)?;
    let (asked, marked) = if *asked == "-" {
        (None, false)
    } else {
        let (serial, middle) = asked.split_once('@')?;
        let (serial, marked) = serial
            .strip_suffix('!')
            .map_or((serial, false), |serial| (serial, true));
        (Some((number(serial)?, middle_of(middle)?)), marked)
    };
    let pressable = pressable_of(pressable)?;
    let shows: Vec<String> = if *shows == "-" {
        Vec::new()
    } else {
        shows.split(',').map(str::to_owned).collect()
    };
    let ordered = shows
        .iter()
        .map(|part| PARTS.iter().position(|known| known == part))
        .collect::<Option<Vec<usize>>>()?;
    let seats_max = usize::try_from(nc_catalog::KERNEL.shell_seats_max).ok()? * STATES.len();
    let seats = seats
        .iter()
        .map(
            |seat| match seat.split(':').collect::<Vec<_>>().as_slice() {
                [id, state, rest @ ..] if number::<u64>(id).is_some() && STATES.contains(state) => {
                    let place = rest.join(":");
                    is_target(&place).then(|| (*seat).to_owned())
                }
                _ => None,
            },
        )
        .collect::<Option<Vec<String>>>()?;
    (ordered.windows(2).all(|pair| pair[0] < pair[1])
        && KEYBOARDS.contains(keyboard)
        && seats.len() <= seats_max)
        .then(|| {
            Some(Witnessed {
                page: (number(width)?, number(height)?),
                fits: bit(fits)?,
                lines: bit(lines)?,
                reachable: bit(reachable)?,
                styled: bit(styled)?,
                keyboard: (*keyboard).to_owned(),
                shows,
                asked,
                marked,
                pressable,
                root,
                paged,
                pageable,
                scrolled,
                labelled,
                seats,
            })
        })
        .flatten()
}

/// The most keys and warnings a witness says a page draws: every key of the
/// vocabulary in a capture, in each of the four kinds, with room to spare.
const LABELLED_MAX: usize = 512;

/// What a witness says of the keys a page draws by their labels, `written`
/// ([`Witnessed::labelled`]): `-` for none, or each `<kind>:<name>=<said>`
/// joined by `;` — the kind one of four, the name a command's, a capture's or
/// `page`, and what is said labels in hexadecimal for `menu` and `capture`, a
/// count for `warned` and `us` for `labels` — each held to a bound; nothing
/// for any other shape.
fn labelled_of(written: &str) -> Option<Vec<String>> {
    if written == "-" {
        return Some(Vec::new());
    }
    let said = written
        .split(';')
        .map(|one| {
            let (kind, rest) = one.split_once(':')?;
            let (name, said) = rest.split_once('=')?;
            let named = !name.is_empty()
                && name.len() <= VALUE_BYTES_MAX
                && name
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b".-_".contains(&byte));
            let said_well = match kind {
                "menu" | "capture" => {
                    said.len() <= VALUE_BYTES_MAX
                        && said.bytes().all(|byte| {
                            (byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
                                || b".+".contains(&byte)
                        })
                }
                "warned" => number::<u32>(said).is_some(),
                "labels" => said == "us",
                _ => false,
            };
            (named && said_well).then(|| one.to_owned())
        })
        .collect::<Option<Vec<String>>>()?;
    (said.len() <= LABELLED_MAX).then_some(said)
}

/// The most boxes that scroll a page a witness says: the workspace area's,
/// the drawer's content, and the registries page's list in either.
const SCROLLED_MAX: usize = 4;

/// The boxes that scroll a page a witness says, written `<page>@<pixels>` and
/// joined by `,`, or `-` for none: each page an identifier and each place a
/// whole number of pixels, and no more of them than [`SCROLLED_MAX`].
fn scrolled_of(written: &str) -> Option<Vec<(u64, u32)>> {
    if written == "-" {
        return Some(Vec::new());
    }
    let scrolled = written
        .split(',')
        .map(|one| {
            let (page, at) = one.split_once('@')?;
            Some((crate::drawer::identifier(page)?, number(at)?))
        })
        .collect::<Option<Vec<_>>>()?;
    (scrolled.len() <= SCROLLED_MAX).then_some(scrolled)
}

/// What the system says of a window, and what the window knows of the
/// question it draws, as a test's install prints it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "facts a test's install is told of a window, each independent of the others: \
              there is no state they move through, so no machine to write"
)]
pub struct Windowed {
    /// Whether it is shown.
    pub shown: bool,
    /// Whether it draws the system's decorations.
    pub decorated: bool,
    /// Where its corner is, in the system's logical pixels, where the system
    /// says.
    pub at: Option<(i64, i64)>,
    /// Whether it is attached as the desktop its daemon started.
    pub attached: bool,
    /// Whether the question it draws asks about a call of its own
    /// (`crate::over::here`), and so says it was asked in this window.
    pub here: bool,
    /// Whether it holds the system's focus, as it acts on that focus
    /// ([`SystemFocus::holds`]): still while a loss waits out
    /// [`away_after`].
    pub focused: bool,
    /// Whether the last it said of seat 1's keyboard was that it left.
    ///
    /// That word is [`away_said`]'s, said where the state held the keyboard
    /// in the window as it acted on a loss of the system's focus; taking the
    /// focus back ends it.
    pub left: bool,
    /// How many of the screen's pixels one CSS pixel of its page is, in
    /// thousandths, as the page said it: what a test's press turns a place
    /// in the page into a place on the screen by.
    pub scale: Option<u32>,
}

/// The line a test's install prints of what its window and its page show:
/// what the system says of the window, the `drawn` digest of what its page
/// holds ([`crate::footer::Drawing::digest`]), and what the page's witness
/// says, each a `name=value` word.
#[must_use]
pub fn witnessed_line(window: Windowed, drawn: u64, seen: &Witnessed) -> String {
    let bit = |held: bool| if held { '1' } else { '0' };
    let listed = |words: &[String]| {
        if words.is_empty() {
            "-".to_owned()
        } else {
            words.join(",")
        }
    };
    let at = window
        .at
        .map_or_else(|| "-".to_owned(), |(x, y)| format!("{x},{y}"));
    let scale = window
        .scale
        .map_or_else(|| "-".to_owned(), |scale| scale.to_string());
    let mark = if seen.marked { "!" } else { "" };
    let asked = seen.asked.map_or_else(
        || "-".to_owned(),
        |(serial, (x, y))| format!("{serial}{mark}@{x},{y}"),
    );
    let placed = |controls: &[(String, (i32, i32))]| {
        if controls.is_empty() {
            "-".to_owned()
        } else {
            controls
                .iter()
                .map(|(found, (x, y))| format!("{found}@{x},{y}"))
                .collect::<Vec<_>>()
                .join(";")
        }
    };
    let pressable = placed(&seen.pressable);
    let pageable = placed(&seen.pageable);
    let scrolled = if seen.scrolled.is_empty() {
        "-".to_owned()
    } else {
        seen.scrolled
            .iter()
            .map(|(page, at)| format!("{page}@{at}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    format!(
        "witnessed shown={} decorated={} attached={} here={} focused={} left={} at={at} \
         scale={scale} \
         drawn={drawn:016x} page={}x{} fits={} lines={} reachable={} styled={} keyboard={} \
         shows={} asked={asked} \
         pressable={pressable} root={} paged={} pageable={pageable} scrolled={scrolled} \
         labelled={} seats={}",
        bit(window.shown),
        bit(window.decorated),
        bit(window.attached),
        bit(window.here),
        bit(window.focused),
        bit(window.left),
        seen.page.0,
        seen.page.1,
        bit(seen.fits),
        bit(seen.lines),
        bit(seen.reachable),
        bit(seen.styled),
        seen.keyboard,
        listed(&seen.shows),
        seen.root,
        listed(&seen.paged),
        if seen.labelled.is_empty() {
            "-".to_owned()
        } else {
            seen.labelled.join(";")
        },
        listed(&seen.seats),
    )
}

/// The most bytes the value of an option the page says may hold: a
/// registered command's name, or a parameter's or a value's word.
const VALUE_BYTES_MAX: usize = 256;

/// `rest`, the value of an option, where it is one: a text of at most
/// [`VALUE_BYTES_MAX`] bytes holding no control character.
fn value(rest: &str) -> Option<String> {
    (!rest.is_empty() && rest.len() <= VALUE_BYTES_MAX && !rest.chars().any(char::is_control))
        .then(|| rest.to_owned())
}

/// The list `rest` names first, and the option's value after one space.
fn option(rest: &str) -> Option<(List, String)> {
    let (list, rest) = rest.split_once(' ')?;
    Some((List::of(list)?, value(rest)?))
}

/// The list of a page `rest` names first — its place and its part — and the
/// entry's value after one space.
fn page_option(rest: &str) -> Option<(crate::mirror::Place, crate::pages::Part, String)> {
    let (list, rest) = rest.split_once(' ')?;
    let (place, part) = crate::pages::listed(list)?;
    Some((place, part, value(rest)?))
}

/// What `capture`'s words after it, `rest`, say: the name of a key capture a
/// setting's page drew, and the chord it recorded after one space — none, for
/// one emptied; nothing for words of any other shape.
fn captured(rest: &str) -> Option<Said> {
    let (name, chord) = rest.split_once(' ').unwrap_or((rest, ""));
    let (place, path) = crate::pages::captured_of(name)?;
    crate::pages::is_a_chord(chord).then(|| {
        Said::Page(crate::pages::Word::Captured {
            place,
            path,
            chord: chord.to_owned(),
        })
    })
}

/// A number written in ASCII digits alone, of at most ten.
fn number<T: core::str::FromStr>(word: &str) -> Option<T> {
    (!word.is_empty() && word.len() <= 10 && word.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| word.parse().ok())
        .flatten()
}

/// A bit written as `1` or `0`.
fn bit(word: &str) -> Option<bool> {
    match word {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// Four channels written as numbers each of one byte.
fn channels(words: &[&str]) -> Option<[u8; 4]> {
    match words {
        [red, green, blue, alpha] => {
            Some([number(red)?, number(green)?, number(blue)?, number(alpha)?])
        }
        _ => None,
    }
}

/// `word` as `encodeURIComponent` wrote it, read back: each `%` and the two
/// hexadecimal digits after it the byte they name, every other character
/// itself, and the bytes UTF-8; nothing for a `%` without two such digits, or
/// bytes that are no UTF-8.
fn decoded(word: &str) -> Option<String> {
    let bytes = word.as_bytes();
    let mut read = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        if *byte == b'%' {
            let pair = bytes.get(at + 1..at + 3)?;
            if !pair.iter().all(u8::is_ascii_hexdigit) {
                return None;
            }
            read.push(u8::from_str_radix(core::str::from_utf8(pair).ok()?, 16).ok()?);
            at += 3;
        } else {
            read.push(*byte);
            at += 1;
        }
    }
    String::from_utf8(read).ok()
}

/// The most bytes the texts of a press's fields hold together: half of what
/// one dispatch carries, since canonical JSON may write a byte as two.
const TYPED_BYTES_MAX: u64 = nc_catalog::KERNEL.payload_bytes / 2;

/// What `activate`'s words after it, `rest`, say: the hook of a surface's
/// control ([`crate::surface::hook_of`]), then each field of its surface as
/// its input's name and its text, `<name>=<text>`, each written as
/// `encodeURIComponent` writes it — each name an input's as the kernel holds
/// one and named once, no more of them than a tree holds nodes, and their
/// texts within [`TYPED_BYTES_MAX`] together; nothing for words of any other
/// shape. **A text's own length is the kernel's to judge**, against the
/// input's bound, so a refusal of it is said on the info line rather than a
/// press read as nothing.
fn activated(rest: &str) -> Option<Said> {
    let mut words = rest.split(' ');
    let (surface, node) = crate::surface::hook_of(words.next()?)?;
    let mut typed: Vec<(String, String)> = Vec::new();
    let mut bytes = 0_u64;
    for word in words {
        let (name, text) = word.split_once('=')?;
        let (name, text) = (decoded(name)?, decoded(text)?);
        if !crate::surface::is_a_name(&name) || typed.iter().any(|(had, _)| *had == name) {
            return None;
        }
        bytes = bytes.checked_add(u64::try_from(text.len()).ok()?)?;
        typed.push((name, text));
    }
    (bytes <= TYPED_BYTES_MAX
        && u32::try_from(typed.len()).ok()? <= nc_catalog::KERNEL.ui_tree_nodes)
        .then_some(Said::Activate {
            surface,
            node,
            typed,
        })
}

/// What `flow`'s words after it, `rest`, say: a flow of small tasks a page
/// draws, by its name ([`crate::pages::flow_of`]), then `draft` or `finish`
/// and each control of its task as its name and its text, `<name>=<text>`,
/// each written as `encodeURIComponent` writes it — each name one the flow's
/// place gives a control ([`crate::pages::control_of`]) and named once, no
/// more of them than a flow has tasks, their names and texts within
/// `shell_flow_bytes` together — or `go` and a task's number; nothing for
/// words of any other shape.
fn flowed(rest: &str) -> Option<Said> {
    use crate::pages::Flowed;
    let mut words = rest.split(' ');
    let place = crate::pages::flow_of(words.next()?)?;
    let act = match words.next()? {
        "go" => {
            let task = number(words.next()?)?;
            if words.next().is_some() {
                return None;
            }
            Flowed::Go(task)
        }
        act @ ("draft" | "finish") => {
            let mut typed: Vec<(String, String)> = Vec::new();
            let mut bytes = 0_u64;
            for word in words {
                let (name, text) = word.split_once('=')?;
                let control = crate::pages::control_of(place, &decoded(name)?)?;
                let text = decoded(text)?;
                if typed.iter().any(|(had, _)| *had == control) {
                    return None;
                }
                bytes = bytes.checked_add(u64::try_from(control.len() + text.len()).ok()?)?;
                typed.push((control, text));
            }
            if bytes > nc_catalog::KERNEL.shell_flow_bytes
                || u32::try_from(typed.len()).ok()? > nc_catalog::KERNEL.shell_flow_tasks_max
            {
                return None;
            }
            if act == "draft" {
                Flowed::Draft(typed)
            } else {
                Flowed::Finish(typed)
            }
        }
        _ => return None,
    };
    Some(Said::Page(crate::pages::Word::Flow { place, act }))
}

/// What `message`, from the webview's channel, says; nothing for a message
/// of any other shape — the words are split at single spaces, and nothing
/// else separates or surrounds them, but for a draft, whose text is the
/// whole of the message after its word and one space.
#[must_use]
pub fn said(message: &str) -> Option<Said> {
    if let Some(text) = message
        .strip_prefix(crate::page::DRAFT)
        .and_then(|rest| rest.strip_prefix(' '))
    {
        return Some(Said::Draft(text.to_owned()));
    }
    if let Some(rest) = message.strip_prefix("activate ") {
        return activated(rest);
    }
    if let Some(rest) = message.strip_prefix("flow ") {
        return flowed(rest);
    }
    if let Some(rest) = message.strip_prefix("choose ") {
        if let Some((place, part, value)) = page_option(rest) {
            return Some(Said::Page(crate::pages::Word::Picked {
                place,
                part,
                value,
            }));
        }
        return option(rest).map(|(list, value)| Said::Choose(list, value));
    }
    if let Some(rest) = message.strip_prefix("active ") {
        if let Some((_, _, value)) = page_option(rest) {
            return Some(Said::Page(crate::pages::Word::Walked(value)));
        }
        return option(rest).map(|(list, value)| Said::Active(list, value));
    }
    if let Some(rest) = message.strip_prefix("capture ") {
        return captured(rest);
    }
    if let Some(rest) = message.strip_prefix("send ") {
        return value(rest).map(|value| Said::Send(Some(value)));
    }
    let words: Vec<&str> = message.split(' ').collect();
    match words.as_slice() {
        [action, command] if *action == crate::page::ACTION => Action::of(command)
            .map(Said::Action)
            .or_else(|| Control::of(command).map(Said::Control))
            .or_else(|| crate::over::offer_of(command).map(Said::Offer))
            .or_else(|| {
                crate::pages::pressed_of(command)
                    .map(|(place, press)| Said::Page(crate::pages::Word::Pressed { place, press }))
            }),
        ["answer", serial, "confirm"] => number(serial).map(|serial| Said::Answer(serial, true)),
        ["answer", serial, "decline"] => number(serial).map(|serial| Said::Answer(serial, false)),
        [loaded] if *loaded == crate::page::LOADED => Some(Said::Loaded),
        [drew] if *drew == crate::page::DREW => Some(Said::Drew),
        [scale, thousandths] if *scale == crate::page::SCALE => {
            number(thousandths).map(Said::Scale)
        }
        ["first-frame", rest @ ..] => channels(rest).map(Said::FirstFrame),
        ["settled", rest @ ..] => channels(rest).map(Said::Settled),
        ["viewport", width, height] => Some(Said::Viewport(number(width)?, number(height)?)),
        [
            "exercised",
            enhanced,
            kept,
            written,
            rails,
            capped,
            pointed,
            refused,
            lined,
            stayed,
            asked,
        ] => Some(Said::Exercised([
            bit(enhanced)?,
            bit(kept)?,
            bit(written)?,
            bit(rails)?,
            bit(capped)?,
            bit(pointed)?,
            bit(refused)?,
            bit(lined)?,
            bit(stayed)?,
            bit(asked)?,
        ])),
        ["send"] => Some(Said::Send(None)),
        ["escape"] => Some(Said::Escape),
        ["leader", "down"] => Some(Said::LeaderDown),
        ["leader", "up"] => Some(Said::LeaderUp),
        ["key", "held", code, chord] => Some(Said::Held(key_of(code)?, bit(chord)?)),
        ["key", "menu", code] => key_of(code).map(Said::InMenu),
        ["focus", "prompt"] => Some(Said::Focus(Region::Prompt)),
        ["focus", "drawer"] => Some(Said::Focus(Region::Drawer)),
        ["focus", "sidebar"] => Some(Said::Focus(Region::Sidebar)),
        ["focus", "info"] => Some(Said::Focus(Region::Info)),
        ["focus", "modeline"] => Some(Said::Focus(Region::Modeline)),
        ["focus", "workspace"] => Some(Said::Focus(Region::Workspace)),
        ["scroll", page, to] => Some(Said::Scroll(crate::drawer::identifier(page)?, number(to)?)),
        ["hover"] => Some(Said::Hover(None)),
        ["hover", target] => is_target(target).then(|| Said::Hover(Some((*target).to_owned()))),
        ["seen", rest @ ..] => witnessed(rest).map(Said::Seen),
        ["framed" | "step" | "stepped", ..] => crate::bench::heard(&words).map(Said::Bench),
        _ => None,
    }
}

/// What reaches the event loop from outside it.
#[derive(Debug)]
pub enum Arrived {
    /// The document of the window opened `window`-th said something.
    Said {
        /// Which window, counting from 0 in the order they were opened.
        window: usize,
        /// What it said.
        said: Said,
    },
    /// What following the daemon heard.
    Heard(Heard),
    /// The daemon answered the note in flight: taken, or refused.
    Told(bool),
    /// The system's registration heard the Leader go down.
    Pressed,
    /// `WebKit` painted the page of the window drawn out of sight whole and
    /// presented that drawing, as it was asked once the page said it drew
    /// there (`nc_platform::webview::repaint`).
    Repainted,
    /// Asking the system for the Leader was refused, or the registration
    /// held stopped delivering, as the info line says it.
    Unheard(String),
    /// The registry, asked in each locale: the commands the list shows.
    Registry(Commands),
    /// What the asking connection is to its daemon, once that changed.
    Standing(Standing),
    /// The call held as this serial, as `confirmations.read` answered it;
    /// none where the kernel holds none as it any longer.
    Held(u64, Option<Pending>),
    /// The answer sent for the call held as this serial: whether the daemon
    /// took it.
    Settled(u64, bool),
    /// What `surfaces.read` came to for the surface it names.
    Surface(String, Surfaced),
    /// The page asked for the picture of a blob, by its hash.
    Image(crate::assets::Imaging),
    /// What `surfaces.image.read` came to for a blob: its picture, or none
    /// where it was refused or no daemon answered.
    Imaged(String, Option<crate::assets::Picture>),
    /// What a read a settings or a dev page shows came to, for the page of
    /// that identifier drawn in that place: answered, refused, or none where
    /// no daemon answered.
    Read {
        /// Where the page is drawn.
        place: crate::mirror::Place,
        /// The page.
        page: u64,
        /// The read.
        command: String,
        /// What it came to.
        read: Option<Result<nc_canon::Value, nc_ipc::Refusal>>,
    },
    /// A command the window ran has ended, whatever came of it: what a page
    /// shows may have moved.
    Ran {
        /// The command.
        command: String,
        /// Its refusal, as the info line said it; none where it was not
        /// refused.
        refused: Option<String>,
    },
    /// A run with `--bench` was asked on its standard input to take steps
    /// ([`crate::bench::Asked`]).
    Bench(crate::bench::Asked),
    /// The moment the loop asked to be woken at has come ([`woken_at`]):
    /// nothing to take — the turn it starts does what the moment is for.
    Woken,
}

/// What `surfaces.read` came to for one surface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Surfaced {
    /// It answered, this.
    Answered(nc_canon::Value),
    /// The kernel refused it: no surface of that identifier is open.
    Refused,
    /// No daemon answered, and the read is asked again at the next state.
    Unasked,
}

/// Why no window was opened.
#[derive(Debug)]
pub enum Unopened {
    /// The system refused the window.
    Window(tao::error::OsError),
    /// The window was built, and its webview was not.
    Webview(nc_platform::webview::Unbuilt),
    /// A thread a connection to the daemon runs on was not started.
    Thread(std::io::Error),
    /// The folder a probe's webview keeps its own in was not made.
    Profile(std::io::Error),
    /// A benchmark was asked of an install that is no test's
    /// ([`bench()`]).
    Unbenched,
}

impl core::fmt::Display for Unopened {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Window(error) => write!(formatter, "the system refused a window: {error}"),
            Self::Webview(unbuilt) => write!(formatter, "a window was built, and {unbuilt}"),
            Self::Thread(error) => write!(
                formatter,
                "a thread a connection to the daemon runs on was not started: {error}"
            ),
            Self::Profile(error) => write!(
                formatter,
                "the folder a probe's webview keeps its own in was not made: {error}"
            ),
            Self::Unbenched => formatter.write_str(
                "the benchmark measures a test's install alone, one relocated under a \
                 namespace, and the install beside this executable is not one",
            ),
        }
    }
}

impl core::error::Error for Unopened {}

/// The least a window is, in CSS pixels: the catalog's
/// `shell_window_min_width` × `shell_window_min_height` (§12.19).
#[must_use]
pub fn least() -> LogicalSize<f64> {
    LogicalSize::new(
        f64::from(nc_catalog::KERNEL.shell_window_min_width),
        f64::from(nc_catalog::KERNEL.shell_window_min_height),
    )
}

/// `asked`, made at least `least` in each dimension: the size this process
/// asks a window for when it is asked for `asked`.
#[must_use]
pub fn at_least(asked: LogicalSize<f64>, least: LogicalSize<f64>) -> LogicalSize<f64> {
    LogicalSize::new(asked.width.max(least.width), asked.height.max(least.height))
}

/// The least size of a window, in the system's logical pixels, whose page is
/// at least `least` CSS pixels, when one CSS pixel is `thousandths` device
/// pixels and one logical pixel `scale_factor` of them — rounded up to whole
/// pixels; `least` itself for a scale that is no number above zero.
///
/// **A system may scale a page by more than its own scale factor**:
/// `WebKitGTK` scales it by the screen's resolution over 96 as well, so a
/// window 320 logical pixels wide on a screen of 100 dots an inch holds a
/// page 307 CSS pixels wide.
#[must_use]
pub fn fitted(least: LogicalSize<f64>, thousandths: u32, scale_factor: f64) -> LogicalSize<f64> {
    let ratio = f64::from(thousandths) / 1000.0 / scale_factor;
    if !(ratio.is_finite() && ratio > 0.0) {
        return least;
    }
    LogicalSize::new((least.width * ratio).ceil(), (least.height * ratio).ceil())
}

/// Whether `address` is one the webview may navigate to: under `origin`, the
/// custom protocol's root, which ends in `/`.
#[must_use]
pub fn within(origin: &str, address: &str) -> bool {
    origin.ends_with('/') && address.starts_with(origin)
}

/// A window and the webview in it.
pub struct Opened {
    /// The window.
    pub window: Window,
    /// The webview, which lives as long as the window shows it.
    webview: wry::WebView,
    /// What the webview keeps of its own (`nc_platform::webview::Kept`),
    /// held as long as the webview and dropped after it.
    kept: nc_platform::webview::Kept,
    /// The theme it is drawn in.
    pub theme: Theme,
    /// Whether the system preferred the dark mode when the window opened,
    /// which a mode left to the system resolves to.
    system_dark: bool,
    /// The least the window is, in logical pixels: the catalog's least,
    /// fitted to the page's scale once the page has said it ([`fitted`]).
    least: LogicalSize<f64>,
    /// How many device pixels one CSS pixel of the page is, in thousandths,
    /// once the page has said it.
    thousandths: Option<u32>,
    /// The size in CSS pixels the interface's state last asked the window's
    /// page to be, once it asked one.
    asked: Option<LogicalSize<f64>>,
    /// What the page holds of the footer, and what brings it to the state.
    pub drawing: Drawing,
    /// Whether its webview draws while its window is covered — `WebKit`'s
    /// window occlusion detection turned off, on macOS alone
    /// (`nc_platform::webview::unoccluded`) — so the window can be drawn out
    /// of sight before its first show ([`draws_unseen`]).
    unoccluded: bool,
    /// The window drawn out of sight, and since when, until it is put away.
    unseen: Option<(nc_platform::webview::Unseen, Instant)>,
    /// Whether `WebKit` was asked to repaint the page of the window drawn
    /// out of sight once its page said it drew there, and has not said yet
    /// that it did (`nc_platform::webview::repaint`).
    repainting: bool,
}

impl Opened {
    /// Whether the window is shown to a person: ordered in by its system,
    /// and not drawn out of sight ([`draws_unseen`]), which a person never
    /// sees and the state never asked for.
    #[must_use]
    pub fn shown(&self) -> bool {
        self.window.is_visible() && self.unseen.is_none()
    }

    /// Runs each of `scripts` in the page, in order.
    pub fn send(&self, scripts: Vec<String>) {
        for script in scripts {
            // A page that cannot run it has gone with its window.
            let _ = self.webview.evaluate_script(&script);
        }
    }

    /// The window's least size fitted to a page whose CSS pixel is
    /// `thousandths` device pixels, so its page is never smaller than the
    /// catalog's least; a window already smaller is made that size. A scale
    /// the page had not said before sizes the window again to the CSS pixels
    /// the state asked for, which a system scaling its page by more than its
    /// own factor would otherwise draw at another size.
    pub fn fit(&mut self, thousandths: u32) {
        let scale_factor = self.window.scale_factor();
        let rescaled = self.thousandths.replace(thousandths) != Some(thousandths);
        let fitted = fitted(least(), thousandths, scale_factor);
        if fitted != self.least {
            self.least = fitted;
            self.window.set_min_inner_size(Some(fitted));
            let inner = self.window.inner_size().to_logical::<f64>(scale_factor);
            if inner.width < fitted.width || inner.height < fitted.height {
                self.window.set_inner_size(at_least(inner, fitted));
            }
        }
        if rescaled && let Some(asked) = self.asked {
            self.resize(self.logical(asked));
        }
    }

    /// The window asked for `asked`, made its least where it falls short:
    /// the one way this process sizes a window.
    pub fn resize(&self, asked: LogicalSize<f64>) {
        self.window.set_inner_size(at_least(asked, self.least));
    }

    /// The size in logical pixels whose page is `css` CSS pixels, at the
    /// scale the page said; `css` itself before it said one.
    fn logical(&self, css: LogicalSize<f64>) -> LogicalSize<f64> {
        self.thousandths.map_or(css, |thousandths| {
            fitted(css, thousandths, self.window.scale_factor())
        })
    }

    /// The window sized so its page is `css` CSS pixels, as the interface's
    /// state asks (`window.resize`), through [`Opened::resize`], which never
    /// makes it less than its least.
    pub fn size_to(&mut self, css: LogicalSize<f64>) {
        self.asked = Some(css);
        self.resize(self.logical(css));
    }

    /// The window's corner put at `place`, in the system's logical pixels,
    /// as the interface's state asks (`window.move`).
    pub fn place_at(&self, place: LogicalPosition<f64>) {
        self.window.set_outer_position(place);
    }

    /// The window drawn in `mode`, the system's resolved to the mode the
    /// system preferred when it opened: the window told it, and the webview
    /// painting the page's colour in it — whether the theme moved, so the
    /// caller stamps it on the document's root.
    pub fn retheme(&mut self, mode: Mode) -> bool {
        let theme = Theme::chosen(mode, self.theme.palette(), self.system_dark);
        if theme == self.theme {
            return false;
        }
        self.theme = theme;
        self.window.set_theme(Some(if theme.is_dark() {
            tao::window::Theme::Dark
        } else {
            tao::window::Theme::Light
        }));
        if let Some([red, green, blue]) = theme.backdrop() {
            // A webview that cannot be painted keeps the colour it had.
            let _ = self
                .webview
                .set_background_color((red, green, blue, u8::MAX));
        }
        true
    }
}

/// What the interface's state asks of a window that the window has not
/// applied yet: `wanted`, where it is something and not `applied`; nothing
/// where it is what was applied, and nothing where the state asks nothing,
/// which leaves the window as it is.
#[must_use]
pub fn asked_anew<T: Copy + PartialEq>(wanted: Option<T>, applied: Option<T>) -> Option<T> {
    wanted.filter(|wanted| Some(*wanted) != applied)
}

impl core::fmt::Debug for Opened {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("Opened")
            .field("window", &self.window.id())
            .field("webview", &self.webview.id())
            .field("kept", &self.kept)
            .field("theme", &self.theme)
            .field("system_dark", &self.system_dark)
            .field("least", &self.least)
            .field("thousandths", &self.thousandths)
            .field("asked", &self.asked)
            .field("drawing", &self.drawing)
            .field("unoccluded", &self.unoccluded)
            .field("unseen", &self.unseen)
            .field("repainting", &self.repainting)
            .finish()
    }
}

/// What a probe's observer says, from the first moment of the document: the
/// page's background at its first frame and once settled, each painted into
/// a canvas of one pixel and read back (`NOCTUA.md §9.6`, lesson 5), and the
/// page's size whenever it changes; and every load the document's policy
/// refuses, kept for the exercise (`EXERCISE`) to read.
const OBSERVES: &str = "(() => {\
    const refused = [];\
    window.noctuaRefused = refused;\
    document.addEventListener('securitypolicyviolation', (event) => refused.push(event.blockedURI));\
    const background = () => getComputedStyle(document.documentElement).backgroundColor;\
    const say = (word, colour) => {\
        const canvas = document.createElement('canvas');\
        canvas.width = 1;\
        canvas.height = 1;\
        const context = canvas.getContext('2d');\
        context.fillStyle = colour;\
        context.fillRect(0, 0, 1, 1);\
        window.ipc.postMessage(word + ' ' + Array.from(context.getImageData(0, 0, 1, 1).data).join(' '));\
    };\
    requestAnimationFrame(() => say('first-frame', background()));\
    window.addEventListener('load', () => requestAnimationFrame(() =>\
        requestAnimationFrame(() => say('settled', background()))));\
    window.addEventListener('resize', () =>\
        window.ipc.postMessage('viewport ' + window.innerWidth + ' ' + window.innerHeight));\
})();";

/// What every window's webview is built with but its pages: what it keeps,
/// as `kept` says — nothing of its own — and **its page never slowed nor
/// suspended while its window is hidden, on macOS 14 and later**: the
/// scheduling `WKWebView` gives a page it does not show set to none. `wry`
/// sets it there alone: an earlier macOS keeps `WKWebView`'s own scheduling
/// of a hidden page, and `WebKitGTK` and `WebView2` have no such setting.
///
/// **Kept for a window hidden longer than any benchmark keeps one**: `wry`'s
/// documentation of the setting says a webview slows a hidden page's timers
/// and may suspend it, after about five minutes, until it is shown again, and
/// the window the daemon keeps ready stays hidden until the Leader is pressed.
/// **No effect of it is measured** (`NOCTUA.md §12.10`): on the hosted macOS
/// runner a probe took three runs of five cold starts with the hidden page
/// slowed and three without, and the first frame once shown came about half
/// a second late in two of fifteen each way, the slowest of each run at 1.77
/// to 2.22 s slowed and 1.56 to 2.25 s not. **What it costs**: a hidden
/// window's page runs as a shown one does, its timers and its work at their
/// full rate.
///
/// **And built to take no focus from the system on Windows**
/// ([`built_focused`]): a window is given the system's focus only as it is
/// shown, or raised by a tap ([`focus_owed`]).
fn attributes(kept: &mut nc_platform::webview::Kept) -> wry::WebViewAttributes<'_> {
    let mut attributes = kept.attributes();
    attributes.background_throttling = Some(wry::BackgroundThrottlingPolicy::Disabled);
    attributes.focused = built_focused(nc_platform::webview::BUILT_FOCUSED_TAKES_THE_FOCUS);
    attributes
}

/// Whether a window's webview is built focused, `wry`'s `focused`, on a
/// system where one built so `takes` the system's focus for its window or
/// not (`nc_platform::webview::BUILT_FOCUSED_TAKES_THE_FOCUS`): never where
/// it takes it.
///
/// **On Windows a webview built focused is `WebView2`'s `MoveFocus`, made
/// as the window is built hidden**, the one call that hands a window the
/// state hides the system's focus. In both CI runs of 0a1d949 on Windows a
/// second desktop started on the daemon of a window shown held the system's
/// focus once shown, its witnessed line said, with its page's keyboard on
/// nothing, which a desktop leaves only where it took that focus before its
/// page put the keyboard where the state held it: the first window, losing
/// the focus then, said the keyboard left it, and the second loaded with the
/// keyboard on nothing in the state. On Linux the second takes the focus as
/// it is shown, its keyboard on its prompt line. A window shown asks for the
/// focus itself, once its system
/// holds it visible ([`focus_owed`]), and `wry` moves the focus into its
/// webview as the window takes it. **On Linux** a webview built focused is
/// GTK's `grab_focus` on it, which makes it the widget its window's keys
/// reach and takes no focus from the system; macOS reads no such setting.
#[must_use]
pub const fn built_focused(takes: bool) -> bool {
    !takes
}

/// A window opened on `target`, hidden and undecorated, in the theme `mode`
/// asks for — the system's resolved as the window reads it — its webview
/// handed the document in `context`'s locale, its footer the first run's
/// for `context`; what the document says reaches the loop through `proxy`,
/// tagged `index`, and `watcher` — a probe's observer (`OBSERVES`) or the
/// benchmark's half of the page ([`crate::bench::SCRIPT`]) — runs in it
/// before the document's own script, where one is given.
///
/// **The webview keeps nothing of its own** (`NOCTUA.md §12.1`): its store is
/// ephemeral, since what the page shows is the daemon's, and where a system's
/// webview needs a folder even so — `WebView2`'s user data folder — it is
/// `profile`, the install's `webview` directory (`nc_channel::Layout`) or one a
/// probe makes and removes, never one the webview would name under the
/// user's own directories after the executable.
///
/// # Errors
///
/// [`Unopened::Window`] for a window the system refused, and
/// [`Unopened::Webview`] for a webview it did not build.
pub fn open(
    target: &EventLoopWindowTarget<Arrived>,
    proxy: EventLoopProxy<Arrived>,
    (context, profile): (Context, &std::path::Path),
    mode: Mode,
    (index, watcher): (usize, Option<&'static str>),
) -> Result<Opened, Unopened> {
    let window = WindowBuilder::new()
        .with_title(TITLE)
        .with_decorations(false)
        .with_visible(false)
        .with_min_inner_size(least())
        .build(target)
        .map_err(Unopened::Window)?;
    let system_dark = window.theme() == tao::window::Theme::Dark;
    let theme = Theme::chosen(mode, noctua_design::model::Palette::DEFAULT, system_dark);
    window.set_theme(Some(if theme.is_dark() {
        tao::window::Theme::Dark
    } else {
        tao::window::Theme::Light
    }));
    let footer = crate::footer::view(None, context);
    let drawing = Drawing::new(crate::footer::markup(&footer));
    let document = crate::page::document(context.locale, theme, &footer);
    let origin = crate::assets::origin();
    let allowed = origin.clone();
    let mut kept = nc_platform::webview::Kept::in_folder(profile);
    let images = proxy.clone();
    let mut builder = wry::WebViewBuilder::new_with_attributes(attributes(&mut kept))
        .with_asynchronous_custom_protocol(
            crate::assets::SCHEME.to_owned(),
            move |_, request, responder| {
                let (method, path) = (request.method().as_str(), request.uri().path());
                // **A picture a surface shows is the daemon's to answer**: the
                // request waits on the loop, which asks for it as the person;
                // one the loop never takes is answered 404 as it is dropped.
                if method == "GET"
                    && let Some(hash) = crate::assets::blob_of(path)
                {
                    let imaging = crate::assets::Imaging::new(hash, move |response| {
                        responder.respond(response);
                    });
                    // A loop that has ended has no use for it.
                    let _ = images.send_event(Arrived::Image(imaging));
                    return;
                }
                responder.respond(crate::assets::response(crate::assets::answer(
                    method, path, &document,
                )));
            },
        )
        .with_url(origin)
        .with_navigation_handler(move |address| within(&allowed, &address))
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_download_started_handler(|_, _| false)
        .with_ipc_handler(move |request: wry::http::Request<String>| {
            if let Some(said) = said(request.body()) {
                // A loop that has ended has no use for what was said.
                let _ = proxy.send_event(Arrived::Said {
                    window: index,
                    said,
                });
            }
        });
    if let Some([red, green, blue]) = theme.backdrop() {
        builder = builder.with_background_color((red, green, blue, u8::MAX));
    }
    if let Some(watcher) = watcher {
        builder = builder.with_initialization_script(watcher);
    }
    let webview = nc_platform::webview::into(builder, &window).map_err(Unopened::Webview)?;
    let unoccluded = nc_platform::webview::unoccluded(&webview);
    Ok(Opened {
        window,
        webview,
        kept,
        theme,
        system_dark,
        least: least(),
        thousandths: None,
        asked: None,
        drawing,
        unoccluded,
        unseen: None,
        repainting: false,
    })
}

/// Whether a window is shown: when the state wants it shown and its document
/// has loaded, and at no other time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Showing {
    /// Whether the state wants it shown.
    wanted: bool,
    /// Whether its document said it loaded.
    loaded: bool,
    /// Whether it was shown, or drawn out of sight, once.
    drawn: bool,
}

impl Showing {
    /// The state wants the window shown, or hidden.
    pub const fn want(&mut self, shown: bool) {
        self.wanted = shown;
    }

    /// The window's document said it loaded.
    pub const fn loaded(&mut self) {
        self.loaded = true;
    }

    /// The window was shown, or drawn out of sight: it is never drawn out of
    /// sight again ([`draws_unseen`]).
    pub const fn drawn(&mut self) {
        self.drawn = true;
    }

    /// Whether the window is to be shown now.
    #[must_use]
    pub const fn shows(self) -> bool {
        self.wanted && self.loaded
    }

    /// Whether its document said it loaded.
    #[must_use]
    pub const fn is_loaded(self) -> bool {
        self.loaded
    }
}

/// The longest a window is drawn out of sight before it is put away, where
/// its page never says it drew a frame there ([`Said::Drew`]), or `WebKit`
/// never says it repainted the page then ([`Arrived::Repainted`]), and no
/// show comes first: a bound, counted from the moment it was drawn out of
/// sight, for a page or a `WebKit` that cannot say it.
///
/// **Put away by those two words, and by this only past them** (`NOCTUA.md
/// §12.10`). Put away at a fixed 600 ms — what the probes on the hosted macOS
/// runner drew it for — the window that ships, whose page asks for every face
/// at once, was said ready before it had drawn: across the four CI runs that
/// measured it, its first frame came 514 to 752 ms after it was drawn out of
/// sight in 38 of the 73 reopenings after a crash shown while it was, and each
/// of those shows waited for it, at 144 to 414 ms; the 7 shown once the 600 ms
/// had passed took 35 to 43. Two seconds is more than twice the latest of
/// those first frames.
pub const OUT_OF_SIGHT_FOR: Duration = Duration::from_secs(2);

/// Whether a window's page is asked what it shows, for a test's install.
///
/// Once its document has `loaded`, and never while its window is drawn out
/// of sight (`unseen`) — **a window is said hidden and ready only once it
/// was put away**, its page having said it drew there and `WebKit` having
/// said it repainted the page then ([`away_at_its_word`]), or its bound
/// having passed, so a press the witness lets through meets no window still
/// drawn out of sight; a witness asked meanwhile is asked as it is put away.
#[must_use]
pub const fn asks_its_witness(loaded: bool, unseen: bool) -> bool {
    loaded && !unseen
}

/// Whether a window drawn out of sight is put away at its page's word that
/// it drew a frame there ([`Said::Drew`]): only where `WebKit` was not
/// `asked` then to repaint the page and say when that drawing was presented
/// (`nc_platform::webview::repaint`) — a `WebKit` without the call, on a
/// Mac — and otherwise once it said so ([`Arrived::Repainted`]).
///
/// **The page's word alone does not tell a window drawn from one not drawn
/// yet** (`NOCTUA.md §12.10`): on the hosted macOS runner it was said 36 to
/// 96 ms after the window was drawn out of sight in 50 of 120 reopenings
/// after a crash, before the page's first accelerated flush was done, and 42
/// of those 50 shows waited 161 ms to 1.34 s for their first drawing. The
/// repaint paints every layer again, so its flush waits for that one, and
/// `WebKit` says it repainted only once the drawing after it was
/// presented.
#[must_use]
pub const fn away_at_its_word(asked: bool) -> bool {
    !asked
}

/// Whether a window kept hidden is to be drawn out of sight now
/// (`NOCTUA.md §12.10`, `nc_platform::webview::Unseen`): one whose webview
/// draws while its window is covered (`unoccluded`, macOS's alone), whose
/// document has loaded, which the state wants hidden, and which was never
/// shown nor drawn out of sight before — once, so its first drawing can be
/// made before its first show rather than at it. A window the state wants
/// shown is shown instead, and one shown once has been drawn.
#[must_use]
pub const fn draws_unseen(showing: Showing, unoccluded: bool) -> bool {
    unoccluded && showing.loaded && !showing.wanted && !showing.drawn
}

/// What the event loop does next, `flow`, woken by `due` at the latest, where
/// something is due then: a loop that ends still ends, and one that waits
/// for an event waits no later than `due`.
#[must_use]
pub fn woken_by(flow: ControlFlow, due: Option<Instant>) -> ControlFlow {
    match (flow, due) {
        (ControlFlow::Wait, Some(due)) => ControlFlow::WaitUntil(due),
        (ControlFlow::WaitUntil(at), Some(due)) => ControlFlow::WaitUntil(at.min(due)),
        (flow, _) => flow,
    }
}

/// The moment to tell the thread that wakes the event loop ([`woken_at`]),
/// after a turn whose loop does `flow`, where the moment told it last is
/// `told`, at `now`: the moment `flow` waits until, where it is earlier than
/// the one told or the one told has come; and none otherwise — a later
/// moment is met at the earlier one told, by the turn that wakes then and
/// asks again, so a loop that asks for a moment at each turn, as one woken
/// every [`LOOKS_EVERY`] does, tells the thread no more than once a moment.
#[must_use]
pub fn to_tell(flow: ControlFlow, told: Option<Instant>, now: Instant) -> Option<Instant> {
    match flow {
        ControlFlow::WaitUntil(at) if told.is_none_or(|told| at < told || told <= now) => Some(at),
        _ => None,
    }
}

/// Wakes the event loop, by `wake`, at the last moment `moments` told it
/// ([`to_tell`]) — or at once, for one already come — and waits for the next
/// moment once it woke it, until `wake` answers that the loop has ended or
/// nothing can tell it a moment any longer.
///
/// **On Linux the loop waits for an event, whatever moment it asked to be
/// woken at**: `tao` 0.34 runs it in GTK's main loop, blocked until a source
/// of GTK's own is ready, and adds none for `ControlFlow::WaitUntil` — so a
/// moment that comes while nothing else happens is met only when something
/// does. Measured: a grant the page of the person's agents listed, in a
/// window asked nothing, was not drawn as expired within two minutes of its
/// `valid_until`. An event sent through the loop's proxy wakes it on every
/// system ([`Arrived::Woken`]).
pub fn woken_at(moments: &std::sync::mpsc::Receiver<Instant>, wake: &mut dyn FnMut() -> bool) {
    let mut at: Option<Instant> = None;
    loop {
        let told = match at {
            None => moments.recv().ok(),
            Some(due) => {
                match moments.recv_timeout(due.saturating_duration_since(Instant::now())) {
                    Ok(moment) => Some(moment),
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                        if !wake() {
                            return;
                        }
                        at = None;
                        continue;
                    }
                    Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => None,
                }
            }
        };
        match told {
            Some(moment) => at = Some(moment),
            None => return,
        }
    }
}

/// Starts the thread that wakes the event loop at the moments its turns ask
/// for ([`woken_at`]), and answers where each is told.
fn waking(proxy: EventLoopProxy<Arrived>) -> std::io::Result<std::sync::mpsc::Sender<Instant>> {
    let (told, moments) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("noctua-waking".to_owned())
        .spawn(move || {
            // A loop that has ended has no use for a moment.
            woken_at(&moments, &mut || proxy.send_event(Arrived::Woken).is_ok());
        })
        .map(|_| told)
}

/// The window of `opened` shown or hidden as `showing` says: whether this
/// showed it, and whether it owes the window the system's focus, where
/// [`takes_the_focus`] says — when this shows it, or when a Leader tap
/// `raised` it shown — which is asked once the system holds the window
/// visible ([`focus_owed`]). A window drawn out of sight is one that is not
/// shown ([`Opened::shown`]), and is put away before it is shown.
fn apply(opened: &Opened, showing: Showing, raised: bool) -> (bool, bool) {
    let shows = showing.shows();
    let changed = opened.shown() != shows;
    if changed {
        opened.window.set_visible(shows);
    }
    (changed && shows, takes_the_focus(shows, changed, raised))
}

/// How long the system's focus a show or a tap owes a window waits for the
/// system to hold the window visible ([`focus_owed`]) before it is asked no
/// more: a bound on a wait GTK ends at its next turn, during which the event
/// loop turns at once, for a window its system never makes visible.
pub const FOCUS_OWED_FOR: Duration = Duration::from_secs(1);

/// What becomes of the system's focus a show or a Leader tap owes a window
/// since `owed` ([`takes_the_focus`]), at `now`: whether it is asked now, and
/// since when it is owed still.
///
/// **Asked only once the system holds the window `visible`.** On Linux `tao`
/// shows a window at the next turn of GTK's loop, where GTK makes it visible,
/// and asks GTK for the focus only of a window GTK already holds visible: the
/// focus asked in the turn that showed the window was dropped, so a tap that
/// showed a hidden window asked the system for no focus, and the window had
/// it only where a window manager gives a window it maps the focus — measured
/// under `Xvfb`, which has none, the window shown and the input focus on no
/// window. Owed still while the window is not visible yet and the state wants
/// it shown (`shows`), and dropped where it does not, or past
/// [`FOCUS_OWED_FOR`].
#[must_use]
pub fn focus_owed(
    owed: Option<Instant>,
    shows: bool,
    visible: bool,
    now: Instant,
) -> (bool, Option<Instant>) {
    match owed {
        Some(since) if shows && now.saturating_duration_since(since) < FOCUS_OWED_FOR => {
            (visible, (!visible).then_some(since))
        }
        _ => (false, None),
    }
}

/// Whether a window is owed the system's focus: one shown, once this shows
/// it — `changed` — or once a Leader tap raised it, shown already or not
/// (`NOCTUA.md §12.8`, rule 1's "or focuses it if it is already shown"),
/// asked once the system holds it visible ([`focus_owed`]).
///
/// **A tap that leaves the window shown is one it takes the focus at**: a
/// window shown behind another program, whose state the tap moves by no
/// show, was focused only by a tap that showed it, so the leader menu a tap
/// opened in it, or its prompt line, took no key — the next went to the other
/// program. The tap is read off the state's count of the window's raises,
/// since on Windows the daemon hears the hotkey and the window hears only the
/// state.
#[must_use]
pub const fn takes_the_focus(shows: bool, changed: bool, raised: bool) -> bool {
    shows && (changed || raised)
}

/// Whether a window that asked for the system's focus acts as one that took
/// it, where its system holds it in front, `front`, while it acts as one
/// that holds it not, `holds` (`nc_platform::webview::in_front`) — never at
/// the ask of the turn of the loop that showed it, `showed`.
///
/// **Windows gives the foreground back with no word**: once a second desktop
/// that had taken it ended, the first was put back in front, told nothing,
/// and went on acting as one that lost the focus — so the tap that asks for
/// it, which `tao` answers by nothing for a window in front, is where the
/// window reads that it holds it. **A show is told**: showing a hidden window
/// activates it at once, its webview given the keyboard as the window takes
/// it (`wry`'s answer to `WM_SETFOCUS`), and `tao` says `Focused` once that
/// turn ends. Taken at the show as well, the focus moved the keyboard into
/// the page a second time before the page was told it is shown — 18 of the
/// 24 takes logged over 6 runs of the window's suite on the hosted runner,
/// each followed within 2 ms by `Focused` — and a tap took some 30 ms more
/// to the window shown in the benchmark's reopenings after a crash there.
///
/// **And `tao` is told nothing of a focus taken so**: it says `Focused` only
/// as the window's activation and keyboard messages change its own record of
/// them, which the messages Windows did not send leave saying the focus was
/// lost — so the window's next loss of it says nothing, and seat 1's keyboard
/// stays where its page holds it in the state until Windows activates the
/// window again. Where that is the prompt line, the leader menu closed, a tap
/// from another program then is rule 2's, opening the menu in the window it
/// raises; anywhere else a tap is what it is after a loss that is said.
#[must_use]
pub const fn taken_in_front(front: bool, holds: bool, showed: bool) -> bool {
    front && !holds && !showed
}

/// Whether the state, whose count of this window's raises is `now`, says a
/// Leader tap raised the window since the count `seen` was read: another
/// count, where one was read before — the first read after a daemon was
/// reached is no tap.
#[must_use]
pub fn raised_since(seen: Option<u64>, now: Option<u64>) -> bool {
    seen.is_some() && now.is_some() && seen != now
}

/// What a window says of seat 1's keyboard once it lost the system's focus:
/// that it left the window — on nothing in the state — where the state wants
/// the window shown and holds that keyboard in it (`NOCTUA.md §12.8`).
///
/// **The page's keyboard stays on the prompt line when its window loses the
/// system's focus**, which the engine says as no move, so the state went on
/// holding the keyboard on a prompt line no key reaches, and a tap there —
/// rule 2's — opened the leader menu rather than focus the prompt line, as
/// rule 1 says of an interface the person is not in. Nothing for a window
/// the state hides, since a tap shows that one by rule 1 already, and its
/// keyboard is the state's to keep: the benchmark puts it on the modeline
/// while the window is hidden, and a show by `window.show` moves none.
#[must_use]
pub fn away_said(
    wanted: bool,
    window: Option<u64>,
    focus: Option<crate::mirror::Focus>,
) -> Option<Fact> {
    let window = window.filter(|window| wanted && focus.is_some_and(|on| on.window == *window))?;
    Some(Fact::Away { seat: 1, window })
}

/// What a window says of seat 1's keyboard once it took the system's focus:
/// that it is where its page holds it, `placed`, where the state holds it in
/// no part of this window — so the leader menu is one tap away again, as rule
/// 2 says of a prompt line focused (`NOCTUA.md §12.8`).
///
/// **Said by the window and never by the page alone**: an engine says no
/// move where its window takes the focus back with its keyboard where it was,
/// and one that says it, said only where the state differs, would be heard
/// after another window's word that it lost the focus — a second desktop on
/// the same daemon took the focus from the first, which said its keyboard
/// left, and that word reached the second after its own engine spoke.
///
/// **Two desktops of one window leave the state on the last of their words
/// to reach the daemon**: a second that took the focus before the first's
/// word that the keyboard left reached it says nothing back, and the state
/// then holds the keyboard on nothing while the second holds the focus — an
/// order the two processes' scheduling decides: in 5 of 35 runs of a suite
/// under 16 busy loops on 16 cores the second heard of its focus 17 to 23
/// ms after the first's word and said the keyboard is on its prompt line,
/// and in the rest it heard within 13 ms and said nothing.
#[must_use]
pub fn back_said(
    window: Option<u64>,
    placed: Option<Region>,
    focus: Option<crate::mirror::Focus>,
) -> Option<Fact> {
    let (window, region) = (window?, placed?);
    focus
        .is_none_or(|on| on.window != window)
        .then_some(Fact::Focus {
            seat: 1,
            on: crate::mirror::Focus { window, region },
        })
}

/// How long a window whose own registration hears the Leader waits, once its
/// system says it lost the system's focus, before it acts on the loss
/// ([`away_after`], [`SystemFocus`]): a focus taken back within it moved
/// nothing, in the window or in its page, which lets go of the keys it saw
/// down only at the window's word that a loss stood ([`AWAY`]).
///
/// **A press of the Leader on X11 takes that focus from the window holding it
/// and gives it back.** The grab that fires hands the keyboard to the client
/// that holds it — the window's own registration, on a connection of its own
/// (`nc_platform::leader`) — so the X server tells the window holding the
/// input focus that it lost it, and that it has it again once the keyboard
/// is let go, at the key's release or at the registration's hand-back,
/// whichever comes first; GTK says both, and `tao` passes them on. Acted on
/// as they came, the loss ended the hold the press began and said seat 1's
/// keyboard left the window, so a tap from a prompt line the window held
/// opened no menu, measured under `Xvfb`. A quarter of a second is far past
/// what a client takes to let the keyboard go, which it does at once; and a
/// press the window's registration hears while a loss waits is a tap once
/// the loss stands ([`SystemFocus::pressed`]), asked behind the word that the
/// keyboard left. macOS waits as well, its hotkey not measured for such a
/// pair, at no cost to a press it hears.
///
/// **The engine passes the pair to the page too**, as a blur and a focus of
/// its window, whenever its own update runs between the two: measured under
/// load, a page that let go of every key it held down at that blur said the
/// Leader up a quarter of a second after a press whose modifiers it had seen
/// go down, so the Leader held with `Q` was a tap.
pub const AWAY_AFTER: Duration = Duration::from_millis(250);

/// How long a window waits, once its system says it lost the system's focus,
/// before it acts on the loss: [`AWAY_AFTER`] where a registration of its own
/// hears the Leader — one it holds and the system granted the chord,
/// `registered` (`nc_platform::leader::Held::granted`), and that has not said
/// it stopped delivering, `unheard` — and nothing anywhere else.
///
/// **A registration on X11 still asking for a chord another program held as
/// it was registered hears nothing**, for up to
/// `nc_platform::leader::ASKED_AGAIN_FOR`: it holds no grab that could fire,
/// so it makes no pair to wait for, and a press goes to the holder — a
/// desktop run beside this one, or the window this one replaces — which
/// dispatches what the press comes to without waiting for this window, as
/// what hears it does below. Held to [`AWAY_AFTER`] then, a window waited
/// out that quarter of a second for nothing in its first five seconds.
///
/// **A press the window does not hear is dispatched at once by what hears
/// it**: on Windows the daemon (`nc_ipc::leader::listener_on`), and in a
/// Wayland session the compositor's binding running `noctua leader`, each
/// sending `leader.tap` straight to the kernel, which judges it by the state.
/// A loss that waited there kept the state holding the keyboard on the prompt
/// line of a window shown for a quarter of a second, so a tap within it was
/// rule 2's and opened the leader menu in a window that takes no key —
/// measured with the window of a test's install, which hears nothing, and
/// `leader.tap` dispatched 100 or 200 ms after it lost the input focus under
/// `Xvfb`: the menu opened in 5 of 5 runs, and in none of 5 once a loss there
/// stood at once. No registration there makes the pair the wait is for.
///
/// **So a window that waits for nothing says the keyboard left it, and came
/// back, where its system reports the focus lost and taken again while the
/// window holds it, and the loop hands the two over apart**
/// ([`acts_on_a_loss`]): GTK reports that pair where the window asks for the
/// input focus it holds only as the one under the pointer of an X server that
/// gives the focus to no window — as a server starts, and as it leaves the
/// focus once the window that held it is gone. Measured under a suite's
/// `Xvfb`, in every one of 35 runs under 16 busy loops on 16 cores: at a
/// show, the pointer's focus first and then the pair, 0.4 to 18 ms apart,
/// within half a millisecond on an idle machine; and at a tap that raised a
/// window the server had given the focus back to once a second desktop ended,
/// 0.2 to 2.2 ms apart, `GetInputFocus` naming no window before the tap and
/// that window after — while a tap that raised it again, the focus its own by
/// then, came with no focus event. The window says the keyboard left it
/// ([`away_said`]) and then where its page holds it ([`back_said`]), a note's
/// round trip apart — so for that round trip after such a show or such a tap
/// the state holds the keyboard on no part, and a tap judged then is rule 1's
/// — where no note of its own is in flight; where one is, and is answered
/// only after the pair, the second is said in the place of the first
/// ([`Mirror::said`]) and the state does not move.
#[must_use]
pub const fn away_after(registered: bool, unheard: bool) -> Duration {
    if registered && !unheard {
        AWAY_AFTER
    } else {
        Duration::ZERO
    }
}

/// Whether the loop, handed `event`, acts on a loss of the system's focus
/// that waits ([`SystemFocus::stood`]): once `tao` has handed over every
/// event it holds (`Event::MainEventsCleared`), so a loss and a return it
/// hands over together move nothing.
///
/// **Windows says the focus lost and taken again as it shows a window**:
/// the window's activation is said as the focus taken, `wry` then moves the
/// keyboard into the webview at `WM_SETFOCUS`, which `tao` says as the focus
/// lost, and `tao`'s own answer to that message as the focus taken again —
/// three events made in the call that shows the window and handed over
/// together after it, in every one of the 103 shows logged on the hosted
/// runner. Acted on as each came, the loss said seat 1's keyboard left and
/// the return said it back where the page holds it, two notes after every
/// show, the second shown over the state until the daemon took it: a show by
/// `window.show` with the keyboard put on the modeline while the window was
/// hidden was drawn with it on the prompt line, in a pull request's run of
/// 24bf9e5's benchmark, and in 6 of 6 runs of its suite there with every
/// note held 120 ms — in none of 12 with the loss acted on so, and no show of
/// 36 said either word.
#[must_use]
pub const fn acts_on_a_loss<T>(event: &Event<'_, T>) -> bool {
    matches!(event, Event::MainEventsCleared)
}

/// What the window tells its page once a loss of the system's focus stood
/// ([`SystemFocus::stood`]): every key the page holds down is let go, and
/// the hold it was told of ended, since a key let go elsewhere is never
/// heard there (`window.noctua.away` in [`crate::page::SCRIPT`]).
pub const AWAY: &str = "window.noctua.away();";

/// The system's focus as a window acts on it: held, or lost — **a loss acted
/// on only once it has stood for as long as [`away_after`] says**, so where
/// the window's own registration hears the Leader the loss and the return a
/// press makes on X11 move nothing, and a window holds the focus, as it acts,
/// while a loss waits — and **a press of the Leader is judged here**
/// ([`Self::pressed`]), so a hold begun while a loss waits is one the loss
/// ends as a tap.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SystemFocus {
    /// Whether the window holds the focus, as it acts.
    held: bool,
    /// When the loss the system said is to be acted on, while the window has
    /// not acted on it; and whether a press of the Leader began a hold since.
    lost: Option<(Instant, bool)>,
}

/// What a window acts on of the system's focus ([`SystemFocus`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Focusing {
    /// It took the focus.
    Taken,
    /// It lost the focus, and the loss stood; and what the Leader's hold
    /// ended then comes to: a tap, where a press began it while the loss
    /// waited ([`crate::keys::Leader::blurred`]).
    Lost(Option<Act>),
}

impl SystemFocus {
    /// Whether the window holds the system's focus, as it acts: still while a
    /// loss waits.
    #[must_use]
    pub const fn holds(self) -> bool {
        self.held
    }

    /// The system said the window took its focus, `focused`, or lost it, at
    /// `now`: what the window acts on at once — the focus taken, where no
    /// loss waits; nothing for a loss, which waits `wait` where the window
    /// held the focus ([`away_after`]) — due at once where that is nothing,
    /// and acted on once the loop has handed over every event it holds
    /// (`Running::turned`, [`acts_on_a_loss`]) — nor for the focus taken back
    /// while a loss waits, which ends the wait.
    pub fn told(&mut self, focused: bool, now: Instant, wait: Duration) -> Option<Focusing> {
        if !focused {
            if self.held && self.lost.is_none() {
                self.lost = Some((now + wait, false));
            }
            return None;
        }
        if self.lost.take().is_some() {
            return None;
        }
        self.held = true;
        Some(Focusing::Taken)
    }

    /// The system's registration heard the Leader go down, the window
    /// showing where `shows`: what `leader` makes of it
    /// ([`crate::keys::Leader::pressed`]) — a hold where the window shows and
    /// holds the focus as it acts, a loss that waits included, and a tap at
    /// once otherwise — **and a hold it began while a loss waits is one that
    /// loss saw begin**, so the loss, once it stands, makes it a tap
    /// ([`Self::stood`]): a person who left the window and pressed the Leader
    /// within the wait is heard as one who pressed it away.
    pub fn pressed(&mut self, leader: &mut crate::keys::Leader, shows: bool) -> Option<Act> {
        let began = !leader.is_held();
        let act = leader.pressed(self.held && shows);
        if began
            && leader.is_held()
            && let Some((_, pressed)) = self.lost.as_mut()
        {
            *pressed = true;
        }
        act
    }

    /// The loss that waits, at `now`: acted on once it is due — it has stood
    /// for the wait [`Self::told`] was given — and `leader`'s hold ended then:
    /// a tap where a press began it while the loss waited
    /// ([`crate::keys::Leader::blurred`]).
    pub fn stood(&mut self, now: Instant, leader: &mut crate::keys::Leader) -> Option<Focusing> {
        let (due, pressed) = self.lost?;
        if now < due {
            return None;
        }
        self.lost = None;
        self.held = false;
        Some(Focusing::Lost(leader.blurred(pressed)))
    }

    /// When the loss that waits is to be acted on, while one does.
    #[must_use]
    pub fn due(self) -> Option<Instant> {
        self.lost.map(|(due, _)| due)
    }
}

/// What [`probe`] saw of one window, opened and closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Seen {
    /// The window was hidden once it was opened.
    pub hidden_when_opened: bool,
    /// The window draws no decoration of the system's.
    pub undecorated: bool,
    /// Whether the window, asked to show from the moment it was opened, was
    /// still hidden once its document said it loaded; nothing when it did
    /// not say so within the wait.
    pub hidden_when_loaded: Option<bool>,
    /// What the page's background was at its first frame, as red, green,
    /// blue and alpha; nothing when it was not said within the wait.
    pub first_frame: Option<[u8; 4]>,
    /// What it was once settled.
    pub settled: Option<[u8; 4]>,
    /// The page's size in CSS pixels once the window, settled, was asked to
    /// be half the least in each dimension.
    pub least: Option<(u32, u32)>,
    /// What the exercise of its footer and its drawer found, once the page
    /// settled; nothing when it was not said within the wait.
    pub footer: Option<Exercised>,
}

/// What a probe's exercise of a window's footer and drawer found
/// (`EXERCISE`), in the real webview: the design system's scripts, the
/// page's own, the window's calls into it and the document's layout, each
/// doing what it is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "seventeen facts a probe observes, each independent of the others: there is no \
              state they move through, so no machine to write"
)]
pub struct Exercised {
    /// The design system's script enhanced the prompt: it is marked so, and
    /// its block is drawn.
    pub enhanced: bool,
    /// A pointer moving onto the info line's chevron — a touch's — said the
    /// command the chevron runs as what the system's own pointer is over.
    pub hovered: bool,
    /// Typing into the prompt said what was typed, as a draft.
    pub drafted: bool,
    /// Activating the info line's chevron said `info.expand`.
    pub acted: bool,
    /// The footer brought to new markup showed what the markup changed and
    /// kept the focus on the chevron and what the design system's script
    /// added to the prompt; and the info line collapsed with the keyboard on
    /// its expanded box put it on the chevron, never on nothing.
    pub kept: bool,
    /// A draft written into the prompt reached its text area.
    pub written: bool,
    /// The design system's scripts took the drawer drawn into the page and
    /// its tabs rail: the drawer is marked enhanced, the strip a tab list.
    pub rails: bool,
    /// The drawer, holding more than fits, stood below the footer and
    /// inside the window, its content scrolling, shorter than the workspace
    /// area and as tall as its share of the room the footer leaves.
    pub capped: bool,
    /// Pressing a tab of the tabs rail said the page it names.
    pub tabbed: bool,
    /// Pressing the controls rail's collapse said its command.
    pub collapsed: bool,
    /// The prompt pointed at the active option of the list the drawer drew
    /// once it named that list, and once both were drawn closed no element
    /// pointed at an option that is gone.
    pub pointed: bool,
    /// The two loads the page asked of an address off the protocol — a
    /// fetch and an image — were refused by the document's policy, and
    /// nothing of its own was.
    pub refused: bool,
    /// The keyboard taking the info line's chevron was said as on the info
    /// line, and given up to nothing as on the workspace area.
    pub placed: bool,
    /// A Leader holding Super, its keys reported as `WebKitGTK` reports
    /// them — Super's own key going down and up, and no Meta flag on any key
    /// — was said going down, a key pressed with it held, and going up; **a
    /// hold the window told the page of between the engine's blur and
    /// focus** ([`AWAY_AFTER`]), its modifiers seen down before, was said
    /// with a key pressed with it held and going up; and once the window
    /// said a loss stood ([`AWAY`]), a key pressed with them still down was
    /// said as nothing.
    pub held: bool,
    /// The alert line's control, the keyboard on it, kept the keyboard
    /// through the draw that takes the countdown beside it away, and the
    /// line taken away whole left it where the window had put it last.
    pub lined: bool,
    /// A question kept the keyboard on declining while the window put it on
    /// nothing and then on the prompt line, and gave it to the prompt line,
    /// where the window put it last, once a draw took the question away and
    /// once a script closed it — not to the nothing it opened over.
    pub stayed: bool,
    /// A question drawn and left to stand took no answer from anything a
    /// script does — a press and a key it dispatches on the confirming
    /// control, a cancel, a submit of the question's form, the dialog closed
    /// with the confirming answer, a draw that takes the question away — and
    /// was asked again after each that closed it: the page said no `answer`.
    pub unanswered: bool,
}

/// The text a probe's exercise types into the prompt.
pub const PROBED_DRAFT: &str = "probed draft";

/// The message the footer a probe's exercise draws says.
const PROBED_MESSAGE: &str = "probed message";

/// The draft a probe's exercise writes into the prompt.
const PROBED_WRITTEN: &str = "probed written";

/// The page whose tab a probe's exercise presses: the leader menu's, the
/// one not in focus in the drawer it draws ([`probed_drawer`]).
const PROBED_TAB: u64 = 3;

/// A probe's exercise of the footer and the drawer, in the page once it has
/// settled, its `{draw}` the call that brings the footer to markup with a
/// message on the info line, expanded, its prompt naming the command list,
/// its `{drawer}` the one that brings the drawer to the command list over two
/// pages, and its `{closed}` the two that bring both back to no list: two
/// loads asked of an address off the protocol, which the document's policy
/// refuses; whether the design
/// system's script enhanced the prompt; a touch's pointer moving onto the
/// info line's chevron, which the page says as what the system's own pointer
/// is over; typing into the prompt, and activating the
/// info line's chevron with the focus on it; the draw, after which the
/// chevron still has the focus and says the line is expanded, the message is
/// shown, the prompt still holds what was typed and is still enhanced; the
/// keyboard put on the expanded line's box and the line drawn collapsed
/// (`{collapsed}`), after which the keyboard is on the chevron, not on the
/// box that is no stop now, and the line drawn expanded again; a draft
/// written; the drawer drawn, after which the design system's scripts
/// took it and its tabs rail, and it stands below the footer inside the
/// window with its content scrolling, shorter than the workspace area and at
/// the share of the room the footer leaves that its markup names, and every
/// tab names a tab panel; the
/// prompt pointing at the list's active option; a tab and collapse pressed; a
/// Leader holding Super pressed as `WebKitGTK` reports its keys (`{keys}`),
/// its key going down in the page, then a hold of it the window tells the
/// page of between a blur and a focus of the engine's, then one the window
/// says a loss ended;
/// both drawn closed, after which nothing points at an option that is gone;
/// the keyboard given up to nothing; then, the window putting the keyboard on
/// the prompt line, the alert line drawn counting down (`{lost}`), the
/// keyboard put on its control, the line drawn again with no countdown
/// (`{acted}`), after which the keyboard is on the control as drawn, and the
/// line taken away (`{none}`), after which it is on the prompt line again; a
/// question drawn (`{asked}`) over a keyboard the window gave up to nothing,
/// declining taking it, the window putting it on nothing and then on the
/// prompt line while the question stands, and the question taken away, after
/// which it is on the prompt line; and a question drawn again and left to
/// stand as long as one takes no answer (`{stands}`), then pressed, keyed,
/// cancelled, submitted and closed as confirmed by this script, which no
/// engine marks a person's — the keyboard on the prompt line, where the
/// window put it last, once the close let it go — asked again after each
/// that closed it, and taken away by a draw. It says what it found as
/// [`Said::Exercised`] once the policy has refused both loads, or a second
/// has passed, after the draft, the action, the tab, the control, the keys
/// and the keyboard's places the page's own script said — and any answer it
/// said, which is the defect the last steps look for.
///
/// Each close the script makes of the question standing, and the question
/// asked again after it, is waited for, five seconds at most (`CLOSES_WITHIN`
/// turns of 25 ms), since Chromium gives the keyboard back from a dialog
/// closed, and says it closed, only at the page's next animation frame.
/// Waited for a fixed 100 ms instead, the probe failed on the hosted Windows
/// runner from its image of 2026-11-29 on, `dev`'s own head with it, saying
/// neither the keyboard's place nor the question asked again held. Chrome 150
/// failed it the same way with a page's frames held to one a second, as for
/// a page not in front, the closes said 0.6 to 1.0 s after the script; it
/// held all of it once each close was waited for.
const EXERCISE: &str = "(() => {
  const refused = window.noctuaRefused || [];
  fetch('http://127.0.0.1:9/probed').catch(() => null);
  const image = new Image();
  image.src = 'http://127.0.0.1:9/probed.png';
  const footer = document.querySelector('footer');
  const prompt = footer.querySelector('[data-nd-prompt]');
  const area = footer.querySelector('.nd-prompt-input');
  const toggle = footer.querySelector('.nd-footer-line-toggle');
  const enhanced = () => prompt.getAttribute('data-nd-enhanced') === 'true'
    && footer.querySelector('.nd-prompt-cursor') !== null;
  const wasEnhanced = enhanced();
  toggle.dispatchEvent(new PointerEvent('pointerover', { bubbles: true, pointerType: 'touch' }));
  area.value = '{typed}';
  area.dispatchEvent(new Event('input', { bubbles: true }));
  toggle.focus();
  toggle.click();
  {draw}
  const drawn = document.activeElement === toggle
    && toggle.getAttribute('aria-expanded') === 'true'
    && footer.textContent.includes('{message}')
    && area.value === '{typed}'
    && enhanced();
  const scroller = footer.querySelector('.nd-footer-line[data-nd-kind=info] [tabindex]');
  if (scroller) scroller.focus();
  const boxed = scroller !== null && document.activeElement === scroller;
  {collapsed}
  const kept = drawn && boxed && document.activeElement === toggle
    && toggle.getAttribute('aria-expanded') === 'false';
  {draw}
  window.noctua.draft('{written}');
  const written = area.value === '{written}';
  {drawer}
  const region = document.getElementById('noctua-drawer');
  const drawer = region.querySelector('[data-nd-drawer]');
  const content = drawer ? drawer.querySelector('.nd-drawer-panel > :not(.nd-drawer-rail)') : null;
  const strip = region.querySelector('[data-nd-tabs]');
  const rails = drawer !== null && drawer.getAttribute('data-nd-enhanced') === 'drawer'
    && strip !== null && strip.getAttribute('role') === 'tablist'
    && Array.from(strip.querySelectorAll('.nd-tab')).every((tab) => {
      const panel = document.getElementById(tab.getAttribute('aria-controls'));
      return panel !== null && panel.getAttribute('role') === 'tabpanel';
    });
  const listed = document.getElementById(area.getAttribute('aria-controls') || '');
  const option = listed ? listed.querySelector('[data-nd-active=true]') : null;
  const pointedOpen = option !== null && option.id !== ''
    && area.getAttribute('aria-activedescendant') === option.id;
  const whole = document.getElementById('noctua').getBoundingClientRect();
  const lines = footer.getBoundingClientRect();
  const box = drawer ? drawer.getBoundingClientRect() : null;
  const work = document.getElementById('noctua-workspace').getBoundingClientRect();
  const share = drawer ? Number(drawer.getAttribute('data-nd-share')) : 0;
  const capped = box !== null && content !== null && content.scrollHeight > content.clientHeight
    && lines.top >= whole.top - 0.5 && lines.bottom <= box.top + 0.5
    && box.bottom <= whole.bottom + 0.5
    && share > 0 && box.height < work.height
    && Math.abs(box.height - (whole.height - lines.height) * share / 100) <= 1;
  const other = strip ? strip.querySelector('.nd-tab[data-nd-value=\"{tab}\"]') : null;
  if (other) other.click();
  const collapse = region.querySelector('[data-nd-action=\"drawer.collapse\"]');
  if (collapse) collapse.click();
  window.noctua.keys({keys});
  const key = (type, code, alt) => window.dispatchEvent(new KeyboardEvent(type,
    { code, key: code, altKey: alt, metaKey: false, bubbles: true, cancelable: true }));
  const engine = (type) => window.dispatchEvent(new FocusEvent(type));
  const leader = (between) => {
    key('keydown', 'AltLeft', true);
    key('keydown', 'MetaLeft', true);
    between();
    key('keydown', 'KeyQ', true);
    key('keyup', 'KeyQ', true);
    key('keyup', 'MetaLeft', true);
    key('keyup', 'AltLeft', false);
  };
  leader(() => key('keydown', 'Space', true));
  leader(() => { engine('blur'); window.noctua.held(); engine('focus'); });
  leader(() => { window.noctua.held(); window.noctua.away(); });
  window.noctua.keys(null);
  {closed}
  const pointed = pointedOpen && Array.from(document.querySelectorAll('[aria-activedescendant]'))
    .every((holder) => document.getElementById(holder.getAttribute('aria-activedescendant')) !== null);
  if (document.activeElement) document.activeElement.blur();
  const over = document.getElementById('noctua-over');
  const offer = () => over.querySelector('.nd-message-bar [data-nd-action]');
  const surface = () => over.querySelector('dialog');
  const open = () => surface() !== null && surface().open;
  const declining = () => open() && document.activeElement === over.querySelector('.nd-dialog-decline');
  const prompted = () => document.activeElement === document.querySelector('footer .nd-prompt-input');
  let lined = false;
  let stayed = false;
  let asked = false;
  const made = (kind, type, more) => new kind(type, { bubbles: true, cancelable: true, ...more });
  const scripted = () => {
    const confirm = over.querySelector('.nd-dialog-confirm');
    if (!confirm) return;
    confirm.dispatchEvent(made(PointerEvent, 'pointerdown', {}));
    confirm.dispatchEvent(made(MouseEvent, 'click', {}));
    confirm.dispatchEvent(made(KeyboardEvent, 'keydown', { key: 'Enter', code: 'Enter' }));
    confirm.click();
    surface().dispatchEvent(made(Event, 'cancel', {}));
    asked = asked && open();
    const form = confirm.closest('form');
    if (form) form.requestSubmit(confirm);
  };
  const off = (address) => address.startsWith('http://127.0.0.1:9');
  const bit = (held) => (held ? '1' : '0');
  const CLOSES_WITHIN = 200;
  const until = (ready, then, left) => {
    if (left > 0 && !ready()) {
      setTimeout(() => until(ready, then, left - 1), 25);
      return;
    }
    then();
  };
  const finish = (left) => {
    if (left > 0 && refused.filter(off).length < 2) {
      setTimeout(() => finish(left - 1), 25);
      return;
    }
    const turned = refused.filter(off).length === 2 && refused.every(off);
    window.ipc.postMessage('exercised ' + bit(wasEnhanced) + ' ' + bit(kept) + ' ' + bit(written)
      + ' ' + bit(rails) + ' ' + bit(capped) + ' ' + bit(pointed) + ' ' + bit(turned)
      + ' ' + bit(lined) + ' ' + bit(stayed) + ' ' + bit(asked));
  };
  setTimeout(() => {
    window.noctua.focus('prompt');
    {lost}
    if (offer()) offer().focus();
    const offered = offer() !== null && document.activeElement === offer();
    {acted}
    const kept = offered && offer() !== null && document.activeElement === offer()
      && over.querySelector('[data-nd-deadline]') === null;
    {none}
    lined = kept && offer() === null && prompted();
    window.noctua.focus('workspace');
    {asked}
    stayed = declining();
    window.noctua.focus('workspace');
    window.noctua.focus('prompt');
    stayed = stayed && declining();
    {none}
    stayed = stayed && !open() && prompted();
    window.noctua.focus('workspace');
    {asked}
    asked = open();
    setTimeout(() => {
      scripted();
      until(open, () => {
        asked = asked && open();
        window.noctua.focus('prompt');
        let closed = false;
        document.addEventListener('nd-dialog-close', () => {
          closed = true;
          stayed = stayed && !open() && prompted();
        }, { once: true });
        if (open()) surface().close('confirm');
        until(() => closed && open(), () => {
          stayed = stayed && closed;
          asked = asked && open();
          {none}
          asked = asked && !open();
          setTimeout(() => finish(40), 100);
        }, CLOSES_WITHIN);
      }, CLOSES_WITHIN);
    }, {stands});
  }, 50);
})();";

/// The drawer a probe's exercise draws: the command list over the leader
/// menu's page, every command of the catalog's in it — more than any window
/// holds — with its controls rail and a tabs rail of the two pages.
fn probed_drawer(locale: nc_catalog::Locale) -> crate::drawer::View {
    use crate::mirror::{Asking, Drawer, Kind, Page, Place};
    let page = |id: u64, kind: Kind| Page {
        id,
        kind,
        topic: None,
        trail: Vec::new(),
        scroll: 0,
        flow: None,
    };
    let shell = Shell {
        windows: Vec::new(),
        pages: [
            page(PROBED_TAB, Kind::Leader),
            page(PROBED_TAB + 1, Kind::Commands),
        ]
        .into_iter()
        .map(|page| (page.id, page))
        .collect(),
        drawer: Drawer {
            pages: vec![PROBED_TAB, PROBED_TAB + 1],
            focused: Some(PROBED_TAB + 1),
            collapsed: false,
            toward: Place::Workspace,
            flipped: false,
            share: 33,
        },
        sidebar: false,
        footer: true,
        expanded: false,
        message: None,
        draft: ";".to_owned(),
        asking: Some(Asking::Commands),
        seats: std::collections::BTreeMap::new(),
        settings: crate::mirror::Settings::default(),
        next: PROBED_TAB + 2,
    };
    // The command list draws no key, so the drawer is drawn with none bound.
    let channel = nc_channel::Channel::Production;
    let keymap = Keymap::new(
        nc_schema::keys::LeaderPart {
            leader: channel.leader(),
            chord: channel.chord_modifier(),
        },
        nc_schema::keys::Tables::default(),
    );
    crate::drawer::view(
        Some(&shell),
        ";",
        None,
        (&keymap, &Commands::from_catalog()),
        locale,
    )
}

/// The moment the alert line a probe's exercise draws counts down to, in
/// milliseconds since the Unix epoch: the first of the year 2100, which no
/// probe reaches.
const PROBED_DEADLINE: u64 = 4_102_444_800_000;

/// The call that draws the alert line over a probe's page, counting down to
/// `deadline_ms` or counting nothing.
fn probed_line(deadline_ms: Option<u64>, locale: nc_catalog::Locale) -> String {
    let line = Line {
        said: nc_ipc::alert::Said::NotRunning,
        offer: Offer::RestoreNow,
        deadline_ms,
    };
    crate::footer::draw(&crate::over::markup(&crate::over::view(
        None,
        true,
        None,
        Some(line),
        locale,
    )))
}

/// The call that draws a question over a probe's page: a held switch of MCP
/// to on, asked by an attached window.
fn probed_question(locale: nc_catalog::Locale) -> String {
    let pending = Pending {
        serial: 1,
        command: "settings.mcp.set".to_owned(),
        agent: None,
        irreversible: false,
        args: r#"{"on":true}"#.to_owned(),
        here: false,
    };
    crate::footer::draw(&crate::over::markup(&crate::over::view(
        Some((&pending, None, 0)),
        true,
        None,
        None,
        locale,
    )))
}

/// The exercise of the footer and the drawer a window opened for `context`
/// is put through (`EXERCISE`).
fn exercise(context: Context) -> String {
    let locale = context.locale;
    let drawer = probed_drawer(context.locale);
    let mut view = crate::footer::view(None, context);
    view.info.expanded = true;
    view.info.notice = Some(PROBED_MESSAGE.to_owned());
    let closed = crate::footer::View {
        controls: None,
        ..view.clone()
    };
    view.controls = drawer.controls();
    let mut collapsed = view.clone();
    collapsed.info.expanded = false;
    EXERCISE
        .replace("{typed}", PROBED_DRAFT)
        .replace("{message}", PROBED_MESSAGE)
        .replace("{written}", PROBED_WRITTEN)
        .replace("{tab}", &PROBED_TAB.to_string())
        .replace("{keys}", &probed_keys().to_canonical())
        .replace("{lost}", &probed_line(Some(PROBED_DEADLINE), locale))
        .replace("{acted}", &probed_line(None, locale))
        .replace("{asked}", &probed_question(locale))
        .replace(
            "{none}",
            &crate::footer::draw(&crate::over::markup(&crate::over::View::default())),
        )
        .replace(
            "{stands}",
            &(crate::over::ANSWER_AFTER.as_millis() + 100).to_string(),
        )
        .replace(
            "{collapsed}",
            &crate::footer::draw(&crate::footer::markup(&collapsed)),
        )
        .replace(
            "{draw}",
            &crate::footer::draw(&crate::footer::markup(&view)),
        )
        .replace(
            "{drawer}",
            &crate::footer::draw(&crate::drawer::markup(&drawer)),
        )
        .replace(
            "{closed}",
            &[
                crate::footer::draw(&crate::footer::markup(&closed)),
                crate::footer::draw(&crate::drawer::markup(&crate::drawer::View::hidden())),
            ]
            .concat(),
        )
}

/// The keys a probe's exercise tells the page: a Leader holding Super — the
/// development channel's default, Alt+Super+Space — whose keys it then
/// presses as `WebKitGTK` reports them, Super's own key going down and up and
/// no Meta flag on any key; nothing where the grammar refused that chord.
fn probed_keys() -> nc_canon::Value {
    use nc_schema::keys::{Chord, Leader, LeaderPart, Modifier, Modifiers, Tables};
    Leader::of(Chord::new(
        Modifiers::of(&[Modifier::Alt, Modifier::Super]),
        Key::Space,
    ))
    .map_or(nc_canon::Value::Null, |leader| {
        Keymap::new(
            LeaderPart {
                leader,
                chord: Modifier::Shift,
            },
            Tables::default(),
        )
        .told()
    })
}

/// What [`probe`] saw, in each mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Probed {
    /// The window opened in the light.
    pub light: Seen,
    /// The window opened in the dark.
    pub dark: Seen,
    /// What the light page is painted with, as the design system gives it.
    pub light_backdrop: Option<[u8; 3]>,
    /// What the dark page is painted with, as the design system gives it.
    pub dark_backdrop: Option<[u8; 3]>,
}

/// The modes a probe opens a window in, one after the other.
const PROBED: [Mode; 2] = [Mode::Light, Mode::Dark];

/// How far a probe's watching of the keys of a Leader holding Super goes
/// once each of the five words it waits for was said in its order
/// ([`Watched::heard`]).
const HEARD_HELD: u8 = 5;

/// One window a probe watches, and where its watching is.
struct Watched {
    /// The window and its webview.
    opened: Opened,
    /// Whether it is shown.
    showing: Showing,
    /// What was seen of it.
    seen: Seen,
    /// The page's size it last said, in CSS pixels.
    viewport: Option<(u32, u32)>,
    /// Whether the window was asked to be smaller than the least.
    shrunk: bool,
    /// The page's size it had last said when the window was asked.
    before: Option<(u32, u32)>,
    /// Whether its page said an answer to a held call, which nothing a
    /// script does may make it say.
    answered: bool,
    /// What the page's own script said while the footer and the drawer were
    /// exercised: a draft, an action, a tab, a control, the keys held and the
    /// keyboard's places.
    exercised: Exercised,
    /// How far the keys of a Leader holding Super were said, in order: going
    /// down, a key held with it, going up; then a key held with the one the
    /// window told the page of, and going up ([`HEARD_HELD`]).
    held: u8,
    /// How far the keyboard's places were said, in order: the info line,
    /// then the workspace area.
    placed: u8,
    /// What the window was opened for.
    context: Context,
    /// Since when its show owes it the system's focus ([`focus_owed`]).
    owed: Option<Instant>,
    /// When the probe stops waiting for it.
    deadline: Instant,
}

impl Watched {
    /// A window opened in `index`-th of [`PROBED`]'s modes, asked to show at
    /// once, watched until `within` has passed.
    fn open(
        target: &EventLoopWindowTarget<Arrived>,
        proxy: EventLoopProxy<Arrived>,
        (index, profile): (usize, &std::path::Path),
        within: Duration,
    ) -> Result<Self, Unopened> {
        let mode = PROBED.get(index).copied().unwrap_or(Mode::Light);
        let context = Context {
            locale: nc_catalog::Locale::En,
            channel: nc_channel::Channel::Production,
        };
        let opened = open(
            target,
            proxy,
            (context, profile),
            mode,
            (index, Some(OBSERVES)),
        )?;
        let mut showing = Showing::default();
        showing.want(true);
        apply(&opened, showing, false);
        let seen = Seen {
            hidden_when_opened: !opened.window.is_visible(),
            undecorated: !opened.window.is_decorated(),
            ..Seen::default()
        };
        Ok(Self {
            opened,
            showing,
            seen,
            viewport: None,
            shrunk: false,
            before: None,
            exercised: Exercised::default(),
            answered: false,
            held: 0,
            placed: 0,
            context,
            owed: None,
            deadline: Instant::now() + within,
        })
    }

    /// The system's focus asked for the window once its show owes it one and
    /// its system holds it visible ([`focus_owed`]).
    ///
    /// **As the window that ships asks for it** ([`Running`]), so the page a
    /// probe exercises is one in a window shown with that focus. A show asked
    /// for it in the same turn until 19d7165 moved the ask to [`focus_owed`]
    /// and left the probe's windows asking for none; on Windows, where a
    /// webview is built to take none ([`built_focused`]), the probe's page
    /// would then hold no focus at all. Nothing judges whether the system
    /// gave it, since a system may keep the focus where a person is.
    fn focus_if_owed(&mut self) {
        let (ask, owed) = focus_owed(
            self.owed,
            self.showing.shows(),
            self.opened.window.is_visible(),
            Instant::now(),
        );
        self.owed = owed;
        if ask {
            self.opened.window.set_focus();
        }
    }

    /// Takes in what its document said; whether the window has been watched
    /// to the end.
    fn heard(&mut self, said: &Said) -> bool {
        match *said {
            Said::Loaded => {
                self.seen.hidden_when_loaded = Some(!self.opened.window.is_visible());
                self.showing.loaded();
                let (_, owes) = apply(&self.opened, self.showing, false);
                if owes {
                    self.owed = Some(Instant::now());
                }
            }
            Said::Scale(thousandths) => self.opened.fit(thousandths),
            Said::FirstFrame(colour) => {
                self.seen.first_frame.get_or_insert(colour);
            }
            Said::Settled(colour) => {
                self.seen.settled = Some(colour);
                self.opened.send(vec![exercise(self.context)]);
                let least = least();
                self.opened
                    .resize(LogicalSize::new(least.width / 2.0, least.height / 2.0));
                self.shrunk = true;
                self.before = self.viewport;
            }
            // The first size the page says after the asking that differs
            // from the one it had then is the answer to it.
            Said::Viewport(width, height) => {
                self.viewport = Some((width, height));
                if self.shrunk && self.before != Some((width, height)) {
                    self.seen.least = Some((width, height));
                    return self.seen.footer.is_some();
                }
            }
            Said::Draft(ref text) => self.exercised.drafted = text == PROBED_DRAFT,
            Said::Action(action) => self.exercised.acted = action == Action::ExpandInfo,
            Said::Choose(List::Tabs, ref value) => {
                self.exercised.tabbed = *value == PROBED_TAB.to_string();
            }
            Said::Control(control) => self.exercised.collapsed = control == Control::Collapse,
            // Only the one hover the exercise makes counts, and a pointer
            // that leaves later takes nothing back.
            Said::Hover(ref target) => {
                self.exercised.hovered |= target.as_deref() == Some(Action::ExpandInfo.command());
            }
            Said::Exercised(
                [
                    enhanced,
                    kept,
                    written,
                    rails,
                    capped,
                    pointed,
                    refused,
                    lined,
                    stayed,
                    asked,
                ],
            ) => {
                self.seen.footer = Some(Exercised {
                    enhanced,
                    kept,
                    written,
                    rails,
                    capped,
                    pointed,
                    refused,
                    lined,
                    stayed,
                    unanswered: asked && !self.answered,
                    held: self.held == HEARD_HELD,
                    placed: self.placed == 2,
                    ..self.exercised
                });
                return self.seen.least.is_some();
            }
            // Each step counts only after the one before it, the page's own
            // hold and then the one the window told it of through the
            // engine's blur and focus; and a key said held once the window
            // said a loss stood undoes them all.
            Said::LeaderDown => self.held = u8::from(self.held == 0),
            Said::Held(Key::KeyQ, false) if self.held == 1 || self.held == 3 => self.held += 1,
            Said::LeaderUp if self.held == 2 || self.held == 4 => self.held += 1,
            Said::Held(..) | Said::LeaderUp if self.held == HEARD_HELD => self.held = 0,
            Said::Focus(Region::Info) if self.placed == 0 => self.placed = 1,
            Said::Focus(Region::Workspace) if self.placed == 1 => self.placed = 2,
            Said::LeaderUp
            | Said::Held(..)
            | Said::InMenu(_)
            | Said::Choose(..)
            | Said::Send(_)
            | Said::Active(..)
            | Said::Focus(_)
            | Said::Escape
            | Said::Scroll(..)
            | Said::Offer(_)
            | Said::Activate { .. }
            | Said::Page(_)
            | Said::Seen(_)
            | Said::Drew
            | Said::Bench(_) => {}
            Said::Answer(..) => self.answered = true,
        }
        false
    }
}

/// How long a probe tries to remove the folder its webviews kept their own
/// in before it leaves that folder to the system.
///
/// `WebView2`'s browser process holds files in that folder until it ends, a
/// moment after the last webview using it closed. This bounds the wait for
/// that end, so that a process that never ends cannot hold the probe.
const LETTING_GO: Duration = Duration::from_secs(20);

/// The folder a probe's webviews keep their own in, where a system's webview
/// keeps anything: a scratch made new and private under the system's
/// temporary one, `nc-desktop-probe-` and a nonce, and removed with
/// everything in it however the probe ends.
struct Scratch(std::path::PathBuf);

impl Scratch {
    /// A folder no other has named, made private.
    fn new() -> std::io::Result<Self> {
        let mut nonce = [0_u8; 8];
        nc_platform::random(&mut nonce)?;
        let folder = std::env::temp_dir().join(format!(
            "nc-desktop-probe-{:016x}",
            u64::from_le_bytes(nonce)
        ));
        nc_platform::create_private_directory(&folder)?;
        Ok(Self(folder))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // **Tried again until the webviews' own processes let go of it.** On
        // Windows this is WebView2's user data folder, which its browser
        // process holds until it ends, after the probe's last webview closed.
        // After a single try, a Windows runner found the folder still there.
        // A folder still not removed once `LETTING_GO` has passed is left to
        // the system's temporary folder to clear, and is no reason to fail
        // what the probe found.
        let deadline = Instant::now() + LETTING_GO;
        while std::fs::remove_dir_all(&self.0).is_err()
            && self.0.exists()
            && Instant::now() < deadline
        {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

/// Opens a window as the interface does in each of the light and the dark,
/// one after the other, each asked to show from the moment it is opened,
/// watched for `within` at most and closed: whether this system can host the
/// interface, asked with no daemon. **What its webviews keep of their own is
/// kept in a folder the probe makes and removes**, a scratch of its own.
///
/// # Errors
///
/// [`Unopened`], as [`open`] refuses, and [`Unopened::Profile`] where that
/// folder could not be made.
pub fn probe(within: Duration) -> Result<Probed, Unopened> {
    let profile = Scratch::new().map_err(Unopened::Profile)?;
    let mut event_loop = EventLoopBuilder::<Arrived>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    let mut watched = Some(Watched::open(
        &event_loop,
        proxy.clone(),
        (0, &profile.0),
        within,
    )?);
    let mut seen = [Seen::default(); PROBED.len()];
    let mut at = 0;
    let mut failed = None;
    event_loop.run_return(|event, target, flow| {
        let Some(current) = watched.as_mut() else {
            *flow = ControlFlow::Exit;
            return;
        };
        *flow = ControlFlow::WaitUntil(current.deadline);
        let done = match event {
            Event::UserEvent(Arrived::Said { window, said }) if window == at => {
                current.heard(&said)
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => {
                Instant::now() >= current.deadline
            }
            _ => false,
        };
        if !done {
            // The loop turns at once while the focus is owed a window its
            // system does not hold visible yet, as the window that ships does.
            current.focus_if_owed();
            if current.owed.is_some() {
                *flow = ControlFlow::WaitUntil(Instant::now());
            }
            return;
        }
        if let Some(slot) = seen.get_mut(at) {
            *slot = current.seen;
        }
        // **Closed**: the webview first, then the window it is drawn in.
        watched = None;
        at += 1;
        if at < PROBED.len() {
            match Watched::open(target, proxy.clone(), (at, &profile.0), within) {
                Ok(next) => {
                    *flow = ControlFlow::WaitUntil(next.deadline);
                    watched = Some(next);
                }
                Err(unopened) => {
                    failed = Some(unopened);
                    *flow = ControlFlow::Exit;
                }
            }
        } else {
            *flow = ControlFlow::Exit;
        }
    });
    drop(watched);
    drop(profile);
    if let Some(unopened) = failed {
        return Err(unopened);
    }
    let [light, dark] = seen;
    Ok(Probed {
        light,
        dark,
        light_backdrop: Theme::chosen(Mode::Light, noctua_design::model::Palette::DEFAULT, true)
            .backdrop(),
        dark_backdrop: Theme::chosen(Mode::Dark, noctua_design::model::Palette::DEFAULT, true)
            .backdrop(),
    })
}

/// The window this process shows of the state `shell` holds: the first —
/// the one kept hidden and ready from the first run (§12.1).
#[must_use]
pub fn this_window(shell: &Shell) -> Option<&crate::mirror::Window> {
    shell.windows.first()
}

/// Whether the state `mirror` holds shows this process's window; nothing
/// before the daemon has answered, and the window stays as it is.
#[must_use]
pub fn shown(mirror: &Mirror) -> Option<bool> {
    mirror
        .shell()
        .and_then(this_window)
        .map(|window| window.shown)
}

/// How many Leader taps raised this process's window, as the state `mirror`
/// holds it says; nothing before the daemon has answered ([`raised_since`]).
#[must_use]
pub fn raised(mirror: &Mirror) -> Option<u64> {
    mirror
        .shell()
        .and_then(this_window)
        .map(|window| window.raised)
}

/// The token of a compositor's activation the last tap that raised this
/// process's window came with, as the state `mirror` holds it says: what the
/// window hands the system as it takes the focus that tap owes it
/// (`nc_platform::webview::activated`), and nothing where the tap came with
/// none or the daemon has not answered.
#[must_use]
pub fn handed(mirror: &Mirror) -> Option<String> {
    mirror
        .shell()
        .and_then(this_window)
        .and_then(|window| window.activation.clone())
}

/// The token a window hands the system as it asks for the focus a show owes
/// it, from the state `mirror`: the one the state holds for its window where
/// a tap raised it (`tapped`), or where this show is the first to owe this
/// process's window the focus (`first`) — and none otherwise, so a later ask
/// never hands one an earlier tap came with.
///
/// **The first show hands it whatever owes the focus**, since a desktop's
/// first read of the state is no tap ([`raised_since`]): a tap that reached
/// the daemon before a desktop started in a dead one's place had read the
/// state showed that desktop's window with no token, which niri 26.04 left
/// out of sight with the keyboard on a program in full screen — measured at
/// Stage 16's end-to-end run, after a kill and after `start`. A token kept
/// from a tap long before is one the compositor refuses, which leaves the ask
/// as one with no token.
#[must_use]
pub fn to_hand(mirror: &Mirror, tapped: bool, first: bool) -> Option<String> {
    if tapped || first {
        handed(mirror)
    } else {
        None
    }
}

/// The token a show that owes this process's window the focus hands.
///
/// It is read from the state `mirror` ([`to_hand`]), and `owed_once` —
/// whether a show has owed the window the system's focus since the process
/// started — is set by it: the first such show hands the state's token
/// whatever raised the window, a later one only where a tap raised it
/// (`tapped`).
pub fn owe(owed_once: &mut bool, mirror: &Mirror, tapped: bool) -> Option<String> {
    let first = !*owed_once;
    *owed_once = true;
    to_hand(mirror, tapped, first)
}

/// What the event loop asks of the daemon, on the asking thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// `window.close` for this window, which the system asked to close.
    Close(u64),
    /// The secret this process was handed has been read: the asking
    /// connection is attached by it.
    Attach,
    /// A daemon was reached anew: the asking connection is made again, and
    /// attached where a secret is held.
    Renew,
    /// `confirmations.read` for the call held as this serial.
    Held(u64),
    /// The person's answer to the call held as `pending`: no command, sent
    /// on the attached connection alone.
    Settle {
        /// The call's serial.
        pending: u64,
        /// Whether the person confirmed it.
        confirmed: bool,
    },
    /// A command a key or a list runs, with its arguments: a refusal is said
    /// on the info line in `locale`, and once it ran, the prompt is cleared
    /// where `clear`.
    Dispatch {
        /// The command.
        command: String,
        /// Its arguments.
        arguments: nc_canon::Value,
        /// Whether the prompt is cleared once it ran.
        clear: bool,
        /// The locale a refusal is said in.
        locale: nc_catalog::Locale,
    },
    /// A note of what this window said at the rate it draws.
    Note(nc_ipc::Note),
    /// The registry, in each locale: the commands the list shows.
    Registry,
    /// `surfaces.read` for the surface of this identifier, which a page the
    /// window draws shows.
    Surface(String),
    /// The read a settings or a dev page shows, for the page of that
    /// identifier drawn in that place (`crate::pages::read_of`).
    Read {
        /// Where the page is drawn.
        place: crate::mirror::Place,
        /// The page.
        page: u64,
        /// The read.
        command: String,
        /// Its arguments.
        arguments: nc_canon::Value,
    },
}

impl Ask {
    /// The command it dispatches; nothing for a note, the registry, an attach
    /// or an answer to a held call, which dispatch nothing — **an answer is
    /// no command** (`NOCTUA.md §11.1`).
    #[must_use]
    pub fn command(&self) -> Option<&str> {
        match self {
            Self::Close(_) => Some("window.close"),
            Self::Held(_) => Some(HELD_READ),
            Self::Surface(_) => Some(SURFACE_READ),
            Self::Dispatch { command, .. } | Self::Read { command, .. } => Some(command),
            Self::Note(_) | Self::Registry | Self::Attach | Self::Renew | Self::Settle { .. } => {
                None
            }
        }
    }

    /// The arguments it dispatches its command with; nothing for what
    /// dispatches nothing.
    #[must_use]
    pub fn arguments(&self) -> Option<nc_canon::Value> {
        match self {
            Self::Close(window) => Some(nc_canon::Value::object([(
                "window",
                nc_canon::Value::Integer(i64::try_from(*window).unwrap_or(i64::MAX)),
            )])),
            Self::Held(serial) => Some(nc_canon::Value::object([(
                "serial",
                nc_canon::Value::Integer(i64::try_from(*serial).unwrap_or(i64::MAX)),
            )])),
            Self::Surface(surface) => Some(nc_canon::Value::object([(
                "surface",
                nc_canon::Value::text(surface.as_str()),
            )])),
            Self::Dispatch { arguments, .. } | Self::Read { arguments, .. } => {
                Some(arguments.clone())
            }
            Self::Note(_) | Self::Registry | Self::Attach | Self::Renew | Self::Settle { .. } => {
                None
            }
        }
    }

    /// `command` run with no argument, its refusal said in `locale`.
    #[must_use]
    pub fn bare(command: &str, locale: nc_catalog::Locale) -> Self {
        Self::Dispatch {
            command: command.to_owned(),
            arguments: nc_canon::Value::object(Vec::<(&str, nc_canon::Value)>::new()),
            clear: false,
            locale,
        }
    }
}

/// The command that reads one call held for the person's confirmation.
pub const HELD_READ: &str = "confirmations.read";

/// The command that reads one surface, with the tree it shows.
pub const SURFACE_READ: &str = "surfaces.read";

/// The command a press of a surface's control is (`crate::surface::activation`).
pub const ACTIVATE: &str = "surfaces.activate";

/// The commands the window shows something of before it runs them, each with
/// the command it reads what it shows from: before an undo, what
/// `kernel.history` names as the step it takes back, said on the info line
/// with the agent that made it (`crate::over::step_said`).
pub const SHOWN_BEFORE: [(&str, &str); 1] = [("kernel.undo", "kernel.history")];

/// The command the window reads what it shows from before it runs `command`,
/// where it shows something first ([`SHOWN_BEFORE`]).
#[must_use]
pub fn shown_before(command: &str) -> Option<String> {
    SHOWN_BEFORE
        .iter()
        .find(|(before, _)| *before == command)
        .map(|(_, shown)| (*shown).to_owned())
}

/// `window.show` for this window, as the window asks it for a call held
/// while it is hidden (`crate::over::raises`).
#[must_use]
pub fn show_asks(window: u64, locale: nc_catalog::Locale) -> Ask {
    Ask::Dispatch {
        command: "window.show".to_owned(),
        arguments: nc_canon::Value::object([(
            "window",
            nc_canon::Value::Integer(i64::try_from(window).unwrap_or(i64::MAX)),
        )]),
        clear: false,
        locale,
    }
}

/// How often a test's install is told what its window shows while its daemon
/// is lost, when no state moves to tell it: every other look.
pub const TOLD_EVERY: Duration = Duration::from_millis(500);

/// What activating the footer's control `action` asks: its command, with its
/// arguments, dispatched as the person — and **its refusal said on the info
/// line** in `locale`, as a key's or a list's is, never dropped.
#[must_use]
pub fn action_asks(action: Action, locale: nc_catalog::Locale) -> Ask {
    Ask::Dispatch {
        command: action.command().to_owned(),
        arguments: action.arguments(),
        clear: false,
        locale,
    }
}

/// How often the window looks at its alert line while its daemon is lost:
/// often enough that the line's restore follows its deadline within a blink,
/// and the mark a `noctua stop` writes is read within one.
pub const LOOKS_EVERY: Duration = Duration::from_millis(250);

/// The time now, in milliseconds since the Unix epoch, as the alert line's
/// deadline and a grant's `valid_until` are written; zero for a clock before
/// it.
pub(crate) fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}

/// Starts what the alert line runs, `run`, detached, as its spawner starts
/// the daemon of `layout`'s install: its standard error the daemon's own
/// file, made new and private, in a log directory made private where it is
/// not there — **and the variables that name a display taken out of this
/// window's environment** (`nc_ipc::Graphical::DISPLAYS`), as a service
/// manager outside the graphical session starts a daemon.
///
/// **So, on Linux, a daemon it starts itself starts no desktop as its kernel
/// serves**, while this window still holds the Leader's chord — the
/// countdown's, `--restored`, and the CLI's `start` where no restorer is
/// registered for the install, which starts the daemon itself: it starts one
/// where this window, its secret refused at its next reach, retires and
/// announces it runs — once it has given the chord back ([`given_back_then`]).
/// Started with this window's display, before a chord another program holds
/// was asked for again ([`listened`]), the countdown's restore started a
/// desktop that asked for the chord up to a heartbeat before this window
/// retired, which an X server refuses as another client's — said on the info
/// line as another program's — and the Leader then reached nothing once this
/// window had ended: in 6 of 6 runs under 16 busy loops, and in 1 of 1 with
/// this window's next reach planted 9 s on, which passed with the variables
/// taken out. On macOS and Windows a daemon starts its desktop as its kernel
/// serves whatever its variables name: on macOS, whether Carbon refuses a
/// chord this window still holds is not claimed, and one it refuses is not
/// asked for again; on Windows the daemon holds the chord, not this window.
///
/// **Not one the CLI asks a service manager for**: where the install's
/// restorer is registered, as a development install's is, the CLI's `start`
/// — restore now's and start's alike — asks the manager, which starts the
/// daemon in the manager's own environment and not in this one. Where the
/// graphical session gave that manager its display, that daemon starts its
/// desktop as its kernel serves, as one the manager restores does, and on
/// X11 that desktop, where it asks for the chord before this window retires,
/// asks for it again until this window, retired at its next reach of a
/// daemon, has given it back: a heartbeat at most, and the chord is asked
/// for again for two or more ([`listened`]). On Linux, where the session gave
/// that manager none, that daemon too starts no desktop as its kernel
/// serves, and starts one where this window retires and announces it runs.
///
/// # Errors
///
/// [`std::io::Error`] for a file that could not be made, or a program the
/// system did not start.
pub fn started(
    run: &Run,
    layout: &nc_channel::Layout,
) -> std::io::Result<nc_platform::process::Detached> {
    if let Some(log) = layout.daemon_err.parent()
        && !log.is_dir()
    {
        nc_platform::create_private_directory(log)?;
    }
    match std::fs::remove_file(&layout.daemon_err) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let standard_error = nc_platform::create_private(&layout.daemon_err)?;
    nc_platform::process::spawn_detached(
        &run.program,
        run.arguments,
        standard_error,
        nc_platform::process::Handed {
            removed: &nc_ipc::Graphical::DISPLAYS,
            ..nc_platform::process::Handed::default()
        },
    )
}

/// What the info line says of `refusal`, in `locale`: its code, and its
/// message in that locale — the catalog's sentence, which is what a person
/// reads (`NOCTUA.md §15.1`).
#[must_use]
pub fn refused_said(refusal: &nc_ipc::Refusal, locale: nc_catalog::Locale) -> String {
    let code = refusal.code;
    format!(
        "[{}] {}",
        code.code(),
        nc_catalog::message(code.message_key(), locale).unwrap_or(refusal.sentence.as_str())
    )
}

/// `info.say` with `text`, as the window runs it.
#[must_use]
pub fn say_on_the_info_line(text: &str) -> nc_canon::Value {
    nc_canon::Value::object([("text", nc_canon::Value::text(text))])
}

/// A runtime of one thread, for one connection.
fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
}

/// The asking connection's runtime, **which runs between two requests**: one
/// worker thread of its own, so the connection's ping after each heartbeat of
/// silence is sent while the asking thread waits for what the loop asks next
/// — a runtime driven only while a request is asked would send none, and the
/// daemon would drop the connection as silent, and the attach with it.
fn runtime_that_keeps_alive() -> std::io::Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .thread_name("noctua-asking-alive")
        .enable_io()
        .enable_time()
        .build()
}

/// Starts the thread that follows the daemon of `found`, handing what it
/// hears to the loop through `proxy` until the loop has ended.
fn following(found: Found, proxy: EventLoopProxy<Arrived>) -> std::io::Result<()> {
    let runtime = runtime()?;
    std::thread::Builder::new()
        .name("noctua-following".to_owned())
        .spawn(move || {
            runtime.block_on(crate::client::follow(&found, &mut |heard| match proxy
                .send_event(Arrived::Heard(heard))
            {
                Ok(()) => Flow::Go,
                Err(_) => Flow::Stop,
            }));
        })
        .map(drop)
}

/// Where the loop sends what it asks the daemon: the asking thread, which
/// outlives it.
pub type Asks = tokio::sync::mpsc::UnboundedSender<Ask>;

/// Whether `ask`, sent while a command the window runs is still unanswered,
/// lets that command run on alone: **an answer to a held call, and the read
/// that draws the question for one**, which never wait behind a command the
/// daemon may be holding for that very answer — the window's own call to what
/// cannot be undone, or to switch MCP on (`NOCTUA.md §11.1`). Anything else
/// waits for the command before it, so what the person does reaches the
/// daemon in the order it was done.
#[must_use]
pub const fn lets_run_aside(ask: &Ask) -> bool {
    matches!(ask, Ask::Held(_) | Ask::Settle { .. })
}

/// A command the window runs that was let run on alone, on the connection it
/// was lent: what it was called with — its name and its arguments'
/// canonical text — and its run, until it ends.
struct Aside {
    /// The command, and its arguments' canonical text.
    called: (String, String),
    /// Its run, which hands back the asker it was lent.
    running: tokio::task::JoinHandle<Box<Asker>>,
}

/// What woke the asking thread while a command ran: the command's end, with
/// the asker it was lent, or the next thing the loop asks — none once the
/// loop has ended.
enum Woke {
    /// The command ran.
    Ran(Result<Box<Asker>, tokio::task::JoinError>),
    /// The loop asked this.
    Asked(Option<Ask>),
}

/// Where the asking thread tells the loop what came of what it asked: the
/// loop's proxy, which wakes it, or what a test reads in the loop's place.
trait Tells: Clone + Send + 'static {
    /// Tells the loop `arrived`, which a loop that has ended does not hear.
    fn tell(&self, arrived: Arrived);
}

/// The loop's proxy tells the loop, and wakes it.
impl Tells for EventLoopProxy<Arrived> {
    /// Sends `arrived` to the loop, where it still runs.
    fn tell(&self, arrived: Arrived) {
        // A loop that has ended has no use for what came.
        let _ = self.send_event(arrived);
    }
}

/// Tells the loop through `proxy` what `asker`'s connection is to its
/// daemon, where it is not what the loop was last told, `told`, which it then
/// is.
///
/// **Told as soon as a request has made it so, and not only once what was
/// asked has ended** ([`Waiting::ran`]): a window whose attach a command's
/// connection had refused was told it retired only once that command was
/// answered, so it gave the Leader's chord back and announced where it runs
/// only then. A command the daemon answering holds for the person, which it
/// does only while its own desktop is attached, waits there until the
/// person answers, for up to the catalog's `confirmation_ttl_ms` — far
/// longer than the five seconds that desktop asks for the chord again
/// (`nc_platform::leader::ASKED_AGAIN_FOR`), so a person slower than those
/// left the chord refused it, and the Leader reaching nothing once this
/// window had ended. With no desktop of its own attached, that daemon
/// refuses such a command at once as unconfirmed, as it refuses any —
/// `NC-KERN-0032` for a switch of MCP to on, and `NC-KERN-0006` for the
/// rest.
fn standing_told(asker: &Asker, told: &mut Standing, proxy: &impl Tells) {
    if asker.standing() != *told {
        *told = asker.standing();
        proxy.tell(Arrived::Standing(*told));
    }
}

/// What the asking thread holds while a command it lent its connection to
/// runs: the queue the loop asks through, what was asked behind the command,
/// the commands let run on alone, and what the loop was last told the asking
/// connection is to its daemon.
struct Waiting<'held, T: Tells> {
    /// What the loop is told a command ran through, and what the asking
    /// connection is to its daemon.
    proxy: &'held T,
    /// What the loop was last told the asking connection is to its daemon.
    standing: &'held mut Standing,
    /// What the loop asks.
    asks: &'held mut tokio::sync::mpsc::UnboundedReceiver<Ask>,
    /// What was asked behind a command and is still to be asked.
    next: &'held mut std::collections::VecDeque<Ask>,
    /// The commands let run on alone.
    aside: &'held mut Vec<Aside>,
}

/// A command run on the connection lent it, and what is asked meanwhile.
impl<T: Tells> Waiting<'_, T> {
    /// Runs the command `dispatch` names on the connection `asker` lends it —
    /// the attached one, made first where none is held, so a call it makes is
    /// held where the daemon holds one — taking what the loop asks meanwhile
    /// into the queue, until it ran, when its connection is taken back, or
    /// until [`lets_run_aside`] lets it run on alone, what let it go asked
    /// first; false once the loop has ended.
    ///
    /// **What attaching made the asking connection is told the loop before
    /// the command runs** ([`standing_told`]): a window whose secret is
    /// refused here retires, and gives the Leader's chord back and announces
    /// where it runs, without waiting for the command — which the daemon
    /// answering holds for the person where its own desktop is attached, and
    /// refuses at once where none is.
    async fn ran(&mut self, asker: &mut Asker, dispatch: Ask) -> bool {
        let Ask::Dispatch {
            command,
            arguments,
            clear,
            locale,
        } = dispatch
        else {
            return true;
        };
        let _ = asker.attached().await;
        standing_told(asker, self.standing, self.proxy);
        let called = (command.clone(), arguments.to_canonical());
        let mut lent = Box::new(asker.lend());
        let told = self.proxy.clone();
        let mut running = tokio::spawn(async move {
            let refused = lent.run((&command, arguments), clear, locale).await;
            // A loop that has ended has no page to read again.
            told.tell(Arrived::Ran { command, refused });
            lent
        });
        loop {
            let woke = tokio::select! {
                ran = &mut running => Woke::Ran(ran),
                more = self.asks.recv() => Woke::Asked(more),
            };
            match woke {
                Woke::Ran(ran) => {
                    if let Ok(lent) = ran {
                        asker.take_back(*lent);
                    }
                    return true;
                }
                Woke::Asked(Some(more)) if lets_run_aside(&more) => {
                    self.next.push_front(more);
                    self.aside.push(Aside { called, running });
                    return true;
                }
                Woke::Asked(Some(more)) => self.next.push_back(more),
                Woke::Asked(None) => return false,
            }
        }
    }
}

/// Starts the thread that asks the daemon of `found` what the loop sends it,
/// in the order it is sent, until the loop has ended; what came of it reaches
/// the loop through `proxy`.
fn asking(
    found: Found,
    proxy: EventLoopProxy<Arrived>,
    secrets: std::sync::mpsc::Receiver<nc_ipc::Secret>,
) -> std::io::Result<Asks> {
    let runtime = runtime_that_keeps_alive()?;
    let (sender, asks) = tokio::sync::mpsc::unbounded_channel::<Ask>();
    std::thread::Builder::new()
        .name("noctua-asking".to_owned())
        .spawn(move || runtime.block_on(asks_in_turn(found, &proxy, asks, &secrets)))?;
    Ok(sender)
}

/// What the asking thread does: each thing the loop asks, asked of the daemon
/// of `found` in the order it was sent, and what came of it sent to the loop
/// through `proxy`, until the loop has ended.
///
/// **A command runs on the connection it is lent** ([`Asker::lend`]), the
/// attached one, while this waits for it — and takes nothing else meanwhile
/// unless [`lets_run_aside`] says so: then the command goes on alone, on that
/// connection, and what was asked behind it goes on a connection made anew,
/// the answer and the read first. So a call the daemon holds for the person —
/// the window's own among them — waits on its own connection, and the read
/// that draws its question, the person's answer to it, and everything the
/// window asks meanwhile go on; and a command that ran is handed its
/// connection back ([`Asker::take_back`]). **A call held is the window's own**
/// where it is the person's and names a command this window let run on alone,
/// with the same arguments, which has not ended (`crate::over::here`).
///
/// **What the asking connection is to its daemon is told the loop as soon as
/// a request has made it so** ([`standing_told`]): after each thing asked,
/// and before a command runs, so a window that retires does so, and gives
/// the Leader's chord back, while the command that found its secret refused
/// may still be held.
async fn asks_in_turn(
    found: Found,
    proxy: &impl Tells,
    mut asks: tokio::sync::mpsc::UnboundedReceiver<Ask>,
    secrets: &std::sync::mpsc::Receiver<nc_ipc::Secret>,
) {
    let mut asker = Asker::new(found);
    let mut standing = asker.standing();
    let mut next = std::collections::VecDeque::new();
    let mut aside: Vec<Aside> = Vec::new();
    loop {
        let ask = match next.pop_front() {
            Some(ask) => ask,
            None => match asks.recv().await {
                Some(ask) => ask,
                None => return,
            },
        };
        if let Ok(secret) = secrets.try_recv() {
            asker.hand(secret);
        }
        aside.retain(|one| !one.running.is_finished());
        match ask {
            Ask::Renew => {
                asker.renew();
                let _ = asker.attached().await;
            }
            Ask::Attach => {
                // A daemon that is not there is attached to by the next
                // request that reaches one.
                let _ = asker.attached().await;
            }
            Ask::Held(serial) => {
                let held = Ask::Held(serial);
                if let (Some(command), Some(args)) = (held.command(), held.arguments())
                    && let Ok(read) = asker.dispatch(command, args).await
                {
                    let called: Vec<(String, String)> =
                        aside.iter().map(|one| one.called.clone()).collect();
                    let pending = read
                        .ok()
                        .as_ref()
                        .and_then(Pending::read)
                        .map(|pending| crate::over::here(pending, &called));
                    proxy.tell(Arrived::Held(serial, pending));
                }
            }
            Ask::Surface(surface) => {
                let read = Ask::Surface(surface.clone());
                let surfaced = match (read.command(), read.arguments()) {
                    (Some(command), Some(args)) => match asker.dispatch(command, args).await {
                        Ok(Ok(answer)) => Surfaced::Answered(answer),
                        Ok(Err(_)) => Surfaced::Refused,
                        Err(_) => Surfaced::Unasked,
                    },
                    _ => Surfaced::Unasked,
                };
                proxy.tell(Arrived::Surface(surface, surfaced));
            }
            Ask::Read {
                place,
                page,
                command,
                arguments,
            } => {
                let read = asker.dispatch(&command, arguments).await.ok();
                proxy.tell(Arrived::Read {
                    place,
                    page,
                    command,
                    read,
                });
            }
            Ask::Settle { pending, confirmed } => {
                // A call no longer held was answered by its wait's end, which
                // the state then says; an answer the daemon did not take is
                // asked for again.
                let taken = asker.settle(pending, confirmed).await.is_ok();
                proxy.tell(Arrived::Settled(pending, taken));
            }
            Ask::Note(note) => {
                let taken = asker.note(note).await.is_ok();
                // A loop that has ended has no use for the answer.
                proxy.tell(Arrived::Told(taken));
            }
            Ask::Registry => registry_asked(&mut asker, proxy).await,
            dispatch @ Ask::Dispatch { .. } => {
                let mut waiting = Waiting {
                    proxy,
                    standing: &mut standing,
                    asks: &mut asks,
                    next: &mut next,
                    aside: &mut aside,
                };
                if !waiting.ran(&mut asker, dispatch).await {
                    return;
                }
            }
            other @ Ask::Close(_) => {
                if let (Some(command), Some(args)) = (other.command(), other.arguments()) {
                    // What the daemon answers reaches the window through the
                    // state it then holds.
                    let _ = asker.dispatch(command, args).await;
                }
            }
        }
        standing_told(&asker, &mut standing, proxy);
    }
}

/// The picture of `blob`, asked of the daemon `asker` reaches by
/// `surfaces.image.read`, sent to the loop through `proxy`: none where it was
/// refused, answered in any other shape, or no daemon answered.
async fn image_asked(asker: &mut Asker, proxy: &EventLoopProxy<Arrived>, blob: String) {
    let args = nc_canon::Value::object([("blob", nc_canon::Value::text(blob.as_str()))]);
    let picture = asker
        .dispatch(crate::assets::IMAGE_READ, args)
        .await
        .ok()
        .and_then(Result::ok)
        .as_ref()
        .and_then(crate::assets::picture_of);
    let _ = proxy.send_event(Arrived::Imaged(blob, picture));
}

/// The most pictures the window keeps answered, each at most
/// `[kernel] ui_image_bytes`, so what it keeps is bounded whatever the
/// surfaces show: sixteen mebibytes at the largest.
pub const PICTURES_KEPT: usize = 64;

/// Keeps `picture`, the one the daemon answered for `blob`, in `kept` — the
/// pictures the window answers the page's next request for at once — where
/// a surface it draws shows it, `shown`, and fewer than [`PICTURES_KEPT`] are
/// kept: **a picture is read once while its surface shows it**, whatever
/// draws the page asks it for again, and one past the bound is read again.
pub fn pictured(
    kept: &mut std::collections::BTreeMap<String, crate::assets::Picture>,
    (blob, picture): (String, crate::assets::Picture),
    shown: bool,
) {
    if shown && (kept.len() < PICTURES_KEPT || kept.contains_key(&blob)) {
        kept.insert(blob, picture);
    }
}

/// Lets go of every picture in `kept` that none of the surfaces the window
/// draws, `drawn`, shows.
///
/// **A picture is kept only while a surface drawn shows it**, so none is
/// answered from what the window keeps once nothing it draws shows it — a
/// picture the daemon's `surfaces.image.read` refuses by then — and what a
/// surface showed is let go as soon as nothing draws it, never only once
/// another surface is read.
pub fn unpictured(
    drawn: &std::collections::BTreeMap<String, crate::surface::View>,
    kept: &mut std::collections::BTreeMap<String, crate::assets::Picture>,
) {
    kept.retain(|blob, _| drawn.values().any(|view| view.pictures(blob)));
}

/// Forgets what the window holds of every surface no page of it shows any
/// longer, `shown` being the ones a page does.
///
/// What each was read as goes from `surfaces`, and the count it was read at
/// from `read`, so one shown again is read anew; and every picture kept in
/// `kept` that no surface left shows goes with them ([`unpictured`]). **The
/// last page showing a surface closed, nothing is read**, so a picture it
/// showed let go only when a surface is read again stayed kept, and
/// answered, for as long as no other was.
pub fn forget_unshown(
    shown: &[String],
    surfaces: &mut std::collections::BTreeMap<String, crate::surface::View>,
    read: &mut std::collections::BTreeMap<String, Option<u64>>,
    kept: &mut std::collections::BTreeMap<String, crate::assets::Picture>,
) {
    surfaces.retain(|surface, _| shown.contains(surface));
    read.retain(|surface, _| shown.contains(surface));
    unpictured(surfaces, kept);
}

/// Where the loop sends the blobs whose pictures the page asked for: the
/// picturing thread, which outlives it.
pub type Pictures = tokio::sync::mpsc::UnboundedSender<String>;

/// Starts the thread that reads the pictures the page asks for from the daemon
/// of `found`, one at a time, on a connection of its own, until the loop has
/// ended; each picture reaches the loop through `proxy`.
///
/// **Never on the asking thread**: a surface may show as many pictures as
/// its tree holds nodes, each read taking tens of milliseconds for a large
/// one, and on the connection the window asks everything else on in order
/// they stood in front of every key typed, every page read, and the read and
/// the answer of a call held for the person's confirmation — 600 of them made
/// a letter typed into the prompt reach the state four seconds late, measured
/// under `Xvfb` — while a call of the window's own held for that answer held
/// every picture behind it. Here, at most one picture is read at a time, and
/// none waits for, or holds back, what the window asks.
fn picturing(found: Found, proxy: EventLoopProxy<Arrived>) -> std::io::Result<Pictures> {
    let runtime = runtime_that_keeps_alive()?;
    let (sender, mut blobs) = tokio::sync::mpsc::unbounded_channel::<String>();
    std::thread::Builder::new()
        .name("noctua-picturing".to_owned())
        .spawn(move || {
            runtime.block_on(async {
                let mut asker = Asker::new(found);
                while let Some(blob) = blobs.recv().await {
                    image_asked(&mut asker, &proxy, blob).await;
                }
            });
        })?;
    Ok(sender)
}

/// The registry, asked of the daemon `asker` reaches in each locale, sent to
/// the loop through `proxy` once every locale answered.
async fn registry_asked(asker: &mut Asker, proxy: &impl Tells) {
    let mut listings = Vec::with_capacity(nc_catalog::Locale::ALL.len());
    for locale in nc_catalog::Locale::ALL {
        match asker.registry(*locale).await {
            Ok(listed) => listings.push(listed),
            Err(_) => break,
        }
    }
    if listings.len() == nc_catalog::Locale::ALL.len() {
        proxy.tell(Arrived::Registry(Commands::from_registry(&listings)));
    }
}

/// Sends the daemon the note of what this window said and has not told it,
/// where there is one and none is in flight.
fn tell(mirror: &mut Mirror, asks: &Asks) {
    // A note past its bound took its facts back, and says nothing.
    if let Some(Ok(note)) = mirror.to_tell()
        && asks.send(Ask::Note(note)).is_err()
    {
        mirror.told(false);
    }
}

/// What a press of the Leader comes to ([`acted`]), asked of the daemon
/// behind every fact the window said before it ([`Behind::ask`]).
///
/// **A fact said while a note is in flight waits for that note's answer**
/// ([`Mirror::to_tell`]), and an ask sent to the asking thread at once
/// overtook it: a loss of the system's focus that stood within a note's
/// round trip of a fact said — the window's size, measured under load —
/// sent the tap a press made while the loss waited ahead of the word that
/// seat 1's keyboard left the window ([`away_said`]), so the kernel judged
/// that tap with the keyboard still on the prompt line of a window shown,
/// rule 2's, and opened the leader menu in a window that takes no key; the
/// word came after, and the window, raised, took the focus back with the
/// menu open.
///
/// **Behind those facts, and held no longer by any said after it**: one said
/// after it in the place of one of them still in no note keeps that one's
/// place ([`Mirror::said`]), so the ask waits for the note that carries it,
/// the one the earlier would have gone in; and no other said after it holds
/// it. An ask held until no fact at all waited for a note was held by facts
/// said after it as well — a note carries one fact of each name, so a second
/// of a name said after it held it past the next note, and such facts said
/// faster than a note's round trip held it for as long as they came.
#[derive(Debug, Default)]
pub struct Behind(Vec<(u64, Ask)>);

/// What a press came to, held behind the facts said before it, and sent once
/// none of them waits for a note.
impl Behind {
    /// `ask` sent through `asks` behind every fact `mirror` holds said so far
    /// ([`Mirror::last_said`]): held, behind any held already, and every one
    /// held sent where no fact said before it waits for a note
    /// ([`Self::sent`]) — **a note in flight is ahead of them on the asking
    /// thread**, which takes one ask at a time, in the order sent; those held
    /// wait for [`Self::answered`].
    pub fn ask(&mut self, mirror: &Mirror, asks: &Asks, ask: Ask) {
        self.0.push((mirror.last_said(), ask));
        self.sent(mirror, asks);
    }

    /// The daemon answered the note in flight, `taken` or refused: `mirror`
    /// told so, the facts said since sent as the next note, and the asks
    /// held sent after it where no fact said before them waits for a note
    /// any longer.
    pub fn answered(&mut self, mirror: &mut Mirror, asks: &Asks, taken: bool) {
        mirror.told(taken);
        tell(mirror, asks);
        self.sent(mirror, asks);
    }

    /// The asks held, sent through `asks` in the order they were held, each
    /// once no fact `mirror` holds said before it waits for a note
    /// ([`Mirror::unsent`]) — once notes took the last of them, one fact of
    /// each name to a note, the earliest said first, or once a daemon reached
    /// anew forgot every one ([`Mirror::reconnected`]) — and never ahead of
    /// one held before it. Held otherwise.
    pub fn sent(&mut self, mirror: &Mirror, asks: &Asks) {
        let ready = self
            .0
            .iter()
            .take_while(|(said, _)| !mirror.unsent(*said))
            .count();
        for (_, ask) in self.0.drain(..ready) {
            // A loop that has ended has no use for what it asked.
            let _ = asks.send(ask);
        }
    }
}

/// What a press of the Leader came to, as the ask that runs it in `locale`:
/// `leader.tap` for a tap, the command a key held with the Leader runs, and
/// nothing where it came to nothing.
#[must_use]
pub fn acted(act: Option<Act>, locale: nc_catalog::Locale) -> Option<Ask> {
    match act? {
        Act::Tap => Some(Ask::Dispatch {
            command: nc_ipc::leader::TAP.to_owned(),
            arguments: nc_ipc::leader::tap(),
            clear: false,
            locale,
        }),
        Act::Run(command) => Some(Ask::bare(&command, locale)),
    }
}

/// What tells the desktop of a test's install to ask the system for the
/// Leader as a real install's desktop does ([`asks`]): set by the one suite
/// that presses the Leader on an X server of its own and holds what the
/// window's own registration makes of it there, and read by the window of an
/// install relocated under a namespace alone.
pub const ASKS_FOR_THE_LEADER: &str = "NC_DESKTOP_ASKS_FOR_THE_LEADER";

/// Whether the desktop of an install asks the system for the Leader, where
/// `listener` is the process that does on this system: the desktop, and for
/// an install a test `relocated` — which asks the system for nothing (§12.8)
/// — only where its test `told` it to ([`ASKS_FOR_THE_LEADER`]).
///
/// **The door widens a test's install alone**: a real install asks whatever
/// it is told, and a test's asks for its own channel's Leader on the display
/// it was handed, which its suite starts as an X server of its own — what a
/// process of the person's own could ask for itself.
#[must_use]
pub const fn asks(relocated: bool, listener: nc_ipc::leader::Listener, told: bool) -> bool {
    matches!(listener, nc_ipc::leader::Listener::Desktop) && (!relocated || told)
}

/// Whether a page's read is asked again because units of work closed since
/// the count the window held, `before`, as the count a watch answered now,
/// `after`, says: **another count, whichever way it moved** — the kernel's
/// turns back after the last whole number the wire writes, and a daemon
/// reached anew counts its own — or one where none was held.
#[must_use]
pub fn steps_moved(before: Option<u64>, after: Option<u64>) -> bool {
    after.is_some() && before != after
}

/// Whether the keys in force are read again: the daemon's count of the writes
/// of the keybinding configuration, `said`, is another number than the one
/// they were `read` at — larger or smaller, since the count turns to zero as
/// a revision does and a daemon started again begins at none.
#[must_use]
pub const fn reads_the_keys_again(read: u64, said: u64) -> bool {
    read != said
}

/// The Leader `to` asked of the system where it is not the one held, `from`:
/// **the new chord asked for first, and the old one let go only once it
/// was**, so a press between the two is never unheard — the registration
/// `held` holds replaced by what asking came to, `ask` — and what the info
/// line is then to say of it; nothing, and nothing asked, where the Leader is
/// the same (`NOCTUA.md §12.15`).
///
/// **On X11 a new chord another program holds is held, and nothing said of
/// it yet**: it is asked for again, and said, as at the window's start, only
/// once that has passed without it ([`listened`]).
pub fn rebind<H>(
    held: &mut Option<H>,
    (from, to): (nc_schema::keys::Leader, nc_schema::keys::Leader),
    ask: impl FnOnce() -> (Option<H>, Option<String>),
) -> Option<Option<String>> {
    if from == to {
        return None;
    }
    let (asked, unheard) = ask();
    drop(core::mem::replace(held, asked));
    Some(unheard)
}

/// What the info line says where a compositor's binding delivers the Leader:
/// the code a session that registers no global key is told by, its message
/// in `locale`, and the binding to make — the Leader, as a Linux keyboard
/// labels it, running `cli leader`.
#[must_use]
pub fn bound_said(
    leader: nc_schema::keys::Leader,
    cli: &std::path::Path,
    locale: nc_catalog::Locale,
) -> String {
    format!(
        "{} {}",
        refused_said(
            &nc_ipc::leader::refusal(&nc_platform::leader::Refused::ByBinding),
            locale
        ),
        crate::text::said_with(
            nc_catalog::interface::Text::LeaderBind,
            locale,
            &[
                (
                    "chord",
                    &leader.written_for(nc_schema::keys::Keyboard::Linux)
                ),
                ("command", &format!("{} leader", cli.display())),
            ],
        )
    )
}

/// The keyboard layout's own labels, read now (`nc_platform::keyboard`) — on
/// the thread this runs on, the event loop's, which is macOS's main one,
/// where the system reads them — in the session this process's environment
/// names.
fn labels_read() -> nc_platform::keyboard::Labels {
    nc_platform::keyboard::read(&|name| std::env::var_os(name))
}

/// On X11 a chord another program holds as the window asks for it is asked
/// for again for two of a connection's beats, `ipc_heartbeat_ms`, or longer.
///
/// **The first beat is the overlap this closes**: a window of Noctua's own
/// that retires as a desktop replacing it starts holds the chord until its
/// next reach of a daemon, a beat at most after that daemon answers — where
/// the daemon is one a service manager starts with the session's display,
/// which starts its desktop as its kernel serves. The second is margin for a
/// loaded machine: that window's turn of its loop, the release, and the
/// asking window's next try.
const _: () = assert!(
    nc_platform::leader::ASKED_AGAIN_FOR.as_millis()
        >= 2 * nc_catalog::DAEMON.ipc_heartbeat_ms as u128
);

/// Asks this system for the Leader of `keymap`, for the install `found`,
/// where its desktop is the listener: what is held for as long as the window
/// runs, and what the info line is to say where nothing is — the refusal,
/// or the binding a compositor delivers it by. A press, and a registration
/// lost, reach the loop through `proxy`.
///
/// **On X11 a chord another program holds is no refusal yet**: the
/// registration is held, asking for the chord again for
/// `nc_platform::leader::ASKED_AGAIN_FOR`, and the info line says nothing of
/// it unless that has passed without the chord, when its loss reaches the
/// loop through `proxy` as `[NC-CHAN-0020]`. So a window this one replaces,
/// which holds the chord until its next reach of a daemon retires it, hands
/// it over with nothing said. On macOS the refusal is said at once.
fn listened(
    found: &Found,
    keymap: &Keymap,
    proxy: &EventLoopProxy<Arrived>,
    locale: nc_catalog::Locale,
) -> (Option<nc_platform::leader::Held>, Option<String>) {
    if !asks(
        found.install.namespace.is_some(),
        nc_ipc::leader::listener(),
        std::env::var_os(ASKS_FOR_THE_LEADER).is_some(),
    ) {
        return (None, None);
    }
    let variable = |name: &str| std::env::var_os(name);
    let leader = keymap.part().leader;
    let (pressed, lost) = (proxy.clone(), proxy.clone());
    let listening = nc_ipc::leader::listen(nc_platform::leader::delivery(&variable), || {
        nc_platform::leader::register(
            leader,
            &variable,
            move || {
                // A loop that has ended has no use for a press.
                let _ = pressed.send_event(Arrived::Pressed);
            },
            move |why| {
                let said = refused_said(&nc_ipc::leader::refusal(&why), locale);
                let _ = lost.send_event(Arrived::Unheard(said));
            },
        )
    });
    match listening {
        Ok(nc_ipc::leader::Listening::Held(held)) => (Some(held), None),
        Ok(nc_ipc::leader::Listening::ByBinding) => (
            None,
            Some(bound_said(
                leader,
                &found.layout.install.join(&found.layout.cli),
                locale,
            )),
        ),
        Err(refusal) => (None, Some(refused_said(&refusal, locale))),
    }
}

/// The commands that open a page, which close the leader menu themselves
/// (§12.9): every other entry the window closes the menu for before it runs,
/// so a page's flip is never spent by the window.
pub const OPENS_A_PAGE: [&str; 6] = [
    "page.open",
    "page.settings",
    "page.help",
    "page.dev",
    "page.shortcuts",
    "page.actions",
];

/// What the window asks to run the leader menu's entry `command`, the menu
/// open as `menu` where it is: the menu closed first — unless the command
/// opens a page, which closes it and spends the menu's flip — then the
/// command, with no argument.
#[must_use]
pub fn entry_asks(command: &str, menu: Option<u64>, locale: nc_catalog::Locale) -> Vec<Ask> {
    let mut asks = Vec::new();
    if !OPENS_A_PAGE.contains(&command)
        && let Some(menu) = menu
    {
        asks.push(Ask::Dispatch {
            command: "page.close".to_owned(),
            arguments: nc_canon::Value::object([
                (
                    "page",
                    nc_canon::Value::Integer(i64::try_from(menu).unwrap_or(i64::MAX)),
                ),
                ("in", nc_canon::Value::text("drawer")),
            ]),
            clear: false,
            locale,
        });
    }
    asks.push(Ask::bare(command, locale));
    asks
}

/// What the window asks once `command` is chosen from a list, the prompt
/// asking for something where `asking`: the command run at once where it
/// takes no parameter — the prompt cleared once it ran, where it asked — and
/// otherwise the prompt kept on it, asking for its parameters; and whether
/// the prompt is then emptied and given the keyboard.
#[must_use]
pub fn chosen_asks(
    command: &crate::commands::Command,
    asking: bool,
    locale: nc_catalog::Locale,
) -> (Ask, bool) {
    if command.parameters.is_empty() {
        return (
            Ask::Dispatch {
                command: command.name.clone(),
                arguments: nc_canon::Value::object(Vec::<(&str, nc_canon::Value)>::new()),
                clear: asking,
                locale,
            },
            false,
        );
    }
    (
        Ask::Dispatch {
            command: "prompt.ask".to_owned(),
            arguments: nc_canon::Value::object([(
                "command",
                nc_canon::Value::text(command.name.as_str()),
            )]),
            clear: false,
            locale,
        },
        true,
    )
}

/// What choosing `value` from the prompt's list comes to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked {
    /// A command of the command list, chosen.
    Command(String),
    /// The prompt's draft completed with a parameter or a value offered.
    Draft(String),
}

/// What choosing `value` from the prompt's list comes to, the prompt asking
/// for `asking` and holding `draft`: a command the list holds, while it asks
/// for the command list; the draft completed by an offer the list makes, while
/// it asks for a command's parameters; nothing for any other value.
#[must_use]
pub fn picked(
    asking: Option<&crate::mirror::Asking>,
    draft: &str,
    value: &str,
    commands: &Commands,
) -> Option<Picked> {
    match asking? {
        crate::mirror::Asking::Commands => commands
            .named(value)
            .map(|command| Picked::Command(command.name.clone())),
        crate::mirror::Asking::Parameters { command, .. } => {
            let command = commands.named(command)?;
            crate::commands::offered(draft, command)
                .into_iter()
                .find(|offer| offer.value() == value)
                .map(|offer| Picked::Draft(crate::commands::completed(draft, &offer)))
        }
    }
}

/// What the window asks once the prompt is sent with no row of a list to
/// open, asking for `asking` and holding `draft`: the command it asks the
/// parameters of, run with what the draft gives it and the prompt cleared
/// once it ran; where the prompt asks for nothing and its text filters a
/// list drawn, `filtering`, nothing — the lists say nothing matches, and a
/// row they held would have been opened ([`walked`]); **and where the prompt
/// asks for nothing and filters no list, the info line saying so**
/// (`NOCTUA.md §12.7`) — a text sent where nothing reads it, in the window's
/// locale, the text kept for the person to change — since no AI exists;
/// nothing while it asks for anything else, or for an empty text, which
/// sends nothing.
#[must_use]
pub fn sent_asks(
    (asking, draft): (Option<&crate::mirror::Asking>, &str),
    filtering: bool,
    commands: &Commands,
    locale: nc_catalog::Locale,
) -> Option<Ask> {
    let Some(asking) = asking else {
        if filtering && crate::pages::filters(typed_by(false, draft)) {
            return None;
        }
        return (!draft.trim().is_empty()).then(|| Ask::Dispatch {
            command: "info.say".to_owned(),
            arguments: say_on_the_info_line(&crate::text::said(
                nc_catalog::interface::Text::PromptNothingHandles,
                locale,
            )),
            clear: false,
            locale,
        });
    };
    let crate::mirror::Asking::Parameters { command, .. } = asking else {
        return None;
    };
    let command = commands.named(command)?;
    Some(Ask::Dispatch {
        command: command.name.clone(),
        arguments: crate::commands::arguments(draft, command),
        clear: true,
        locale,
    })
}

/// What Esc runs: `prompt.clear` while the prompt asks for something, which
/// closes its list, and otherwise `drawer.back`, which closes what is focused
/// in the drawer or goes back one sub-page there (§12.8, §12.11).
#[must_use]
pub const fn escaped(asking: bool) -> &'static str {
    if asking {
        "prompt.clear"
    } else {
        "drawer.back"
    }
}

/// Whether `value`, an option the page says the keyboard moved to, is a
/// target a seat's selection may name: one to 64 ASCII letters, digits or
/// `-_.:/`, as `shell.hover` takes one.
#[must_use]
pub fn is_target(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.:/".contains(&byte))
}

/// What the prompt filters a page's list by, its text `draft` as
/// `crate::pages::filter_of` reads it — where it opens no list of its own —
/// while it asks for nothing, and nothing while it is `asking` for something,
/// a command's parameters, whose text is no filter (`NOCTUA.md §12.7`).
fn typed_by(asking: bool, draft: &str) -> &str {
    if asking {
        ""
    } else {
        crate::pages::filter_of(draft)
    }
}

/// What the window says once the page said the system's own pointer is over
/// `target`, or over nothing that names one: that seat's pointer fact, where
/// it differs from what `mirror` holds of it — as this window said it, or as
/// the state holds it — and nothing where it is the same, so a pointer that
/// stays over one target is said once.
#[must_use]
pub fn hover_said(mirror: &Mirror, target: Option<String>) -> Option<Fact> {
    let differs =
        mirror.hovered(crate::seat::SYSTEMS_OWN, crate::mirror::By::Pointer) != target.as_deref();
    differs.then_some(Fact::Hover {
        seat: crate::seat::SYSTEMS_OWN,
        by: crate::mirror::By::Pointer,
        target,
    })
}

/// The pages `window` of `shell` draws in a box that scrolls them, by their
/// identifiers: the one in front of its workspace area, and the drawer's page
/// in focus while the drawer is open and shows no list of the prompt's —
/// the pages whose scroll the window says and draws (`NOCTUA.md §12.1`).
#[must_use]
pub fn scrolled_pages(shell: &Shell, window: Option<u64>) -> Vec<u64> {
    let front = window
        .and_then(|window| shell.windows.iter().find(|held| held.id == window))
        .and_then(|held| held.focused);
    let drawer = shell
        .drawer
        .focused
        .filter(|_| shell.asking.is_none() && !shell.drawer.collapsed);
    let mut pages: Vec<u64> = front.into_iter().chain(drawer).collect();
    pages.dedup();
    pages
}

/// What the window says once a box a page scrolls in settled.
///
/// The page said it settled `to` CSS pixels from its top: `page.scroll`'s
/// fact, for a page `window` draws scrolled ([`scrolled_pages`]), where it
/// differs from what `mirror` holds of it — as this window said it, or as the
/// state holds it, so a place said once is not said again; nothing for any
/// other page, which a fact would name to have the kernel refuse it and take
/// the note's other facts back with it.
#[must_use]
pub fn scroll_said(mirror: &Mirror, window: Option<u64>, (page, to): (u64, u32)) -> Option<Fact> {
    let drawn = scrolled_pages(mirror.shell()?, window).contains(&page);
    (drawn && mirror.scroll(page) != Some(to)).then_some(Fact::Scroll { page, to })
}

/// The script that tells the page how far each page `window` draws scrolled
/// is, as `mirror` holds it — as this window said it, or as the state holds
/// it, none being its top — so a box drawn for a page is scrolled where the
/// page was (`window.noctua.scrolled` in [`crate::page::SCRIPT`]).
#[must_use]
pub fn scrolls_told(mirror: &Mirror, window: Option<u64>) -> String {
    let told = mirror
        .shell()
        .map(|shell| {
            scrolled_pages(shell, window)
                .into_iter()
                .map(|page| {
                    (
                        page.to_string(),
                        nc_canon::Value::Integer(i64::from(mirror.scroll(page).unwrap_or(0))),
                    )
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    format!(
        "window.noctua.scrolled({});",
        nc_canon::Value::object(told).to_canonical()
    )
}

/// The list the prompt walks while its text filters the lists drawn.
///
/// The lists, `lists`, are the sidebar's while it is shown, then each the
/// workspace area's page draws, then each the drawer's page draws, each by its
/// name and its rows' values in their order; and the row a send opens is
/// **the row the system's keyboard walked to**, `selected`, in the first list
/// holding it, **or else the first row of the first list holding one**;
/// nothing where none holds a row (`NOCTUA.md §12.7`).
#[must_use]
pub fn walked(lists: &[(String, Vec<String>)], selected: Option<&str>) -> Option<(String, String)> {
    selected
        .and_then(|selected| {
            lists
                .iter()
                .find(|(_, values)| values.iter().any(|value| value == selected))
                .map(|(list, _)| (list.clone(), selected.to_owned()))
        })
        .or_else(|| {
            lists.iter().find_map(|(list, values)| {
                values.first().map(|first| (list.clone(), first.clone()))
            })
        })
}

/// What choosing the row `value` of the list named `list` runs.
///
/// On the sidebar's, `page.focus` on that page in `window`'s workspace area,
/// for a page that area holds (`crate::sidebar::chosen`); on a list a page of
/// `paged` draws — the workspace area's, then the drawer's — what choosing
/// that entry there runs (`crate::pages::runs`); and nothing for a row the
/// list does not hold.
#[must_use]
pub fn chosen_in(
    (list, value): (&str, &str),
    (shell, window): (&Shell, Option<u64>),
    paged: &[Option<crate::pages::View>; 2],
) -> Option<(String, nc_canon::Value)> {
    if list == List::Sidebar.name() {
        let window = window?;
        return crate::sidebar::chosen(shell, window, value)
            .map(|page| crate::sidebar::chosen_run(page, window));
    }
    let (place, part) = crate::pages::listed(list)?;
    let view = paged[slot(place)].as_ref()?;
    crate::pages::runs(
        view,
        None,
        &crate::pages::Word::Picked {
            place,
            part,
            value: value.to_owned(),
        },
    )
}

/// What the page in front of the workspace area declares to the modeline.
///
/// A settings, a help or a dev page drawn there, `page`, declares its kind's
/// glyph and its title ([`crate::pages::identity`]); a plugin's surface drawn
/// there, `surface`, the surface kind's glyph and the title the plugin gave
/// it (`NOCTUA.md §12.5`); and any other page nothing, as the home page
/// declares nothing until Stage 17, nor does a surface titled nothing.
#[must_use]
pub fn declared(
    page: Option<&crate::pages::View>,
    surface: Option<&crate::surface::View>,
) -> Option<crate::footer::Identity> {
    page.and_then(crate::pages::identity).or_else(|| {
        surface
            .filter(|surface| !surface.title.trim().is_empty())
            .map(|surface| crate::footer::Identity {
                glyph: crate::drawer::glyph_of(crate::mirror::Kind::Surface),
                title: surface.title.clone(),
            })
    })
}

/// What one draw of the window shows, built by [`composed`] from what the
/// window holds alone.
#[derive(Debug, Clone, PartialEq)]
pub struct Composed {
    /// The drawer, the page it shows in focus among it.
    pub drawer: crate::drawer::View,
    /// The page in front of the workspace area and the drawer's page in
    /// focus, where each is a settings, a help or a dev page.
    pub paged: [Option<crate::pages::View>; 2],
    /// The sidebar, its list filtered by the prompt while it is shown.
    pub sidebar: crate::sidebar::View,
    /// The row the prompt walks, by its list's name and its value.
    pub walking: Option<(String, String)>,
    /// Whether the prompt's text filters a list drawn.
    pub filtered: bool,
    /// The surface the workspace area's page in front shows, as last read.
    pub workspace: Option<crate::surface::View>,
    /// The page in front of the workspace area.
    pub front: Option<u64>,
    /// The footer: the page in front declared in its modeline and the list
    /// the prompt controls named on its prompt — none before the daemon's
    /// state is held.
    pub footer: Option<crate::footer::View>,
}

/// The footer, the drawer, the sidebar and the workspace area of one draw,
/// from the state `mirror` holds and what this window said, each surface a
/// page shows as the window last read it, `surfaces`, and each place's page
/// over what its read came to, `held`, in `context`.
///
/// **Every list the prompt's text filters is filtered, and the row it walks
/// marked** ([`walked`]): the sidebar's while it is shown, then each list of
/// the workspace area's page and of the drawer's; and **the page in front of
/// the workspace area declares itself to the modeline** ([`declared`]): a
/// settings, a help or a dev page drawn there, or the surface it shows, by the
/// title its plugin gave it (`NOCTUA.md §12.5`, §12.7, §12.14).
#[must_use]
pub fn composed(
    mirror: &Mirror,
    (commands, keymap): (&Commands, &Keymap),
    (held, surfaces): (
        &[crate::pages::Kept; 2],
        &std::collections::BTreeMap<String, crate::surface::View>,
    ),
    context: Context,
) -> Composed {
    let draft = mirror.draft().unwrap_or_default().to_owned();
    let selected = mirror
        .hovered(1, crate::mirror::By::Keyboard)
        .map(str::to_owned);
    let shell = mirror.shell();
    let window = shell.and_then(this_window).map(|window| window.id);
    let drawn = |surface: Option<String>| surface.and_then(|id| surfaces.get(&id));
    let mut drawer = crate::drawer::view(
        shell,
        &draft,
        selected.as_deref(),
        (keymap, commands),
        context.locale,
    );
    drawer.surface = drawn(shell.and_then(crate::drawer::surface_shown)).cloned();
    let workspace = drawn(
        shell
            .zip(window)
            .and_then(|(shell, window)| front_surface(shell, window)),
    );
    let locale = context.locale;
    let typed = typed_by(shell.is_some_and(|shell| shell.asking.is_some()), &draft);
    let page_of = |place: crate::mirror::Place, page: Option<&crate::mirror::Page>| {
        // The page's flow as this window said it, over the state's
        // (`crate::mirror::Mirror::flow`), so what a person typed is drawn
        // before the daemon takes it.
        let flowed = crate::mirror::Page {
            flow: mirror.flow(page?.id).cloned(),
            ..page?.clone()
        };
        let page = &flowed;
        let topic = crate::pages::topic_of(page, commands)?;
        let kept = &held[slot(place)];
        let mut view = crate::pages::view(
            (page, &topic),
            place,
            commands,
            (kept.answer(), kept.refusal()),
            (typed, selected.as_deref()),
            locale,
        );
        if let Some(labels) = keymap.labels() {
            view.labelled(labels);
        }
        Some(view)
    };
    let mut paged = [
        page_of(
            crate::mirror::Place::Workspace,
            shell
                .zip(window)
                .and_then(|(shell, window)| front_page(shell, window)),
        ),
        page_of(
            crate::mirror::Place::Drawer,
            shell.and_then(crate::drawer::page_shown),
        ),
    ];
    let mut sidebar = crate::sidebar::view(shell, window, selected.as_deref(), (typed, locale));
    let lists: Vec<(String, Vec<String>)> = sidebar
        .listed()
        .into_iter()
        .chain(paged.iter().flatten().flat_map(crate::pages::View::lists))
        .collect();
    let filtering = crate::pages::filters(typed);
    let walking = if filtering {
        walked(&lists, selected.as_deref())
    } else {
        None
    };
    if let Some((list, value)) = &walking {
        if list == List::Sidebar.name() {
            sidebar.walk(value);
        } else {
            for view in paged.iter_mut().flatten() {
                view.walk(list, value);
            }
        }
    }
    drawer.page.clone_from(&paged[1]);
    let front = shell
        .zip(window)
        .and_then(|(shell, window)| shell.windows.iter().find(|held| held.id == window))
        .and_then(|held| held.focused);
    let footer = shell.map(|shell| {
        let mut footer = crate::footer::view(Some(shell), context);
        footer.controls = drawer
            .controls()
            .or_else(|| walking.as_ref().map(|(list, _)| list.clone()));
        footer.page = declared(paged[0].as_ref(), workspace);
        footer
    });
    Composed {
        drawer,
        filtered: filtering && !lists.is_empty(),
        paged,
        sidebar,
        walking,
        workspace: workspace.cloned(),
        front,
        footer,
    }
}

/// What the window says once the page said the system's own keyboard moved
/// to the option `value` of a list: that seat's keyboard fact, its selection
/// on `value`, where `value` is a target `shell.hover` takes; nothing for any
/// other value.
#[must_use]
pub fn selection_said(value: String) -> Option<Fact> {
    is_target(&value).then_some(Fact::Hover {
        seat: crate::seat::SYSTEMS_OWN,
        by: crate::mirror::By::Keyboard,
        target: Some(value),
    })
}

/// The surface the workspace area of the window `window` of `shell` shows:
/// the one the page in front of its stack shows, where that page is of the
/// `surface` kind — its topic, the surface's identifier.
#[must_use]
pub fn front_surface(shell: &Shell, window: u64) -> Option<String> {
    shell
        .windows
        .iter()
        .find(|held| held.id == window)
        .and_then(|held| held.focused)
        .and_then(|page| shell.pages.get(&page))
        .filter(|page| page.kind == crate::mirror::Kind::Surface)
        .and_then(|page| page.topic.clone())
}

/// The page in front of the workspace area of the window `window` of `shell`,
/// where it is a settings, a help or a dev page (`crate::pages`).
#[must_use]
pub fn front_page(shell: &Shell, window: u64) -> Option<&crate::mirror::Page> {
    shell
        .windows
        .iter()
        .find(|held| held.id == window)
        .and_then(|held| held.focused)
        .and_then(|page| shell.pages.get(&page))
        .filter(|page| {
            matches!(
                page.kind,
                crate::mirror::Kind::Settings
                    | crate::mirror::Kind::Help
                    | crate::mirror::Kind::Dev
            )
        })
}

/// The slot a place's page is kept in: the workspace area's first, the
/// drawer's second.
const fn slot(place: crate::mirror::Place) -> usize {
    match place {
        crate::mirror::Place::Workspace => 0,
        crate::mirror::Place::Drawer => 1,
    }
}

/// The language the environment names, as the window resolves a language the
/// person leaves to the system: of `LC_ALL`, `LC_MESSAGES` and `LANG`, in
/// that order, the first set and not empty — Brazilian Portuguese where it
/// opens with `pt`, English otherwise, as the CLI reads it.
#[must_use]
pub fn locale_of(variable: &dyn Fn(&str) -> Option<String>) -> nc_catalog::Locale {
    match ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|name| variable(name))
        .find(|value| !value.is_empty())
    {
        Some(value) if value.starts_with("pt") => nc_catalog::Locale::PtBR,
        _ => nc_catalog::Locale::En,
    }
}

/// The mode the appearance setting `appearance` asks for.
#[must_use]
pub const fn mode_of(appearance: crate::mirror::Appearance) -> Mode {
    match appearance {
        crate::mirror::Appearance::System => Mode::System,
        crate::mirror::Appearance::Light => Mode::Light,
        crate::mirror::Appearance::Dark => Mode::Dark,
    }
}

/// The surfaces the window `window` of `shell` shows: the one the page in
/// front of its workspace area shows, where that page is of the `surface`
/// kind, and the one the drawer's page in focus shows
/// (`crate::drawer::surface_shown`) — each by its identifier, the page's
/// topic, once.
#[must_use]
pub fn surfaces_shown(shell: &Shell, window: u64) -> Vec<String> {
    let mut shown: Vec<String> = Vec::new();
    for surface in front_surface(shell, window)
        .into_iter()
        .chain(crate::drawer::surface_shown(shell))
    {
        if !shown.contains(&surface) {
            shown.push(surface);
        }
    }
    shown
}

/// Which of the surfaces `shown` the window reads by `surfaces.read` now,
/// what the surfaces show having moved `count` times as the state says: each
/// it has not read at that count — never read, or read before the kernel
/// said what the surfaces show moved again — as `asked` holds the count each
/// was read at.
#[must_use]
pub fn to_read(
    shown: &[String],
    asked: &std::collections::BTreeMap<String, Option<u64>>,
    count: Option<u64>,
) -> Vec<String> {
    shown
        .iter()
        .filter(|surface| asked.get(*surface) != Some(&count))
        .cloned()
        .collect()
}

/// What the window holds of the surfaces its pages show: what each was read
/// as, how many times what the surfaces show had moved when it was read, and
/// the pictures the daemon answered for them.
///
/// **Held as one, and decided here alone**, so none of the three is forgotten
/// without the others: a surface no page shows any longer is forgotten with
/// its count and every picture only it showed ([`Surfaces::read_anew`]), a
/// surface read anew lets go of every picture it no longer shows
/// ([`Surfaces::surfaced`]), and a daemon reached anew takes all of it
/// ([`Surfaces::reached`]) — so **a picture is kept only while a surface the
/// window draws shows it**, whichever way the surface stopped showing it.
#[derive(Debug, Default)]
pub struct Surfaces {
    /// What each surface a page of the window shows was read as, by its
    /// identifier.
    drawn: std::collections::BTreeMap<String, crate::surface::View>,
    /// How many times what the surfaces show had moved when each surface a
    /// page of the window shows was read, by its identifier.
    read: std::collections::BTreeMap<String, Option<u64>>,
    /// The pictures the daemon answered, by the blob's hash, kept while a
    /// surface drawn shows them ([`pictured`]).
    pictured: std::collections::BTreeMap<String, crate::assets::Picture>,
}

impl Surfaces {
    /// Which surfaces the window of the state `mirror` holds reads anew.
    ///
    /// Each is one a page of the window shows and the window has not read
    /// at the count the state gives of what the surfaces show ([`to_read`]),
    /// and is held as read at it; before that, every surface no page shows
    /// any longer is forgotten, with every picture only those showed
    /// ([`forget_unshown`]): **the last page showing a surface closed,
    /// nothing is read**, so this is where its pictures go.
    #[must_use]
    pub fn read_anew(&mut self, mirror: &Mirror) -> Vec<String> {
        let shown = mirror
            .shell()
            .and_then(|shell| this_window(shell).map(|window| surfaces_shown(shell, window.id)))
            .unwrap_or_default();
        forget_unshown(&shown, &mut self.drawn, &mut self.read, &mut self.pictured);
        let count = mirror.surfaces();
        let reading = to_read(&shown, &self.read, count);
        for surface in &reading {
            self.read.insert(surface.clone(), count);
        }
        reading
    }

    /// Takes what `surfaces.read` came to for `surface`, and says whether
    /// the window draws anew.
    ///
    /// A surface it reads still is drawn as its tree read, or forgotten where
    /// the kernel no longer holds it open, and every picture no surface drawn
    /// shows then is let go ([`unpictured`]); one no daemon answered is read
    /// again at the next state, which draws nothing new, as an answer for a
    /// surface the window no longer reads does not.
    pub fn surfaced(&mut self, surface: String, surfaced: Surfaced) -> bool {
        if !self.read.contains_key(&surface) {
            return false;
        }
        match surfaced {
            Surfaced::Answered(answer) => match crate::surface::answered(&surface, &answer) {
                Some(view) => {
                    self.drawn.insert(surface, view);
                }
                None => {
                    self.drawn.remove(&surface);
                }
            },
            Surfaced::Refused => {
                self.drawn.remove(&surface);
            }
            Surfaced::Unasked => {
                self.read.remove(&surface);
                return false;
            }
        }
        unpictured(&self.drawn, &mut self.pictured);
        true
    }

    /// The picture kept for `blob`, which the page's request for it is
    /// answered with at once.
    #[must_use]
    pub fn kept(&self, blob: &str) -> Option<&crate::assets::Picture> {
        self.pictured.get(blob)
    }

    /// Keeps `picture`, the one the daemon answered for `blob`, where a
    /// surface drawn shows it ([`pictured`]).
    pub fn imaged(&mut self, blob: String, picture: crate::assets::Picture) {
        let shown = self.drawn.values().any(|view| view.pictures(&blob));
        pictured(&mut self.pictured, (blob, picture), shown);
    }

    /// What each surface a page of the window shows was read as, by its
    /// identifier.
    #[must_use]
    pub const fn drawn(&self) -> &std::collections::BTreeMap<String, crate::surface::View> {
        &self.drawn
    }

    /// Forgets all of it once the window reached a daemon: the surfaces are
    /// another daemon's, read again once it says which, and no picture the
    /// daemon before answered is answered from what the window keeps.
    pub fn reached(&mut self) {
        *self = Self::default();
    }
}

/// What the window asked its system for last, of a size or a place, and how
/// many of the system's reports of it it has not heard yet: **a report heard
/// while one is owed is the window's own doing, never a gesture's**, so what
/// the window applied of the state is never said back to it as the system's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Echo<T> {
    /// What it asked for last.
    asked: Option<T>,
    /// How many reports it has not heard yet.
    owed: u32,
}

impl<T: Copy + PartialEq> Echo<T> {
    /// The window asked its system for `value`, the window standing at `now`
    /// as far as it knows: one report more is owed — none where it stands
    /// there already, which the system reports nothing of.
    pub fn asked(&mut self, value: T, now: Option<T>) {
        if now == Some(value) {
            return;
        }
        self.asked = Some(value);
        self.owed = self.owed.saturating_add(1);
    }

    /// Whether the system's report of `value` is the window's own doing: one
    /// heard while a report is owed — the one asked last, which settles every
    /// report owed, since a system may report two asks as one, or another,
    /// which settles one.
    pub fn own(&mut self, value: T) -> bool {
        if self.owed == 0 {
            return false;
        }
        if self.asked == Some(value) {
            self.owed = 0;
        } else {
            self.owed -= 1;
        }
        true
    }
}

/// The most a window's page is each way in CSS pixels, as `window.resize`
/// takes it: its schema's bound, which a test holds this to.
pub const SIZE_MAX: i64 = 65_535;

/// The nearest and the farthest a window's corner is each way in logical
/// pixels, as `window.move` takes it: its schema's bounds, which a test holds
/// these to.
pub const PLACE_BOUNDS: (i64, i64) = (-32_768, 32_767);

/// What the window says once its page is `size` CSS pixels, a report its
/// system gave and not one of the window's own: that window's size, where it
/// is `window` of the state, the window is shown — no gesture moves a window
/// nobody sees — the size within what `window.resize` takes, and another than
/// the one `mirror` holds; nothing otherwise, so a note never carries a fact
/// its command would refuse and take the note's other facts back with it.
#[must_use]
pub fn size_said(
    mirror: &Mirror,
    window: Option<u64>,
    (width, height): (i64, i64),
    shown: bool,
) -> Option<Fact> {
    let window = window.filter(|_| shown)?;
    let within = (i64::from(nc_catalog::KERNEL.shell_window_min_width)..=SIZE_MAX).contains(&width)
        && (i64::from(nc_catalog::KERNEL.shell_window_min_height)..=SIZE_MAX).contains(&height);
    (within && mirror.size(window) != Some((width, height))).then_some(Fact::Size {
        window,
        size: (width, height),
    })
}

/// What the window says once its corner is `at` in logical pixels, a report
/// its system gave and not one of the window's own: that window's place,
/// held to what `window.move` takes and said as [`size_said`] says a size.
#[must_use]
pub fn place_said(
    mirror: &Mirror,
    window: Option<u64>,
    (x, y): (i64, i64),
    shown: bool,
) -> Option<Fact> {
    let window = window.filter(|_| shown)?;
    let bounds = PLACE_BOUNDS.0..=PLACE_BOUNDS.1;
    (bounds.contains(&x) && bounds.contains(&y) && mirror.place(window) != Some((x, y)))
        .then_some(Fact::Place { window, at: (x, y) })
}

/// `value`, a size or a place the state holds, as the system's pixels a
/// window is asked in: the state holds each to a bound far inside `i32`.
fn pixels(value: i64) -> f64 {
    f64::from(i32::try_from(value).unwrap_or(if value < 0 { i32::MIN } else { i32::MAX }))
}

/// `value`, a coordinate the system said in logical pixels, rounded to the
/// nearest whole one: what a test's install prints of where a window is.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a coordinate on a screen, rounded first, and a value past `i64` saturates, \
              which `as` does for a float"
)]
fn rounded(value: f64) -> i64 {
    value.round() as i64
}

/// Where `window`'s corner is, in the system's logical pixels rounded to
/// whole ones, where the system says.
fn corner(window: &Window) -> Option<(i64, i64)> {
    let scale_factor = window.scale_factor();
    window.outer_position().ok().map(|corner| {
        let corner = corner.to_logical::<f64>(scale_factor);
        (rounded(corner.x), rounded(corner.y))
    })
}

/// What the event loop keeps beside the window: the state mirrored, the keys
/// in force, the commands the list shows, the Leader as heard, where the
/// keyboard was last put, the size and the place last applied, and, for a
/// test's install, where what the window shows is said.
struct Running<'said> {
    /// What the window knows of itself.
    context: Context,
    /// The interface's state, as this window holds it.
    mirror: Mirror,
    /// Whether the window is shown.
    showing: Showing,
    /// The keys in force.
    keymap: Keymap,
    /// The commands the list shows.
    commands: Commands,
    /// The Leader, as the window hears it.
    leader: crate::keys::Leader,
    /// The system's focus, as the window acts on it.
    system_focus: SystemFocus,
    /// Whether the window's last word of seat 1's keyboard, as the system's
    /// focus moved, was that the keyboard left it ([`Windowed::left`]).
    left: bool,
    /// Since when a show or a tap owes the window the system's focus, until
    /// it is asked ([`focus_owed`]).
    owed: Option<Instant>,
    /// The token of a compositor's activation the tap that owes the window
    /// the system's focus came with — or the one the state held, at the
    /// first show that owes it ([`to_hand`]) — handed the system as the focus
    /// is asked and dropped with what is owed ([`Running::focus_if_owed`]).
    handed: Option<String>,
    /// Whether a show or a tap has owed this window the system's focus since
    /// the process started: the first that does hands the token the state
    /// holds, whatever raised the window ([`owe`]).
    owed_once: bool,
    /// Where seat 1's keyboard is in the page, as far as the window knows:
    /// where it last put it, or where the page last said it went — kept
    /// while the state holds it in no part of this window, so a window that
    /// takes the system's focus back says it there again ([`back_said`]).
    placed: Option<Region>,
    /// How many Leader taps raised this window, as the state last read said
    /// it — none before one was read since a daemon was reached
    /// ([`raised_since`]).
    taps: Option<u64>,
    /// What the info line is to say of the Leader, where it is not heard.
    unheard: Option<String>,
    /// The install whose daemon this window is a view of, and whose keys
    /// these are, read again when a setting wrote them.
    found: Found,
    /// What a press of the Leader, and a registration lost, reach the loop
    /// through.
    proxy: EventLoopProxy<Arrived>,
    /// Where the thread that wakes the loop at the moment it asks for is told
    /// each moment ([`woken_at`]), and the moment told it last ([`to_tell`]).
    waking: (std::sync::mpsc::Sender<Instant>, Option<Instant>),
    /// The Leader this window asked the system for, held on this thread, the
    /// event loop's, until the window retired, the loop has ended or a
    /// setting changed it.
    held: Option<nc_platform::leader::Held>,
    /// The count of writes of the keybinding configuration the keys in force
    /// were read at (`Mirror::keys`).
    keys_read: u64,
    /// The pages that draw keys this window read the keyboard layout's labels
    /// for last: the leader menu and the settings pages shown then
    /// ([`Running::relabelled`]).
    labelled_for: Vec<u64>,
    /// The asking thread.
    asks: Asks,
    /// What presses of the Leader came to, held behind facts the window said
    /// before them that wait for a note.
    behind: Behind,
    /// The size the state asked last that the window applied, or the one it
    /// said its system gave it.
    sized: Option<(i64, i64)>,
    /// The place the state asked last that the window applied, or the one it
    /// said its system gave it.
    moved: Option<(i64, i64)>,
    /// What the window asked its system for of its page's size.
    sizing: Echo<(i64, i64)>,
    /// What the window asked its system for of its corner's place.
    placing: Echo<(i64, i64)>,
    /// The size the page last said it is, in CSS pixels.
    viewport: Option<(i64, i64)>,
    /// What the window holds of the surfaces its pages show: what each was
    /// read as, the count it was read at and the pictures kept for them.
    surfaces: Surfaces,
    /// The page's requests for a picture waiting for the daemon's answer, by
    /// the blob's hash: one `surfaces.image.read` asked for each hash however
    /// many wait on it, and every one answered by what it came to.
    images: std::collections::BTreeMap<String, Vec<crate::assets::Imaging>>,
    /// Where the blobs whose pictures the page asked for are sent: the
    /// picturing thread ([`picturing`]).
    pictures: Pictures,
    /// Where a line saying what the window and its page show goes, for a
    /// test's install alone ([`witnessed_line`]).
    witness: Option<&'said mut dyn FnMut(&str)>,
    /// What a run that says what the benchmark asks of it, `--bench`, waits
    /// for of its page ([`crate::bench`]); none for any other run.
    bench: Option<Framing>,
    /// What the asking connection is to its daemon.
    standing: Standing,
    /// The serial `confirmations.read` was last asked for.
    read: Option<u64>,
    /// The call held that the window asks the person about, once read.
    pending: Option<Pending>,
    /// The serial the person answered here last, which is not asked again
    /// unless the daemon did not take the answer.
    answered: Option<u64>,
    /// The call whose question is drawn, while one is.
    question: Option<u64>,
    /// The call whose question is drawn in the window shown, and since when.
    stood: Option<(u64, Instant)>,
    /// The call the window was last shown for.
    raised: Option<u64>,
    /// When a test's install was last told what the window shows while its
    /// daemon is lost.
    told: Option<Instant>,
    /// The daemon's absence, while it is lost.
    absence: Option<Absence>,
    /// The alert line drawn, while the daemon is lost.
    line: Option<Line>,
    /// When the alert line was looked at last.
    looked: Option<Instant>,
    /// What the alert line started, kept until it ended.
    restoring: Vec<nc_platform::process::Detached>,
    /// The language the environment names, which a language the person
    /// leaves to the system is.
    system_locale: nc_catalog::Locale,
    /// What the settings, help or dev page each place shows read: the
    /// workspace area's, then the drawer's ([`slot`]).
    pages: [crate::pages::Kept; 2],
    /// What each place drew last of a settings, a help or a dev page, which a
    /// word the page says of one is read against.
    paged: [Option<crate::pages::View>; 2],
    /// The list the prompt walked as the window drew last, and the row in it
    /// a send opens, while its text filters the lists drawn ([`walked`]);
    /// and whether it filtered any list then.
    walked: (Option<(String, String)>, bool),
    /// The workspace area's markup, beside what it was drawn from.
    workspace_drawn: Option<(WorkspaceDrawn, String)>,
    /// The drawer's markup, beside what it was drawn from.
    drawer_drawn: Option<(crate::drawer::View, String)>,
}

/// What a run measured for the benchmark waits for of its page before it
/// asks it for a witness (`crate::bench`), so the witness's own work is never
/// inside the frame the benchmark times.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Framing {
    /// Nothing: a witness is asked as it comes.
    Nothing,
    /// The first frame drawn after a show, asked and not said yet.
    Asked,
    /// That frame, and a witness asked meanwhile, asked once it is said.
    Owed,
}

/// What the workspace area is drawn from: the surface or the page in front of
/// it, the locale, and the page in front, whose scroll its box holds — so a
/// page that did not move is not rendered again.
type WorkspaceDrawn = (
    Option<crate::surface::View>,
    Option<crate::pages::View>,
    nc_catalog::Locale,
    Option<u64>,
);

impl Running<'_> {
    /// Sends `ask` to the asking thread, which outlives the loop.
    fn ask(&self, ask: Ask) {
        let _ = self.asks.send(ask);
    }

    /// What reached the loop of what the surfaces show: what `surfaces.read`
    /// came to for a surface, and what came of a picture ([`Self::pictures`]).
    fn of_the_surfaces(&mut self, opened: &mut Opened, arrived: Arrived) {
        match arrived {
            Arrived::Surface(surface, surfaced) => self.surfaced(opened, surface, surfaced),
            pictured => self.pictures(pictured),
        }
    }

    /// What reached the loop of a picture: the page's request for one —
    /// answered at once with a picture kept for a surface drawn, and held
    /// otherwise until the daemon answers for its blob, which is asked once,
    /// of the picturing thread ([`picturing`]), whatever else waits on it —
    /// and what the daemon came to for a blob, which answers every request
    /// waiting on it and is kept while a surface drawn shows it.
    fn pictures(&mut self, arrived: Arrived) {
        match arrived {
            Arrived::Image(imaging) => {
                if let Some(picture) = self.surfaces.kept(&imaging.hash) {
                    imaging.served(Some(picture));
                    return;
                }
                let blob = imaging.hash.clone();
                let waiting = self.images.entry(blob.clone()).or_default();
                let first = waiting.is_empty();
                waiting.push(imaging);
                if first {
                    let _ = self.pictures.send(blob);
                }
            }
            Arrived::Imaged(blob, picture) => {
                for imaging in self.images.remove(&blob).unwrap_or_default() {
                    imaging.served(picture.as_ref());
                }
                if let Some(picture) = picture {
                    self.surfaces.imaged(blob, picture);
                }
            }
            _ => {}
        }
    }

    /// `command` with `arguments`, run as the person; once it ran, the prompt
    /// is cleared where `clear`.
    fn run(&self, command: &str, arguments: nc_canon::Value, clear: bool) {
        self.ask(Ask::Dispatch {
            command: command.to_owned(),
            arguments,
            clear,
            locale: self.context.locale,
        });
    }

    /// Takes `fact`, which this window says, and tells the daemon.
    fn said(&mut self, fact: Fact) {
        self.mirror.said(fact);
        tell(&mut self.mirror, &self.asks);
    }

    /// The window `mirror` shows: its identifier.
    fn window(&self) -> Option<u64> {
        self.mirror
            .shell()
            .and_then(this_window)
            .map(|window| window.id)
    }

    /// The leader menu's page, while it is open in focus in the drawer.
    fn menu(&self) -> Option<u64> {
        let shell = self.mirror.shell()?;
        let id = shell.drawer.focused.filter(|_| !shell.drawer.collapsed)?;
        (shell.pages.get(&id)?.kind == crate::mirror::Kind::Leader).then_some(id)
    }

    /// The window sized and placed as the state asks, where it asks what the
    /// window has not applied yet — or said itself, so a size its system gave
    /// it is never asked of it again — each owed as a report of the window's
    /// own doing ([`Echo`]).
    fn arranged(&mut self, opened: &mut Opened) {
        let Some(window) = self.window() else {
            return;
        };
        let (size, place) = (self.mirror.size(window), self.mirror.place(window));
        if let Some((width, height)) = asked_anew(size, self.sized) {
            self.sizing.asked((width, height), self.viewport);
            opened.size_to(LogicalSize::new(pixels(width), pixels(height)));
            self.sized = Some((width, height));
        }
        if let Some((x, y)) = asked_anew(place, self.moved) {
            self.placing.asked((x, y), corner(&opened.window));
            opened.place_at(LogicalPosition::new(pixels(x), pixels(y)));
            self.moved = Some((x, y));
        }
    }

    /// The page said it is `width` × `height` CSS pixels: a size its system
    /// gave the window — its own gesture, a window manager's, a screen that
    /// changed — said to the state as `window.resize`'s fact, unless the
    /// window asked for it ([`size_said`]).
    fn sized_by_the_system(&mut self, opened: &Opened, (width, height): (u32, u32)) {
        let size = (i64::from(width), i64::from(height));
        self.viewport = Some(size);
        if self.sizing.own(size) {
            return;
        }
        if let Some(fact) = size_said(&self.mirror, self.window(), size, opened.shown()) {
            self.sized = Some(size);
            self.said(fact);
        }
    }

    /// The system said the window's corner is at `position`: a place its
    /// system gave it, in logical pixels rounded to whole ones, said to the
    /// state as `window.move`'s fact unless the window asked for it
    /// ([`place_said`]); and a test's install told where the window is.
    fn placed_by_the_system(&mut self, opened: &Opened, position: tao::dpi::PhysicalPosition<i32>) {
        let corner = position.to_logical::<f64>(opened.window.scale_factor());
        let at = (rounded(corner.x), rounded(corner.y));
        if !self.placing.own(at)
            && let Some(fact) = place_said(&self.mirror, self.window(), at, opened.shown())
        {
            self.moved = Some(at);
            self.said(fact);
        }
        self.witness(opened);
    }

    /// The read each place's settings or dev page shows asked, where it is
    /// first shown, stale, or a followed read is due ([`crate::pages::Kept`]),
    /// and what a place no longer shows forgotten.
    fn read_pages(&mut self) {
        let now = Instant::now();
        let window = self.window();
        let shell = self.mirror.shell();
        let shown = [
            shell
                .zip(window)
                .and_then(|(shell, window)| front_page(shell, window)),
            shell.and_then(crate::drawer::page_shown),
        ];
        let places = [
            crate::mirror::Place::Workspace,
            crate::mirror::Place::Drawer,
        ];
        let mut asked = Vec::new();
        for (place, page) in places.into_iter().zip(shown) {
            let wanted = page
                .and_then(|page| crate::pages::topic_of(page, &self.commands))
                .and_then(|topic| crate::pages::read_of(&topic, &self.commands));
            let id = page.map(|page| page.id);
            if let (Some(page), Some((command, arguments))) =
                (id, self.pages[slot(place)].next(id, wanted, now))
            {
                asked.push(Ask::Read {
                    place,
                    page,
                    command,
                    arguments,
                });
            }
        }
        for ask in asked {
            self.ask(ask);
        }
    }

    /// What the read of `command` for the page drawn in `place` came to,
    /// `read`: kept for it, its refusal said in the window's locale, and the
    /// page drawn again where it is the read the page holds.
    fn read_came(
        &mut self,
        (place, page): (crate::mirror::Place, u64),
        command: &str,
        read: Option<Result<nc_canon::Value, nc_ipc::Refusal>>,
        opened: &mut Opened,
    ) {
        let locale = self.context.locale;
        let answer = read.map(|read| match read {
            Ok(value) => crate::pages::Answer::Answered(value),
            Err(refusal) => crate::pages::Answer::Refused(refused_said(&refusal, locale)),
        });
        if self.pages[slot(place)].answered(page, command, answer) {
            self.redraw(opened);
            self.witness(opened);
        }
    }

    /// A command the window ran, `command`, has ended — refused, as the info
    /// line said, where `refused` holds what it said: every page's read is
    /// stale, a key capture's chord the set refused stands on its capture
    /// (`crate::pages::Kept::ran`), and each page shown is read again.
    fn ran(&mut self, command: &str, refused: Option<&str>) {
        let mut added = Vec::new();
        for kept in &mut self.pages {
            if kept.ran(command, refused)
                && let Some(page) = kept.page()
            {
                added.push(page);
            }
        }
        // **A binding added, its page goes back from the command it chose**
        // (`crate::pages::Kept::ran`), as the kernel's `page.back`, so the
        // row that adds one is ready for the next.
        for page in added {
            self.run(
                "page.back",
                nc_canon::Value::object([(
                    "page",
                    nc_canon::Value::Integer(i64::try_from(page).unwrap_or(i64::MAX)),
                )]),
                false,
            );
        }
        self.read_pages();
    }

    /// Whether a page shown follows its read, so the loop wakes for it.
    fn follows(&self) -> bool {
        self.paged
            .iter()
            .flatten()
            .any(|view| matches!(view.shows, crate::pages::Shows::Read { follows: true, .. }))
    }

    /// What the page said a person did on a settings, a help or a dev page:
    /// run as the command it names on the page drawn where it was said
    /// (`crate::pages::runs`), and a walk said as seat 1's selection.
    fn page_word(&mut self, word: &crate::pages::Word) {
        use crate::pages::Word;
        let place = match word {
            Word::Walked(value) => {
                if let Some(fact) = selection_said(value.clone()) {
                    self.said(fact);
                }
                return;
            }
            Word::Picked { place, .. }
            | Word::Pressed { place, .. }
            | Word::Captured { place, .. }
            | Word::Flow { place, .. } => *place,
        };
        let at = slot(place);
        // **A flow of small tasks moves by a fact**, said as a note in the
        // order it moved (`crate::pages::flow_fact`); its last task finished
        // runs its command once, a finish said again before that ended
        // running nothing, and the page goes back from the flow once that
        // ran unrefused (`crate::pages::Kept::word_runs`).
        if let Some(fact) = self.paged[at]
            .as_ref()
            .and_then(|view| crate::pages::flow_fact(view, word))
        {
            self.said(fact);
            return;
        }
        let ran = match self.paged[at].as_ref() {
            Some(view) => self.pages[at].word_runs(view, word),
            None => None,
        };
        if let Some((command, arguments)) = ran {
            self.run(&command, arguments, false);
        }
    }

    /// The window speaking the language and drawn in the mode the
    /// interface's settings say (`NOCTUA.md §12.15`): a language left to the
    /// system the environment's, and a mode left to it the one the system
    /// preferred when the window opened — the document's root, the window and
    /// the webview told a mode that changed, and the page its language.
    fn follow_the_settings(&mut self, opened: &mut Opened) {
        let Some(settings) = self.mirror.shell().map(|shell| shell.settings) else {
            return;
        };
        let locale = settings.language.chosen().unwrap_or(self.system_locale);
        let rethemed = opened.retheme(mode_of(settings.appearance));
        if locale != self.context.locale || rethemed {
            self.context.locale = locale;
            opened.send(vec![format!(
                "window.noctua.root('{}', '{}');",
                locale.tag(),
                opened.theme.mode().as_str()
            )]);
        }
    }

    /// Asks `surfaces.read` for each surface [`Surfaces::read_anew`] says the
    /// window reads now.
    fn read_surfaces(&mut self) {
        for surface in self.surfaces.read_anew(&self.mirror) {
            self.ask(Ask::Surface(surface));
        }
    }

    /// What `surfaces.read` came to for `surface`, drawn where the window
    /// still reads it ([`Surfaces::surfaced`]).
    fn surfaced(&mut self, opened: &mut Opened, surface: String, surfaced: Surfaced) {
        if self.surfaces.surfaced(surface, surfaced) {
            self.redraw(opened);
            self.witness(opened);
        }
    }

    /// The page asked what it shows, for a test's install, once its document
    /// has loaded and while its window is not drawn out of sight
    /// ([`asks_its_witness`]) — and, while the first frame after a show is
    /// still to be said for the benchmark, once it has been. **Held on macOS
    /// alone**, the one system that draws a window out of sight: the
    /// benchmark's suite holds each reopening after a crash's window put away
    /// before the Leader was sent to it ([`crate::bench::ready_when_tapped`]).
    fn witness(&mut self, opened: &Opened) {
        if let Some(framing @ (Framing::Asked | Framing::Owed)) = self.bench.as_mut() {
            *framing = Framing::Owed;
        } else if self.witness.is_some()
            && asks_its_witness(self.showing.is_loaded(), opened.unseen.is_some())
        {
            opened.send(vec!["window.noctua.witness();".to_owned()]);
        }
    }

    /// What the page's half of the benchmark said, `heard`, printed for a run
    /// with `--bench`; a frame said ends the wait, and a witness owed meanwhile
    /// is asked then.
    fn bench_heard(&mut self, opened: &Opened, heard: crate::bench::Heard) {
        let Some(framing) = self.bench else {
            return;
        };
        if let Some(witness) = self.witness.as_mut() {
            witness(&crate::bench::line(heard));
        }
        if matches!(heard, crate::bench::Heard::Framed { .. }) {
            self.bench = Some(Framing::Nothing);
            if framing == Framing::Owed {
                self.witness(opened);
            }
        }
    }

    /// The steps `asked` handed to the page, for a run with `--bench`.
    fn bench_asked(&self, opened: &Opened, asked: crate::bench::Asked) {
        if self.bench.is_some() {
            opened.send(vec![crate::bench::script(asked)]);
        }
    }

    /// What the page said it shows, `seen`, printed with what the system says
    /// of the window and the digest of what the page holds, for a test's
    /// install.
    fn witnessed(&mut self, opened: &Opened, seen: &Witnessed) {
        if let Some(witness) = self.witness.as_mut() {
            let window = Windowed {
                shown: opened.shown(),
                decorated: opened.window.is_decorated(),
                at: corner(&opened.window),
                attached: self.standing == Standing::Attached,
                here: self.question.is_some()
                    && self.pending.as_ref().is_some_and(|pending| pending.here),
                focused: self.system_focus.holds(),
                left: self.left,
                scale: opened.thousandths,
            };
            witness(&witnessed_line(window, opened.drawing.digest(), seen));
        }
    }

    /// The footer, the drawer, the sidebar and the workspace area drawn from
    /// the state and what this window said ([`composed`]) — each surface a
    /// page shows drawn as the window last read it, and read again where what
    /// the surfaces show moved since — every seat but the system's own told
    /// to the page, how far each page drawn is scrolled told to it
    /// ([`scrolls_told`]), and seat 1's keyboard put where the state says.
    fn redraw(&mut self, opened: &mut Opened) {
        self.relabelled(opened);
        self.read_surfaces();
        self.read_pages();
        let Composed {
            drawer,
            paged,
            sidebar,
            walking,
            filtered,
            workspace,
            front,
            footer,
        } = composed(
            &self.mirror,
            (&self.commands, &self.keymap),
            (&self.pages, self.surfaces.drawn()),
            self.context,
        );
        let locale = self.context.locale;
        let shell = self.mirror.shell();
        let window = self.window();
        self.walked = (walking, filtered);
        let workspace_key: WorkspaceDrawn = (workspace, paged[0].clone(), locale, front);
        let workspace_markup = match &self.workspace_drawn {
            Some((key, markup)) if *key == workspace_key => markup.clone(),
            _ => {
                let markup = crate::surface::workspace_markup(
                    workspace_key.0.as_ref().map(|view| (view, locale)),
                    workspace_key.1.as_ref().map(|view| (view, locale)),
                    front,
                );
                self.workspace_drawn = Some((workspace_key, markup.clone()));
                markup
            }
        };
        let drawer_markup = match &self.drawer_drawn {
            Some((key, markup)) if *key == drawer => markup.clone(),
            _ => {
                let markup = crate::drawer::markup(&drawer);
                self.drawer_drawn = Some((drawer.clone(), markup.clone()));
                markup
            }
        };
        self.paged = paged;
        let footer = shell
            .zip(footer)
            .map(|(shell, footer)| (crate::footer::markup(&footer), shell.draft.as_str()));
        let mut scripts = opened.drawing.parts(
            footer,
            drawer_markup,
            (crate::sidebar::markup(&sidebar), workspace_markup),
        );
        let told = match (shell, window) {
            (Some(shell), Some(window)) => crate::seat::script(&crate::seat::told(shell, window)),
            _ => crate::seat::NONE.to_owned(),
        };
        let redrawn = !scripts.is_empty();
        scripts.extend(opened.drawing.seats(told, redrawn));
        scripts.extend(
            opened
                .drawing
                .scrolls(scrolls_told(&self.mirror, window), redrawn),
        );
        opened.send(scripts);
        self.keyboard(opened);
    }

    /// What stands over the interface, drawn: the question for the oldest
    /// call held that was not answered here, asked for first where it was
    /// not read yet, and the alert line. A call the state no longer lists is
    /// asked about no longer. **A question drawn in a window the state says
    /// is hidden shows the window**, as the state shows it, once for each
    /// call (`crate::over::raises`).
    fn over(&mut self, opened: &mut Opened) {
        let oldest = crate::over::asked(self.mirror.held(), self.answered);
        self.pending = crate::over::kept(self.pending.take(), oldest);
        if oldest != self.read {
            self.read = oldest;
            if let Some(serial) = oldest {
                self.ask(Ask::Held(serial));
            }
        }
        let title = self
            .pending
            .as_ref()
            .and_then(|pending| self.commands.named(&pending.command))
            .and_then(|command| command.texts(self.context.locale))
            .map(|texts| texts.title.clone());
        let waiting = crate::over::waiting(self.mirror.held(), self.answered);
        let view = crate::over::view(
            self.pending
                .as_ref()
                .map(|pending| (pending, title.as_deref(), waiting)),
            self.standing == Standing::Attached,
            self.answered,
            self.line,
            self.context.locale,
        );
        let question = view.question.as_ref().and(oldest);
        if crate::over::raises(question, shown(&self.mirror), self.raised) {
            self.raised = question;
            if let Some(window) = self.window() {
                self.ask(show_asks(window, self.context.locale));
            }
        }
        self.question = question;
        let scripts = opened.drawing.over(crate::over::markup(&view));
        opened.send(scripts);
        self.stands(opened);
    }

    /// Since when the question drawn has stood in the window shown, as it is
    /// now (`crate::over::stood`).
    fn stands(&mut self, opened: &Opened) {
        self.stood = crate::over::stood(self.stood, self.question, opened.shown(), Instant::now());
    }

    /// The window shown or hidden as the state and its document say, and
    /// owed the system's focus where this shows it or a Leader tap `tapped`
    /// it ([`apply`]), which is asked once the system holds it visible
    /// ([`Running::focus_if_owed`]); one shown by this tells its page, and a
    /// question in it stands from now — none takes an answer for having
    /// stood in a window nobody saw.
    fn shows(&mut self, opened: &mut Opened, tapped: bool) {
        if self.showing.shows() {
            self.in_sight(opened);
        }
        let (showed, owes) = apply(opened, self.showing, tapped);
        if owes {
            self.owed = Some(Instant::now());
            self.handed = owe(&mut self.owed_once, &self.mirror, tapped);
        }
        self.focus_if_owed(opened, showed);
        if showed {
            self.showing.drawn();
            self.stood = None;
            let mut scripts = vec!["window.noctua.shown();".to_owned()];
            if let Some(framing) = self.bench.as_mut() {
                if *framing == Framing::Nothing {
                    *framing = Framing::Asked;
                }
                scripts.push(crate::bench::FRAMED.to_owned());
            }
            opened.send(scripts);
            self.came(crate::bench::Moment::Shown);
        }
        self.stands(opened);
    }

    /// The window drawn out of sight once, where it is to be now
    /// ([`draws_unseen`]) — on macOS alone, whose webview it is drawn by
    /// (`nc_platform::webview::Unseen`) — and its page asked to say when it
    /// has drawn a frame there (`window.noctua.unseen`); put away once it
    /// said so and `WebKit` then said it repainted the page
    /// ([`Running::drew`], [`Running::repainted`]), at [`OUT_OF_SIGHT_FOR`]
    /// at the latest, or as a show comes ([`Running::shows`]). A page never
    /// asked never says it, which the benchmark's suite refuses on macOS
    /// ([`crate::bench::ready_when_tapped`]).
    fn out_of_sight(&mut self, opened: &mut Opened) {
        if !draws_unseen(self.showing, opened.unoccluded) {
            return;
        }
        self.showing.drawn();
        if let Some(unseen) = nc_platform::webview::Unseen::drawn(&opened.window) {
            opened.unseen = Some((unseen, Instant::now()));
            self.came(crate::bench::Moment::Unseen);
            opened.send(vec!["window.noctua.unseen();".to_owned()]);
        }
    }

    /// The page said it drew a frame while its window was drawn out of sight
    /// ([`Said::Drew`]): `WebKit` asked to repaint the page whole and say
    /// when that drawing was presented (`nc_platform::webview::repaint`), and
    /// the window put away once it said so ([`Running::repainted`]) — or now,
    /// as it was, where `WebKit` was not asked ([`away_at_its_word`]) — and a
    /// test's install told what it shows: **the window said hidden and ready
    /// only then**. A word that comes once the window was put away — at
    /// [`OUT_OF_SIGHT_FOR`], or by a show — or a second while the repaint is
    /// owed changes nothing.
    fn drew(&mut self, opened: &mut Opened) {
        if opened.unseen.is_none() || opened.repainting {
            return;
        }
        self.came(crate::bench::Moment::Drew);
        let proxy = self.proxy.clone();
        let asked = nc_platform::webview::repaint(
            &opened.webview,
            Box::new(move || {
                // A loop that has ended has no use for the repaint.
                let _ = proxy.send_event(Arrived::Repainted);
            }),
        );
        if away_at_its_word(asked) {
            self.in_sight(opened);
            self.witness(opened);
        } else {
            opened.repainting = true;
        }
    }

    /// `WebKit` said it repainted the page of the window drawn out of sight
    /// and presented that drawing, as it was asked at the page's word
    /// ([`Arrived::Repainted`]): the window put away, as it was, and a test's
    /// install told what it shows — **the window said hidden and ready only
    /// now**. Said once the window was put away — at [`OUT_OF_SIGHT_FOR`], or
    /// by a show — it changes nothing.
    fn repainted(&mut self, opened: &mut Opened) {
        if opened.unseen.is_none() || !opened.repainting {
            return;
        }
        self.came(crate::bench::Moment::Repainted);
        self.in_sight(opened);
        self.witness(opened);
    }

    /// The window drawn out of sight put away, as it was.
    ///
    /// No repaint of it is owed any longer, and a run with `--bench` says
    /// where it was not put away as it was.
    fn in_sight(&mut self, opened: &mut Opened) {
        opened.repainting = false;
        if let Some((unseen, _)) = opened.unseen.take() {
            let exact = unseen.ended(&opened.window);
            self.came(crate::bench::Moment::Seen);
            if !exact && self.bench.is_some() {
                self.say(crate::bench::UNRESTORED);
            }
        }
    }

    /// The window drawn out of sight put away once it has been for
    /// [`OUT_OF_SIGHT_FOR`] — its page not having said it drew a frame, or
    /// `WebKit` not having said it repainted the page then — and a test's
    /// install told what it shows; when the loop is to wake for it, while it
    /// is.
    fn out_of_sight_until(&mut self, opened: &mut Opened) -> Option<Instant> {
        let since = opened.unseen.as_ref().map(|(_, since)| *since)?;
        if since.elapsed() >= OUT_OF_SIGHT_FOR {
            self.in_sight(opened);
            self.witness(opened);
            return None;
        }
        Some(since + OUT_OF_SIGHT_FOR)
    }

    /// One turn of the event loop, and what the loop does next.
    ///
    /// `event` taken, a loss of the system's focus that stood acted on once
    /// `tao` has handed over every event it holds ([`SystemFocus::stood`],
    /// [`acts_on_a_loss`]), the focus a show or a tap owes asked where
    /// the system holds the window visible now, the alert line looked at,
    /// the pages read where the window follows its daemon, and the window
    /// drawn again, reading nothing, where a grant a page lists has passed
    /// its `valid_until` (`crate::pages::lapsed_in`); the loop then does as
    /// its standing says, woken at the latest when a window drawn out of
    /// sight is to be put away ([`Running::out_of_sight_until`]), a loss of
    /// the focus is to be acted on or a grant a page lists lapses, at once
    /// while a focus is owed a window not visible yet, and every
    /// [`crate::pages::LAPSES_LOOKED_EVERY`] while a grant is live, for a
    /// machine that slept through its time — by the thread that wakes it,
    /// told that moment ([`woken_at`]), since on Linux nothing else would.
    fn turned(&mut self, opened: &mut Opened, event: Event<'_, Arrived>) -> ControlFlow {
        let cleared = acts_on_a_loss(&event);
        self.on(opened, event);
        if cleared {
            let stood = self.system_focus.stood(Instant::now(), &mut self.leader);
            self.focusing(opened, stood);
        }
        self.focus_if_owed(opened, false);
        self.look(opened);
        if self.follows() {
            self.read_pages();
        }
        let lapsed = crate::pages::lapsed_in(&mut self.pages, now_ms(), Instant::now());
        if lapsed.draws {
            self.redraw(opened);
            self.witness(opened);
        }
        let due = self
            .out_of_sight_until(opened)
            .into_iter()
            .chain(lapsed.due)
            .chain(self.system_focus.due())
            .chain(self.owed.map(|_| Instant::now()))
            .min();
        let flow = woken_by(
            flow_of(self.standing, self.absence.is_some(), self.follows()),
            due,
        );
        let (waking, told) = &mut self.waking;
        // A thread gone wakes nothing, and the loop waits as `tao` has it.
        if let Some(at) = to_tell(flow, *told, Instant::now())
            && waking.send(at).is_ok()
        {
            *told = Some(at);
        }
        flow
    }

    /// `line`, said where a test's install is told what the window shows.
    fn say(&mut self, line: &str) {
        if let Some(witness) = self.witness.as_mut() {
            witness(line);
        }
    }

    /// `moment` said as it comes, by a run with `--bench` alone
    /// ([`crate::bench::Moment`]).
    fn came(&mut self, moment: crate::bench::Moment) {
        if self.bench.is_some() {
            self.say(&crate::bench::at(moment, crate::bench::now()));
        }
    }

    /// The alert line looked at, while the daemon is lost and
    /// [`LOOKS_EVERY`] has passed since the last look: what the client's
    /// alert says at this moment, with the mark as it reads now, drawn where
    /// it changed, and the daemon restored where it says to.
    fn look(&mut self, opened: &mut Opened) {
        let Some(absence) = self.absence.as_mut() else {
            return;
        };
        if self
            .looked
            .is_some_and(|looked| looked.elapsed() < LOOKS_EVERY)
        {
            return;
        }
        self.looked = Some(Instant::now());
        let stopped = nc_ipc::alert::stopped(&self.found.layout, &self.found.user);
        let seen = absence.at(now_ms(), stopped);
        if seen.restore {
            self.start(&Run::restorer(&self.found.layout));
        }
        self.restoring
            .retain_mut(|process| matches!(process.ended(), Ok(None)));
        if self.line != Some(seen.line) {
            self.line = Some(seen.line);
            self.over(opened);
            self.witness(opened);
            self.told = Some(Instant::now());
        } else if self.told.is_none_or(|told| told.elapsed() >= TOLD_EVERY) {
            // No state moves while the daemon is lost, so a test's install
            // is told what the window shows by the clock.
            self.witness(opened);
            self.told = Some(Instant::now());
        }
    }

    /// Starts `run` for the alert line, kept until it ended; one the system
    /// did not start leaves the line as it is, to be pressed again.
    fn start(&mut self, run: &Run) {
        if let Ok(process) = started(run, &self.found.layout) {
            self.restoring.push(process);
        }
    }

    /// Seat 1's keyboard put where the state says, once the document has
    /// loaded and been drawn — a place put before then would be lost with
    /// the page that could not take it — and only when the state moved it
    /// from where the window last put it or the page last said it went: on a
    /// part's own element — the workspace area's own while it holds a surface,
    /// a stop of the keyboard then — or given up to nothing for a workspace
    /// area that holds none. A part that cannot take it —
    /// not drawn, hidden or inert — the page answers with where the keyboard
    /// is, which this window then says as the seat's focus, so the state
    /// follows the page ([`crate::page::SCRIPT`]).
    ///
    /// **A state that holds the keyboard in no part of this window moves
    /// nothing**, and leaves where the page holds it known: on nothing once
    /// the window lost the system's focus, the page's keyboard still where
    /// it was, which the window says again as it takes the focus back
    /// ([`back_said`]).
    fn keyboard(&mut self, opened: &Opened) {
        if !self.showing.is_loaded() {
            return;
        }
        let region = self
            .window()
            .and_then(|window| self.mirror.focus(1).filter(|focus| focus.window == window))
            .map(|focus| focus.region);
        if let Some(region) = region
            && self.placed != Some(region)
        {
            self.placed = Some(region);
            opened.send(vec![format!("window.noctua.focus('{}');", region.word())]);
        }
    }

    /// The window lost the system's focus, or took it, `focused`: seat 1's
    /// keyboard said to have left it ([`away_said`]), or to be where its page
    /// holds it ([`back_said`]) — and whether either was said.
    fn focus_moved(&mut self, focused: bool) -> bool {
        let window = self.window();
        let said = if focused {
            back_said(window, self.placed, self.mirror.focus(1))
        } else {
            away_said(self.showing.shows(), window, self.mirror.focus(1))
        };
        let told = said.is_some();
        if let Some(fact) = said {
            self.said(fact);
        }
        told
    }

    /// What the window acts on of the system's focus ([`SystemFocus`]):
    /// seat 1's keyboard said where its page holds it once the window took
    /// the focus; and once a loss stood, seat 1's keyboard said to have left
    /// the window, the page told to let go of every key it holds down
    /// ([`AWAY`]), and what the Leader's hold ended then came to run behind
    /// that word ([`Behind`]) — a tap, where a press began it while the loss
    /// waited. Whether that word was the last said is kept for a test's
    /// install ([`Windowed::left`]).
    fn focusing(&mut self, opened: &Opened, acted: Option<Focusing>) {
        match acted {
            Some(Focusing::Taken) => {
                self.focus_moved(true);
                self.left = false;
            }
            Some(Focusing::Lost(act)) => {
                self.left = self.focus_moved(false);
                opened.send(vec![AWAY.to_owned()]);
                self.act(act);
            }
            None => {}
        }
    }

    /// The system's focus asked for the window, where a show or a tap owes it
    /// one and the system holds the window visible now ([`focus_owed`]) —
    /// `showed` where this turn of the loop showed it.
    ///
    /// **With the token of a compositor's activation the tap came with**
    /// ([`handed`]), handed the system first (`nc_platform::webview::activated`):
    /// a window a Wayland compositor's binding showed, asking with no token
    /// but GTK's own, was left out of sight on niri with the keyboard on a
    /// program in full screen, and handed the binding's token it took the
    /// focus (`NOCTUA.md §12.8`) — and at the first show of this process, the
    /// one the state holds, whatever raised the window ([`to_hand`]). Dropped
    /// where what is owed is, so a later ask never hands one an earlier tap
    /// came with.
    ///
    /// **Where the system is read for whether the window is in front**
    /// (`nc_platform::webview::in_front`, Windows), a window found in front
    /// while it acts as one that lost the focus takes it — never at the ask
    /// of its show, whose activation `tao` says next ([`taken_in_front`]) —
    /// and the keyboard is moved into its page: Windows puts a window back in
    /// front with no word to it once the one in front ends, its own handle
    /// then holding the keyboard, so the page took no key, and `tao` answers
    /// an ask for a window already in front by nothing. **Only there**: moved
    /// into the page at every ask, a tap that opened the leader menu in a
    /// window whose page held the keyboard already left it on nothing once
    /// the menu closed, in 3 of 6 runs of the window's suite on the hosted
    /// runner of Windows, and in none of 12 with this.
    ///
    /// **On Windows `tao` answers a foreground refused with synthetic
    /// input** (read in `tao` 0.34.8, not run here): its `set_focus` asks
    /// `SetForegroundWindow`, and where Windows refuses it — as its rules do
    /// a process that did not receive the last input, and a hotkey the
    /// daemon hears is no input of the desktop's — sends a left Alt pressed
    /// and let go through `SendInput`, which reaches the program in front,
    /// and asks again. So the grant is not left to Windows' rules on the
    /// foreground window there, and what the program in front makes of that
    /// synthetic key is not claimed.
    fn focus_if_owed(&mut self, opened: &Opened, showed: bool) {
        let (ask, owed) = focus_owed(
            self.owed,
            self.showing.shows(),
            opened.window.is_visible(),
            Instant::now(),
        );
        self.owed = owed;
        let handed = if owed.is_none() {
            self.handed.take()
        } else {
            None
        };
        if ask {
            if let Some(token) = handed.as_deref() {
                nc_platform::webview::activated(&opened.window, token);
            }
            opened.window.set_focus();
            if let Some(front) = nc_platform::webview::in_front(&opened.window)
                && taken_in_front(front, self.system_focus.holds(), showed)
            {
                // A page whose window holds the keys on its own handle hears none.
                let _ = opened.webview.focus();
                let acted = self.system_focus.told(true, Instant::now(), Duration::ZERO);
                self.focusing(opened, acted);
            }
        }
    }

    /// Runs what a press came to, behind every fact the window said before
    /// it ([`Behind`]) — the word that seat 1's keyboard left the window
    /// before the tap a loss that stood made.
    fn act(&mut self, act: Option<Act>) {
        if let Some(ask) = acted(act, self.context.locale) {
            self.behind.ask(&self.mirror, &self.asks, ask);
        }
    }

    /// Runs the leader menu's entry `command` ([`entry_asks`]).
    fn entry(&self, command: &str) {
        for ask in entry_asks(command, self.menu(), self.context.locale) {
            self.ask(ask);
        }
    }

    /// The prompt holds `text`, which this window wrote into it.
    fn written(&mut self, opened: &mut Opened, text: &str) {
        let (said, scripts) = opened.drawing.written(text);
        opened.send(scripts);
        self.said(Fact::Draft(said));
        self.redraw(opened);
    }

    /// The command `name` chosen from a list: run at once where it takes no
    /// parameter, and otherwise the prompt kept on it, asking for them.
    fn chose(&mut self, opened: &mut Opened, name: &str) {
        let Some(command) = self.commands.named(name) else {
            return;
        };
        let asking = self
            .mirror
            .shell()
            .is_some_and(|shell| shell.asking.is_some());
        let (ask, parameters) = chosen_asks(command, asking, self.context.locale);
        self.ask(ask);
        if !parameters {
            return;
        }
        self.written(opened, "");
        if let Some(window) = self.window() {
            self.said(Fact::Focus {
                seat: 1,
                on: crate::mirror::Focus {
                    window,
                    region: Region::Prompt,
                },
            });
        }
        opened.send(vec!["window.noctua.focus('prompt');".to_owned()]);
        self.placed = Some(Region::Prompt);
    }

    /// The prompt's list chose `value`: a command of the command list, or a
    /// parameter or a value offered for the command the prompt asks about.
    fn picked(&mut self, opened: &mut Opened, value: &str) {
        let asking = self.mirror.shell().and_then(|shell| shell.asking.clone());
        let draft = self.mirror.draft().unwrap_or_default().to_owned();
        match picked(asking.as_ref(), &draft, value, &self.commands) {
            Some(Picked::Command(name)) => self.chose(opened, &name),
            Some(Picked::Draft(completed)) => self.written(opened, &completed),
            None => {}
        }
    }

    /// The prompt was sent, the option its list's keyboard was on `said`:
    /// while it asks for something, that option chosen, or — none — the
    /// command it asks the parameters of run with what the prompt holds and
    /// the prompt cleared once it ran; **while its text filters the lists
    /// drawn, the row it walks opened** — the one the page said where the
    /// list walked holds it, else the one the window walked to as it drew
    /// ([`walked`]) — the text kept; and otherwise what [`sent_asks`] says.
    fn sent(&mut self, opened: &mut Opened, said: Option<String>) {
        let asking = self.mirror.shell().and_then(|shell| shell.asking.clone());
        if asking.is_some() {
            if let Some(value) = said {
                self.picked(opened, &value);
                return;
            }
        } else if let (Some((list, row)), _) = &self.walked {
            let ran = self.mirror.shell().and_then(|shell| {
                let at = (shell, self.window());
                said.and_then(|said| chosen_in((list, &said), at, &self.paged))
                    .or_else(|| chosen_in((list, row), at, &self.paged))
            });
            if let Some((command, arguments)) = ran {
                self.run(&command, arguments, false);
            }
            return;
        }
        let draft = self.mirror.draft().unwrap_or_default();
        if let Some(ask) = sent_asks(
            (asking.as_ref(), draft),
            self.walked.1,
            &self.commands,
            self.context.locale,
        ) {
            self.ask(ask);
        }
    }

    /// The person's own press answered the question for the call held as
    /// `serial`: sent as a confirm or a decline where that is the call this
    /// window asks about, attached, has not answered, and has drawn in the
    /// window shown for long enough to be read (`crate::over::answered`) —
    /// once, and the question taken away. **An answer not taken leaves the
    /// question asked**: the page, which closed it, is told to ask it again.
    fn answer(&mut self, opened: &mut Opened, serial: u64, confirmed: bool) {
        let asking = self.pending.as_ref().map(|pending| pending.serial);
        let attached = self.standing == Standing::Attached;
        let stood = self
            .stood
            .filter(|(asked, _)| *asked == serial)
            .map(|(_, since)| since.elapsed());
        if crate::over::answered(serial, asking, attached, self.answered, stood) {
            self.answered = Some(serial);
            self.ask(Ask::Settle {
                pending: serial,
                confirmed,
            });
            self.over(opened);
        } else if self.question == Some(serial) {
            self.stood = None;
            self.stands(opened);
            opened.send(vec!["window.noctua.asks();".to_owned()]);
        }
    }

    /// The page said the system's own keyboard went to `region`: where the
    /// window put it last, as far as it knows, and said as seat 1's focus
    /// where the state holds it elsewhere — **but where the page held it
    /// already**, which is no move: an engine says so where its window takes
    /// the system's focus back, and the window says that itself
    /// ([`back_said`]).
    ///
    /// **No suite holds that guard since 0a1d949.** Without it, a second
    /// desktop of the window said its keyboard on its prompt line again once
    /// the first's word that the keyboard left reached it, and the state
    /// ended there rather than on nothing — in 2 of 2 runs of
    /// `the_window_follows_its_daemon.rs` as the guard was written, and 3 of
    /// 3 at 3477fa9 — an ending of two desktops that suite and AGENTS.md both
    /// accept, so the suite passes with the guard taken out.
    fn keyboard_went(&mut self, region: Region) {
        if self.placed.replace(region) == Some(region) {
            return;
        }
        if let Some(window) = self.window() {
            let on = crate::mirror::Focus { window, region };
            if self.mirror.focus(1) != Some(on) {
                self.said(Fact::Focus { seat: 1, on });
            }
        }
    }

    /// A control of the surface `surface` was pressed, the node at `node`,
    /// its surface's fields holding `typed`: `surfaces.activate` asked as
    /// the person for that node of a surface the window drew, with the inputs
    /// it binds ([`crate::surface::activation`]), its refusal said on the
    /// info line as any command's is — the one for a tree an agent rendered
    /// among them — and nothing asked for a control the window did not draw.
    fn activate(&self, surface: &str, node: &str, typed: &[(String, String)]) {
        if let Some(arguments) = self
            .surfaces
            .drawn()
            .get(surface)
            .and_then(|view| crate::surface::activation(view, node, typed))
        {
            self.run(ACTIVATE, arguments, false);
        }
    }

    /// The alert line's control was pressed for `offer`: where the line
    /// drawn offers it, the person acted — the countdown ends — and the
    /// install's own CLI is started.
    fn offered(&mut self, offer: Offer) {
        if self.line.is_some_and(|line| line.offer == offer)
            && let Some(absence) = self.absence.as_mut()
        {
            absence.acted();
            self.looked = None;
            self.start(&Run::offered(offer, &self.found.layout));
        }
    }

    /// Takes what following the daemon and the asking thread said of the
    /// daemon itself: lost, reached, what this window is to it, and a held
    /// call read.
    fn daemon(&mut self, opened: &mut Opened, arrived: Arrived) {
        match arrived {
            Arrived::Heard(Heard::Lost(_)) => {
                if self.absence.is_none() {
                    self.absence = Some(Absence::new());
                    self.looked = None;
                }
            }
            Arrived::Standing(standing) => {
                self.standing = standing;
                if standing == Standing::Retired {
                    // Given back at once, as the loop ends here: where this
                    // window runs is announced only after it was.
                    drop(self.held.take());
                }
                if standing == Standing::Attached {
                    // A call whose reading was lost with the connection is
                    // read again on the one attached now.
                    self.read = self.pending.as_ref().map(|pending| pending.serial);
                }
                self.over(opened);
                self.witness(opened);
            }
            Arrived::Held(serial, pending) => {
                if crate::over::asked(self.mirror.held(), self.answered) == Some(serial) {
                    self.pending = pending;
                    self.over(opened);
                    self.witness(opened);
                }
            }
            Arrived::Settled(serial, taken) => {
                self.answered = crate::over::settled(self.answered, serial, taken);
                self.over(opened);
                self.witness(opened);
            }
            Arrived::Heard(Heard::Reached) => {
                self.mirror.reconnected();
                // Another daemon's count of raises is no tap of this one's.
                self.taps = None;
                // Another daemon's surfaces, read again once it says which,
                // and no picture the one before answered kept.
                self.surfaces.reached();
                self.absence = None;
                self.line = None;
                self.read = None;
                self.pending = None;
                self.over(opened);
                self.ask(Ask::Renew);
                // What a press came to, held behind facts the daemon reached
                // now never hears, is asked of it.
                self.behind.sent(&self.mirror, &self.asks);
                self.ask(Ask::Registry);
                if let Some(said) = self.unheard.clone() {
                    self.run("info.say", say_on_the_info_line(&said), false);
                }
            }
            _ => {}
        }
    }

    /// Takes what the page said of the keys, the lists and the focus.
    fn heard(&mut self, opened: &mut Opened, said: Said) {
        match said {
            Said::LeaderDown => self.leader.down(),
            Said::LeaderUp => {
                let act = self.leader.up();
                self.act(act);
            }
            Said::Held(key, with_chord) => {
                let act = self.leader.key(key, with_chord, &self.keymap);
                self.act(act);
            }
            Said::InMenu(key) => {
                if self.menu().is_some()
                    && let Some(Act::Run(command)) = crate::keys::in_menu(key, &self.keymap)
                {
                    self.entry(&command);
                }
            }
            Said::Choose(List::Menu, command) => {
                if self.keymap.is_entry(&command) {
                    self.entry(&command);
                }
            }
            Said::Choose(List::Actions, command) => {
                if crate::drawer::ACTIONS.contains(&command.as_str()) {
                    self.chose(opened, &command);
                }
            }
            Said::Choose(List::Commands, value) => self.picked(opened, &value),
            Said::Send(value) => self.sent(opened, value),
            Said::Choose(List::Tabs, value) => {
                if let Some(page) = self
                    .mirror
                    .shell()
                    .and_then(|shell| crate::drawer::tab(shell, &value))
                {
                    let (command, arguments) =
                        crate::drawer::focused(page, crate::mirror::Place::Drawer, None);
                    self.run(&command, arguments, false);
                }
            }
            Said::Choose(List::Sidebar, value) => {
                if let Some((page, window)) = self.window().and_then(|window| {
                    let shell = self.mirror.shell()?;
                    crate::sidebar::chosen(shell, window, &value).map(|page| (page, window))
                }) {
                    let (command, arguments) = crate::sidebar::chosen_run(page, window);
                    self.run(&command, arguments, false);
                }
            }
            Said::Control(control) => {
                if let Some(shell) = self.mirror.shell() {
                    let (command, arguments) = control.run(shell);
                    self.run(&command, arguments, false);
                }
            }
            Said::Active(_, value) => {
                if let Some(fact) = selection_said(value) {
                    self.said(fact);
                }
            }
            Said::Focus(region) => self.keyboard_went(region),
            Said::Escape => {
                let asking = self
                    .mirror
                    .shell()
                    .is_some_and(|shell| shell.asking.is_some());
                self.ask(Ask::bare(escaped(asking), self.context.locale));
            }
            Said::Hover(target) => {
                if let Some(fact) = hover_said(&self.mirror, target) {
                    self.said(fact);
                }
            }
            Said::Scroll(page, to) => {
                if let Some(fact) = scroll_said(&self.mirror, self.window(), (page, to)) {
                    self.said(fact);
                }
            }
            Said::Answer(serial, confirmed) => self.answer(opened, serial, confirmed),
            Said::Offer(offer) => self.offered(offer),
            Said::Page(word) => self.page_word(&word),
            Said::Activate {
                surface,
                node,
                typed,
            } => self.activate(&surface, &node, &typed),
            Said::Choose(List::Shortcuts, _)
            | Said::Loaded
            | Said::Drew
            | Said::Scale(_)
            | Said::Action(_)
            | Said::Draft(_)
            | Said::FirstFrame(_)
            | Said::Settled(_)
            | Said::Viewport(..)
            | Said::Exercised(_)
            | Said::Seen(_)
            | Said::Bench(_) => {}
        }
    }

    /// Reads the keyboard layout's labels again where a page that draws
    /// keys comes to be shown (`NOCTUA.md §12.9`): the leader menu, and a
    /// setting's page, in the window's workspace area or in the drawer — so a
    /// layout switched since the last read is the one the keys are drawn by —
    /// and tells the page the keys anew where a label moved. Never on a show
    /// or a step of the prompt, which draw no key.
    fn relabelled(&mut self, opened: &mut Opened) {
        let Some(shell) = self.mirror.shell() else {
            return;
        };
        let window = self.window();
        let menu = shell.drawer.focused.filter(|id| {
            shell
                .pages
                .get(id)
                .is_some_and(|page| page.kind == crate::mirror::Kind::Leader)
        });
        let settings = [
            window.and_then(|window| front_page(shell, window)),
            crate::drawer::page_shown(shell),
        ];
        let showing: Vec<u64> = menu
            .into_iter()
            .chain(settings.into_iter().flatten().filter_map(|page| {
                (page.kind == crate::mirror::Kind::Settings && page.topic.is_some())
                    .then_some(page.id)
            }))
            .collect();
        let anew = showing.iter().any(|id| !self.labelled_for.contains(id));
        self.labelled_for = showing;
        if anew && self.keymap.relabelled(labels_read()) {
            opened.send(vec![format!(
                "window.noctua.keys({});",
                self.keymap.told().to_canonical()
            )]);
        }
    }

    /// Reads the keys in force again, once a shortcut setting wrote the
    /// channel's keybinding configuration (§12.15): the page is told them,
    /// and a Leader that changed is asked of the system — **the new chord
    /// first, and the old one let go once it was asked for** — with what came
    /// of asking said on the info line as it is when the window opens.
    fn rebound(&mut self, opened: &mut Opened) {
        let keymap = Keymap::of(&nc_channel::keys::effective(&self.found)).labelled(labels_read());
        let (found, proxy, locale) = (&self.found, &self.proxy, self.context.locale);
        if let Some(unheard) = rebind(
            &mut self.held,
            (self.keymap.part().leader, keymap.part().leader),
            || listened(found, &keymap, proxy, locale),
        ) {
            if let Some(said) = &unheard {
                self.run("info.say", say_on_the_info_line(said), false);
            }
            self.unheard = unheard;
        }
        self.keymap = keymap;
        opened.send(vec![format!(
            "window.noctua.keys({});",
            self.keymap.told().to_canonical()
        )]);
    }

    /// Takes the state a watch answered: the keys in force read again where
    /// a setting wrote them, every page's read again where a unit of work
    /// closed anywhere since — a step or an agent made from the CLI, an
    /// agent's session or a plugin's timer, which the page of the person's
    /// steps and the page of their agents show ([`steps_moved`]) — and
    /// everything drawn from it drawn again. **A state this build does not
    /// read leaves the one held drawn.**
    fn changed(&mut self, opened: &mut Opened, changed: nc_ipc::client::Changed) {
        let settings = self.mirror.shell().map(|shell| shell.settings);
        let steps = self.mirror.steps();
        if self.mirror.watched(changed).is_err() {
            return;
        }
        if steps_moved(steps, self.mirror.steps()) {
            self.pages.iter_mut().for_each(crate::pages::Kept::stale);
        }
        let moved = settings != self.mirror.shell().map(|shell| shell.settings);
        if reads_the_keys_again(self.keys_read, self.mirror.keys()) {
            self.keys_read = self.mirror.keys();
            self.rebound(opened);
            self.pages.iter_mut().for_each(crate::pages::Kept::stale);
        }
        if moved {
            self.pages.iter_mut().for_each(crate::pages::Kept::stale);
            self.follow_the_settings(opened);
        }
        self.redraw(opened);
        self.over(opened);
        self.arranged(opened);
        if let Some(shown) = shown(&self.mirror) {
            self.showing.want(shown);
            let taps = raised(&self.mirror);
            let tapped = raised_since(self.taps, taps);
            self.taps = taps;
            self.shows(opened, tapped);
        }
        self.witness(opened);
    }

    /// The window's document and every sheet it links have loaded: the page
    /// brought to what the window holds and told the keys, the keyboard put
    /// where the state says, the window shown where the state wants it — or,
    /// kept hidden, drawn out of sight where it is to be ([`draws_unseen`]) —
    /// and a test's install told what it shows.
    fn loaded(&mut self, opened: &mut Opened) {
        self.showing.loaded();
        self.came(crate::bench::Moment::Loaded);
        let mut scripts = opened.drawing.loaded();
        scripts.push(format!(
            "window.noctua.keys({});",
            self.keymap.told().to_canonical()
        ));
        opened.send(scripts);
        self.keyboard(opened);
        self.shows(opened, false);
        self.out_of_sight(opened);
        self.witness(opened);
    }

    /// Takes what reached the event loop: the page's words, the daemon's
    /// state, a press of the Leader, the registry, and the window's own
    /// events.
    fn on(&mut self, opened: &mut Opened, event: Event<'_, Arrived>) {
        match event {
            Event::UserEvent(Arrived::Said { said, .. }) => match said {
                Said::Loaded => self.loaded(opened),
                Said::Drew => self.drew(opened),
                Said::Scale(thousandths) => {
                    opened.fit(thousandths);
                    self.witness(opened);
                }
                Said::Seen(seen) => self.witnessed(opened, &seen),
                Said::Bench(heard) => self.bench_heard(opened, heard),
                Said::Action(action) => self.ask(action_asks(action, self.context.locale)),
                Said::Draft(text) => {
                    let (draft, scripts) = opened.drawing.typed(&text);
                    opened.send(scripts);
                    self.said(Fact::Draft(draft));
                    self.redraw(opened);
                }
                Said::Viewport(width, height) => {
                    self.sized_by_the_system(opened, (width, height));
                }
                Said::FirstFrame(_) | Said::Settled(_) | Said::Exercised(_) => {}
                other => self.heard(opened, other),
            },
            Event::UserEvent(
                arrived @ (Arrived::Surface(..) | Arrived::Image(_) | Arrived::Imaged(..)),
            ) => self.of_the_surfaces(opened, arrived),
            Event::UserEvent(Arrived::Read {
                place,
                page,
                command,
                read,
            }) => self.read_came((place, page), &command, read, opened),
            Event::UserEvent(Arrived::Ran { command, refused }) => {
                self.ran(&command, refused.as_deref());
            }
            Event::UserEvent(Arrived::Bench(asked)) => self.bench_asked(opened, asked),
            Event::UserEvent(Arrived::Told(taken)) => {
                self.behind.answered(&mut self.mirror, &self.asks, taken);
            }
            Event::UserEvent(
                arrived @ (Arrived::Heard(Heard::Lost(_) | Heard::Reached)
                | Arrived::Standing(_)
                | Arrived::Held(..)
                | Arrived::Settled(..)),
            ) => self.daemon(opened, arrived),
            Event::UserEvent(Arrived::Heard(Heard::Changed(changed))) => {
                self.changed(opened, changed);
            }
            Event::UserEvent(Arrived::Repainted) => self.repainted(opened),
            Event::UserEvent(Arrived::Pressed) => {
                let act = self
                    .system_focus
                    .pressed(&mut self.leader, self.showing.shows());
                self.act(act);
                if self.leader.is_held() {
                    opened.send(vec!["window.noctua.held();".to_owned()]);
                }
            }
            Event::UserEvent(Arrived::Unheard(said)) => {
                self.run("info.say", say_on_the_info_line(&said), false);
                self.unheard = Some(said);
            }
            Event::UserEvent(Arrived::Registry(commands)) => {
                self.commands = commands;
                self.redraw(opened);
                self.witness(opened);
            }
            Event::WindowEvent {
                event: WindowEvent::Focused(focused),
                ..
            } => {
                let wait = away_after(
                    self.held
                        .as_ref()
                        .is_some_and(nc_platform::leader::Held::granted),
                    self.unheard.is_some(),
                );
                let acted = self.system_focus.told(focused, Instant::now(), wait);
                self.focusing(opened, acted);
            }
            Event::WindowEvent {
                event: WindowEvent::Moved(position),
                ..
            } => self.placed_by_the_system(opened, position),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if let Some(window) = self.window() {
                    self.ask(Ask::Close(window));
                }
            }
            _ => {}
        }
    }
}

/// Gives the Leader's chord `held` back, where it is still held, and only then runs `announce`.
///
/// **So a window that retired announces where it runs only once it holds the
/// chord no longer**: the daemon answering starts a desktop there as soon as
/// it hears, which asks for the chord as soon as its own window is made, and
/// a chord this window still held was refused it — an X server refuses a grab
/// another client holds. Announced first, that desktop was granted the chord
/// only while this window's loop ended faster than the new desktop started;
/// that desktop now asks for a chord refused so again for a bound
/// ([`listened`]), and the order holds without it.
pub fn given_back_then<H>(held: &mut Option<H>, announce: impl FnOnce()) {
    drop(held.take());
    announce();
}

/// Announces where this window runs to the daemon of `found`'s install.
///
/// A window that retired asks it once its loop has ended, on a runtime of its
/// own, with the environment this process runs in
/// ([`crate::client::environment`]). A daemon that does not take it starts its
/// desktop at the next press of the Leader.
fn announced(found: &Found) {
    if let Ok(runtime) = runtime() {
        let environment = crate::client::environment(&|name| std::env::var_os(name));
        let _ = runtime.block_on(crate::client::announce(found, environment));
    }
}

/// The line a test's install prints when its window retires: its secret was
/// another daemon's, and the daemon answering starts a desktop of its own.
///
/// **Printed once the window has given the Leader's chord back** and
/// announced where it runs, before its own window is let go.
pub const RETIRED: &str = "retired";

/// What the event loop does next: it ends for a window that retired, wakes
/// at the next look at the alert line while the daemon is `lost`, and waits
/// for an event otherwise.
fn flow_of(standing: Standing, lost: bool, follows: bool) -> ControlFlow {
    match (standing, lost, follows) {
        (Standing::Retired, ..) => ControlFlow::Exit,
        (_, true, _) => ControlFlow::WaitUntil(Instant::now() + LOOKS_EVERY),
        (_, false, true) => ControlFlow::WaitUntil(Instant::now() + crate::pages::FOLLOWS_EVERY),
        (_, false, false) => ControlFlow::Wait,
    }
}

/// Starts the thread that reads the secret the daemon handed this process
/// down its standard input, hands it to the asking thread through `handed`
/// and tells that thread to attach. **A thread of its own**, since an input
/// nobody closes — a terminal's — never ends, and the window runs on without
/// it, an ordinary client.
fn reading_the_secret(
    handed: std::sync::mpsc::Sender<nc_ipc::Secret>,
    asks: Asks,
) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("noctua-secret".to_owned())
        .spawn(move || {
            if let Some(secret) = crate::client::secret_from(std::io::stdin().lock())
                && handed.send(secret).is_ok()
            {
                // A loop that has ended has no use for an attach.
                let _ = asks.send(Ask::Attach);
            }
        })
        .map(drop)
}

/// Runs the interface for the daemon of `found`'s install: a window opened
/// hidden in the theme the system prefers, shown and hidden as the daemon's
/// state says once its document has loaded, its footer and its drawer drawn
/// from the state, the Leader asked of the system where this window is its
/// listener, and every key, list and control run as the command it names,
/// until the event loop ends — which nothing in this build asks it to.
///
/// **A test's install is told what the window shows** — an install relocated
/// under a namespace, which a real install never is: whenever the state, the
/// page's scale, the registry or the window's place moved, the page is asked
/// what it shows, and
/// [`witnessed_line`] of it is handed to `said`, which the binary prints.
/// Nothing is handed to it for any other install.
///
/// **It ends when the window retires** ([`Standing::Retired`]): a window the
/// daemon started whose secret the daemon answering refuses — the daemon that
/// started it is gone — ends, since that daemon starts a desktop of its own,
/// and a test's install is told [`RETIRED`].
///
/// # Errors
///
/// [`Unopened`], as [`open`] refuses, and for a thread not started.
pub fn run(found: Found, said: &mut dyn FnMut(&str)) -> Result<(), Unopened> {
    running(found, said, false)
}

/// Runs the interface for the daemon of `found`'s install as [`run`] does,
/// and says what the benchmark asks of it (`NOCTUA.md §12.10`,
/// [`crate::bench`]): the page handed the benchmark's half of it, the first
/// frame drawn after each show said, and each line of the standard input
/// that asks for steps handed to the page, each step it took said — every
/// line through `said`, beside the witness a test's install is told.
///
/// **Its standard input holds what the benchmark asks, never a secret it
/// reads**, so it attaches as nothing and answers no held call; and the first
/// line it says is the process it is ([`crate::bench::began`]).
///
/// # Errors
///
/// [`Unopened::Unbenched`] for an install that is no test's — one not
/// relocated under a namespace — and as [`run`] refuses.
pub fn bench(found: Found, said: &mut dyn FnMut(&str)) -> Result<(), Unopened> {
    if found.install.namespace.is_none() {
        return Err(Unopened::Unbenched);
    }
    running(found, said, true)
}

/// Starts the thread that reads what the benchmark asks down this
/// process's standard input and hands each ask to the loop through `proxy`.
///
/// **A thread of its own**, as the secret's reader is, since an input nobody
/// closes never ends.
fn reading_the_benchmark(proxy: EventLoopProxy<Arrived>) -> std::io::Result<()> {
    std::thread::Builder::new()
        .name("noctua-bench".to_owned())
        .spawn(move || {
            crate::bench::reading(std::io::stdin().lock(), &mut |asked| {
                // A loop that has ended has no use for what was asked.
                proxy.send_event(Arrived::Bench(asked)).is_ok()
            });
        })
        .map(drop)
}

/// The interface, as [`run`] and [`bench()`] run it: measured for the
/// benchmark where `benched`.
fn running(found: Found, said: &mut dyn FnMut(&str), benched: bool) -> Result<(), Unopened> {
    let start = crate::bench::now();
    let mut event_loop = EventLoopBuilder::<Arrived>::with_user_event().build();
    let system_locale = locale_of(&|name| std::env::var(name).ok());
    let context = Context {
        locale: system_locale,
        channel: found.install.channel,
    };
    let keymap = Keymap::of(&nc_channel::keys::effective(&found)).labelled(labels_read());
    let mut opened = open(
        &event_loop,
        event_loop.create_proxy(),
        (context, &found.layout.webview),
        Mode::DEFAULT,
        (0, benched.then_some(crate::bench::SCRIPT)),
    )?;
    let made = crate::bench::now();
    // **Held on this thread**, the event loop's, as a registration must be
    // (`nc_platform::leader`), and given back when the loop has ended.
    let (held, unheard) = listened(&found, &keymap, &event_loop.create_proxy(), context.locale);
    let mut witness = found.install.namespace.is_some().then_some(said);
    if benched && let Some(say) = witness.as_mut() {
        say(&crate::bench::began());
        say(&crate::bench::at(crate::bench::Moment::Start, start));
        say(&crate::bench::at(crate::bench::Moment::Made, made));
    }
    following(found.clone(), event_loop.create_proxy()).map_err(Unopened::Thread)?;
    let (handed, secrets) = std::sync::mpsc::channel();
    let asks =
        asking(found.clone(), event_loop.create_proxy(), secrets).map_err(Unopened::Thread)?;
    let pictures = picturing(found.clone(), event_loop.create_proxy()).map_err(Unopened::Thread)?;
    let waking = waking(event_loop.create_proxy()).map_err(Unopened::Thread)?;
    if benched {
        drop(handed);
        reading_the_benchmark(event_loop.create_proxy()).map_err(Unopened::Thread)?;
    } else {
        reading_the_secret(handed, asks.clone()).map_err(Unopened::Thread)?;
    }
    let mut running = Running {
        found,
        standing: Standing::Plain,
        read: None,
        pending: None,
        answered: None,
        question: None,
        stood: None,
        raised: None,
        told: None,
        absence: None,
        line: None,
        looked: None,
        restoring: Vec::new(),
        context,
        mirror: Mirror::new(),
        showing: Showing::default(),
        keymap,
        commands: Commands::from_catalog(),
        leader: crate::keys::Leader::default(),
        system_focus: SystemFocus::default(),
        left: false,
        owed: None,
        handed: None,
        owed_once: false,
        placed: None,
        taps: None,
        unheard,
        proxy: event_loop.create_proxy(),
        waking: (waking, None),
        held,
        keys_read: 0,
        labelled_for: Vec::new(),
        asks,
        behind: Behind::default(),
        sized: None,
        moved: None,
        sizing: Echo::default(),
        placing: Echo::default(),
        viewport: None,
        surfaces: Surfaces::default(),
        images: std::collections::BTreeMap::new(),
        pictures,
        witness,
        bench: benched.then_some(Framing::Nothing),
        system_locale,
        pages: Default::default(),
        paged: [None, None],
        walked: (None, false),
        workspace_drawn: None,
        drawer_drawn: None,
    };
    running.ask(Ask::Registry);
    event_loop.run_return(|event, _, flow| *flow = running.turned(&mut opened, event));
    // **The chord given back first**, before a window that retired announces
    // where it runs and before the window and its webview are let go: the
    // desktop that starts there asks for the chord as soon as its own window
    // is made.
    let retired = running.standing == Standing::Retired;
    given_back_then(&mut running.held, || {
        if retired {
            announced(&running.found);
        }
    });
    if retired && let Some(witness) = running.witness.as_mut() {
        witness(RETIRED);
    }
    drop(opened);
    Ok(())
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_canon::Value;
    use nc_ipc::client::Changed;
    use tao::dpi::LogicalSize;

    use nc_schema::keys::Key;

    use super::{
        Ask, OUT_OF_SIGHT_FOR, Said, Showing, Windowed, Witnessed, asked_anew, asks_its_witness,
        at_least, away_at_its_word, draws_unseen, fitted, hover_said, least, said, shown,
        this_window, within, witnessed_line, woken_by,
    };
    use crate::drawer::List;
    use crate::footer::Action;
    use crate::mirror::{Fact, Mirror, Region};

    /// Every window's webview keeps nothing of its own and is built never to
    /// be slowed nor suspended while its window is hidden, a setting
    /// `WKWebView` takes on macOS 14 and later.
    ///
    /// **What that changes is not measured** (`NOCTUA.md §12.10`): on the
    /// hosted macOS runner, a probe's cold starts drew their first frame once
    /// shown about half a second late in two of fifteen with the hidden page
    /// slowed and in two of fifteen without; it is kept for a window hidden
    /// longer than the benchmark keeps one (`super::attributes`).
    #[test]
    fn a_page_is_never_slowed_while_its_window_is_hidden() {
        let mut kept = nc_platform::webview::Kept::in_folder(std::path::Path::new("webview"));
        let attributes = super::attributes(&mut kept);
        assert!(
            matches!(
                attributes.background_throttling,
                Some(wry::BackgroundThrottlingPolicy::Disabled)
            ),
            "a hidden window's page is slowed: {:?}",
            attributes.background_throttling
        );
        assert!(
            attributes.incognito,
            "the webview keeps something of its own"
        );
        assert_eq!(
            attributes.focused,
            super::built_focused(nc_platform::webview::BUILT_FOCUSED_TAKES_THE_FOCUS),
            "the webview is built focused where that takes the system's focus"
        );
    }

    /// A window's webview takes no focus from the system as it is built.
    ///
    /// Built focused, it takes that focus for its window, hidden as it is
    /// built, on Windows, by `WebView2`; elsewhere a webview built focused
    /// holds the focus of its window alone, GTK's (`super::built_focused`).
    #[test]
    fn a_webview_built_on_windows_takes_no_focus_from_the_system() {
        assert!(
            !super::built_focused(true),
            "a webview built where that takes the system's focus takes it for its window, hidden"
        );
        assert!(
            super::built_focused(false),
            "a webview built where its focus is its window's own is not the widget keys reach"
        );
    }

    /// A state as the kernel writes one, its windows shown as `shown` says.
    fn state(shown: &[bool]) -> Value {
        let windows = shown
            .iter()
            .zip(1_i64..)
            .map(|(shown, id)| {
                Value::object([
                    ("id", Value::Integer(id)),
                    ("shown", Value::Bool(*shown)),
                    ("pages", Value::Array(Vec::new())),
                ])
            })
            .collect();
        crate::mirror::tests::a_state_with_windows(windows)
    }

    /// The window this process shows is the state's first, shown as the
    /// state says, and nothing is said before the daemon has answered.
    #[test]
    pub(crate) fn this_window_is_the_states_first_shown_as_it_says() {
        let mut mirror = Mirror::new();
        assert_eq!(shown(&mirror), None);
        for (windows, first) in [(&[true, false][..], true), (&[false, true], false)] {
            mirror
                .watched(Changed {
                    revision: 1,
                    state: Some(crate::mirror::tests::as_watched(state(windows))),
                })
                .expect("the state is read");
            assert_eq!(shown(&mirror), Some(first), "{windows:?}");
            let shell = mirror.shell().expect("a state is held");
            assert_eq!(this_window(shell).map(|window| window.id), Some(1));
        }
    }

    /// A window that asked for the system's focus and is found in front,
    /// while it acts as one that lost it, takes it (`super::taken_in_front`).
    ///
    /// **Windows puts a window back in front with no word to it** once the
    /// one in front ends, so the window that asks for the focus reads whether
    /// it holds it; one in front that acts as holding it already, or one not
    /// in front, moves nothing — and nor does the ask of a show, whose
    /// activation the window is told of at the next turn of its loop.
    #[test]
    fn a_window_found_in_front_at_its_ask_takes_the_focus_it_was_not_told_of() {
        use super::taken_in_front;
        for (front, holds, showed, taken) in [
            (true, false, false, true),
            (true, true, false, false),
            (false, false, false, false),
            (false, true, false, false),
            (true, false, true, false),
            (true, true, true, false),
            (false, false, true, false),
        ] {
            assert_eq!(
                taken_in_front(front, holds, showed),
                taken,
                "in front {front}, holding the focus as it acts {holds}, shown this turn {showed}"
            );
        }
    }

    /// A window takes the system's focus once it is shown, and once a Leader
    /// tap raised it, shown already or not — never hidden.
    ///
    /// **A tap that leaves the window shown is one it takes the focus at**
    /// (`NOCTUA.md §12.8`, rule 1's "or focuses it if it is already shown"):
    /// a window shown behind another program, which a tap leaves shown, was
    /// focused only by a tap that showed it, so the menu the tap opened in it
    /// took no key. The tap is the count of the window's raises moving in
    /// the state — read off the state's first window, and none where nothing
    /// was read before, as after a daemon was reached anew. **The first show
    /// of a desktop hands the token the state holds all the same**, since the
    /// tap that raised the window may have reached the daemon before the
    /// desktop first read the state.
    #[test]
    fn a_window_takes_the_focus_where_a_tap_raised_it_shown_already_or_not() {
        use super::{raised, raised_since, takes_the_focus};
        for (shows, changed, tapped, focused) in [
            (true, true, false, true),
            (true, false, true, true),
            (true, true, true, true),
            (true, false, false, false),
            (false, true, true, false),
            (false, false, true, false),
        ] {
            assert_eq!(
                takes_the_focus(shows, changed, tapped),
                focused,
                "shown {shows}, by this {changed}, tapped {tapped}"
            );
        }
        assert!(raised_since(Some(3), Some(4)));
        assert!(raised_since(Some(u64::MAX), Some(0)), "the count turned");
        assert!(!raised_since(Some(3), Some(3)));
        assert!(!raised_since(None, Some(3)), "the first count read");
        assert!(!raised_since(Some(3), None));
        let mut mirror = Mirror::new();
        assert_eq!(raised(&mirror), None);
        let mut kept = crate::mirror::tests::as_watched(state(&[true, false]));
        if let nc_canon::Value::Object(top) = &mut kept
            && let Some(nc_canon::Value::Object(shell)) = top.get_mut("shell")
            && let Some(nc_canon::Value::Array(windows)) = shell.get_mut("windows")
            && let Some(nc_canon::Value::Object(first)) = windows.first_mut()
        {
            first.insert("raised".to_owned(), nc_canon::Value::Integer(5));
        }
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(kept.clone()),
            })
            .expect("the state is read");
        assert_eq!(raised(&mirror), Some(5));
        assert_eq!(
            super::handed(&mirror),
            None,
            "a tap that came with no token"
        );
        if let nc_canon::Value::Object(top) = &mut kept
            && let Some(nc_canon::Value::Object(shell)) = top.get_mut("shell")
            && let Some(nc_canon::Value::Array(windows)) = shell.get_mut("windows")
            && let Some(nc_canon::Value::Object(first)) = windows.first_mut()
        {
            first.insert("raised".to_owned(), nc_canon::Value::Integer(6));
            first.insert("activation".to_owned(), nc_canon::Value::text("dGVzdA0123"));
        }
        mirror
            .watched(Changed {
                revision: 2,
                state: Some(kept),
            })
            .expect("the state is read");
        assert_eq!(
            (raised(&mirror), super::handed(&mirror).as_deref()),
            (Some(6), Some("dGVzdA0123")),
            "the token the tap that raised the window came with"
        );
        assert_eq!(
            super::to_hand(&mirror, true, false).as_deref(),
            Some("dGVzdA0123"),
            "a tap's own"
        );
        assert_eq!(
            super::to_hand(&mirror, false, true).as_deref(),
            Some("dGVzdA0123"),
            "the first show of a desktop started after the tap, which reads it as no tap"
        );
        assert_eq!(
            super::to_hand(&mirror, false, false),
            None,
            "a later show no tap raised"
        );
    }

    /// Only a desktop's first owed show hands the state's token untapped.
    ///
    /// The first show that owes the window the system's focus hands the
    /// token the state holds though no tap raised it; a later show no tap
    /// raised hands none, and a tap hands its own whenever it comes — a
    /// first show that was a tap's among them, after which an untapped one
    /// hands none.
    #[test]
    fn only_a_desktops_first_owed_show_hands_the_states_token_untapped() {
        use super::owe;
        let mut kept = crate::mirror::tests::as_watched(state(&[true, false]));
        if let nc_canon::Value::Object(top) = &mut kept
            && let Some(nc_canon::Value::Object(shell)) = top.get_mut("shell")
            && let Some(nc_canon::Value::Array(windows)) = shell.get_mut("windows")
            && let Some(nc_canon::Value::Object(first)) = windows.first_mut()
        {
            first.insert("raised".to_owned(), nc_canon::Value::Integer(6));
            first.insert("activation".to_owned(), nc_canon::Value::text("dGVzdA0123"));
        }
        let mut mirror = Mirror::new();
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(kept),
            })
            .expect("the state is read");
        let token = Some("dGVzdA0123");
        let mut owed_once = false;
        for (tapped, hands, what) in [
            (false, token, "the first show, which no tap raised"),
            (false, None, "a later show no tap raised"),
            (true, token, "a tap's own"),
            (false, None, "a show after the tap, which no tap raised"),
        ] {
            assert_eq!(
                owe(&mut owed_once, &mirror, tapped).as_deref(),
                hands,
                "{what}"
            );
        }
        let mut owed_once = false;
        assert_eq!(
            owe(&mut owed_once, &mirror, true).as_deref(),
            token,
            "a first show a tap raised"
        );
        assert_eq!(
            owe(&mut owed_once, &mirror, false),
            None,
            "a show after a first one a tap raised"
        );
    }

    /// A window that lost the system's focus says seat 1's keyboard left it,
    /// and one that took it back says the keyboard is where its page holds
    /// it, each only where the state holds otherwise.
    ///
    /// **A prompt line in a window behind another program is no prompt line
    /// focused** (`NOCTUA.md §12.8`): the page's keyboard stays on it, which
    /// its engine says as no move, so the state held the keyboard there and
    /// a tap opened the leader menu rather than focus the prompt line. Said
    /// only of a window the state wants shown and holds the keyboard in — a
    /// hidden one a tap shows by rule 1 already, and its keyboard is the
    /// state's to keep — and said back only where the state holds it in no
    /// part of the window, by the window itself and not by its engine.
    #[test]
    fn a_window_says_the_keyboard_left_with_the_focus_and_came_back_with_it() {
        use super::{away_said, back_said};
        let on = |window: u64, region: Region| crate::mirror::Focus { window, region };
        assert_eq!(
            away_said(true, Some(1), Some(on(1, Region::Prompt))),
            Some(Fact::Away { seat: 1, window: 1 })
        );
        for (wanted, window, focus) in [
            (false, Some(1), Some(on(1, Region::Prompt))),
            (true, Some(1), Some(on(2, Region::Prompt))),
            (true, Some(1), None),
            (true, None, Some(on(1, Region::Prompt))),
        ] {
            assert_eq!(
                away_said(wanted, window, focus),
                None,
                "{wanted} {window:?} {focus:?}"
            );
        }
        let back = Some(Fact::Focus {
            seat: 1,
            on: on(1, Region::Prompt),
        });
        assert_eq!(back_said(Some(1), Some(Region::Prompt), None), back);
        assert_eq!(
            back_said(Some(1), Some(Region::Prompt), Some(on(2, Region::Sidebar))),
            back,
            "on another window"
        );
        assert_eq!(
            back_said(Some(1), Some(Region::Prompt), Some(on(1, Region::Modeline))),
            None,
            "the state holds it in this window: the page is moved there"
        );
        assert_eq!(back_said(Some(1), None, None), None, "nowhere known");
        assert_eq!(back_said(None, Some(Region::Prompt), None), None);
    }

    /// A loss of the system's focus is acted on only once it has stood for
    /// [`super::AWAY_AFTER`], and the focus taken back before then moved
    /// nothing.
    ///
    /// **A press of the Leader on X11 takes the focus from the window holding
    /// it and gives it back** (the grab that fires, then the keyboard let
    /// go): acted on at once, the loss ended the hold the press began and
    /// said seat 1's keyboard left, so a tap from the prompt line opened no
    /// menu. The window holds the focus, as it acts, while the loss waits;
    /// the loop is woken when it is due; and a loss heard where the window
    /// held none waits for nothing.
    #[test]
    fn a_loss_of_the_focus_is_acted_on_once_it_stood_and_one_taken_back_moved_nothing() {
        use super::{AWAY_AFTER, Focusing, SystemFocus};
        let at = std::time::Instant::now();
        let mut focus = SystemFocus::default();
        let mut leader = crate::keys::Leader::default();
        assert!(!focus.holds());
        assert_eq!(
            focus.told(false, at, AWAY_AFTER),
            None,
            "a loss where none was held"
        );
        assert_eq!(focus.due(), None, "nothing waits");
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
        assert!(focus.holds());
        // The grab's pair: lost, then taken back within the bound.
        assert_eq!(focus.told(false, at, AWAY_AFTER), None, "a loss waits");
        assert!(focus.holds(), "held while the loss waits");
        assert_eq!(focus.due(), Some(at + AWAY_AFTER));
        assert_eq!(
            focus.stood(at + AWAY_AFTER / 2, &mut leader),
            None,
            "not yet"
        );
        assert_eq!(
            focus.told(true, at + AWAY_AFTER / 2, AWAY_AFTER),
            None,
            "no move"
        );
        assert!(focus.holds());
        assert_eq!(focus.due(), None);
        assert_eq!(
            focus.stood(at + AWAY_AFTER * 2, &mut leader),
            None,
            "the wait ended"
        );
        // A loss that stands.
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(
            focus.told(false, at + AWAY_AFTER / 2, AWAY_AFTER),
            None,
            "a second loss waits from the first"
        );
        assert_eq!(
            focus.stood(at + AWAY_AFTER, &mut leader),
            Some(Focusing::Lost(None))
        );
        assert!(!focus.holds());
        assert_eq!(focus.due(), None);
        assert_eq!(
            focus.stood(at + AWAY_AFTER * 2, &mut leader),
            None,
            "acted on once"
        );
        assert_eq!(focus.told(false, at, AWAY_AFTER), None, "lost already");
        assert_eq!(focus.due(), None);
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
    }

    /// A loss of the system's focus waits only where a registration of the
    /// window's own hears the Leader, and stands at once anywhere else.
    ///
    /// **A press the window does not hear is dispatched at once by what
    /// hears it** — the daemon on Windows, `noctua leader` from a
    /// compositor's binding — so a loss that waited there left the keyboard
    /// on the prompt line of a window shown, and a tap within the wait was
    /// rule 2's, opening the leader menu in a window that takes no key.
    #[test]
    fn a_loss_waits_only_where_the_windows_own_registration_hears_the_leader() {
        use super::{AWAY_AFTER, Focusing, SystemFocus, away_after};
        use core::time::Duration;
        assert_eq!(away_after(true, false), AWAY_AFTER, "its own registration");
        for (registered, unheard, why) in [
            (
                false,
                false,
                "the daemon hears it, a test's install asks for nothing, or its registration on X11 \
                 is not yet granted a chord another program held",
            ),
            (
                false,
                true,
                "a compositor's binding delivers it, or it was refused",
            ),
            (true, true, "its registration stopped delivering"),
        ] {
            assert_eq!(away_after(registered, unheard), Duration::ZERO, "{why}");
        }
        let at = std::time::Instant::now();
        let (mut focus, mut leader) = (SystemFocus::default(), crate::keys::Leader::default());
        assert_eq!(focus.told(true, at, Duration::ZERO), Some(Focusing::Taken));
        assert_eq!(
            focus.told(false, at, Duration::ZERO),
            None,
            "acted on at stood"
        );
        assert_eq!(focus.due(), Some(at), "due at once");
        assert_eq!(focus.stood(at, &mut leader), Some(Focusing::Lost(None)));
        assert!(!focus.holds());
        assert_eq!(focus.due(), None);
    }

    /// A loss of the system's focus is acted on once the loop has handed over
    /// every event it holds, so a loss and a return handed over together move
    /// nothing, and a loss handed over alone stands at once.
    ///
    /// **Windows says the focus taken, lost and taken again as it shows a
    /// window**, the three handed over together after the call that showed
    /// it: acted on as each came, the loss and the return were two notes
    /// after every show, the last able to come after a command that moved
    /// the keyboard since.
    #[test]
    fn a_loss_and_a_return_handed_over_together_move_nothing() {
        use super::{Focusing, SystemFocus, acts_on_a_loss};
        use core::time::Duration;
        use tao::event::{Event, StartCause};
        let at = std::time::Instant::now();
        assert!(acts_on_a_loss(&Event::<()>::MainEventsCleared));
        for other in [
            Event::<()>::NewEvents(StartCause::Poll),
            Event::UserEvent(()),
            Event::RedrawEventsCleared,
        ] {
            assert!(!acts_on_a_loss(&other), "{other:?}");
        }
        // Each turn: what the system said of the focus, and the event handed
        // over — a window's own event stood in for by a user event, since a
        // window's identifier is the system's to make.
        let acted = |turns: &[(Option<bool>, Event<'static, ()>)]| {
            let (mut focus, mut leader) = (SystemFocus::default(), crate::keys::Leader::default());
            let mut acted = Vec::new();
            for (told, event) in turns {
                acted.extend(told.and_then(|focused| focus.told(focused, at, Duration::ZERO)));
                if acts_on_a_loss(event) {
                    acted.extend(focus.stood(at, &mut leader));
                }
            }
            acted
        };
        assert_eq!(
            acted(&[
                (Some(true), Event::UserEvent(())),
                (Some(false), Event::UserEvent(())),
                (Some(true), Event::UserEvent(())),
                (None, Event::MainEventsCleared),
            ]),
            [Focusing::Taken],
            "a show on Windows"
        );
        assert_eq!(
            acted(&[
                (Some(true), Event::UserEvent(())),
                (None, Event::MainEventsCleared),
                (Some(false), Event::UserEvent(())),
                (None, Event::MainEventsCleared),
            ]),
            [Focusing::Taken, Focusing::Lost(None)],
            "a loss handed over alone"
        );
    }

    /// A press of the Leader is judged with the system's focus: a hold where
    /// the window shows and holds that focus, a loss that waits included; a
    /// tap at once where it shows nothing or the loss stood; and a hold begun
    /// while a loss waits is a tap once the loss stands.
    ///
    /// **The grab's pair moves nothing** — a hold begun between the loss and
    /// the focus taken back is the page's to end, the Leader still held — but
    /// **a person who left the window and pressed the Leader within
    /// [`super::AWAY_AFTER`]** is heard at the window's word that the loss
    /// stood: nothing will tell that press went up, so it is a tap, as a
    /// press heard without the focus is. Judged in `Running` instead, the call
    /// that marked such a hold was reached by no test: taken away, a press made
    /// within the wait began a hold the loss ended with no tap, the press
    /// lost, and every test passed.
    #[test]
    fn a_press_while_a_loss_waits_is_a_tap_once_the_loss_stands() {
        use super::{AWAY_AFTER, Focusing, SystemFocus};
        use crate::keys::{Act, Leader};
        let at = std::time::Instant::now();
        let mut focus = SystemFocus::default();
        let mut leader = Leader::default();
        assert_eq!(
            focus.pressed(&mut leader, true),
            Some(Act::Tap),
            "a press with no focus"
        );
        assert!(!leader.is_held());
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
        assert_eq!(
            focus.pressed(&mut leader, false),
            Some(Act::Tap),
            "a press while the window shows nothing"
        );
        assert!(!leader.is_held());
        // The grab's pair around a press: the hold stands.
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(focus.pressed(&mut leader, true), None, "a hold begun");
        assert!(leader.is_held());
        assert_eq!(focus.told(true, at, AWAY_AFTER), None);
        assert_eq!(
            focus.stood(at + AWAY_AFTER * 2, &mut leader),
            None,
            "nothing waits"
        );
        assert!(leader.is_held(), "the pair ended no hold");
        assert_eq!(leader.up(), Some(Act::Tap), "the page ends it");
        // A press made within a loss that then stands: a tap at its word.
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(focus.pressed(&mut leader, true), None, "a hold begun");
        assert!(leader.is_held());
        assert_eq!(
            focus.stood(at + AWAY_AFTER, &mut leader),
            Some(Focusing::Lost(Some(Act::Tap)))
        );
        assert!(!leader.is_held(), "the loss ended the hold");
        assert_eq!(
            focus.pressed(&mut leader, true),
            Some(Act::Tap),
            "a press once the loss stood"
        );
        assert!(!leader.is_held());
        // A hold begun before the loss is no tap once the loss stands, a
        // second press within the loss beginning nothing.
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
        assert_eq!(focus.pressed(&mut leader, true), None);
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(focus.pressed(&mut leader, true), None, "held already");
        assert_eq!(
            focus.stood(at + AWAY_AFTER, &mut leader),
            Some(Focusing::Lost(None))
        );
        assert!(!leader.is_held(), "the loss ended the hold");
        // A tap at once within a loss begins no hold the loss saw: one the
        // page then saw go down, with the keyboard, is no tap once it stands.
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(focus.pressed(&mut leader, false), Some(Act::Tap));
        leader.down();
        assert_eq!(
            focus.stood(at + AWAY_AFTER, &mut leader),
            Some(Focusing::Lost(None))
        );
        assert!(!leader.is_held());
    }

    /// The tap a loss of the system's focus makes reaches the daemon after
    /// the word that seat 1's keyboard left the window, and what any press
    /// comes to after every fact the window said before it.
    ///
    /// **A fact said while a note is in flight waits for that note's
    /// answer**, so a loss that stood within a note's round trip of a fact
    /// said — the window's size, measured under load — sent the tap a press
    /// made while it waited ahead of that word: the kernel judged it with the
    /// keyboard on the prompt line of a window shown, rule 2's, and opened
    /// the leader menu in a window that takes no key. The asks are read in
    /// the order the asking thread takes them.
    #[test]
    fn a_tap_a_loss_made_is_asked_after_the_word_that_the_keyboard_left() {
        use super::{AWAY_AFTER, Behind, Focusing, SystemFocus, acted, away_said, tell};
        use crate::keys::{Act, Leader};
        let en = nc_catalog::Locale::En;
        let (asks, mut asked) = tokio::sync::mpsc::unbounded_channel();
        let mut taken = || std::iter::from_fn(|| asked.try_recv().ok()).collect::<Vec<Ask>>();
        let note = |fact: &Fact| {
            Ask::Note(
                nc_ipc::Note::new(Value::object([(fact.name(), fact.arguments())]))
                    .expect("within its bound"),
            )
        };
        let tap = acted(Some(Act::Tap), en).expect("a tap is asked");
        assert_eq!(acted(None, en), None, "nothing is asked of nothing");
        let mut mirror = Mirror::new();
        let mut behind = Behind::default();
        // Nothing said waits: asked at once.
        behind.ask(&mirror, &asks, tap.clone());
        assert_eq!(taken(), std::slice::from_ref(&tap));
        // A note in flight is ahead of what is asked after it.
        let size = Fact::Size {
            window: 1,
            size: (767, 575),
        };
        mirror.said(size.clone());
        tell(&mut mirror, &asks);
        behind.ask(&mirror, &asks, tap.clone());
        assert_eq!(taken(), [note(&size), tap.clone()]);
        // A press while a loss waits, the note still in flight once it stands.
        let at = std::time::Instant::now();
        let (mut focus, mut leader) = (SystemFocus::default(), Leader::default());
        assert_eq!(focus.told(true, at, AWAY_AFTER), Some(Focusing::Taken));
        assert_eq!(focus.told(false, at, AWAY_AFTER), None);
        assert_eq!(focus.pressed(&mut leader, true), None, "a hold begun");
        let Some(Focusing::Lost(act)) = focus.stood(at + AWAY_AFTER, &mut leader) else {
            panic!("the loss stood");
        };
        let on = crate::mirror::Focus {
            window: 1,
            region: Region::Prompt,
        };
        let away = away_said(true, Some(1), Some(on)).expect("the keyboard left");
        mirror.said(away.clone());
        tell(&mut mirror, &asks);
        behind.ask(&mirror, &asks, acted(act, en).expect("the loss's tap"));
        // And a press once the loss stood, a tap at once, behind it.
        let again = acted(focus.pressed(&mut leader, true), en).expect("a tap");
        behind.ask(&mirror, &asks, again);
        assert!(taken().is_empty(), "both wait for the word that it left");
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(taken(), [note(&away), tap.clone(), tap.clone()]);
        // A daemon reached anew forgot every fact: what was held is asked.
        mirror.said(Fact::Draft("a".to_owned()));
        behind.ask(&mirror, &asks, tap.clone());
        assert!(taken().is_empty(), "behind a fact said");
        mirror.reconnected();
        behind.sent(&mirror, &asks);
        assert_eq!(taken(), [tap]);
    }

    /// What a press came to waits for every fact said before it, however
    /// many notes they take, or said after it in the place of one of them
    /// still in no note, and for no other said after it.
    ///
    /// **A note carries one fact of each name**, so a second of a name said
    /// before the ask — two pages' scrolls — takes a second note, while an
    /// ask held until no fact at all waited for a note waited for one said
    /// after it too — a seat's pointer beside its keyboard — for as long as
    /// such facts kept coming; and a note that took facts in the order of
    /// what they are about took one said after the ask ahead of one said
    /// before it. **One said after it in the place of one said before it
    /// still in no note** holds it until the note the earlier would have
    /// gone in, which carries it, and no longer.
    #[test]
    fn what_a_press_came_to_waits_for_the_facts_said_before_it_or_in_their_place() {
        use super::{Behind, acted, tell};
        use crate::keys::Act;
        use crate::mirror::By;
        let (asks, mut asked) = tokio::sync::mpsc::unbounded_channel();
        let mut taken = || std::iter::from_fn(|| asked.try_recv().ok()).collect::<Vec<Ask>>();
        let note = |fact: &Fact| {
            Ask::Note(
                nc_ipc::Note::new(Value::object([(fact.name(), fact.arguments())]))
                    .expect("within its bound"),
            )
        };
        let tap = acted(Some(Act::Tap), nc_catalog::Locale::En).expect("a tap is asked");
        let (mut mirror, mut behind) = (Mirror::new(), Behind::default());
        let draft = Fact::Draft("a".to_owned());
        mirror.said(draft.clone());
        tell(&mut mirror, &asks);
        assert_eq!(taken(), [note(&draft)], "a note in flight");
        // Two facts of one name said before the tap: two notes, then the tap.
        let third = Fact::Scroll { page: 3, to: 1 };
        let fourth = Fact::Scroll { page: 4, to: 2 };
        mirror.said(third.clone());
        mirror.said(fourth.clone());
        behind.ask(&mirror, &asks, tap.clone());
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(
            taken(),
            [note(&third)],
            "the second scroll was said before it"
        );
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(taken(), [note(&fourth), tap.clone()]);
        // A fact of the same name said after it holds it no longer.
        let hover = |by: By, target: &str| Fact::Hover {
            seat: 1,
            by,
            target: Some(target.to_owned()),
        };
        let keyboard = hover(By::Keyboard, "info.expand");
        mirror.said(keyboard.clone());
        behind.ask(&mirror, &asks, tap.clone());
        mirror.said(hover(By::Pointer, "page.close"));
        assert!(taken().is_empty(), "behind the keyboard's hover");
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(
            taken(),
            [note(&keyboard), tap.clone()],
            "the pointer's, said after it, waits for the next note"
        );
        let pointer = hover(By::Pointer, "page.open");
        mirror.said(pointer.clone());
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(taken(), [note(&pointer)], "said again in its place");
        // One said after it in the place of one said before it, still in no
        // note, holds it — and a second press behind it — until the note the
        // earlier would have gone in carries it.
        mirror.said(Fact::Scroll { page: 5, to: 1 });
        behind.ask(&mirror, &asks, tap.clone());
        let again = Fact::Scroll { page: 5, to: 2 };
        mirror.said(again.clone());
        behind.ask(&mirror, &asks, tap.clone());
        assert!(taken().is_empty(), "behind page 5's scroll, said again");
        behind.answered(&mut mirror, &asks, true);
        assert_eq!(taken(), [note(&again), tap.clone(), tap]);
    }

    /// The focus a show or a tap owes a window is asked once the system holds
    /// the window visible, owed until then while the state wants it shown and
    /// for [`super::FOCUS_OWED_FOR`] at most, and dropped where the state
    /// wants it hidden.
    ///
    /// **On Linux the turn that shows a window asks for a focus `tao` drops**,
    /// since GTK holds the window visible only once its loop turns and `tao`
    /// asks for the focus only of a window GTK holds visible: a tap that
    /// showed a hidden window asked the system for no focus.
    #[test]
    fn the_focus_owed_is_asked_once_the_window_is_visible() {
        use super::{FOCUS_OWED_FOR, focus_owed};
        let at = std::time::Instant::now();
        assert_eq!(focus_owed(Some(at), true, true, at), (true, None));
        assert_eq!(
            focus_owed(Some(at), true, false, at + FOCUS_OWED_FOR / 2),
            (false, Some(at)),
            "not visible yet: owed still, from when it was"
        );
        assert_eq!(
            focus_owed(Some(at), true, true, at + FOCUS_OWED_FOR / 2),
            (true, None)
        );
        assert_eq!(
            focus_owed(Some(at), true, false, at + FOCUS_OWED_FOR),
            (false, None),
            "past its bound"
        );
        for visible in [false, true] {
            assert_eq!(
                focus_owed(Some(at), false, visible, at),
                (false, None),
                "hidden by the state"
            );
            assert_eq!(focus_owed(None, true, visible, at), (false, None));
        }
    }

    /// A page's list is filtered by the prompt's text while the prompt asks
    /// for nothing, and by nothing while it asks for a command's parameters
    /// or opens a list of its own (`NOCTUA.md §12.7`).
    #[test]
    fn a_page_is_filtered_by_the_prompt_while_it_asks_for_nothing() {
        assert_eq!(super::typed_by(false, "pump every"), "pump every");
        assert_eq!(super::typed_by(true, "pump every"), "", "asking");
        assert_eq!(super::typed_by(false, ";pump"), "", "the command list");
        assert_eq!(super::typed_by(false, ""), "");
    }

    /// A page of `kind` on `topic`, numbered `id`, drawn in `place`.
    ///
    /// Drawn in `locale`, the prompt holding `typed` and the system's
    /// keyboard on what `selected` names.
    fn page_drawn(
        (id, kind, topic): (u64, crate::mirror::Kind, Option<&str>),
        place: crate::mirror::Place,
        (typed, selected): (&str, Option<&str>),
        locale: nc_catalog::Locale,
    ) -> crate::pages::View {
        let commands = crate::commands::Commands::from_catalog();
        let page = crate::mirror::Page {
            id,
            kind,
            topic: topic.map(str::to_owned),
            trail: Vec::new(),
            scroll: 0,
            flow: None,
        };
        let topic = crate::pages::topic_of(&page, &commands).expect("a page of these kinds");
        crate::pages::view(
            (&page, &topic),
            place,
            &commands,
            (None, None),
            (typed, selected),
            locale,
        )
    }

    /// The values of the rows of the list named `list` that `view` draws.
    fn rows_of(view: &crate::pages::View, list: &str) -> Vec<String> {
        view.lists()
            .into_iter()
            .find(|(name, _)| name == list)
            .map(|(_, values)| values)
            .unwrap_or_default()
    }

    /// The prompt's text filters every list a page shows.
    ///
    /// The settings list's categories and settings, the help list and the dev
    /// list — the registries page's as before — each by the one fuzzy core,
    /// every word marking the characters it matched and a field matched
    /// elsewhere drawn after the row's line (`NOCTUA.md §12.7`, §12.4); while
    /// the prompt opens a list of its own, or asks for something, it filters
    /// none; a list it leaves empty says nothing matches, in the window's
    /// locale; and the list the prompt walks is the one holding the row the
    /// keyboard walked to, or else the first holding a row, its first row
    /// marked — the sidebar's first while it is shown, then the workspace
    /// area's page's, then the drawer's (`super::walked`).
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "every list a page shows, in turn, and the one the prompt walks among them"
    )]
    pub(crate) fn the_prompt_filters_every_list_a_page_or_the_sidebar_shows() {
        use crate::mirror::{Kind, Place};
        let en = nc_catalog::Locale::En;
        let settings = page_drawn(
            (4, Kind::Settings, None),
            Place::Workspace,
            ("lang", None),
            en,
        );
        assert_eq!(
            rows_of(&settings, "noctua-w-categories"),
            Vec::<String>::new()
        );
        let found = rows_of(&settings, "noctua-w-settings");
        assert_eq!(
            found.first().map(String::as_str),
            Some("language"),
            "{found:?}"
        );
        let crate::pages::Shows::Settings {
            settings: listed, ..
        } = &settings.shows
        else {
            panic!("the settings list: {settings:?}");
        };
        assert_eq!(
            (
                listed[0].detail.as_deref().and_then(|line| line
                    .strip_suffix("settings.language.set")
                    .map(|line| line.ends_with(crate::commands::BETWEEN))),
                listed[0].detail_hits.is_some()
            ),
            (Some(true), true),
            "a word that matched the setting's dotted name draws it after the line, marked: \
             {listed:?}"
        );
        let written = crate::pages::markup(&settings);
        assert!(
            written.contains("<span class=\"nd-option-list-empty\">Nothing matches</span>"),
            "the categories the text leaves empty say so: {written}"
        );
        assert!(written.contains("<mark class=\"nd-match\""), "{written}");
        let every = page_drawn((4, Kind::Settings, None), Place::Workspace, ("", None), en);
        assert!(
            rows_of(&every, "noctua-w-settings").len() > found.len()
                && !crate::pages::markup(&every).contains("<mark"),
            "an empty text lists every setting, unmarked"
        );
        assert!(
            !crate::pages::markup(&every).contains("Nothing matches"),
            "and says nothing matches nowhere"
        );
        let help = page_drawn(
            (4, Kind::Help, None),
            Place::Workspace,
            ("keybind", None),
            en,
        );
        assert_eq!(
            rows_of(&help, "noctua-w-pages").first().map(String::as_str),
            Some("keybindings")
        );
        let dev = page_drawn(
            (6, Kind::Dev, None),
            Place::Drawer,
            ("limits", None),
            nc_catalog::Locale::PtBR,
        );
        assert_eq!(
            rows_of(&dev, "noctua-d-pages")
                .iter()
                .take(2)
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["docs/limits", "limits"],
            "the page named as typed whole first, then the read whose name opens with it"
        );
        let registries = page_drawn(
            (4, Kind::Dev, Some(crate::pages::REGISTRIES)),
            Place::Workspace,
            ("pump every", None),
            en,
        );
        assert_eq!(
            rows_of(&registries, "noctua-w-registries").len(),
            match &registries.shows {
                crate::pages::Shows::Registries { count, .. } => *count,
                _ => 0,
            }
        );
        // **What the prompt walks**: the row the keyboard walked to, in the
        // first list holding it; else the first row of the first list
        // holding one, in the order a send looks in.
        let lists = vec![
            ("sidebar".to_owned(), Vec::new()),
            ("noctua-w-categories".to_owned(), Vec::new()),
            ("noctua-w-settings".to_owned(), found.clone()),
            ("noctua-d-pages".to_owned(), vec!["limits".to_owned()]),
        ];
        assert_eq!(
            super::walked(&lists, None),
            Some(("noctua-w-settings".to_owned(), "language".to_owned()))
        );
        assert_eq!(
            super::walked(&lists, Some("limits")),
            Some(("noctua-d-pages".to_owned(), "limits".to_owned())),
            "the row the keyboard walked to"
        );
        assert_eq!(
            super::walked(&lists, Some("nowhere")),
            super::walked(&lists, None)
        );
        let mut shown = lists.clone();
        shown[0].1 = vec!["3".to_owned()];
        assert_eq!(
            super::walked(&shown, None),
            Some(("sidebar".to_owned(), "3".to_owned())),
            "the sidebar's first, while it is shown"
        );
        assert_eq!(super::walked(&lists[..2], None), None, "no row anywhere");
        assert_eq!(
            super::walked(
                &[(
                    "noctua-w-pages".to_owned(),
                    vec!["keybindings".to_owned(), "commands".to_owned()]
                )],
                None
            ),
            Some(("noctua-w-pages".to_owned(), "keybindings".to_owned())),
            "the first row of a list holding several, the best found"
        );
        let mut walked = settings.clone();
        walked.walk("noctua-w-settings", "language");
        assert!(
            crate::pages::markup(&walked)
                .contains("data-nd-value=\"language\" data-nd-active=\"true\""),
            "{}",
            crate::pages::markup(&walked)
        );
        assert_eq!(
            crate::pages::markup(&settings)
                .matches("data-nd-active")
                .count(),
            0,
            "no row is walked before the window marks one"
        );
        for opener in [";lang", ":lang", "/lang"] {
            let opened = page_drawn(
                (4, Kind::Settings, None),
                Place::Workspace,
                (crate::pages::filter_of(opener), None),
                en,
            );
            assert_eq!(
                rows_of(&opened, "noctua-w-settings"),
                rows_of(&every, "noctua-w-settings"),
                "{opener} filters nothing"
            );
        }
    }

    /// A send opens the walked row, or the first (`NOCTUA.md §12.7`,
    /// "on a list it opens the selected item"): what choosing that row of
    /// the list the prompt walks runs — a page of the sidebar focused in the
    /// window's workspace area, a setting's page opened where its list is
    /// drawn, a page of the help or the dev list opened, a category or an
    /// entry of the registries gone into — and nothing for a row the list
    /// does not hold or a list no page draws; a text that filters lists drawn
    /// and leaves them no row sends nothing, and the command list and a
    /// command's parameters are sent as before.
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "every kind of list a send opens a row of, in turn, beside what is sent where \
                  none holds one"
    )]
    pub(crate) fn a_send_opens_the_walked_or_first_row_of_a_list_the_prompt_filters() {
        use crate::mirror::{Kind, Place};
        let en = nc_catalog::Locale::En;
        let shell = crate::sidebar::tests::with_pages(true);
        let paged = [
            Some(page_drawn(
                (2, Kind::Settings, None),
                Place::Workspace,
                ("lang", None),
                en,
            )),
            Some(page_drawn(
                (4, Kind::Dev, None),
                Place::Drawer,
                ("limits", None),
                en,
            )),
        ];
        let at = (&shell, Some(1));
        assert_eq!(
            super::chosen_in(("noctua-w-settings", "language"), at, &paged),
            Some((
                "page.open".to_owned(),
                Value::object([
                    ("kind", Value::text("settings")),
                    ("topic", Value::text("language")),
                    ("in", Value::text("workspace")),
                ])
            ))
        );
        assert_eq!(
            super::chosen_in(("noctua-d-pages", "limits"), at, &paged),
            Some((
                "page.open".to_owned(),
                Value::object([
                    ("kind", Value::text("dev")),
                    ("topic", Value::text("limits")),
                    ("in", Value::text("drawer")),
                ])
            ))
        );
        assert_eq!(
            super::chosen_in(("sidebar", "3"), at, &paged),
            Some(crate::sidebar::chosen_run(3, 1))
        );
        for (list, value) in [
            ("noctua-w-settings", "mcp-and-more"),
            ("noctua-w-pages", "keybindings"),
            ("sidebar", "5"),
            ("commands", "page.help"),
            ("noctua-x-pages", "limits"),
        ] {
            assert_eq!(
                super::chosen_in((list, value), at, &paged),
                None,
                "{list} {value}"
            );
        }
        assert_eq!(
            super::chosen_in(("sidebar", "3"), (&shell, None), &paged),
            None,
            "no window, no sidebar's page"
        );
        let registries = [
            Some(page_drawn(
                (7, Kind::Dev, Some(crate::pages::REGISTRIES)),
                Place::Workspace,
                ("pump every", None),
                en,
            )),
            None,
        ];
        let first = rows_of(
            registries[0].as_ref().expect("drawn"),
            "noctua-w-registries",
        )
        .first()
        .cloned()
        .expect("an entry found");
        assert_eq!(
            super::chosen_in(("noctua-w-registries", &first), at, &registries),
            Some((
                "page.into".to_owned(),
                Value::object([("page", Value::Integer(7)), ("topic", Value::text(&first))])
            ))
        );
        let commands = crate::commands::Commands::from_catalog();
        assert_eq!(
            super::sent_asks((None, "qqqq"), true, &commands, en),
            None,
            "lists drawn, and no row left in them"
        );
        for (locale, sentence) in [
            (en, "Nothing handles this text here."),
            (nc_catalog::Locale::PtBR, "Nada trata este texto aqui."),
        ] {
            assert!(
                matches!(
                    super::sent_asks((None, "qqqq"), false, &commands, locale),
                    Some(Ask::Dispatch { ref command, ref arguments, .. })
                        if command == "info.say"
                            && arguments.to_canonical().contains(sentence)
                ),
                "no list drawn: nothing handles the text, said in the window's locale"
            );
        }
        assert_eq!(
            super::picked(
                Some(&crate::mirror::Asking::Commands),
                ";x",
                "page.help",
                &commands
            ),
            Some(super::Picked::Command("page.help".to_owned())),
            "the command list sends its row"
        );
        // **The send control sends as Enter does**: the design system's
        // prompt says one event for both, which the page says as `send`, with
        // the option its list's keyboard is on.
        assert!(
            crate::page::SCRIPT
                .contains("document.addEventListener('nd-prompt-send', (event) => {")
                && crate::page::SCRIPT
                    .contains("say(active === null ? 'send' : 'send ' + active);"),
            "the page says a send, from Enter or the control alike"
        );
        assert_eq!(said("send"), Some(Said::Send(None)));
        assert_eq!(
            said("send language"),
            Some(Said::Send(Some("language".to_owned())))
        );
    }

    /// A state holding window 1, a help page in front of its workspace
    /// area scrolled `front` pixels, and the leader menu in the drawer, open
    /// where `open`, the prompt asking for the command list where `asking`.
    fn scrolling(front: i64, open: bool, asking: bool) -> Mirror {
        let mut state = crate::mirror::tests::a_state_with_windows(vec![Value::object([
            ("id", Value::Integer(1)),
            ("shown", Value::Bool(true)),
            ("pages", Value::Array(vec![Value::Integer(3)])),
            ("focused", Value::Integer(3)),
        ])])
        .into_object()
        .expect("an object");
        let page = |id: i64, kind: &str, scroll: i64| {
            Value::object([
                ("id", Value::Integer(id)),
                ("kind", Value::text(kind)),
                ("trail", Value::Array(Vec::new())),
                ("scroll", Value::Integer(scroll)),
            ])
        };
        state.insert(
            "pages".to_owned(),
            Value::Array(vec![page(3, "help", front), page(5, "leader", 7)]),
        );
        state.insert(
            "drawer".to_owned(),
            Value::object([
                ("pages", Value::Array(vec![Value::Integer(5)])),
                ("focused", Value::Integer(5)),
                ("collapsed", Value::Bool(!open)),
                ("toward", Value::text("workspace")),
                ("flipped", Value::Bool(false)),
                ("share", Value::Integer(33)),
            ]),
        );
        state.insert("next".to_owned(), Value::Integer(6));
        if asking {
            state.insert(
                "prompt".to_owned(),
                Value::object([
                    ("draft", Value::text(";")),
                    ("asking", Value::object([("for", Value::text("commands"))])),
                ]),
            );
        }
        let mut mirror = Mirror::new();
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(crate::mirror::tests::as_watched(Value::Object(state))),
            })
            .expect("the state is read");
        mirror
    }

    /// How far a page is scrolled is said, and drawn again.
    ///
    /// The page says the box a page scrolls in settled, by the page and its
    /// pixels, read only in that shape and within `page.scroll`'s bounds; the
    /// window says it as `page.scroll`'s fact for a page it draws scrolled —
    /// the one in front of its workspace area, and the drawer's page in focus
    /// while the drawer is open and shows no list of the prompt's — where it
    /// moved, and never for another page, which the kernel would refuse with
    /// every other fact of the note; and it tells the page how far each page
    /// it draws is, as it said it or as the state holds it (`NOCTUA.md
    /// §12.1`).
    #[test]
    pub(crate) fn a_scroll_is_said_for_a_page_the_window_draws_and_told_back() {
        assert_eq!(said("scroll 3 120"), Some(Said::Scroll(3, 120)));
        assert_eq!(
            said("scroll 3 4294967295"),
            Some(Said::Scroll(3, u32::MAX)),
            "the most `page.scroll` takes"
        );
        for other in [
            "scroll",
            "scroll 3",
            "scroll 0 1",
            "scroll 3 -1",
            "scroll 3 4294967296",
            "scroll x 1",
            "scroll 3 1 2",
            "scroll 3 1.5",
            "scroll  3 1",
        ] {
            assert_eq!(said(other), None, "{other}");
        }
        let mut mirror = scrolling(40, true, false);
        let shell = mirror.shell().expect("held").clone();
        assert_eq!(super::scrolled_pages(&shell, Some(1)), [3, 5]);
        assert_eq!(super::scrolled_pages(&shell, None), [5]);
        assert_eq!(
            super::scrolled_pages(scrolling(0, false, false).shell().expect("held"), Some(1)),
            [3],
            "a collapsed drawer scrolls nothing"
        );
        assert_eq!(
            super::scrolled_pages(scrolling(0, true, true).shell().expect("held"), Some(1)),
            [3],
            "nor one showing the prompt's list"
        );
        assert_eq!(
            super::scroll_said(&mirror, Some(1), (3, 120)),
            Some(Fact::Scroll { page: 3, to: 120 })
        );
        assert_eq!(
            super::scroll_said(&mirror, Some(1), (5, 9)),
            Some(Fact::Scroll { page: 5, to: 9 })
        );
        assert_eq!(
            super::scroll_said(&mirror, Some(1), (3, 40)),
            None,
            "where the state holds it already"
        );
        assert_eq!(
            super::scroll_said(&mirror, Some(1), (4, 120)),
            None,
            "a page the window does not draw"
        );
        assert_eq!(
            super::scroll_said(&Mirror::new(), Some(1), (3, 120)),
            None,
            "before any state"
        );
        assert_eq!(
            super::scrolls_told(&mirror, Some(1)),
            "window.noctua.scrolled({\"3\":40,\"5\":7});"
        );
        mirror.said(Fact::Scroll { page: 3, to: 120 });
        assert_eq!(
            super::scroll_said(&mirror, Some(1), (3, 120)),
            None,
            "a place said once is not said again"
        );
        assert_eq!(
            super::scrolls_told(&mirror, Some(1)),
            "window.noctua.scrolled({\"3\":120,\"5\":7});",
            "as the window said it"
        );
        assert_eq!(
            super::scrolls_told(&Mirror::new(), Some(1)),
            "window.noctua.scrolled({});"
        );
    }

    /// A page in front of the workspace area declares itself to the modeline.
    ///
    /// A plugin's surface declares the surface kind's glyph and the title the
    /// plugin gave it; a settings, a help or a dev page its kind's glyph and
    /// its title; and a surface titled nothing, or no page of those — the home
    /// page, until Stage 17 — nothing (`NOCTUA.md §12.5`).
    #[test]
    pub(crate) fn a_page_in_front_declares_its_glyph_and_its_title_to_the_modeline() {
        let surface = crate::surface::View::read(
            "surface-2",
            "Notes",
            Some(&nc_canon::parse(r#"{"node":"text","text":"x"}"#).expect("a tree")),
        )
        .expect("a surface read");
        assert_eq!(
            super::declared(None, Some(&surface)),
            Some(crate::footer::Identity {
                glyph: crate::drawer::glyph_of(crate::mirror::Kind::Surface),
                title: "Notes".to_owned(),
            })
        );
        let untitled = crate::surface::View {
            title: " ".to_owned(),
            ..surface.clone()
        };
        assert_eq!(super::declared(None, Some(&untitled)), None);
        let help = page_drawn(
            (4, crate::mirror::Kind::Help, None),
            crate::mirror::Place::Workspace,
            ("", None),
            nc_catalog::Locale::En,
        );
        assert_eq!(
            super::declared(Some(&help), Some(&surface)),
            crate::pages::identity(&help),
            "a page of the window's own is what it declares"
        );
        assert_eq!(
            super::declared(None, None),
            None,
            "the home page declares nothing"
        );
        let mut view = crate::footer::view(
            None,
            crate::footer::Context {
                locale: nc_catalog::Locale::En,
                channel: nc_channel::Channel::Production,
            },
        );
        view.page = super::declared(None, Some(&surface));
        let written = crate::footer::markup(&view);
        assert!(
            written.contains("Notes") && written.contains("app-window"),
            "the modeline draws the surface's glyph and its title: {written}"
        );
    }

    /// What the window draws names the surface in front in its modeline, and
    /// filters the sidebar by the prompt's text.
    ///
    /// **The window's own draw, from a state** ([`super::composed`]): a
    /// plugin's surface in front of the workspace area, titled by its plugin,
    /// is declared to the modeline by that title and the surface kind's glyph
    /// (`NOCTUA.md §12.5`); and while the sidebar is shown, the prompt's text
    /// filters its list to the page it finds, which the prompt walks, named
    /// on the prompt as the list it controls (§12.7, §12.14) — the text
    /// emptied, the sidebar lists every page again and the prompt walks none.
    #[test]
    pub(crate) fn the_window_names_its_surface_in_front_and_filters_its_sidebar_by_the_prompt() {
        let compose = |draft: &str| {
            let mut state = crate::mirror::tests::a_state_with_windows(vec![Value::object([
                ("id", Value::Integer(1)),
                ("shown", Value::Bool(true)),
                (
                    "pages",
                    Value::Array(vec![Value::Integer(3), Value::Integer(4)]),
                ),
                ("focused", Value::Integer(3)),
            ])])
            .into_object()
            .expect("an object");
            state.insert(
                "pages".to_owned(),
                Value::Array(vec![
                    Value::object([
                        ("id", Value::Integer(3)),
                        ("kind", Value::text("surface")),
                        ("topic", Value::text("surface-2")),
                        ("trail", Value::Array(Vec::new())),
                        ("scroll", Value::Integer(0)),
                    ]),
                    Value::object([
                        ("id", Value::Integer(4)),
                        ("kind", Value::text("help")),
                        ("trail", Value::Array(Vec::new())),
                        ("scroll", Value::Integer(0)),
                    ]),
                ]),
            );
            state.insert(
                "sidebar".to_owned(),
                Value::object([("shown", Value::Bool(true))]),
            );
            state.insert(
                "prompt".to_owned(),
                Value::object([("draft", Value::text(draft))]),
            );
            state.insert("next".to_owned(), Value::Integer(5));
            let mut mirror = Mirror::new();
            mirror
                .watched(Changed {
                    revision: 1,
                    state: Some(crate::mirror::tests::as_watched(Value::Object(state))),
                })
                .expect("the state is read");
            let surface = crate::surface::View::read(
                "surface-2",
                "Notes",
                Some(&nc_canon::parse(r#"{"node":"text","text":"x"}"#).expect("a tree")),
            )
            .expect("a surface read");
            let commands = crate::commands::Commands::from_catalog();
            let keymap = crate::drawer::tests::keymap();
            super::composed(
                &mirror,
                (&commands, &keymap),
                (
                    &Default::default(),
                    &std::collections::BTreeMap::from([("surface-2".to_owned(), surface)]),
                ),
                crate::footer::Context {
                    locale: nc_catalog::Locale::En,
                    channel: nc_channel::Channel::Production,
                },
            )
        };
        let found = compose("help");
        assert_eq!(
            found.footer.as_ref().and_then(|footer| footer.page.clone()),
            Some(crate::footer::Identity {
                glyph: crate::drawer::glyph_of(crate::mirror::Kind::Surface),
                title: "Notes".to_owned(),
            }),
            "the modeline names the surface in front by its title"
        );
        assert_eq!(
            found.sidebar.listed(),
            Some((List::Sidebar.name().to_owned(), vec!["4".to_owned()])),
            "the sidebar lists the page the prompt's text finds"
        );
        assert_eq!(
            found.walking,
            Some((List::Sidebar.name().to_owned(), "4".to_owned()))
        );
        assert_eq!(
            found.footer.and_then(|footer| footer.controls),
            Some(List::Sidebar.name().to_owned()),
            "the prompt names the sidebar's list as the one it controls"
        );
        let every = compose("");
        assert_eq!(
            every.sidebar.listed().map(|(_, rows)| rows.len()),
            Some(2),
            "an empty prompt filters nothing"
        );
        assert_eq!(every.walking, None);
    }

    /// A picture the daemon answered is kept while a surface the window draws
    /// shows it, and no more of them than [`super::PICTURES_KEPT`]: one no
    /// surface drawn shows is not kept, one shown is, a picture kept already
    /// is kept anew once the bound is reached, and another is not.
    #[test]
    fn a_picture_is_kept_while_a_surface_shows_it_and_within_its_bound() {
        let hash = "ab".repeat(32);
        let gallery = crate::surface::View::read(
            "surface-2",
            "Photos",
            Some(
                &nc_canon::parse(&format!(
                    r#"{{"node":"column","children":[{{"node":"list","items":[{{"node":"image","blob":"{hash}","alt":"a"}}]}}]}}"#
                ))
                .expect("a tree"),
            ),
        )
        .expect("a surface read");
        assert!(gallery.pictures(&hash), "a picture a list holds");
        assert!(!gallery.pictures(&"cd".repeat(32)));
        let picture = |byte: u8| crate::assets::Picture {
            kind: crate::assets::PICTURES[0],
            bytes: vec![byte],
        };
        let mut kept = std::collections::BTreeMap::new();
        super::pictured(&mut kept, (hash.clone(), picture(1)), false);
        assert!(kept.is_empty(), "no surface drawn shows it");
        super::pictured(&mut kept, (hash.clone(), picture(1)), true);
        assert_eq!(kept.get(&hash), Some(&picture(1)));
        for blob in 0..super::PICTURES_KEPT {
            super::pictured(&mut kept, (format!("{blob:064x}"), picture(2)), true);
        }
        assert_eq!(kept.len(), super::PICTURES_KEPT, "within its bound");
        super::pictured(&mut kept, (hash.clone(), picture(3)), true);
        assert_eq!(kept.get(&hash), Some(&picture(3)), "kept anew");
        assert_eq!(kept.len(), super::PICTURES_KEPT);
    }

    /// A picture kept is let go once no surface the window draws shows it.
    ///
    /// **The page showing its surface closed, the window reads nothing**,
    /// and what it forgets of the surface there — what it was read as and the
    /// count it was read at — goes with every picture it alone showed, so
    /// none is answered from what the window keeps; a picture a surface still
    /// shown shows is kept, and once no page shows any, nothing is.
    #[test]
    fn a_picture_is_let_go_once_no_surface_shown_shows_it() {
        let (first, second) = ("ab".repeat(32), "cd".repeat(32));
        let showing = |surface: &str, hash: &str| {
            crate::surface::View::read(
                surface,
                "Photos",
                Some(
                    &nc_canon::parse(&format!(
                        r#"{{"node":"column","children":[{{"node":"image","blob":"{hash}","alt":"a"}}]}}"#
                    ))
                    .expect("a tree"),
                ),
            )
            .expect("a surface read")
        };
        let picture = crate::assets::Picture {
            kind: crate::assets::PICTURES[0],
            bytes: vec![1],
        };
        let mut surfaces = std::collections::BTreeMap::from([
            ("surface-2".to_owned(), showing("surface-2", &first)),
            ("surface-3".to_owned(), showing("surface-3", &second)),
        ]);
        let mut read = std::collections::BTreeMap::from([
            ("surface-2".to_owned(), Some(4)),
            ("surface-3".to_owned(), Some(4)),
        ]);
        let mut kept = std::collections::BTreeMap::from([
            (first.clone(), picture.clone()),
            (second.clone(), picture.clone()),
        ]);
        let shown = |surfaces: &std::collections::BTreeMap<String, _>| -> Vec<String> {
            surfaces.keys().cloned().collect()
        };
        super::forget_unshown(
            &["surface-3".to_owned()],
            &mut surfaces,
            &mut read,
            &mut kept,
        );
        assert_eq!(shown(&surfaces), ["surface-3"], "the surface no page shows");
        assert_eq!(read.keys().collect::<Vec<_>>(), ["surface-3"]);
        assert_eq!(
            kept.keys().collect::<Vec<_>>(),
            [&second],
            "a picture only a surface no page shows showed is kept"
        );
        super::forget_unshown(&[], &mut surfaces, &mut read, &mut kept);
        assert!(surfaces.is_empty() && read.is_empty());
        assert!(kept.is_empty(), "a picture kept with no surface shown");
    }

    /// A state with what the surfaces show moved `count` times, of one
    /// window shown.
    ///
    /// Its workspace area holds two pages, the one in front `front`: 3, of
    /// the surface `surface-2`, and 4, a help page.
    fn a_surface_or_help_in_front(front: i64, count: i64) -> Mirror {
        let mut state = crate::mirror::tests::a_state_with_windows(vec![Value::object([
            ("id", Value::Integer(1)),
            ("shown", Value::Bool(true)),
            (
                "pages",
                Value::Array(vec![Value::Integer(3), Value::Integer(4)]),
            ),
            ("focused", Value::Integer(front)),
        ])])
        .into_object()
        .expect("an object");
        state.insert(
            "pages".to_owned(),
            Value::Array(vec![
                Value::object([
                    ("id", Value::Integer(3)),
                    ("kind", Value::text("surface")),
                    ("topic", Value::text("surface-2")),
                    ("trail", Value::Array(Vec::new())),
                    ("scroll", Value::Integer(0)),
                ]),
                Value::object([
                    ("id", Value::Integer(4)),
                    ("kind", Value::text("help")),
                    ("trail", Value::Array(Vec::new())),
                    ("scroll", Value::Integer(0)),
                ]),
            ]),
        );
        state.insert("next".to_owned(), Value::Integer(5));
        let mut mirror = Mirror::new();
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(Value::object([
                    ("shell", Value::Object(state)),
                    ("surfaces", Value::Integer(count)),
                ])),
            })
            .expect("the state is read");
        mirror
    }

    /// What the window holds of the surfaces its pages show is decided from
    /// the state as one ([`super::Surfaces`]).
    ///
    /// A surface the page in front shows is read once at each count of what
    /// the surfaces show, and drawn as answered, keeping the pictures it
    /// shows; one read anew lets go of a picture it no longer shows; and
    /// **the page showing it no longer in front, nothing is read, and the
    /// surface is forgotten with its count and every picture it showed**, so
    /// none is answered from what the window keeps — and, shown again, it is
    /// read anew. A daemon reached anew, all of it goes.
    #[test]
    fn a_surface_no_page_shows_is_forgotten_with_every_picture_it_showed() {
        let (first, second) = ("ab".repeat(32), "cd".repeat(32));
        let state = a_surface_or_help_in_front;
        let answer = |hashes: &[&str]| {
            let images: Vec<String> = hashes
                .iter()
                .map(|hash| format!(r#"{{"node":"image","blob":"{hash}","alt":"a"}}"#))
                .collect();
            super::Surfaced::Answered(
                nc_canon::parse(&format!(
                    r#"{{"id":"surface-2","title":"Photos","tree":{{"node":"column","children":[{}]}}}}"#,
                    images.join(",")
                ))
                .expect("an answer"),
            )
        };
        let picture = crate::assets::Picture {
            kind: crate::assets::PICTURES[0],
            bytes: vec![1],
        };
        let none = Vec::<String>::new();
        let mut surfaces = super::Surfaces::default();
        assert!(
            !surfaces.surfaced("surface-2".to_owned(), answer(&[&first])),
            "an answer for a surface the window does not read draws nothing"
        );
        assert_eq!(surfaces.read_anew(&state(3, 1)), ["surface-2"]);
        assert_eq!(surfaces.read_anew(&state(3, 1)), none, "read at that count");
        assert!(surfaces.surfaced("surface-2".to_owned(), answer(&[&first, &second])));
        assert_eq!(surfaces.drawn().keys().collect::<Vec<_>>(), ["surface-2"]);
        surfaces.imaged(first.clone(), picture.clone());
        surfaces.imaged(second.clone(), picture.clone());
        surfaces.imaged("ef".repeat(32), picture.clone());
        assert_eq!(surfaces.kept(&first), Some(&picture));
        assert_eq!(surfaces.kept(&second), Some(&picture));
        assert_eq!(surfaces.kept(&"ef".repeat(32)), None, "no surface shows it");
        assert_eq!(
            surfaces.read_anew(&state(3, 2)),
            ["surface-2"],
            "what the surfaces show moved"
        );
        assert!(surfaces.surfaced("surface-2".to_owned(), answer(&[&first])));
        assert_eq!(surfaces.kept(&second), None, "a picture it no longer shows");
        assert_eq!(surfaces.kept(&first), Some(&picture));
        assert_eq!(surfaces.read_anew(&state(4, 2)), none, "nothing shown");
        assert!(surfaces.drawn().is_empty(), "the surface no page shows");
        assert_eq!(
            surfaces.kept(&first),
            None,
            "a picture only a surface no page shows showed is kept"
        );
        assert_eq!(
            surfaces.read_anew(&state(3, 2)),
            ["surface-2"],
            "forgotten with its count, so shown again it is read anew"
        );
        assert!(surfaces.surfaced("surface-2".to_owned(), answer(&[&first])));
        surfaces.imaged(first.clone(), picture.clone());
        assert_eq!(surfaces.kept(&first), Some(&picture));
        surfaces.reached();
        assert!(surfaces.drawn().is_empty());
        assert_eq!(surfaces.kept(&first), None, "a daemon reached anew");
        assert_eq!(surfaces.read_anew(&state(3, 2)), ["surface-2"]);
        assert!(
            !surfaces.surfaced("surface-2".to_owned(), super::Surfaced::Unasked),
            "no daemon answered, which draws nothing new"
        );
        assert_eq!(
            surfaces.read_anew(&state(3, 2)),
            ["surface-2"],
            "and it is read again at the next state"
        );
    }

    /// Every page's read is asked again when the daemon's count of the units
    /// of work closed is another one than the window held — a step made from
    /// the CLI or an agent's session, which the page of the person's steps
    /// names before an undo — whichever way it moved, and once a daemon
    /// counts one where none was held; and not while it is the same, nor
    /// before one closed.
    #[test]
    fn every_page_is_read_again_when_a_unit_closed_anywhere() {
        assert!(!super::steps_moved(None, None), "none closed yet");
        assert!(!super::steps_moved(Some(4), Some(4)));
        assert!(super::steps_moved(Some(4), Some(5)));
        assert!(super::steps_moved(Some(4), Some(1)), "turned back");
        assert!(super::steps_moved(None, Some(1)), "a daemon reached anew");
        assert!(
            !super::steps_moved(Some(4), None),
            "a state that counts none yet asks nothing"
        );
    }

    /// The keys in force are read again when the daemon's count of the
    /// writes of the keybinding configuration is another number than the one
    /// they were read at, whichever way it moved, and not while it is the
    /// same.
    #[test]
    fn the_keys_are_read_again_when_the_count_of_their_writes_is_another() {
        assert!(!super::reads_the_keys_again(0, 0));
        assert!(!super::reads_the_keys_again(4, 4));
        assert!(super::reads_the_keys_again(0, 1));
        assert!(super::reads_the_keys_again(4, 5));
        assert!(super::reads_the_keys_again(4, 0), "a daemon started again");
    }

    /// A window is shown only while the state wants it shown and once its
    /// document has loaded: a show asked for before waits for the document,
    /// and a hide is at once, whether or not it has loaded.
    #[test]
    fn a_window_is_shown_only_once_its_document_has_loaded() {
        let mut showing = Showing::default();
        assert!(!showing.shows(), "nothing asked");
        showing.want(true);
        assert!(!showing.shows(), "asked before the document loaded");
        assert!(!showing.is_loaded());
        showing.loaded();
        assert!(showing.is_loaded());
        assert!(showing.shows(), "asked, and loaded");
        showing.want(false);
        assert!(!showing.shows(), "hidden");
        showing.want(true);
        assert!(showing.shows(), "asked again");
        let mut showing = Showing::default();
        showing.loaded();
        assert!(!showing.shows(), "loaded, and not asked");
        showing.want(false);
        assert!(!showing.shows(), "loaded, and asked to hide");
    }

    /// A window is drawn out of sight once, before its first show: where its
    /// webview draws while covered, its document has loaded and the state
    /// wants it hidden — never before its document loaded, never where the
    /// state wants it shown, never where its webview would not draw it, and
    /// never again once it was shown or drawn out of sight.
    #[test]
    fn a_window_kept_hidden_is_drawn_out_of_sight_once_before_its_first_show() {
        let mut showing = Showing::default();
        assert!(!draws_unseen(showing, true), "its document not loaded");
        showing.loaded();
        assert!(draws_unseen(showing, true), "loaded, hidden, never drawn");
        assert!(
            !draws_unseen(showing, false),
            "a webview that would not draw it"
        );
        showing.want(true);
        assert!(!draws_unseen(showing, true), "wanted shown");
        showing.want(false);
        showing.drawn();
        assert!(!draws_unseen(showing, true), "drawn once already");
        let mut shown_first = Showing::default();
        shown_first.want(true);
        shown_first.loaded();
        shown_first.drawn();
        shown_first.want(false);
        assert!(!draws_unseen(shown_first, true), "shown once, then hidden");
    }

    /// A window's page is asked what it shows once its document loaded and
    /// never while its window is drawn out of sight, so a window is said
    /// hidden and ready only once it was put away; and a window
    /// whose page never says it drew is put away at a bound past the latest
    /// first frame the hosted macOS runner drew out of sight, 752 ms.
    #[test]
    fn a_window_drawn_out_of_sight_is_said_ready_only_once_put_away() {
        assert!(
            asks_its_witness(true, false),
            "loaded, not drawn out of sight"
        );
        assert!(!asks_its_witness(true, true), "drawn out of sight still");
        assert!(!asks_its_witness(false, false), "its document not loaded");
        assert!(!asks_its_witness(false, true), "neither");
        assert!(
            OUT_OF_SIGHT_FOR >= 2 * core::time::Duration::from_millis(752),
            "{OUT_OF_SIGHT_FOR:?}"
        );
    }

    /// A window drawn out of sight is put away at its page's word that it
    /// drew only where `WebKit` was asked nothing then; where it was asked to
    /// repaint the page, the window waits for it to say it did.
    #[test]
    fn a_window_drawn_out_of_sight_waits_for_the_repaint_it_asked_for() {
        assert!(
            !away_at_its_word(true),
            "put away at its page's word alone, its repaint asked for"
        );
        assert!(away_at_its_word(false), "a `WebKit` asked nothing");
    }

    /// The loop is woken by what is due at the latest: a wait for an event
    /// waits until then, a wait until a later moment waits until the sooner,
    /// and a loop that ends ends; with nothing due, the loop does as it was
    /// going to.
    #[test]
    fn the_loop_is_woken_by_what_is_due_at_the_latest() {
        use tao::event_loop::ControlFlow;
        let now = std::time::Instant::now();
        let (sooner, later) = (
            now + core::time::Duration::from_millis(10),
            now + core::time::Duration::from_millis(20),
        );
        assert_eq!(
            woken_by(ControlFlow::Wait, Some(sooner)),
            ControlFlow::WaitUntil(sooner)
        );
        assert_eq!(
            woken_by(ControlFlow::WaitUntil(later), Some(sooner)),
            ControlFlow::WaitUntil(sooner)
        );
        assert_eq!(
            woken_by(ControlFlow::WaitUntil(sooner), Some(later)),
            ControlFlow::WaitUntil(sooner)
        );
        assert_eq!(woken_by(ControlFlow::Exit, Some(sooner)), ControlFlow::Exit);
        assert_eq!(woken_by(ControlFlow::Wait, None), ControlFlow::Wait);
        assert_eq!(
            woken_by(ControlFlow::WaitUntil(later), None),
            ControlFlow::WaitUntil(later)
        );
    }

    /// The thread that wakes the loop is told each moment the loop waits
    /// until once: a first one, and one sooner than the one told, at once;
    /// one no sooner, while the one told has not come, never — the turn
    /// woken then asks again — and the next once the one told has come;
    /// and nothing for a loop that waits for an event or ends.
    #[test]
    fn the_thread_that_wakes_the_loop_is_told_each_moment_once() {
        use tao::event_loop::ControlFlow;
        let now = std::time::Instant::now();
        let (past, sooner, later) = (
            now.checked_sub(core::time::Duration::from_millis(5))
                .expect("a moment before now"),
            now + core::time::Duration::from_millis(10),
            now + core::time::Duration::from_millis(20),
        );
        let told = |flow, told| super::to_tell(flow, told, now);
        assert_eq!(told(ControlFlow::WaitUntil(sooner), None), Some(sooner));
        assert_eq!(told(ControlFlow::WaitUntil(sooner), Some(sooner)), None);
        assert_eq!(told(ControlFlow::WaitUntil(later), Some(sooner)), None);
        assert_eq!(
            told(ControlFlow::WaitUntil(sooner), Some(later)),
            Some(sooner)
        );
        assert_eq!(told(ControlFlow::WaitUntil(later), Some(past)), Some(later));
        assert_eq!(told(ControlFlow::WaitUntil(later), Some(now)), Some(later));
        assert_eq!(told(ControlFlow::Wait, None), None);
        assert_eq!(told(ControlFlow::Wait, Some(past)), None);
        assert_eq!(told(ControlFlow::Exit, None), None);
    }

    /// The loop is woken at the moment it asked for, by an event of its own.
    ///
    /// **`tao`'s loop on Linux meets no moment of its own** (`super::woken_at`):
    /// a moment told is met by the thread, never before it comes, once; the
    /// last told stands for one told before it and not yet come; one already
    /// come is met at once; and the thread ends once the loop has, or once
    /// nothing can tell it a moment.
    #[test]
    fn the_loop_is_woken_at_the_moment_it_asked_for() {
        let (tell, moments) = std::sync::mpsc::channel();
        let (woke, woken) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            super::woken_at(&moments, &mut || {
                woke.send(std::time::Instant::now()).is_ok()
            });
        });
        let patience = core::time::Duration::from_secs(10);
        let quiet = core::time::Duration::from_millis(150);
        let at = std::time::Instant::now() + core::time::Duration::from_millis(40);
        tell.send(at).expect("the thread runs");
        let met = woken
            .recv_timeout(patience)
            .expect("woken at the moment told");
        assert!(met >= at, "woken {:?} before the moment", at - met);
        assert!(
            woken.recv_timeout(quiet).is_err(),
            "woken twice for one moment"
        );
        let later = std::time::Instant::now() + core::time::Duration::from_secs(3_600);
        let sooner = std::time::Instant::now() + core::time::Duration::from_millis(40);
        tell.send(later).expect("the thread runs");
        tell.send(sooner).expect("the thread runs");
        let met = woken
            .recv_timeout(patience)
            .expect("woken at the last moment told");
        assert!(met >= sooner);
        assert!(woken.recv_timeout(quiet).is_err(), "woken twice");
        let come = std::time::Instant::now();
        tell.send(come).expect("the thread runs");
        woken
            .recv_timeout(patience)
            .expect("woken at once for a moment come");
        drop(tell);
        thread
            .join()
            .expect("the thread ends once nothing tells it");
        let (tell, moments) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || super::woken_at(&moments, &mut || false));
        tell.send(std::time::Instant::now())
            .expect("the thread runs");
        thread.join().expect("the thread ends once the loop has");
    }

    /// What lets a command the window runs go on alone is the read that draws
    /// a held call's question and the answer to one, and nothing else: every
    /// other ask — a note, a command, a close, a surface read, the registry,
    /// an attach — waits for the command before it, so the person's acts keep
    /// their order.
    #[test]
    pub(crate) fn only_a_held_calls_read_and_its_answer_let_a_command_run_on_alone() {
        let locale = nc_catalog::Locale::En;
        for ask in [
            Ask::Held(7),
            Ask::Settle {
                pending: 7,
                confirmed: true,
            },
            Ask::Settle {
                pending: 7,
                confirmed: false,
            },
        ] {
            assert!(super::lets_run_aside(&ask), "{ask:?}");
        }
        let note = nc_ipc::Note::new(Value::object([(
            "draft",
            Value::object([("text", Value::text("a"))]),
        )]))
        .expect("a note");
        for ask in [
            Ask::bare("kernel.undo", locale),
            Ask::bare("settings.mcp.set", locale),
            Ask::Note(note),
            Ask::Close(1),
            Ask::Surface("surface-1".to_owned()),
            Ask::Registry,
            Ask::Attach,
            Ask::Renew,
        ] {
            assert!(!super::lets_run_aside(&ask), "{ask:?}");
        }
    }

    /// An answer to a held call is no command: it dispatches nothing, as an
    /// attach does, while reading the call is `confirmations.read` naming its
    /// serial; the page's word for an answer is read only as `answer`, a
    /// serial and one of the two answers, and the alert line's control only
    /// by the word of an offer; and what is shown before an undo is read by
    /// a command the catalog declares a read.
    #[test]
    pub(crate) fn an_answer_to_a_held_call_is_no_command() {
        for ask in [
            Ask::Settle {
                pending: 7,
                confirmed: true,
            },
            Ask::Settle {
                pending: 7,
                confirmed: false,
            },
            Ask::Attach,
            Ask::Renew,
        ] {
            assert_eq!((ask.command(), ask.arguments()), (None, None), "{ask:?}");
        }
        let read = Ask::Held(7);
        assert_eq!(read.command(), Some("confirmations.read"));
        assert_eq!(
            read.arguments(),
            Some(Value::object([("serial", Value::Integer(7))]))
        );
        assert_eq!(said("answer 7 confirm"), Some(Said::Answer(7, true)));
        assert_eq!(said("answer 7 decline"), Some(Said::Answer(7, false)));
        for other in [
            "answer 7",
            "answer 7 yes",
            "answer -7 confirm",
            "answer x confirm",
            "answer 7 confirm now",
            "action confirm",
            "action settle",
            "confirm 7",
        ] {
            assert_eq!(said(other), None, "{other}");
        }
        assert_eq!(
            said("action restore"),
            Some(Said::Offer(nc_ipc::alert::Offer::RestoreNow))
        );
        assert_eq!(
            said("action start"),
            Some(Said::Offer(nc_ipc::alert::Offer::Start))
        );
        for (command, shown) in super::SHOWN_BEFORE {
            assert_eq!(command, "kernel.undo");
            let declared = nc_catalog::command(shown).expect("declared");
            assert_eq!((declared.action, declared.mutating), ("Read", false));
            assert!(nc_catalog::command(command).is_some(), "{command}");
        }
        assert_eq!(
            super::shown_before("kernel.undo").as_deref(),
            Some("kernel.history")
        );
        for other in ["kernel.redo", "kernel.history", "page.help", ""] {
            assert_eq!(super::shown_before(other), None, "{other}");
        }
        assert!(nc_catalog::command(super::HELD_READ).is_some());
    }

    /// A call held while the window is hidden shows it as the state shows a
    /// window: `window.show` naming this window, a change of the interface's
    /// state that is no step, dispatched as the person, its refusal said on
    /// the info line in the window's locale — no flag of the window's own.
    #[test]
    pub(crate) fn a_held_call_shows_the_window_as_the_state_shows_it() {
        let asked = super::show_asks(3, nc_catalog::Locale::PtBR);
        assert_eq!(
            asked,
            Ask::Dispatch {
                command: "window.show".to_owned(),
                arguments: Value::object([("window", Value::Integer(3))]),
                clear: false,
                locale: nc_catalog::Locale::PtBR,
            }
        );
        let declared = nc_catalog::command("window.show").expect("declared");
        assert!(!declared.mutating, "a window shown is no step");
    }

    /// The loop ends for a window that retired, wakes for its alert line
    /// while the daemon is lost, and waits otherwise.
    #[test]
    pub(crate) fn the_loop_ends_for_a_window_that_retired_and_wakes_for_its_alert_line() {
        use crate::client::Standing;
        use tao::event_loop::ControlFlow;
        for lost in [false, true] {
            assert_eq!(
                super::flow_of(Standing::Retired, lost, false),
                ControlFlow::Exit
            );
        }
        for standing in [Standing::Plain, Standing::Attached] {
            assert_eq!(super::flow_of(standing, false, false), ControlFlow::Wait);
            assert!(
                matches!(
                    super::flow_of(standing, true, false),
                    ControlFlow::WaitUntil(at)
                        if at > std::time::Instant::now()
                            && at <= std::time::Instant::now() + super::LOOKS_EVERY
                ),
                "{standing:?}"
            );
        }
    }

    /// Closing the window is `window.close`, naming it; a control's action
    /// is its command, with no argument; and a note dispatches nothing.
    #[test]
    pub(crate) fn a_close_is_window_close_naming_the_window() {
        let close = Ask::Close(3);
        assert_eq!(close.command(), Some("window.close"));
        assert_eq!(
            close.arguments(),
            Some(Value::object([("window", Value::Integer(3))]))
        );
        for action in Action::ALL {
            for locale in nc_catalog::Locale::ALL.iter().copied() {
                assert_eq!(
                    super::action_asks(action, locale),
                    Ask::Dispatch {
                        command: action.command().to_owned(),
                        arguments: Value::object(Vec::<(&str, Value)>::new()),
                        clear: false,
                        locale,
                    },
                    "a control's refusal is said on the info line, in the window's locale"
                );
            }
        }
        let note = nc_ipc::Note::new(Value::object([(
            "draft",
            Value::object([("text", Value::text("a"))]),
        )]))
        .expect("a note");
        let note = Ask::Note(note);
        assert_eq!((note.command(), note.arguments()), (None, None));
    }

    /// What a person does in a flow of small tasks is read in one shape: a
    /// flow's name, then `draft` or `finish` and each control of its place by
    /// its name and its text as `encodeURIComponent` writes them, or `go` and
    /// a task's number — a control of the other place's, named twice, a name
    /// that is none or a text that is no `encodeURIComponent`'s, a draft past
    /// `shell_flow_bytes`, and any other act or count of words read as
    /// nothing.
    #[test]
    fn what_a_person_does_in_a_flow_is_read_in_one_shape() {
        use crate::mirror::Place;
        use crate::pages::{Flowed, Word};
        let flowed = |place: Place, act: Flowed| Some(Said::Page(Word::Flow { place, act }));
        let one = |name: &str, text: &str| vec![(name.to_owned(), text.to_owned())];
        assert_eq!(
            said("flow noctua-w-flow draft w-label=Ana%20%3C1%3E"),
            flowed(Place::Workspace, Flowed::Draft(one("label", "Ana <1>")))
        );
        assert_eq!(
            said("flow noctua-d-flow finish d-budget=12"),
            flowed(Place::Drawer, Flowed::Finish(one("budget", "12")))
        );
        assert_eq!(
            said("flow noctua-w-flow draft"),
            flowed(Place::Workspace, Flowed::Draft(Vec::new()))
        );
        assert_eq!(
            said("flow noctua-w-flow go 2"),
            flowed(Place::Workspace, Flowed::Go(2))
        );
        let long = "a".repeat(usize::try_from(nc_catalog::KERNEL.shell_flow_bytes).expect("small"));
        for refused in [
            "flow noctua-x-flow draft w-label=a".to_owned(),
            "flow commands draft w-label=a".to_owned(),
            "flow noctua-w-flow draft d-label=a".to_owned(),
            "flow noctua-w-flow draft w-label=a w-label=b".to_owned(),
            "flow noctua-w-flow draft w-la%20bel=a".to_owned(),
            "flow noctua-w-flow draft w-label=%zz".to_owned(),
            "flow noctua-w-flow draft w-label".to_owned(),
            format!("flow noctua-w-flow draft w-label={long}"),
            "flow noctua-w-flow go".to_owned(),
            "flow noctua-w-flow go 2 3".to_owned(),
            "flow noctua-w-flow go two".to_owned(),
            "flow noctua-w-flow submit w-label=a".to_owned(),
        ] {
            assert_eq!(said(&refused), None, "{refused}");
        }
    }

    /// The webview's channel is read for the closed set of messages, each
    /// written one way, and nothing else is one.
    #[test]
    pub(crate) fn only_the_closed_set_is_read_from_the_webview() {
        assert_eq!(said(crate::page::LOADED), Some(Said::Loaded));
        assert_eq!(said(crate::page::DREW), Some(Said::Drew));

        assert_eq!(
            said("first-frame 1 2 3 255"),
            Some(Said::FirstFrame([1, 2, 3, 255]))
        );
        assert_eq!(said("settled 0 0 0 0"), Some(Said::Settled([0, 0, 0, 0])));
        assert_eq!(said("viewport 320 240"), Some(Said::Viewport(320, 240)));
        assert_eq!(said("scale 1042"), Some(Said::Scale(1042)));
        assert_eq!(said("scale 0"), Some(Said::Scale(0)));
        assert_eq!(said("scroll 7 0"), Some(Said::Scroll(7, 0)));
        for action in Action::ALL {
            assert_eq!(
                said(&format!("action {}", action.command())),
                Some(Said::Action(action))
            );
        }
        for control in crate::drawer::Control::ALL {
            assert_eq!(
                said(&format!("action {}", control.word())),
                Some(Said::Control(control))
            );
        }
        for (message, text) in [
            ("draft ", ""),
            ("draft a", "a"),
            ("draft  two  spaces ", " two  spaces "),
            ("draft line\nbreak", "line\nbreak"),
            ("draft action sidebar.show", "action sidebar.show"),
            ("draft loaded", "loaded"),
        ] {
            assert_eq!(
                said(message),
                Some(Said::Draft(text.to_owned())),
                "{message:?}"
            );
        }
        for other in [
            "",
            "Loaded",
            "loaded ",
            " loaded",
            "ready",
            "loaded\n",
            "loaded loaded",
            "Drew",
            "drew ",
            " drew",
            "drew 1",
            "drew\n",
            "drawn",
            "first-frame 1 2 3",
            "first-frame 1 2 3 4 5",
            "first-frame 1 2 3 256",
            "first-frame 1 2 3 -1",
            "first-frame 1 2 3 +4",
            "first-frame  1 2 3 4",
            "first-frame 1 2 3 4 ",
            "first-frame 1.0 2 3 4",
            "settled",
            "settled 1 2 3 x",
            "viewport 320",
            "viewport 320 240 1",
            "viewport 320 -240",
            "viewport 99999999999 240",
            "viewport 0x10 240",
            "Viewport 320 240",
            "scale",
            "scale 1.042",
            "scale 1042 1",
            "scale -1",
            "Scale 1000",
            "draft",
            "Draft a",
            " draft a",
            "drafta",
            "action",
            "action ",
            "action window.close",
            "action sidebar.show ",
            "action  sidebar.show",
            "action sidebar.show drawer.expand",
            "Action sidebar.show",
            "action drawer.expand ",
            "action drawer.back",
            "action page.focus",
            "Scroll 7 0",
            "scroll 7",
            "scroll 7 0 ",
            "scroll page.scroll 7",
        ] {
            assert_eq!(said(other), None, "{other:?}");
        }
    }

    /// What a person does on a settings, a help or a dev page is read in
    /// one shape each (`crate::pages`): an entry chosen in, or walked to
    /// in, a list a page draws, by the list's name; a press of a page's
    /// control by its action; and a chord a key capture recorded, by its
    /// name and the chord — none for one emptied — and nothing else is read
    /// as any of them.
    #[test]
    pub(crate) fn a_word_of_a_page_is_read_in_one_shape() {
        use crate::mirror::Place;
        use crate::pages::{Part, Press, Word};
        assert_eq!(
            said("choose noctua-w-field-mode dark"),
            Some(Said::Page(Word::Picked {
                place: Place::Workspace,
                part: Part::Field("mode".to_owned()),
                value: "dark".to_owned()
            }))
        );
        assert_eq!(
            said("choose noctua-d-categories noctua.settings"),
            Some(Said::Page(Word::Picked {
                place: Place::Drawer,
                part: Part::Categories,
                value: "noctua.settings".to_owned()
            }))
        );
        assert_eq!(
            said("active noctua-w-pages errors"),
            Some(Said::Page(Word::Walked("errors".to_owned())))
        );
        assert_eq!(
            said("action page:d:next"),
            Some(Said::Page(Word::Pressed {
                place: Place::Drawer,
                press: Press::Next
            }))
        );
        assert_eq!(
            said("capture w.leader Control+Alt+KeyK"),
            Some(Said::Page(Word::Captured {
                place: Place::Workspace,
                path: "leader".to_owned(),
                chord: "Control+Alt+KeyK".to_owned()
            }))
        );
        assert_eq!(
            said("capture d.keys.3.key"),
            Some(Said::Page(Word::Captured {
                place: Place::Drawer,
                path: "keys.3.key".to_owned(),
                chord: String::new()
            }))
        );
        assert_eq!(
            said("choose leader page.settings"),
            Some(Said::Choose(List::Menu, "page.settings".to_owned()))
        );
        for other in [
            "choose noctua-w-field-mode",
            "choose noctua-x-pages errors",
            "choose noctua-w-field-Mode dark",
            "active noctua-w-pages ",
            "action page:w:toggle:",
            "action page:w:open:nowhere",
            "capture",
            "capture x.leader KeyK",
            "capture w.leader Control Alt",
            "capture w.leader Control+Alt+KeyK ",
            "Capture w.leader KeyK",
        ] {
            assert_eq!(said(other), None, "{other:?}");
        }
    }

    /// A language left to the system is the environment's, read as the CLI
    /// reads it — the first of `LC_ALL`, `LC_MESSAGES` and `LANG` set and not
    /// empty, Brazilian Portuguese where it opens with `pt` — so the window and
    /// the CLI never speak two languages in one environment; and a mode is the
    /// appearance setting's.
    #[test]
    pub(crate) fn the_systems_language_is_the_environments_as_the_cli_reads_it() {
        for set in [
            &[][..],
            &[("LANG", "pt_BR.UTF-8")],
            &[("LANG", "pt_PT")],
            &[("LANG", "en_GB.UTF-8")],
            &[("LC_ALL", ""), ("LANG", "pt_BR.UTF-8")],
            &[("LC_ALL", "en_US.UTF-8"), ("LANG", "pt_BR.UTF-8")],
            &[("LC_MESSAGES", "pt_BR"), ("LANG", "en_US")],
            &[("LC_ALL", "C"), ("LC_MESSAGES", "pt_BR")],
        ] {
            let variable = |name: &str| {
                set.iter()
                    .find(|(named, _)| *named == name)
                    .map(|(_, value)| (*value).to_owned())
            };
            assert_eq!(
                super::locale_of(&variable),
                nc_cli::render::Env::of(variable).locale(),
                "{set:?}"
            );
        }
        assert_eq!(
            super::locale_of(&|name| (name == "LANG").then(|| "pt_BR.UTF-8".to_owned())),
            nc_catalog::Locale::PtBR
        );
        for (appearance, mode) in [
            (crate::mirror::Appearance::System, super::Mode::System),
            (crate::mirror::Appearance::Light, super::Mode::Light),
            (crate::mirror::Appearance::Dark, super::Mode::Dark),
        ] {
            assert_eq!(super::mode_of(appearance), mode);
        }
    }

    /// A Leader that changed is asked of the system before the one held is
    /// let go, the registration then the new one, and what asking said
    /// handed back; one that did not is asked nothing (§12.15).
    #[test]
    pub(crate) fn a_changed_leader_is_asked_for_before_the_old_one_is_let_go() {
        use std::cell::RefCell;
        use std::rc::Rc;
        /// A registration that says when it is let go.
        struct Noted(Rc<RefCell<Vec<String>>>, &'static str);
        /// Says it was let go, by its name.
        impl Drop for Noted {
            /// Writes down that it was let go.
            fn drop(&mut self) {
                self.0.borrow_mut().push(format!("let go {}", self.1));
            }
        }
        let leader = |chord: &str| {
            nc_schema::keys::Leader::of(nc_schema::keys::Chord::parse(chord).expect("a chord"))
                .expect("a Leader")
        };
        let said = Rc::new(RefCell::new(Vec::new()));
        let mut held = Some(Noted(Rc::clone(&said), "old"));
        let asked = super::rebind(
            &mut held,
            (leader("Control+Alt+Space"), leader("Control+Alt+KeyK")),
            || {
                said.borrow_mut().push("asked new".to_owned());
                (
                    Some(Noted(Rc::clone(&said), "new")),
                    Some("unheard".to_owned()),
                )
            },
        );
        assert_eq!(asked, Some(Some("unheard".to_owned())));
        assert_eq!(*said.borrow(), ["asked new", "let go old"]);
        assert_eq!(held.as_ref().map(|noted| noted.1), Some("new"));
        let same = super::rebind(
            &mut held,
            (leader("Control+Alt+KeyK"), leader("Control+Alt+KeyK")),
            || {
                said.borrow_mut().push("asked again".to_owned());
                (None, None)
            },
        );
        assert_eq!(same, None);
        assert_eq!(*said.borrow(), ["asked new", "let go old"]);
    }

    /// A window that retired gives the Leader's chord back before it announces where it runs.
    ///
    /// One whose chord was given back already, as the loop gives it back on
    /// hearing the window retired, announces all the same.
    #[test]
    fn a_window_that_retired_gives_the_chord_back_before_it_announces_where_it_runs() {
        use std::cell::RefCell;
        use std::rc::Rc;
        /// A registration that says when it is given back.
        struct Noted(Rc<RefCell<Vec<&'static str>>>);
        /// Says it was given back.
        impl Drop for Noted {
            /// Writes down that it was given back.
            fn drop(&mut self) {
                self.0.borrow_mut().push("given back");
            }
        }
        let said = Rc::new(RefCell::new(Vec::new()));
        let mut held = Some(Noted(Rc::clone(&said)));
        super::given_back_then(&mut held, || said.borrow_mut().push("announced"));
        assert!(held.is_none(), "the chord is held no longer");
        assert_eq!(*said.borrow(), ["given back", "announced"]);
        super::given_back_then(&mut held, || said.borrow_mut().push("announced again"));
        assert_eq!(
            *said.borrow(),
            ["given back", "announced", "announced again"]
        );
    }

    /// What the asking thread tells a test's stand-in for the loop: the
    /// channel that stand-in reads.
    impl super::Tells for std::sync::mpsc::Sender<super::Arrived> {
        /// Sends `arrived` to the stand-in, which a stand-in that has ended
        /// does not read.
        fn tell(&self, arrived: super::Arrived) {
            let _ = self.send(arrived);
        }
    }

    /// The refusal a daemon answers with `code`.
    fn refused(code: nc_catalog::ErrorCode) -> nc_ipc::Answer {
        nc_ipc::Answer::Refused(nc_ipc::Refusal {
            code,
            kind: nc_ipc::RefusalKind::Denied,
            sentence: "refused".to_owned(),
        })
    }

    /// A daemon of `installed`'s install whose own desktop attaches by
    /// proving `desktop`, served on a thread of its own until `stop` is sent,
    /// each connection on a task of its own; `holds` is sent each time it
    /// holds `held`.
    ///
    /// **It holds a call as `apps/daemon/src/server.rs` does**: any other
    /// attach is refused, and its connection closed, as another daemon's
    /// secret is; `held`, a command that cannot be undone, is held for the
    /// person's confirmation while a connection is attached — answered once
    /// that connection confirms within `wait`, refused as not confirmed in
    /// time once that lapsed — and refused at once (`NC-KERN-0006`) while
    /// none is, since nobody could answer it; every other request is
    /// answered with nothing.
    fn holding_while_its_desktop_is_attached(
        installed: &nc_ipc::testing::Scratch,
        (token, desktop): (nc_ipc::Token, nc_ipc::Secret),
        (held, wait): (&'static str, core::time::Duration),
        holds: std::sync::mpsc::Sender<()>,
        stop: tokio::sync::oneshot::Receiver<()>,
    ) -> std::thread::JoinHandle<()> {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (found, root, welcome) = (
            installed.found.clone(),
            installed.path(""),
            installed.welcome(),
        );
        let (bound, ready) = std::sync::mpsc::channel();
        let thread = std::thread::spawn(move || {
            super::runtime().expect("a runtime").block_on(async move {
                let lock =
                    nc_platform::hold(&root, "instance.lock", &found.user).expect("the lock");
                let endpoint = nc_platform::ipc::Endpoint::new(
                    &found.layout.runtime,
                    &found.layout.socket,
                    found.layout.pipe.as_str(),
                );
                let mut listener = nc_ipc::listen(&endpoint, &found.user, &lock).expect("bound");
                bound.send(()).expect("the test waits for the bind");
                let (confirmed, settled) = tokio::sync::watch::channel(false);
                let attached = Arc::new(AtomicUsize::new(0));
                let (confirmed, desktop, token, welcome) = (
                    Arc::new(confirmed),
                    Arc::new(desktop),
                    Arc::new(token),
                    Arc::new(welcome),
                );
                let mut stop = stop;
                loop {
                    let accepted = tokio::select! {
                        accepted = listener.accept() => accepted,
                        _ = &mut stop => return,
                    };
                    let Ok(accepted) = accepted else { continue };
                    let (attached, confirmed, mut settled, desktop) = (
                        Arc::clone(&attached),
                        Arc::clone(&confirmed),
                        settled.clone(),
                        Arc::clone(&desktop),
                    );
                    let (holds, token, welcome) =
                        (holds.clone(), Arc::clone(&token), Arc::clone(&welcome));
                    tokio::spawn(async move {
                        let Ok(mut served) = nc_ipc::serve(accepted.stream, &token, &welcome).await
                        else {
                            return;
                        };
                        let mut this = false;
                        while let Ok(Some(request)) = served.next().await {
                            let answer = match request {
                                nc_ipc::Request::AttachDesktop { proof }
                                    if !this && desktop.proves(&proof, served.drawn()) =>
                                {
                                    this = true;
                                    attached.fetch_add(1, Ordering::SeqCst);
                                    nc_ipc::Answer::Attached
                                }
                                nc_ipc::Request::AttachDesktop { .. } => {
                                    let refusal =
                                        refused(nc_catalog::ErrorCode::DaemonAttachRefused);
                                    let _ = served.answer(&refusal).await;
                                    break;
                                }
                                nc_ipc::Request::Confirm { .. } if this => {
                                    confirmed.send_replace(true);
                                    nc_ipc::Answer::Settled
                                }
                                nc_ipc::Request::Dispatch { command, .. }
                                    if command == held && attached.load(Ordering::SeqCst) > 0 =>
                                {
                                    let _ = holds.send(());
                                    let came = settled.wait_for(|came| *came);
                                    match tokio::time::timeout(wait, came).await {
                                        Ok(Ok(_)) => nc_ipc::Answer::Result(Value::Null),
                                        _ => {
                                            refused(nc_catalog::ErrorCode::KernelNotConfirmedInTime)
                                        }
                                    }
                                }
                                nc_ipc::Request::Dispatch { command, .. } if command == held => {
                                    refused(nc_catalog::ErrorCode::KernelUnconfirmed)
                                }
                                _ => nc_ipc::Answer::Result(Value::Null),
                            };
                            if served.answer(&answer).await.is_err() {
                                break;
                            }
                        }
                        if this {
                            attached.fetch_sub(1, Ordering::SeqCst);
                        }
                    });
                }
            });
        });
        ready
            .recv_timeout(core::time::Duration::from_secs(60))
            .expect("the daemon bound its endpoint");
        thread
    }

    /// A window a command's attach retired is told so while the daemon
    /// answering holds that command for its own desktop.
    ///
    /// The window's attach is refused as the command is asked, its secret
    /// another daemon's, and the daemon holds the command, its own desktop
    /// attached, until that desktop confirms it — which the test's stand-in
    /// for it does only once the loop was told the window retired. So the
    /// window gives the Leader's chord back while the command waits for the
    /// person. Told only once the command was answered, the loop kept the
    /// chord for as long as the daemon held it.
    #[test]
    fn a_window_a_commands_attach_retired_is_told_so_while_its_daemon_holds_that_command() {
        use crate::client::Standing;
        /// The command the window runs, which the daemon holds.
        const HELD: &str = "notes.delete";
        /// The secret the daemon handed the desktop it started.
        const ITS_OWN: [u8; 32] = [7; 32];
        let installed = nc_ipc::testing::Scratch::new("retire");
        let token = nc_ipc::Token::fresh().expect("a token");
        installed.token(&token);
        let (stop, stopped) = tokio::sync::oneshot::channel();
        let (holds, held) = std::sync::mpsc::channel();
        let wait = core::time::Duration::from_secs(5);
        let daemon = holding_while_its_desktop_is_attached(
            &installed,
            (token, nc_ipc::Secret::from_bytes(ITS_OWN)),
            (HELD, wait),
            holds,
            stopped,
        );
        let runtime = super::runtime().expect("a runtime");
        let mut desktop = runtime.block_on(async {
            let mut desktop = nc_ipc::client::connect(&installed.found)
                .await
                .expect("the daemon answers");
            desktop
                .attach(&nc_ipc::Secret::from_bytes(ITS_OWN))
                .await
                .expect("the desktop it started attaches");
            desktop
        });
        let (told, heard) = std::sync::mpsc::channel::<super::Arrived>();
        let (asks, asked) = tokio::sync::mpsc::unbounded_channel();
        let (secrets, handed) = std::sync::mpsc::channel();
        secrets
            .send(nc_ipc::Secret::from_bytes([9; 32]))
            .expect("the asking thread takes the secret");
        asks.send(Ask::bare(HELD, nc_catalog::Locale::En))
            .expect("the asking thread takes the command");
        let found = installed.found.clone();
        let asking = std::thread::spawn(move || {
            let runtime = super::runtime_that_keeps_alive().expect("a runtime");
            runtime.block_on(super::asks_in_turn(found, &told, asked, &handed));
        });
        let mut order = Vec::new();
        let refused = loop {
            match heard
                .recv_timeout(wait * 6)
                .expect("the asking thread tells the loop what came")
            {
                super::Arrived::Standing(Standing::Retired) => {
                    order.push("retired");
                    held.recv_timeout(wait * 6)
                        .expect("the daemon holds the command for its desktop");
                    runtime
                        .block_on(desktop.settle(1, true))
                        .expect("its desktop confirms the command");
                }
                super::Arrived::Ran { command, refused } => {
                    order.push("ran");
                    assert_eq!(command, HELD);
                    break refused;
                }
                _ => {}
            }
        };
        assert_eq!(
            order,
            ["retired", "ran"],
            "the loop is told the window retired while the command it ran is held"
        );
        assert_eq!(
            refused, None,
            "the command held is answered as its desktop confirmed it"
        );
        drop(asks);
        asking.join().expect("the asking thread ends with the loop");
        drop(desktop);
        let _ = stop.send(());
        daemon.join().expect("the daemon ends");
    }

    /// The loop wakes for a followed page as it wakes for the alert line:
    /// at the next read of it, while no daemon is lost.
    #[test]
    fn the_loop_wakes_for_a_followed_page() {
        use crate::client::Standing;
        use tao::event_loop::ControlFlow;
        assert!(matches!(
            super::flow_of(Standing::Plain, false, true),
            ControlFlow::WaitUntil(_)
        ));
        assert_eq!(
            super::flow_of(Standing::Plain, false, false),
            ControlFlow::Wait
        );
        assert_eq!(
            super::flow_of(Standing::Retired, false, true),
            ControlFlow::Exit
        );
    }

    /// What a probe's exercise found is read as its ten bits, in their
    /// order, each `1` or `0`, and nothing else is.
    #[test]
    fn an_exercise_is_read_as_its_ten_bits() {
        assert_eq!(
            said("exercised 1 0 1 0 1 0 1 0 1 0"),
            Some(Said::Exercised([
                true, false, true, false, true, false, true, false, true, false
            ]))
        );
        assert_eq!(
            said("exercised 0 1 0 1 0 1 0 1 0 1"),
            Some(Said::Exercised([
                false, true, false, true, false, true, false, true, false, true
            ]))
        );
        for other in [
            "exercised",
            "exercised 1 1",
            "exercised 1 1 1",
            "exercised 1 1 1 1",
            "exercised 1 1 1 1 1",
            "exercised 1 1 1 1 1 1",
            "exercised 1 1 1 1 1 1 1",
            "exercised 1 1 1 1 1 1 1 1",
            "exercised 1 1 1 1 1 1 1 1 1",
            "exercised 1 1 1 1 1 1 1 1 1 1 1",
            "exercised 1 1 2 1 1 1 1 1 1 1",
            "exercised true 1 1 1 1 1 1 1 1 1",
            "exercised 1  1 1 1 1 1 1 1 1 1",
        ] {
            assert_eq!(said(other), None, "{other:?}");
        }
    }

    /// What the system's own pointer is over is read as a target of the
    /// shape `shell.hover` takes, or as nothing, and what a page says it shows
    /// in its one shape — every word of the closed set it is, the parts in
    /// their order, each control of a surface by a hook the window writes and
    /// its middle, no more of them than a tree holds nodes, each seat's state
    /// a number, a state and a target, and no more of them than the seats the
    /// kernel allows can be in.
    #[test]
    #[expect(
        clippy::too_many_lines,
        reason = "one table of the shapes a witness is read in and refused in, each a row"
    )]
    pub(crate) fn the_pointer_and_the_witness_are_read_in_one_shape() {
        // What the benchmark's half of the page says is read by its own
        // reader, and nothing it refuses is read as anything else.
        assert_eq!(
            said("framed 1 0"),
            Some(Said::Bench(crate::bench::Heard::Framed {
                prompt: true,
                focused: false
            }))
        );
        assert_eq!(
            said("step filter 9000 4000"),
            Some(Said::Bench(crate::bench::Heard::Step(
                crate::bench::Step::Filter,
                Some(crate::bench::Took {
                    whole: 9000,
                    frame: 4000
                })
            )))
        );
        assert_eq!(
            said("stepped key"),
            Some(Said::Bench(crate::bench::Heard::Stepped(
                crate::bench::Step::Key
            )))
        );
        for refused in ["framed", "step key 1.5 1", "step key 9000", "stepped"] {
            assert_eq!(said(refused), None, "{refused}");
        }
        assert_eq!(said("hover"), Some(Said::Hover(None)));
        assert_eq!(
            said("hover info.expand"),
            Some(Said::Hover(Some("info.expand".to_owned())))
        );
        assert_eq!(said("hover 4"), Some(Said::Hover(Some("4".to_owned()))));
        let seen = said(
            "seen 320 240 1 0 0 1 question footer,drawer,sidebar 7!@12,34 \
             surface-2#/children/1@40,50;surface-2#/@3,4 pt-BR/dark w:read:refused,d:text:commands \
             noctua-w-field-mode=dark*@10,20;page:w:next@3,4;capture=w.keys.0.key@5,6 \
             4@120,5@0 menu:page.settings=42b;capture:w.keys.0.key=41.6c.74+53;warned:page=2;labels:page=us \
             2:hover:info.expand 2:focus:prompt 12:drag:a:b 3:option:page.help",
        );
        assert_eq!(
            seen,
            Some(Said::Seen(Witnessed {
                page: (320, 240),
                fits: true,
                lines: false,
                reachable: false,
                styled: true,
                keyboard: "question".to_owned(),
                shows: vec![
                    "footer".to_owned(),
                    "drawer".to_owned(),
                    "sidebar".to_owned()
                ],
                asked: Some((7, (12, 34))),
                marked: true,
                pressable: vec![
                    ("surface-2#/children/1".to_owned(), (40, 50)),
                    ("surface-2#/".to_owned(), (3, 4)),
                ],
                root: "pt-BR/dark".to_owned(),
                paged: vec!["w:read:refused".to_owned(), "d:text:commands".to_owned()],
                pageable: vec![
                    ("noctua-w-field-mode=dark*".to_owned(), (10, 20)),
                    ("page:w:next".to_owned(), (3, 4)),
                    ("capture=w.keys.0.key".to_owned(), (5, 6)),
                ],
                scrolled: vec![(4, 120), (5, 0)],
                labelled: vec![
                    "menu:page.settings=42b".to_owned(),
                    "capture:w.keys.0.key=41.6c.74+53".to_owned(),
                    "warned:page=2".to_owned(),
                    "labels:page=us".to_owned(),
                ],
                seats: vec![
                    "2:hover:info.expand".to_owned(),
                    "2:focus:prompt".to_owned(),
                    "12:drag:a:b".to_owned(),
                    "3:option:page.help".to_owned(),
                ],
            }))
        );
        for refused in [
            "menu:page.settings=42B",
            "menu:page.settings=Ы",
            "other:page=1",
            "menu:=42b",
            "menu:page settings=42b",
            "menu:page.settings",
            "labels:page=gb",
            "warned:page=two",
        ] {
            assert_eq!(
                said(&format!(
                    "seen 800 600 0 1 1 0 - - - - en/light - - - {refused}"
                )),
                None,
                "{refused}"
            );
        }
        assert_eq!(
            said("seen 800 600 0 1 1 0 - - - - en/light - - - -"),
            Some(Said::Seen(Witnessed {
                page: (800, 600),
                fits: false,
                lines: true,
                reachable: true,
                styled: false,
                keyboard: "-".to_owned(),
                shows: Vec::new(),
                asked: None,
                marked: false,
                pressable: Vec::new(),
                root: "en/light".to_owned(),
                paged: Vec::new(),
                pageable: Vec::new(),
                scrolled: Vec::new(),
                labelled: Vec::new(),
                seats: Vec::new(),
            }))
        );
        let most = usize::try_from(nc_catalog::KERNEL.shell_seats_max).expect("small") * 5;
        let seats = |count: usize| vec!["2:hover:x"; count].join(" ");
        assert!(
            said(&format!(
                "seen 1 1 1 1 1 1 - footer - - en/light - - - - {}",
                seats(most)
            ))
            .is_some()
        );

        for other in [
            "hover ".to_owned(),
            "hover a b".to_owned(),
            "hover a#b".to_owned(),
            format!("hover {}", "a".repeat(65)),
            "Hover a".to_owned(),
            "seen".to_owned(),
            "seen 320 240 1 1 1 1 prompt".to_owned(),
            "seen 320 240 1 1 1 prompt footer".to_owned(),
            "seen 320 240 1 2 1 1 prompt footer - -".to_owned(),
            "seen 320 240 1 1 1 2 prompt footer - -".to_owned(),
            "seen 320 240 1 1 1 1 window footer - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt drawer,footer - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer,footer - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer,page - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt  - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 12 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 12,34 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 7@12 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 7@12,34,56 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer x@12,34 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 7@a,b -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer -@-,- -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 7@12,34@1 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer 7!!@12,34 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer !7@12,34 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - - - 2:press:x".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - - - two:hover:x".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - - - 2:hover".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - - - 2:hover:a,b".to_owned(),
            "seen -1 240 1 1 1 1 prompt footer - - en/light - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - fr/light - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/system - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light x:read - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light w:a,w:b,w:c - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light w:a b@1 - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light w:a b<@1,2 - -".to_owned(),
            // **A box that scrolls a page** is a page's identifier and a
            // whole number of pixels, and there are no more of them than a
            // window draws.
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - x@1 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 0@1 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 4@-1 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 4@ -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 4@1@2 -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 4@1, -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - - en/light - - 1@1,2@1,3@1,4@1,5@1 -".to_owned(),
            format!(
                "seen 1 1 1 1 1 1 - footer - - en/light - - - - {}",
                seats(most + 1)
            ),
        ] {
            assert_eq!(said(&other), None, "{other:?}");
        }
    }

    /// A control a box scrolled out of view is read.
    ///
    /// Its middle is written below zero where it is left of the page's corner
    /// or above it — a list walked down, its first options above the page's
    /// top, or a surface taller than its area — so the line a test reads
    /// stays whole; and a middle in any other shape is refused as before. A
    /// page beside it says how far the column it draws an entry whole in is
    /// scrolled and can be, which is read as written.
    #[test]
    fn a_control_scrolled_out_of_view_is_read_with_its_middle_below_zero() {
        let seen = said(
            "seen 800 600 1 1 1 1 workspace footer,workspace 3@-5,-6 surface-1#/@-7,8 en/light \
             w:registries:960:limits/0:1:0:33 \
             noctua-w-registries=capabilities/0@312,-1180;noctua-w-registries=limits/0@312,433 - -",
        );
        let Some(Said::Seen(seen)) = seen else {
            panic!("a witness with controls out of view was not read: {seen:?}");
        };
        assert_eq!(seen.asked, Some((3, (-5, -6))));
        assert_eq!(seen.pressable, [("surface-1#/".to_owned(), (-7, 8))]);
        assert_eq!(seen.paged, ["w:registries:960:limits/0:1:0:33"]);
        assert_eq!(
            seen.pageable,
            [
                (
                    "noctua-w-registries=capabilities/0".to_owned(),
                    (312, -1180)
                ),
                ("noctua-w-registries=limits/0".to_owned(), (312, 433)),
            ]
        );
        for other in [
            "--1,2",
            "-,2",
            "1,-",
            "+1,2",
            "1,-12345678901",
            "1,2-",
            "1,- 2",
        ] {
            let line = format!(
                "seen 800 600 1 1 1 1 - footer - - en/light w:help:- page:w:back@{other} -"
            );
            assert_eq!(said(&line), None, "{line}");
        }
        assert_eq!(
            super::signed("-2147483648"),
            None,
            "past what a middle holds"
        );
        assert_eq!(super::signed("-2147483647"), Some(-2_147_483_647));
        assert_eq!(super::signed("-0"), Some(0));
    }

    /// A witness reads every control a list of the catalog's draws.
    ///
    /// The help list, the dev list, the settings list and the registries page
    /// — which lists at most `crate::pages::LISTED_MAX` entries, however many
    /// the catalog writes — each draws no more controls than the witness
    /// reads, in either locale, so a catalog that outgrows the bound fails
    /// here, naming the page, rather than leave a suite waiting for a line
    /// the window could not print.
    #[test]
    fn a_witness_reads_every_control_a_list_of_the_catalogs_draws() {
        let commands = crate::commands::Commands::from_catalog();
        for (kind, topic) in [
            (crate::mirror::Kind::Help, None),
            (crate::mirror::Kind::Dev, None),
            (crate::mirror::Kind::Settings, None),
            (crate::mirror::Kind::Dev, Some(crate::pages::REGISTRIES)),
        ] {
            let page = crate::mirror::Page {
                id: 1,
                kind,
                topic: topic.map(str::to_owned),
                trail: Vec::new(),
                scroll: 0,
                flow: None,
            };
            let topic = crate::pages::topic_of(&page, &commands).expect("a list");
            for locale in nc_catalog::Locale::ALL.iter().copied() {
                let markup = crate::pages::markup(&crate::pages::view(
                    (&page, &topic),
                    crate::mirror::Place::Workspace,
                    &commands,
                    (None, None),
                    ("", None),
                    locale,
                ));
                let controls = markup.matches("role=\"option\"").count()
                    + markup.matches("data-nd-action=\"page:").count();
                assert!(
                    controls > 0 && controls <= super::PAGEABLE_MAX,
                    "the {kind:?} list on {topic:?} draws {controls} control(s) in {locale:?}, and \
                     a witness reads at most {}: list fewer at once, or raise the bound",
                    super::PAGEABLE_MAX
                );
            }
        }
    }

    /// The controls of the surfaces a witness says the page draws are read
    /// each by a hook the window writes and its middle, joined by `;`, no
    /// more of them than a tree holds nodes, and nothing else is one.
    #[test]
    fn the_controls_of_a_surface_are_read_in_the_witness_by_their_hook() {
        let nodes = usize::try_from(nc_catalog::KERNEL.ui_tree_nodes).expect("small");
        let pressable = |count: usize| vec!["surface-1#/@1,1"; count].join(";");
        let seen = said(&format!(
            "seen 1 1 1 1 1 1 - footer - {} en/light - - - -",
            pressable(nodes)
        ));
        assert!(
            matches!(&seen, Some(Said::Seen(seen)) if seen.pressable.len() == nodes),
            "{seen:?}"
        );
        for other in [
            "seen 320 240 1 1 1 1 prompt footer - sidebar.show@1,2 en/light - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - surface-1#/children@1,2 en/light - - - -"
                .to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - surface-1#/@1 en/light - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - surface-1#/@1,2; en/light - - - -".to_owned(),
            "seen 320 240 1 1 1 1 prompt footer - surface-1#/ en/light - - - -".to_owned(),
            format!(
                "seen 1 1 1 1 1 1 - footer - {} en/light - - - -",
                pressable(nodes + 1)
            ),
        ] {
            assert_eq!(said(&other), None, "{other:?}");
        }
    }

    /// What a test's install prints of its window is one line of `name=value`
    /// words, a list joined by commas and none written `-`.
    #[test]
    fn a_witnessed_line_names_each_part() {
        let seen = Witnessed {
            page: (320, 240),
            fits: true,
            lines: true,
            reachable: true,
            styled: false,
            keyboard: "prompt".to_owned(),
            shows: vec!["footer".to_owned(), "drawer".to_owned()],
            asked: Some((9, (440, 253))),
            marked: true,
            pressable: vec![
                ("surface-3#/children/0".to_owned(), (20, 30)),
                ("surface-3#/".to_owned(), (5, 6)),
            ],
            root: "pt-BR/dark".to_owned(),
            paged: vec!["w:setting:answered".to_owned()],
            pageable: vec![("noctua-w-field-mode=dark*".to_owned(), (7, 8))],
            scrolled: vec![(4, 120), (5, 0)],
            labelled: vec!["menu:page.help=48".to_owned(), "warned:page=1".to_owned()],
            seats: vec![
                "2:hover:info.expand".to_owned(),
                "2:focus:prompt".to_owned(),
            ],
        };
        let window = Windowed {
            shown: true,
            decorated: false,
            at: Some((-4, 60)),
            attached: true,
            here: false,
            focused: true,
            left: false,
            scale: Some(1042),
        };
        assert_eq!(
            witnessed_line(window, 0xab, &seen),
            "witnessed shown=1 decorated=0 attached=1 here=0 focused=1 left=0 at=-4,60 \
             scale=1042 \
             drawn=00000000000000ab \
             page=320x240 fits=1 lines=1 reachable=1 styled=0 keyboard=prompt \
             shows=footer,drawer asked=9!@440,253 \
             pressable=surface-3#/children/0@20,30;surface-3#/@5,6 root=pt-BR/dark \
             paged=w:setting:answered pageable=noctua-w-field-mode=dark*@7,8 \
             scrolled=4@120,5@0 labelled=menu:page.help=48;warned:page=1 \
             seats=2:hover:info.expand,2:focus:prompt"
        );
        let none = Witnessed {
            fits: false,
            lines: false,
            reachable: false,
            styled: true,
            shows: Vec::new(),
            asked: None,
            marked: false,
            pressable: Vec::new(),
            paged: Vec::new(),
            pageable: Vec::new(),
            scrolled: Vec::new(),
            labelled: Vec::new(),
            seats: Vec::new(),
            ..seen
        };
        let window = Windowed {
            shown: false,
            decorated: true,
            at: None,
            attached: false,
            here: true,
            focused: false,
            left: true,
            scale: None,
        };
        assert_eq!(
            witnessed_line(window, u64::MAX, &none),
            "witnessed shown=0 decorated=1 attached=0 here=1 focused=0 left=1 at=- scale=- \
             drawn=ffffffffffffffff page=320x240 \
             fits=0 lines=0 reachable=0 styled=1 keyboard=prompt shows=- asked=- pressable=- \
             root=pt-BR/dark paged=- pageable=- scrolled=- labelled=- seats=-"
        );
        assert_eq!(super::rounded(59.6), 60);
        assert_eq!(super::rounded(-4.4), -4);
    }

    /// The system's own pointer is said as seat 1's hover when it moves onto
    /// another target than the one the window holds — as it said it, or as
    /// the state holds it — and not again while it stays.
    #[test]
    pub(crate) fn the_systems_own_pointer_is_said_once_per_target() {
        let mut mirror = Mirror::new();
        let fact = |target: Option<&str>| Fact::Hover {
            seat: crate::seat::SYSTEMS_OWN,
            by: crate::mirror::By::Pointer,
            target: target.map(str::to_owned),
        };
        assert_eq!(
            hover_said(&mirror, None),
            None,
            "nothing held, nothing over"
        );
        assert_eq!(
            hover_said(&mirror, Some("info.expand".to_owned())),
            Some(fact(Some("info.expand")))
        );
        mirror.said(fact(Some("info.expand")));
        assert_eq!(hover_said(&mirror, Some("info.expand".to_owned())), None);
        assert_eq!(hover_said(&mirror, None), Some(fact(None)));
        let mut held = Mirror::new();
        let mut state = crate::mirror::tests::a_state_with_windows(Vec::new());
        if let Value::Object(fields) = &mut state {
            fields.insert(
                "seats".to_owned(),
                Value::Array(vec![Value::object([
                    ("seat", Value::Integer(1)),
                    ("latest", Value::text("pointer")),
                    ("hover", Value::text("drawer.expand")),
                ])]),
            );
        }
        held.watched(Changed {
            revision: 1,
            state: Some(crate::mirror::tests::as_watched(state)),
        })
        .expect("read");
        assert_eq!(hover_said(&held, Some("drawer.expand".to_owned())), None);
        assert_eq!(
            hover_said(&held, Some("info.expand".to_owned())),
            Some(fact(Some("info.expand")))
        );
    }

    /// The system's own keyboard moving to an option of a list is said as
    /// seat 1's selection on that option's value, for a value of the shape
    /// `shell.hover` takes and for no other.
    #[test]
    pub(crate) fn the_systems_own_selection_is_said_as_its_keyboards() {
        assert_eq!(
            super::selection_said("kernel.find".to_owned()),
            Some(Fact::Hover {
                seat: crate::seat::SYSTEMS_OWN,
                by: crate::mirror::By::Keyboard,
                target: Some("kernel.find".to_owned()),
            })
        );
        for refused in ["", "a b", "a#b", &"a".repeat(65)] {
            assert_eq!(
                super::selection_said(refused.to_owned()),
                None,
                "{refused:?}"
            );
        }
    }

    /// A size or a place the state asks is applied once: when it is
    /// something the window has not applied, and never when the state asks
    /// nothing.
    #[test]
    pub(crate) fn a_size_or_a_place_is_applied_once_per_change() {
        assert_eq!(asked_anew::<(i64, i64)>(None, None), None);
        assert_eq!(asked_anew(Some((320, 240)), None), Some((320, 240)));
        assert_eq!(asked_anew(Some((320, 240)), Some((320, 240))), None);
        assert_eq!(
            asked_anew(Some((800, 600)), Some((320, 240))),
            Some((800, 600))
        );
        assert_eq!(asked_anew(None, Some((320, 240))), None);
        assert_eq!(super::pixels(320), 320.0);
        assert_eq!(super::pixels(-32_768), -32_768.0);
        assert_eq!(super::pixels(i64::MAX), f64::from(i32::MAX));
        assert_eq!(super::pixels(i64::MIN), f64::from(i32::MIN));
    }

    /// A state holding one window, `1`, shown where `shown`, at `size` and
    /// `place` where they are something, read as the mirror reads one.
    fn arranged(shown: bool, size: Option<(i64, i64)>, place: Option<(i64, i64)>) -> Mirror {
        let mut window = vec![
            ("id", Value::Integer(1)),
            ("shown", Value::Bool(shown)),
            ("pages", Value::Array(Vec::new())),
        ];
        if let Some((width, height)) = size {
            window.push(("width", Value::Integer(width)));
            window.push(("height", Value::Integer(height)));
        }
        if let Some((x, y)) = place {
            window.push(("x", Value::Integer(x)));
            window.push(("y", Value::Integer(y)));
        }
        let mut mirror = Mirror::new();
        mirror
            .watched(Changed {
                revision: 1,
                state: Some(crate::mirror::tests::as_watched(
                    crate::mirror::tests::a_state_with_windows(vec![Value::object(window)]),
                )),
            })
            .expect("the state is read");
        mirror
    }

    /// A size or a place the system gave a shown window is said to the state
    /// as its command's fact, and nothing else is: not one the state
    /// holds already — the window's own, applied — not one of a window
    /// nobody sees, not one of a window the state does not hold, and not one
    /// past what `window.resize` and `window.move` take, whose refusal would
    /// take a note's other facts back with it; the bounds are those
    /// commands' own schemas'.
    #[test]
    pub(crate) fn a_size_or_a_place_the_system_gave_is_said_as_its_commands_fact() {
        let mirror = arranged(true, Some((800, 600)), Some((10, 20)));
        assert_eq!(
            super::size_said(&mirror, Some(1), (640, 480), true),
            Some(Fact::Size {
                window: 1,
                size: (640, 480)
            })
        );
        assert_eq!(
            super::place_said(&mirror, Some(1), (-5, 7), true),
            Some(Fact::Place {
                window: 1,
                at: (-5, 7)
            })
        );
        let (least_width, least_height) = (
            i64::from(nc_catalog::KERNEL.shell_window_min_width),
            i64::from(nc_catalog::KERNEL.shell_window_min_height),
        );
        for (size, said) in [
            ((800, 600), false),
            ((least_width, least_height), true),
            ((least_width - 1, 600), false),
            ((800, least_height - 1), false),
            ((super::SIZE_MAX, super::SIZE_MAX), true),
            ((super::SIZE_MAX + 1, 600), false),
            ((800, super::SIZE_MAX + 1), false),
        ] {
            assert_eq!(
                super::size_said(&mirror, Some(1), size, true).is_some(),
                said,
                "{size:?}"
            );
        }
        let (nearest, farthest) = super::PLACE_BOUNDS;
        for (at, said) in [
            ((10, 20), false),
            ((nearest, farthest), true),
            ((nearest - 1, 0), false),
            ((0, farthest + 1), false),
        ] {
            assert_eq!(
                super::place_said(&mirror, Some(1), at, true).is_some(),
                said,
                "{at:?}"
            );
        }
        assert_eq!(super::size_said(&mirror, Some(1), (640, 480), false), None);
        assert_eq!(super::place_said(&mirror, Some(1), (-5, 7), false), None);
        assert_eq!(super::size_said(&mirror, None, (640, 480), true), None);
        assert_eq!(super::place_said(&mirror, None, (-5, 7), true), None);
        let unplaced = arranged(true, None, None);
        assert!(super::size_said(&unplaced, Some(1), (800, 600), true).is_some());
        assert!(super::place_said(&unplaced, Some(1), (0, 0), true).is_some());
        let mut said = arranged(true, Some((800, 600)), Some((10, 20)));
        said.said(Fact::Size {
            window: 1,
            size: (640, 480),
        });
        assert_eq!(
            super::size_said(&said, Some(1), (640, 480), true),
            None,
            "a size the window said already is not said again"
        );
        let schema = |command: &str| {
            nc_catalog::command(command)
                .expect("registered")
                .args_schema
                .to_owned()
        };
        assert!(
            schema("window.resize").contains(&format!(
                "\"minimum\":{least_width},\"maximum\":{}",
                super::SIZE_MAX
            )),
            "the width's bounds are not `window.resize`'s"
        );
        assert!(
            schema("window.move")
                .contains(&format!("\"minimum\":{nearest},\"maximum\":{farthest}")),
            "the place's bounds are not `window.move`'s"
        );
    }

    /// What the window asked its system for is never said back as the
    /// system's: each ask owes one report, none where the window stands
    /// there already; a report heard while one is owed is the window's own —
    /// the one asked last settling every report owed, another settling one —
    /// and once nothing is owed, a report is the system's.
    #[test]
    pub(crate) fn a_report_of_what_the_window_asked_is_its_own() {
        let mut echo = super::Echo::default();
        assert!(!echo.own((1, 1)), "nothing asked, nothing owed");
        echo.asked((400, 300), Some((400, 300)));
        assert!(!echo.own((400, 300)), "standing there, nothing is reported");
        echo.asked((400, 300), Some((800, 600)));
        assert!(echo.own((400, 300)));
        assert!(!echo.own((500, 300)), "settled: a gesture's");
        echo.asked((500, 400), None);
        echo.asked((600, 500), Some((500, 400)));
        assert!(echo.own((500, 400)), "the first of two asks, reported");
        assert!(echo.own((600, 500)), "the last");
        assert!(!echo.own((600, 500)), "nothing owed");
        echo.asked((500, 400), None);
        echo.asked((600, 500), None);
        assert!(echo.own((600, 500)), "two asks reported as one");
        assert!(!echo.own((700, 500)), "settled by the last");
    }

    /// The surfaces a window shows are the one its workspace area's page in
    /// front shows and the one the drawer's page in focus shows, each once,
    /// and none of a page of another kind, a drawer collapsed or showing the
    /// prompt's list, or another window; and each is read again only where
    /// what the surfaces show moved since it was read.
    #[test]
    pub(crate) fn a_surface_a_page_shows_is_read_again_only_once_what_surfaces_show_moved() {
        let shell = |front: u64, drawer: Option<u64>, collapsed: bool| {
            let text = format!(
                r#"{{"windows":[{{"id":1,"shown":true,"pages":[2,3],"focused":{front}}},{{"id":9,"shown":false,"pages":[5],"focused":5}}],"pages":[{{"id":2,"kind":"surface","topic":"surface-1","trail":[],"scroll":0}},{{"id":3,"kind":"settings","topic":"mcp","trail":[],"scroll":0}},{{"id":4,"kind":"surface","topic":"surface-2","trail":[],"scroll":0}},{{"id":5,"kind":"surface","topic":"surface-3","trail":[],"scroll":0}},{{"id":6,"kind":"surface","topic":"surface-1","trail":[],"scroll":0}}],"drawer":{{"pages":[4,6],{}"collapsed":{collapsed},"toward":"workspace","flipped":false,"share":33}},"sidebar":{{"shown":false}},"footer":{{"shown":true}},"info":{{"expanded":false}},"prompt":{{"draft":""}},"seats":[],"settings":{{"language":"system","mode":"system","visibility":"always"}},"next":7}}"#,
                drawer.map_or_else(String::new, |page| format!(r#""focused":{page},"#))
            );
            crate::mirror::Shell::read(&nc_canon::parse(&text).expect("a state")).expect("read")
        };
        let shown = super::surfaces_shown(&shell(2, Some(4), false), 1);
        assert_eq!(shown, ["surface-1", "surface-2"]);
        assert_eq!(
            super::surfaces_shown(&shell(2, Some(6), false), 1),
            ["surface-1"],
            "one surface shown twice is read once"
        );
        assert_eq!(
            super::surfaces_shown(&shell(3, Some(4), true), 1),
            Vec::<String>::new()
        );
        assert_eq!(
            super::surfaces_shown(&shell(3, None, false), 1),
            Vec::<String>::new()
        );
        assert_eq!(
            super::surfaces_shown(&shell(2, Some(4), false), 9),
            ["surface-3", "surface-2"],
            "another window's front"
        );
        let mut asked = std::collections::BTreeMap::new();
        assert_eq!(super::to_read(&shown, &asked, Some(3)), shown);
        asked.insert("surface-1".to_owned(), Some(3));
        assert_eq!(super::to_read(&shown, &asked, Some(3)), ["surface-2"]);
        asked.insert("surface-2".to_owned(), Some(3));
        assert_eq!(
            super::to_read(&shown, &asked, Some(3)),
            Vec::<String>::new()
        );
        assert_eq!(
            super::to_read(&shown, &asked, Some(4)),
            shown,
            "what the surfaces show moved"
        );
        assert_eq!(
            super::to_read(&shown, &asked, Some(1)),
            shown,
            "another count, not a larger one"
        );
        let read = Ask::Surface("surface-2".to_owned());
        assert_eq!(read.command(), Some("surfaces.read"));
        assert_eq!(
            read.arguments().map(|args| args.to_canonical()),
            Some(r#"{"surface":"surface-2"}"#.to_owned())
        );
        for command in [super::SURFACE_READ, super::ACTIVATE] {
            assert!(nc_catalog::command(command).is_some(), "{command}");
        }
    }

    /// A press of a surface's control is read as its hook and each field of
    /// its surface, a name and a text as `encodeURIComponent` writes them —
    /// a space, a line break and a letter outside ASCII among them — and
    /// nothing else is one: a hook the window writes no such, a name no input
    /// has or one named twice, a `%` without two hexadecimal digits, bytes
    /// that are no UTF-8, and texts past what one dispatch carries.
    #[test]
    pub(crate) fn a_press_of_a_surfaces_control_is_read_as_its_hook_and_its_fields() {
        assert_eq!(
            said("activate surface-2#/children/1 text=a%20b%0Ac%C3%A9 empty="),
            Some(Said::Activate {
                surface: "surface-2".to_owned(),
                node: "/children/1".to_owned(),
                typed: vec![
                    ("text".to_owned(), "a b\ncé".to_owned()),
                    ("empty".to_owned(), String::new()),
                ],
            })
        );
        assert_eq!(
            said("activate surface-2#/"),
            Some(Said::Activate {
                surface: "surface-2".to_owned(),
                node: "/".to_owned(),
                typed: Vec::new(),
            })
        );
        let long = "a".repeat(usize::try_from(super::TYPED_BYTES_MAX).expect("a size"));
        assert!(said(&format!("activate surface-1#/ text={long}")).is_some());
        for other in [
            "activate".to_owned(),
            "activate ".to_owned(),
            "activate sidebar.show".to_owned(),
            "activate surface-2#children".to_owned(),
            "activate surface-2#/ text".to_owned(),
            "activate surface-2#/ Text=a".to_owned(),
            "activate surface-2#/ 1text=a".to_owned(),
            "activate surface-2#/ text=a text=b".to_owned(),
            "activate surface-2#/ text=%2".to_owned(),
            "activate surface-2#/ text=%zz".to_owned(),
            "activate surface-2#/ text=%+1".to_owned(),
            "activate surface-2#/ text=%FF".to_owned(),
            "activate surface-2#/  text=a".to_owned(),
            format!("activate surface-1#/ text={long}a"),
            format!("activate surface-1#/ a={long} b=c"),
        ] {
            assert_eq!(said(&other), None, "{other:?}");
        }
    }

    /// The keys, the lists and the focus the page says are read in one
    /// spelling each — a key of the vocabulary by its code, a list of the
    /// four, a value of an option whole and within its bound — and nothing
    /// else is one.
    #[test]
    fn the_keys_the_lists_and_the_focus_are_read_in_one_spelling() {
        for other in [
            "leader",
            "leader down ",
            "Leader down",
            "leader left",
            "key held KeyQ",
            "key held KeyQ 2",
            "key held keyq 0",
            "key held AltLeft 0",
            "key held Escape 0",
            "key menu",
            "key menu Numpad1",
            "key menu KeyS 1",
            "choose",
            "choose leader",
            "choose leader ",
            "choose menu page.settings",
            "choose leader page.settings\n",
            "active commands",
            "active shortcut x",
            "send ",
            "send\n",
            "focus",
            "focus window",
            "focus Info",
            "focus prompt ",
            "escape ",
            "Escape",
        ] {
            assert_eq!(said(other), None, "{other:?}");
        }
        let long = format!("send {}", "a".repeat(super::VALUE_BYTES_MAX + 1));
        assert_eq!(said(&long), None, "a value past its bound");
        for (message, read) in [
            ("leader down", Said::LeaderDown),
            ("leader up", Said::LeaderUp),
            ("key held KeyQ 0", Said::Held(Key::KeyQ, false)),
            ("key held ArrowLeft 1", Said::Held(Key::ArrowLeft, true)),
            ("key menu Slash", Said::InMenu(Key::Slash)),
            (
                "choose leader page.settings",
                Said::Choose(List::Menu, "page.settings".to_owned()),
            ),
            (
                "choose commands value:two words",
                Said::Choose(List::Commands, "value:two words".to_owned()),
            ),
            (
                "active actions window.hide",
                Said::Active(List::Actions, "window.hide".to_owned()),
            ),
            ("send", Said::Send(None)),
            (
                "send parameter:kind",
                Said::Send(Some("parameter:kind".to_owned())),
            ),
            ("focus prompt", Said::Focus(Region::Prompt)),
            ("focus drawer", Said::Focus(Region::Drawer)),
            ("focus sidebar", Said::Focus(Region::Sidebar)),
            ("focus info", Said::Focus(Region::Info)),
            ("focus modeline", Said::Focus(Region::Modeline)),
            ("focus workspace", Said::Focus(Region::Workspace)),
            ("choose pages 4", Said::Choose(List::Tabs, "4".to_owned())),
            (
                "choose sidebar 3",
                Said::Choose(List::Sidebar, "3".to_owned()),
            ),
            ("escape", Said::Escape),
        ] {
            assert_eq!(said(message), Some(read), "{message:?}");
        }
    }

    /// A refusal is said by its code and its message in the window's
    /// locale; where a compositor's binding delivers the Leader, by the code
    /// of a session that registers no key, and the binding to make.
    #[test]
    fn a_leader_not_heard_is_said_by_its_code_and_message() {
        let refusal = nc_ipc::leader::refusal(&nc_platform::leader::Refused::Taken);
        for locale in nc_catalog::Locale::ALL {
            let said = super::refused_said(&refusal, *locale);
            let message = nc_catalog::message(
                nc_catalog::ErrorCode::ChannelLeaderTaken.message_key(),
                *locale,
            )
            .expect("a message");
            assert_eq!(
                said,
                format!(
                    "[{}] {message}",
                    nc_catalog::ErrorCode::ChannelLeaderTaken.code()
                )
            );
        }
        let leader = nc_schema::keys::Leader::of(
            nc_schema::keys::Chord::parse("Alt+Super+Space").expect("a chord"),
        )
        .expect("a Leader");
        let bound = super::bound_said(
            leader,
            std::path::Path::new("/home/a/bin/noctua-dev-0123abcd"),
            nc_catalog::Locale::En,
        );
        assert!(
            bound.starts_with(&format!(
                "[{}] ",
                nc_catalog::ErrorCode::ChannelLeaderNoSession.code()
            )),
            "{bound}"
        );
        assert!(
            bound.ends_with(
                " Bind Alt+Super+Space in your compositor to run: \
                 /home/a/bin/noctua-dev-0123abcd leader"
            ),
            "{bound}"
        );
        for said in [
            super::refused_said(&refusal, nc_catalog::Locale::PtBR),
            bound,
        ] {
            assert!(
                !said.chars().any(nc_schema::unseen) && said.len() <= 4096,
                "`info.say` takes it: {said}"
            );
        }
    }

    /// The desktop asks the system for the Leader where it is the listener,
    /// told or not, and for a test's install only where its suite told it
    /// to; never where the daemon listens.
    #[test]
    fn the_desktop_asks_for_the_leader_where_it_listens_and_for_a_test_only_told() {
        use nc_ipc::leader::Listener;
        for told in [false, true] {
            assert!(super::asks(false, Listener::Desktop, told), "{told}");
            assert!(!super::asks(false, Listener::Daemon, told), "{told}");
            assert!(!super::asks(true, Listener::Daemon, told), "{told}");
        }
        assert!(!super::asks(true, Listener::Desktop, false));
        assert!(super::asks(true, Listener::Desktop, true));
    }

    /// A menu entry that opens no page closes the open menu first, and one
    /// that opens a page leaves the menu, and its flip, to the kernel; every
    /// command that opens a page among the catalog's entries is one the
    /// window knows opens one.
    #[test]
    pub(crate) fn an_entry_closes_the_menu_first_unless_it_opens_a_page() {
        let en = nc_catalog::Locale::En;
        let bare = |command: &str| Ask::bare(command, en);
        assert_eq!(
            super::entry_asks("page.close", Some(7), en),
            [
                Ask::Dispatch {
                    command: "page.close".to_owned(),
                    arguments: Value::object([
                        ("page", Value::Integer(7)),
                        ("in", Value::text("drawer")),
                    ]),
                    clear: false,
                    locale: en,
                },
                bare("page.close"),
            ]
        );
        assert_eq!(
            super::entry_asks("sidebar.cycle", None, en),
            [bare("sidebar.cycle")]
        );
        for opens in super::OPENS_A_PAGE {
            assert_eq!(
                super::entry_asks(opens, Some(7), en),
                [bare(opens)],
                "{opens}"
            );
            assert!(nc_catalog::command(opens).is_some(), "{opens}");
        }
        for (command, bound) in nc_channel::keys::catalog_bindings() {
            let in_menu = bound
                .iter()
                .any(|binding| binding.table == nc_schema::keys::Table::Menu);
            if in_menu && command.starts_with("page.") && command != "page.close" {
                assert!(super::OPENS_A_PAGE.contains(&command.as_str()), "{command}");
            }
        }
        let run = bare("window.hide");
        assert_eq!(run.command(), Some("window.hide"));
        assert_eq!(
            run.arguments(),
            Some(Value::object(Vec::<(&str, Value)>::new()))
        );
        assert_eq!(
            (Ask::Registry.command(), Ask::Registry.arguments()),
            (None, None)
        );
    }

    /// A command chosen runs at once where it takes no parameter — clearing
    /// the prompt where it asked — and otherwise keeps the prompt on it.
    #[test]
    pub(crate) fn a_command_chosen_runs_or_asks_for_its_parameters() {
        let en = nc_catalog::Locale::En;
        let commands = crate::commands::Commands::from_catalog();
        let hide = commands.named("window.hide").expect("listed");
        let (ask, asks) = super::chosen_asks(hide, true, en);
        assert!(asks, "an optional parameter is a parameter");
        assert_eq!(ask.command(), Some("prompt.ask"));
        assert_eq!(
            ask.arguments(),
            Some(Value::object([("command", Value::text("window.hide"))]))
        );
        let shown = commands.named("sidebar.show").expect("listed");
        for asking in [true, false] {
            let (ask, asks) = super::chosen_asks(shown, asking, en);
            assert!(!asks);
            assert_eq!(
                ask,
                Ask::Dispatch {
                    command: "sidebar.show".to_owned(),
                    arguments: Value::object(Vec::<(&str, Value)>::new()),
                    clear: asking,
                    locale: en,
                }
            );
        }
    }

    /// The prompt's list chooses a command while it asks for the list, and
    /// completes the draft with what it offers while it asks for a command's
    /// parameters; a value it does not offer comes to nothing. Sent with no
    /// option, the command runs with what the draft gives it, the prompt
    /// cleared once it ran. Esc clears the prompt while it asks, and goes
    /// back in the drawer otherwise.
    #[test]
    pub(crate) fn the_prompts_list_chooses_completes_and_runs() {
        use crate::mirror::Asking;
        let en = nc_catalog::Locale::En;
        let commands = crate::commands::Commands::from_catalog();
        let parameters = Asking::Parameters {
            command: "page.open".to_owned(),
            parameter: None,
        };
        assert_eq!(
            super::picked(Some(&Asking::Commands), ";x", "page.help", &commands),
            Some(super::Picked::Command("page.help".to_owned()))
        );
        assert_eq!(
            super::picked(Some(&Asking::Commands), ";x", "no.such", &commands),
            None
        );
        assert_eq!(
            super::picked(Some(&parameters), "kind=he", "value:help", &commands),
            Some(super::Picked::Draft("kind=help ".to_owned()))
        );
        assert_eq!(
            super::picked(Some(&parameters), "", "parameter:kind", &commands),
            Some(super::Picked::Draft("kind=".to_owned()))
        );
        assert_eq!(
            super::picked(Some(&parameters), "kind=he", "value:dev", &commands),
            None,
            "a value not offered"
        );
        assert_eq!(super::picked(None, "", "page.help", &commands), None);
        assert_eq!(
            super::sent_asks((Some(&parameters), "kind=help"), false, &commands, en),
            Some(Ask::Dispatch {
                command: "page.open".to_owned(),
                arguments: Value::object([("kind", Value::text("help"))]),
                clear: true,
                locale: en,
            })
        );
        assert_eq!(
            super::sent_asks((Some(&Asking::Commands), ";x"), false, &commands, en),
            None
        );
        assert_eq!(super::escaped(true), "prompt.clear");
        assert_eq!(super::escaped(false), "drawer.back");
        for target in ["page.help", "parameter:kind", "value:help"] {
            assert!(super::is_target(target), "{target}");
        }
        for other in ["", "value:two words", &"a".repeat(65), "é"] {
            assert!(!super::is_target(other), "{other}");
        }
    }

    /// A prompt sent with a text nothing handles says so on the info line.
    ///
    /// One that asks for nothing, sent with a text that filters no list, makes
    /// the info line say that nothing handles it, in the window's locale, the
    /// text kept; one whose text filters a list drawn sends nothing where no
    /// row is left to open; an empty one sends nothing, and the command list
    /// sent with no row chosen runs nothing either.
    #[test]
    pub(crate) fn a_text_nothing_handles_is_said_on_the_info_line() {
        use crate::mirror::Asking;
        let commands = crate::commands::Commands::from_catalog();
        for (locale, sentence) in [
            (
                nc_catalog::Locale::En,
                "Nothing handles this text here. Press the Leader to list what you can do.",
            ),
            (
                nc_catalog::Locale::PtBR,
                "Nada trata este texto aqui. Pressione a tecla Leader para listar o que você \
                 pode fazer.",
            ),
        ] {
            assert_eq!(
                super::sent_asks((None, "what is this"), false, &commands, locale),
                Some(Ask::Dispatch {
                    command: "info.say".to_owned(),
                    arguments: Value::object([("text", Value::text(sentence))]),
                    clear: false,
                    locale,
                })
            );
            assert_eq!(super::sent_asks((None, ""), false, &commands, locale), None);
            assert_eq!(
                super::sent_asks((None, "qqqq"), true, &commands, locale),
                None,
                "a text that filters a list drawn and leaves it no row opens nothing, and the \
                 list says nothing matches"
            );
            assert_eq!(
                super::sent_asks((None, "/pump"), true, &commands, locale),
                super::sent_asks((None, "/pump"), false, &commands, locale),
                "a text of `/`'s filters nothing, and is handled by nothing"
            );
            assert!(
                super::sent_asks((None, "/pump"), true, &commands, locale).is_some(),
                "and is said on the info line"
            );
            assert_eq!(
                super::sent_asks((None, " \n"), false, &commands, locale),
                None
            );
            assert_eq!(
                super::sent_asks((Some(&Asking::Commands), ";x"), false, &commands, locale),
                None
            );
        }
    }

    /// The least is the catalog's, and a size asked for is made the least
    /// in each dimension it falls short in, and kept in each it does not.
    #[test]
    fn no_size_asked_for_is_less_than_the_least() {
        let least = least();
        assert_eq!(
            (least.width, least.height),
            (
                f64::from(nc_catalog::KERNEL.shell_window_min_width),
                f64::from(nc_catalog::KERNEL.shell_window_min_height)
            )
        );
        for (asked, made) in [
            ((1.0, 1.0), (least.width, least.height)),
            ((least.width / 2.0, 1000.0), (least.width, 1000.0)),
            ((1000.0, least.height - 1.0), (1000.0, least.height)),
            ((least.width, least.height), (least.width, least.height)),
            ((1000.0, 800.0), (1000.0, 800.0)),
        ] {
            let sized = at_least(LogicalSize::new(asked.0, asked.1), least);
            assert_eq!((sized.width, sized.height), made, "{asked:?}");
        }
    }

    /// The least in logical pixels holds a page of the least in CSS pixels:
    /// scaled by how many logical pixels one CSS pixel is, rounded up, and
    /// the catalog's own for a scale that is no number above zero.
    #[test]
    fn the_least_is_fitted_to_the_pages_scale() {
        let least = LogicalSize::new(320.0, 240.0);
        for (thousandths, scale_factor, made) in [
            (1000, 1.0, (320.0, 240.0)),
            (2000, 2.0, (320.0, 240.0)),
            (1500, 1.5, (320.0, 240.0)),
            (1042, 1.0, (334.0, 251.0)),
            (2084, 2.0, (334.0, 251.0)),
            (1250, 1.0, (400.0, 300.0)),
            (500, 1.0, (160.0, 120.0)),
            (0, 1.0, (320.0, 240.0)),
            (1000, 0.0, (320.0, 240.0)),
            (1000, -1.0, (320.0, 240.0)),
            (1000, f64::NAN, (320.0, 240.0)),
        ] {
            let sized = fitted(least, thousandths, scale_factor);
            assert_eq!(
                (sized.width, sized.height),
                made,
                "{thousandths} {scale_factor}"
            );
        }
    }

    /// A navigation is allowed under the protocol's root alone: nowhere
    /// else, and not to a host whose name merely begins the same.
    #[test]
    fn a_navigation_is_allowed_under_the_root_alone() {
        let origin = "noctua://localhost/";
        assert!(within(origin, "noctua://localhost/"));
        assert!(within(origin, "noctua://localhost/dist/scope.css"));
        for address in [
            "noctua://localhost",
            "noctua://localhost.example/",
            "noctua://other/",
            "https://localhost/",
            "file:///etc/passwd",
            "about:blank",
            "",
        ] {
            assert!(!within(origin, address), "{address}");
        }
        assert!(!within("noctua://localhost", "noctua://localhost.example/"));
        assert_eq!(
            crate::assets::origin(),
            nc_platform::webview::origin(crate::assets::SCHEME)
        );
        assert!(crate::assets::origin().ends_with('/'));
    }
}
