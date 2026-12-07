//! `noctua-desktop`, the desktop interface of a channel.
//!
//! **Thin**: it reads its arguments, hands them to `nc_desktop`, and writes
//! what comes back through the one printing door below. Run with no argument
//! it is the interface for the daemon of the install beside it
//! (`nc_desktop::host::run`): a window kept hidden until the daemon's state
//! shows it, which runs until it is ended. `noctua-desktop --probe` asks
//! whether this system can host the interface (`nc_desktop::host::probe`) —
//! a window opened in the light and one in the dark, each hidden and
//! undecorated, kept hidden though asked to show until its document loaded,
//! its first frame painting the background its settled page paints — each
//! the colour the design system gives its page in that mode, which the
//! webview was painted with before it, the two differing — its page
//! the least size when asked for less, and its footer and its drawer doing
//! what they are for, each closed — and answers exit
//! code 0 when all of it held and 1 when any did not, saying which; it needs
//! no install and no daemon. `noctua-desktop --bench` is the interface for a
//! test's install beside it, measured for the benchmark
//! (`nc_desktop::host::bench`): it prints the first frame drawn after each
//! show with the keyboard on the prompt, and the steps its standard input
//! asks for, each timed, and refuses
//! any other install. Any other invocation is exit code 2; a refusal of the
//! install or of the window is exit code 1, with its sentence.
//!
//! **A window of the system's own kind, never a console's**: on Windows the
//! binary is built for the windows subsystem, so starting it opens no
//! console beside the window; what it says goes to the standard error its
//! starter handed it, and nowhere where none was.
//!
//! **Every window it opens is drawn as the one that ships, whoever started
//! it**: the daemon starts a desktop with the variables its webview is
//! started with (`nc_platform::webview_environment` — on Linux `WebKitGTK`'s
//! compositing off), and a process started without one of them — a probe run
//! by hand — answers nothing itself and runs this executable again with them
//! set, answering with its exit code, or with 1 and why where it ended with
//! none this process can pass on. A probe whose windows were opened without
//! them is exit code 1, naming each, so a probe never answers for an engine
//! the interface does not run in.
//!
//! **Which invocation is answered, and with which exit code, is decided by
//! functions this file's own tests call** — a run again's too: what it is
//! asked and with which variables ([`again_as`]), and the exit code its end
//! is answered with ([`ran_again`]) — so a weakening of either is judged
//! without running the binary.

#![windows_subsystem = "windows"]
#![deny(clippy::print_stdout, clippy::print_stderr, clippy::dbg_macro)]

use core::time::Duration;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::process::ExitCode;

use nc_desktop::host::{Exercised, Probed, Seen, Unopened};

/// The exit code of an invocation this build does not answer.
const UNANSWERED: u8 = 2;

/// The exit code of a refusal, and of a probe that saw something not hold.
const REFUSED: u8 = 1;

/// How long a probe waits for its document to say it loaded: long enough
/// for a webview's first start on a machine that has never made one, which
/// the slowest system measured took seconds to do.
const PROBE_WITHIN: Duration = Duration::from_secs(60);

/// Reads the invocation, runs it — in this executable run again, where this
/// process was started without a variable its webview is started with — and
/// answers with its exit code.
fn main() -> ExitCode {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let unset = unset(
        nc_platform::webview_environment(nc_platform::clipboard::SYSTEM),
        |name| std::env::var_os(name),
    );
    let (code, line) = if starts_again(&arguments, &unset) {
        ran_again(again(&arguments, &unset), &unset)
    } else {
        let (code, line) = answer(&arguments, std::env::current_exe, &unset);
        (code, Some(line))
    };
    if let Some(line) = line {
        say(&line);
    }
    ExitCode::from(code)
}

/// Of `wanted`, each variable `found` does not give at its value, with that
/// value: what this process was started without of what the daemon starts a
/// desktop with.
fn unset<'a>(
    wanted: &'a [(&'a str, &'a str)],
    found: impl Fn(&str) -> Option<OsString>,
) -> Vec<(&'a str, &'a str)> {
    wanted
        .iter()
        .copied()
        .filter(|(name, value)| found(name).as_deref() != Some(OsStr::new(value)))
        .collect()
}

/// Whether `arguments` are answered by this executable run again: an
/// invocation this build answers, in a process started without a variable of
/// `unset`.
fn starts_again(arguments: &[OsString], unset: &[(&str, &str)]) -> bool {
    asked(arguments).is_some() && !unset.is_empty()
}

