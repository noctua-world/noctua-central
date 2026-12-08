//! The shipped window draws its settings, help and dev pages over a real
//! daemon: a help page from the one reader's tree, whole inside the smallest
//! window; a dev page over a read of the machine, and the denial of one for a
//! person who may not read the realm; a setting written by a press on its
//! page and read back, the window then drawn in the mode and speaking the
//! language it chose; a yes or a no, the design system's switch, turned over
//! by a press and drawn as it now stands; and the Leader recorded by the key
//! capture — Escape stopping it listening and recording nothing, a choice
//! the kernel refuses writing nothing, said on the info line, and the capture
//! drawing the chord in force again with the refusal under it — and heard
//! in the window once it changed, the warnings its keys raise said on the
//! info line and drawn on its page; the leader menu and a key capture drawn
//! by the labels of a layout set anew on the display, a key labelled anew
//! acting by its place; a binding added by a command the prompt's text finds
//! and a key pressed on the capture that comes for it; a binding's warning
//! drawn under its row; the settings list filtered by what real
//! keys type into the prompt, Enter opening the row the prompt walks; a step
//! and an agent made outside the window reaching the page of her steps and
//! the page of her agents; an agent made by keys alone, the keyboard on
//! each task's heading as the flow moves; a grant passing its time drawn as
//! expired by the window alone, asked nothing — which waits out the minute a
//! grant is made for at the least; and a
//! page scrolled by the keyboard said to the state, a window started again
//! scrolling it where it was (`NOCTUA.md §12.1`, §12.7, §12.8, §12.9,
//! §12.15, §12.16; acceptance criteria 2, 10 and 11).
//!
//! **A real daemon and the real binary**, as the window's other suites run
//! them: the daemon a child of this suite's own binary told to serve a
//! scratch install (`nc_daemon::testing`) whose person is `carla` — a person
//! of the realm and no guardian, who may read how the machine stands and not
//! its records — and the built `noctua-desktop` linked beside that install's
//! manifest and started on a display of the test's own
//! (`nc_platform::testing::Display`). The suite changes the interface's state
//! only as the CLI does, by commands through the one client the window asks
//! with (`nc_desktop::client::Asker`), and **presses real keys and a real
//! pointer's button** on the display (`Display::press`, `chord`, `click`),
//! which reach the window as a hand's would.
//!
//! **What the window shows is read from what it says**: the install is a
//! test's, so the window prints a line of what its page shows each time it
//! drew (`nc_desktop::host::witnessed_line`) — among it, each settings, help
//! or dev page it draws by what the page says it shows, every control of them
//! by what it is found by and its middle, and the document's language and
//! mode.
//!
//! **It stands aside where a test may press no key** — on macOS and Windows
//! (`nc_platform::system::A_TEST_PRESSES_A_KEY`) — saying so by the system's
//! name; the Linux job runs it.
//!
//! It spawns a process, so no mutation command runs it.

use std::io::BufRead as _;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_daemon::testing::{Installed, PATIENCE};
use nc_platform::testing::Display;

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_PAGES_SERVES";

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_window_draws_its_settings_help_and_dev_pages_and_writes_a_setting";

/// The keys a keyboard's left Control, Alt and Shift are, and its `K`, as an
/// X server numbers them: the Linux kernel's codes for the keys, plus 8.
const CONTROL: u8 = 37;
/// The left Alt.
const ALT: u8 = 64;
/// The left Shift.
const SHIFT: u8 = 50;
/// `K`.
const KEY_K: u8 = 45;
/// `L`.
const KEY_L: u8 = 46;
/// `A`.
const KEY_A: u8 = 38;
/// `N`.
const KEY_N: u8 = 57;
/// `G`.
const KEY_G: u8 = 42;
/// `S`, whose label the suite sets anew on the display.
const KEY_S: u8 = 39;
/// `E`.
const KEY_E: u8 = 26;
/// `X`.
const KEY_X: u8 = 53;
/// `T`.
const KEY_T: u8 = 28;
/// `J`.
const KEY_J: u8 = 44;
/// The keysyms a Russian layout types at a US board's `S`, its first column
/// and its second: `Cyrillic_yeru` and `Cyrillic_YERU`, as xorgproto's
/// `keysymdef.h` writes them.
const YERU: [u32; 2] = [0x06d9, 0x06f9];
/// What the window says of a key labelled `Ы`, `U+042B`: its code point, in
/// hexadecimal.
const YERU_SAID: &str = "42b";
/// `-`, which the suite sets to type nothing, so a layout labels one key
/// nothing.
const MINUS: u8 = 20;
/// Page Down.
const PAGE_DOWN: u8 = 117;
/// The arrow down.
const DOWN: u8 = 116;
/// The arrow up.
const UP: u8 = 111;
/// Home.
const HOME: u8 = 110;
/// `Q`.
const KEY_Q: u8 = 24;
/// The left Super.
const SUPER: u8 = 133;
/// `W`.
const KEY_W: u8 = 25;
/// `I`.
const KEY_I: u8 = 31;
/// `R`.
const KEY_R: u8 = 27;
/// `F`.
const KEY_F: u8 = 41;
/// `C`.
const KEY_C: u8 = 54;
/// `0`.
const DIGIT_0: u8 = 19;
/// `5`.
const DIGIT_5: u8 = 14;
/// Backspace.
const BACKSPACE: u8 = 22;

/// How many options of the registries page the keyboard walks down: past the
/// first screen of a window 600 pixels tall, whose list shows a dozen.
const WALKED: usize = 24;

/// How many arrows down the keyboard presses on the column beside the list
/// to read the rest of an entry.
///
/// Each is let go at once, and `WebKitGTK` scrolls a box for as long as an
/// arrow is held, so each scrolls it a few pixels — 24 for the eight,
/// measured under `Xvfb` — and a pixel takes the entry's name off the
/// column's top.
const SCROLLED: usize = 8;

/// The height of the window the registries page is walked in the drawer of.
///
/// It is the height `NOCTUA.md §12.16` says the drawer, at the share it keeps
/// until a person sets one and with the footer at its least, holds the column
/// drawn whole beside the list as tall as the entry's name from. Under `Xvfb`
/// the drawer was measured holding it from 250 pixels, alone and among other
/// pages, and not at 240 alone; the twenty more are room for a system that
/// draws a line of type taller, which no suite measures, since this one
/// presses keys on Linux alone.
const SHORT: i64 = 270;

/// A window wide enough to draw the registries page's column on every system.
///
/// It is past the design system's `md` breakpoint, 48 rem, which is 768
/// pixels at 16 to the rem and 800 under `Xvfb`, where the suite's halving
/// finds it.
const WIDE: i64 = 1_024;

/// How many of the catalog's names the suite reads at the column's top.
///
/// They are the longest, read in the workspace area of the narrowest window
/// that draws the column, at the least height, the sidebar shown and the
/// drawer open below it.
const LONGEST: usize = 8;

/// A point of the screen inside the window at every size.
///
/// It is on the margin the workspace area's page leaves around what it holds:
/// the window stands at the screen's corner, and a press there runs nothing.
const MARGIN: (i16, i16) = (8, 8);

/// How often the daemon is asked again while the suite waits for what it
/// holds to move.
const READ_EVERY: Duration = Duration::from_millis(50);

/// How often the window is made to say what it shows again while the suite
/// waits for what a page draws with no state moving ([`Desktop::asking`]).
const ASKED_EVERY: Duration = Duration::from_millis(250);

/// How long what the daemon holds is watched not moving after a key the
/// window must record nothing for: well past the time a press it records
/// takes to be written and said, which the suite's own steps measured under
/// a few hundred milliseconds.
const STANDS: Duration = Duration::from_millis(1_500);

/// How long before a grant's `valid_until` the suite stops driving the window
/// to wait for it, in milliseconds: room for the window to settle first, a
/// few hundred milliseconds measured, on a machine under load.
const LEAD_MS: u64 = 10_000;

/// How long after a grant's `valid_until` the window has to draw it as
/// expired, in milliseconds: well past the dozen it took, measured under
/// `Xvfb`, on a machine under load.
const LATE_MS: u64 = 5_000;

/// The desktop's binary running for the install, what it prints read line
/// by line on a thread of its own; killed and waited for however the suite
/// leaves.
struct Desktop {
    /// The binary, running.
    child: Child,
    /// Each line it prints on its standard error, as it prints it.
    lines: mpsc::Receiver<String>,
    /// Every line it has printed so far, for a failure to show.
    heard: Vec<String>,
}

impl Drop for Desktop {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Desktop {
    /// `binary` started on `display`, its home and every base directory
    /// under `home`, its standard error piped, and its webview started as the
    /// daemon starts a desktop's (`nc_platform::webview_environment`).
    fn start(binary: &Path, display: &Display, home: &Path) -> Self {
        nc_platform::process::keep_standard_handles_from_children()
            .expect("this process's standard handles are kept from its children");
        #[expect(
            clippy::disallowed_methods,
            reason = "the binary under test, its standard error read by this suite, so nothing \
                      it writes reaches the gate's output"
        )]
        let mut command = Command::new(binary);
        display.handed_to(&mut command);
        for (variable, directory) in [
            ("HOME", ""),
            ("XDG_DATA_HOME", "xdg_data_home"),
            ("XDG_CACHE_HOME", "xdg_cache_home"),
            ("XDG_CONFIG_HOME", "xdg_config_home"),
            ("XDG_STATE_HOME", "xdg_state_home"),
        ] {
            let path = home.join(directory);
            nc_platform::create_private_directory(&path).expect("a base directory");
            command.env(variable, path);
        }
        command
            .env("MESA_SHADER_CACHE_DISABLE", "true")
            .envs(
                nc_platform::webview_environment(nc_platform::clipboard::SYSTEM)
                    .iter()
                    .copied(),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        let mut child = command.spawn().expect("the desktop starts");
        let error = child.stderr.take().expect("its standard error");
        let (sender, lines) = mpsc::channel();
        std::thread::spawn(move || {
            for line in std::io::BufReader::new(error).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            lines,
            heard: Vec::new(),
        }
    }

    /// The first line it prints from now on of what it shows that `wanted`
    /// holds of, within [`PATIENCE`]; the suite fails naming `what`, with
    /// everything it printed, otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        self.within(PATIENCE, what, wanted)
    }

    /// The first line it prints from now on of what it shows that `wanted`
    /// holds of, within `patience`; the suite fails naming `what`, with
    /// everything it printed, otherwise.
    fn within(&mut self, patience: Duration, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + patience;
        while let Some(line) = self.next_by(deadline) {
            if wanted(&line) {
                return line;
            }
        }
        panic!(
            "the window never showed {what} within {patience:?}; it printed:\n{}",
            self.heard.join("\n")
        )
    }

    /// The first line it prints from now on of what it shows that `wanted`
    /// holds of, within [`PATIENCE`], the window made to say what it shows
    /// again by `again` every [`ASKED_EVERY`]; the suite fails naming `what`,
    /// with everything it printed, otherwise.
    ///
    /// **For what a page draws by itself**: the window is asked what it shows
    /// as what it is told moves — the state, a page's read — and never as its
    /// page draws alone.
    fn asking(
        &mut self,
        what: &str,
        wanted: impl Fn(&str) -> bool,
        again: &mut dyn FnMut(),
    ) -> String {
        let deadline = Instant::now() + PATIENCE;
        while Instant::now() < deadline {
            again();
            let turn = (Instant::now() + ASKED_EVERY).min(deadline);
            while let Some(line) = self.next_by(turn) {
                if wanted(&line) {
                    return line;
                }
            }
            // Ended before its turn: the window is gone.
            if Instant::now() < turn {
                break;
            }
        }
        panic!(
            "the window never showed {what} within {PATIENCE:?}; it printed:\n{}",
            self.heard.join("\n")
        )
    }

    /// The next line it prints of what it shows, before `by`: none where it
    /// prints none by then, or has ended.
    fn next_by(&mut self, by: Instant) -> Option<String> {
        loop {
            let left = by.saturating_duration_since(Instant::now());
            let line = self.lines.recv_timeout(left).ok()?;
            self.heard.push(line.clone());
            if line.starts_with("noctua-desktop: witnessed ") {
                return Some(line);
            }
        }
    }
}

