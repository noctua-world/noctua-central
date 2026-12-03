//! The window's half of the benchmark (`NOCTUA.md §12.10`): what
//! `noctua-desktop --bench` says of the frames it draws, for the benchmark
//! `cargo xtask check --bench` runs over a real daemon.
//!
//! **The window measures nothing it does not do for a person**: run with
//! `--bench`, it is the interface for a test's install as it is run with no
//! argument — following the daemon, drawing the state, shown and hidden by it
//! — and only says, beside the witness a test's install prints, two things
//! no other run says. Once its window is shown by the state, the first frame
//! drawn after it with the keyboard on the prompt ([`FRAMED`]), so a person's
//! next key reaches the prompt, and whether the page has the system's
//! keyboard then: the benchmark's caller times a show from the command it
//! sent to that line. And the steps it is asked to take ([`Asked`]), each one the
//! page's own input — a letter typed into the prompt or taken back, the
//! keyboard moved between two parts — timed by the page from the input to
//! its response drawn ([`SCRIPT`]). **And first, the process it is**
//! ([`began`]), so the benchmark can end it as a crash ends one, and time the
//! window the daemon starts in its place (§12.10, a reopening after a crash);
//! **and the moments of its own a cold start's and a crash's time goes to**
//! ([`Moment`]), each when it comes, on the system's clock, which the
//! benchmark reads its own times on as well, so its log says which phase of
//! a slow sample was slow.
//!
//! **What it is asked comes on its standard input**, a line at a time
//! ([`asked`]), and a run with `--bench` never reads a secret from it — it
//! never attaches, and answers no held call, as any client that did not prove
//! a secret. The benchmark starts one itself, and has the daemon of its
//! test's install start the others with `--bench`, whose standard input then
//! holds the secret the daemon handed it, read as no line that asks anything.
//!
//! # What this answers (`NOCTUA.md §2.4`)
//!
//! A line of the input read as something it is not: each is one closed shape
//! of at most [`STEPS_MAX`] steps, and any other is read as nothing. A word
//! of the page's read as something it is not: [`heard`] reads the three it
//! says in one closed shape each.

use std::io::BufRead;

/// A kind of step the page takes: an input of the person's, and the response
/// the window draws for it (§12.10, the fourth row).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// A letter typed into the prompt line, or taken back, where it filters
    /// nothing: the prompt drawn with it.
    Key,
    /// A letter typed into the prompt line, or taken back, where it filters
    /// the command list: the list drawn again, filtered by the window.
    Filter,
    /// A letter typed into the prompt line, or taken back, where it filters
    /// the registries page: the page drawn again, filtered by the window.
    Registries,
    /// The keyboard moved between the prompt line and the modeline: the part
    /// that holds it drawn so.
    Focus,
}

impl Step {
    /// Every kind, in the order the benchmark takes them.
    pub const ALL: [Self; 4] = [Self::Key, Self::Filter, Self::Registries, Self::Focus];

    /// The word it is asked and said by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Key => "key",
            Self::Filter => "filter",
            Self::Registries => "registries",
            Self::Focus => "focus",
        }
    }

    /// The kind `word` names; none for any other word.
    #[must_use]
    pub fn of(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|step| step.word() == word)
    }
}

/// The most steps one line asks for.
pub const STEPS_MAX: u32 = 1000;

/// What a line of the standard input asks: `steps <kind> <count>`, that many
/// steps of that kind, one after the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    /// The kind.
    pub step: Step,
    /// How many, from 1 to [`STEPS_MAX`].
    pub count: u32,
}

/// What `line` asks, where it is `steps`, a kind's word and a count from 1 to
/// [`STEPS_MAX`] written in decimal digits, each set apart by one space; none
/// for a line of any other shape.
#[must_use]
pub fn asked(line: &str) -> Option<Asked> {
    let words: Vec<&str> = line.split(' ').collect();
    let ["steps", kind, count] = words.as_slice() else {
        return None;
    };
    let step = Step::of(kind)?;
    if count.is_empty() || !count.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    let count: u32 = count.parse().ok()?;
    (1..=STEPS_MAX)
        .contains(&count)
        .then_some(Asked { step, count })
}

/// Each line `input` holds, read as [`asked`] reads one and handed to `hand`
/// where it asks something, until the input ends or `hand` says no more is
/// wanted; a line it cannot read ends the reading, and one that asks nothing
/// is passed over.
pub fn reading(input: impl BufRead, hand: &mut dyn FnMut(Asked) -> bool) {
    for line in input.lines() {
        let Ok(line) = line else {
            return;
        };
        if let Some(asked) = asked(&line)
            && !hand(asked)
        {
            return;
        }
    }
}

