//! The document the webview is handed, built in Rust before the webview
//! exists (`NOCTUA.md §12.10`, §9.6): the interface's markup, written as
//! `rsx!`, rendered once into it, with its theme already stamped on its root
//! and every stylesheet it is painted with linked in its head.
//!
//! **The theme is the document's before anything paints** ([`crate::theme`]):
//! its root carries the mode and the palette, and its head links the design
//! system's sheets in the design system's order, the palette's own after
//! them, and the interface's sheet of layout utilities last — each a
//! `<link>` in the head, which a page does not paint before it has loaded.
//! No script stamps or swaps anything, so nothing is painted that a script
//! would replace (§9.6, lessons 1 and 4).
//!
//! **What the first run shows is the footer alone** (§12.2, §12.3): the
//! workspace area above it holds nothing, and the footer is
//! [`crate::footer`]'s, drawn from the view of the state the window holds
//! when the document is built — none, before the daemon has answered — with
//! the sidebar's region beside the workspace area and the drawer's below the
//! footer ([`crate::sidebar`], [`crate::drawer`]), each empty until a state
//! draws it, and neither a box of its own, so the design system's drawers
//! stand in the window's own row and column.
//!
//! **Everything it links is the custom protocol's** ([`crate::assets`]), by a
//! path relative to the document, so no address in it names a host or a
//! scheme, and every path is one the protocol answers — **and nothing else
//! is loaded at all** ([`POLICY`]): the first thing its head says is its
//! content security policy, which lets the page load a script, a sheet, an
//! image or a font from its own origin alone — an image written inline as
//! well — and connect, frame, submit or set a base nowhere, so no script in
//! the page, its own or one an injection put there, can fetch an address or
//! send anything off the machine. Its two scripts are files the protocol
//! serves, not text inside it, so the policy runs no inline script at all.
//!
//! **Its one script of its own** ([`SCRIPT`]) is the page's half of the
//! window: what the page says through the webview's message channel, and the
//! two calls the window brings the page to the state through. It says the
//! page's scale — how many device pixels one CSS pixel is — and then
//! [`LOADED`] once the document and every sheet it links have loaded, and
//! the scale again whenever the page is resized; the command a control runs
//! when it is activated, by the `data-nd-action` the design system writes on
//! it ([`ACTION`]), and the page a tab of the drawer's tabs rail names when it
//! is pressed; and the prompt's text whenever an edit changes it
//! ([`DRAFT`]). `window.noctua.draw` brings the footer, the drawer, the
//! sidebar or the workspace area to the markup it is handed by changing only
//! what that markup
//! changed since the last: an
//! attribute set, removed or changed, a text changed, an element whose name
//! changed replaced and one added or taken away — so an element that stays
//! keeps its focus, a keyboard on one taken away, or on one left unable to
//! take it, goes onto its part's own element where the part still holds
//! one, and what the design system's
//! scripts added to the page,
//! the prompt's block among it, stays as they left it; the text area's
//! content is never touched, since it is what the person typed.
//! `window.noctua.draft` writes a draft into the prompt's text area, unless
//! it holds it already or an input method is composing in it. It says what
//! the system's own pointer is over, `window.noctua.seats` writes every other
//! seat the window names onto the page through the design system's
//! `seats.js` (`crate::seat`, §12.18), and `window.noctua.witness` says what
//! the page shows, which the window asks for a test's install alone. What the
//! window does with each word is [`crate::host`]'s, and what it sends
//! [`crate::footer::Drawing`]'s.
//!
//! **The design system's behaviour is its own scripts'**: the document loads
//! the design system's `prompt.js` as a module and enhances the prompt with
//! it, so the block cursor, its blinking and the text area's selection,
//! composition and clipboard are the design system's and the engine's
//! (§12.7).
//!
//! **Every class written here is a utility the sheet holds a rule for**, and
//! one written outside the closed set `cargo xtask check` admits — an
//! arbitrary value, a colour written out, a modifier — fails the gate
//! (`xtask/src/tailwind.rs`), which also rebuilds the sheet from the classes
//! written here and refuses one that differs from `crate::sheet`.

use dioxus::prelude::*;

use crate::drawer::TheDrawer;
use crate::footer::{TheFooter, View};
use crate::over::TheOver;
use crate::sidebar::TheSidebar;
use crate::surface::TheWorkspace;
use crate::theme::Theme;

/// The document's content security policy: a script, a sheet and a font
/// from its own origin alone, an image from it or written inline, and
/// nothing to connect to, to frame, to submit to or to take as a base — every
/// other kind of load refused by `default-src`.
pub const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; \
     img-src 'self' data:; font-src 'self'; connect-src 'none'; frame-src 'none'; \
     base-uri 'none'; form-action 'none'";

/// The word the document's script says once the document and every sheet it
/// links have loaded, through the webview's message channel.
pub const LOADED: &str = "loaded";

/// The word the document's script says, asked by `window.noctua.unseen`
/// through the webview's message channel, once its window is drawn out of
/// sight before its first show (`crate::host::draws_unseen`): meant for the
/// window's first frame drawn there.
///
/// **Said once every typeface the page asked for settled, then two
/// animation frames**: the faces fail and the page is laid out again at
/// each failure ([`SCRIPT`]), so the word waits for the last of them. The
/// window is never put away before it, which is when a show was measured
/// waiting half a second on the hosted macOS runner (`NOCTUA.md §12.10`).
///
/// **What the word does not hold is that the window drew**: in the six CI
/// runs of 81590e0, ab76cb9 and 016c42f, put away at it, 50 of the 120
/// reopenings after a crash said it 36 to 96 ms after the window was drawn
/// out of sight, against 0.59 to 1.48 s for the other 70, and 42 of those 50
/// shows waited for the first drawing, at 161 ms to 1.34 s. Each face waited
/// for by its own load, and the page waited for until visible, changed
/// neither, and were undone. A probe of that runner found why: with no GPU
/// process of its own, the page's web process paints its layers itself, and
/// its first accelerated flush blocks it once, for 0.3 to 1.3 s, from the
/// page's first paint — and two animation frames with nothing new to paint
/// flush nothing, so the word came before that flush was done and the
/// show's paint waited for it. **So the window is not put away at this word
/// alone**: `WebKit` is asked then to repaint the page whole, which waits for
/// that flush, and the window is put away, and said hidden and ready, once
/// `WebKit` says that drawing was presented (`crate::host::away_at_its_word`),
/// or at a bound.
pub const DREW: &str = "drew";

/// The word the document's script says the page's scale with: how many
/// device pixels one CSS pixel is, in thousandths, written after it.
pub const SCALE: &str = "scale";

/// The word the document's script says a control was activated with: the
/// command it runs, its `data-nd-action`, written after it.
pub const ACTION: &str = "action";

/// The word the document's script says the prompt's text with, written whole
/// after it and one space.
pub const DRAFT: &str = "draft";