/// What the witnessed line `line` says of `name`, as its `name=value` word;
/// nothing where it says none.
fn word<'a>(line: &'a str, name: &str) -> &'a str {
    line.split(' ')
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or("")
}

/// Whether the witnessed line `line` says the key capture found by `found`
/// listens.
///
/// It says the design system's `data-nd-listening`, which its script sets
/// once a press on the capture's control made it listen, and before which it
/// takes no key: a key pressed a fixed 50 ms after the press could reach it
/// before it listened, under load — an Escape stopping nothing, and a key
/// recording nothing.
fn listens(line: &str, found: &str) -> bool {
    control_at(line, &format!("{found}=listening")).is_some()
}

/// The first line `window` prints of the key capture found by `found`
/// listening ([`listens`]), called once the capture is pressed.
///
/// Every line read off the window before the call is set aside first: one
/// printed while the capture listened at an earlier press says it listens as
/// well, and taken, it let the key be pressed before this press made the
/// capture listen. A capture that starts listening moves no state, and a
/// press on one that has the keyboard already moves none either, so the
/// window is made to say what it shows by a second seat's pointer, which no
/// step here reads, moved onto a target and off it in turn through `ask` —
/// and left on none.
///
/// **That pointer is moved only once the state holds seat 1's keyboard in the
/// workspace area**, where every capture here is and where the press put it:
/// a move the daemon takes while the window's word that the keyboard went
/// there is still on its way moves the state ahead of that word, and a watch
/// answering that state after the daemon's answer to the word is drawn over
/// it for a moment — the keyboard put back where it was before the press,
/// which stops the capture listening. Moved at once, the pointer did that in
/// 2 of 36 runs under 16 busy loops, and in 1 of 1 on an idle machine with
/// each watch answer that moved it held 150 ms on its way to the window —
/// with this wait, 2 of 2 passed so (AGENTS.md, "What is deliberately not
/// claimed").
fn until_listening(
    window: &mut Desktop,
    ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>,
    found: &str,
) -> String {
    while let Ok(line) = window.lines.try_recv() {
        window.heard.push(line);
    }
    let deadline = Instant::now() + PATIENCE;
    loop {
        let read = ask("shell.read", none()).expect("the state read");
        if keyboard_of(&read).as_deref() == Some("workspace") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the press on the key capture {found} never put seat 1's keyboard in the workspace \
             area: {:?}",
            keyboard_of(&read)
        );
        std::thread::sleep(READ_EVERY);
    }
    let mut hover = |on: bool| {
        let mut moved = vec![("seat", Value::Integer(2)), ("by", Value::text("pointer"))];
        if on {
            moved.push(("target", Value::text("elsewhere")));
        }
        ask("shell.hover", Value::object(moved)).expect("a second seat's pointer moved");
    };
    let mut on = false;
    let line = window.asking(
        &format!("the key capture {found} listening"),
        |line| listens(line, found),
        &mut || {
            on = !on;
            hover(on);
        },
    );
    if on {
        hover(false);
    }
    line
}

/// How many rows the workspace area's page lists, where the witnessed line
/// `line` says it draws a page that shows `what` and lists that many, as
/// `w:<what>:<count>` — the page of her steps and the page of her agents,
/// which says after it how many grants it draws as expired ([`expired`]).
fn counted(line: &str, what: &str) -> Option<usize> {
    listed_as(line, what)?.first().copied()
}

/// How many grants the page of her agents drawn in the workspace area draws
/// as expired, where the witnessed line `line` says it draws one listing her
/// agents, as `w:agents:answered:<agents>:<expired>`.
fn expired(line: &str) -> Option<usize> {
    match listed_as(line, "agents:answered")?.as_slice() {
        [_, expired] => Some(*expired),
        _ => None,
    }
}

/// The numbers the witnessed line `line` says the workspace area's page that
/// shows `what` counts, in their order; nothing where it draws none, or says
/// anything but numbers after it.
fn listed_as(line: &str, what: &str) -> Option<Vec<usize>> {
    word(line, "paged").split(',').find_map(|one| {
        one.strip_prefix("w:")?
            .strip_prefix(what)?
            .strip_prefix(':')?
            .split(':')
            .map(|number| number.parse().ok())
            .collect()
    })
}

/// Whether the witnessed line `line` says the workspace area draws a page
/// that says it shows `what`.
fn paged(line: &str, what: &str) -> bool {
    word(line, "paged")
        .split(',')
        .any(|one| one.strip_prefix("w:") == Some(what))
}

/// What the witnessed line `line` says the workspace area's registries page
/// shows, and nothing where it draws none.
fn registries_of(line: &str) -> Option<(usize, Option<String>, String)> {
    registries_in(line, 'w')
}

/// What the witnessed line `line` says the registries page drawn in the place
/// whose letter is `at` shows — `w` the workspace area, `d` the drawer — and
/// nothing where it draws none there.
///
/// It says how many entries the prompt's text finds, the one it draws whole,
/// and whether the column that draws it stands wholly in view — `1` or `0`,
/// or `-` where the column is not drawn.
fn registries_in(line: &str, at: char) -> Option<(usize, Option<String>, String)> {
    let said = word(line, "paged")
        .split(',')
        .find_map(|one| one.strip_prefix(&format!("{at}:registries:")))?;
    let mut parts = said.split(':');
    let count = parts.next()?.parse().ok()?;
    let whole = parts.next()?;
    let seen = parts.next().unwrap_or_default().to_owned();
    Some((count, (whole != "-").then(|| whole.to_owned()), seen))
}

/// How far the workspace area's registries page has scrolled its column.
///
/// It is how far from its top, and how far it can be, in CSS pixels, as the
/// witnessed line `line` says; nothing where it draws no column.
fn scrolled(line: &str) -> Option<(u32, u32)> {
    let said = word(line, "paged")
        .split(',')
        .find_map(|one| one.strip_prefix("w:registries:"))?;
    let mut parts = said.split(':').skip(3);
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// Every entry the witnessed line `line` says the registries page drawn in
/// the place whose letter is `at` lists, in its order, by its option's value.
fn listed(line: &str, at: char) -> Vec<String> {
    let list = format!("noctua-{at}-registries=");
    word(line, "pageable")
        .split(';')
        .filter_map(|one| {
            let found = one.rsplit_once('@')?.0.strip_prefix(list.as_str())?;
            Some(found.trim_end_matches('*').to_owned())
        })
        .collect()
}

/// Whether the witnessed line `line` says the window is shown, laid out,
/// everything inside it and every control reachable.
fn whole(line: &str) -> bool {
    word(line, "shown") == "1"
        && !word(line, "page").starts_with("0x")
        && word(line, "fits") == "1"
        && word(line, "lines") == "1"
        && word(line, "reachable") == "1"
}

/// Where the middle of the control of a page found by `found` is on the
/// screen — the window's corner and the control's place in its page, each
/// CSS pixel as many of the screen's as the page's scale says — where the
/// witnessed line `line` says the page draws one: an option or a button by
/// what it is found by, a key capture by its name and what it holds, and the
/// prompt's send control as `send`.
fn control_at(line: &str, found: &str) -> Option<(i16, i16)> {
    let middle = word(line, "pageable").split(';').find_map(|one| {
        let (named, middle) = one.rsplit_once('@')?;
        (named.trim_end_matches('*') == found).then_some(middle)
    })?;
    let pair = |pair: &str| -> Option<(i16, i16)> {
        let (across, down) = pair.split_once(',')?;
        Some((across.parse().ok()?, down.parse().ok()?))
    };
    let (left, top) = pair(word(line, "at"))?;
    let (across, down) = pair(middle)?;
    let scale: i32 = word(line, "scale").parse().unwrap_or(1_000);
    let scaled = |pixels: i16| i16::try_from((i32::from(pixels) * scale + 500) / 1_000).ok();
    Some((left + scaled(across)?, top + scaled(down)?))
}

/// Every row the witnessed line `line` says the list `list` of a page draws,
/// in its order, by its option's value.
fn rows_in(line: &str, list: &str) -> Vec<String> {
    let list = format!("{list}=");
    word(line, "pageable")
        .split(';')
        .filter_map(|one| {
            let found = one.rsplit_once('@')?.0.strip_prefix(list.as_str())?;
            Some(found.trim_end_matches('*').to_owned())
        })
        .collect()
}

/// How far the boxes scrolling the page `page` are from their top, as `line` says, in pixels.
fn scrolled_of(line: &str, page: u64) -> Vec<u32> {
    let page = format!("{page}@");
    word(line, "scrolled")
        .split(',')
        .filter_map(|one| one.strip_prefix(page.as_str())?.parse().ok())
        .collect()
}

/// The identifier of the page of `kind` on `topic` and how far it is
/// scrolled, as `shell.read` answers it in `read`.
fn scroll_of(read: &Value, kind: &str, topic: &str) -> Option<(u64, u32)> {
    let field = |value: &Value, name: &str| match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    };
    let Some(Value::Array(ref pages)) =
        field(read, "shell").and_then(|shell| field(&shell, "pages"))
    else {
        return None;
    };
    pages.iter().find_map(|page| {
        let named = field(page, "kind") == Some(Value::text(kind))
            && field(page, "topic") == Some(Value::text(topic));
        match (named, field(page, "id"), field(page, "scroll")) {
            (true, Some(Value::Integer(id)), Some(Value::Integer(scroll))) => {
                Some((u64::try_from(id).ok()?, u32::try_from(scroll).ok()?))
            }
            _ => None,
        }
    })
}

/// Every key the witnessed line `line` says the page draws by its label, and
/// what it says of its keys' labels and its warnings, each as
/// `<kind>:<name>=<said>` (`nc_desktop::host::Witnessed::labelled`).
fn labelled(line: &str) -> Vec<&str> {
    word(line, "labelled")
        .split(';')
        .filter(|one| *one != "-")
        .collect()
}

/// The field `name` of the object `value` is.
fn field_of(value: &Value, name: &str) -> Option<Value> {
    match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    }
}

/// The part seat 1's keyboard is on, by its word, as `shell.read` answers it
/// in `read`; none where the state holds it on no part.
fn keyboard_of(read: &Value) -> Option<String> {
    match field_of(read, "shell").and_then(|shell| field_of(&shell, "seats")) {
        Some(Value::Array(ref seats)) => seats
            .iter()
            .find(|seat| field_of(seat, "seat") == Some(Value::Integer(1)))
            .and_then(|seat| field_of(seat, "focus"))
            .and_then(|focus| match field_of(&focus, "region") {
                Some(Value::Text(ref region)) => Some(region.clone()),
                _ => None,
            }),
        _ => None,
    }
}

/// Whether the witnessed line `line` says the option found by `found` is its
/// list's answer.
fn chosen(line: &str, found: &str) -> bool {
    word(line, "pageable")
        .split(';')
        .any(|one| one.starts_with(&format!("{found}*@")))
}

/// Waits for the window to stop moving what its pages draw, and answers the
/// last line it printed of what it shows.
///
/// A drawer asked to slide open moves them over frames, so a message is said
/// again and again, the window drawing again and saying where its pages'
/// controls are, until it says the same twice; the message stays said, one
/// line on the info line.
fn settled(
    window: &mut Desktop,
    ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>,
) -> String {
    let deadline = Instant::now() + PATIENCE;
    let mut earlier = None;
    let mut said = 0_u32;
    loop {
        said += 1;
        ask(
            "info.say",
            Value::object([("text", Value::text(format!("settled {said}")))]),
        )
        .expect("a message said");
        let line = window.until("the window drawn again", |_| true);
        let now = (
            word(&line, "paged").to_owned(),
            word(&line, "pageable").to_owned(),
        );
        if earlier.as_ref() == Some(&now) {
            return line;
        }
        assert!(
            Instant::now() < deadline,
            "the window never stopped moving its pages: {line}"
        );
        earlier = Some(now);
        std::thread::sleep(READ_EVERY);
    }
}