/// The line a run with `--bench` says before anything else: the process it
/// is, as the system says it (`nc_platform::process::this_process`) — its id,
/// the boot it runs in, its start and its executable — as the canonical JSON
/// of one object, so the benchmark ends it through the one door that holds a
/// process to its record before it signals it
/// (`nc_platform::process::Verified`); `-` where the system could not say.
#[must_use]
pub fn began() -> String {
    match nc_platform::process::this_process() {
        Ok(identity) => format!(
            "bench began {}",
            nc_canon::Value::object([
                (
                    "boot",
                    identity
                        .boot
                        .map_or(nc_canon::Value::Null, nc_canon::Value::Text),
                ),
                (
                    "executable",
                    nc_canon::Value::text(identity.executable.to_string_lossy()),
                ),
                ("pid", nc_canon::Value::Integer(i64::from(identity.pid))),
                ("started", nc_canon::Value::Text(identity.started)),
            ])
            .to_canonical()
        ),
        Err(_) => "bench began -".to_owned(),
    }
}

/// A moment of the window's own a run with `--bench` says when it comes.
///
/// It lets the benchmark say where a cold start's and a reopening after a
/// crash's time went (`NOCTUA.md §12.10`): the window's start, its webview
/// made, its document loaded, its window drawn out of sight, its page's frame
/// drawn there, `WebKit`'s repaint of that page presented and its window put
/// away again — on macOS alone (`nc_platform::webview::Unseen`) — and its
/// window shown by the state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Moment {
    /// The interface began to run, before its window was opened.
    Start,
    /// Its window and its webview were made.
    Made,
    /// Its document and every sheet it links had loaded.
    Loaded,
    /// Its window, hidden and never shown, was drawn out of sight.
    Unseen,
    /// Its page said it drew a frame while its window was drawn out of
    /// sight, every face it asked for settled (`crate::page::DREW`).
    Drew,
    /// `WebKit`, asked at that word to repaint the page whole, said it did
    /// and presented that drawing (`nc_platform::webview::repaint`).
    Repainted,
    /// Its window drawn out of sight was put away as it was.
    Seen,
    /// Its window was shown by the state.
    Shown,
}

impl Moment {
    /// Every moment, in the order a window that is drawn out of sight and
    /// then shown comes to them.
    pub const ALL: [Self; 8] = [
        Self::Start,
        Self::Made,
        Self::Loaded,
        Self::Unseen,
        Self::Drew,
        Self::Repainted,
        Self::Seen,
        Self::Shown,
    ];

    /// The word it is said by.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Made => "made",
            Self::Loaded => "loaded",
            Self::Unseen => "unseen",
            Self::Drew => "drew",
            Self::Repainted => "repainted",
            Self::Seen => "seen",
            Self::Shown => "shown",
        }
    }
}

/// The line a run with `--bench` says at `moment`, which came `at`
/// microseconds after the Unix epoch, as the system's clock reads: the one
/// clock the benchmark and every process it times share.
#[must_use]
pub fn at(moment: Moment, at: u64) -> String {
    format!("bench at {} {at}", moment.word())
}

/// The line a run with `--bench` says where its window, drawn out of sight,
/// was put away other than as it was, or was the key or the main window as
/// it was put away — which the benchmark's suite holds no window to say.
pub const UNRESTORED: &str = "bench unrestored";