/// The document's own script: what the page says ([`LOADED`], [`SCALE`],
/// [`ACTION`], [`DRAFT`] and [`DREW`], and the keys, the lists, the focus and
/// what the system's own pointer is over), and `window.noctua`'s calls,
/// `draw`, `draft`, `keys`, `held`, `focus`, `shown`, `unseen`, `asks`,
/// `seats` and `witness`, which bring the page to the state, tell it the keys
/// in force, that its window was shown or drawn out of sight and the seats
/// that are not the system's own, and ask it what it shows.
///
/// **The keyboard layout's own labels are said as the engine says a
/// layout's** (`NOCTUA.md §12.9`): the keys the window tells the page carry
/// the label each key that prints a character is drawn with
/// (`crate::keys::Keymap::told`), and the page answers
/// `navigator.keyboard.getLayoutMap()` with them — the call by which the
/// design system's key capture relabels a key cap for the layout in use, and
/// which `WebKitGTK` and `WKWebView` do not have — and has the captures
/// drawn relabelled each time it is told them, so a capture draws the labels
/// the leader menu draws, on every system's webview.
///
/// **Its size is said whenever it changes**, once it has loaded and at each
/// resize: `viewport` and its width and height in CSS pixels, which the
/// window says to the state as the size its system gave it where nothing of
/// the window's own asked it (`crate::host`).
///
/// **A press of a control of a plugin's surface is said as that control and
/// the text of its surface's fields** (`crate::surface`): a button or a
/// switch found by its hook — the surface and its node's pointer, which no
/// command is spelled as — is said as `activate`, the hook, and each field of
/// the surface the press is in as its input's name and its text, each written
/// as `encodeURIComponent` writes it, so no space or line break of a text
/// splits the words; and nothing of what the node runs, which the page never
/// holds. The design system's own script for a switch is not loaded, so a
/// switch shows what the state says until the plugin draws it again.
///
/// **The system's own pointer is said by what it is over**: whenever it
/// moves onto another element, the target the nearest control or option
/// around it names — its `data-nd-action` or its `data-nd-value`, or a page's
/// switch's group, a word of the closed shape `shell.hover` takes — or, where
/// there is none and once it
/// leaves the page, nothing; a word said once is not said again until it
/// changes. **Every other seat is written where the window says**
/// (`crate::seat`): `seats` takes every seat drawn that the window no longer
/// names off the page, then writes each seat named through the design
/// system's `seats.js` — its hover and its drag on the element whose
/// `data-nd-action` or `data-nd-value`, or whose group as a page's switch, is
/// the word named, compared as text,
/// and its keyboard on the element its selection names inside the part its
/// keyboard is on, else on that part's own element, the one `focus` gives the
/// system's own keyboard. **A selection that names an option of a list is
/// that seat's place in the list**, the design system's twin of the mark a
/// walked list moves in place of the focus (`data-nd-seat-option`), and the
/// seat's keyboard is then on the list around it, where the system's own is
/// while it walks one.
///
/// **`witness` answers what the page shows**, asked only for a test's install
/// (`crate::host`), once every animation running that ends has ended — a
/// drawer sliding open — or a second has passed: its size in CSS pixels;
/// whether every element drawn stands inside the window, or inside something
/// that clips it, each way; whether every line of the footer stands wholly
/// inside the window and inside every box that clips it; whether every
/// control drawn is at least `--noctua-target-min` each way, and every box
/// that scrolls what it holds past what it shows is a stop of the keyboard or
/// holds one, so a keyboard alone reaches all it holds; whether
/// every seat's attribute changes how the element it is on is drawn, judged
/// where the system's own seat is not in that state there; which part the
/// system's own keyboard is in — none where the element it is on can no
/// longer take it, since the system's webview drops it from there onto
/// nothing a moment later — or the question open or the alert line's control
/// it is on; which parts draw anything; which call an open question asks
/// about, whether it bears the mark of a call that cannot be undone, and
/// where the middle of its control that confirms is; every control
/// of a surface drawn, by its hook and the middle of it; the document's
/// language and mode; every settings, help or dev page drawn, by what it says
/// it shows — and, for one that draws an entry whole beside its list, whether
/// that column and the first thing in it stand wholly inside the window and
/// every box that clips them, or `-` where the column is not drawn — and every
/// control of them, by what it is found by and the middle of it, below zero
/// where a box scrolled it above the page or left of it — a switch by its
/// group, `*` after it where it is on, and a key
/// capture by its name and the chord in force, then `/` and the
/// chord it draws instead where it draws the one it recorded, `=refused`
/// while a refusal stands on it, and `=listening` while it listens — the
/// design system's `data-nd-listening`, before which its script takes no key
/// pressed on it — then the prompt's send control as `send`,
/// and the alert line's control as `alert=`, the word of what the line says
/// (`data-noctua-alert`), its offer and whether it counts down, each by the
/// middle of it; and every seat's state, by the element it is on.
///
/// **What a person does on a settings, a help or a dev page is said as what
/// it chose** (`crate::pages`): an option of a page's list as any list's is,
/// `choose` and `active` with the list's name; a page's control by its
/// action, `page:` and the place it is drawn in, and a yes or a no — the
/// design system's `Switch` — by the group it is named, which is that action;
/// and a chord a key capture
/// recorded — the design system's `nd-key-capture-change` — as `capture`, the
/// capture's name and the chord, or the name alone for one emptied; and what a
/// person does in a flow of small tasks — the design system's `TaskFlow`,
/// whose script says each change and makes none — as `flow`, the flow's name,
/// then `draft` or `finish` and each control's name and text written as
/// `encodeURIComponent` writes them, `<name>=<text>`, or `go` and the task gone
/// back to (`crate::host`'s `flowed`). **And a
/// key capture listening hears every key that reaches the page**: while one
/// listens, the window's own hearing below takes no key, so every key but
/// Escape is recorded — a key of the menu's table among them — **and Escape
/// stops it listening and keeps the chord in force**, as the design system's
/// script does with it, so Escape is never bound there, as the grammar binds
/// it nowhere (`NC-CHAN-0025`). **The Leader's own chord
/// never reaches the page where the system holds it**, as it does for every
/// install but a test's (`crate::host`'s `listened`: an X11 grab, a hotkey of
/// Windows' or of macOS's, a compositor's binding): the system hands it to
/// the Leader's listener, so pressed while a capture listens it taps the
/// Leader, the keyboard goes to the prompt line and the capture stops
/// listening, and it is not recorded there. A test's install that asks the
/// system for nothing hears it in the page alone, and records it. `root`
/// stamps the document's root with the
/// language and the mode the interface's settings say, which the window
/// calls when either moves.
///
/// **The keys are heard before anything else hears them**, on the window in
/// its capture phase: the Leader's chord going down, which is said and kept
/// from the page; while its modifiers stay down, every other key, said with
/// whether the chord modifier is held and kept from the page; once one of them
/// is let go, the Leader going up; a key of the menu's table pressed alone on
/// the leader menu; and Esc on the drawer or on a prompt that filters a list.
/// Which modifiers are down is read off every key event — **and Super from
/// its own key as well**, held from its going down to its going up, since
/// `WebKitGTK` sets no Meta flag on any key while it is held. **A hold the
/// window is told of** (`held`, at a press its registration heard) **ends
/// once the Leader's modifiers, seen down, are let go**, and where the page
/// has not seen them down, at the first other key, or a quarter of a second
/// after it was told, since a quick tap lets them go before: the keys a hand
/// presses reach the page in order, but the engine runs a script the window
/// sends ahead of key events still on their way to the page, so a page that
/// judged the hold at once by the keys it had seen said the Leader up while
/// its modifiers were still coming, and the Leader held with `Q` was a tap —
/// measured under `Xvfb` with the window's own registration. **The keys the
/// page holds down are let go at the window's word alone** (`away`, once a
/// loss of the system's focus stood, `crate::host::AWAY`), never at the
/// engine's blur: a press of the Leader on X11 takes that focus from the
/// window and gives it back, which the engine passes on as a blur and a focus
/// whenever its own update runs between the two, and a page that let its keys
/// go at that blur judged a hold whose modifiers it had seen as one it had
/// not, measured under load. Everything else
/// is the page's: typing, the arrows and Enter of `option-list.js`, and the
/// send of `prompt.js`, which the script says with the option the keyboard is
/// on.
///
/// **The keyboard is said wherever it goes**: onto the prompt line, the
/// drawer, the sidebar, the info line or the modeline, as that part, and onto
/// anything in the workspace area or given up to nothing in the page — a press
/// on nothing, outside a draw — as the workspace area; a window that loses the
/// keyboard to another keeps its place and says nothing. `focus` puts it on a
/// part's own element — the workspace area's own while the area holds a
/// surface, and is a stop of the keyboard then (`crate::surface`), unless the
/// keyboard is on something in it already — and gives it up to nothing for a
/// workspace area that holds none.
///
/// **A draw never leaves the keyboard on nothing behind the state's back**:
/// one that takes away the element the keyboard is on — the leader menu's
/// list, closed in a drawer that still shows a page, or a surface's control
/// the plugin rendered the surface anew without — or leaves it unable to
/// take it — the expanded info line's box, no stop once the line collapses,
/// or the leader menu's list become the command list, which the prompt
/// walks — puts it on the own element of the part it was in, where that part
/// still holds one that can take it, so the page stays where the state says.
/// An element that can take it is one the engine gives it to, a button or a
/// field enabled, a link or one with a tab index, drawn and neither hidden
/// nor inert; the system's webview leaves the keyboard on one that can no
/// longer take it only until a later pass of its own drops it onto nothing.
/// Where the part is gone
/// whole, the state has moved the keyboard already — the kernel keeps none on
/// a drawer that shows nothing open — and the window puts it there. **And a
/// part `focus` names that cannot take the keyboard** — not drawn, or inside
/// something hidden or inert, as a collapsed sidebar is — is answered with
/// where the keyboard is, said as above, so the state follows the page rather
/// than name a part the page has no keyboard in.
///
/// **An answer to a held call is said only for the person's own press**
/// (`crate::over`): the engine's own mark of an event a person made
/// (`isTrusted`) on a click of the question's confirm or decline control, or
/// on its cancel — Escape — is remembered with the question it was made in,
/// and when the design system's dialog then says it closed with that same
/// answer, the page says `answer`, the call's serial and the answer. A click
/// or a cancel no person made is refused before the dialog hears it, so the
/// question stays; and a close no such press came before — a script's own
/// `close` or `requestSubmit` — says nothing and is asked again at once, so
/// nothing in the page answers a call, or takes its question away, but a
/// person's hand. A draw closes a question it brings and opens it again
/// where it is still asked, the keyboard on declining, as the design system
/// puts it — and the engine's word that the draw closed it, which arrives
/// once it is open again, asks nothing again: only a question drawn as shown
/// and found closed is.
///
/// **And only for a press of the question the person read**: a press counts
/// from where it began — the key or the pointer going down, the person's own,
/// inside the question — and it arms an answer only once the question has
/// stood for as long as the region says (`data-noctua-answer-after`, the
/// catalog's `interface_answer_after_ms`, which the window holds an answer to
/// as well: `crate::over::ANSWER_AFTER`; none where the region says none)
/// since it was drawn, asked again, or its window shown (`shown`, which the
/// window calls), and never for a key held down, whose repeats are no press.
/// A click or a cancel no armed press began is refused as a script's is, so
/// the second press of a double press, a key held from the question before,
/// and a press under way when a question appeared answer nothing and leave it
/// asked. `asks` asks the question drawn again, which the window calls for an
/// answer it did not take.
///
/// **The keyboard is never left on nothing by what stands over the
/// interface**: the page keeps where the window last put the keyboard, or
/// where it last said it went — the state's place for it, as far as the page
/// knows. **While a question is open, `focus` moves nothing** — the question
/// holds the keyboard, declining where it starts — and only keeps the place
/// it names; once the question closes, or a draw takes it away, the keyboard
/// goes to that place, whatever the engine gave it back to (the element it was
/// on when the question opened, which may be nothing). **And a keyboard the
/// question let go of is never said given up to nothing**: Chromium gives it
/// back from a question closed, and says the question closed, at the page's
/// next animation frame, so the word that the keyboard left for nothing,
/// said a turn after it went, could come first and move the place the page
/// keeps to the workspace area, where the question's close then put it: the
/// probe failed so on the hosted Windows runner in one of the two CI runs of
/// 0a1d949, in both of d763953 and in both of a run of it with what the page
/// did logged — the keyboard on nothing as the question said it closed — and
/// in none of fourteen once a keyboard a question let go of was let be.
/// **Nor is it said given back to the element it was on when the question
/// opened**: the engine gives it back there inside the question's close,
/// before it says the question closed, and the word that it went there moved
/// the place the page keeps, and the state after it, back to the part the
/// question was asked over, undoing a move the state made while the question
/// stood — `WebKitGTK` so in `the_window_answers_what_waits.rs`, which put
/// the keyboard back on the prompt line where the state had put it in the
/// workspace area, and Chrome 150 so for Escape, Enter on declining and a
/// draw that took the question away. **The alert line's
/// control keeps it through a draw**: one that replaces the control the
/// keyboard is on — the countdown beside it gone — puts it on the line's
/// control as drawn, and one that takes the line away whole puts it in that
/// place too.
///
/// **A flow of small tasks says each step once, by the focus** (the design
/// system's `TaskFlow`, `NOCTUA.md §10.10`): a draw that brings a flow into
/// the part the keyboard is in, on anything of it but the part's own root —
/// the control that began it gone with what the flow replaced — or that
/// changes the task a flow stands on while the keyboard is in it, or was lost
/// with the task that went, puts the keyboard on the new task's heading,
/// which a screen reader reads with the progress that describes it, **before
/// the part's root takes it** — the keyboard put back on its part, or a
/// `focus` of the workspace area, would otherwise leave it on the area's root,
/// and the design system's script, which looks once the draw is done, would
/// find it neither in the flow nor lost and move nothing. A change made while
/// the keyboard is elsewhere — on the prompt, or on the part's root — moves
/// nothing.
///
/// **A draw leaves nothing pointing at an option that is gone**: once a part
/// is brought to its markup and enhanced again, an `aria-activedescendant`
/// naming no element of the page is taken off whatever holds it — the prompt
/// that named a list a draw closed.
///
/// **A column drawn for another entry opens at its top**: an element that
/// says which entry it draws whole (`data-noctua-whole`, the registries
/// page's column, `crate::pages`) and is brought to another is scrolled back
/// to its start, since it is the element kept, and the scroll a person gave
/// it for the entry before would hold the next one's name above its top.
///
/// **Every typeface the design system's sheets name is asked for once, as
/// the document is read** (`NOCTUA.md §12.10`): the faces are not served
/// (§12.1), so each fails, and the engine lays the page out again at each
/// failure. Asked for one at a time, as text first needs a face, they failed
/// while a person typed: measured on the hosted Linux runner, whose engine
/// asks for 134 of the 153 as the registries page is drawn, the first 35 or
/// so of its filter steps took 2 to 3 times as long — the 95th percentile at
/// 31 and 32 ms — and asked for at once, every face failed within 15 ms of
/// the document and the 95th percentile was 18 and 19 ms. Every face is
/// still declared as the design system's sheet declares it, so the page is
/// drawn as before: a face's range of characters is what keeps a family the
/// system has from drawing others, which leaving the sheet's faces out would
/// not keep. **Kept while the faces are not served**: once they are, this
/// would fetch every one of them, the subsets of three CJK families among
/// them.
///
/// **How far a page is scrolled is said once a scroll settles, and drawn as
/// the state holds it** (`NOCTUA.md §12.1`): a box that says which page it
/// scrolls (`data-noctua-scrolls` — the workspace area, the drawer's
/// content, the registries page's list) says `scroll`, the page and its
/// whole pixels from the top, once no scroll of it has come for 150 ms — a
/// scroll of its own doing, to where it was put, says nothing — and
/// `scrolled` puts every such box where the window says its page is, after
/// each draw and at each resize: a box given another page goes to that
/// page's place, what a person's scroll of it had yet to settle forgotten,
/// one whose place moved goes to it, and one too short to reach it yet is
/// put there again at the next draw or resize, until a person scrolls it.
/// A box is never moved while a person's scroll of its page has not
/// settled; the place it settles at is said, and wins. And no engine moves
/// a box of its own accord to keep what it showed in view as the layout
/// around it changes: each box put has its scroll anchoring off
/// (`overflow-anchor`), which `WebView2` keeps on by default, and which
/// moved a help page put at 120 pixels to 202 as the sidebar shown beside it
/// narrowed it, said then as a person's scroll, on the hosted Windows
/// runner; so a page's place is the state's on every engine.
pub const SCRIPT: &str = r"(() => {
  const say = (message) => window.ipc.postMessage(message);
  const scale = () => say('scale ' + Math.round(window.devicePixelRatio * 1000));
  const viewport = () => say('viewport ' + window.innerWidth + ' ' + window.innerHeight);
  window.addEventListener('load', () => { scale(); say('loaded'); viewport(); });
  window.addEventListener('resize', () => { scale(); viewport(); });
  window.addEventListener('DOMContentLoaded', () => document.fonts.forEach((face) => { face.load().catch(() => {}); }));
  const SURFACE = 'section[id^=\x22noctua-surface-\x22]';
  const TOGGLE = '[role=switch][data-nd-group^=\x22page:\x22]';
  const PRESSED = '[data-nd-action*=\x22#\x22], [role=switch][data-nd-group*=\x22#\x22]';
  const hookOf = (control) => control.getAttribute('data-nd-action') || control.getAttribute('data-nd-group');
  const activate = (control) => {
    const surface = control.closest(SURFACE);
    const hook = hookOf(control);
    if (!surface || !hook) return;
    const prefix = surface.id.slice('noctua-'.length) + '-';
    const typed = [];
    for (const field of surface.querySelectorAll('input[name], textarea[name]')) {
      const name = field.getAttribute('name');
      if (name.startsWith(prefix)) typed.push(encodeURIComponent(name.slice(prefix.length)) + '=' + encodeURIComponent(field.value));
    }
    say(['activate', hook, ...typed].join(' '));
  };
  document.addEventListener('click', (event) => {
    const pressed = event.target instanceof Element ? event.target.closest(PRESSED) : null;
    if (pressed) {
      activate(pressed);
      return;
    }
    const control = event.target instanceof Element ? event.target.closest('[data-nd-action]') : null;
    if (control) say('action ' + control.getAttribute('data-nd-action'));
    const toggle = !control && event.target instanceof Element ? event.target.closest(TOGGLE) : null;
    if (toggle) say('action ' + toggle.getAttribute('data-nd-group'));
    const tab = event.target instanceof Element ? event.target.closest('#noctua-drawer .nd-tab') : null;
    if (tab) say('choose pages ' + tab.getAttribute('data-nd-value'));
  });
  let since = performance.now();
  let armed = null;
  let pressed = null;
  const dwell = () => {
    const over = document.getElementById('noctua-over');
    return over ? parseInt(over.getAttribute('data-noctua-answer-after'), 10) : NaN;
  };
  const asked = (element) => {
    const root = element instanceof Element ? element.closest('#noctua-over [data-nd-dialog]') : null;
    return root ? root.getAttribute('data-nd-dialog') : null;
  };
  const begins = (event) => {
    const name = asked(event.target);
    armed = event.isTrusted && !event.repeat && performance.now() - since >= dwell() ? name : null;
    if (name !== null && armed === null && ['Enter', ' ', 'Escape'].includes(event.key)) event.preventDefault();
  };
  document.addEventListener('keydown', begins, true);
  document.addEventListener('pointerdown', begins, true);
  const refuse = (event) => {
    event.preventDefault();
    event.stopPropagation();
  };
  document.addEventListener('click', (event) => {
    const name = asked(event.target);
    const control = name === null ? null : event.target.closest('.nd-dialog-confirm, .nd-dialog-decline');
    if (!control) return;
    if (!event.isTrusted || armed !== name) refuse(event);
    else pressed = [name, control.matches('.nd-dialog-confirm') ? 'confirm' : 'decline'];
  }, true);
  document.addEventListener('cancel', (event) => {
    const name = asked(event.target);
    if (name === null) return;
    if (!event.isTrusted || armed !== name) refuse(event);
    else pressed = [name, 'decline'];
  }, true);
  const reask = () => {
    const region = document.getElementById('noctua-over');
    if (!region || !window.noctua.release || !window.noctua.enhance) return;
    if (!region.querySelector('[data-nd-dialog][data-nd-shown=true]') || region.querySelector('dialog[open]')) return;
    window.noctua.release(region);
    window.noctua.enhance(region);
    since = performance.now();
  };
  document.addEventListener('nd-dialog-close', (event) => {
    const own = pressed;
    pressed = null;
    armed = null;
    const { name, answer } = event.detail;
    if (typeof name !== 'string' || !name.startsWith('confirm-')) return;
    if (own && own[0] === name && own[1] === answer) say('answer ' + name.slice(8) + ' ' + answer);
    else setTimeout(reask, 0);
    settle();
  });
  document.addEventListener('input', (event) => {
    const area = event.target;
    if (area instanceof HTMLTextAreaElement && area.matches('.nd-prompt-input')) say('draft ' + area.value);
  });
  const activeOf = (named) => {
    const list = named ? document.getElementById(named) : null;
    const option = list ? list.querySelector('[data-nd-active=true]') : null;
    return option ? option.getAttribute('data-nd-value') : null;
  };
  document.addEventListener('nd-prompt-send', (event) => {
    const area = event.target instanceof Element ? event.target.querySelector('.nd-prompt-input') : null;
    const active = activeOf(area ? area.getAttribute('aria-controls') : null);
    say(active === null ? 'send' : 'send ' + active);
  });
  document.addEventListener('nd-key-capture-change', (event) => {
    const { name, value } = event.detail;
    if (typeof name === 'string' && typeof value === 'string') say(value ? 'capture ' + name + ' ' + value : 'capture ' + name);
  });
  const flowSaid = (act) => (event) => {
    const { name, draft } = event.detail;
    if (typeof name !== 'string' || !Array.isArray(draft)) return;
    say(['flow', name, act, ...draft.map(([control, text]) => encodeURIComponent(control) + '=' + encodeURIComponent(text))].join(' '));
  };
  document.addEventListener('nd-task-flow-draft', flowSaid('draft'));
  document.addEventListener('nd-task-flow-finish', flowSaid('finish'));
  document.addEventListener('nd-task-flow-go', (event) => {
    const { name, task } = event.detail;
    if (typeof name === 'string' && Number.isInteger(task)) say('flow ' + name + ' go ' + task);
  });
  document.addEventListener('nd-option-choose', (event) => {
    if (event.detail.value !== null) say('choose ' + event.detail.name + ' ' + event.detail.value);
  });
  document.addEventListener('nd-option-active', (event) => {
    if (event.detail.value !== null) say('active ' + event.detail.name + ' ' + event.detail.value);
  });
  const PAGE_BOXES = '[data-noctua-scrolls]';
  const SETTLES = 150;
  const placed = new WeakMap();
  const settling = new WeakMap();
  let scrolls = {};
  const topOf = (element) => Math.max(0, Math.round(element.scrollTop));
  const putBox = (element) => {
    element.style.overflowAnchor = 'none';
    const page = element.getAttribute('data-noctua-scrolls');
    const to = scrolls[page] || 0;
    const held = placed.get(element);
    if (held && held.page === page && (held.moving || (held.to === to && held.at === to))) return;
    if (held && held.page !== page) clearTimeout(settling.get(element));
    element.scrollTop = to;
    placed.set(element, { page, to, at: topOf(element), moving: false });
  };
  document.addEventListener('scroll', (event) => {
    const element = event.target instanceof Element && event.target.matches(PAGE_BOXES) ? event.target : null;
    if (!element) return;
    const held = placed.get(element);
    if (held && !held.moving && held.page === element.getAttribute('data-noctua-scrolls') && held.at === topOf(element)) return;
    placed.set(element, { ...(held || { page: null, to: null, at: null }), moving: true });
    clearTimeout(settling.get(element));
    settling.set(element, setTimeout(() => {
      const page = element.getAttribute('data-noctua-scrolls');
      if (page === null) return;
      const at = topOf(element);
      placed.set(element, { page, to: at, at, moving: false });
      say('scroll ' + page + ' ' + at);
    }, SETTLES));
  }, true);
  window.addEventListener('resize', () => { for (const element of document.querySelectorAll(PAGE_BOXES)) putBox(element); }, true);
  const regionOf = (element) => element.closest('#noctua-drawer') ? 'drawer'
    : element.closest('#noctua-sidebar') ? 'sidebar'
      : element.closest('footer .nd-footer-line[data-nd-kind=prompt]') ? 'prompt'
        : element.closest('footer .nd-footer-line[data-nd-kind=info]') ? 'info'
          : element.closest('footer .nd-footer-line[data-nd-kind=modeline]') ? 'modeline'
            : element.closest('#noctua-workspace') ? 'workspace' : null;
  let drawing = false;
  let wanted = null;
  const FLOWS = '[data-nd-task-flow]';
  const TASK = 'data-nd-current';
  document.addEventListener('focusin', (event) => {
    if (event.relatedTarget instanceof Element && event.relatedTarget.closest('#noctua-over dialog')) return;
    const region = event.target instanceof Element ? regionOf(event.target) : null;
    if (region) {
      wanted = region;
      say('focus ' + region);
    }
  });
  document.addEventListener('focusout', (event) => {
    if (drawing) return;
    if (event.target instanceof Element && event.target.closest('#noctua-over dialog')) return;
    setTimeout(() => {
      const active = document.activeElement;
      if (active && active !== document.body) return;
      wanted = 'workspace';
      say('focus workspace');
    }, 0);
  });
  const TARGET = /^[A-Za-z0-9._:\/-]{1,64}$/;
  const targetOf = (element) => {
    const word = element.getAttribute('data-nd-action') || element.getAttribute('data-nd-value')
      || (element.matches(TOGGLE) ? element.getAttribute('data-nd-group') : null);
    return word && TARGET.test(word) ? word : null;
  };
  let hovered = null;
  const hover = (target) => {
    if (target === hovered) return;
    hovered = target;
    say(target === null ? 'hover' : 'hover ' + target);
  };
  document.addEventListener('pointerover', (event) => {
    const element = event.target instanceof Element ? event.target.closest('[data-nd-action], [data-nd-value], ' + TOGGLE) : null;
    hover(element ? targetOf(element) : null);
  });
  document.documentElement.addEventListener('pointerleave', () => hover(null));
  const partOf = (where) => where === 'prompt'
    ? document.querySelector('footer .nd-prompt-input')
    : where === 'drawer' || where === 'sidebar'
      ? document.querySelector('#noctua-' + where + ' [role=listbox][tabindex]')
        || document.querySelector('#noctua-' + where + ' [role=toolbar] button')
      : where === 'modeline' ? document.querySelector('footer .nd-footer-line[data-nd-kind=modeline] button')
        : where === 'info' ? document.querySelector('footer .nd-footer-line[data-nd-kind=info] .nd-footer-line-toggle')
          : where === 'workspace' ? document.querySelector('#noctua-workspace[tabindex]')
            : null;
  const takes = (element) => element !== null && !element.closest('[inert], [hidden]');
  const TAKERS = '[tabindex], a[href], button:enabled, input:enabled, select:enabled, textarea:enabled';
  const keeps = (element) => takes(element) && element.matches(TAKERS) && element.getClientRects().length > 0;
  const keyboardAt = () => {
    const active = document.activeElement;
    return active && active !== document.body ? regionOf(active) || 'workspace' : 'workspace';
  };
  const place = (where) => {
    const active = document.activeElement;
    const element = partOf(where);
    if (where === 'workspace') {
      if (active && active !== document.body && active.closest('#noctua-workspace') && keeps(active)) return;
      if (keeps(element)) element.focus();
      else if (active && active !== document.body) active.blur();
      return;
    }
    if (!takes(element)) {
      say('focus ' + keyboardAt());
      return;
    }
    if (active !== element) element.focus();
  };
  const settle = () => {
    if (wanted === null || document.querySelector('#noctua-over dialog[open]')) return;
    const active = document.activeElement;
    if (active && active !== document.body && keeps(active) && regionOf(active) === wanted) return;
    place(wanted);
  };
  const within = (where) => where === 'prompt'
    ? document.querySelector('footer')
    : where === 'drawer' || where === 'sidebar' ? document.getElementById('noctua-' + where) : null;
  const named = (word, inside) => {
    const root = inside || document.getElementById('noctua');
    if (word === null || !root) return null;
    for (const element of root.querySelectorAll('[data-nd-action], [data-nd-value]')) {
      if (element.getAttribute('data-nd-action') === word || element.getAttribute('data-nd-value') === word) return element;
    }
    for (const element of root.querySelectorAll(TOGGLE)) {
      if (element.getAttribute('data-nd-group') === word) return element;
    }
    return null;
  };
  const STAMPS = [['hover', 'data-nd-seat-hover'], ['focus', 'data-nd-seat-focus'], ['active', 'data-nd-seat-active'], ['drag', 'data-nd-seat-drag'], ['option', 'data-nd-seat-option']];
  const NATIVE = { hover: ':hover', focus: ':focus-within', active: ':active', drag: null, option: '[data-nd-active=true]' };
  const LOOKS = ['background-color', 'color', 'outline-style', 'outline-color', 'outline-width', 'box-shadow', 'border-top-color', 'border-left-color', 'border-right-color', 'text-decoration-line', 'opacity'];
  let keys = null;
  let labels = new Map();
  try {
    Object.defineProperty(navigator, 'keyboard', {
      configurable: true,
      value: Object.freeze({ getLayoutMap: () => Promise.resolve(new Map(labels)) }),
    });
  } catch (_) {}
  let held = false;
  let sawDown = false;
  let told = 0;
  const LATE = 250;
  let downs = [false, false, false, false];
  const SUPER = ['MetaLeft', 'MetaRight', 'OSLeft', 'OSRight'];
  let superDown = false;
  const flags = (event) => [event.ctrlKey, event.altKey, event.shiftKey, event.metaKey || superDown];
  const modifier = (code) => ['Control', 'Alt', 'Shift', 'Meta', 'OS'].some((name) => code.startsWith(name));
  const holds = () => keys.mods.every((on, at) => !on || downs[at]);
  const release = () => { if (held) { held = false; sawDown = false; say('leader up'); } };
  const listening = (event) => event.target instanceof Element && event.target.closest('[data-nd-key-capture][data-nd-listening]') !== null;
  window.addEventListener('keydown', (event) => {
    if (SUPER.includes(event.code)) superDown = true;
    downs = flags(event);
    if (keys && held && holds()) sawDown = true;
    if (!keys || event.isComposing || event.keyCode === 229 || modifier(event.code) || listening(event)) return;
    if (event.code === keys.code && holds()) {
      event.preventDefault();
      if (!held && !event.repeat && downs.every((on, at) => on === keys.mods[at])) { held = true; sawDown = true; say('leader down'); }
      return;
    }
    if (held && holds()) {
      event.preventDefault();
      event.stopPropagation();
      say('key held ' + event.code + ' ' + (downs[keys.chord] ? '1' : '0'));
      return;
    }
    release();
    const target = event.target instanceof Element ? event.target : null;
    const plain = !event.ctrlKey && !event.altKey && !event.metaKey && !event.shiftKey;
    if (!plain || !target) return;
    if (event.code === 'Escape' && (target.closest('#noctua-drawer') || target.getAttribute('aria-controls') === 'commands')) {
      event.preventDefault();
      say('escape');
    } else if (keys.menu.includes(event.code) && target.closest('[data-nd-option-list=leader]')) {
      event.preventDefault();
      event.stopPropagation();
      say('key menu ' + event.code);
    }
  }, true);
  window.addEventListener('keyup', (event) => {
    if (SUPER.includes(event.code)) superDown = false;
    downs = flags(event);
    if (held && sawDown && !holds()) release();
  }, true);
  const drawn = new Map();
  const regions = () => [document.querySelector('footer'), document.getElementById('noctua-drawer'), document.getElementById('noctua-sidebar'), document.getElementById('noctua-over'), document.getElementById('noctua-workspace')];
  for (const region of regions()) if (region) drawn.set(region.id || region.localName, region.cloneNode(true));
  const alike = (one, other) => one.nodeType === other.nodeType && one.nodeName === other.nodeName
    && (one.nodeName !== 'INPUT' || one.getAttribute('name') === other.getAttribute('name'));
  const bring = (live, was, next) => {
    for (const { name, value } of Array.from(next.attributes)) {
      if (was.getAttribute(name) !== value) live.setAttribute(name, value);
    }
    for (const { name } of Array.from(was.attributes)) {
      if (!next.hasAttribute(name)) live.removeAttribute(name);
    }
    if (next.localName === 'textarea') return;
    const lives = Array.from(live.childNodes);
    const before = was.childNodes;
    const after = next.childNodes;
    for (let at = 0; at < after.length; at += 1) {
      const one = after[at];
      const old = before[at];
      const here = lives[at];
      if (old && here && alike(old, one) && alike(here, one)) {
        if (one.nodeType === Node.ELEMENT_NODE) bring(here, old, one);
        else if (old.nodeValue !== one.nodeValue) here.nodeValue = one.nodeValue;
      } else if (old && here) {
        live.replaceChild(one.cloneNode(true), here);
      } else {
        live.insertBefore(one.cloneNode(true), lives[before.length] || null);
      }
    }
    for (let at = after.length; at < before.length; at += 1) {
      if (lives[at]) lives[at].remove();
    }
    if (next.hasAttribute('data-noctua-whole') && was.getAttribute('data-noctua-whole') !== next.getAttribute('data-noctua-whole')) live.scrollTop = 0;
  };
  window.noctua = {
    draw(markup) {
      const template = document.createElement('template');
      template.innerHTML = markup;
      const next = template.content.firstElementChild;
      if (!next) return;
      const key = next.id || next.localName;
      const region = next.id ? document.getElementById(next.id) : document.querySelector(next.localName);
      if (!region || !drawn.has(key)) return;
      const before = document.activeElement;
      const inside = before !== null && before !== document.body && region.contains(before);
      const held = inside ? regionOf(before) : null;
      const lined = inside && key === 'noctua-over' && !before.closest('dialog');
      const asking = key === 'noctua-over' && region.querySelector('dialog[open]') !== null;
      const tasks = inside && before !== region
        ? new Map(Array.from(region.querySelectorAll(FLOWS)).map((flow) => [flow.getAttribute('data-nd-task-flow'), flow.getAttribute(TASK)]))
        : null;
      drawing = true;
      if (window.noctua.release) window.noctua.release(region);
      bring(region, drawn.get(key), next);
      drawn.set(key, next);
      if (window.noctua.enhance) window.noctua.enhance(region);
      for (const holder of document.querySelectorAll('[aria-activedescendant]')) {
        if (!document.getElementById(holder.getAttribute('aria-activedescendant'))) holder.removeAttribute('aria-activedescendant');
      }
      drawing = false;
      if (key === 'noctua-over') since = performance.now();
      if (tasks) {
        for (const flow of region.querySelectorAll(FLOWS)) {
          const was = tasks.get(flow.getAttribute('data-nd-task-flow'));
          if (was === flow.getAttribute(TASK)) continue;
          const active = document.activeElement;
          const lost = !active || active === document.body || !keeps(active);
          const heading = flow.querySelector(':scope > .nd-task-flow-body > .nd-task-flow-task > .nd-task-flow-heading');
          if ((was === undefined || lost || flow.contains(active)) && keeps(heading)) {
            heading.focus();
            break;
          }
        }
      }
      const after = document.activeElement;
      if (held && (!after || !keeps(after))) {
        const part = partOf(held);
        if (keeps(part)) part.focus();
      }
      if (key === 'noctua-over' && (inside || asking) && !region.querySelector('dialog[open]')) {
        const control = lined ? region.querySelector('.nd-message-bar [data-nd-action]') : null;
        if (!keeps(control)) settle();
        else if (document.activeElement !== control) control.focus();
      }
    },
    shown() { since = performance.now(); },
    unseen() { document.fonts.ready.then(() => requestAnimationFrame(() => requestAnimationFrame(() => say('drew')))); },
    root(lang, mode) {
      document.documentElement.setAttribute('lang', lang);
      document.documentElement.setAttribute('data-theme', mode);
    },
    asks() { reask(); },
    draft(text) {
      const area = document.querySelector('footer .nd-prompt-input');
      if (!area || area.value === text || area.closest('[data-nd-composing]')) return;
      area.value = text;
    },
    keys(told) {
      keys = told;
      labels = new Map(Object.entries((told && told.labels) || {}));
      if (window.noctua.relabel) window.noctua.relabel();
    },
    held() {
      if (!keys) return;
      held = true;
      sawDown = holds();
      const hold = ++told;
      if (!sawDown) setTimeout(() => { if (held && !sawDown && hold === told) release(); }, LATE);
    },
    away() { downs = [false, false, false, false]; superDown = false; held = false; sawDown = false; },
    focus(where) {
      wanted = where;
      if (document.querySelector('#noctua-over dialog[open]')) return;
      place(where);
    },
    scrolled(told) {
      scrolls = told;
      for (const element of document.querySelectorAll(PAGE_BOXES)) putBox(element);
    },
    seats(told) {
      const seat = window.noctua.seat;
      if (!seat) return;
      const kept = new Set(told.map((one) => one.seat));
      for (const [, name] of STAMPS) {
        for (const element of document.querySelectorAll('[' + name + ']')) {
          for (const id of element.getAttribute(name).split(' ')) if (id && !kept.has(id)) seat.clear(id);
        }
      }
      for (const one of told) {
        seat.hover(one.seat, named(one.hover));
        const chosen = named(one.selection, within(one.part));
        const option = chosen && chosen.matches('.nd-option-item') ? chosen : null;
        seat.option(one.seat, option);
        seat.focus(one.seat, (option ? option.closest('[role=listbox][tabindex]') : chosen) || partOf(one.part));
        seat.drag(one.seat, named(one.drag));
      }
    },
    witness() {
      const root = document.getElementById('noctua');
      if (!root) return;
      root.getBoundingClientRect();
      const ending = document.getAnimations()
        .filter((one) => one.effect && Number.isFinite(one.effect.getComputedTiming().endTime))
        .map((one) => one.finished.catch(() => null));
      Promise.race([Promise.all(ending), new Promise((done) => setTimeout(done, 1000))])
        .then(() => window.noctua.witnessed(root));
    },
    witnessed(root) {
      const bit = (held) => (held ? '1' : '0');
      const rendered = (element) => {
        const box = element.getBoundingClientRect();
        return box.width > 0 && box.height > 0
          && !element.closest('[hidden], [inert], [aria-hidden=true]')
          && getComputedStyle(element).visibility !== 'hidden';
      };
      const clipped = (element, across) => {
        for (let at = element.parentElement; at && at !== root.parentElement; at = at.parentElement) {
          const style = getComputedStyle(at);
          if ((across ? style.overflowX : style.overflowY) !== 'visible') return true;
        }
        return false;
      };
      const viewport = window.visualViewport;
      const width = viewport ? viewport.width : window.innerWidth;
      const height = viewport ? viewport.height : window.innerHeight;
      let fits = true;
      for (const element of [root, ...root.querySelectorAll('*')]) {
        if (!rendered(element)) continue;
        const box = element.getBoundingClientRect();
        if ((box.left < -0.5 || box.right > width + 0.5) && !clipped(element, true)) fits = false;
        if ((box.top < -0.5 || box.bottom > height + 0.5) && !clipped(element, false)) fits = false;
      }
      const asking = document.querySelector('#noctua-over dialog[open]');
      for (const element of asking ? [asking, ...asking.querySelectorAll('*')] : []) {
        if (rendered(element) && element.scrollWidth - element.clientWidth > 1) fits = false;
      }
      const inside = (box, outer) => box.left >= outer.left - 0.5 && box.top >= outer.top - 0.5
        && box.right <= outer.right + 0.5 && box.bottom <= outer.bottom + 0.5;
      const whole = (element) => {
        const box = element.getBoundingClientRect();
        if (!inside(box, { left: 0, top: 0, right: width, bottom: height })) return false;
        for (let at = element.parentElement; at && at !== document.documentElement; at = at.parentElement) {
          const style = getComputedStyle(at);
          if (style.overflowX === 'visible' && style.overflowY === 'visible') continue;
          if (!inside(box, at.getBoundingClientRect())) return false;
        }
        return true;
      };
      const lines = Array.from(root.querySelectorAll('footer .nd-footer-line')).filter(rendered).every(whole);
      const least = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--noctua-target-min'));
      let reachable = least > 0;
      for (const control of root.querySelectorAll('button, textarea, input, select, a[href], [role=option], [role=tab], [role=button]')) {
        if (!rendered(control)) continue;
        const box = control.getBoundingClientRect();
        if (box.width < least - 0.5 || box.height < least - 0.5) reachable = false;
      }
      const SCROLLS = ['auto', 'scroll'];
      const stops = (element) => [element, ...element.querySelectorAll('*')].some((one) => one.tabIndex >= 0 && rendered(one));
      for (const element of [root, ...root.querySelectorAll('*')]) {
        if (!rendered(element)) continue;
        const style = getComputedStyle(element);
        const scrolls = (SCROLLS.includes(style.overflowY) && element.scrollHeight - element.clientHeight > 1)
          || (SCROLLS.includes(style.overflowX) && element.scrollWidth - element.clientWidth > 1);
        if (scrolls && !stops(element)) reachable = false;
      }
      const placeOf = (element) => regionOf(element)
        || (element.closest('#noctua-over dialog') ? 'question'
          : element.closest('#noctua-over .nd-message-bar') ? 'alert' : 'elsewhere');
      const active = document.activeElement;
      const keyboard = !active || !keeps(active) ? '-' : placeOf(active);
      const holds = (part) => part !== null && Array.from(part.querySelectorAll('*')).some(rendered);
      const shows = [['footer', document.querySelector('footer')], ['drawer', document.getElementById('noctua-drawer')],
        ['sidebar', document.getElementById('noctua-sidebar')], ['workspace', document.getElementById('noctua-workspace')],
        ['alert', document.querySelector('#noctua-over .nd-message-bar')], ['question', document.querySelector('#noctua-over dialog[open]')]]
        .filter(([, part]) => holds(part)).map(([word]) => word);
      const look = (element) => [element, element.nextElementSibling, element.parentElement].map((one) => {
        if (!one) return '';
        const style = getComputedStyle(one);
        return LOOKS.map((name) => style.getPropertyValue(name)).join('|');
      }).join('/');
      const seen = [];
      let styled = true;
      for (const [state, name] of STAMPS) {
        for (const element of root.querySelectorAll('[' + name + ']')) {
          for (const id of element.getAttribute(name).split(' ').filter(Boolean)) {
            const deeper = Array.from(element.querySelectorAll('[' + name + ']'))
              .some((inner) => inner.getAttribute(name).split(' ').includes(id));
            if (deeper) continue;
            seen.push(id + ':' + state + ':' + (targetOf(element) || placeOf(element)));
            if (NATIVE[state] === null || element.matches(NATIVE[state])) continue;
            const value = element.getAttribute(name);
            const still = [element, element.nextElementSibling, element.parentElement].filter(Boolean);
            const moving = still.map((one) => one.style.transition);
            for (const one of still) one.style.transition = 'none';
            const stamped = look(element);
            element.removeAttribute(name);
            const bare = look(element);
            element.setAttribute(name, value);
            look(element);
            still.forEach((one, at) => { one.style.transition = moving[at]; });
            if (stamped === bare) styled = false;
          }
        }
      }
      const open = document.querySelector('#noctua-over dialog[open]');
      const confirming = open ? open.querySelector('.nd-dialog-confirm') : null;
      const holder = open ? open.closest('#noctua-over [data-nd-dialog]') : null;
      const serial = holder ? holder.getAttribute('data-nd-dialog').slice(8) : '';
      const middle = confirming && /^[0-9]{1,19}$/.test(serial) ? confirming.getBoundingClientRect() : null;
      const marked = open && open.querySelector('.nd-dialog-mark') ? '!' : '';
      const question = middle ? serial + marked + '@' + Math.round(middle.left + middle.width / 2) + ','
        + Math.round(middle.top + middle.height / 2) : '-';
      const pressable = Array.from(root.querySelectorAll(SURFACE + ' :is(' + PRESSED + ')')).filter(rendered).map((one) => {
        const box = one.getBoundingClientRect();
        return hookOf(one) + '@' + Math.round(box.left + box.width / 2) + ',' + Math.round(box.top + box.height / 2);
      });
      const middleOf = (one) => {
        const box = one.getBoundingClientRect();
        return Math.round(box.left + box.width / 2) + ',' + Math.round(box.top + box.height / 2);
      };
      const PAGES = 'section[data-noctua-page]';
      const beside = (page) => {
        const column = page.querySelector('[data-noctua-whole]');
        if (!column) return '';
        if (!rendered(column)) return ':-';
        const start = column.firstElementChild;
        return ':' + bit(whole(column) && start !== null && whole(start));
      };
      const scrolled = (page) => {
        const column = page.querySelector('[data-noctua-whole]');
        if (!column || !rendered(column)) return '';
        return ':' + Math.round(column.scrollTop) + ':' + Math.max(0, Math.round(column.scrollHeight - column.clientHeight));
      };
      const paged = Array.from(root.querySelectorAll(PAGES)).filter(rendered)
        .map((one) => one.id.slice('noctua-page-'.length) + ':' + one.getAttribute('data-noctua-page') + beside(one) + scrolled(one));
      const drew = (capture) => {
        const recorded = capture.querySelector(':scope > input[type=hidden]');
        return (capture.hasAttribute('data-nd-captured') && recorded ? '/' + recorded.value : '')
          + (capture.getAttribute('data-nd-refused') === 'true' ? '=refused' : '')
          + (capture.hasAttribute('data-nd-listening') ? '=listening' : '');
      };
      const pageable = [...Array.from(root.querySelectorAll(PAGES + ' :is([role=option][data-nd-value], [data-nd-action^=\x22page:\x22], ' + TOGGLE + ', .nd-key-capture-control)'))
        .filter(rendered).map((one) => {
          const list = one.closest('[role=listbox]');
          const capture = one.closest('[data-nd-key-capture]');
          const found = one.matches('[role=option]')
            ? (list ? list.id : '') + '=' + one.getAttribute('data-nd-value') + (one.getAttribute('aria-selected') === 'true' ? '*' : '')
            : one.matches('.nd-key-capture-control') && capture ? 'capture=' + capture.getAttribute('data-nd-key-capture') + '=' + capture.getAttribute('data-nd-value') + drew(capture)
              : one.matches(TOGGLE) ? one.getAttribute('data-nd-group') + (one.getAttribute('aria-checked') === 'true' ? '*' : '')
                : one.getAttribute('data-nd-action');
          return found + '@' + middleOf(one);
        }),
        ...Array.from(root.querySelectorAll(PAGES + ' .nd-task-flow-heading')).filter(rendered).map((one) => {
          const flow = one.closest(FLOWS);
          return 'task=' + (flow ? flow.getAttribute('data-nd-task-flow') + ':' + flow.getAttribute(TASK) : '-')
            + (one === document.activeElement ? '*' : '') + '@' + middleOf(one);
        }),
        ...[document.activeElement].filter((one) => one instanceof Element && one.closest(PAGES) && one.matches('[data-nd-action^=\x22page:\x22]') && rendered(one))
          .map((one) => 'focus=' + one.getAttribute('data-nd-action') + '@' + middleOf(one)),
        ...Array.from(root.querySelectorAll('footer .nd-prompt-send')).filter(rendered).map((one) => 'send@' + middleOf(one)),
        ...Array.from(root.querySelectorAll('#noctua-over[data-noctua-alert] .nd-message-bar [data-nd-action]')).filter(rendered)
          .map((one) => 'alert=' + one.closest('#noctua-over').getAttribute('data-noctua-alert') + ':' + one.getAttribute('data-nd-action')
            + ':' + (one.closest('.nd-message-bar').hasAttribute('data-nd-deadline') ? '1' : '0') + '@' + middleOf(one))];
      const hex = (text) => Array.from(text).map((one) => one.codePointAt(0).toString(16)).join('.');
      const labelled = [
        ...Array.from(root.querySelectorAll('[data-nd-option-list=leader] [role=option][data-nd-value]')).filter(rendered)
          .map((one) => { const cap = one.querySelector('.nd-option-item-shortcut'); return 'menu:' + one.getAttribute('data-nd-value') + '=' + hex(cap ? cap.textContent : ''); }),
        ...Array.from(root.querySelectorAll(PAGES + ' [data-nd-key-capture]')).filter(rendered)
          .map((one) => 'capture:' + one.getAttribute('data-nd-key-capture') + '=' + Array.from(one.querySelectorAll('kbd[data-nd-code]'))
            .filter((cap) => !cap.closest('.nd-key-capture-taken')).map((cap) => hex(cap.textContent)).join('+')),
        ...Array.from(root.querySelectorAll(PAGES + ' [data-noctua-warned]')).filter(rendered)
          .map((one) => 'warned:' + one.getAttribute('data-noctua-warned') + '=' + one.querySelectorAll('.nd-message-bar').length),
        ...Array.from(root.querySelectorAll(PAGES + ' [data-noctua-labels]')).filter(rendered).map(() => 'labels:page=us'),
      ];
      const rooted = document.documentElement.getAttribute('lang') + '/' + document.documentElement.getAttribute('data-theme');
      const boxes = Array.from(root.querySelectorAll(PAGE_BOXES)).filter(rendered)
        .map((one) => one.getAttribute('data-noctua-scrolls') + '@' + topOf(one));
      say(['seen', window.innerWidth, window.innerHeight, bit(fits), bit(lines), bit(reachable), bit(styled), keyboard,
        shows.length ? shows.join(',') : '-', question, pressable.length ? pressable.join(';') : '-', rooted,
        paged.length ? paged.join(',') : '-', pageable.length ? pageable.join(';') : '-',
        boxes.length ? boxes.join(',') : '-', labelled.length ? labelled.join(';') : '-', ...seen].join(' '));
    },
  };
})();";

