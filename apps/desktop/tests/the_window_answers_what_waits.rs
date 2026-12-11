//! The desktop a real daemon starts: it attaches by the secret the daemon
//! handed it and stays attached while nothing is asked, shows its window for
//! a call the daemon holds and asks the person about it, the oldest first,
//! the keyboard on the question whatever the state says meanwhile and back
//! where the state says once it is answered, sends the person's own press as
//! a confirm or a decline once the question has stood to be read — and never
//! the second press of a double press as the next question's answer — asks
//! a call made in the window itself there as its own, the window going on
//! with what it asks and the commands it runs while that call waits, draws a question's every argument
//! whole, draws a plugin's surface where a page shows it and again as the
//! plugin renders it anew, the keyboard kept in the workspace area holding it, sends a press of its control as `surfaces.activate` and says a
//! refusal of one on its info line, says to the state the size and the place
//! the system's own gesture gives its window, closes as the system asks it
//! to, says its daemon is lost, counts down and restores it, and retires once
//! the daemon restored starts a desktop of its own (`NOCTUA.md §11.1`,
//! §11.6, §12.1, §12.2, §12.17).
//!
//! **A real daemon starts the real binary.** The daemon is a child of this
//! suite's own binary told to serve a scratch install (`nc_daemon::testing`),
//! on a display the test is handed, with the built `noctua-desktop` linked
//! beside the install's manifest under the name the install gives its
//! desktop — so the daemon starts it itself, detached, hands it its secret,
//! and writes what it prints to the install's own `desktop.err`, which this
//! suite reads as it grows. Nothing here attaches for it or answers for it:
//! the suite asks as the CLI does, on connections that are not the
//! desktop's, and **presses real keys and a real pointer's button** on the
//! display (`nc_platform::testing::Display::press`, `click`), which reach the
//! window as a hand's would. **And it is the window manager there is none
//! of**: the system's own gestures — a drag that moves or resizes the window,
//! a close — reach a window as a window manager's requests, so this suite's
//! own client of the display makes those requests
//! (`nc_platform::testing::Display::arrange`, `ask_to_close`), which the
//! server carries out and tells the window's toolkit of exactly as it would a
//! window manager's.
//!
//! **It waits where a person would**: a question takes no answer until it
//! has stood for the catalog's `interface_answer_after_ms`
//! (`nc_desktop::over::ANSWER_AFTER`), so each press meant to answer comes
//! after that, and the one meant to answer nothing — a double press's second
//! — before; one held call is left to its wait's end, `confirmation_ttl_ms`,
//! and another is read for longer than `ipc_silent_after_ms` before it is
//! answered — the two waits no shorter run would meet, and the ones a
//! connection that says nothing between two requests does not survive.
//!
//! **The held calls are the CLI's own**, run in-process (`nc_cli::run`): a
//! command that cannot be undone, the reference plugin's
//! `reference.irreversible.do` — the plugin installed in the scratch install
//! as its sources build it today (`nc_kernel::component_for_tests`), the
//! daemon loading it as any install's — declined once and confirmed once,
//! each ending in the exit code the CLI gives it; and MCP switched on
//! (`settings.mcp.set`), which waits for the person as such a command does
//! (§12.15) and is asked in the same dialog without the mark. The same plugin
//! shows the surface (`reference.ui.show`).
//!
//! **No agent renders a surface here**: the household's pack lets an agent
//! reach no plugin's command — naming and finding alone (§12.1) — so no
//! agent's call tree can render one in a real daemon, whose pack is the one
//! it was built with. The kernel's own suite holds that refusal
//! (`NC-KERN-0035`) with a permit a test adds; the window says it as any
//! refusal of `surfaces.activate`, which this suite holds by a press the
//! kernel refuses — a button that would run what cannot be undone, since a
//! press is never a confirmation.
//!
//! **The daemon restored is this binary too**: the install's daemon, where
//! the alert line's countdown starts it, is a script that runs this suite's
//! binary told to restore, as `noctua-daemon --restored` does, in the
//! environment the window starts it with (`nc_desktop::host::started`) —
//! **with no display of its own**, since the window takes the variables that
//! name one out of what it starts: the desktop it starts is started only
//! where the window it retired announced it runs. **And every desktop asks
//! for the Leader as a real install's does**
//! (`nc_desktop::host::ASKS_FOR_THE_LEADER`), so the Leader pressed once a
//! daemon was restored shows the window of the desktop that daemon started:
//! started with the window's display, a restored daemon started its desktop
//! as its kernel served, while the window it would retire still held the
//! chord, and the X server refused that desktop the chord, which reached
//! nothing once the window that held it ended.
//!
//! **It stands aside where a test may press no key** — on macOS and Windows
//! (`nc_platform::system::A_TEST_PRESSES_A_KEY`) — saying so by the system's
//! name; the Linux job runs it.
//!
//! It spawns a process, so no mutation command runs it.

use std::io::{Read as _, Seek as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use nc_canon::Value;
use nc_cli::exit::Exit;
use nc_daemon::testing::{Installed, PATIENCE};
use nc_platform::testing::Display;

/// What tells a child of this binary to serve the install it names.
const SERVES: &str = "NC_DESKTOP_ANSWERS_SERVES";

/// What tells a child of this binary to serve as a restorer starts a daemon.
const RESTORES: &str = "NC_DESKTOP_ANSWERS_RESTORES";

/// What tells a child of this binary to do what the install's CLI's `start`
/// does before it starts a daemon, and nothing more ([`as_the_cli_starts`]).
///
/// A child of its own, so the daemon the start runs next, and every desktop
/// that daemon starts, carries no such word.
const STARTS: &str = "NC_DESKTOP_ANSWERS_STARTS";

/// The one test, by the name the harness filters it with.
const NAME: &str = "the_desktop_its_daemon_started_answers_what_waits_and_restores_it";

/// How often the file a desktop prints to is read again.
const READ_EVERY: Duration = Duration::from_millis(50);

/// The reference plugin's manifest as an installer grants it: what it shows
/// a surface with among it.
const GRANTED: &str = "id = \"noctua:reference\"\nnamespace = \"reference\"\ncapabilities = \
                       [\"context\", \"store\", \"blobs.read\", \"blobs.write\", \
                       \"commands.dispatch\", \"commands.begin\", \"events.publish\", \"ui\", \
                       \"timers\"]\n";

/// A form the reference plugin shows: a heading, an input holding a text
/// before anything is typed, a button writing the photo's note with it, and
/// a button doing what cannot be undone.
const FORM: &str = r#"{"node":"column","children":[{"node":"heading","text":"Notes","level":2},{"node":"input","name":"text","label":"Text","value":"kept by a press"},{"node":"button","label":"Save","command":"reference.note.put","args":{"note":"photo"},"bind":["text"]},{"node":"button","label":"Do","command":"reference.irreversible.do","args":{"note":"photo"}}]}"#;

/// The same surface rendered anew: its input and the one button writing the
/// note.
const FORM_AGAIN: &str = r#"{"node":"column","children":[{"node":"input","name":"text","label":"Text","value":"again"},{"node":"button","label":"Save","command":"reference.note.put","args":{"note":"photo"},"bind":["text"]}]}"#;

/// A note named by one long word, a hash's 64 hexadecimal digits: an argument
/// wider than the question that asks about a call naming it, with no place a
/// line may break.
const LONG_NOTE: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

/// The world of `layout`'s profile written again with [`LONG_NOTE`] beside
/// the photo, shared as the photo is, so a call naming it is decided as one
/// naming the photo: the world a test's install is given holds no note whose
/// name is wider than a question.
fn with_the_long_note(layout: &nc_channel::Layout) {
    use std::io::Write as _;
    let text = std::fs::read_to_string(&layout.world).expect("the profile's world");
    let world = nc_canon::parse(&text).expect("a world");
    let Value::Object(fields) = &world else {
        panic!("the profile's world is no object: {text}");
    };
    let mut fields = fields.clone();
    let Some(Value::Array(entities)) = fields.get_mut("world") else {
        panic!("the profile's world holds no entities: {text}");
    };
    let named = |entity: &Value| {
        field(entity, "uid")
            .and_then(|uid| field(uid, "id"))
            .cloned()
    };
    let Some(Value::Object(photo)) = entities
        .iter()
        .find(|entity| named(entity) == Some(Value::text("photo")))
    else {
        panic!("the profile's world holds no photo: {text}");
    };
    let mut long = photo.clone();
    long.insert(
        "uid".to_owned(),
        Value::object([
            ("type", Value::text("Content")),
            ("id", Value::text(LONG_NOTE)),
        ]),
    );
    entities.push(Value::Object(long));
    std::fs::remove_file(&layout.world).expect("the world is removed");
    nc_platform::create_private(&layout.world)
        .expect("the world is made again")
        .write_all(Value::Object(fields).to_canonical().as_bytes())
        .expect("the world is written again");
}

/// How long a window prints nothing before it is taken to have settled: two
/// orders of magnitude above a round trip of the channel, and as many below
/// [`PATIENCE`].
const QUIET: Duration = Duration::from_secs(2);

/// How many pictures the gallery shows: each read by the window, one after
/// another, a refusal each, which the daemon answers in a few milliseconds —
/// seconds of them in all, as `ui_tree_nodes` lets a tree hold.
const PICTURES: usize = 600;

/// How soon a letter typed, or a call held, gets through while a gallery's
/// pictures are read: five times the 95th percentile §12.10 sets a step, so a
/// machine under load does not miss it, and a fraction of what the pictures
/// held either back for, read where the window asks everything else.
const LET_THROUGH: Duration = Duration::from_millis(1_000);

/// `P`, as an X server numbers it: the Linux kernel's code for the key,
/// plus 8.
const KEY_P: u8 = 33;

/// The keys a keyboard's left Control, Alt, Shift and Super are, and its
/// Space, as an X server numbers them: the Linux kernel's codes for the keys,
/// plus 8 — what the Leader is pressed with ([`leader_keys`]).
const CONTROL: u8 = 37;
/// The left Alt.
const ALT: u8 = 64;
/// The left Shift.
const SHIFT: u8 = 50;
/// The left Super.
const SUPER: u8 = 133;
/// Space.
const SPACE: u8 = 65;

/// The keys `leader` is pressed with on an X server: its modifiers, held in
/// its order, and its key.
fn leader_keys(leader: nc_schema::keys::Leader) -> (Vec<u8>, u8) {
    use nc_schema::keys::{Key, Modifier};
    let held = leader
        .modifiers()
        .into_iter()
        .map(|modifier| match modifier {
            Modifier::Control => CONTROL,
            Modifier::Alt => ALT,
            Modifier::Shift => SHIFT,
            Modifier::Super => SUPER,
        })
        .collect();
    let key = match leader.key() {
        Key::Space => SPACE,
        other => panic!("a Leader on a key this suite does not press: {other:?}"),
    };
    (held, key)
}

/// What a desktop the daemon started prints, read from the file the daemon
/// gave it as its standard error, from where the last reading ended — and
/// from its start again once the daemon made the file anew for another
/// desktop.
struct Printed {
    /// The file.
    path: PathBuf,
    /// How much of it was read.
    read: u64,
    /// The end of the last line read, where it was not whole yet.
    partial: String,
    /// Every whole line read so far, for a failure to show.
    heard: Vec<String>,
    /// The lines read and not yet looked at by [`Printed::until`]: a line
    /// printed after the one a step waited for is the next step's to find.
    unseen: std::collections::VecDeque<String>,
}

/// What the desktop printed is shown with any failure of the suite, not only
/// one of a step that waited for a line: an answer the call did not get is
/// read off what the window drew around it.
impl Drop for Printed {
    /// Every line read so far, printed where the suite is failing.
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.lines();
            println!("the desktop printed:\n{}", self.heard.join("\n"));
        }
    }
}