/// Whether a window kept hidden was ready when the Leader's command was sent
/// to it, `tapped` microseconds after the Unix epoch, as the [`Moment`]s it
/// said, `said`, tell on the same clock (`NOCTUA.md §12.10`): where its system
/// draws such a window out of sight before its first show (`draws`,
/// `nc_platform::webview::DRAWS_OUT_OF_SIGHT`), drawn so, its page's frame
/// drawn there, `WebKit`'s repaint of that page presented — asked at the
/// page's word — and the window put away, in that order, **and put away no
/// later than the Leader was sent** — a window is said hidden and ready only
/// once put away (`crate::host::asks_its_witness`), so the Leader meets no
/// window still drawn out of sight; on any other system, none of the four —
/// what the benchmark's suite holds every reopening after a crash to.
///
/// **A window put away at its page's word alone fails it** — its repaint
/// never asked, as where `WebKit` does not answer the call, or not waited
/// for (`crate::host::away_at_its_word`): that word was measured said before
/// the window drew, and a show then waited for the window's first drawing
/// (`crate::page::DREW`). **So does a page that never said it drew**: its
/// window was put away at `crate::host::OUT_OF_SIGHT_FOR` with no word that it
/// drew, which a show may then wait for — and every window whose page is
/// never asked to say it (`window.noctua.unseen`) is put away so; and one put
/// away at that bound once its page said it drew, `WebKit` not having said it
/// repainted the page by then. **And so does a window said ready as its
/// document loaded**, before it was put away, wherever the Leader came before
/// it was: it met the Leader still drawn out of sight, and was put away only
/// by that show, after it.
///
/// **A window put away after the Leader was sent is refused as that, before
/// anything else it did not say**: the show puts it away wherever it is —
/// its page not yet having said it drew, or `WebKit` not yet having said it
/// repainted the page — and says neither afterwards (`crate::host`), so what
/// the show cut short is not why it was not ready. And a window put away
/// before `WebKit` said it repainted the page, with no show, was put away at
/// its page's word alone or at its bound, which no moment it says tells
/// apart: the refusal names both, with how long after that word and after it
/// was drawn out of sight it was put away.
///
/// # Errors
///
/// What the window said otherwise.
pub fn ready_when_tapped(
    said: impl Fn(Moment) -> Option<u64>,
    tapped: u64,
    draws: bool,
) -> Result<(), String> {
    let drawing = [
        Moment::Unseen,
        Moment::Drew,
        Moment::Repainted,
        Moment::Seen,
    ];
    if !draws {
        return match drawing.into_iter().find(|moment| said(*moment).is_some()) {
            Some(moment) => Err(format!(
                "it said `{}`, on a system that draws no window out of sight",
                moment.word()
            )),
            None => Ok(()),
        };
    }
    let (Some(unseen), Some(seen)) = (said(Moment::Unseen), said(Moment::Seen)) else {
        return Err("it was not drawn out of sight and put away before its first show".to_owned());
    };
    if seen > tapped {
        return Err(format!(
            "it was put away {} µs after the Leader was sent to it, so the Leader met it still \
             drawn out of sight and its show put it away",
            seen - tapped
        ));
    }
    let Some(drew) = said(Moment::Drew) else {
        return Err(
            "its page never said it drew a frame out of sight, so it was put away undrawn"
                .to_owned(),
        );
    };
    if unseen > drew || drew > seen {
        return Err(format!(
            "it was drawn out of sight at {unseen}, its page drew there at {drew} and it was \
             put away at {seen}, out of that order"
        ));
    }
    let Some(repainted) = said(Moment::Repainted) else {
        return Err(format!(
            "it was put away before WebKit said it repainted the page drawn out of sight, {} µs \
             after its page said it drew there and {} µs after it was drawn so: at its page's \
             word alone, or at its bound",
            seen - drew,
            seen - unseen
        ));
    };
    if repainted < drew {
        return Err(format!(
            "WebKit said it repainted the page at {repainted}, before its page drew there at \
             {drew}, where the repaint is asked at that word"
        ));
    }
    if repainted > seen {
        return Err(format!(
            "it was put away at {seen}, before WebKit said it repainted the page at \
             {repainted}"
        ));
    }
    Ok(())
}

/// Microseconds since the Unix epoch, now, as the system's clock reads; none
/// before it.
#[must_use]
pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| u64::try_from(since.as_micros()).ok())
        .unwrap_or(0)
}

/// The script that asks the page to take `asked`'s steps.
#[must_use]
pub fn script(asked: Asked) -> String {
    format!(
        "window.noctuaBench.steps('{}', {});",
        asked.step.word(),
        asked.count
    )
}

/// The script that asks the page to say the first frame it draws from now
/// with the keyboard on the prompt.
pub const FRAMED: &str = "window.noctuaBench.framed();";

/// What one step took, in microseconds: the whole of it, from its input to
/// its response drawn, and of that the frame that drew it, from the frame's
/// start — so the whole is never less than its frame, and a step's time that
/// left its frame out, or was no time at all, reads as what it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Took {
    /// From the input to the response drawn.
    pub whole: u64,
    /// The frame that drew the response, from its start.
    pub frame: u64,
}