/// The keyboard put on `region` as the CLI puts it, through another region
/// first, so its last move is one the window draws whatever held it before.
fn keyboard_to(
    window: &mut Desktop,
    ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>,
    region: &str,
) {
    let other = if region == "modeline" {
        "prompt"
    } else {
        "modeline"
    };
    for one in [other, region] {
        ask("shell.focus", Value::object([("region", Value::text(one))]))
            .expect("the keyboard moved");
        window.until(&format!("its keyboard on the {one}"), |line| {
            word(line, "keyboard") == one
        });
    }
}

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// `page.open` of `kind` on `topic`, in the workspace area.
fn opened(kind: &str, topic: &str) -> Value {
    opened_in(kind, topic, "workspace")
}

/// `page.open` of `kind` on `topic`, in the place named `place`.
fn opened_in(kind: &str, topic: &str, place: &str) -> Value {
    Value::object([
        ("kind", Value::text(kind)),
        ("topic", Value::text(topic)),
        ("in", Value::text(place)),
    ])
}

/// How many pages the drawer holds, as `shell.read` answers it in `read`.
fn drawer_holds(read: &Value) -> usize {
    let field = |value: &Value, name: &str| match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    };
    match field(read, "shell")
        .and_then(|shell| field(&shell, "drawer"))
        .and_then(|drawer| field(&drawer, "pages"))
    {
        Some(Value::Array(ref pages)) => pages.len(),
        _ => 0,
    }
}

/// Where the flow of small tasks of the settings page on `topic` stands, as
/// `shell.read` answers it in `read`: its task, and what each of its controls
/// holds; nothing where the page holds no flow.
fn flow_of(read: &Value, topic: &str) -> Option<(i64, Vec<(String, String)>)> {
    let Some(Value::Array(ref pages)) =
        field_of(read, "shell").and_then(|shell| field_of(&shell, "pages"))
    else {
        return None;
    };
    let page = pages
        .iter()
        .find(|page| field_of(page, "topic") == Some(Value::text(topic)))?;
    let flow = field_of(page, "flow")?;
    let Some(Value::Integer(task)) = field_of(&flow, "task") else {
        return None;
    };
    let draft = match field_of(&flow, "draft") {
        Some(Value::Array(ref controls)) => controls
            .iter()
            .filter_map(
                |control| match (field_of(control, "name"), field_of(control, "text")) {
                    (Some(Value::Text(ref name)), Some(Value::Text(ref text))) => {
                        Some((name.clone(), text.clone()))
                    }
                    _ => None,
                },
            )
            .collect(),
        _ => Vec::new(),
    };
    Some((task, draft))
}