impl Printed {
    /// What is printed to `path`, none of it read yet.
    fn at(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            read: 0,
            partial: String::new(),
            heard: Vec::new(),
            unseen: std::collections::VecDeque::new(),
        }
    }

    /// Everything printed so far set aside, so the next [`Printed::until`]
    /// looks only at what is printed from now on: where a line printed before
    /// a step would hold of what the step waits for.
    fn fresh(&mut self) {
        self.lines();
        self.unseen.clear();
    }

    /// Every line not looked at yet: those read and kept for the next step,
    /// and those printed since the last reading.
    fn since(&mut self) -> Vec<String> {
        let mut lines: Vec<String> = self.unseen.drain(..).collect();
        lines.extend(self.lines());
        lines
    }

    /// The whole lines printed since the last reading.
    fn lines(&mut self) -> Vec<String> {
        let Ok(mut file) = std::fs::File::open(&self.path) else {
            return Vec::new();
        };
        let length = file.metadata().map_or(0, |metadata| metadata.len());
        if length < self.read {
            self.read = 0;
            self.partial.clear();
        }
        let mut text = String::new();
        if file.seek(std::io::SeekFrom::Start(self.read)).is_err()
            || file.read_to_string(&mut text).is_err()
        {
            return Vec::new();
        }
        self.read += u64::try_from(text.len()).expect("a length");
        self.partial.push_str(&text);
        let mut lines = Vec::new();
        while let Some((line, rest)) = self.partial.split_once('\n') {
            lines.push(line.to_owned());
            self.partial = rest.to_owned();
        }
        self.heard.extend(lines.iter().cloned());
        lines
    }

    /// The first line not looked at yet that `wanted` holds of, within
    /// [`PATIENCE`] — those before it looked at and passed, those after it
    /// kept for the next step; the suite fails naming `what`, with everything
    /// printed, otherwise.
    fn until(&mut self, what: &str, wanted: impl Fn(&str) -> bool) -> String {
        let deadline = Instant::now() + PATIENCE;
        loop {
            while let Some(line) = self.unseen.pop_front() {
                if wanted(&line) {
                    return line;
                }
            }
            let read = self.lines();
            self.unseen.extend(read);
            if !self.unseen.is_empty() {
                continue;
            }
            assert!(
                Instant::now() < deadline,
                "the desktop never printed {what} within {PATIENCE:?}; it printed:\n{}",
                self.heard.join("\n")
            );
            std::thread::sleep(READ_EVERY);
        }
    }
}

/// Whether the witnessed line `line` says `word`.
fn says(line: &str, word: &str) -> bool {
    line.starts_with("noctua-desktop: witnessed ") && line.split(' ').any(|said| said == word)
}

/// What the witnessed line `line` says of `name`, as its `name=value` word;
/// nothing where it says none.
fn word<'a>(line: &'a str, name: &str) -> &'a str {
    line.split(' ')
        .find_map(|word| word.strip_prefix(name)?.strip_prefix('='))
        .unwrap_or("")
}

/// Whether the witnessed line `line` shows the part `part`.
fn shows(line: &str, part: &str) -> bool {
    word(line, "shows").split(',').any(|shown| shown == part)
}

/// The alert line the witnessed line `line` says the window draws: what it
/// says, by its word (`nc_ipc::alert::Said::word`), what its control offers,
/// by its word, whether it counts down, and where its control's middle is on
/// the screen; nothing where it draws none.
fn alert_of(line: &str) -> Option<(String, String, bool, (i16, i16))> {
    let (found, middle) = word(line, "pageable")
        .split(';')
        .find_map(|one| one.strip_prefix("alert=")?.rsplit_once('@'))?;
    let mut parts = found.split(':');
    let (said, offer, counting) = (parts.next()?, parts.next()?, parts.next()?);
    let (left, top) = pair(word(line, "at"))?;
    let (across, down) = pair(middle)?;
    // Each CSS pixel as many of the screen's as the page's scale says: the
    // line is the window's lowest part, where one to one would press above it.
    let scale: i32 = word(line, "scale").parse().unwrap_or(1_000);
    let scaled = |pixels: i16| i16::try_from((i32::from(pixels) * scale + 500) / 1_000).ok();
    Some((
        said.to_owned(),
        offer.to_owned(),
        counting == "1",
        (left + scaled(across)?, top + scaled(down)?),
    ))
}

/// Whether the witnessed line `line` shows no question, the window attached
/// and the keyboard on the prompt line, where the state puts it.
fn answered(line: &str) -> bool {
    says(line, "attached=1") && !shows(line, "question") && says(line, "keyboard=prompt")
}

/// The two numbers `pair` writes as `<x>,<y>`.
fn pair(pair: &str) -> Option<(i16, i16)> {
    let (across, down) = pair.split_once(',')?;
    Some((across.parse().ok()?, down.parse().ok()?))
}

/// The call whose question the witnessed line `line` shows open, by its
/// serial, and where its control that confirms has its middle on the screen:
/// the window's corner and the control's place in its page, one CSS pixel
/// being one of the screen's on a display of the test's own.
fn asked(line: &str) -> (u64, (i16, i16)) {
    let (serial, middle) = word(line, "asked")
        .split_once('@')
        .expect("a question open");
    let (left, top) = pair(word(line, "at")).expect("the window's corner");
    let (across, down) = pair(middle).expect("the confirming control's middle");
    (
        serial.trim_end_matches('!').parse().expect("a serial"),
        (left + across, top + down),
    )
}

/// Whether the question the witnessed line `line` shows open bears the mark
/// of a call that cannot be undone.
fn marked(line: &str) -> bool {
    word(line, "asked")
        .split_once('@')
        .is_some_and(|(serial, _)| serial.ends_with('!'))
}

/// The hooks of the controls of the surfaces the witnessed line `line` says
/// the page draws, in their order.
fn pressable(line: &str) -> Vec<&str> {
    match word(line, "pressable") {
        "-" | "" => Vec::new(),
        listed => listed
            .split(';')
            .filter_map(|one| one.split_once('@').map(|(hook, _)| hook))
            .collect(),
    }
}

/// Where the middle of the control `hook` the witnessed line `line` says the
/// page draws is on the screen: the window's corner and the control's place
/// in its page.
fn pressed_at(line: &str, hook: &str) -> (i16, i16) {
    let middle = word(line, "pressable")
        .split(';')
        .find_map(|one| one.strip_prefix(hook)?.strip_prefix('@'))
        .unwrap_or_else(|| panic!("the page draws no {hook}: {line}"));
    let (left, top) = pair(word(line, "at")).expect("the window's corner");
    let (across, down) = pair(middle).expect("the control's middle");
    (left + across, top + down)
}

/// The field `name` of `value`, where it is an object.
fn field<'a>(value: &'a Value, name: &str) -> Option<&'a Value> {
    match value {
        Value::Object(fields) => fields.get(name),
        _ => None,
    }
}