/// What the page says of the benchmark.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Heard {
    /// `framed <prompt> <focused>`: the frame asked for ([`FRAMED`]) was
    /// drawn, the keyboard on the prompt or not, the page holding the
    /// system's keyboard or not, each `1` or `0`.
    Framed {
        /// The keyboard is on the prompt's text area.
        prompt: bool,
        /// The page holds the system's keyboard.
        focused: bool,
    },
    /// `step <kind> <microseconds> <frame>`, or `step <kind> -`: one step
    /// taken, and how long its response took and its frame of it, in
    /// microseconds ([`Took`]) — or none, where nothing answered it within
    /// the page's wait.
    Step(Step, Option<Took>),
    /// `stepped <kind>`: every step asked of that kind was taken.
    Stepped(Step),
}

/// What `words`, the page's message split at its spaces, say of the
/// benchmark; none for words of any other shape.
#[must_use]
pub fn heard(words: &[&str]) -> Option<Heard> {
    let bit = |word: &str| match word {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    };
    let microseconds = |word: &str| -> Option<u64> {
        (!word.is_empty() && word.len() <= 19 && word.bytes().all(|b| b.is_ascii_digit()))
            .then(|| word.parse().ok())
            .flatten()
    };
    match words {
        ["framed", prompt, focused] => Some(Heard::Framed {
            prompt: bit(prompt)?,
            focused: bit(focused)?,
        }),
        ["step", kind, "-"] => Some(Heard::Step(Step::of(kind)?, None)),
        ["step", kind, whole, frame] => Some(Heard::Step(
            Step::of(kind)?,
            Some(Took {
                whole: microseconds(whole)?,
                frame: microseconds(frame)?,
            }),
        )),
        ["stepped", kind] => Some(Heard::Stepped(Step::of(kind)?)),
        _ => None,
    }
}

/// The line a run with `--bench` prints of what the page said, `heard`, each
/// part a word.
#[must_use]
pub fn line(heard: Heard) -> String {
    let bit = |held: bool| if held { '1' } else { '0' };
    match heard {
        Heard::Framed { prompt, focused } => {
            format!(
                "bench framed prompt={} focused={}",
                bit(prompt),
                bit(focused)
            )
        }
        Heard::Step(step, Some(Took { whole, frame })) => {
            format!("bench step {} {whole} {frame}", step.word())
        }
        Heard::Step(step, None) => format!("bench step {} -", step.word()),
        Heard::Stepped(step) => format!("bench stepped {}", step.word()),
    }
}