/// `unset` as a sentence names it: each variable at its value.
fn set_as(unset: &[(&str, &str)]) -> String {
    unset
        .iter()
        .map(|(name, value)| format!("`{name}={value}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// How this executable, run again by [`again`], ended, for [`ran_again`].
#[derive(Debug)]
enum Ended {
    /// The system could not say which executable this is.
    Unnamed(std::io::Error),
    /// It could not be run.
    Unrun(std::io::Error),
    /// It ran: its exit code, if it has one, and how the system says it ended.
    Ran(Option<i32>, String),
}

/// This executable run again with a desktop's variables, and how it ended.
///
/// It is run with `arguments` and each variable of `unset` at its value
/// ([`again_as`]), and waited for.
///
/// **It runs once**: the process run again holds every variable at its
/// value, so [`starts_again`] answers no there.
fn again(arguments: &[OsString], unset: &[(&str, &str)]) -> Ended {
    let executable = match std::env::current_exe() {
        Ok(executable) => executable,
        Err(error) => return Ended::Unnamed(error),
    };
    match again_as(executable, arguments, unset).status() {
        Ok(status) => Ended::Ran(status.code(), status.to_string()),
        Err(error) => Ended::Unrun(error),
    }
}

/// `executable` to be run again as the daemon starts a desktop.
///
/// It is asked what this process was asked, `arguments`, with each variable
/// of `unset` set at its value and every other this process's own, on this
/// process's own standard streams, so what it says is its own.
#[expect(
    clippy::disallowed_methods,
    reason = "this binary run again as the daemon starts a desktop, on this process's own \
              streams: what it writes is what this process would have written"
)]
fn again_as(
    executable: PathBuf,
    arguments: &[OsString],
    unset: &[(&str, &str)],
) -> std::process::Command {
    let mut command = std::process::Command::new(executable);
    command.args(arguments).envs(unset.iter().copied());
    command
}

/// What this process answers once this executable, run again, has `ended`.
///
/// Its own exit code and no line, since what it had to say it said itself;
/// or 1 and why, naming each variable of `unset` it was run again with,
/// where it could not be run or ended with no exit code this process can
/// pass on — killed by a signal, or with a code no byte holds.
fn ran_again(ended: Ended, unset: &[(&str, &str)]) -> (u8, Option<String>) {
    let why = match ended {
        Ended::Ran(code, status) => match code.and_then(|code| u8::try_from(code).ok()) {
            Some(code) => return (code, None),
            None => format!(
                "run again with {}, it ended with no exit code this process can pass on: \
                 {status}",
                set_as(unset)
            ),
        },
        Ended::Unnamed(error) => format!(
            "the system could not say which executable this is, to run it again with {}: \
             {error}",
            set_as(unset)
        ),
        Ended::Unrun(error) => {
            format!("could not run itself again with {}: {error}", set_as(unset))
        }
    };
    (REFUSED, Some(format!("noctua-desktop: {why}")))
}

/// An invocation this build answers.
#[derive(Debug, PartialEq, Eq)]
enum Asked {
    /// No argument: the interface, for the install beside the executable.
    Run,
    /// `--probe`: whether this system can host the interface.
    Probe,
    /// `--bench`: the interface for a test's install beside the executable,
    /// measured for the benchmark.
    Bench,
}

/// What `arguments` ask of this build, or nothing it answers.
fn asked(arguments: &[OsString]) -> Option<Asked> {
    match arguments {
        [] => Some(Asked::Run),
        [probe] if probe == "--probe" => Some(Asked::Probe),
        [bench] if bench == "--bench" => Some(Asked::Bench),
        _ => None,
    }
}

/// The exit code and the line `arguments` are answered with, in a process
/// started without the variables in `unset` of those a desktop is started
/// with; `executable` is asked which binary this is only for the interface,
/// which reads the install beside it.
fn answer(
    arguments: &[OsString],
    executable: impl FnOnce() -> std::io::Result<PathBuf>,
    unset: &[(&str, &str)],
) -> (u8, String) {
    match asked(arguments) {
        None => (
            UNANSWERED,
            "noctua-desktop: the invocations this build answers are `noctua-desktop`, which \
             runs the interface for the install beside it, `noctua-desktop --probe`, which \
             asks whether this system can host it, and `noctua-desktop --bench`, which runs \
             it for a test's install measured for the benchmark"
                .to_owned(),
        ),
        Some(Asked::Probe) => probed(nc_desktop::host::probe(PROBE_WITHIN), unset),
        Some(asked @ (Asked::Run | Asked::Bench)) => {
            let executable = match executable() {
                Ok(executable) => executable,
                Err(error) => {
                    return (
                        REFUSED,
                        format!(
                            "noctua-desktop: the system could not say which executable this \
                             is: {error}"
                        ),
                    );
                }
            };
            let found = match nc_channel::found::beside(&executable) {
                Ok(found) => found,
                Err(refused) => return (REFUSED, format!("noctua-desktop: {refused}")),
            };
            let mut printed = |line: &str| say(&format!("noctua-desktop: {line}"));
            let ran = if asked == Asked::Bench {
                nc_desktop::host::bench(found, &mut printed)
            } else {
                nc_desktop::host::run(found, &mut printed)
            };
            match ran {
                Ok(()) => (0, "noctua-desktop: the interface ended".to_owned()),
                Err(unopened) => (REFUSED, format!("noctua-desktop: {unopened}")),
            }
        }
    }
}

/// Each fact the exercise of a window's footer and drawer found, `footer`,
/// with what is wrong where it did not hold.
// allow-logging: `held_by` hands back the sentences written as literals beside each fact, never text a caller gave
fn held_by(footer: &Exercised) -> [(bool, &'static str); 17] {
    [
        (
            footer.enhanced,
            "the design system's script did not enhance the prompt",
        ),
        (
            footer.hovered,
            "a touch's pointer onto the info line's chevron said no hover",
        ),
        (footer.drafted, "typing into the prompt said no draft"),
        (
            footer.acted,
            "activating the info line's chevron said no action",
        ),
        (
            footer.kept,
            "the footer drawn again did not show the new markup with the focus and the \
             prompt's block kept, or its info line collapsed under the keyboard left it on \
             nothing",
        ),
        (
            footer.written,
            "a draft written into the prompt did not reach it",
        ),
        (
            footer.rails,
            "the design system's scripts did not take the drawer and its tabs rail",
        ),
        (
            footer.capped,
            "the drawer, holding more than fits, did not stand below the footer inside the \
         window with its content scrolling, shorter than the workspace area and at its share",
        ),
        (footer.tabbed, "pressing a tab said no page"),
        (
            footer.collapsed,
            "pressing the drawer's collapse said no command",
        ),
        (
            footer.pointed,
            "the prompt did not point at the active option of the list it names, or pointed \
         at one gone once both were closed",
        ),
        (
            footer.refused,
            "a load off the interface's own protocol was not refused by the document's policy, \
         or one of its own was",
        ),
        (
            footer.placed,
            "the keyboard on the info line, or given up to nothing, was not said where it went",
        ),
        (
            footer.held,
            "a Leader holding Super, pressed as WebKitGTK reports it or told of by the window \
             between the engine's blur and focus, was not heard held, or was once the window \
             said a loss of the focus stood",
        ),
        (
            footer.lined,
            "the alert line's control did not keep the keyboard through the draw that takes \
             its countdown away, or the line taken away left it on nothing",
        ),
        (
            footer.stayed,
            "a question let the window move the keyboard off it, or once taken away or closed \
             left it where it opened rather than where the window put it last",
        ),
        (
            footer.unanswered,
            "a question was not drawn, was not asked again once a script closed it, or was \
             answered by something a script did",
        ),
    ]
}

/// What is wrong with the window a probe opened in `mode`, by what it `seen`.
fn wrong_with(mode: &str, seen: &Seen, wrong: &mut Vec<String>) {
    if !seen.hidden_when_opened {
        wrong.push(format!(
            "the window in the {mode} was shown once it was opened"
        ));
    }
    if !seen.undecorated {
        wrong.push(format!(
            "the window in the {mode} draws the system's decorations"
        ));
    }
    match seen.hidden_when_loaded {
        None => wrong.push(format!(
            "the document in the {mode} did not say it loaded within the wait"
        )),
        Some(false) => wrong.push(format!(
            "the window in the {mode} was shown before its document had loaded"
        )),
        Some(true) => {}
    }
    match (seen.first_frame, seen.settled) {
        (Some(first), Some(settled)) if first == settled => {}
        (Some(first), Some(settled)) => wrong.push(format!(
            "the first frame in the {mode} painted {first:?} and the settled page {settled:?}"
        )),
        _ => wrong.push(format!(
            "what the page in the {mode} painted was not read within the wait"
        )),
    }
    let least = (
        nc_catalog::KERNEL.shell_window_min_width,
        nc_catalog::KERNEL.shell_window_min_height,
    );
    if seen.least != Some(least) {
        wrong.push(format!(
            "the page in the {mode}, asked to be smaller than {least:?}, was {:?}",
            seen.least
        ));
    }
    let Some(footer) = seen.footer else {
        wrong.push(format!(
            "the footer in the {mode} was not exercised within the wait"
        ));
        return;
    };
    for (held, what) in held_by(&footer) {
        if !held {
            wrong.push(format!("in the {mode}, {what}"));
        }
    }
}

/// The exit code and the line a probe is answered with: 0 when each window
/// opened hidden and undecorated, stayed hidden until its document loaded,
/// painted at its first frame what its settled page paints — each the page
/// colour the design system gives for its mode, the two differing — kept its
/// page the least size when asked for less, and its footer and its drawer did
/// what they are for when exercised: its prompt enhanced by the design
/// system's script, a touch's pointer over a control, typing and a control
/// said, the footer drawn again keeping
/// its focus, a draft written, the drawer drawn and taken by the design
/// system's scripts, standing below the footer inside the window with its
/// content scrolling, and a tab and a rail's control said; 1 naming each that
/// did not, or why no window was opened. **And 1 where the windows were
/// opened without a variable of `unset`**, naming each, since a desktop is
/// never started so: what such a probe saw is of an engine the interface
/// does not run in — on Linux, `WebKitGTK` compositing.
fn probed(probe: Result<Probed, Unopened>, unset: &[(&str, &str)]) -> (u8, String) {
    let probed = match probe {
        Ok(probed) => probed,
        Err(unopened) => return (REFUSED, format!("noctua-desktop: {unopened}")),
    };
    let mut wrong: Vec<String> = unset
        .iter()
        .map(|(name, value)| {
            format!(
                "the windows were opened without `{name}={value}`, which every desktop is \
                 started with"
            )
        })
        .collect();
    wrong_with("light", &probed.light, &mut wrong);
    wrong_with("dark", &probed.dark, &mut wrong);
    for (mode, seen, backdrop) in [
        ("light", &probed.light, probed.light_backdrop),
        ("dark", &probed.dark, probed.dark_backdrop),
    ] {
        let painted = seen
            .first_frame
            .map(|[red, green, blue, alpha]| ([red, green, blue], alpha));
        match (painted, backdrop) {
            (Some((painted, u8::MAX)), Some(backdrop)) if painted == backdrop => {}
            (_, None) => wrong.push(format!(
                "the design system gives no {mode} page colour for the default palette"
            )),
            (painted, Some(backdrop)) => wrong.push(format!(
                "the first frame in the {mode} painted {painted:?}, not the {mode} page colour \
                 {backdrop:?}"
            )),
        }
    }
    if probed.light.first_frame.is_some() && probed.light.first_frame == probed.dark.first_frame {
        wrong.push("the first frame painted the same in the light and in the dark".to_owned());
    }
    if wrong.is_empty() {
        (
            0,
            "noctua-desktop: a window opened in the light and one in the dark, each hidden and \
             undecorated and kept hidden until its document loaded, each first frame painting \
             what its settled page paints, the page colour of its mode, each page the \
             least size when asked for less, each footer and drawer doing what they are for, \
             and each window was closed"
                .to_owned(),
        )
    } else {
        (
            REFUSED,
            format!(
                "noctua-desktop: this system cannot host the interface as it is built: {}",
                wrong.join("; ")
            ),
        )
    }
}

/// The one place this binary prints: a line to its standard error.
#[expect(
    clippy::disallowed_methods,
    reason = "the desktop's one printing door: a probe's caller, and whoever started the \
              interface, read why it ended from its standard error"
)]
fn say(line: &str) {
    use std::io::Write as _;
    // A line nobody can read is no reason to fail what it reports on.
    let _ = writeln!(std::io::stderr().lock(), "{line}");
}