/// The module that hands the prompt, the lists, the drawers, the tabs rail
/// and the controls rail to the design system's scripts — the prompt's block
/// cursor, a list's walk, a drawer's `inert` and its focus given back when it
/// shuts around it, a strip's roles and its arrows, and a toolbar's one tab
/// stop — and hands `window.noctua` the same calls for a part a draw put in
/// the page, the call that takes a list's and a strip's behaviour back
/// before a draw changes them, and the design system's five calls that write
/// a seat's hover, focus, drag and place in a list and take a seat off the
/// page (`seats.js`);
/// and what stands over the interface to `dialog.js`, which opens a question
/// shown, puts the keyboard on declining and says how it closed, and to
/// `message-bar.js`, which counts the alert line down to its deadline — both
/// taken back before a draw, so an element a draw turns from the line into a
/// question, or back, is handed to the script of what it became; and a flow
/// of small tasks to `task-flow.js`, which says every change a person makes in
/// it, and moves the keyboard to its current task's heading when that task is
/// pressed in its list — **the heading a draw that changes the task moves the
/// keyboard to is the window's own draw's** ([`SCRIPT`]), since the window
/// draws the new task and puts the keyboard back before the script would look.
///
/// A drawer's behaviour is never taken back, so where the focus came into it
/// from is still known when a draw collapses it — nor a flow's, so what it
/// learned of the controls that hold a secret is kept when a draw changes its
/// task.
pub const ENHANCES: &str = r#"
import { enhancePrompts } from "./dist/prompt.js";
enhancePrompts();
import { enhanceOptionLists, releaseOptionLists } from "./dist/option-list.js";
enhanceOptionLists();
import { enhanceDrawers } from "./dist/drawer.js";
import { enhanceTabs, releaseTabs } from "./dist/tabs.js";
import { enhanceRoving } from "./dist/roving.js";
import { seatHover, seatFocus, seatDrag, seatOption, clearSeat } from "./dist/seats.js";
import { enhanceDialogs, releaseDialogs } from "./dist/dialog.js";
import { enhanceMessageBars, releaseMessageBars } from "./dist/message-bar.js";
import { enhanceKeyCaptures, releaseKeyCaptures } from "./dist/key-capture.js";
enhanceKeyCaptures();
import { enhanceTaskFlows } from "./dist/task-flow.js";
enhanceTaskFlows();
window.noctua.relabel = () => enhanceKeyCaptures();
window.noctua.enhance = (root) => { enhancePrompts(root); enhanceOptionLists(root); enhanceDrawers(root); enhanceTabs(root); enhanceRoving(root); enhanceMessageBars(root); enhanceDialogs(root); enhanceKeyCaptures(root); enhanceTaskFlows(root); };
window.noctua.release = (root) => { releaseOptionLists(root); releaseTabs(root); releaseDialogs(root); releaseMessageBars(root); releaseKeyCaptures(root); };
window.noctua.seat = { hover: seatHover, focus: seatFocus, drag: seatDrag, option: seatOption, clear: clearSeat };"#;