/// The page's half of the benchmark, handed to the webview as a script it
/// runs before the document's own: `window.noctuaBench`, whose two calls the
/// window makes.
///
/// **`framed` says the first frame drawn from the moment it is called with
/// the keyboard on the prompt's text area**: a callback of each animation
/// frame posts a message to itself, which arrives once the engine has drawn
/// that frame, and the first such frame with the keyboard there is said as
/// `framed`, that it was, and whether the page holds the system's keyboard —
/// or, where a hundred and twenty frames go by with the keyboard elsewhere,
/// the last of them, saying it was not.
///
/// **`steps` takes that many steps of a kind, one at a time**, each begun
/// no sooner than 50 ms after the one before it began — a key every 50 ms is
/// faster than a person types — and says how long each took, in
/// microseconds. A step's input is the page's own: the letters of `settings`
/// typed into the prompt at its end one at a time by the engine's own
/// editing (`insertText`) and then taken back one at a time (`delete`), so
/// the prompt's text comes back to what it was — or the keyboard moved to
/// the prompt's text area from the modeline's first control, or back. **What a
/// step took is the work from its input to its response drawn**: the time
/// from the input to the response's being in the page — at once for a key
/// and a focus change, the engine's own; for a filter step, once the window
/// has drawn again the part the text filters — the drawer, for the command
/// list, and the workspace area, for the registries page — filtered by the
/// new text, the round trip through the window's own process included — and
/// then the time the next frame took to draw it, from the moment that frame
/// began, which is said beside the whole, so a whole that is less than its
/// frame is one that left it out. The wait between the response's being in
/// the page and the frame's beginning is the display's, which no work
/// shortens, and is not counted. A filter step the window has not drawn its
/// part for within two seconds is said as answered by nothing.
pub const SCRIPT: &str = r#"(() => {
  const say = (message) => window.ipc.postMessage(message);
  const bit = (held) => (held ? '1' : '0');
  const prompt = () => document.querySelector('footer .nd-prompt-input');
  const away = () => document.querySelector('footer .nd-footer-line[data-nd-kind=modeline] button');
  const frame = (then) => requestAnimationFrame((began) => {
    const channel = new MessageChannel();
    channel.port1.onmessage = () => then(began, performance.now());
    channel.port2.postMessage(null);
  });
  const DRAWN = new Map([
    ['filter', /^<[a-z]+\s[^>]*\bid="noctua-drawer"/],
    ['registries', /^<[a-z]+\s[^>]*\bid="noctua-workspace"/],
  ]);
  let drawn = null;
  const watch = () => {
    const noctua = window.noctua;
    if (!noctua || noctua.draw.benched) return;
    const draw = noctua.draw;
    const watched = (markup) => {
      draw(markup);
      const then = drawn;
      if (then !== null && then.part.test(markup)) {
        drawn = null;
        then.drawn(performance.now());
      }
    };
    watched.benched = true;
    noctua.draw = watched;
  };
  const WORD = 'settings';
  const PACE = 50;
  const WAIT = 2000;
  const take = (kind, at) => new Promise((done) => {
    const area = prompt();
    const other = away();
    if (!area || !other) {
      done(null);
      return;
    }
    let act;
    if (kind === 'focus') {
      const to = document.activeElement === area ? other : area;
      act = () => to.focus();
    } else {
      if (document.activeElement !== area) area.focus();
      area.setSelectionRange(area.value.length, area.value.length);
      const turn = at % (2 * WORD.length);
      act = turn < WORD.length
        ? () => document.execCommand('insertText', false, WORD[turn])
        : () => document.execCommand('delete', false);
    }
    const began = performance.now();
    const answered = (there) => frame((start, end) => done([there - began + (end - start), end - start]));
    const part = DRAWN.get(kind);
    if (part) {
      const late = setTimeout(() => {
        drawn = null;
        done(null);
      }, WAIT);
      drawn = {
        part,
        drawn: (there) => {
          clearTimeout(late);
          answered(there);
        },
      };
      act();
    } else {
      act();
      answered(performance.now());
    }
  });
  window.noctuaBench = {
    framed() {
      let left = 120;
      const look = () => frame(() => {
        const ready = document.activeElement === prompt();
        left -= 1;
        if (ready || left === 0) say('framed ' + bit(ready) + ' ' + bit(document.hasFocus()));
        else look();
      });
      look();
    },
    async steps(kind, count) {
      watch();
      for (let at = 0; at < count; at += 1) {
        const began = performance.now();
        const took = await take(kind, at);
        const us = (ms) => Math.max(0, Math.round(ms * 1000));
        say('step ' + kind + ' ' + (took === null ? '-' : us(took[0]) + ' ' + us(took[1])));
        const left = PACE - (performance.now() - began);
        if (left > 0) await new Promise((done) => setTimeout(done, left));
      }
      say('stepped ' + kind);
    },
  };
})();"#;

#[cfg(test)]
mod tests {
    use super::{
        Asked, Heard, Moment, STEPS_MAX, Step, Took, UNRESTORED, asked, at, began, heard, line,
        now, reading, ready_when_tapped, script,
    };

    /// A line asks steps only as `steps`, a kind's word and a count from 1 to
    /// the most, set apart by single spaces; every other line asks nothing.
    #[test]
    fn a_line_asks_steps_in_one_shape_alone() {
        assert_eq!(
            asked("steps key 200"),
            Some(Asked {
                step: Step::Key,
                count: 200
            })
        );
        assert_eq!(
            asked("steps filter 1"),
            Some(Asked {
                step: Step::Filter,
                count: 1
            })
        );
        assert_eq!(
            asked("steps registries 16"),
            Some(Asked {
                step: Step::Registries,
                count: 16
            })
        );
        assert_eq!(
            asked(&format!("steps focus {STEPS_MAX}")),
            Some(Asked {
                step: Step::Focus,
                count: STEPS_MAX
            })
        );
        for refused in [
            "",
            "steps",
            "steps key",
            "steps key 0",
            &format!("steps key {}", STEPS_MAX + 1),
            "steps key -1",
            "steps key +1",
            "steps key 1.0",
            "steps key 99999999999999999999",
            "steps Key 1",
            "steps keys 1",
            "steps registry 1",
            "steps  key 1",
            "steps key 1 ",
            " steps key 1",
            "steps key 1 2",
            "step key 1",
            "steps key ٣",
        ] {
            assert_eq!(asked(refused), None, "{refused:?}");
        }
    }