/// Every agent `agents.list` answered, `read`, as its identifier, its label,
/// its budget and how many grants it holds.
fn agents_in(read: &Value) -> Vec<(String, String, i64, usize)> {
    match field_of(read, "agents") {
        Some(Value::Array(ref agents)) => agents
            .iter()
            .filter_map(|agent| {
                match (
                    field_of(agent, "agent"),
                    field_of(agent, "label"),
                    field_of(agent, "budget"),
                    field_of(agent, "grants"),
                ) {
                    (
                        Some(Value::Text(ref agent)),
                        Some(Value::Text(ref label)),
                        Some(Value::Integer(budget)),
                        Some(Value::Array(ref grants)),
                    ) => Some((agent.clone(), label.clone(), budget, grants.len())),
                    _ => None,
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// When the grant on `feature` that `agents.list` answered, `read`, says the
/// agent `agent` holds is live until, in milliseconds since the Unix epoch,
/// read as the window reads it (`nc_desktop::pages::moment_ms`).
fn until_of(read: &Value, agent: &str, feature: &str) -> Option<u64> {
    let Some(Value::Array(ref agents)) = field_of(read, "agents") else {
        return None;
    };
    let held = agents
        .iter()
        .find(|one| field_of(one, "agent") == Some(Value::text(agent)))?;
    let Some(Value::Array(ref grants)) = field_of(held, "grants") else {
        return None;
    };
    grants.iter().find_map(|grant| {
        if field_of(grant, "feature") != Some(Value::text(feature)) {
            return None;
        }
        match field_of(grant, "valid_until") {
            Some(Value::Text(ref until)) => nc_desktop::pages::moment_ms(until),
            _ => None,
        }
    })
}

/// The time now on the wall clock, in milliseconds since the Unix epoch, as
/// the window reads it against a grant's `valid_until`.
fn wall_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_millis()).ok())
        .expect("a clock past the epoch")
}

/// What the info line says, as `shell.read` answers it in `read`.
fn message_of(read: &Value) -> String {
    let field = |value: &Value, name: &str| match value {
        Value::Object(fields) => fields.get(name).cloned(),
        _ => None,
    };
    match field(read, "shell")
        .and_then(|shell| field(&shell, "info"))
        .and_then(|info| field(&info, "message"))
    {
        Some(Value::Text(ref message)) => message.clone(),
        _ => String::new(),
    }
}

/// A help page drawn whole in the smallest window, a dev page's read and a
/// denial of one drawn where its answer would be, a setting chosen by a
/// press and read back — the window then drawn in the mode and the language
/// chosen — a switch turned over by a press, and the Leader recorded by the
/// key capture, a refused choice writing nothing and said, and the new one
/// heard in the window.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one window's pages, in order: each step stands on the state the one before left, \
              and splitting it would start a daemon and a webview again for each"
)]
fn the_window_draws_its_settings_help_and_dev_pages_and_writes_a_setting() {
    if let Some(executable) = std::env::var_os(SERVES) {
        nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
        return;
    }
    if !nc_platform::system::A_TEST_PRESSES_A_KEY {
        println!(
            "skipped, not applicable on {}: no test here may press a key or a pointer's button \
             in a window on a display of its own, and a setting is chosen on its page by a \
             press; the Linux job runs it",
            std::env::consts::OS
        );
        return;
    }
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::for_person(&this, "carla");
    let built = Path::new(env!("CARGO_BIN_EXE_noctua-desktop"));
    let desktop = installed
        .layout
        .install
        .join(built.file_name().expect("a binary's name"));
    if std::fs::hard_link(built, &desktop).is_err() {
        std::fs::copy(built, &desktop).expect("the desktop is copied beside the manifest");
    }
    let mut daemon = installed.spawn_as(
        &this,
        &["--exact", NAME, "--nocapture", "--test-threads=1"],
        &[(SERVES, installed.executable.as_os_str())],
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    drop(runtime.block_on(daemon.connected()));
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found);
    let mut ask = |command: &str, args: Value| {
        runtime
            .block_on(asker.dispatch(command, args))
            .expect("the daemon answered")
    };
    let display = Display::for_a_window().expect("a display");
    let mut window = Desktop::start(&desktop, &display, &installed.root().join("home"));
    window.until("its first run, hidden", |line| word(line, "shown") == "0");
    // A daemon that answers before its kernel runs refuses every command
    // until it does, which a machine under load lets the suite meet: the
    // Leader is tapped again until the kernel runs.
    let deadline = Instant::now() + PATIENCE;
    while let Err(refused) = ask("leader.tap", none()) {
        assert!(
            refused.code == nc_catalog::ErrorCode::DaemonNotRunning && Instant::now() < deadline,
            "the Leader tapped: {refused:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    window.until("itself shown", |line| {
        word(line, "shown") == "1" && word(line, "keyboard") == "prompt"
    });
    let sized = |width: i64, height: i64| {
        Value::object([
            ("width", Value::Integer(width)),
            ("height", Value::Integer(height)),
        ])
    };
    ask("window.resize", sized(800, 600)).expect("the window resized");

    // **A help page**, drawn from the one reader's tree through the design
    // system's prose, whole inside the window — and inside the smallest, its
    // every control reached by a touch and by the keyboard.
    ask("page.open", opened("help", "keybindings")).expect("a help page opened");
    window.until("a help page", |line| {
        paged(line, "text:keybindings") && whole(line)
    });
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("a help page in the smallest window", |line| {
        paged(line, "text:keybindings") && word(line, "page") == "320x240"
    });
    assert!(whole(&least), "{least}");
    ask("window.resize", sized(800, 600)).expect("the window resized");

    // **A dev page over a read** of the machine, which every person of the
    // realm may read; **and a denial**, the live log, which is a guardian's
    // alone: drawn where its answer would be, as the kernel refuses carla.
    ask("page.open", opened("dev", "limits")).expect("a dev page opened");
    window.until("a dev page answered", |line| {
        paged(line, "read:answered") && whole(line)
    });
    let refused = ask("dev.logs.read", none()).expect_err("the live log is no adult's");
    assert_eq!(
        refused.code,
        nc_catalog::ErrorCode::PolicyDenied,
        "{refused:?}"
    );
    ask("page.open", opened("dev", "logs")).expect("the live log's page opened");
    window.until("the live log's page refused", |line| {
        paged(line, "read:refused") && whole(line)
    });

    // **The person's steps**: a step of carla's, named before an undo takes
    // it back, drawn whole inside the window and inside the smallest.
    ask(
        "settings.mcp.set",
        Value::object([("on", Value::Bool(false))]),
    )
    .expect("a step of carla's");
    ask("page.open", opened("dev", "history")).expect("the page of her steps opened");
    window.until("the page of her steps answered", |line| {
        counted(line, "history:answered").is_some() && whole(line)
    });
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("the page of her steps in the smallest window", |line| {
        counted(line, "history:answered").is_some() && word(line, "page") == "320x240"
    });
    assert!(whole(&least), "{least}");
    ask("window.resize", sized(800, 600)).expect("the window resized");
    let back = window.until("the window back at its size", |line| {
        word(line, "page") == "800x600" && counted(line, "history:answered").is_some()
    });
    // **A step made elsewhere reaches the page of her steps** (§12.16), so
    // the step it names before an undo is the newest: one made through the
    // suite's own connection, as `noctua` makes one — the window running
    // nothing — is listed once its unit is kept.
    let steps = counted(&back, "history:answered").expect("her steps listed");
    ask(
        "settings.mcp.set",
        Value::object([("on", Value::Bool(false))]),
    )
    .expect("a step of carla's, made outside the window");
    window.until(
        "the page of her steps listing the step made elsewhere",
        |line| counted(line, "history:answered") == Some(steps + 1),
    );

    // **The registries page**: every entry of every registry, the one the
    // keyboard is on drawn whole beside the list; filtered from the prompt
    // line, the prompt's text finding the daemon's pump among them and the
    // first found drawn whole; and an entry chosen opens alone, every
    // control of it reached, and goes back.
    ask("page.open", opened("dev", "registries")).expect("the registries page opened");
    let every = window.until("every entry of every registry", |line| {
        registries_of(line).is_some_and(|(count, _, _)| count > 500) && whole(line)
    });
    let (count, first, seen) = registries_of(&every).expect("the registries page");
    assert_eq!(seen, "1", "the entry drawn whole stands in view: {every}");

    // **Walked down past the first screen by the keyboard, the entry it is
    // on stays whole in view beside the list** (§12.16): the list scrolls in
    // a box of its own, and the column beside it does not scroll away with
    // it — and the options the list scrolled above the page's top are still
    // read off what the window says.
    ask(
        "shell.focus",
        Value::object([("region", Value::text("workspace"))]),
    )
    .expect("the keyboard on the workspace area");
    window.until("its keyboard on the workspace area", |line| {
        word(line, "keyboard") == "workspace"
    });
    display.press(&[Display::TAB]).expect("Tab into the list");
    for _ in 0..WALKED {
        display.press(&[DOWN]).expect("the arrow down");
    }
    // The last of the walk: the list's first option is the one the keyboard
    // is on once Tab puts it in the list, and each arrow is said to the state
    // in turn, so a later step's own choice is never overtaken by one of
    // them still on its way.
    let walked = window.until("the entry walked to drawn whole", |line| {
        registries_of(line).is_some_and(|(_, whole, _)| {
            whole.is_some_and(|whole| listed(line, 'w').get(WALKED) == Some(&whole))
        })
    });
    let (_, _, seen) = registries_of(&walked).expect("the registries page");
    assert_eq!(
        seen, "1",
        "the entry the keyboard walked to is drawn whole out of view: {walked}"
    );
    assert!(whole(&walked), "{walked}");
    let other = listed(&every, 'w')
        .into_iter()
        .find(|one| Some(one) != first.as_ref())
        .expect("a second entry");
    ask(
        "shell.hover",
        Value::object([
            ("by", Value::text("keyboard")),
            ("target", Value::text(&other)),
        ]),
    )
    .expect("the keyboard on another entry");
    window.until("the entry the keyboard is on drawn whole", |line| {
        registries_of(line).is_some_and(|(_, whole, _)| whole.as_deref() == Some(other.as_str()))
    });
    let every = count;
    ask(
        "prompt.set",
        Value::object([("text", Value::text("pump every"))]),
    )
    .expect("the prompt filtering");
    let filtered = window.until("the entries the prompt's text finds", |line| {
        registries_of(line).is_some_and(|(count, _, _)| (1..every).contains(&count))
    });
    let (_, first, _) = registries_of(&filtered).expect("the registries page");
    let first = first.expect("the first entry found drawn whole");
    assert!(listed(&filtered, 'w').contains(&first), "{filtered}");
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("the registries page in the smallest window", |line| {
        registries_of(line).is_some() && word(line, "page") == "320x240"
    });
    assert!(whole(&least), "{least}");
    ask("window.resize", sized(800, 600)).expect("the window resized");
    let wide = window.until("the registries page in a wide window", |line| {
        registries_of(line).is_some() && word(line, "page") == "800x600"
    });
    let option = control_at(&wide, &format!("noctua-w-registries={first}"))
        .expect("the first entry's option");
    display.click(option).expect("the pointer's press");
    let alone = window.until("the entry chosen, alone", |line| {
        paged(line, &format!("entry:{first}"))
    });
    assert!(whole(&alone), "{alone}");
    display
        .click(control_at(&alone, "page:w:back").expect("its control that goes back"))
        .expect("the pointer's press");
    let again = window.until("the registries page again", |line| {
        registries_of(line).is_some()
    });
    assert_eq!(
        registries_of(&again).and_then(|(_, whole, _)| whole),
        Some(first.clone())
    );
    // **And Enter on the prompt that filters it opens the entry drawn
    // whole**, as choosing it does.
    ask(
        "shell.focus",
        Value::object([("region", Value::text("prompt"))]),
    )
    .expect("the keyboard on the prompt");
    window.until("its keyboard on the prompt", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .press(&[Display::ENTER])
        .expect("Enter pressed on the prompt");
    let sent = window.until("the entry the prompt's send opened", |line| {
        paged(line, &format!("entry:{first}"))
    });
    display
        .click(control_at(&sent, "page:w:back").expect("its control that goes back"))
        .expect("the pointer's press");
    window.until("the registries page once more", |line| {
        registries_of(line).is_some()
    });
    ask("prompt.clear", none()).expect("the prompt cleared");

    // **And the column opens at its top for each entry it comes to hold**:
    // scrolled by the keyboard to read the rest of one entry, it does not
    // hold the next one the list is walked to at that scroll, its name above
    // the column's top. In the least height the window takes (§12.19), where
    // the column is shortest, the list is walked from its first entry to two
    // listed one after the other that the column holds only by scrolling;
    // the second is scrolled, and the walk back up to the first reads its
    // name whole at the column's top.
    let lowest = i64::from(nc_catalog::KERNEL.shell_window_min_height);
    ask("window.resize", sized(800, lowest)).expect("the window at its least height");
    let low = window.until(
        "the registries page in the window at its least height",
        |line| word(line, "page") == format!("800x{lowest}") && registries_of(line).is_some(),
    );
    let entries = listed(&low, 'w');
    let whole_of = |line: &str| registries_of(line).and_then(|(_, whole, _)| whole);
    // The keyboard's entry moved off the first listed, so Home, once Tab put
    // the keyboard in the list, is a move the window draws.
    ask(
        "shell.hover",
        Value::object([
            ("by", Value::text("keyboard")),
            ("target", Value::text(&entries[1])),
        ]),
    )
    .expect("the keyboard on the second entry");
    window.until("the second entry drawn whole", |line| {
        whole_of(line).as_ref() == Some(&entries[1])
    });
    // The pointer brought inside the short window, as for the drawer below.
    ask(
        "shell.focus",
        Value::object([("region", Value::text("prompt"))]),
    )
    .expect("the keyboard on the prompt");
    window.until("its keyboard on the prompt", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .click(MARGIN)
        .expect("the pointer's press on the margin");
    window.until(
        "its keyboard taken to the workspace area by the press",
        |line| word(line, "keyboard") == "workspace",
    );
    display
        .press(&[Display::TAB, HOME])
        .expect("Tab into the list, and Home");
    let mut drawn = window.until("the first entry drawn whole", |line| {
        whole_of(line).as_ref() == Some(&entries[0])
    });
    let mut at = 0;
    let mut before = 0;
    loop {
        let (_, room) = scrolled(&drawn).expect("the column beside the list");
        if at > 0 && before > 0 && room > 0 {
            break;
        }
        assert!(
            at + 1 < entries.len(),
            "no two entries listed one after the other are taller than the column: {drawn}"
        );
        before = room;
        at += 1;
        display.press(&[DOWN]).expect("the arrow down");
        drawn = window.until("the next entry drawn whole", |line| {
            whole_of(line).as_ref() == Some(&entries[at])
        });
    }
    display.press(&[Display::TAB]).expect("Tab to the column");
    for _ in 0..SCROLLED {
        display.press(&[DOWN]).expect("the arrow down");
    }
    // A message said again and again, so the window draws again and says how
    // far the column now is, until it says the same twice: the webview
    // scrolls a box after the keys reach it, and may scroll it over frames.
    let deadline = Instant::now() + PATIENCE;
    let mut earlier = None;
    for said in 0_u32.. {
        ask(
            "info.say",
            Value::object([("text", Value::text(format!("scrolled {said}")))]),
        )
        .expect("a message said");
        let line = window.until("the window drawn again", |_| true);
        let now = scrolled(&line)
            .map(|(top, _)| top)
            .filter(|_| whole_of(&line).as_ref() == Some(&entries[at]));
        if now.is_some_and(|top| top > 0) && now == earlier {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the column was never scrolled by the keyboard: {line}"
        );
        earlier = now;
        std::thread::sleep(READ_EVERY);
    }
    display
        .chord(&[SHIFT], Display::TAB)
        .expect("Shift and Tab back to the list");
    display.press(&[UP]).expect("the arrow up");
    let back = window.until("the entry before drawn whole", |line| {
        whole_of(line).as_ref() == Some(&entries[at - 1])
    });
    let (_, _, seen) = registries_of(&back).expect("the registries page");
    assert_eq!(
        (seen.as_str(), scrolled(&back).map(|(top, _)| top)),
        ("1", Some(0)),
        "the entry walked to once the column was scrolled is drawn at that scroll, its name \
         out of view: {back}"
    );
    ask("info.clear", none()).expect("the message cleared");

    // **And in the drawer of a short window**, as tall as the drawer's share,
    // the entry drawn whole beside the list stands in view there too.
    ask("window.resize", sized(800, SHORT)).expect("the window made short");
    window.until("the window made short", |line| {
        word(line, "page") == format!("800x{SHORT}")
    });
    ask("page.open", opened_in("dev", "registries", "drawer"))
        .expect("the registries page opened in the drawer");
    // Once the drawer has opened: while it slides open, the column it holds
    // is drawn in no room at all.
    window.until(
        "the registries page in the drawer, the entry drawn whole beside it in view",
        |line| registries_in(line, 'd').is_some_and(|(_, _, seen)| seen == "1") && whole(line),
    );
    ask("page.close", Value::object([("in", Value::text("drawer"))]))
        .expect("the drawer's page closed");
    window.until("the drawer's page closed", |line| {
        !word(line, "paged").contains("d:registries:")
    });

    // **And in a drawer holding another page**, its tabs rail drawn and the
    // page in a tab panel of its own, which adds no space above it: as tall
    // as the drawer's share still, as in a drawer holding it alone, and
    // walked down past the drawer's first screen by the keyboard, the entry
    // it is on stays whole in view beside the list there too.
    ask("page.open", opened_in("help", "keybindings", "drawer"))
        .expect("a help page opened in the drawer");
    window.until("a help page in the drawer", |line| {
        word(line, "paged")
            .split(',')
            .any(|one| one == "d:text:keybindings")
    });
    ask("page.open", opened_in("dev", "registries", "drawer"))
        .expect("the registries page opened in the drawer beside the help page");
    window.until(
        "the registries page in a drawer holding another page, the entry drawn whole beside \
         it in view",
        |line| registries_in(line, 'd').is_some_and(|(_, _, seen)| seen == "1") && whole(line),
    );
    assert_eq!(
        drawer_holds(&ask("shell.read", none()).expect("the state read")),
        2,
        "the drawer holds the help page and the registries page, each in a tab"
    );
    // The pointer brought inside the short window, on the workspace area's
    // margin, where a press runs nothing: a display with no window manager
    // gives the keyboard's keys to the window under the pointer, which the
    // last press left below this window's bottom. The press takes the
    // keyboard to the workspace area, once the window has heard it, from the
    // drawer the suite put it in; the suite then puts it in the drawer again.
    let drawer = || Value::object([("region", Value::text("drawer"))]);
    ask("shell.focus", drawer()).expect("the keyboard in the drawer");
    window.until("its keyboard in the drawer", |line| {
        word(line, "keyboard") == "drawer"
    });
    display
        .click(MARGIN)
        .expect("the pointer's press on the margin");
    window.until(
        "its keyboard taken to the workspace area by the press",
        |line| word(line, "keyboard") == "workspace",
    );
    ask("shell.focus", drawer()).expect("the keyboard in the drawer again");
    window.until("its keyboard in the drawer again", |line| {
        word(line, "keyboard") == "drawer"
    });
    for _ in 0..WALKED {
        display.press(&[DOWN]).expect("the arrow down");
    }
    let walked = window.until("the entry walked to in the drawer drawn whole", |line| {
        registries_in(line, 'd').is_some_and(|(_, whole, _)| {
            whole.is_some_and(|whole| listed(line, 'd').get(WALKED) == Some(&whole))
        })
    });
    let (_, _, seen) = registries_in(&walked, 'd').expect("the registries page in the drawer");
    assert_eq!(
        seen, "1",
        "the entry the keyboard walked to in a drawer holding another page is drawn whole \
         out of view: {walked}"
    );
    assert!(whole(&walked), "{walked}");
    // **And the workspace area's, in the least height the window takes**
    // (§12.19), the drawer open below it: the entry drawn whole beside the
    // list stands in view there still.
    ask("window.resize", sized(800, lowest)).expect("the window at its least height");
    let least = window.until(
        "the registries pages in the window at its least height",
        |line| {
            word(line, "page") == format!("800x{lowest}")
                && registries_of(line).is_some()
                && registries_in(line, 'd').is_some()
        },
    );
    let (_, _, seen) = registries_of(&least).expect("the workspace area's registries page");
    assert_eq!(
        seen, "1",
        "the entry drawn whole beside the workspace area's list, the drawer open below it, is \
         out of view in the window at its least height: {least}"
    );
    assert!(whole(&least), "{least}");
    // **And however many lines its name takes**: with the sidebar shown, in
    // the narrowest window the column is drawn in, a long name breaks onto
    // a second line, and the column, as short there as the least height and
    // the drawer leave it, still holds it whole at its top. That width is
    // found by halving, since a system draws the `md` breakpoint at the width
    // its type is scaled to; then each of the catalog's longest names is
    // listed by the prompt's text and the keyboard put on it.
    ask("sidebar.show", none()).expect("the sidebar shown");
    let (mut narrow, mut wide) = (i64::from(nc_catalog::KERNEL.shell_window_min_width), WIDE);
    let mut drawn_at = |width: i64| {
        ask("window.resize", sized(width, lowest)).expect("the window resized");
        let line = window.until("the window resized", |line| {
            word(line, "page") == format!("{width}x{lowest}") && registries_of(line).is_some()
        });
        registries_of(&line).is_some_and(|(_, _, seen)| seen != "-")
    };
    assert!(
        drawn_at(wide) && !drawn_at(narrow),
        "the column is drawn {WIDE} pixels wide and not at the least width"
    );
    while wide - narrow > 1 {
        let width = i64::midpoint(narrow, wide);
        if drawn_at(width) {
            wide = width;
        } else {
            narrow = width;
        }
    }
    // The halving may have left the window at that width already, so the
    // window is drawn again by a message said rather than by the resize.
    ask("window.resize", sized(wide, lowest))
        .expect("the window at its narrowest with the column, and its least height");
    settled(&mut window, &mut ask);
    let mut longest: Vec<&nc_desktop::pages::Registered> =
        nc_desktop::pages::registered().iter().collect();
    longest.sort_by_key(|entry| std::cmp::Reverse(entry.name.chars().count()));
    for entry in longest.into_iter().take(LONGEST) {
        ask(
            "prompt.set",
            Value::object([(
                "text",
                Value::text(format!("{} {}", entry.name, entry.registry)),
            )]),
        )
        .expect("the prompt listing the entry");
        ask(
            "shell.hover",
            Value::object([
                ("by", Value::text("keyboard")),
                ("target", Value::text(&entry.value)),
            ]),
        )
        .expect("the keyboard on the entry");
        let long = window.until("the entry of a long name drawn whole", |line| {
            whole_of(line).as_ref() == Some(&entry.value)
        });
        let (_, _, seen) = registries_of(&long).expect("the workspace area's registries page");
        assert!(
            word(&long, "page") == format!("{wide}x{lowest}")
                && word(&long, "shows").split(',').any(|one| one == "sidebar"),
            "{long}"
        );
        assert_eq!(
            seen, "1",
            "`{}`, drawn whole beside the workspace area's list with the sidebar shown, the \
             window {wide} pixels wide, the narrowest with the column, and at its least height, \
             the drawer open below it, is cut by the column: {long}",
            entry.name
        );
        assert!(whole(&long), "{long}");
    }
    ask("prompt.clear", none()).expect("the prompt cleared");
    ask("info.clear", none()).expect("the message cleared");
    ask("sidebar.hide", none()).expect("the sidebar hidden");
    window.until("the sidebar hidden", |line| {
        !word(line, "shows").split(',').any(|one| one == "sidebar")
    });
    for _ in 0..2 {
        ask("page.close", Value::object([("in", Value::text("drawer"))]))
            .expect("a page of the drawer closed");
    }
    window.until("the drawer's pages closed", |line| {
        !word(line, "paged")
            .split(',')
            .any(|one| one.starts_with("d:"))
    });
    ask("window.resize", sized(800, 600)).expect("the window resized");
    window.until("the window tall again", |line| {
        word(line, "page") == "800x600"
    });

    // **The settings list filtered by what real keys type into the prompt**
    // (§12.7, §12.4): the categories the text finds none of drawn empty, the
    // settings it finds best first, and Enter on the prompt opening the row
    // it walks — the first found — where the list is drawn, the text kept.
    ask(
        "page.open",
        Value::object([
            ("kind", Value::text("settings")),
            ("in", Value::text("workspace")),
        ]),
    )
    .expect("the settings list opened");
    let every_setting = window.until("the settings list", |line| {
        paged(line, "settings:-") && !rows_in(line, "noctua-w-settings").is_empty()
    });
    // The pointer brought inside the window, where a display with no window
    // manager sends the keyboard's keys, and the keyboard put on the prompt.
    display
        .click(MARGIN)
        .expect("the pointer's press on the margin");
    window.until(
        "its keyboard taken to the workspace area by the press",
        |line| word(line, "keyboard") == "workspace",
    );
    ask(
        "shell.focus",
        Value::object([("region", Value::text("prompt"))]),
    )
    .expect("the keyboard on the prompt");
    window.until("its keyboard on the prompt", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .press(&[KEY_L, KEY_A, KEY_N, KEY_G])
        .expect("the text typed");
    // What the window lists for the whole text, as its own drawing of the
    // catalog's settings lists it, each letter typed being a step on the way.
    let commands = nc_desktop::commands::Commands::from_catalog();
    let list = nc_desktop::mirror::Page {
        id: 1,
        kind: nc_desktop::mirror::Kind::Settings,
        topic: None,
        trail: Vec::new(),
        scroll: 0,
        flow: None,
    };
    let topic = nc_desktop::pages::topic_of(&list, &commands).expect("the settings list");
    let found: Vec<(String, Vec<String>)> = nc_desktop::pages::view(
        (&list, &topic),
        nc_desktop::mirror::Place::Workspace,
        &commands,
        (None, None),
        ("lang", None),
        nc_catalog::Locale::En,
    )
    .lists();
    assert_eq!(
        found
            .iter()
            .map(|(_, rows)| rows.first().map(String::as_str))
            .collect::<Vec<_>>(),
        [None, Some("language")],
        "the categories find nothing of the text, and the language is the first setting found"
    );
    let filtered = window.until("the settings the typed text finds", |line| {
        found
            .iter()
            .all(|(name, rows)| rows_in(line, name) == *rows)
    });
    assert!(whole(&filtered), "{filtered}");
    assert!(
        found[1].1.len() < rows_in(&every_setting, "noctua-w-settings").len(),
        "the settings the text does not find are not listed: {filtered}"
    );
    // And whole in the smallest window, each row with what it draws of why
    // it is listed (§12.19).
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("the settings found in the smallest window", |line| {
        word(line, "page") == "320x240"
            && found
                .iter()
                .all(|(name, rows)| rows_in(line, name) == *rows)
    });
    assert!(whole(&least), "{least}");
    display
        .press(&[Display::ENTER])
        .expect("Enter pressed on the prompt");
    window.until(
        "the language's page, the row the prompt's send opened",
        |line| paged(line, "setting:answered") && chosen(line, "noctua-w-field-language=system"),
    );
    ask("prompt.clear", none()).expect("the prompt cleared");

    // **A page scrolled by the keyboard is said to the state, and a window
    // started again scrolls it where it was** (§12.1, acceptance criterion
    // 2): Page Down on the workspace area holding a help page taller than it
    // — in the window at its least height, which no help page fits — the
    // scroll it settled at said as `page.scroll`'s fact, and the window,
    // killed and started again, drawing that page scrolled there.
    ask("window.resize", sized(800, lowest)).expect("the window at its least height");
    ask("page.open", opened("help", "keybindings")).expect("a help page opened");
    window.until("a help page in the window at its least height", |line| {
        paged(line, "text:keybindings") && word(line, "page") == format!("800x{lowest}")
    });
    display
        .click(MARGIN)
        .expect("the pointer's press on the page's margin");
    window.until("its keyboard on the workspace area", |line| {
        word(line, "keyboard") == "workspace"
    });
    display
        .press(&[PAGE_DOWN, PAGE_DOWN])
        .expect("Page Down pressed twice");
    let deadline = Instant::now() + PATIENCE;
    let (scrolled_page, settled) = loop {
        if let Some((scrolled_page, settled)) = scroll_of(
            &ask("shell.read", none()).expect("the state read"),
            "help",
            "keybindings",
        )
        .filter(|(_, settled)| *settled > 0)
        {
            break (scrolled_page, settled);
        }
        assert!(
            Instant::now() < deadline,
            "the help page scrolled by the keyboard was never said to the state"
        );
        std::thread::sleep(READ_EVERY);
    };
    window.until("the help page where the state holds it", |line| {
        scrolled_of(line, scrolled_page).contains(&settled)
    });
    drop(window);
    // A home of its own, as each window is handed one made empty for it.
    let mut window = Desktop::start(&desktop, &display, &installed.root().join("home-again"));
    let again = window.until(
        "the help page scrolled where it was, in a window started again",
        |line| {
            word(line, "shown") == "1"
                && paged(line, "text:keybindings")
                && scrolled_of(line, scrolled_page).contains(&settled)
        },
    );
    assert!(whole(&again), "{again}");
    assert_eq!(
        scroll_of(
            &ask("shell.read", none()).expect("the state read"),
            "help",
            "keybindings"
        ),
        Some((scrolled_page, settled)),
        "the window started again moved the page's place"
    );
    ask("window.resize", sized(800, 600)).expect("the window resized");
    window.until("the window tall again", |line| {
        word(line, "page") == "800x600"
    });

    // **A setting chosen by a press on its page**, written by its set and
    // read back: the window drawn in the mode chosen.
    ask("page.open", opened("settings", "appearance")).expect("a setting opened");
    let drawn = window.until("the appearance's page", |line| {
        paged(line, "setting:answered") && chosen(line, "noctua-w-field-mode=system")
    });
    let dark = control_at(&drawn, "noctua-w-field-mode=dark").expect("the dark mode's option");
    display.click(dark).expect("the pointer's press");
    let dark = window.until("the window drawn dark", |line| {
        word(line, "root") == "en/dark" && chosen(line, "noctua-w-field-mode=dark")
    });
    assert!(whole(&dark), "{dark}");
    assert_eq!(
        ask("settings.appearance.read", none())
            .expect("the appearance read")
            .to_canonical(),
        r#"{"mode":"dark"}"#
    );

    // **The language chosen**, and the window speaking it.
    ask("page.open", opened("settings", "language")).expect("a setting opened");
    let drawn = window.until("the language's page", |line| {
        paged(line, "setting:answered") && chosen(line, "noctua-w-field-language=system")
    });
    let portuguese =
        control_at(&drawn, "noctua-w-field-language=pt-BR").expect("Portuguese's option");
    display.click(portuguese).expect("the pointer's press");
    window.until("the window speaking Portuguese", |line| {
        word(line, "root") == "pt-BR/dark" && chosen(line, "noctua-w-field-language=pt-BR")
    });
    assert_eq!(
        ask("settings.language.read", none())
            .expect("the language read")
            .to_canonical(),
        r#"{"language":"pt-BR"}"#
    );

    // **A yes or a no pressed on its page**: the chord modifier of the
    // chords' first row, the design system's switch, which says its state
    // either way, turned over by the pointer and written by the set — the
    // row found again by its key, since the read lists a row by its chord.
    let rows_of = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        let read = ask("settings.chords.read", none()).expect("the chords read");
        let field = |value: &Value, name: &str| match value {
            Value::Object(fields) => fields.get(name).cloned(),
            _ => None,
        };
        match field(&read, "chords") {
            Some(Value::Array(ref rows)) => rows
                .iter()
                .filter_map(|row| match (field(row, "key"), field(row, "chord")) {
                    (Some(Value::Text(ref key)), Some(Value::Bool(chord))) => {
                        Some((key.clone(), chord))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        }
    };
    let (key, held) = rows_of(&mut ask)
        .first()
        .cloned()
        .expect("the chords hold a first row");
    let chord_of = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        rows_of(ask)
            .into_iter()
            .find(|(bound, _)| *bound == key)
            .map(|(_, chord)| chord)
    };
    // The switch of the row whose key capture holds `key`, as `line` draws
    // it, and whether it is on.
    let switch_of = |line: &str| {
        word(line, "pageable").split(';').find_map(|one| {
            let found = one.rsplit_once('@')?.0;
            let at = found
                .strip_prefix("capture=w.chords.")?
                .strip_suffix(&format!(".key={key}"))?;
            let switch = format!("page:w:toggle:chords.{at}.chord");
            control_at(line, &switch).map(|_| chosen(line, &switch))
        })
    };
    ask("page.open", opened("settings", "chords")).expect("a setting opened");
    let drawn = window.until("the chords' page", |line| {
        paged(line, "setting:answered") && switch_of(line) == Some(held)
    });
    display
        .click(control_at(&drawn, "page:w:toggle:chords.0.chord").expect("the first row's switch"))
        .expect("the pointer's press");
    let deadline = Instant::now() + PATIENCE;
    while chord_of(&mut ask) == Some(held) {
        assert!(
            Instant::now() < deadline,
            "the switch pressed was never written; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    window.until("the switch drawn turned over", |line| {
        switch_of(line) == Some(!held)
    });

    // **The Leader recorded by the key capture**: a press on it listens, the
    // chord pressed is what it records, and the setting writes it.
    ask("page.open", opened("settings", "leader")).expect("a setting opened");
    let held = "capture=w.leader=Control+Alt+Space";
    let drawn = window.until("the Leader's page", |line| {
        paged(line, "setting:answered") && control_at(line, held).is_some()
    });
    let capture = control_at(&drawn, held).expect("the key capture");
    // The Leader read, without the warnings its keys raise beside it.
    let leader_is = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        let read = ask("settings.leader.read", none()).expect("the Leader read");
        Value::object([(
            "leader",
            field_of(&read, "leader").expect("the Leader's field"),
        )])
        .to_canonical()
    };
    let before = leader_is(&mut ask);

    // **Escape stops the capture listening and keeps the chord in force**:
    // pressed while it listens it records nothing — no set runs, so none is
    // refused and the info line says nothing — and a chord pressed after it
    // is not the one recorded, since nothing listens for it any more.
    let said_before = message_of(&ask("shell.read", none()).expect("the state read"));
    display.click(capture).expect("the pointer's press");
    until_listening(&mut window, &mut ask, held);
    display
        .press(&[Display::ESCAPE])
        .expect("Escape pressed while the capture listens");
    std::thread::sleep(READ_EVERY);
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the chord pressed once Escape stopped the capture");
    let stood_until = Instant::now() + STANDS;
    while Instant::now() < stood_until {
        assert_eq!(
            leader_is(&mut ask),
            before,
            "a key pressed after Escape was recorded, so Escape did not stop the capture"
        );
        assert_eq!(
            message_of(&ask("shell.read", none()).expect("the state read")),
            said_before,
            "Escape pressed while the capture listened set something"
        );
        std::thread::sleep(READ_EVERY);
    }

    // A press on it listens again, the chord pressed is what it records, and
    // the setting writes it.
    display.click(capture).expect("the pointer's press");
    until_listening(&mut window, &mut ask, held);
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the chord pressed");
    let deadline = Instant::now() + PATIENCE;
    while leader_is(&mut ask) != r#"{"leader":"Control+Alt+KeyK"}"# {
        assert!(
            Instant::now() < deadline,
            "the Leader recorded was never written: {}",
            leader_is(&mut ask)
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_ne!(before, leader_is(&mut ask));
    // **The warnings the set raised are said on the info line** (§12.8):
    // the catalog's arrows held with the new Leader are chords GNOME keeps,
    // each warned of by its code and the system's name.
    let warns = nc_catalog::ErrorCode::ChannelKeyTheSystemUses.code();
    let deadline = Instant::now() + PATIENCE;
    loop {
        let said = message_of(&ask("shell.read", none()).expect("the state read"));
        if said.contains(&format!("[{warns}]")) && said.contains("GNOME") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the warnings of the Leader set were never said: {said}"
        );
        std::thread::sleep(READ_EVERY);
    }
    let recorded = "capture=w.leader=Control+Alt+KeyK";
    // **And drawn on the Leader's page**: the arrows' warnings after its
    // fields, since the page has no capture of theirs.
    let drawn = window.until("the Leader's page read again, warned", |line| {
        control_at(line, recorded).is_some()
            && labelled(line).iter().any(|one| {
                one.strip_prefix("warned:page=")
                    .and_then(|count| count.parse::<u32>().ok())
                    .is_some_and(|count| count > 0)
            })
    });
    assert!(whole(&drawn), "{drawn}");

    // **A choice the kernel refuses writes nothing**, and is said on the
    // info line: a Leader holding its channel's chord modifier.
    let capture = control_at(&drawn, recorded).expect("the key capture");
    display.click(capture).expect("the pointer's press");
    until_listening(&mut window, &mut ask, recorded);
    display
        .chord(&[ALT, SHIFT], KEY_K)
        .expect("the chord pressed");
    let deadline = Instant::now() + PATIENCE;
    let collides = nc_catalog::ErrorCode::ChannelShortcutLeaderCollides.code();
    while !message_of(&ask("shell.read", none()).expect("the state read")).contains(collides) {
        assert!(
            Instant::now() < deadline,
            "the refused Leader was never said: {}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_eq!(
        leader_is(&mut ask),
        r#"{"leader":"Control+Alt+KeyK"}"#,
        "a refused choice wrote nothing"
    );
    // **And the capture draws the chord in force again**, the refusal under
    // it: the design system's script draws the chord it recorded until the
    // value is written, and the value read again is the one it held before.
    window.until("the capture drawing the Leader in force, refused", |line| {
        control_at(line, "capture=w.leader=Control+Alt+KeyK=refused").is_some()
    });

    // **The new Leader heard in the window**: tapped there, it puts the
    // keyboard on the prompt line, and tapped again it opens the leader menu
    // — **drawn by the labels of a layout set anew** (§12.9): the display's
    // `S` set to type `ы`, as a Russian layout does, and its `-` to type
    // nothing, before the menu opens, which reads the layout again.
    display
        .map_key(KEY_S, &YERU)
        .expect("the key's columns set anew");
    display
        .map_key(MINUS, &[0, 0])
        .expect("the key's columns emptied");
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the new Leader pressed");
    window.until("its keyboard on the prompt by the new Leader", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the new Leader pressed again");
    let settings_in_the_menu = format!("menu:page.settings={YERU_SAID}");
    window.until(
        "the leader menu by the new Leader, its settings labelled `Ы`",
        |line| {
            word(line, "keyboard") == "drawer"
                && word(line, "shows").split(',').any(|part| part == "drawer")
                && labelled(line).contains(&settings_in_the_menu.as_str())
        },
    );
    // **A key acts by its place, whatever it is labelled**: the key labelled
    // `Ы` pressed in the menu opens the settings.
    display
        .press(&[KEY_S])
        .expect("the key labelled Ы pressed in the menu");
    window.until("the settings, opened by the key labelled `Ы`", |line| {
        paged(line, "settings:-")
    });

    // **The key capture draws the labels the menu draws** (§12.9): the
    // page of the leader menu's keys, the row of the settings' key `Ы` —
    // and the page says that a key is labelled as a US board labels it, the
    // layout labelling `-` nothing.
    ask("page.open", opened("settings", "menu-keys")).expect("a setting opened");
    let keys = window.until("the menu's keys, the settings' key labelled `Ы`", |line| {
        paged(line, "setting:answered")
            && labelled(line).iter().any(|one| {
                one.starts_with("capture:w.keys.") && one.ends_with(&format!(".key={YERU_SAID}"))
            })
            && labelled(line).contains(&"labels:page=us")
    });
    assert!(whole(&keys), "{keys}");

    // **A binding added** (§12.15): the commands to bind filtered by what
    // real keys type into the prompt, Enter choosing the first the prompt
    // walks, and the key pressed on the capture that comes for it added to
    // the table, which is set whole — the page then going back from the
    // command it chose.
    let read = ask("settings.menu-keys.read", none()).expect("the menu's keys read");
    let commands = nc_desktop::commands::Commands::from_catalog();
    let menu_keys = nc_desktop::mirror::Page {
        id: 1,
        kind: nc_desktop::mirror::Kind::Settings,
        topic: Some("menu-keys".to_owned()),
        trail: Vec::new(),
        scroll: 0,
        flow: None,
    };
    let topic = nc_desktop::pages::topic_of(&menu_keys, &commands).expect("a setting");
    let answered = nc_desktop::pages::Answer::Answered(read);
    let offered: Vec<String> = nc_desktop::pages::view(
        (&menu_keys, &topic),
        nc_desktop::mirror::Place::Workspace,
        &commands,
        (Some(&answered), None),
        ("next", None),
        nc_catalog::Locale::PtBR,
    )
    .lists()
    .into_iter()
    .find_map(|(name, rows)| (name == "noctua-w-adding-keys").then_some(rows))
    .expect("the commands to bind");
    let first = offered.first().cloned().expect("a command found");
    display
        .click(MARGIN)
        .expect("the pointer's press on the margin");
    window.until(
        "its keyboard taken to the workspace area by the press",
        |line| word(line, "keyboard") == "workspace",
    );
    ask(
        "shell.focus",
        Value::object([("region", Value::text("prompt"))]),
    )
    .expect("the keyboard on the prompt");
    window.until("its keyboard on the prompt", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .press(&[KEY_N, KEY_E, KEY_X, KEY_T])
        .expect("the text typed");
    window.until("the commands the typed text finds", |line| {
        rows_in(line, "noctua-w-adding-keys") == offered
    });
    display
        .press(&[Display::ENTER])
        .expect("Enter pressed on the prompt");
    let adding = window.until("the capture for the command chosen", |line| {
        control_at(line, "capture=w.keys.add=").is_some()
    });
    ask("prompt.clear", none()).expect("the prompt cleared");
    // The page scrolled to bring the capture into view, as a person's own
    // scroll would, so a pointer's press reaches it.
    let scrolling = word(&adding, "scrolled")
        .split(',')
        .find_map(|one| one.split_once('@')?.0.parse::<i64>().ok())
        .expect("the box the page scrolls in");
    let (_, down) = control_at(&adding, "capture=w.keys.add=").expect("the capture that adds");
    ask(
        "page.scroll",
        Value::object([
            ("page", Value::Integer(scrolling)),
            ("to", Value::Integer((i64::from(down) - 250).max(0))),
        ]),
    )
    .expect("the page scrolled");
    let adding = window.until("the capture for the command chosen, in view", |line| {
        control_at(line, "capture=w.keys.add=").is_some_and(|(_, down)| (60..450).contains(&down))
    });
    display
        .click(control_at(&adding, "capture=w.keys.add=").expect("the capture that adds"))
        .expect("the pointer's press");
    until_listening(&mut window, &mut ask, "capture=w.keys.add=");
    display
        .press(&[KEY_J])
        .expect("the key pressed on the capture");
    let bound = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        let read = ask("settings.menu-keys.read", none()).expect("the menu's keys read");
        match field_of(&read, "keys") {
            Some(Value::Array(ref rows)) => rows.iter().any(|row| {
                field_of(row, "command") == Some(Value::text(&first))
                    && field_of(row, "key") == Some(Value::text("KeyJ"))
            }),
            _ => false,
        }
    };
    let deadline = Instant::now() + PATIENCE;
    while !bound(&mut ask) {
        assert!(
            Instant::now() < deadline,
            "the binding added was never written; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    let added = window.until("the binding added, the capture that adds gone", |line| {
        control_at(line, "capture=w.keys.add=").is_none()
            && word(line, "pageable")
                .split(';')
                .any(|one| one.starts_with("capture=w.keys.") && one.contains(".key=KeyJ@"))
    });
    assert!(whole(&added), "{added}");
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("the menu's keys in the smallest window", |line| {
        paged(line, "setting:answered") && word(line, "page") == "320x240"
    });
    assert!(whole(&least), "{least}");
    ask("window.resize", sized(800, 600)).expect("the window resized");

    // **A binding's warning drawn under its row** (§12.8): the chords'
    // page, each arrow held with the Leader a chord GNOME keeps.
    ask("page.open", opened("settings", "chords")).expect("a setting opened");
    let chords = window.until("the chords' page, a row warned", |line| {
        paged(line, "setting:answered")
            && word(line, "page") == "800x600"
            && labelled(line)
                .iter()
                .any(|one| one.starts_with("warned:w.chords.") && one.ends_with(".key=1"))
    });
    assert!(whole(&chords), "{chords}");

    // **Every kind of page whole in the smallest window** (§12.19,
    // acceptance criterion 10): the settings list, a setting of a closed set
    // of words, one of a yes or a no, the chords' switches, a dev page over a
    // read, the journal's page refused her — a record a guardian alone reads,
    // its denial drawn where its answer would be — an entry of a registry
    // opened alone and the page of the person's agents — each laid out
    // inside the window, every control reached by a touch and by the
    // keyboard. The page of her steps and the menu's keys' key captures are
    // held so above, and the journal answered by the suite whose person is a
    // guardian (`the_window_follows_its_daemon.rs`).
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    for (kind, topic, what) in [
        ("settings", None, "settings:-"),
        ("settings", Some("appearance"), "setting:answered"),
        ("settings", Some("mcp"), "setting:answered"),
        ("settings", Some("chords"), "setting:answered"),
        ("dev", Some("limits"), "read:answered"),
        ("dev", Some("journal"), "read:refused"),
        ("settings", Some("agents"), "agents:answered:0:0"),
    ] {
        let mut opening = vec![
            ("kind", Value::text(kind)),
            ("in", Value::text("workspace")),
        ];
        if let Some(topic) = topic {
            opening.push(("topic", Value::text(topic)));
        }
        ask("page.open", Value::object(opening)).expect("a page opened");
        let least = window.until(
            &format!("{kind} {topic:?} in the smallest window"),
            |line| {
                paged(line, what)
                    && word(line, "page") == "320x240"
                    && topic.is_none_or(|topic| {
                        !matches!(kind, "settings")
                            || topic == "agents"
                            || word(line, "pageable") != "-"
                    })
            },
        );
        assert!(whole(&least), "{kind} {topic:?}: {least}");
    }
    ask("page.open", opened("dev", "registries")).expect("the registries page opened");
    let listing = window.until("the registries page in the smallest window", |line| {
        registries_of(line).is_some() && word(line, "page") == "320x240"
    });
    let entry = listed(&listing, 'w')
        .first()
        .cloned()
        .expect("an entry listed");
    let registries = scroll_of(
        &ask("shell.read", none()).expect("the state read"),
        "dev",
        "registries",
    )
    .expect("the registries page")
    .0;
    ask(
        "page.into",
        Value::object([
            (
                "page",
                Value::Integer(i64::try_from(registries).expect("small")),
            ),
            ("topic", Value::text(&entry)),
        ]),
    )
    .expect("the entry opened alone");
    let alone = window.until(
        "an entry of a registry alone, in the smallest window",
        |line| paged(line, &format!("entry:{entry}")) && word(line, "page") == "320x240",
    );
    assert!(whole(&alone), "{alone}");
    ask("window.resize", sized(800, 600)).expect("the window resized");
    window.until("the window back at its size", |line| {
        word(line, "page") == "800x600"
    });

    // **A setting walked by the keyboard alone, and read back** (acceptance
    // criterion 10): the keyboard put on the workspace area as the CLI puts
    // it, Tab onto the appearance's choices, the arrow up to the mode above
    // the one in force and Enter choosing it — no pointer — and the set
    // written, the window drawn in it.
    ask("page.open", opened("settings", "appearance")).expect("a setting opened");
    window.until("the appearance's page, dark", |line| {
        paged(line, "setting:answered") && chosen(line, "noctua-w-field-mode=dark")
    });
    keyboard_to(&mut window, &mut ask, "workspace");
    display.press(&[Display::TAB]).expect("Tab is pressed");
    std::thread::sleep(READ_EVERY);
    display
        .press(&[UP, Display::ENTER])
        .expect("the arrow up and Enter pressed");
    let deadline = Instant::now() + PATIENCE;
    while ask("settings.appearance.read", none())
        .expect("the appearance read")
        .to_canonical()
        != r#"{"mode":"light"}"#
    {
        assert!(
            Instant::now() < deadline,
            "the mode walked to by the keyboard alone was never written; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    window.until("the window drawn light, chosen by the keyboard", |line| {
        word(line, "root") == "pt-BR/light" && chosen(line, "noctua-w-field-mode=light")
    });

    // **The prompt's send control pressed sends the prompt** (§12.7), as
    // Enter does: the settings list filtered by the prompt's text, and the
    // pointer on the send control at the prompt's end opening the row the
    // prompt walks — the language's page.
    ask(
        "page.open",
        Value::object([
            ("kind", Value::text("settings")),
            ("in", Value::text("workspace")),
        ]),
    )
    .expect("the settings list opened");
    ask("prompt.set", Value::object([("text", Value::text("lang"))])).expect("the text written");
    // Where the send control is once the window stopped moving it.
    let mut earlier = String::new();
    let mut aimed = 0_u32;
    let filtering = loop {
        aimed += 1;
        ask(
            "info.say",
            Value::object([("text", Value::text(format!("aiming {aimed}")))]),
        )
        .expect("a message said");
        let line = window.until(
            "the prompt's send control over the list it filters",
            |line| control_at(line, "send").is_some() && paged(line, "settings:-"),
        );
        let at = format!("{:?}", control_at(&line, "send"));
        if at == earlier {
            break line;
        }
        earlier = at;
        std::thread::sleep(READ_EVERY);
    };
    // The pointer brought over the control first, as a hand brings it, and
    // the window let draw what it is over before the press.
    let pressed_send = control_at(&filtering, "send").expect("the send control");
    display.point(pressed_send).expect("the pointer over send");
    std::thread::sleep(STANDS);
    display
        .click(pressed_send)
        .expect("the pointer's press on send");
    window.until(
        "the language's page, the row the prompt's send control opened",
        |line| paged(line, "setting:answered") && chosen(line, "noctua-w-field-language=pt-BR"),
    );
    ask("prompt.clear", none()).expect("the prompt cleared");

    // **Esc on a page in the drawer goes back from it** (§12.11): the
    // settings list opened in the drawer, the keyboard on it, and Escape
    // closing it, as `drawer.back` does a page gone into nothing.
    ask(
        "page.open",
        Value::object([
            ("kind", Value::text("settings")),
            ("in", Value::text("drawer")),
        ]),
    )
    .expect("the settings list opened in the drawer");
    window.until("the settings list in the drawer", |line| {
        word(line, "paged")
            .split(',')
            .any(|one| one == "d:settings:-")
    });
    ask(
        "shell.focus",
        Value::object([("region", Value::text("drawer"))]),
    )
    .expect("the keyboard on the drawer");
    window.until("its keyboard on the drawer", |line| {
        word(line, "keyboard") == "drawer"
    });
    display
        .press(&[Display::ESCAPE])
        .expect("Escape pressed on the drawer");
    let deadline = Instant::now() + PATIENCE;
    while drawer_holds(&ask("shell.read", none()).expect("the state read")) > 0 {
        assert!(
            Instant::now() < deadline,
            "Escape on the drawer's page never went back from it"
        );
        std::thread::sleep(READ_EVERY);
    }

    // **The Leader held with `Q` closes the page in front** (§12.8): a help
    // page in front of the workspace area, the pointer brought inside the
    // window, where a display with no window manager sends the keys, and the
    // Leader's chord held as `Q` is pressed — the binding of the chords'
    // table, `page.close`.
    ask("page.open", opened("help", "cli")).expect("a help page opened");
    window.until("the help page in front", |line| paged(line, "text:cli"));
    keyboard_to(&mut window, &mut ask, "prompt");
    display
        .click(MARGIN)
        .expect("the pointer's press on the page's margin");
    window.until("its keyboard on the workspace area", |line| {
        word(line, "keyboard") == "workspace"
    });
    let shows_help = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        scroll_of(
            &ask("shell.read", none()).expect("the state read"),
            "help",
            "cli",
        )
        .is_some()
    };
    assert!(shows_help(&mut ask), "the help page is open");
    // The chords' table as the switch above left it: `Q`'s row may say the
    // chord modifier is held as well, which a hand then holds after the
    // Leader, as the binding reads.
    let with_chord = rows_of(&mut ask)
        .into_iter()
        .find(|(key, _)| key == "KeyQ")
        .map(|(_, chord)| chord)
        .expect("Q is bound with the Leader held");
    let modifier = match field_of(
        &ask("settings.chord.read", none()).expect("the chord modifier read"),
        "chord",
    ) {
        Some(Value::Text(ref word)) if word == "Shift" => SHIFT,
        Some(Value::Text(ref word)) if word == "Control" => CONTROL,
        Some(Value::Text(ref word)) if word == "Alt" => ALT,
        Some(Value::Text(ref word)) if word == "Super" => SUPER,
        other => panic!("a chord modifier of no key here: {other:?}"),
    };
    display
        .down(&[CONTROL, ALT, KEY_K])
        .expect("the Leader held");
    std::thread::sleep(READ_EVERY);
    if with_chord {
        display.down(&[modifier]).expect("the chord modifier held");
    }
    display
        .press(&[KEY_Q])
        .expect("Q pressed with the Leader held");
    let held: Vec<u8> = if with_chord {
        vec![modifier, KEY_K, ALT, CONTROL]
    } else {
        vec![KEY_K, ALT, CONTROL]
    };
    display.up(&held).expect("the Leader let go");
    let deadline = Instant::now() + PATIENCE;
    while shows_help(&mut ask) {
        assert!(
            Instant::now() < deadline,
            "the Leader held with Q never closed the page in front; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }

    // **The Leader, `w`, then the window's own action**, the first of the
    // `w` list's — hide (§12.9, acceptance criterion 4 by keybinding): the
    // Leader tapped onto the prompt line, tapped again to open the leader
    // menu, `W` opening the `w` list, Home onto its first, hide, Enter
    // choosing it, and Enter again sending what the prompt then asks of it.
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the Leader pressed");
    window.until("its keyboard on the prompt by the Leader", |line| {
        word(line, "keyboard") == "prompt"
    });
    display
        .chord(&[CONTROL, ALT], KEY_K)
        .expect("the Leader pressed again");
    window.until("the leader menu", |line| {
        word(line, "keyboard") == "drawer" && !labelled(line).is_empty()
    });
    display.press(&[KEY_W]).expect("W pressed in the menu");
    window.until("the w list, its keyboard on it", |line| {
        word(line, "keyboard") == "drawer" && labelled(line).is_empty()
    });
    display
        .press(&[HOME, Display::ENTER])
        .expect("Home onto hide, and Enter");
    // Hide takes a window, which the prompt then asks for, the keyboard on
    // it; Enter sends it as it stands, naming none — this window.
    window.until("the prompt asking for hide's window", |line| {
        word(line, "keyboard") == "prompt"
    });
    // **The window holds that ask before Enter is pressed**: it puts the
    // keyboard on the prompt as hide is chosen, and the ask comes back from
    // the daemon after, so an Enter pressed between the two sends nothing the
    // window knows the prompt asks about — the window still shown in a
    // pull request's run of 3701c32. Read off the state, and then a draw of
    // the window's past it: a message the info line says once the state
    // holds the ask is markup the window never drew, which it draws only
    // having taken every state before it.
    let asks_for_hide = |read: &Value| {
        field_of(read, "shell")
            .and_then(|shell| field_of(&shell, "prompt"))
            .and_then(|prompt| field_of(&prompt, "asking"))
            .and_then(|asking| field_of(&asking, "command"))
            == Some(Value::text("window.hide"))
    };
    let deadline = Instant::now() + PATIENCE;
    while !asks_for_hide(&ask("shell.read", none()).expect("the state read")) {
        assert!(
            Instant::now() < deadline,
            "the prompt never asked for hide's window"
        );
        std::thread::sleep(READ_EVERY);
    }
    let drawn: Vec<String> = window
        .heard
        .iter()
        .map(|line| word(line, "drawn").to_owned())
        .collect();
    ask(
        "info.say",
        Value::object([("text", Value::text("hide asks for its window"))]),
    )
    .expect("a message said");
    window.until("a draw past the prompt's ask", |line| {
        !drawn.iter().any(|seen| seen == word(line, "drawn"))
    });
    display.press(&[Display::ENTER]).expect("Enter sends hide");
    let shown_in_state =
        |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| match field_of(
            &ask("shell.read", none()).expect("the state read"),
            "shell",
        )
        .and_then(|shell| field_of(&shell, "windows"))
        {
            Some(Value::Array(ref windows)) => {
                windows.first().and_then(|window| field_of(window, "shown"))
                    == Some(Value::Bool(true))
            }
            _ => false,
        };
    let deadline = Instant::now() + PATIENCE;
    while shown_in_state(&mut ask) {
        assert!(
            Instant::now() < deadline,
            "the w list's hide never hid the window; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    // **Drawn hidden before it is shown again**: a line the window printed
    // before it drew the hide says it shown, and a press read off it would
    // reach a window being hidden.
    window.until("the window hidden by the w list's hide", |line| {
        word(line, "shown") == "0"
    });
    ask("leader.tap", none()).expect("the Leader tapped");
    let again = window.until("the window shown again", |line| word(line, "shown") == "1");

    // **The page of her agents** (§12.15, Stage 15's hand-off): an agent
    // made by the flow of small tasks the page goes into — her label typed
    // and finished by Enter, the flow kept by the state as she typed and
    // moved, so a window started again draws it where it stood; a budget the
    // kernel refuses said on the info line, the flow kept on its task; and
    // the budget put right, the agent made, listed on the page, granted a
    // feature by its row's flow and revoked by its row's control.
    //
    // **Drawn already where the Leader's hold closed the page in front of
    // it**, so opening it moves nothing and the window says nothing more:
    // the line the window printed once shown again is the one read then. A
    // window that once printed another line after it, for the place and the
    // size the X server told it as it was mapped again, was waited for by
    // the reading before this one — and, the window given the focus by a
    // tap on it shown, the server tells it neither.
    let draws_her_agents = |line: &str| {
        counted(line, "agents:answered").is_some() && control_at(line, "page:w:make").is_some()
    };
    ask("page.open", opened("settings", "agents")).expect("the page of her agents opened");
    let agents = if draws_her_agents(&again) {
        again
    } else {
        window.until("the page of her agents", draws_her_agents)
    };
    assert!(whole(&agents), "{agents}");
    let made_before = agents_in(&ask("agents.list", none()).expect("her agents read")).len();
    display
        .click(control_at(&agents, "page:w:make").expect("the control that makes one"))
        .expect("the pointer's press on make");
    window.until("the flow making an agent, on its first task", |line| {
        paged(line, "agents:answered:create:1")
    });
    let tabbed_in =
        |window: &mut Desktop,
         ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
            keyboard_to(window, ask, "workspace");
            display
                .press(&[Display::TAB])
                .expect("Tab onto the task's control");
            std::thread::sleep(READ_EVERY);
        };
    tabbed_in(&mut window, &mut ask);
    display.press(&[KEY_A, KEY_N]).expect("her label typed");
    let drafted = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>,
                   wanted: &(i64, Vec<(String, String)>)| {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let held = flow_of(
                &ask("shell.read", none()).expect("the state read"),
                "agents",
            );
            if held.as_ref() == Some(wanted) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the flow never stood at {wanted:?} in the state: {held:?}"
            );
            std::thread::sleep(READ_EVERY);
        }
    };
    drafted(&mut ask, &(1, vec![("label".to_owned(), "an".to_owned())]));
    display
        .press(&[Display::ENTER])
        .expect("Enter finishes the task");
    drafted(&mut ask, &(2, vec![("label".to_owned(), "an".to_owned())]));
    drop(window);
    let mut window = Desktop::start(&desktop, &display, &installed.root().join("home-flow"));
    let resumed = window.until(
        "the flow on its second task, in a window started again",
        |line| {
            word(line, "shown") == "1"
                && !word(line, "page").starts_with("0x")
                && paged(line, "agents:answered:create:2")
        },
    );
    assert!(whole(&resumed), "{resumed}");
    ask("window.resize", sized(320, 240)).expect("the window at its least");
    let least = window.until("the flow in the smallest window", |line| {
        paged(line, "agents:answered:create:2") && word(line, "page") == "320x240"
    });
    assert!(whole(&least), "{least}");
    ask("window.resize", sized(800, 600)).expect("the window resized");
    window.until("the window back at its size", |line| {
        word(line, "page") == "800x600"
    });
    tabbed_in(&mut window, &mut ask);
    display
        .press(&[DIGIT_0, Display::ENTER])
        .expect("a budget of nothing");
    let invalid = nc_catalog::ErrorCode::ValidationArgumentsInvalid.code();
    let deadline = Instant::now() + PATIENCE;
    while !message_of(&ask("shell.read", none()).expect("the state read")).contains(invalid) {
        assert!(
            Instant::now() < deadline,
            "the budget refused was never said: {}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_eq!(
        flow_of(
            &ask("shell.read", none()).expect("the state read"),
            "agents"
        )
        .map(|(task, _)| task),
        Some(2),
        "a refusal left the flow"
    );
    display
        .press(&[BACKSPACE, DIGIT_5, Display::ENTER])
        .expect("the budget put right");
    let deadline = Instant::now() + PATIENCE;
    let made = loop {
        let listed = agents_in(&ask("agents.list", none()).expect("her agents read"));
        if listed.len() > made_before {
            break listed.last().cloned().expect("the agent made");
        }
        assert!(
            Instant::now() < deadline,
            "the agent was never made; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    };
    assert_eq!((made.1.as_str(), made.2), ("an", 5), "{made:?}");
    // **And an agent granted the interface for a minute**, the least a grant
    // is made for, listed after hers: the steps below take most of that
    // minute, and the window then waits out the rest of it (below).
    let lapsing = nc_daemon::testing::the_agent_made(
        &ask(
            "agents.create",
            Value::object([
                ("label", Value::text("lapsing")),
                ("budget", Value::Integer(1)),
            ]),
        )
        .expect("an agent made to hold a grant that lapses"),
    )
    .to_crockford();
    let granted_for_a_minute =
        |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>, feature: &str| {
            ask(
                "agents.grant",
                Value::object([
                    ("agent", Value::text(lapsing.as_str())),
                    ("feature", Value::text(feature)),
                    ("minutes", Value::Integer(1)),
                    ("reason", Value::text("lapses")),
                ]),
            )
            .expect("a grant for a minute");
            until_of(
                &ask("agents.list", none()).expect("her agents read"),
                &lapsing,
                feature,
            )
            .expect("the grant made, live until a minute on")
        };
    let mut lapses_at = granted_for_a_minute(&mut ask, "interface");
    let listed = window.until("the page of her agents listing it", |line| {
        counted(line, "agents:answered").is_some()
            && control_at(line, &format!("page:w:grant:{}", made.0)).is_some()
    });
    display
        .click(control_at(&listed, &format!("page:w:grant:{}", made.0)).expect("its grant"))
        .expect("the pointer's press on grant");
    window.until("the flow granting it a feature", |line| {
        paged(line, "agents:answered:grant:1")
    });
    tabbed_in(&mut window, &mut ask);
    display
        .press(&[
            KEY_I,
            KEY_N,
            KEY_T,
            KEY_E,
            KEY_R,
            KEY_F,
            KEY_A,
            KEY_C,
            KEY_E,
            Display::ENTER,
        ])
        .expect("the feature typed");
    window.until("the flow on its second task", |line| {
        paged(line, "agents:answered:grant:2")
    });
    tabbed_in(&mut window, &mut ask);
    display
        .press(&[DIGIT_5, Display::ENTER])
        .expect("the minutes typed");
    window.until("the flow on its third task", |line| {
        paged(line, "agents:answered:grant:3")
    });
    tabbed_in(&mut window, &mut ask);
    display
        .press(&[KEY_A, KEY_N, Display::ENTER])
        .expect("the reason typed");
    let granted = |ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>| {
        agents_in(&ask("agents.list", none()).expect("her agents read"))
            .into_iter()
            .find(|agent| agent.0 == made.0)
            .map(|agent| agent.3)
    };
    let deadline = Instant::now() + PATIENCE;
    while granted(&mut ask) != Some(1) {
        assert!(
            Instant::now() < deadline,
            "the grant was never made; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    let listed = window.until("the page of her agents, the grant listed", |line| {
        counted(line, "agents:answered").is_some()
            && control_at(line, &format!("page:w:revoke:{}", made.0)).is_some()
    });
    display
        .click(control_at(&listed, &format!("page:w:revoke:{}", made.0)).expect("its revoke"))
        .expect("the pointer's press on revoke");
    let deadline = Instant::now() + PATIENCE;
    while granted(&mut ask) != Some(0) {
        assert!(
            Instant::now() < deadline,
            "the agent was never revoked; the info line says {:?}",
            message_of(&ask("shell.read", none()).expect("the state read"))
        );
        std::thread::sleep(READ_EVERY);
    }
    // **An agent made elsewhere reaches the page of her agents**: one made
    // through the suite's own connection, as `noctua` makes one, the window
    // running nothing, is listed once its unit is kept.
    let made_so_far = agents_in(&ask("agents.list", none()).expect("her agents read")).len();
    window.until(
        "the page of her agents listing every agent she made",
        |line| counted(line, "agents:answered") == Some(made_so_far),
    );
    ask(
        "agents.create",
        Value::object([
            ("label", Value::text("elsewhere")),
            ("budget", Value::Integer(3)),
        ]),
    )
    .expect("an agent made outside the window");
    window.until(
        "the page of her agents listing the agent made elsewhere",
        |line| counted(line, "agents:answered") == Some(made_so_far + 1),
    );

    // **A flow driven by the keyboard alone says each step by the focus**
    // (§10.10): Tab from the workspace area onto the control that makes an
    // agent, Enter, and the keyboard is on the first task's heading — a
    // screen reader reads the task's name there — not on the area; Tab onto
    // its control, a label typed and Enter, and it is on the second task's;
    // Tab, a budget and Enter, and the agent is made.
    keyboard_to(&mut window, &mut ask, "workspace");
    let probed = |window: &mut Desktop,
                  ask: &mut dyn FnMut(&str, Value) -> Result<Value, nc_ipc::Refusal>,
                  what: &str,
                  wanted: &dyn Fn(&str) -> bool| {
        let deadline = Instant::now() + PATIENCE;
        let mut said = 0_u32;
        loop {
            said += 1;
            ask(
                "info.say",
                Value::object([("text", Value::text(format!("probe {said}")))]),
            )
            .expect("a message said");
            let line = window.until("the window drawn again", |_| true);
            if wanted(&line) {
                return line;
            }
            assert!(
                Instant::now() < deadline,
                "the window never showed {what}: {line}"
            );
            std::thread::sleep(READ_EVERY);
        }
    };
    let on = |line: &str, found: &str| {
        word(line, "pageable").split(';').any(|one| {
            one.rsplit_once('@')
                .is_some_and(|(named, _)| named == found)
        })
    };
    display.press(&[Display::TAB]).expect("Tab onto make");
    probed(&mut window, &mut ask, "the keyboard on make", &|line| {
        on(line, "focus=page:w:make")
    });
    display.press(&[Display::ENTER]).expect("Enter on make");
    probed(
        &mut window,
        &mut ask,
        "the keyboard on the first task's heading",
        &|line| paged(line, "agents:answered:create:1") && on(line, "task=noctua-w-flow:1*"),
    );
    display.press(&[Display::TAB]).expect("Tab onto the label");
    std::thread::sleep(READ_EVERY);
    display
        .press(&[KEY_J, Display::ENTER])
        .expect("a label typed and the task finished");
    probed(
        &mut window,
        &mut ask,
        "the keyboard on the second task's heading",
        &|line| paged(line, "agents:answered:create:2") && on(line, "task=noctua-w-flow:2*"),
    );
    display.press(&[Display::TAB]).expect("Tab onto the budget");
    std::thread::sleep(READ_EVERY);
    display
        .press(&[DIGIT_5, Display::ENTER])
        .expect("a budget typed and the flow finished");
    window.until("the agent made by the keyboard alone, listed", |line| {
        counted(line, "agents:answered") == Some(made_so_far + 2)
    });

    // **A grant passing its time is drawn as expired by the window alone**
    // (`nc_desktop::pages::lapsed_in`): `agents.list` answers a grant until
    // it is ended, its time up or not, and no unit of work closes as one
    // passes it, so nothing the daemon says moves the page then — the
    // window, asked nothing, is woken at the grant's `valid_until` by a
    // thread of its own (`nc_desktop::host::woken_at`), since on Linux its
    // loop meets no moment by itself, and draws the page again, the grant
    // said as expired. The minute granted above, too near its end by now, is
    // granted again on another feature and waited out whole.
    if lapses_at <= wall_ms() + LEAD_MS {
        lapses_at = granted_for_a_minute(&mut ask, "naming");
    }
    let still = crate::settled(&mut window, &mut ask);
    let left = lapses_at.saturating_sub(wall_ms());
    assert!(
        left > 0,
        "the window settled past the grant's time, so what it drew says nothing of it: {still}"
    );
    let before = expired(&still).expect("the page of her agents listing them");
    window.within(
        Duration::from_millis(left + LATE_MS),
        &format!("the grant live until {lapses_at} drawn as expired, the window asked nothing"),
        |line| expired(line) == Some(before + 1),
    );
}