/// The document, in `locale` and `theme`, its footer `footer`, as the
/// webview is handed it.
///
/// **Its root element is written here and its content as `rsx!`**, which
/// renders the elements inside a document and not the document's own; the
/// root's attributes are the theme's, each a word of the design system's
/// closed set, so none needs escaping.
#[must_use]
pub fn document(locale: nc_catalog::Locale, theme: Theme, footer: &View) -> String {
    let rendered = dioxus_ssr::render_element(rsx! {
        Document { sheets: theme.sheets(), footer: footer.clone() }
    });
    let [(mode, mode_value), (palette, palette_value)] = theme.attributes();
    format!(
        "<!doctype html><html lang=\"{}\" {mode}=\"{mode_value}\" \
         {palette}=\"{palette_value}\">{rendered}</html>",
        locale.tag()
    )
}

/// The document's markup: its head, saying its policy and linking `sheets`
/// of the design system and then the interface's sheet, and the interface's
/// root, filling the window in one column — a row holding the sidebar at its
/// start and the workspace area, holding nothing until a state shows a
/// surface in it (`crate::surface::TheWorkspace`), then the footer and
/// the drawer below it, and last what stands over them, the alert line at
/// the very bottom (`crate::over`) — then the page's script and the module that enhances
/// the prompt. **The row and the workspace area take what the footer and the
/// drawer leave**, and the row hides what overflows it, so a sidebar's list
/// scrolls inside the sidebar rather than pushing the footer out of the
/// window. **The body is the window, edge to edge**: its margin is the design
/// system's step of no space, which takes back the engine's own margin on the
/// body, Tailwind's preflight not being imported.
#[component]
fn Document(sheets: Vec<&'static str>, footer: View) -> Element {
    let linked = sheets
        .iter()
        .map(|sheet| format!("{}{sheet}", crate::assets::DIST));
    rsx! {
        head {
            meta { charset: "utf-8" }
            meta { "http-equiv": "Content-Security-Policy", content: POLICY }
            for href in linked {
                link { rel: "stylesheet", href }
            }
            link { rel: "stylesheet", href: crate::assets::SHEET }
        }
        body { class: "m-0 h-screen overflow-hidden",
            main { id: "noctua", class: "flex h-full w-full flex-col",
                div { class: "flex flex-1 overflow-hidden",
                    TheSidebar { view: crate::sidebar::View::hidden() }
                    TheWorkspace { shown: None }
                }
                TheFooter { view: footer }
                TheDrawer { view: crate::drawer::View::hidden() }
                TheOver { view: crate::over::View::default() }
            }
            script { src: crate::assets::SCRIPT }
            script { r#type: "module", src: crate::assets::ENHANCES }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_catalog::Locale;
    use nc_channel::Channel;
    use noctua_design::model::{Mode, Palette};

    use super::{ACTION, DRAFT, DREW, ENHANCES, LOADED, POLICY, SCALE, SCRIPT, document};
    use crate::assets::{Answered, answer};
    use crate::footer::{Context, View, markup, view};
    use crate::theme::Theme;

    /// A theme of each mode.
    fn themes() -> [Theme; 2] {
        [
            Theme::chosen(Mode::Light, Palette::DEFAULT, true),
            Theme::chosen(Mode::Dark, Palette::JadeVivid, false),
        ]
    }

    /// The footer of the first run, before the daemon has answered, in
    /// `locale`.
    fn footer(locale: Locale) -> View {
        view(
            None,
            Context {
                locale,
                channel: Channel::Production,
            },
        )
    }

    /// The value of every `name="…"` the document writes, in order.
    fn values<'a>(written: &'a str, name: &str) -> Vec<&'a str> {
        written
            .split(&format!(" {name}=\""))
            .skip(1)
            .filter_map(|rest| rest.split_once('"').map(|(value, _)| value))
            .collect()
    }

    /// The document is one, opening with its type, in the locale it was
    /// asked in, its root carrying the theme's mode and palette, and its
    /// scripts last in the body.
    #[test]
    fn the_document_is_one_in_its_locale_and_its_theme() {
        for locale in Locale::ALL {
            for theme in themes() {
                let written = document(*locale, theme, &footer(*locale));
                let [(_, mode), (_, palette)] = theme.attributes();
                assert!(
                    written.starts_with(&format!(
                        "<!doctype html><html lang=\"{}\" data-theme=\"{mode}\" \
                         data-palette=\"{palette}\"><head>",
                        locale.tag()
                    )),
                    "{written}"
                );
                assert_eq!(written.matches("<html").count(), 1, "{written}");
                let script = written
                    .find("<script src=\"noctua.js\"></script>")
                    .expect("the script is in it");
                let module = written
                    .find("<script type=\"module\" src=\"enhances.js\"></script>")
                    .expect("the module is in it");
                let main = written.find("<main").expect("the root is in it");
                assert!(
                    main < script && script < module,
                    "the scripts follow the root: {written}"
                );
                assert_eq!(
                    written.matches("<script").count(),
                    2,
                    "no script is written inline: {written}"
                );
                assert!(written.ends_with("</body></html>"), "{written}");
            }
        }
    }

    /// The head says its policy first and links the theme's sheets in their
    /// order, then the interface's, and links nothing else: no other
    /// stylesheet, no script and no sheet written inline.
    #[test]
    fn the_head_links_the_themes_sheets_then_the_interfaces() {
        for theme in themes() {
            let written = document(Locale::En, theme, &footer(Locale::En));
            let head = written
                .split_once("</head>")
                .map(|(head, _)| head)
                .expect("a head");
            // The page reads `&#39;` as the quote it stands for.
            assert!(
                head.contains(&format!(
                    "<head><meta charset=\"utf-8\"/><meta http-equiv=\"Content-Security-Policy\" \
                     content=\"{}\"/><link ",
                    POLICY.replace('\'', "&#39;")
                )),
                "the policy is said before anything is linked: {head}"
            );
            let mut expected: Vec<String> = theme
                .sheets()
                .iter()
                .map(|sheet| format!("{}{sheet}", crate::assets::DIST))
                .collect();
            expected.push(crate::assets::SHEET.to_owned());
            assert_eq!(values(head, "href"), expected, "{head}");
            assert_eq!(
                head.matches("<link rel=\"stylesheet\"").count(),
                expected.len(),
                "{head}"
            );
            for absent in ["<script", "<style", "src="] {
                assert!(!head.contains(absent), "the head writes {absent}: {head}");
            }
        }
    }

    /// Every address the document writes — an attribute's, and a module's
    /// the module it loads imports — is a path the custom protocol answers,
    /// relative to the document: none names a scheme or a host, and none is a
    /// path the protocol does not hold.
    #[test]
    fn every_address_is_one_the_protocol_answers() {
        for theme in themes() {
            let written = document(Locale::En, theme, &footer(Locale::En));
            let imported: Vec<&str> = ENHANCES
                .split(" from \"")
                .skip(1)
                .filter_map(|rest| rest.split_once('"').map(|(address, _)| address))
                .collect();
            assert_eq!(
                imported,
                [
                    "./dist/prompt.js",
                    "./dist/option-list.js",
                    "./dist/drawer.js",
                    "./dist/tabs.js",
                    "./dist/roving.js",
                    "./dist/seats.js",
                    "./dist/dialog.js",
                    "./dist/message-bar.js",
                    "./dist/key-capture.js",
                    "./dist/task-flow.js",
                ],
                "{written}"
            );
            let addresses: Vec<&str> = ["href", "src", "action", "srcset"]
                .iter()
                .flat_map(|name| values(&written, name))
                .chain(
                    imported
                        .iter()
                        .map(|address| address.trim_start_matches("./")),
                )
                .collect();
            assert!(addresses.len() > imported.len(), "{written}");
            for address in [crate::assets::SCRIPT, crate::assets::ENHANCES] {
                assert!(
                    addresses.contains(&address),
                    "{address} is not loaded: {written}"
                );
            }
            for address in addresses {
                assert!(
                    !address.contains(':') && !address.starts_with('/'),
                    "{address} is not relative to the document"
                );
                assert!(
                    matches!(
                        answer("GET", &format!("/{address}"), &written),
                        Answered::Found { .. }
                    ),
                    "the protocol does not answer {address}"
                );
            }
            for needle in ["http:", "https:", "url(", "@import", "noctua://"] {
                assert!(
                    !written.contains(needle),
                    "the document writes `{needle}`: {written}"
                );
            }
        }
    }

    /// The policy lets the page load a script, a sheet and a font from its
    /// own origin alone, an image from it or written inline, and nothing
    /// anywhere else; it connects, frames, submits and takes a base nowhere,
    /// and refuses every other kind of load by its default — so no inline
    /// script runs, no `eval`, and no address off the protocol is reached.
    #[test]
    fn the_policy_refuses_every_load_off_the_protocol() {
        let directives: Vec<(&str, Vec<&str>)> = POLICY
            .split(';')
            .map(|directive| {
                let mut words = directive.split_whitespace();
                (words.next().unwrap_or(""), words.collect())
            })
            .collect();
        assert_eq!(
            directives,
            [
                ("default-src", vec!["'none'"]),
                ("script-src", vec!["'self'"]),
                ("style-src", vec!["'self'"]),
                ("img-src", vec!["'self'", "data:"]),
                ("font-src", vec!["'self'"]),
                ("connect-src", vec!["'none'"]),
                ("frame-src", vec!["'none'"]),
                ("base-uri", vec!["'none'"]),
                ("form-action", vec!["'none'"]),
            ]
        );
        for loose in ["unsafe", "*", "http", "blob:", "filesystem:"] {
            assert!(!POLICY.contains(loose), "the policy admits {loose}");
        }
    }

    /// The first run shows the footer alone: the body holds a row of the
    /// sidebar's region, empty, and the workspace area, empty, then the
    /// footer — the first run's, as [`crate::footer::markup`] writes it —
    /// then the drawer's region, empty, and nothing else but the scripts.
    #[test]
    pub(crate) fn the_first_run_shows_the_footer_alone() {
        for locale in Locale::ALL {
            let first = footer(*locale);
            let written = document(*locale, themes()[0], &first);
            let body = written
                .split_once("<body class=\"m-0 h-screen overflow-hidden\">")
                .and_then(|(_, body)| body.split_once("<script"))
                .map(|(body, _)| body)
                .expect("a body");
            assert_eq!(
                body,
                format!(
                    "<main id=\"noctua\" class=\"flex h-full w-full flex-col\">\
                     <div class=\"flex flex-1 overflow-hidden\">\
                     <div id=\"noctua-sidebar\" class=\"contents\"></div>\
                     <div id=\"noctua-workspace\" class=\"flex-1 overflow-y-auto\"></div>\
                     </div>{}\
                     <div id=\"noctua-drawer\" class=\"contents\"></div>\
                     <div id=\"noctua-over\" class=\"contents\" \
                     data-noctua-answer-after=\"{}\"></div></main>",
                    markup(&first),
                    nc_catalog::DAEMON.interface_answer_after_ms
                )
            );
        }
    }

    /// Every face the design system's sheets name is asked for once, as the
    /// document is read, and a face that fails says nothing: none is then
    /// asked for while a person types, when each failure laid the page out
    /// again under the person's keys.
    #[test]
    fn every_face_the_sheets_name_is_asked_for_once_as_the_document_is_read() {
        assert!(
            SCRIPT.contains(
                "window.addEventListener('DOMContentLoaded', () => document.fonts.forEach((face) => { face.load().catch(() => {}); }));"
            ),
            "{SCRIPT}"
        );
    }

    /// The script says the page's size in CSS pixels once it loaded and at
    /// each resize, a press of a surface's control as its hook and each
    /// field of its surface — never as the action the footer's controls say —
    /// and, in what it says it shows, the mark of a question that cannot be
    /// undone and every control of a surface drawn with its middle.
    #[test]
    fn the_script_says_its_size_and_a_press_of_a_surfaces_control() {
        for said in [
            "const viewport = () => say('viewport ' + window.innerWidth + ' ' + \
             window.innerHeight);",
            "const pressed = event.target instanceof Element ? event.target.closest(PRESSED) : \
             null;\n    if (pressed) {\n      activate(pressed);\n      return;\n    }",
            "say(['activate', hook, ...typed].join(' '));",
            "typed.push(encodeURIComponent(name.slice(prefix.length)) + '=' + \
             encodeURIComponent(field.value));",
            "const PRESSED = '[data-nd-action*=\\x22#\\x22], \
             [role=switch][data-nd-group*=\\x22#\\x22]';",
            "const marked = open && open.querySelector('.nd-dialog-mark') ? '!' : '';",
            "if (!keys || event.isComposing || event.keyCode === 229 || modifier(event.code) || \
             listening(event)) return;",
            "event.target.closest('[data-nd-key-capture][data-nd-listening]') !== null;",
            "say(value ? 'capture ' + name + ' ' + value : 'capture ' + name);",
            "document.documentElement.setAttribute('lang', lang);",
            "document.documentElement.setAttribute('data-theme', mode);",
            "shows.length ? shows.join(',') : '-', question, pressable.length ? \
             pressable.join(';') : '-', rooted,\n        paged.length ? paged.join(',') : '-', \
             pageable.length ? pageable.join(';') : '-',\n        boxes.length ? \
             boxes.join(',') : '-', labelled.length ? labelled.join(';') : '-', \
             ...seen].join(' '));",
            // Every key drawn by its label, and every warning drawn, said as
            // the witness reads them.
            "return 'menu:' + one.getAttribute('data-nd-value') + '=' + hex(cap ? \
             cap.textContent : '');",
            ".filter((cap) => !cap.closest('.nd-key-capture-taken')).map((cap) => \
             hex(cap.textContent)).join('+')),",
            ".map((one) => 'warned:' + one.getAttribute('data-noctua-warned') + '=' + \
             one.querySelectorAll('.nd-message-bar').length),",
            // Every box that scrolls a page, by the page and how far it is.
            ".map((one) => one.getAttribute('data-noctua-scrolls') + '@' + topOf(one));",
            // A page's switch, pressed by its group and drawn by its state.
            "const TOGGLE = '[role=switch][data-nd-group^=\\x22page:\\x22]';",
            "if (toggle) say('action ' + toggle.getAttribute('data-nd-group'));",
            "one.matches(TOGGLE) ? one.getAttribute('data-nd-group') + \
             (one.getAttribute('aria-checked') === 'true' ? '*' : '')",
            // A key capture by what it draws: the chord it recorded, a
            // refusal standing on it, and whether it listens.
            "return (capture.hasAttribute('data-nd-captured') && recorded ? '/' + \
             recorded.value : '')\n          + (capture.getAttribute('data-nd-refused') === \
             'true' ? '=refused' : '')\n          + \
             (capture.hasAttribute('data-nd-listening') ? '=listening' : '');",
            // A page drawing an entry whole beside its list, by whether that
            // column and its start stand in view.
            "const column = page.querySelector('[data-noctua-whole]');",
            "if (!rendered(column)) return ':-';",
            "return ':' + bit(whole(column) && start !== null && whole(start));",
            // And how far that column is scrolled from its top, and can be.
            "return ':' + Math.round(column.scrollTop) + ':' + Math.max(0, \
             Math.round(column.scrollHeight - column.clientHeight));",
            "one.getAttribute('data-noctua-page') + beside(one) + scrolled(one));",
            // A column drawn for another entry opens at its top.
            "if (next.hasAttribute('data-noctua-whole') && was.getAttribute('data-noctua-whole') \
             !== next.getAttribute('data-noctua-whole')) live.scrollTop = 0;",
        ] {
            assert!(SCRIPT.contains(said), "{said} is not in {SCRIPT}");
        }
        assert!(
            SCRIPT.find("activate(pressed);") < SCRIPT.find("say('action ' +"),
            "a press of a surface's control is said as an action"
        );
    }

    /// Asked while its window is drawn out of sight, the script says `drew`
    /// once every face it asked for settled and two animation frames passed.
    ///
    /// Each face settles failed, as each does while none is served; the
    /// second frame is asked for in the first; and the word, the one the
    /// window reads, holds no frame drawn by then (`DREW`).
    #[test]
    fn the_script_says_it_drew_out_of_sight_once_every_face_settled() {
        let asked = format!(
            "unseen() {{ document.fonts.ready.then(() => requestAnimationFrame(() => \
             requestAnimationFrame(() => say('{DREW}')))); }},"
        );
        assert!(SCRIPT.contains(&asked), "{asked} is not in {SCRIPT}");
        assert_eq!(DREW, "drew");
    }

    /// The script says how far a page settled, and scrolls a box to its page.
    ///
    /// A box marked with the page it scrolls says `scroll`, its page and its
    /// whole pixels from the top, once its scroll settled and only for a
    /// scroll that is no doing of its own; `scrolled` puts each such box where
    /// the window says its page is, again at a resize, never under a person's
    /// scroll that has not settled, and again where the box could not reach it
    /// yet (`NOCTUA.md §12.1`), each with the engine's scroll anchoring off, so
    /// a layout changing around a box never moves it of the engine's own
    /// accord; and Esc on the prompt is said only while it walks the command
    /// list, since a list the prompt's text filters is no list of the
    /// prompt's that Esc closes.
    #[test]
    pub(crate) fn the_script_says_how_far_a_page_settled_and_scrolls_it_where_the_state_holds_it() {
        for said in [
            "const PAGE_BOXES = '[data-noctua-scrolls]';",
            // The witness's own name for the overflow that scrolls is
            // another, so neither hides the other.
            "const boxes = Array.from(root.querySelectorAll(PAGE_BOXES)).filter(rendered)",
            "const SETTLES = 150;",
            "const topOf = (element) => Math.max(0, Math.round(element.scrollTop));",
            "const putBox = (element) => {\n    element.style.overflowAnchor = 'none';\n    \
             const page = element.getAttribute('data-noctua-scrolls');",
            "if (held && held.page === page && (held.moving || (held.to === to && held.at === \
             to))) return;\n    if (held && held.page !== page) \
             clearTimeout(settling.get(element));\n    element.scrollTop = to;\n    \
             placed.set(element, { page, to, at: topOf(element), moving: false });",
            "document.addEventListener('scroll', (event) => {",
            "if (held && !held.moving && held.page === \
             element.getAttribute('data-noctua-scrolls') && held.at === topOf(element)) return;",
            "clearTimeout(settling.get(element));",
            "say('scroll ' + page + ' ' + at);\n    }, SETTLES));\n  }, true);",
            "window.addEventListener('resize', () => { for (const element of \
             document.querySelectorAll(PAGE_BOXES)) putBox(element); }, true);",
            "scrolled(told) {\n      scrolls = told;\n      for (const element of \
             document.querySelectorAll(PAGE_BOXES)) putBox(element);\n    },",
            "if (event.code === 'Escape' && (target.closest('#noctua-drawer') || \
             target.getAttribute('aria-controls') === 'commands')) {",
        ] {
            assert!(SCRIPT.contains(said), "{said} is not in {SCRIPT}");
        }
        assert!(
            !SCRIPT.contains("target.hasAttribute('aria-controls')"),
            "Esc on a prompt filtering a page's list would run the drawer's back"
        );
        assert_eq!(
            SCRIPT.matches("'scroll ' +").count(),
            1,
            "said in one place alone"
        );
    }

    /// The script says what a person does in a flow of small tasks as the
    /// design system's `task-flow.js` says it: each change and each task
    /// finished as `flow`, the flow's name, the act and every control's name
    /// and text written as `encodeURIComponent` writes them, and a task gone
    /// back to by its number — and a control whose name changed is drawn as
    /// another element, so what a person typed into one task's control is
    /// never left in the next's.
    #[test]
    fn the_script_says_what_a_person_does_in_a_flow() {
        for said in [
            "say(['flow', name, act, ...draft.map(([control, text]) => \
             encodeURIComponent(control) + '=' + encodeURIComponent(text))].join(' '));",
            "document.addEventListener('nd-task-flow-draft', flowSaid('draft'));",
            "document.addEventListener('nd-task-flow-finish', flowSaid('finish'));",
            "say('flow ' + name + ' go ' + task);",
            "&& (one.nodeName !== 'INPUT' || one.getAttribute('name') === other.getAttribute('name'));",
        ] {
            assert!(SCRIPT.contains(said), "{said} is not in {SCRIPT}");
        }
    }

    /// A hold the window is told of ends once the Leader's modifiers, seen
    /// down, are let go — and where they were not seen down, at the first
    /// other key or a quarter of a second on — and the window's word that a
    /// loss of the system's focus stood lets go of every key the page holds
    /// down, which the engine's blur never does.
    ///
    /// **The engine runs the window's script ahead of key events still on
    /// their way**, so a hold judged at once by the keys the page had seen
    /// said the Leader up while its modifiers were still coming, and the
    /// Leader held with `Q` was a tap, measured under `Xvfb` with the
    /// window's own registration; a key let go elsewhere is never heard
    /// here, so a loss that stood lets them all go; and **the engine passes
    /// the pair of a press of the Leader on X11 to the page as a blur and a
    /// focus** whenever its own update runs between them, so a blur that let
    /// them go made a hold whose modifiers the page had seen a tap at a
    /// quarter of a second, measured under load. The probe holds it in the
    /// engine (`crate::host::Exercised::held`).
    #[test]
    fn a_hold_ends_once_its_keys_seen_down_go_up() {
        for said in [
            "  let sawDown = false;\n  let told = 0;\n  const LATE = 250;",
            "    if (keys && held && holds()) sawDown = true;\n",
            "    if (held && sawDown && !holds()) release();\n",
            "      held = true;\n      sawDown = holds();\n      const hold = ++told;\n      \
             if (!sawDown) setTimeout(() => { if (held && !sawDown && hold === told) release(); }, \
             LATE);",
            "    away() { downs = [false, false, false, false]; superDown = false; held = false; \
             sawDown = false; },",
        ] {
            assert!(SCRIPT.contains(said), "{said} is not in {SCRIPT}");
        }
        assert_eq!(
            crate::host::AWAY,
            "window.noctua.away();",
            "the window's word is the page's"
        );
        assert!(
            !SCRIPT.contains("else say('leader up');"),
            "a hold is judged at once by the keys the page saw"
        );
        assert!(
            !SCRIPT.contains("addEventListener('blur'"),
            "the engine's blur lets go of the keys the page holds down"
        );
    }

    /// A keyboard a question let go of is never said given up to nothing,
    /// nor given back to the element it was on when the question opened.
    ///
    /// **The question's close puts it where the window put it last**, so a
    /// word that it left for nothing, said a turn after the engine let it go,
    /// is never said: Chromium gives it back at the page's next frame. Nor is
    /// the engine's give-back inside the close, which a word would say to the
    /// state as a move back to the part the question was asked over
    /// (`the_window_answers_what_waits.rs` holds it in `WebKitGTK`).
    #[test]
    fn a_keyboard_a_question_let_go_of_is_never_said_given_up_to_nothing() {
        for said in [
            "  document.addEventListener('focusout', (event) => {\n    if (drawing) return;\n    \
             if (event.target instanceof Element && \
             event.target.closest('#noctua-over dialog')) return;\n    setTimeout(() => {",
            "  document.addEventListener('focusin', (event) => {\n    \
             if (event.relatedTarget instanceof Element && \
             event.relatedTarget.closest('#noctua-over dialog')) return;\n    \
             const region = ",
        ] {
            assert!(SCRIPT.contains(said), "{said} is not in {SCRIPT}");
        }
    }

    /// The script says the words the window reads — the scale, that the
    /// document loaded once it and every sheet it links have loaded, the
    /// command a control runs, and the prompt's text whole — and the module
    /// enhances the prompt with the design system's script.
    #[test]
    fn the_script_says_the_words_the_window_reads() {
        for said in [
            format!(
                "window.addEventListener('load', () => {{ scale(); say('{LOADED}'); viewport(); }});"
            ),
            format!("say('{SCALE} ' + Math.round(window.devicePixelRatio * 1000))"),
            "window.addEventListener('resize', () => { scale(); viewport(); });".to_owned(),
            format!("say('{ACTION} ' + control.getAttribute('data-nd-action'))"),
            format!("say('{DRAFT} ' + area.value)"),
            "const say = (message) => window.ipc.postMessage(message);".to_owned(),
            "held = true; sawDown = true; say('leader down');".to_owned(),
            "const release = () => { if (held) { held = false; sawDown = false; say('leader up'); } };"
                .to_owned(),
            "say('key held ' + event.code + ' ' + (downs[keys.chord] ? '1' : '0'));".to_owned(),
            "say('key menu ' + event.code);".to_owned(),
            "say('escape');".to_owned(),
            "say('choose ' + event.detail.name + ' ' + event.detail.value);".to_owned(),
            "say('active ' + event.detail.name + ' ' + event.detail.value);".to_owned(),
            "say(active === null ? 'send' : 'send ' + active);".to_owned(),
            "if (region) {\n      wanted = region;\n      say('focus ' + region);".to_owned(),
            "if (active && active !== document.body) return;\n      wanted = 'workspace';\n      \
             say('focus workspace');"
                .to_owned(),
            "if (drawing) return;".to_owned(),
            "const regionOf = (element) => element.closest('#noctua-drawer') ? 'drawer'\n    \
             : element.closest('#noctua-sidebar') ? 'sidebar'\n      \
             : element.closest('footer .nd-footer-line[data-nd-kind=prompt]') ? 'prompt'\n        \
             : element.closest('footer .nd-footer-line[data-nd-kind=info]') ? 'info'\n          \
             : element.closest('footer .nd-footer-line[data-nd-kind=modeline]') ? 'modeline'\n            \
             : element.closest('#noctua-workspace') ? 'workspace' : null;"
                .to_owned(),
            "const flags = (event) => [event.ctrlKey, event.altKey, event.shiftKey, \
             event.metaKey || superDown];"
                .to_owned(),
            "const SUPER = ['MetaLeft', 'MetaRight', 'OSLeft', 'OSRight'];".to_owned(),
            "if (SUPER.includes(event.code)) superDown = true;\n    downs = flags(event);".to_owned(),
            "if (SUPER.includes(event.code)) superDown = false;\n    downs = flags(event);".to_owned(),
            "if (!document.getElementById(holder.getAttribute('aria-activedescendant'))) \
             holder.removeAttribute('aria-activedescendant');"
                .to_owned(),
            "say('choose pages ' + tab.getAttribute('data-nd-value'));".to_owned(),
            "window.addEventListener('keydown', (event) => {".to_owned(),
            "  }, true);\n  window.addEventListener('keyup'".to_owned(),
            "say(target === null ? 'hover' : 'hover ' + target);".to_owned(),
            "document.addEventListener('pointerover', (event) => {".to_owned(),
            "document.documentElement.addEventListener('pointerleave', () => hover(null));"
                .to_owned(),
            "if (target === hovered) return;".to_owned(),
            "say(['seen', window.innerWidth, window.innerHeight, bit(fits), bit(lines), \
             bit(reachable), bit(styled), keyboard,"
                .to_owned(),
            "if ((box.top < -0.5 || box.bottom > height + 0.5) && !clipped(element, false)) \
             fits = false;"
                .to_owned(),
            "const lines = Array.from(root.querySelectorAll('footer .nd-footer-line'))\
             .filter(rendered).every(whole);"
                .to_owned(),
        ] {
            assert!(SCRIPT.contains(&said), "{said} is not in {SCRIPT}");
        }
        assert!(
            ENHANCES.contains(
                "import { enhancePrompts } from \"./dist/prompt.js\";\nenhancePrompts();"
            ),
            "{ENHANCES}"
        );
        for handed in [
            "enhanceOptionLists();",
            "enhancePrompts(root); enhanceOptionLists(root); enhanceDrawers(root); \
             enhanceTabs(root); enhanceRoving(root); enhanceMessageBars(root); \
             enhanceDialogs(root); enhanceKeyCaptures(root); enhanceTaskFlows(root); };",
            "enhanceTaskFlows();",
            "window.noctua.release = (root) => { releaseOptionLists(root); releaseTabs(root); \
             releaseDialogs(root); releaseMessageBars(root); releaseKeyCaptures(root); };",
            "enhanceKeyCaptures();",
        ] {
            assert!(ENHANCES.contains(handed), "{handed} is not in {ENHANCES}");
        }
        for (shipped, exported) in [
            ("drawer.js", "export function enhanceDrawers("),
            ("key-capture.js", "export function enhanceKeyCaptures("),
            ("key-capture.js", "export function releaseKeyCaptures("),
            ("task-flow.js", "export function enhanceTaskFlows("),
            ("tabs.js", "export function enhanceTabs("),
            ("tabs.js", "export function releaseTabs("),
            ("roving.js", "export function enhanceRoving("),
            ("option-list.js", "export function enhanceOptionLists("),
            ("option-list.js", "export function releaseOptionLists("),
            ("prompt.js", "export function enhancePrompts("),
            ("dialog.js", "export function enhanceDialogs("),
            ("dialog.js", "export function releaseDialogs("),
            ("message-bar.js", "export function enhanceMessageBars("),
            ("message-bar.js", "export function releaseMessageBars("),
        ] {
            assert!(
                noctua_design_dist::FILES
                    .iter()
                    .any(|(name, contents)| *name == shipped && contents.contains(exported)),
                "the design system ships {exported} in {shipped}, which the module imports"
            );
        }
    }

    /// An answer to a held call is said only for the person's own press:
    /// the press is taken only where the engine marks it the person's, on the
    /// question's own confirm or decline control or its own cancel, begun by
    /// a key or a pointer going down once the question had stood as long as
    /// the window holds it to, and the answer is said only when the dialog
    /// closed with the answer that press gave, in the question it was made in
    /// — never for a close alone, which is asked again. The design system's
    /// dialog says how it closed by the event and the answers this reads, and
    /// puts the keyboard on declining. **These are the script's words; what
    /// they do is run**: `--probe` presses, submits and closes a question by
    /// script in the system's webview and holds that nothing is answered
    /// (`crate::host::Exercised::unanswered`), and
    /// `apps/desktop/tests/the_window_answers_what_waits.rs` presses real keys
    /// and a real pointer.
    #[test]
    pub(crate) fn the_script_says_an_answer_only_for_the_persons_own_press() {
        for written in [
            "let pressed = null;",
            "const root = element instanceof Element ? \
             element.closest('#noctua-over [data-nd-dialog]') : null;",
            "armed = event.isTrusted && !event.repeat && performance.now() - since >= dwell() ? \
             name : null;",
            "return over ? parseInt(over.getAttribute('data-noctua-answer-after'), 10) : NaN;",
            "if (name !== null && armed === null && ['Enter', ' ', 'Escape'].includes(event.key)) \
             event.preventDefault();",
            "document.addEventListener('keydown', begins, true);\n  \
             document.addEventListener('pointerdown', begins, true);",
            "const refuse = (event) => {\n    event.preventDefault();\n    \
             event.stopPropagation();\n  };",
            "const control = name === null ? null : \
             event.target.closest('.nd-dialog-confirm, .nd-dialog-decline');\n    \
             if (!control) return;\n    \
             if (!event.isTrusted || armed !== name) refuse(event);\n    \
             else pressed = [name, control.matches('.nd-dialog-confirm') ? 'confirm' : 'decline'];",
            "document.addEventListener('cancel', (event) => {\n    \
             const name = asked(event.target);\n    \
             if (name === null) return;\n    \
             if (!event.isTrusted || armed !== name) refuse(event);\n    \
             else pressed = [name, 'decline'];",
            "const own = pressed;\n    pressed = null;\n    armed = null;",
            "if (typeof name !== 'string' || !name.startsWith('confirm-')) return;",
            "if (!region.querySelector('[data-nd-dialog][data-nd-shown=true]') || \
             region.querySelector('dialog[open]')) return;\n    \
             window.noctua.release(region);\n    window.noctua.enhance(region);\n    \
             since = performance.now();",
            "if (key === 'noctua-over') since = performance.now();",
            "shown() { since = performance.now(); },",
            "asks() { reask(); },",
            "focus(where) {\n      wanted = where;\n      \
             if (document.querySelector('#noctua-over dialog[open]')) return;\n      \
             place(where);",
            "if (own && own[0] === name && own[1] === answer) say('answer ' + name.slice(8) + ' ' + \
             answer);",
            "document.getElementById('noctua-over'), document.getElementById('noctua-workspace')];",
            "['alert', document.querySelector('#noctua-over .nd-message-bar')], \
             ['question', document.querySelector('#noctua-over dialog[open]')]]",
        ] {
            assert!(SCRIPT.contains(written), "{written} is not in {SCRIPT}");
        }
        assert_eq!(
            SCRIPT.matches("say('answer ").count(),
            1,
            "one door says an answer"
        );
        assert_eq!(
            SCRIPT.matches("pressed = [").count(),
            2,
            "a click and a cancel give one"
        );
        assert_eq!(
            SCRIPT.matches("armed = ").count(),
            3,
            "a press is declared, armed where it begins, and disarmed once a question closed"
        );
        assert!(
            crate::over::markup(&crate::over::View::default()).contains(&format!(
                "data-noctua-answer-after=\"{}\"",
                crate::over::ANSWER_AFTER.as_millis()
            )),
            "the page holds a question as long as the window does, read off the region"
        );
        assert_eq!(crate::over::ASKS, "confirm-");
        assert_eq!(
            crate::over::ASKS.len(),
            8,
            "the serial follows eight characters"
        );
        let dialog = noctua_design_dist::FILES
            .iter()
            .find(|(name, _)| *name == "dialog.js")
            .map(|(_, contents)| *contents)
            .expect("the design system ships dialog.js");
        for relied_on in [
            "new CustomEvent(\"nd-dialog-close\"",
            "detail: { name: root.getAttribute(\"data-nd-dialog\"), answer }",
            "const leaving = decline ? \"decline\" : \"\";",
            "decline?.setAttribute(\"autofocus\", \"\");",
            "if (root.getAttribute(SHOWN) === \"true\") open();",
        ] {
            assert!(
                dialog.contains(relied_on),
                "dialog.js no longer holds {relied_on}"
            );
        }
    }

    /// The script keeps the keyboard where the state says.
    ///
    /// A draw that takes away the element the keyboard is on, or leaves it
    /// unable to take it, puts it on the own element of the part it was in,
    /// where that part still holds one that can take it; a part `focus`
    /// names that cannot take it is answered with where the keyboard is; a
    /// draw that replaces the alert line's control under the keyboard puts it
    /// on the control as drawn, and one that takes the line or a question
    /// away, or a question closing, puts it where the window put it last; the
    /// question keeps it while it is open; the workspace area holding a
    /// surface takes it on its own element, unless it is on something in the
    /// area already; and the witness says a keyboard on an element that
    /// cannot take it as on nothing, holds every box that scrolls to being a
    /// stop of the keyboard or holding one, and counts a question that cuts
    /// off or scrolls sideways anything it draws as not fitting. What each does
    /// in the system's webview is held by
    /// `apps/desktop/tests/the_window_follows_its_daemon.rs`, the window
    /// suite, and by `--probe`'s exercise (`crate::host::Exercised::lined`
    /// and `stayed`).
    #[test]
    fn the_script_keeps_the_keyboard_where_the_state_says() {
        for written in [
            "const inside = before !== null && before !== document.body && \
             region.contains(before);\n      const held = inside ? regionOf(before) : null;",
            "if (held && (!after || !keeps(after))) {\n        \
             const part = partOf(held);\n        \
             if (keeps(part)) part.focus();",
            "const lined = inside && key === 'noctua-over' && !before.closest('dialog');",
            "const asking = key === 'noctua-over' && region.querySelector('dialog[open]') !== null;",
            "if (key === 'noctua-over' && (inside || asking) && \
             !region.querySelector('dialog[open]')) {\n        \
             const control = lined ? region.querySelector('.nd-message-bar [data-nd-action]') : \
             null;\n        if (!keeps(control)) settle();\n        \
             else if (document.activeElement !== control) control.focus();",
            "if (own && own[0] === name && own[1] === answer) say('answer ' + name.slice(8) + ' ' + \
             answer);\n    else setTimeout(reask, 0);\n    settle();",
            "if (wanted === null || document.querySelector('#noctua-over dialog[open]')) return;",
            "if (active && active !== document.body && keeps(active) && regionOf(active) === wanted) \
             return;\n    place(wanted);",
            "|| (element.closest('#noctua-over dialog') ? 'question'\n          \
             : element.closest('#noctua-over .nd-message-bar') ? 'alert' : 'elsewhere');",
            "const takes = (element) => element !== null && !element.closest('[inert], [hidden]');",
            "const TAKERS = '[tabindex], a[href], button:enabled, input:enabled, \
             select:enabled, textarea:enabled';",
            "const keeps = (element) => takes(element) && element.matches(TAKERS) && \
             element.getClientRects().length > 0;",
            "const keyboard = !active || !keeps(active) ? '-' : placeOf(active);",
            "if (!takes(element)) {\n      say('focus ' + keyboardAt());\n      return;\n    }",
            "return active && active !== document.body ? regionOf(active) || 'workspace' : \
             'workspace';",
            "if (scrolls && !stops(element)) reachable = false;",
            "one.tabIndex >= 0 && rendered(one)",
            "if (where === 'workspace') {\n      \
             if (active && active !== document.body && active.closest('#noctua-workspace') && \
             keeps(active)) return;\n      \
             if (keeps(element)) element.focus();\n      \
             else if (active && active !== document.body) active.blur();",
            ": where === 'workspace' ? document.querySelector('#noctua-workspace[tabindex]')",
            "const asking = document.querySelector('#noctua-over dialog[open]');\n      \
             for (const element of asking ? [asking, ...asking.querySelectorAll('*')] : []) {\n        \
             if (rendered(element) && element.scrollWidth - element.clientWidth > 1) fits = false;",
        ] {
            assert!(SCRIPT.contains(written), "{written} is not in {SCRIPT}");
        }
    }

    /// The script writes every seat the window names through the design
    /// system's `seats.js`, which the module imports and hands it — a seat's
    /// hover and drag on the element whose action or value is the word
    /// named, its keyboard on what its selection names inside its part, or
    /// on that part's own element, and its place in a list on the option its
    /// selection names, its keyboard then on the list around it — and takes
    /// every other seat off the page, its place in a list with it.
    #[test]
    fn the_script_writes_the_seats_the_window_names() {
        for written in [
            "seat.hover(one.seat, named(one.hover));",
            "const chosen = named(one.selection, within(one.part));",
            "const option = chosen && chosen.matches('.nd-option-item') ? chosen : null;",
            "seat.option(one.seat, option);",
            "seat.focus(one.seat, (option ? option.closest('[role=listbox][tabindex]') : chosen) \
             || partOf(one.part));",
            "['option', 'data-nd-seat-option']];",
            "option: '[data-nd-active=true]' };",
            "seat.drag(one.seat, named(one.drag));",
            "if (id && !kept.has(id)) seat.clear(id);",
            "if (element.getAttribute('data-nd-action') === word || \
             element.getAttribute('data-nd-value') === word) return element;",
            "const element = partOf(where);",
        ] {
            assert!(SCRIPT.contains(written), "{written} is not in {SCRIPT}");
        }
        assert!(
            ENHANCES.contains(
                "import { seatHover, seatFocus, seatDrag, seatOption, clearSeat } from \
                 \"./dist/seats.js\";"
            ) && ENHANCES.contains(
                "window.noctua.seat = { hover: seatHover, focus: seatFocus, drag: seatDrag, \
                 option: seatOption, clear: clearSeat };"
            ),
            "{ENHANCES}"
        );
        for exported in [
            "export function seatHover(",
            "export function seatFocus(",
            "export function seatDrag(",
            "export function seatOption(",
            "export function clearSeat(",
        ] {
            assert!(
                noctua_design_dist::FILES
                    .iter()
                    .any(|(name, contents)| *name == "seats.js" && contents.contains(exported)),
                "the design system ships {exported} in seats.js, which the module imports"
            );
        }
    }
}