    /// Each line asking steps is handed on, a line asking nothing passed
    /// over, a carriage return before the line feed taken off, and the
    /// reading ended where the hand wants no more.
    #[test]
    fn each_asking_line_is_handed_on_until_no_more_is_wanted() {
        let mut handed = Vec::new();
        reading(
            "steps key 3\nnothing\r\nsteps focus 2\r\nsteps filter 1\n".as_bytes(),
            &mut |asked| {
                handed.push(asked);
                handed.len() < 2
            },
        );
        assert_eq!(
            handed,
            [
                Asked {
                    step: Step::Key,
                    count: 3
                },
                Asked {
                    step: Step::Focus,
                    count: 2
                }
            ]
        );
    }

    /// A secret handed down the standard input of a run the daemon started
    /// is read as no line that asks anything: thirty-two bytes of no shape,
    /// and the input's end.
    #[test]
    fn a_secret_on_the_input_asks_nothing() {
        let mut handed = Vec::new();
        let secret: Vec<u8> = (0_u8..32)
            .map(|byte| byte.wrapping_mul(37) ^ 0xa5)
            .collect();
        reading(secret.as_slice(), &mut |asked| {
            handed.push(asked);
            true
        });
        reading(&b"steps key 3"[..], &mut |asked| {
            handed.push(asked);
            true
        });
        assert_eq!(
            handed,
            [Asked {
                step: Step::Key,
                count: 3
            }],
            "only the line that asks was handed on"
        );
    }

    /// The first line a run says is the process it is, as the system says
    /// it: this one's own id, executable, boot and start, read back whole.
    #[test]
    fn a_run_says_first_the_process_it_is() {
        let said = began();
        let written = said
            .strip_prefix("bench began ")
            .unwrap_or_else(|| panic!("{said}"));
        let read = nc_canon::parse(written).unwrap_or_else(|_| panic!("{said}"));
        let identity = nc_platform::process::this_process().expect("this process");
        let field = |name: &str| match &read {
            nc_canon::Value::Object(fields) => fields.get(name).cloned(),
            _ => None,
        };
        assert_eq!(
            field("pid"),
            Some(nc_canon::Value::Integer(i64::from(std::process::id())))
        );
        assert_eq!(
            field("executable"),
            Some(nc_canon::Value::text(identity.executable.to_string_lossy()))
        );
        assert_eq!(
            field("started"),
            Some(nc_canon::Value::Text(identity.started))
        );
        assert_eq!(
            field("boot"),
            Some(
                identity
                    .boot
                    .map_or(nc_canon::Value::Null, nc_canon::Value::Text)
            )
        );
    }

    /// A moment is said by its own word and the microseconds since the Unix
    /// epoch it came at, each word once; and the clock read is the system's,
    /// past the day this was written.
    #[test]
    fn a_moment_is_said_by_its_word_and_its_time() {
        let said: Vec<String> = Moment::ALL
            .into_iter()
            .map(|moment| at(moment, 1_234))
            .collect();
        assert_eq!(
            said,
            [
                "bench at start 1234",
                "bench at made 1234",
                "bench at loaded 1234",
                "bench at unseen 1234",
                "bench at drew 1234",
                "bench at repainted 1234",
                "bench at seen 1234",
                "bench at shown 1234",
            ]
        );
        assert_eq!(UNRESTORED, "bench unrestored");
        // 2026-12-01, in microseconds since the epoch.
        assert!(now() > 1_796_083_200_000_000, "{}", now());
    }

    /// What a window said, `pairs`: each moment, at the time it said it.
    fn told(pairs: &[(Moment, u64)]) -> impl Fn(Moment) -> Option<u64> {
        let pairs = pairs.to_vec();
        move |moment| {
            pairs
                .iter()
                .find(|(said, _)| *said == moment)
                .map(|(_, at)| *at)
        }
    }

    /// A window that said `pairs`, the Leader sent to it at `tapped`, judged
    /// not ready, for a fault that says `why`.
    #[track_caller]
    fn refused(pairs: &[(Moment, u64)], tapped: u64, draws: bool, why: &str) {
        let judged = ready_when_tapped(told(pairs), tapped, draws);
        assert!(
            judged.as_ref().is_err_and(|fault| fault.contains(why)),
            "{pairs:?}, the Leader at {tapped}: refused for {why:?}, and it was judged {judged:?}"
        );
    }