/// What the state holds of a window: whether it is shown, its size and its
/// place, where it holds them.
type Arranged = (bool, Option<(i64, i64)>, Option<(i64, i64)>);

/// What the state `shell.read` answered, `read`, holds of its first window.
fn window_of(read: &Value) -> Arranged {
    let window = field(read, "shell")
        .and_then(|shell| field(shell, "windows"))
        .and_then(|windows| match windows {
            Value::Array(windows) => windows.first(),
            _ => None,
        })
        .expect("a window");
    let integer = |name: &str| match field(window, name) {
        Some(Value::Integer(value)) => Some(*value),
        _ => None,
    };
    (
        field(window, "shown") == Some(&Value::Bool(true)),
        integer("width").zip(integer("height")),
        integer("x").zip(integer("y")),
    )
}

/// What the info line of the state `shell.read` answered, `read`, says.
fn message_of(read: &Value) -> String {
    match field(read, "shell")
        .and_then(|shell| field(shell, "info"))
        .and_then(|info| field(info, "message"))
    {
        Some(Value::Text(message)) => message.clone(),
        _ => String::new(),
    }
}

/// The window the desktop `printed` is of hidden, through `run`, and the
/// Leader pressed on `display` by `keys` ([`leader_keys`]): the window shown
/// by the press, and the info line saying nothing of the chord taken: the
/// Leader reaches the desktop started `after` what the step names.
///
/// **Not that its registration was granted the chord at once.** On X11 one
/// refused it while the window it replaced still held it asks again for
/// `nc_platform::leader::ASKED_AGAIN_FOR` with nothing said, and is granted
/// it at its first try after that window gave it back. The step has waited
/// for the giving back ([`until_retired`]) before this, and not for that
/// try, which comes up to a quarter of a second later; so an overlap shorter
/// than that bound passes here, unless the press lands before the try, where
/// it meets no grab and the window is never shown. That none comes is held
/// by the restorer's mark of a start that names a display, and by
/// `a_window_that_retired_gives_the_chord_back_before_it_announces_where_it_runs`
/// among the host's tests.
fn the_leader_shows_it(
    display: &Display,
    printed: &mut Printed,
    run: &mut dyn FnMut(&str, Value) -> Value,
    (held, key): (&[u8], u8),
    after: &str,
) {
    printed.fresh();
    run("window.hide", none());
    printed.until(&format!("its window hidden {after}"), |line| {
        says(line, "shown=0")
    });
    let taken = nc_catalog::ErrorCode::ChannelLeaderTaken.code();
    let said = message_of(&run("shell.read", none()));
    assert!(
        !said.contains(taken),
        "the desktop started {after} was refused the Leader's chord: {said}"
    );
    display.chord(held, key).expect("the Leader pressed");
    printed.until(&format!("its window shown by the Leader {after}"), |line| {
        says(line, "shown=1")
    });
}

/// What a desktop printed to `file` — its standard error, opened before the
/// daemon made the file anew for the next — read until it says it retired
/// (`nc_desktop::host::RETIRED`), within [`PATIENCE`]; the suite fails naming
/// `what` otherwise.
fn until_retired(file: &mut std::fs::File, what: &str) {
    let deadline = Instant::now() + PATIENCE;
    let mut said = String::new();
    while !said
        .lines()
        .any(|line| line == format!("noctua-desktop: {}", nc_desktop::host::RETIRED))
    {
        assert!(
            Instant::now() < deadline,
            "{what} never retired; it printed last:\n{said}"
        );
        std::thread::sleep(READ_EVERY);
        file.seek(std::io::SeekFrom::Start(0)).expect("read again");
        said.clear();
        file.read_to_string(&mut said).expect("what it printed");
    }
}

/// The part the state `shell.read` answered, `read`, puts seat 1's keyboard
/// on, by its word; `-` where it puts it on none.
fn keyboard_of(read: &Value) -> String {
    let seats = field(read, "shell").and_then(|shell| field(shell, "seats"));
    let Some(Value::Array(seats)) = seats else {
        return "-".to_owned();
    };
    seats
        .iter()
        .find(|seat| matches!(field(seat, "seat"), Some(Value::Integer(1))))
        .and_then(|seat| field(seat, "focus"))
        .and_then(|focus| match field(focus, "region") {
            Some(Value::Text(region)) => Some(region.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "-".to_owned())
}

/// What a page of the journal `dev.journal.read` answered, `page`, holds:
/// each entry's command, with how it was decided, the oldest first, and the
/// sequence the next page starts from.
fn journaled(page: &Value) -> (Vec<(String, String)>, i64) {
    let text = |value: Option<&Value>| match value {
        Some(Value::Text(text)) => text.clone(),
        _ => String::new(),
    };
    let entries = match field(page, "entries") {
        Some(Value::Array(entries)) => entries
            .iter()
            .map(|entry| {
                (
                    text(field(entry, "resource").and_then(|resource| field(resource, "command"))),
                    text(field(entry, "result")),
                )
            })
            .collect(),
        _ => panic!("a page of the journal holds no entries: {page:?}"),
    };
    match field(page, "next") {
        Some(Value::Integer(next)) => (entries, *next),
        _ => panic!("a page of the journal says no next: {page:?}"),
    }
}

/// The size the witnessed line `line` says the page is, as two numbers.
fn page_of(line: &str) -> (i64, i64) {
    let (width, height) = word(line, "page").split_once('x').expect("a size");
    (
        width.parse().expect("a width"),
        height.parse().expect("a height"),
    )
}

/// Whether the page the witnessed line `line` says is the one a window
/// of `width` × `height` of the screen's pixels holds, at the line's scale.
///
/// Each way nearer that size than `half` of the screen's pixels: the engine
/// says a page in whole CSS pixels, a pixel short of what the scale gives
/// (594 wide for 620 at 1.042), so a closer match fails it; and a `half`
/// that is half what a drag moves the size by at a step tells its last
/// step's page from every other step's. Nothing where the line says no
/// scale.
fn sized_as(line: &str, (width, height): (u16, u16), half: u16) -> bool {
    let Ok(scale) = word(line, "scale").parse::<i64>() else {
        return false;
    };
    let (across, down) = page_of(line);
    let near = |page: i64, screen: u16| {
        (page * scale - i64::from(screen) * 1_000).abs() < i64::from(half) * 1_000
    };
    near(across, width) && near(down, height)
}

/// The CLI run with `line`, in English, against the daemon of `found`, on a
/// thread of its own, since a call held waits for the person: how it ended.
fn cli(
    found: &nc_channel::found::Found,
    line: &[&str],
) -> std::thread::JoinHandle<nc_cli::Outcome> {
    let found = found.clone();
    let argv: Vec<std::ffi::OsString> = line.iter().map(std::ffi::OsString::from).collect();
    std::thread::spawn(move || nc_cli::run(&argv, &found, &nc_cli::Env::of(|_| None)))
}

/// The serials of the calls the daemon holds, as `confirmations.list`
/// answers them, oldest first.
fn held(listed: &Value) -> Vec<u64> {
    let mut serials: Vec<u64> = listed
        .to_canonical()
        .split("\"serial\":")
        .skip(1)
        .filter_map(|after| {
            let digits: String = after.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect();
    serials.sort_unstable();
    serials
}

/// How long a question is left to stand before this suite answers it: what
/// the window holds an answer to (`nc_desktop::over::ANSWER_AFTER`, the
/// catalog's `interface_answer_after_ms`), and a margin for the page's own
/// clock, which starts when it draws the question.
fn stands() -> Duration {
    nc_desktop::over::ANSWER_AFTER + Duration::from_millis(400)
}

/// How far apart the two presses of a double press are pressed: the longest
/// pause a system's default takes as one (GTK's 400 ms, Windows' and macOS's
/// 500 ms) less a tenth, and well inside the time a question stands.
const DOUBLE_PRESS: Duration = Duration::from_millis(400);

/// An empty object: a command's arguments where it takes none.
fn none() -> Value {
    Value::object(Vec::<(&str, Value)>::new())
}

/// The variables the daemon is started with, so the desktop it starts has
/// them: the display the test is handed and a home of its own under
/// `scratch`, each read off a command they were handed to — a variable taken
/// away written as empty, which names no display — and `GDK`'s backend the X
/// server's, so no window reaches a session of the person's.
fn environment(display: &Display, scratch: &Path) -> Vec<(String, std::ffi::OsString)> {
    #[expect(
        clippy::disallowed_methods,
        reason = "a command never started: the display's variables are read off it, since the \
                  display hands them to a command and to nothing else"
    )]
    let mut command = std::process::Command::new("never-started");
    display.handed_to(&mut command);
    let mut variables: Vec<(String, std::ffi::OsString)> = command
        .get_envs()
        .map(|(name, value)| {
            (
                name.to_string_lossy().into_owned(),
                value.map(std::ffi::OsStr::to_owned).unwrap_or_default(),
            )
        })
        .collect();
    let home = scratch.join("home");
    nc_platform::create_private_directory(&home).expect("a home");
    for (variable, directory) in [
        ("HOME", "."),
        ("XDG_DATA_HOME", "data"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_STATE_HOME", "state"),
    ] {
        let path = home.join(directory);
        if !path.is_dir() {
            nc_platform::create_private_directory(&path).expect("a base directory");
        }
        variables.push((variable.to_owned(), path.into_os_string()));
    }
    variables.push(("GDK_BACKEND".to_owned(), "x11".into()));
    variables.push(("MESA_SHADER_CACHE_DISABLE".to_owned(), "true".into()));
    variables
}

/// What the install's CLI does before it starts the daemon of the install
/// beside `executable`, as `noctua start` does it (`free_to_start` in
/// `apps/cli/src/control.rs`): it waits for a daemon still stopping to let
/// the profile go, and only then takes the `stopped` mark away.
///
/// **A daemon asked to stop holds its instance lock until it has drained**,
/// kept the interface's state and closed its store, and the window says it
/// is not running as soon as it answers that it is stopping. A restorer
/// started meanwhile ends at once as one already up, and the window, the
/// line's control pressed, counts nothing down after it: so a stand-in that
/// started the restorer at once restored nothing whenever the stop was slow,
/// measured with three seconds planted before the daemon lets its lock go.
fn as_the_cli_starts(executable: &Path) {
    let found = nc_channel::found::beside(executable).expect("the install");
    let layout = &found.layout;
    let lock = layout
        .instance_lock
        .file_name()
        .expect("the instance lock's name")
        .to_string_lossy()
        .into_owned();
    let deadline = Instant::now() + PATIENCE;
    loop {
        let held = nc_platform::try_hold(&layout.state, &lock, &found.user)
            .expect("whether a daemon holds the profile");
        // Let go at once, as the CLI lets go of what it asked.
        if held.is_some() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "a daemon still held the profile after {PATIENCE:?}, so the CLI started none"
        );
        std::thread::sleep(READ_EVERY);
    }
    match std::fs::remove_file(&layout.stopped) {
        Ok(()) => {}
        Err(absent) if absent.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => panic!("the `stopped` mark could not be taken away: {error}"),
    }
}

/// The daemon the window restores, which is no child of this suite's:
/// stopped however the suite leaves, its mark written first as `noctua stop`
/// writes it, so no window that outlives it restores it again.
struct Restored {
    /// The install.
    found: nc_channel::found::Found,
}

impl Drop for Restored {
    fn drop(&mut self) {
        // Left as it is where the mark is there and no daemon answers.
        drop(nc_platform::create_private(&self.found.layout.stopped));
        if let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
        {
            runtime.block_on(async {
                if let Ok(mut connection) = nc_ipc::client::connect(&self.found).await {
                    let _ = connection.ask(&nc_ipc::Request::Stop).await;
                }
            });
        }
    }
}

/// Switches MCP on as the CLI does, on a connection of its own that is not
/// the desktop's, on a thread of its own, since the call waits for the
/// person: what it was answered.
fn switching_mcp_on(
    found: &nc_channel::found::Found,
) -> std::thread::JoinHandle<Result<Value, nc_ipc::Refusal>> {
    let found = found.clone();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        let mut asker = nc_desktop::client::Asker::new(found);
        runtime
            .block_on(asker.dispatch(
                "settings.mcp.set",
                Value::object([("on", Value::Bool(true))]),
            ))
            .expect("the daemon answered")
    })
}