#[cfg(test)]
mod tests {
    use std::ffi::{OsStr, OsString};
    use std::path::PathBuf;

    use nc_desktop::host::{Exercised, Probed, Seen};

    /// A scratch directory for one test, removed however the test leaves.
    struct Scratch(PathBuf);

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = nc_platform::testing::make_private(&self.0);
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Scratch {
        /// A private directory of its own, holding a stand-in executable.
        fn new(name: &str) -> Self {
            let root =
                std::env::temp_dir().join(format!("nc-desktop-main-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&root);
            nc_platform::create_private_directory(&root).expect("a scratch directory");
            nc_platform::create_private(&root.join("noctua-desktop")).expect("a stand-in binary");
            Self(root)
        }

        fn executable(&self) -> PathBuf {
            self.0.join("noctua-desktop")
        }
    }

    fn words(arguments: &[&str]) -> Vec<OsString> {
        arguments.iter().map(OsString::from).collect()
    }

    /// The executable an invocation that reads no install must never ask
    /// for.
    fn never() -> std::io::Result<PathBuf> {
        panic!("an invocation that reads no install asked which executable this is")
    }

    /// No argument runs the interface, `--probe` probes, `--bench` runs it
    /// measured, and any other invocation is not answered.
    #[test]
    fn the_interface_the_probe_and_the_bench_are_answered_and_nothing_else_is() {
        assert_eq!(super::asked(&[]), Some(super::Asked::Run));
        assert_eq!(
            super::asked(&words(&["--probe"])),
            Some(super::Asked::Probe)
        );
        assert_eq!(
            super::asked(&words(&["--bench"])),
            Some(super::Asked::Bench)
        );
        for unanswered in [
            &["--probe", "--probe"][..],
            &["--probe", "x"],
            &["--bench", "--bench"],
            &["--bench", "--probe"],
            &["--Bench"],
            &["--hidden"],
            &["-probe"],
            &["probe"],
            &["--Probe"],
            &[""],
        ] {
            assert_eq!(super::asked(&words(unanswered)), None, "{unanswered:?}");
        }
    }

    /// An invocation this build does not answer is exit code 2, names the
    /// three it does, and asks nothing of the system.
    #[test]
    fn an_invocation_this_build_does_not_answer_is_exit_code_2() {
        let (code, line) = super::answer(&words(&["--hidden"]), never, &[]);
        assert_eq!(code, 2, "{line}");
        assert!(
            line.contains("`noctua-desktop`, which runs the interface"),
            "{line}"
        );
        assert!(line.contains("`noctua-desktop --probe`"), "{line}");
        assert!(line.contains("`noctua-desktop --bench`"), "{line}");
    }

    /// The interface outside an install is exit code 1 in the shared
    /// reader's words, and one the system cannot name the executable of is
    /// exit code 1 too.
    #[test]
    fn the_interface_outside_an_install_is_exit_code_1() {
        let scratch = Scratch::new("outside");
        let executable = scratch.executable();
        let (code, line) = super::answer(&[], || Ok(executable.clone()), &[]);
        let refused = nc_channel::found::beside(&executable).expect_err("no manifest is there");
        assert_eq!(code, 1, "{line}");
        assert_eq!(line, format!("noctua-desktop: {refused}"));
        let (code, line) = super::answer(
            &[],
            || Err(std::io::Error::from(std::io::ErrorKind::NotFound)),
            &[],
        );
        assert_eq!(code, 1, "{line}");
        assert!(line.contains("could not say which executable"), "{line}");
        let (code, line) = super::answer(&words(&["--bench"]), || Ok(executable.clone()), &[]);
        assert_eq!(code, 1, "{line}");
        assert_eq!(line, format!("noctua-desktop: {refused}"));
    }

    /// What a window that held everything was seen to do, painting `colour`.
    fn held(colour: [u8; 4]) -> Seen {
        Seen {
            hidden_when_opened: true,
            undecorated: true,
            hidden_when_loaded: Some(true),
            first_frame: Some(colour),
            settled: Some(colour),
            least: Some((
                nc_catalog::KERNEL.shell_window_min_width,
                nc_catalog::KERNEL.shell_window_min_height,
            )),
            footer: Some(Exercised {
                enhanced: true,
                hovered: true,
                drafted: true,
                acted: true,
                kept: true,
                written: true,
                rails: true,
                capped: true,
                tabbed: true,
                collapsed: true,
                pointed: true,
                refused: true,
                placed: true,
                held: true,
                lined: true,
                stayed: true,
                unanswered: true,
            }),
        }
    }

    /// The colour the dark page is, in the probes below.
    const DARK: [u8; 4] = [10, 20, 30, 255];

    /// The colour the light page is, in the probes below.
    const LIGHT: [u8; 4] = [250, 250, 250, 255];

    /// A probe in which everything held, painting [`LIGHT`] in the light and
    /// [`DARK`] in the dark.
    fn passing() -> Probed {
        Probed {
            light: held(LIGHT),
            dark: held(DARK),
            light_backdrop: Some([250, 250, 250]),
            dark_backdrop: Some([10, 20, 30]),
        }
    }

    /// A probe is exit code 0 only when each window opened hidden and
    /// undecorated, stayed hidden until its document loaded, painted at its
    /// first frame what its settled page paints, and kept its page the least
    /// size; each of those that did not hold, in either mode, is exit code
    /// 1, named.
    #[test]
    fn a_probe_passes_only_when_every_part_held() {
        let passing = passing();
        let (code, line) = super::probed(Ok(passing), &[]);
        assert_eq!(code, 0, "{line}");
        assert!(
            line.contains("each footer and drawer doing what they are for"),
            "{line}"
        );
        assert!(line.contains("each window was closed"), "{line}");
        let changed = |mode: &str, change: &dyn Fn(&mut Seen)| {
            let mut probed = passing;
            change(if mode == "light" {
                &mut probed.light
            } else {
                &mut probed.dark
            });
            probed
        };
        for mode in ["light", "dark"] {
            for (probed, said) in [
                (
                    changed(mode, &|seen| seen.hidden_when_opened = false),
                    "shown once it was opened",
                ),
                (
                    changed(mode, &|seen| seen.undecorated = false),
                    "draws the system's decorations",
                ),
                (
                    changed(mode, &|seen| seen.hidden_when_loaded = None),
                    "did not say it loaded",
                ),
                (
                    changed(mode, &|seen| seen.hidden_when_loaded = Some(false)),
                    "shown before its document had loaded",
                ),
                (
                    changed(mode, &|seen| seen.first_frame = Some([1, 2, 3, 255])),
                    "the settled page",
                ),
                (
                    changed(mode, &|seen| seen.settled = None),
                    "was not read within the wait",
                ),
                (
                    changed(mode, &|seen| seen.least = Some((160, 120))),
                    "asked to be smaller",
                ),
                (
                    changed(mode, &|seen| seen.least = None),
                    "asked to be smaller",
                ),
            ] {
                let (code, line) = super::probed(Ok(probed), &[]);
                assert_eq!(code, 1, "{mode}, {said}: {line}");
                assert!(
                    line.contains(&format!("in the {mode}")) && line.contains(said),
                    "{mode}, {said}: {line}"
                );
            }
        }
    }

    /// A probe is exit code 1, naming what did not hold, when the footer of
    /// either window was not exercised, or when any part of its exercise —
    /// the footer's or the drawer's — did not do what it is for.
    #[test]
    fn a_probe_passes_only_when_each_footer_did_what_it_is_for() {
        let passing = passing();
        for mode in ["light", "dark"] {
            for (part, said) in [
                (None, "the footer in the"),
                (Some(0), "did not enhance the prompt"),
                (Some(1), "said no hover"),
                (Some(2), "said no draft"),
                (Some(3), "said no action"),
                (Some(4), "drawn again"),
                (Some(5), "did not reach it"),
                (Some(6), "did not take the drawer"),
                (Some(7), "content scrolling"),
                (Some(8), "said no page"),
                (Some(9), "collapse said no command"),
                (Some(10), "did not point at the active option"),
                (Some(11), "not refused by the document's policy"),
                (Some(12), "was not said where it went"),
                (Some(13), "was not heard held"),
                (Some(14), "did not keep the keyboard through the draw"),
                (Some(15), "rather than where the window put it last"),
                (Some(16), "answered by something a script did"),
            ] {
                let mut probed = passing;
                let seen = if mode == "light" {
                    &mut probed.light
                } else {
                    &mut probed.dark
                };
                match part {
                    None => seen.footer = None,
                    Some(part) => {
                        let footer = seen.footer.as_mut().expect("exercised");
                        *[
                            &mut footer.enhanced,
                            &mut footer.hovered,
                            &mut footer.drafted,
                            &mut footer.acted,
                            &mut footer.kept,
                            &mut footer.written,
                            &mut footer.rails,
                            &mut footer.capped,
                            &mut footer.tabbed,
                            &mut footer.collapsed,
                            &mut footer.pointed,
                            &mut footer.refused,
                            &mut footer.placed,
                            &mut footer.held,
                            &mut footer.lined,
                            &mut footer.stayed,
                            &mut footer.unanswered,
                        ]
                        .into_iter()
                        .nth(part)
                        .expect("a part") = false;
                    }
                }
                let (code, line) = super::probed(Ok(probed), &[]);
                assert_eq!(code, 1, "{mode}, {said}: {line}");
                assert!(
                    line.contains(&format!("in the {mode}")) && line.contains(said),
                    "{mode}, {said}: {line}"
                );
            }
        }
    }

    /// A probe is exit code 1 when the first frame in either mode painted
    /// anything but that mode's page colour, opaque, when the design system
    /// gives none, or when the light and the dark painted the same.
    #[test]
    fn a_probe_passes_only_when_each_mode_paints_its_page_colour() {
        let passing = passing();
        for (probed, said) in [
            (
                Probed {
                    dark: held([10, 20, 31, 255]),
                    ..passing
                },
                "not the dark page colour",
            ),
            (
                Probed {
                    dark: held([10, 20, 30, 254]),
                    ..passing
                },
                "not the dark page colour",
            ),
            (
                Probed {
                    dark_backdrop: None,
                    ..passing
                },
                "no dark page colour",
            ),
            (
                Probed {
                    light: held([250, 250, 251, 255]),
                    ..passing
                },
                "not the light page colour",
            ),
            (
                Probed {
                    light: held([250, 250, 250, 254]),
                    ..passing
                },
                "not the light page colour",
            ),
            (
                Probed {
                    light_backdrop: None,
                    ..passing
                },
                "no light page colour",
            ),
            (
                Probed {
                    light: held(DARK),
                    light_backdrop: Some([10, 20, 30]),
                    ..passing
                },
                "the same in the light and in the dark",
            ),
        ] {
            let (code, line) = super::probed(Ok(probed), &[]);
            assert_eq!(code, 1, "{said}: {line}");
            assert!(line.contains(said), "{said}: {line}");
        }
        let (code, line) = super::probed(
            Err(nc_desktop::host::Unopened::Thread(std::io::Error::from(
                std::io::ErrorKind::OutOfMemory,
            ))),
            &[],
        );
        assert_eq!(code, 1, "{line}");
        assert!(line.contains("was not started"), "{line}");
    }

    /// A probe whose windows were opened without a variable every desktop is
    /// started with is exit code 1, naming each, however the rest held.
    #[test]
    fn a_probe_passes_only_when_its_windows_were_opened_as_a_desktop_is() {
        let (code, line) = super::probed(
            Ok(passing()),
            &[("WEBKIT_DISABLE_COMPOSITING_MODE", "1"), ("TWO", "two")],
        );
        assert_eq!(code, 1, "{line}");
        for named in ["`WEBKIT_DISABLE_COMPOSITING_MODE=1`", "`TWO=two`"] {
            assert!(
                line.contains(&format!("the windows were opened without {named}")),
                "{line}"
            );
        }
    }

    /// A variable a desktop is started with is unset where it is absent or
    /// holds another value, and set only at its own.
    #[test]
    fn a_variable_is_set_only_at_its_value() {
        /// The variables a desktop is started with, in this test.
        const WANTED: [(&str, &str); 2] = [("ONE", "1"), ("TWO", "two")];
        let found = |given: &'static [(&'static str, &'static str)]| {
            move |name: &str| {
                given
                    .iter()
                    .find(|(named, _)| *named == name)
                    .map(|(_, value)| OsString::from(value))
            }
        };
        let none: [(&str, &str); 0] = [];
        assert_eq!(
            super::unset(&WANTED, found(&[("TWO", "two"), ("ONE", "1")])),
            none
        );
        assert_eq!(
            super::unset(&WANTED, found(&[("TWO", "two")])),
            [("ONE", "1")]
        );
        assert_eq!(
            super::unset(&WANTED, found(&[("ONE", "0"), ("TWO", "two")])),
            [("ONE", "1")]
        );
        assert_eq!(
            super::unset(&WANTED, found(&[("ONE", ""), ("TWO", "Two")])),
            WANTED
        );
        assert_eq!(super::unset(&WANTED, found(&[])), WANTED);
        assert_eq!(super::unset(&none, found(&[("ONE", "1")])), none);
    }

    /// Every invocation this build answers is answered by this executable
    /// run again where a variable a desktop is started with is unset, and by
    /// this process where none is; one it does not answer is never run again.
    #[test]
    fn a_process_started_without_a_desktops_variables_runs_again() {
        let unset = [("WEBKIT_DISABLE_COMPOSITING_MODE", "1")];
        for answered in [&[][..], &["--probe"], &["--bench"]] {
            assert!(
                super::starts_again(&words(answered), &unset),
                "{answered:?}"
            );
            assert!(!super::starts_again(&words(answered), &[]), "{answered:?}");
        }
        for unanswered in [&["--hidden"][..], &["--probe", "--probe"], &[""]] {
            assert!(
                !super::starts_again(&words(unanswered), &unset),
                "{unanswered:?}"
            );
        }
        assert_eq!(
            super::set_as(&[("ONE", "1"), ("TWO", "two")]),
            "`ONE=1`, `TWO=two`"
        );
    }

    /// This executable run again is asked what this process was asked.
    ///
    /// Each variable a desktop is started with is set at its value, and
    /// nothing else is set: without them it would start itself again in turn.
    #[test]
    fn the_run_again_is_asked_the_same_with_a_desktops_variables() {
        let unset = [("TWO", "two"), ("ONE", "1")];
        for asked in [&[][..], &["--probe"], &["--bench"]] {
            let command = super::again_as(PathBuf::from("noctua-desktop"), &words(asked), &unset);
            assert_eq!(command.get_program(), "noctua-desktop", "{asked:?}");
            assert_eq!(command.get_args().collect::<Vec<_>>(), asked, "{asked:?}");
            let mut set: Vec<_> = command.get_envs().collect();
            set.sort_unstable();
            assert_eq!(
                set,
                [
                    (OsStr::new("ONE"), Some(OsStr::new("1"))),
                    (OsStr::new("TWO"), Some(OsStr::new("two"))),
                ],
                "{asked:?}"
            );
        }
    }

    /// A run again is answered with its own exit code, whatever it is.
    ///
    /// And with no line, what it had to say being said. One that could not be
    /// run, or ended with no exit code a process can pass on — killed by a
    /// signal, or with a code no byte holds — is exit code 1, saying why and
    /// with which variables it was run.
    #[test]
    fn a_run_again_is_answered_with_its_own_exit_code() {
        let unset = [("WEBKIT_DISABLE_COMPOSITING_MODE", "1")];
        for code in [0_u8, 1, 2, 101, 255] {
            assert_eq!(
                super::ran_again(
                    super::Ended::Ran(Some(i32::from(code)), format!("exit status: {code}")),
                    &unset
                ),
                (code, None),
                "{code}"
            );
        }
        for (ended, said) in [
            (
                super::Ended::Ran(None, "signal: 9 (SIGKILL)".to_owned()),
                "run again with `WEBKIT_DISABLE_COMPOSITING_MODE=1`, it ended with no exit code \
                 this process can pass on: signal: 9 (SIGKILL)",
            ),
            (
                super::Ended::Ran(Some(256), "exit status: 256".to_owned()),
                "it ended with no exit code this process can pass on: exit status: 256",
            ),
            (
                super::Ended::Ran(Some(-1_073_741_819), "exit code: 0xc0000005".to_owned()),
                "it ended with no exit code this process can pass on: exit code: 0xc0000005",
            ),
            (
                super::Ended::Unrun(std::io::Error::from(std::io::ErrorKind::NotFound)),
                "could not run itself again with `WEBKIT_DISABLE_COMPOSITING_MODE=1`: ",
            ),
            (
                super::Ended::Unnamed(std::io::Error::from(std::io::ErrorKind::NotFound)),
                "the system could not say which executable this is, to run it again with \
                 `WEBKIT_DISABLE_COMPOSITING_MODE=1`: ",
            ),
        ] {
            let (code, line) = super::ran_again(ended, &unset);
            assert_eq!(code, 1, "{said}: {line:?}");
            let line = line.unwrap_or_default();
            assert!(
                line.starts_with("noctua-desktop: ") && line.contains(said),
                "{said}: {line}"
            );
        }
    }
}