    /// A window kept hidden is ready for the Leader, where its system draws
    /// it out of sight, only once it was drawn so, its page drew a frame
    /// there, `WebKit` said it repainted that page and the window was put
    /// away, in that order, no later than the Leader was sent.
    ///
    /// **Each refused for what it is, as the window says it**: `crate::host`
    /// says no word of the page's and no repaint once the window was put
    /// away, and puts it away at a show wherever it is, so a window said
    /// ready as its document loaded says the show put it away after the
    /// Leader — before its page drew, and once its page drew with its
    /// repaint still owed — and not what the show cut short; one whose page
    /// never said it drew was put away at its bound with no word; and one put
    /// away at its page's word alone, or at its bound once its page said it,
    /// with no repaint said, is refused as put away before `WebKit` said it
    /// repainted the page.
    #[test]
    fn a_window_drawn_out_of_sight_is_ready_only_once_put_away_before_the_leader() {
        use Moment::{Drew, Repainted, Seen, Unseen};
        let drawn = [
            (Unseen, 100),
            (Drew, 700),
            (Repainted, 1_400),
            (Seen, 1_401),
        ];
        assert_eq!(ready_when_tapped(told(&drawn), 1_600, true), Ok(()));
        assert_eq!(
            ready_when_tapped(told(&drawn), 1_401, true),
            Ok(()),
            "put away as the Leader is sent"
        );
        let at_once = [(Unseen, 100), (Drew, 700), (Repainted, 700), (Seen, 700)];
        assert_eq!(
            ready_when_tapped(told(&at_once), 900, true),
            Ok(()),
            "drew, repainted and put away at one moment"
        );
        // Said ready as its document loaded, and put away by the show the
        // Leader sent at 200 asked: before its page said it drew, and once it
        // had, with its repaint still owed.
        let undrawn = [(Unseen, 100), (Seen, 205)];
        refused(&undrawn, 200, true, "5 µs after the Leader");
        let owed = [(Unseen, 100), (Drew, 150), (Seen, 205)];
        refused(&owed, 200, true, "5 µs after the Leader");
        // Its page never said it drew, and it was put away at its bound.
        let wordless = [(Unseen, 100), (Seen, 2_100)];
        refused(&wordless, 2_300, true, "never said it drew");
        // Put away at its page's word alone, and at its bound once its page
        // said it, `WebKit` having said no repaint by then.
        let unrepainted = "put away before WebKit said it repainted the page";
        let at_its_word = [(Unseen, 100), (Drew, 700), (Seen, 701)];
        refused(&at_its_word, 900, true, unrepainted);
        refused(
            &at_its_word,
            900,
            true,
            "1 µs after its page said it drew there",
        );
        let at_its_bound = [(Unseen, 100), (Drew, 1_950), (Seen, 2_100)];
        refused(&at_its_bound, 2_400, true, unrepainted);
        refused(&at_its_bound, 2_400, true, "2000 µs after it was drawn so");
        refused(
            &at_its_bound,
            2_400,
            true,
            "at its page's word alone, or at its bound",
        );
        // Put away before `WebKit` said it repainted the page.
        let early = [(Unseen, 100), (Drew, 700), (Repainted, 1_400), (Seen, 701)];
        refused(
            &early,
            1_600,
            true,
            "before WebKit said it repainted the page at",
        );
        // Repainted before its page's word, which is what asks for it.
        let unasked = [(Unseen, 100), (Repainted, 600), (Drew, 700), (Seen, 701)];
        refused(
            &unasked,
            900,
            true,
            "where the repaint is asked at that word",
        );
        // Drew once put away, and before it was drawn out of sight.
        let late = [(Unseen, 100), (Drew, 702), (Repainted, 702), (Seen, 701)];
        refused(&late, 900, true, "out of that order");
        let before = [(Unseen, 702), (Drew, 701), (Repainted, 703), (Seen, 703)];
        refused(&before, 900, true, "out of that order");
        // Never drawn out of sight, and never put away.
        let never = "not drawn out of sight and put away";
        refused(&[(Drew, 700), (Repainted, 701)], 900, true, never);
        let kept = [(Unseen, 100), (Drew, 700), (Repainted, 701)];
        refused(&kept, 900, true, never);
    }

    /// On a system that draws no window out of sight, a window kept hidden
    /// is ready for the Leader saying none of the four moments of one, and
    /// refused for each it says, by its word.
    #[test]
    fn a_window_where_none_is_drawn_out_of_sight_says_none_of_it() {
        use Moment::{Drew, Loaded, Repainted, Seen, Shown, Unseen};
        assert_eq!(
            ready_when_tapped(told(&[(Loaded, 50), (Shown, 950)]), 900, false),
            Ok(()),
            "no window drawn out of sight, where none is"
        );
        let drawn = [
            (Unseen, 100),
            (Drew, 700),
            (Repainted, 1_400),
            (Seen, 1_401),
        ];
        refused(&drawn, 1_600, false, "`unseen`");
        refused(&[(Drew, 700)], 900, false, "`drew`");
        refused(&[(Repainted, 700)], 900, false, "`repainted`");
        refused(&[(Seen, 700)], 900, false, "`seen`");
    }