/// The daemon starts the desktop, which attaches, hidden. The CLI's call to
/// a command that cannot be undone, held, shows the window and is asked in
/// it bearing that mark, the keyboard on the question, at the least size as
/// at any, its argument of one long word drawn whole; the state moving the keyboard meanwhile leaves it on the
/// question; declined by Enter where the keyboard starts, the CLI ends as
/// declined and the keyboard is then where the state put it. Of three calls
/// switching MCP on the oldest is asked first and confirmed by the pointer,
/// the next asked at once in its place, where the double press's second
/// press lands and answers nothing; Escape declines it. The last, nobody
/// answering it, ends by its wait, its question taken away, the desktop
/// attached all the while; the CLI's next call that cannot be undone is
/// held, read for longer than a silent connection lasts, confirmed by Tab
/// and Enter, and run. MCP switched on from the window's own prompt is asked
/// in the window as its own, a size the system gives the window taken while
/// it waits, and declined by Escape; a call to what cannot be undone made
/// there is asked as its own too, a surface the plugin shows read and drawn
/// where a page shows it while it waits, the system's close taken and the
/// window shown again for the call by a `window.show` of its own while the
/// call still waits, and confirmed by the pointer, and run. A press of the surface's button runs what the button names with the
/// text its input holds, a press the kernel refuses is said on the info line,
/// the workspace area holding the surface takes the keyboard where the state
/// puts it there, and the surface rendered anew is drawn anew, the keyboard
/// on its input rendered away kept in the area. Moved and resized by a request
/// of the system's, the window says its place and its page's size to the
/// state, and a drag's many steps end with the state at the last of them and
/// the window staying there; asked by the system to close, it is hidden as
/// the state then says. The daemon killed is said lost, counted down and
/// restored by the window, with no display of its own; and the window the
/// first daemon started retires and, the chord given back, announces where it
/// runs, and the second starts its own there, which attaches in its turn and
/// whose window the Leader shows — as it does that of the desktop of the
/// daemon restore now starts.
#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one desktop's life under two daemons, in order: each step stands on what the one \
              before left, and splitting it would start a daemon and a webview again for each"
)]
fn the_desktop_its_daemon_started_answers_what_waits_and_restores_it() {
    if let Some(executable) = std::env::var_os(SERVES) {
        if std::env::var_os(STARTS).is_some() {
            as_the_cli_starts(Path::new(&executable));
        } else if std::env::var_os(RESTORES).is_some() {
            nc_daemon::run::restore(Path::new(&executable)).expect("the daemon restored ran");
        } else {
            nc_daemon::run::serve(Path::new(&executable)).expect("the daemon ran");
        }
        return;
    }
    if !nc_platform::system::A_TEST_PRESSES_A_KEY {
        println!(
            "skipped, not applicable on {}: no test here may press a key in a window on a \
             display of its own, and a held call is answered by nothing else; the Linux job \
             runs it",
            std::env::consts::OS
        );
        return;
    }
    let this = std::env::current_exe().expect("this test binary");
    let installed = Installed::new(&this);
    installed.install_plugin(
        "reference",
        GRANTED,
        &nc_daemon::testing::entries_of("reference"),
        &nc_kernel::component_for_tests("reference"),
    );
    let layout = &installed.layout;
    with_the_long_note(layout);
    let built = Path::new(env!("CARGO_BIN_EXE_noctua-desktop"));
    let desktop = layout.install.join(format!(
        "{}{}",
        layout.desktop,
        nc_platform::EXECUTABLE_SUFFIX
    ));
    if std::fs::hard_link(built, &desktop).is_err() {
        std::fs::copy(built, &desktop).expect("the desktop is copied beside the manifest");
    }
    // **The install's daemon, as the alert line's countdown starts it**: this
    // binary, told to restore, in the environment the window starts it with
    // — which names no display, the window having taken it out. Where it
    // names one all the same, the script leaves a file at `named` first,
    // which the suite holds absent: the daemon then starts its desktop as its
    // kernel serves, and whether that desktop asks for the chord before the
    // window it replaces lets it go is a race this suite's daemon mostly
    // leaves unrun — its kernel serves only once it has loaded the reference
    // plugin, and by then that window has mostly reached it, been refused and
    // retired (passed with a display handed, 1 of 1 run on an idle machine).
    let restorer = nc_ipc::alert::Run::restorer(layout);
    let named = installed.root().join("restored-with-a-display");
    {
        use std::io::Write as _;
        let mut script =
            nc_platform::create_private_executable(&restorer.program).expect("the restorer");
        write!(
            script,
            "#!/bin/sh\n[ -z \"$DISPLAY$WAYLAND_DISPLAY\" ] || : > '{}'\n{RESTORES}=1 exec '{}' \
             --exact {NAME} --nocapture --test-threads=1\n",
            named.display(),
            this.display()
        )
        .expect("the restorer is written");
    }
    // **The install's CLI, as the alert line's offer runs it**: `start`, which
    // first leaves a file at `cli_ran`, so a step can tell when it ran — the
    // countdown's restore runs the daemon alone and leaves none — then waits
    // for a daemon still stopping to let the profile go and takes the
    // `stopped` mark away, in a child of its own ([`as_the_cli_starts`]),
    // then starts the daemon as a restorer does, the restorer above — and
    // refuses any other verb.
    let starter = nc_ipc::alert::Run::start(layout);
    let cli_ran = installed.root().join("cli-ran");
    {
        use std::io::Write as _;
        let mut script = nc_platform::create_private_executable(&starter.program).expect("the CLI");
        write!(
            script,
            "#!/bin/sh\n[ \"$*\" = {} ] || exit 2\n: > '{ran}'\n\
             {STARTS}=1 '{restorer}' {restored} || exit 1\nexec '{restorer}' {restored}\n",
            nc_ipc::alert::START,
            ran = cli_ran.display(),
            restorer = restorer.program.display(),
            restored = nc_ipc::alert::RESTORED
        )
        .expect("the CLI is written");
    }
    let display = Display::for_a_window().expect("a display");
    let variables = environment(&display, installed.root());
    let mut handed: Vec<(&str, &std::ffi::OsStr)> = variables
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_os_str()))
        .collect();
    handed.push((SERVES, installed.executable.as_os_str()));
    // Every desktop asks for the Leader, as a real install's does: each
    // inherits it from the daemon that starts it, and that daemon from the
    // window whose alert line started it.
    handed.push((
        nc_desktop::host::ASKS_FOR_THE_LEADER,
        std::ffi::OsStr::new("1"),
    ));
    let mut daemon = installed.spawn_as(
        &this,
        &["--exact", NAME, "--nocapture", "--test-threads=1"],
        &handed,
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    let (_, first) = runtime.block_on(daemon.connected());
    let found = nc_channel::found::beside(&installed.executable).expect("the install");
    let mut asker = nc_desktop::client::Asker::new(found.clone());
    let mut run = |command: &str, args: Value| -> Value {
        runtime
            .block_on(asker.dispatch(command, args))
            .expect("the daemon answered")
            .unwrap_or_else(|refusal| panic!("{command} was refused: {refusal:?}"))
    };
    let mcp_is =
        |run: &mut dyn FnMut(&str, Value) -> Value| run("settings.mcp.read", none()).to_canonical();
    let note_is = |run: &mut dyn FnMut(&str, Value) -> Value| {
        run(
            "reference.note.get",
            Value::object([("note", Value::text("photo"))]),
        )
        .to_canonical()
    };
    let sized = |width: u32, height: u32| {
        Value::object([
            ("width", Value::Integer(i64::from(width))),
            ("height", Value::Integer(i64::from(height))),
        ])
    };

    // **The daemon started the desktop, and it attached** by the secret it
    // was handed: nothing here started it or proved anything for it. Its
    // window is hidden, as the first run leaves it.
    let mut printed = Printed::at(&layout.desktop_err);
    let hidden = printed.until("itself attached", |line| says(line, "attached=1"));
    assert!(says(&hidden, "shown=0"), "{hidden}");
    assert!(mcp_is(&mut run).contains(r#""on":false"#), "MCP begins off");

    // **A call held while the window is hidden shows the window**, which
    // nothing here asked for: the CLI's call to a command that cannot be
    // undone is asked where a person sees it, the keyboard on it, the
    // question bearing the mark that says so — **and its arguments drawn
    // whole**, though the note it names is one word wider than the question:
    // nothing of the question cut off or scrolled sideways (`fits`).
    let held_first = cli(&found, &["reference.irreversible.do", "--note", LONG_NOTE]);
    let question = printed.until("its window shown for the call held", |line| {
        says(line, "shown=1") && shows(line, "question") && !word(line, "page").starts_with("0x")
    });
    assert!(
        !held_first.is_finished(),
        "the call was answered before any key: {question}"
    );
    assert!(says(&question, "keyboard=question"), "{question}");
    assert!(
        marked(&question),
        "a call that cannot be undone is asked without its mark: {question}"
    );
    assert_eq!(
        word(&question, "fits"),
        "1",
        "the question cuts off what it asks about: {question}"
    );
    let usual = word(&question, "page").to_owned();

    // **At the least size**, the question — its long argument drawn whole —
    // and the footer inside the window and every control a touch and the
    // keyboard can reach — and back at its usual size before any key is
    // pressed: with no window manager on the display, a key goes to the
    // window the pointer is in, and the pointer is not in the smallest one.
    let (least_width, least_height) = (
        nc_catalog::KERNEL.shell_window_min_width,
        nc_catalog::KERNEL.shell_window_min_height,
    );
    let least = format!("{least_width}x{least_height}");
    run("window.resize", sized(least_width, least_height));
    let small = printed.until("the question at the least size", |line| {
        word(line, "page") == least && shows(line, "question")
    });
    assert_eq!(
        (
            word(&small, "fits"),
            word(&small, "lines"),
            word(&small, "reachable")
        ),
        ("1", "1", "1"),
        "{small}"
    );
    let (width, height) = usual.split_once('x').expect("a size");
    run(
        "window.resize",
        sized(
            width.parse().expect("a width"),
            height.parse().expect("a height"),
        ),
    );
    let resized = printed.until("the question at its usual size again", |line| {
        word(line, "page") == usual && shows(line, "question")
    });
    assert_eq!(word(&resized, "fits"), "1", "{resized}");

    // **The state moves the keyboard while the question stands**, to nothing
    // and then to the prompt line, as another client may: the question keeps
    // it, since nothing else is to be pressed while it is asked.
    for region in ["workspace", "prompt"] {
        printed.fresh();
        run(
            "shell.focus",
            Value::object([("region", Value::text(region))]),
        );
        let kept = printed.until("the question once the state moved the keyboard", |line| {
            shows(line, "question")
        });
        assert!(
            says(&kept, "keyboard=question"),
            "the state's {region} took the keyboard off the question: {kept}"
        );
    }

    // **Declined by Enter where the keyboard starts**, which is on
    // declining: a stray Enter never confirms. Once the question is taken
    // away, the keyboard is where the state put it meanwhile — the prompt
    // line — and not on the nothing the question opened over.
    std::thread::sleep(stands());
    display.press(&[Display::ENTER]).expect("Enter is pressed");
    let declined = held_first.join().expect("the CLI ended");
    assert_eq!(declined.exit, Exit::Declined, "{declined:?}");
    assert!(
        declined
            .stderr
            .contains(nc_catalog::ErrorCode::KernelDeclined.code()),
        "{declined:?}"
    );
    printed.until(
        "the question taken away and the keyboard where the state put it",
        answered,
    );

    // **Three calls held, and one double press of the pointer on confirming
    // the oldest**: the oldest is asked first, and confirmed by the first
    // press; the next is asked at once, drawn where the first was, and the
    // second press — as far behind the first as a double press goes — lands
    // on its confirming control and answers nothing: a question takes no
    // answer before it has stood to be read.
    assert!(DOUBLE_PRESS < nc_desktop::over::ANSWER_AFTER);
    let oldest = switching_mcp_on(&found);
    printed.until("the question for the oldest call", |line| {
        shows(line, "question")
    });
    // Each held before the next is asked, so the calls' serials are in the
    // order of the threads that wait for them.
    let mut holding = |count: usize| {
        let deadline = Instant::now() + PATIENCE;
        loop {
            let serials = held(&run("confirmations.list", none()));
            if serials.len() == count {
                break serials;
            }
            assert!(Instant::now() < deadline, "{count} calls were never held");
            std::thread::sleep(READ_EVERY);
        }
    };
    let next = switching_mcp_on(&found);
    holding(2);
    let newest = switching_mcp_on(&found);
    let serials = holding(3);
    run(
        "window.move",
        Value::object([("x", Value::Integer(30)), ("y", Value::Integer(20))]),
    );
    let before = printed.until("the oldest call's question, two behind it", |line| {
        word(line, "at") == "30,20" && shows(line, "question")
    });
    let (asked_first, confirm) = asked(&before);
    assert_eq!(
        asked_first, serials[0],
        "the oldest is asked first: {before}"
    );
    std::thread::sleep(stands());
    display.click(confirm).expect("the pointer's first press");
    std::thread::sleep(DOUBLE_PRESS);
    display.click(confirm).expect("the pointer's second press");
    oldest
        .join()
        .expect("the call was answered")
        .unwrap_or_else(|refusal| panic!("the oldest call, confirmed, was refused: {refusal:?}"));
    assert!(
        mcp_is(&mut run).contains(r#""on":true"#),
        "confirmed, MCP is on"
    );
    let after = printed.until("the next call's question", |line| {
        shows(line, "question") && asked(line).0 != asked_first
    });
    assert_eq!(
        asked(&after),
        (serials[1], confirm),
        "the next call is asked, its confirming control where the second press landed: \
         {after}"
    );
    std::thread::sleep(stands());
    assert!(
        !next.is_finished(),
        "the second press of a double press answered the next call"
    );

    // **And declined by Escape**, the last call asked then.
    display
        .press(&[Display::ESCAPE])
        .expect("Escape is pressed");
    let declined = next
        .join()
        .expect("the call was answered")
        .expect_err("a call declined by Escape ran");
    assert_eq!(
        declined.code,
        nc_catalog::ErrorCode::KernelMcpDeclined,
        "{declined:?}"
    );

    // **A call nobody answers ends by its wait**, and its question is taken
    // away with it, the keyboard where the state says; the desktop, which
    // asked the daemon nothing all that while, is attached still.
    let third = printed.until("the last call's question", |line| {
        shows(line, "question") && asked(line).0 == serials[2]
    });
    assert!(says(&third, "attached=1"), "{third}");
    assert!(
        !marked(&third),
        "a switch of MCP to on is asked with the mark of what cannot be undone: {third}"
    );
    let unanswered = newest
        .join()
        .expect("the call was answered")
        .expect_err("a call nobody answered ran");
    assert_eq!(
        unanswered.code,
        nc_catalog::ErrorCode::KernelMcpNotConfirmedInTime,
        "{unanswered:?}"
    );
    printed.until(
        "the question of a call whose wait ended taken away",
        answered,
    );

    // **Held all the same after that silence, read for longer than a silent
    // connection lasts, and confirmed by the person's own keys**: the CLI's
    // call to what cannot be undone, Tab from declining, where the keyboard
    // starts, to confirming, and Enter — and the CLI ends as it ran.
    let held_last = cli(&found, &["reference.irreversible.do", "--note", "photo"]);
    let question = printed.until(
        "the question for a call made after a long silence",
        |line| shows(line, "question"),
    );
    assert!(
        !held_last.is_finished(),
        "a call made once the desktop had asked nothing for a while was not held: {question}"
    );
    assert!(marked(&question), "{question}");
    assert!(
        says(&question, "here=0"),
        "the CLI's call is asked as the window's own: {question}"
    );
    std::thread::sleep(Duration::from_millis(
        nc_catalog::DAEMON.ipc_silent_after_ms + 2_000,
    ));
    assert!(
        !held_last.is_finished(),
        "the call was answered before any key"
    );
    display
        .press(&[Display::TAB, Display::ENTER])
        .expect("Tab and Enter are pressed");
    let confirmed = held_last.join().expect("the CLI ended");
    assert_eq!(confirmed.exit, Exit::Success, "{confirmed:?}");
    assert!(confirmed.stdout.contains(r#""done":true"#), "{confirmed:?}");
    printed.until("the question taken away", answered);

    // **A call the person makes in the window itself is asked in it, as its
    // own, and the window waits on nothing for it**: MCP switched off — which
    // never waits — and then on from the window's own prompt, the prompt
    // asking for the command's parameter, `true` written into it and Enter
    // pressed on it. The call is held, and its question drawn in this window
    // saying it was asked here; while it stands, the size the system gives
    // the window is said to the state, which takes it; and Escape declines
    // it, the window saying the refusal on its info line, MCP left off.
    run(
        "settings.mcp.set",
        Value::object([("on", Value::Bool(false))]),
    );
    assert!(mcp_is(&mut run).contains(r#""on":false"#), "MCP is off");
    let window = display
        .window_titled(nc_desktop::host::TITLE)
        .expect("the display answers")
        .expect("the window is on the display");
    let asking = |command: &str| Value::object([("command", Value::text(command))]);
    let draft = |text: &str| Value::object([("text", Value::text(text))]);
    run("prompt.ask", asking("settings.mcp.set"));
    printed.fresh();
    run("prompt.set", draft("true"));
    printed.until("the prompt asking for MCP's switch, holding it", |line| {
        says(line, "keyboard=prompt") && !shows(line, "question")
    });
    display.press(&[Display::ENTER]).expect("Enter is pressed");
    let own = printed.until("the window's own call asked in it", |line| {
        shows(line, "question")
    });
    assert!(
        says(&own, "here=1"),
        "a call made in the window is not asked as its own: {own}"
    );
    assert!(!marked(&own), "{own}");
    assert_eq!(held(&run("confirmations.list", none())).len(), 1);
    let corner = pair(word(&own, "at")).expect("the window's corner");
    let before = page_of(&own);
    display
        .arrange(window, corner, (520, 420))
        .expect("the window is resized");
    let resized = printed.until("the window resized while its own call waits", |line| {
        shows(line, "question") && page_of(line) != before
    });
    let page = page_of(&resized);
    let deadline = Instant::now() + PATIENCE;
    while window_of(&run("shell.read", none())).1 != Some(page) {
        assert!(
            Instant::now() < deadline,
            "the size given the window while its own call waits never reached the state: {:?}",
            window_of(&run("shell.read", none()))
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_eq!(
        held(&run("confirmations.list", none())).len(),
        1,
        "the window's own call stopped waiting before it was answered"
    );
    std::thread::sleep(stands());
    display
        .press(&[Display::ESCAPE])
        .expect("Escape is pressed");
    let declined = nc_catalog::ErrorCode::KernelMcpDeclined.code();
    let deadline = Instant::now() + PATIENCE;
    while !message_of(&run("shell.read", none())).contains(declined) {
        assert!(
            Instant::now() < deadline,
            "the window's own call, declined, was not said refused on its info line: {:?}",
            message_of(&run("shell.read", none()))
        );
        std::thread::sleep(READ_EVERY);
    }
    assert!(
        mcp_is(&mut run).contains(r#""on":false"#),
        "declined, MCP is off"
    );
    printed.until("the window's own question taken away", answered);

    // **And a call to what cannot be undone, made in the window and
    // confirmed in it**: the reference plugin's, the photo written into the
    // prompt. While its question stands, a surface the plugin shows — the
    // workspace area's page in front, its heading, its input and its two
    // buttons, each control found by its node and never by what it runs — is
    // read by the window's own `surfaces.read` and drawn under the question,
    // and the system's close is taken and the window shows itself again for
    // the call; then the pointer confirms the call and runs it, and the prompt
    // it was made from is cleared once it ran.
    run("prompt.ask", asking("reference.irreversible.do"));
    printed.fresh();
    run("prompt.set", draft("photo"));
    printed.until("the prompt asking for the note, holding it", |line| {
        says(line, "keyboard=prompt") && !shows(line, "question")
    });
    display.press(&[Display::ENTER]).expect("Enter is pressed");
    let own = printed.until("the window's own call to what cannot be undone", |line| {
        shows(line, "question")
    });
    assert!(says(&own, "here=1") && marked(&own), "{own}");
    let shown_surface = run(
        "reference.ui.show",
        Value::object([
            ("note", Value::text("photo")),
            ("title", Value::text("Notes")),
            ("tree", Value::text(FORM)),
        ]),
    );
    let surface = match field(&shown_surface, "surface") {
        Some(Value::Text(surface)) => surface.clone(),
        _ => panic!("the plugin showed no surface: {shown_surface:?}"),
    };
    run(
        "page.open",
        Value::object([
            ("kind", Value::text("surface")),
            ("topic", Value::text(surface.as_str())),
            ("in", Value::text("workspace")),
        ]),
    );
    let (save, done) = (
        format!("{surface}#/children/2"),
        format!("{surface}#/children/3"),
    );
    printed.until(
        "the surface read and drawn while the window's own call waits",
        |line| {
            shows(line, "question")
                && shows(line, "workspace")
                && pressable(line) == [save.as_str(), done.as_str()]
        },
    );
    assert_eq!(
        held(&run("confirmations.list", none())).len(),
        1,
        "the window's own call stopped waiting before it was answered"
    );

    // **Asked by the system to close while its own call waits, the window is
    // hidden, and shows itself again for the call**: the close taken, as
    // `window.close`, and the question then drawn in a window the state says
    // is hidden shows it, once for the call, by `window.show` — **a command
    // the window runs while its own call waits, which waits for nothing**:
    // the journal holds both before the call is answered or its wait ends.
    let serial = asked(&own).0;
    let mut from = match field(
        &run(
            "dev.journal.read",
            Value::object([("max", Value::Integer(1))]),
        ),
        "head",
    ) {
        Some(Value::Integer(head)) => head + 1,
        other => panic!("the journal names no newest entry: {other:?}"),
    };
    display
        .ask_to_close(window)
        .expect("the window is asked to close");
    let mut since: Vec<(String, String)> = Vec::new();
    let deadline = Instant::now() + PATIENCE;
    loop {
        let (read, next) = journaled(&run(
            "dev.journal.read",
            Value::object([("from", Value::Integer(from))]),
        ));
        // Past the two reads this loop makes itself.
        since.extend(read.into_iter().filter(|(command, _)| {
            !matches!(command.as_str(), "dev.journal.read" | "confirmations.list")
        }));
        from = next;
        assert_eq!(
            held(&run("confirmations.list", none())),
            [serial],
            "the window's own call stopped waiting before the window showed itself for it \
             again; the journal holds since the close: {since:?}"
        );
        let closed = since
            .iter()
            .position(|(command, result)| command == "window.close" && result == "allowed");
        let shown = since
            .iter()
            .rposition(|(command, result)| command == "window.show" && result == "allowed");
        if closed
            .zip(shown)
            .is_some_and(|(closed, shown)| closed < shown)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the window, closed while its own call waits, never showed itself for it again; \
             the journal holds since the close: {since:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    assert!(
        window_of(&run("shell.read", none())).0,
        "the state says the window shown again for its own call is hidden"
    );

    // **Confirmed by the pointer** in the window shown again: moved, so what
    // it then draws is said, its question the same call's, its own.
    printed.fresh();
    run(
        "window.move",
        Value::object([("x", Value::Integer(40)), ("y", Value::Integer(30))]),
    );
    let again = printed.until(
        "the window's own call asked in the window shown again for it",
        |line| word(line, "at") == "40,30" && says(line, "shown=1") && shows(line, "question"),
    );
    assert!(
        says(&again, "here=1") && marked(&again) && says(&again, "keyboard=question"),
        "{again}"
    );
    let (asked_again, confirm) = asked(&again);
    assert_eq!(asked_again, serial, "{again}");
    std::thread::sleep(stands());
    display
        .click(confirm)
        .expect("the pointer presses confirming");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let read = run("shell.read", none());
        let holds = field(&read, "shell")
            .and_then(|shell| field(shell, "prompt"))
            .and_then(|prompt| field(prompt, "draft"))
            .cloned();
        if holds == Some(Value::text("")) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the window's own call, confirmed, did not run and clear its prompt: {read:?}"
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_eq!(held(&run("confirmations.list", none())), [0_u64; 0]);
    let drawn = printed.until("the surface in its workspace area", |line| {
        !shows(line, "question")
            && shows(line, "workspace")
            && pressable(line) == [save.as_str(), done.as_str()]
    });

    // **A press of its button runs what the button names**, with the text
    // its input holds — `surfaces.activate`, which the kernel reads the
    // command and its arguments for from the tree it kept.
    display
        .click(pressed_at(&drawn, &save))
        .expect("the pointer presses Save");
    let deadline = Instant::now() + PATIENCE;
    while !note_is(&mut run).contains("kept by a press") {
        assert!(
            Instant::now() < deadline,
            "a press of the surface's button wrote nothing: {}",
            note_is(&mut run)
        );
        std::thread::sleep(READ_EVERY);
    }

    // **A press the kernel refuses is said on the info line**: the button
    // that would run what cannot be undone, which a press never confirms —
    // refused, and nothing held for the person.
    display
        .click(pressed_at(&drawn, &done))
        .expect("the pointer presses Do");
    let unconfirmed = nc_catalog::ErrorCode::KernelUnconfirmed.code();
    let deadline = Instant::now() + PATIENCE;
    while !message_of(&run("shell.read", none())).contains(unconfirmed) {
        assert!(
            Instant::now() < deadline,
            "the refusal of a press was not said on the info line: {:?}",
            message_of(&run("shell.read", none()))
        );
        std::thread::sleep(READ_EVERY);
    }
    assert_eq!(held(&run("confirmations.list", none())), [0_u64; 0]);

    // **The workspace area holding a surface takes the keyboard where the
    // state puts it there**, on its own element — a stop of the keyboard
    // while it holds one — never on nothing; and Tab goes on into the
    // surface, to its input, the first stop inside the area.
    let focus = |region: &str| Value::object([("region", Value::text(region))]);
    run("shell.focus", focus("prompt"));
    printed.until("the keyboard on the prompt line", |line| {
        says(line, "keyboard=prompt")
    });
    printed.fresh();
    run("shell.focus", focus("workspace"));
    printed.until(
        "the keyboard on the workspace area holding a surface, where the state put it — \
         not on nothing",
        |line| says(line, "keyboard=workspace") && shows(line, "workspace"),
    );
    // Inside the area, where the keyboard is in the part the state names
    // already, so nothing moves the state and no line is printed for it.
    display.press(&[Display::TAB]).expect("Tab is pressed");
    std::thread::sleep(QUIET);

    // **The surface rendered anew is drawn anew**: nothing of the
    // interface's state moved, only what the surface shows, which the
    // daemon counts in what it answers a watch with — **and the keyboard,
    // on its input the plugin rendered away, stays in the workspace area**,
    // on the area's own element, never on nothing.
    run(
        "reference.ui.show",
        Value::object([
            ("note", Value::text("photo")),
            ("surface", Value::text(surface.as_str())),
            ("tree", Value::text(FORM_AGAIN)),
        ]),
    );
    let again = format!("{surface}#/children/1");
    let anew = printed.until("the surface drawn anew", |line| {
        shows(line, "workspace") && pressable(line) == [again.as_str()]
    });
    assert!(
        says(&anew, "keyboard=workspace"),
        "the surface rendered anew left the keyboard on nothing: {anew}"
    );

    // **A question asked over the prompt line, the state moving the keyboard
    // while it stands, leaves the keyboard where the state put it**, and the
    // state with it: the CLI's call to what cannot be undone asked with the
    // keyboard on the prompt line, the state then putting it in the workspace
    // area, and Escape declining the call. The engine gives the keyboard back
    // to the prompt line inside the question's close, before it says the
    // question closed; said to the state as a move, that give-back put the
    // keyboard, and the state's with it, back on the prompt line.
    run("shell.focus", focus("prompt"));
    printed.until("the keyboard on the prompt line", |line| {
        says(line, "keyboard=prompt") && !shows(line, "question")
    });
    let over_the_prompt = cli(&found, &["reference.irreversible.do", "--note", "photo"]);
    printed.until("the question asked over the prompt line", |line| {
        shows(line, "question") && says(line, "keyboard=question")
    });
    printed.fresh();
    run("shell.focus", focus("workspace"));
    let kept = printed.until(
        "the question once the state put the keyboard in the workspace area",
        |line| shows(line, "question"),
    );
    assert!(says(&kept, "keyboard=question"), "{kept}");
    std::thread::sleep(stands());
    display
        .press(&[Display::ESCAPE])
        .expect("Escape is pressed");
    let declined = over_the_prompt.join().expect("the CLI ended");
    assert_eq!(declined.exit, Exit::Declined, "{declined:?}");
    printed.until(
        "the question taken away and the keyboard in the workspace area, where the state put \
         it while the question stood — not on the prompt line the question was asked over",
        |line| {
            says(line, "attached=1") && !shows(line, "question") && says(line, "keyboard=workspace")
        },
    );
    std::thread::sleep(QUIET);
    assert_eq!(
        keyboard_of(&run("shell.read", none())),
        "workspace",
        "the state's keyboard moved off the workspace area as the question closed"
    );

    // **Moved and resized as a gesture of the system's moves and resizes
    // it**: the window says the place of its corner and the size its page
    // then is to the state, which holds them.
    let before = page_of(&drawn);
    display
        .arrange(window, (50, 70), (500, 400))
        .expect("the window is arranged");
    let gestured = printed.until("its window where the gesture left it", |line| {
        word(line, "at") == "50,70" && page_of(line) != before
    });
    let page = page_of(&gestured);
    let deadline = Instant::now() + PATIENCE;
    while window_of(&run("shell.read", none())) != (true, Some(page), Some((50, 70))) {
        assert!(
            Instant::now() < deadline,
            "the state never held the gesture's size {page:?} and place: {:?}",
            window_of(&run("shell.read", none()))
        );
        std::thread::sleep(READ_EVERY);
    }

    // **A drag's many steps end with the state at the last of them**, and
    // the window stays where the last left it: nothing it said comes back
    // to move it. **Settled only once the window draws the last step's size
    // as well as its place**, and the state holds both: the window says the
    // two apart, and under load the last step's place came first, its page
    // still the size before the drag for seven lines — a state on the way,
    // which the window then left as the size arrived.
    let steps = 12_u16;
    let arranged_at = |step: u16| {
        let along = i16::try_from(step).expect("small");
        ((50 + along * 5, 70), (500 + step * 10, 400))
    };
    for step in 1..=steps {
        let (at, size) = arranged_at(step);
        display
            .arrange(window, at, size)
            .expect("the window is dragged");
    }
    let ((left, top), ending) = arranged_at(steps);
    let (_, before_last) = arranged_at(steps - 1);
    let half = (ending.0 - before_last.0) / 2;
    let place = format!("{left},{top}");
    let dragged = printed.until("its window where the drag left it", |line| {
        word(line, "at") == place
    });
    let deadline = Instant::now() + PATIENCE;
    let mut drawn = dragged;
    loop {
        let lines = printed.since();
        assert!(
            lines.iter().all(|line| word(line, "at") == place),
            "the window moved back from where the drag left it: {lines:?}"
        );
        if let Some(latest) = lines.iter().rev().find(|line| says(line, "shown=1")) {
            drawn.clone_from(latest);
        }
        let held_now = window_of(&run("shell.read", none()));
        if sized_as(&drawn, ending, half)
            && held_now
                == (
                    true,
                    Some(page_of(&drawn)),
                    Some((i64::from(left), i64::from(top))),
                )
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the drag did not settle at its last step, {place} at {ending:?}: the state holds \
             {held_now:?}, the window drew {drawn}"
        );
        std::thread::sleep(READ_EVERY);
    }
    let settled_page = page_of(&drawn);
    std::thread::sleep(QUIET);
    let lines = printed.since();
    assert!(
        lines
            .iter()
            .all(|line| word(line, "at") == place && page_of(line) == settled_page),
        "the window moved once the drag had settled: {lines:?}"
    );
    assert_eq!(
        window_of(&run("shell.read", none())),
        (
            true,
            Some(settled_page),
            Some((i64::from(left), i64::from(top)))
        ),
        "the state moved once the drag had settled"
    );

    // **Asked by the system to close, it is hidden**, as `window.close`
    // leaves it and the state then says; the Leader shows it again.
    display
        .ask_to_close(window)
        .expect("the window is asked to close");
    printed.until("its window hidden by its close", |line| {
        says(line, "shown=0")
    });
    assert!(
        !window_of(&run("shell.read", none())).0,
        "the state still shows the window it closed"
    );
    // The tap is rule 1's, and shows the window with the keyboard on the
    // prompt line in one move of the state, said on the line that says it
    // shown: a call putting the keyboard there after it would move nothing,
    // and be owed no line to wait for.
    run("leader.tap", none());
    printed.until(
        "its window shown again, its keyboard on the prompt",
        |line| says(line, "shown=1") && shows(line, "workspace") && says(line, "keyboard=prompt"),
    );

    // **A surface of many pictures holds back nothing the window asks**
    // (§12.10): a gallery of [`PICTURES`] pictures, each read by the window
    // as its page asks for it — none on this machine, so each is answered
    // with a refusal — and while they are read, a letter typed into the
    // prompt reaches the state, and a call the CLI holds for the person is
    // asked, each within [`LET_THROUGH`]. Read in the order the window asks
    // everything else, they stood in front of both for seconds.
    run("prompt.set", draft(""));
    display
        .point((150, 100))
        .expect("the pointer in the window");
    let galleried = |run: &mut dyn FnMut(&str, Value) -> Value, from: usize| {
        let pictures: Vec<String> = (from..from + PICTURES)
            .map(|blob| format!(r#"{{"node":"image","blob":"{blob:064x}","alt":"p"}}"#))
            .collect();
        run(
            "reference.ui.show",
            Value::object([
                ("note", Value::text("photo")),
                ("surface", Value::text(surface.as_str())),
                (
                    "tree",
                    Value::text(format!(
                        r#"{{"node":"column","children":[{}]}}"#,
                        pictures.join(",")
                    )),
                ),
            ]),
        );
    };
    let drafted = |run: &mut dyn FnMut(&str, Value) -> Value| {
        field(&run("shell.read", none()), "shell")
            .and_then(|shell| field(shell, "prompt"))
            .and_then(|prompt| field(prompt, "draft"))
            .cloned()
    };
    galleried(&mut run, 0);
    // The form's button gone: the gallery holds no control, and a picture
    // not yet answered, or refused, takes no room.
    printed.until("the gallery drawn", |line| {
        says(line, "shown=1") && pressable(line).is_empty()
    });
    let typed = Instant::now();
    display.press(&[KEY_P]).expect("a letter typed");
    while drafted(&mut run) != Some(Value::text("p")) {
        assert!(
            typed.elapsed() < LET_THROUGH,
            "a letter typed while a gallery's pictures were read reached the state no sooner \
             than {LET_THROUGH:?}"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    run("prompt.set", draft(""));
    galleried(&mut run, PICTURES);
    let calling = Instant::now();
    let gallery_call = cli(&found, &["reference.irreversible.do", "--note", "photo"]);
    let asked_meanwhile = printed.until(
        "the question for a call held while a gallery's pictures were read",
        |line| shows(line, "question"),
    );
    assert!(
        calling.elapsed() < LET_THROUGH,
        "a call held while a gallery's pictures were read was asked no sooner than \
         {LET_THROUGH:?}: {asked_meanwhile}"
    );
    std::thread::sleep(stands());
    display.press(&[Display::ESCAPE]).expect("Escape declines");
    assert!(
        gallery_call.join().expect("the CLI ended").exit != Exit::Success,
        "a call declined ran"
    );
    printed.until("the question taken away", answered);

    // **The daemon killed**: the window says so on its alert line, and stays.
    let stops_it = Restored {
        found: found.clone(),
    };
    drop(daemon);
    let lost = Instant::now();
    printed.until("its alert line", |line| shows(line, "alert"));

    // **Counted down and restored by the window**, as a restorer starts the
    // daemon; the first daemon's window, its secret refused, retires, gives
    // the chord back and then announces the display it runs in, and the
    // daemon restored — naming no display of its own — starts a desktop of
    // its own there, which attaches.
    let retired = Printed::at(&layout.desktop_err).path.clone();
    let mut old = std::fs::File::open(&retired).expect("the first desktop's standard error");
    // **Attached and shown**, as the state it restored says: a desktop says
    // it is attached once its secret is proved, before it has read the state
    // that shows its window, and one whose daemon stops before it read it
    // loses that daemon hidden and stays so — where the next step's press
    // on its alert line's control reaches nothing.
    printed.until(
        "the second daemon's desktop attached, its window shown",
        |line| says(line, "shown=1") && says(line, "attached=1") && !shows(line, "alert"),
    );
    assert!(
        lost.elapsed() >= Duration::from_millis(nc_catalog::DAEMON.interface_restore_countdown_ms),
        "the daemon was restored before the countdown ended"
    );
    let (_, second) = runtime.block_on(async {
        let record = nc_daemon::pidfile::read(&layout.pid_file, &installed.user)
            .expect("the daemon's record");
        installed.reach(record.pid).await
    });
    assert_ne!(
        second.instance, first.instance,
        "the daemon the window restored is not a new start"
    );
    until_retired(&mut old, "the first daemon's desktop");
    assert!(
        !named.exists(),
        "the window started the countdown's restorer with a display named"
    );
    // **The Leader shows the window of the desktop the daemon restored
    // started**: asked for once the window it replaced had given the chord
    // back, as the mark above holds — the press alone would pass as well had
    // it been asked for sooner and asked for again until then.
    let (held, key) = leader_keys(nc_channel::keys::effective(&found).leader);
    the_leader_shows_it(
        &display,
        &mut printed,
        &mut run,
        (&held, key),
        "by the daemon the countdown restored",
    );

    // **Restored on demand** (§12.17, acceptance criterion 8): the daemon
    // restored, ended with no mark written — as a crash leaves it — is said
    // not running, its control offering to restore it now and the line
    // counting down; the pointer's press on that control runs the install's
    // CLI's `start`, which starts it at once, long before the countdown would
    // — and the window it retires announces where it runs, the daemon started
    // starting its own there, which attaches.
    printed.fresh();
    runtime.block_on(async {
        let mut connection = nc_ipc::client::connect(&found)
            .await
            .expect("the daemon restored answers");
        drop(connection.ask(&nc_ipc::Request::Stop).await);
    });
    let lost_again = Instant::now();
    let offering = printed.until("its line offering to restore now, shown", |line| {
        says(line, "shown=1")
            && alert_of(line).is_some_and(|(said, offer, counting, _)| {
                said == "not-running" && offer == "restore" && counting
            })
    });
    let (.., restore_now) = alert_of(&offering).expect("the line's control");
    assert!(
        !cli_ran.exists(),
        "the install's CLI ran before restore now"
    );
    let mut restoring =
        std::fs::File::open(&layout.desktop_err).expect("the second desktop's standard error");
    display
        .click(restore_now)
        .expect("the pointer's press on restore now");
    // **Held to what the press does**: the install's CLI run before the
    // countdown would end, measured from the stop, before the window even
    // heard of it. The daemon that CLI starts, a debug build, and the desktop
    // it starts in its turn are not held to the countdown: in six runs under
    // 16 to 32 busy loops the window was shown again 6.5 to 16.6 s after the
    // stop, past the countdown in four, the CLI having run 103 to 158 ms
    // after it.
    while !cli_ran.exists() {
        assert!(
            lost_again.elapsed()
                < Duration::from_millis(nc_catalog::DAEMON.interface_restore_countdown_ms),
            "restore now waited for the countdown: the install's CLI had not run when it ended"
        );
        std::thread::sleep(READ_EVERY);
    }
    // Attached and shown, before the next step stops this daemon in its turn
    // and presses the line's control: a window that loses its daemon before
    // it read the state showing it stays hidden, its line drawn where no
    // press reaches it.
    printed.until(
        "the daemon started by restore now, its desktop attached and its window shown",
        |line| says(line, "shown=1") && says(line, "attached=1") && !shows(line, "alert"),
    );
    assert!(!layout.stopped.is_file(), "the start left the mark");
    // **And the Leader shows the window of the desktop that daemon started**,
    // the install's CLI having been started as the countdown's restorer is.
    until_retired(&mut restoring, "the second daemon's desktop");
    assert!(
        !named.exists(),
        "the window started the install's CLI with a display named"
    );
    the_leader_shows_it(
        &display,
        &mut printed,
        &mut run,
        (&held, key),
        "by the daemon restore now started",
    );

    // **After an explicit stop it says stopped, offers start and counts
    // nothing down** (§12.17): the daemon stopped, its mark written first as
    // `noctua stop` writes it, so the window that outlives it says stopped —
    // its word, the start offer, no countdown — and restores nothing, past
    // the countdown and well past it; and the pointer's press on start runs
    // the install's CLI's `start`, which takes the mark away and starts the
    // daemon, whose desktop attaches.
    printed.fresh();
    drop(stops_it);
    assert!(layout.stopped.is_file(), "the mark was not written");
    let stopped = printed.until("its line saying stopped, shown", |line| {
        says(line, "shown=1") && alert_of(line).is_some_and(|(said, ..)| said == "stopped")
    });
    let (_, offer, counting, start) = alert_of(&stopped).expect("the line's control");
    assert_eq!(
        (offer.as_str(), counting),
        ("start", false),
        "a stopped daemon's line offers start and counts nothing down: {stopped}"
    );
    std::thread::sleep(Duration::from_millis(
        nc_catalog::DAEMON.interface_restore_countdown_ms + 3_000,
    ));
    let since = printed.since();
    // Every line drawn meanwhile still the stopped line: a daemon restored
    // would take it away, and a countdown would be drawn on it.
    assert!(
        since.iter().all(
            |line| alert_of(line).is_some_and(|(said, offer, counting, _)| {
                said == "stopped" && offer == "start" && !counting
            })
        ),
        "a stopped daemon was restored, or its line counted down: {since:?}"
    );
    assert!(
        runtime.block_on(nc_ipc::client::connect(&found)).is_err(),
        "a stopped daemon answers"
    );
    let stops_it = Restored {
        found: found.clone(),
    };
    display.click(start).expect("the pointer's press on start");
    printed.until(
        "the daemon started by start, its desktop attached",
        |line| says(line, "attached=1") && !shows(line, "alert"),
    );
    assert!(!layout.stopped.is_file(), "start left the mark");
    assert!(
        !named.exists(),
        "the window started the install's CLI with a display named"
    );

    // The daemon started is stopped as the suite leaves, and the display's
    // end ends the window that outlives it.
    drop(stops_it);
    drop(display);
}