    /// The script names the kind by its word and the count.
    #[test]
    fn the_script_names_the_kind_and_the_count() {
        assert_eq!(
            script(Asked {
                step: Step::Filter,
                count: 7
            }),
            "window.noctuaBench.steps('filter', 7);"
        );
    }

    /// What the page says of the benchmark is read in one shape each, and
    /// printed with every part named.
    #[test]
    fn what_the_page_says_is_read_in_one_shape_and_printed_whole() {
        let words = |message: &'static str| message.split(' ').collect::<Vec<_>>();
        for (message, read, printed) in [
            (
                "framed 1 0",
                Heard::Framed {
                    prompt: true,
                    focused: false,
                },
                "bench framed prompt=1 focused=0",
            ),
            (
                "framed 0 1",
                Heard::Framed {
                    prompt: false,
                    focused: true,
                },
                "bench framed prompt=0 focused=1",
            ),
            (
                "step key 1234 1000",
                Heard::Step(
                    Step::Key,
                    Some(Took {
                        whole: 1234,
                        frame: 1000,
                    }),
                ),
                "bench step key 1234 1000",
            ),
            (
                "step filter -",
                Heard::Step(Step::Filter, None),
                "bench step filter -",
            ),
            (
                "step registries 9000 4000",
                Heard::Step(
                    Step::Registries,
                    Some(Took {
                        whole: 9000,
                        frame: 4000,
                    }),
                ),
                "bench step registries 9000 4000",
            ),
            (
                "stepped focus",
                Heard::Stepped(Step::Focus),
                "bench stepped focus",
            ),
        ] {
            assert_eq!(heard(&words(message)), Some(read), "{message}");
            assert_eq!(line(read), printed, "{message}");
        }
        for refused in [
            "framed",
            "framed 1",
            "framed 2 1",
            "framed 1 1 1",
            "step key",
            "step key 1234",
            "step key 1.5 1",
            "step key 1 1.5",
            "step key -1 1",
            "step key 1 -",
            "step key 12345678901234567890 1",
            "step key 1 12345678901234567890",
            "step keys 1 1",
            "step key  1",
            "step key 1 1 1",
            "stepped",
            "stepped keys",
        ] {
            assert_eq!(heard(&words(refused)), None, "{refused}");
        }
    }

    /// The page's script defines the two calls the window makes, and times a
    /// step from its input to the frame that draws its response.
    #[test]
    fn the_pages_script_answers_the_calls_the_window_makes() {
        for needle in [
            "window.noctuaBench = {",
            "framed() {",
            "async steps(kind, count) {",
            "say('framed '",
            "const ready = document.activeElement === prompt();",
            "say('step ' + kind",
            "say('stepped ' + kind)",
            "document.execCommand('insertText', false, WORD[turn])",
            "document.execCommand('delete', false)",
            "done([there - began + (end - start), end - start])",
            "us(took[0]) + ' ' + us(took[1])",
            // A filter step is answered once the part its text filters is
            // drawn again: the drawer for the command list, the workspace
            // area for the registries page.
            "['filter', /^<[a-z]+\\s[^>]*\\bid=\"noctua-drawer\"/],",
            "['registries', /^<[a-z]+\\s[^>]*\\bid=\"noctua-workspace\"/],",
            "if (then !== null && then.part.test(markup)) {",
            "const part = DRAWN.get(kind);",
        ] {
            assert!(super::SCRIPT.contains(needle), "{needle}");
        }
        assert!(super::FRAMED.starts_with("window.noctuaBench.framed("));
        // The kinds the script tells apart by their words — a focus change,
        // and each filter step by the part it waits for; a key is any other.
        assert!(
            super::SCRIPT.contains(&format!("kind === '{}'", Step::Focus.word())),
            "a focus change"
        );
        for step in [Step::Filter, Step::Registries] {
            assert!(
                super::SCRIPT.contains(&format!("['{}', /^<", step.word())),
                "{step:?}"
            );
        }
        for step in Step::ALL {
            assert_eq!(Step::of(step.word()), Some(step));
        }
    }
}
