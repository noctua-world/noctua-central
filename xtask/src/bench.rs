//! `cargo xtask check --bench`: the desktop interface measured against its
//! startup and response targets, after the rest of the gate (`NOCTUA.md
//! §12.10`; acceptance criterion 3 of `NOCTUA-PLAN.md`'s Stage 16).
//!
//! **The samples are the window's suite's, and the verdict is this file's.**
//! The suite `apps/desktop/tests/the_window_answers_in_time.rs` runs the
//! shipped `noctua-desktop` over a real daemon on a display the test is
//! handed — an `Xvfb` of its own on Linux, the session's own on macOS and
//! Windows — and, told where by `NC_DESKTOP_BENCH`, writes every sample it
//! took to [`SAMPLES`] under [`DIRECTORY`], one row each, in microseconds.
//! This step runs it, reads that file strictly ([`read`]), takes each
//! target's statistic of its scenario's samples ([`judged`]), writes them
//! beside it as [`SUMMARY`], and holds each to its target ([`TARGETS`]):
//! one missed is a failure of the gate, as a failing test is.
//!
//! **The targets are §12.10's, as its table states them, and never another
//! number**: a show of the window the daemon keeps ready — and a reopening
//! after a close or after a crash, which the table holds to the same row — at
//! most 100 ms at the median and 200 ms at the 95th percentile; a cold start, with no daemon
//! running, at most 2 s, every one of them; and a key in the prompt line, a
//! filter step — on the command list and on the registries page, each a
//! scenario of its own — and a focus change each drawn within one frame,
//! 16 ms, at the 95th percentile.
//!
//! **How many samples it takes is written once, here** ([`TAKEN`]): the suite
//! is told the counts by [`TAKES`] and takes that many of each, and a
//! scenario holding any other count is refused before a target is judged, so
//! a run that took fewer than the numbers this tree states cannot pass.
//!
//! **A percentile is the nearest rank** ([`at_rank`]): the smallest sample at
//! least that share of the samples are at or below, so a percentile is always
//! a time some sample took, and the 100th is the slowest. **A sample nothing
//! answered** — a show whose frame came with the keyboard off the prompt, a
//! step the window drew no response to — **ranks above every time**, so it
//! counts against its percentile as a time longer than any target.
//!
//! **The files are written fresh at every run**: both are removed before the
//! suite runs, so a verdict is never read off a file an earlier run left.

use std::path::Path;

use crate::ui;

/// Where the numbers are written, under the repository's root: the
/// directory CI uploads.
pub(crate) const DIRECTORY: &str = "target/bench";

/// The file of every sample the suite took, which it writes.
pub(crate) const SAMPLES: &str = "samples.tsv";

/// The file of every target's statistic and verdict, which this writes.
pub(crate) const SUMMARY: &str = "summary.tsv";

/// The variable that tells the suite where to write its samples, and to take
/// the benchmark's counts of them.
const WRITES: &str = "NC_DESKTOP_BENCH";

/// The variable that names the desktop's binary the suite measures.
const BUILT: &str = "NC_DESKTOP_BENCH_BINARY";

/// The variable that tells the suite how many samples of each scenario to
/// take: [`TAKEN`], as [`takes`] writes it.
const TAKES: &str = "NC_DESKTOP_BENCH_TAKES";

/// How many samples of each scenario the benchmark takes, and the one count
/// each is judged with: five cold starts, a hundred shows and a hundred
/// reopenings, two hundred steps of each kind, and twenty reopenings after a
/// crash — fewer, since each waits for the window it kills to have run as
/// long as the daemon asks of one before it starts another of its own accord
/// (`nc_daemon::desktop::RESTARTED_AFTER`, five seconds), so twenty take two
/// minutes and the 95th percentile is still a sample of its own.
pub(crate) const TAKEN: [(&str, usize); 8] = [
    ("cold", 5),
    ("show", 100),
    ("reopen", 100),
    ("key", 200),
    ("focus", 200),
    ("filter", 200),
    ("registries", 200),
    ("crash", 20),
];

/// `counts` as the suite is told them: each scenario, `=` and its count,
/// set apart by single spaces.
pub(crate) fn takes(counts: &[(&str, usize)]) -> String {
    counts
        .iter()
        .map(|(scenario, count)| format!("{scenario}={count}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The suite that takes the samples, its package, and its one test.
const SUITE: [&str; 3] = [
    "nc-desktop",
    "the_window_answers_in_time",
    "the_window_is_shown_and_answers_within_its_targets",
];

/// The first line of [`SAMPLES`], naming what it holds.
const SAMPLES_SAY: &str = "# the desktop interface measured by `cargo xtask check --bench` \
                           (NOCTUA.md §12.10), in microseconds";

/// The header of [`SAMPLES`].
const SAMPLES_HEADER: &str = "scenario\tsample\tmicroseconds";

/// The first line of [`SUMMARY`], naming what it holds.
const SUMMARY_SAY: &str = "# the desktop interface's targets judged by `cargo xtask check \
                           --bench` (NOCTUA.md §12.10), in microseconds";

/// The header of [`SUMMARY`].
const SUMMARY_HEADER: &str = "scenario\tstatistic\tsamples\tmeasured\tlimit\tverdict";

/// The file of where each cold start's and each reopening after a crash's
/// time went, which the suite writes beside its samples.
pub(crate) const PHASES: &str = "phases.tsv";

/// The first line of [`PHASES`], naming what it holds.
const PHASES_SAY: &str = "# where each cold start's and reopening after a crash's time went, \
                          measured by `cargo xtask check --bench` (NOCTUA.md §12.10), in \
                          microseconds from the sample's zero";

/// The header of [`PHASES`].
const PHASES_HEADER: &str = "scenario\tsample\tphase\tmicroseconds";

/// The phases a sample's time is said by, in the order a sample's rows say
/// them: for a cold start, the daemon answering, its store opened — its
/// status past `starting` — and its kernel running; then the window's own
/// moments — its start, its webview made, its document loaded, its window
/// drawn out of sight, its page's frame drawn there, `WebKit`'s repaint of
/// that page presented and its window put away again (macOS alone) — and the
/// Leader's command sent among them; its window shown; and its first frame
/// drawn.
const PHASED: [&str; 13] = [
    "answered",
    "store",
    "kernel",
    "start",
    "made",
    "loaded",
    "unseen",
    "drew",
    "repainted",
    "seen",
    "tapped",
    "shown",
    "framed",
];

/// The scenarios whose phases the suite writes, each with what its samples'
/// phases are measured from, as the log says it.
const PHASED_FROM: [(&str, &str); 2] = [
    ("cold", "the daemon's start"),
    ("crash", "the end of the window killed before it"),
];

/// One sample's phases: its scenario, its number in it, and each phase with
/// its microseconds from the sample's zero.
pub(crate) type Phased = (String, usize, Vec<(String, u64)>);

/// Which of a scenario's samples a target holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Statistic {
    /// The median: the 50th percentile.
    Median,
    /// The 95th percentile.
    P95,
    /// Every sample: the slowest.
    Every,
}

impl Statistic {
    /// The word [`SUMMARY`] names it by.
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Median => "p50",
            Self::P95 => "p95",
            Self::Every => "max",
        }
    }

    /// The percentile it is, by nearest rank.
    pub(crate) const fn percent(self) -> u64 {
        match self {
            Self::Median => 50,
            Self::P95 => 95,
            Self::Every => 100,
        }
    }
}

/// One target: a scenario's statistic, and the most it may be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Target {
    /// The scenario, as [`SAMPLES`] names it.
    pub(crate) scenario: &'static str,
    /// The statistic held.
    pub(crate) statistic: Statistic,
    /// The most it may be, in microseconds.
    pub(crate) limit: u64,
}

/// Every target, in the order §12.10's table states them: with no daemon
/// running, every cold start within 2 s; with one running, a show — and a
/// reopening after a close or after a crash, held to the same row — within
/// 100 ms at the median and 200 ms at the 95th percentile; and a key in the
/// prompt line, a filter step — on the command list, and on the registries
/// page — and a focus change each within one frame, 16 ms, at the 95th.
pub(crate) const TARGETS: [Target; 11] = [
    Target {
        scenario: "cold",
        statistic: Statistic::Every,
        limit: 2_000_000,
    },
    Target {
        scenario: "show",
        statistic: Statistic::Median,
        limit: 100_000,
    },
    Target {
        scenario: "show",
        statistic: Statistic::P95,
        limit: 200_000,
    },
    Target {
        scenario: "reopen",
        statistic: Statistic::Median,
        limit: 100_000,
    },
    Target {
        scenario: "reopen",
        statistic: Statistic::P95,
        limit: 200_000,
    },
    Target {
        scenario: "crash",
        statistic: Statistic::Median,
        limit: 100_000,
    },
    Target {
        scenario: "crash",
        statistic: Statistic::P95,
        limit: 200_000,
    },
    Target {
        scenario: "key",
        statistic: Statistic::P95,
        limit: 16_000,
    },
    Target {
        scenario: "filter",
        statistic: Statistic::P95,
        limit: 16_000,
    },
    Target {
        scenario: "registries",
        statistic: Statistic::P95,
        limit: 16_000,
    },
    Target {
        scenario: "focus",
        statistic: Statistic::P95,
        limit: 16_000,
    },
];

/// A target a runner GitHub hosts cannot hold on one system, with no root
/// in the code found, as that runner measured it (`NOCTUA.md §12.10`): the
/// system, the target's scenario and statistic, and what the hosted CI runs
/// it was written from measured of it there, named by their commits, and
/// which phase the time went to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unheld {
    /// The system the hosted runner runs.
    pub(crate) system: nc_platform::clipboard::System,
    /// The target's scenario, as [`TARGETS`] names it.
    pub(crate) scenario: &'static str,
    /// The target's statistic.
    pub(crate) statistic: Statistic,
    /// What the runs it was written from measured, each named by its
    /// commit, and where the time went.
    pub(crate) measured: &'static str,
}

/// The targets a hosted runner cannot hold, by name: the one exception to
/// every target judged on every machine, decided on 2026-11-30.
///
/// **CI judges what it holds.** On a runner GitHub hosts
/// ([`on_a_hosted_runner`]), a target written here for that runner's system
/// is still measured and said, its samples with it where it missed, and a
/// miss of it is said not applicable on this hosted runner rather than
/// failing the gate; on any other machine every target is judged, and the
/// local gate, `cargo xtask check --bench` on a real machine of that system,
/// judges them — this project runs that gate on Linux alone, so a row of
/// macOS's or Windows' is judged by no gate until a Mac or a Windows machine
/// runs it. **A row is a target that runner missed in a hosted CI run of the
/// gate read for this table — twenty-six a system, of 2d0a333, 2f4973f,
/// 9bf24ef, 3ac3345, 81590e0, ab76cb9, 016c42f, f19e4e6, e363a44, 802c6b9,
/// cdccd85, d46c634 and c241ec0, a push run and a pull request's of each
/// but c241ec0, a merge into `dev` with a push run alone, and a second pull
/// request's of 802c6b9, and none of a later commit — with no root in the
/// code found**, saying the numbers of the runs it was
/// written from; a target with a root found is fixed and judged, never
/// written, as the reopening after a crash on macOS is judged, its first
/// root fixed in c15f948 and its second, found in the runs of 81590e0 to
/// f19e4e6 — the window put away at its page's word alone — fixed in
/// e363a44; a target that held in every run is never written; a hosted run
/// that misses a target not written reopens the table, as the registries
/// step on Windows did in the push run of 81590e0, its show in the push run
/// of e363a44, its reopening after a crash in the second pull request's
/// run of 802c6b9 and its reopening in the pull requests' runs of cdccd85
/// and d46c634 and the push run of c241ec0; and no target's number is
/// another here.
pub(crate) const UNHELD_ON_A_HOSTED_RUNNER: [Unheld; 13] = [
    Unheld {
        system: nc_platform::clipboard::System::Linux,
        scenario: "filter",
        statistic: Statistic::P95,
        measured: "20.0, 18.0, 15.0 (held) and 20.0 ms in the four CI runs of 9bf24ef and 3ac3345, the first to ask for every face at once, the steps even from the first; a step there is the window's own round trip, 5 to 6 ms at the median, and the frame that draws it by software, 4, as a probe of that runner split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::Linux,
        scenario: "registries",
        statistic: Statistic::P95,
        measured: "23.0, 25.0, 20.0 and 23.0 ms in the four CI runs of 9bf24ef and 3ac3345, the first to ask for every face at once, no step slowed by a face; a step there is the window's own round trip, 6 to 7 ms at the median, and the frame that draws it by software, 7 to 8, as a probe of that runner split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::MacOs,
        scenario: "cold",
        statistic: Statistic::Every,
        measured: "1897.1 (held), 2473.4, 3018.3 and 3968.9 ms in the four CI runs of 9bf24ef and 3ac3345: each window's document loaded 1.3 to 2.2 s after its webview was made, WebKit's own processes starting on the virtual machine, which put a show past 2 s by itself in three of them; and the first frame came 470 to 950 ms after the show in eleven of the twenty cold starts, against three of twenty cold starts, at 700 to 783, in a probe whose window asked for no face at once and ran the benchmark alone, whether asking for no face or running alone made the difference not measured",
    },
    Unheld {
        system: nc_platform::clipboard::System::MacOs,
        scenario: "key",
        statistic: Statistic::P95,
        measured: "18.0 and 15.0 ms in the CI runs of 2d0a333, 18.0 and 16.0 in those of 2f4973f, 10.0 and 16.0 in those of 9bf24ef, and 16.0 and 15.0 in those of 3ac3345, so at its limit in three of them and past it in two of them, WebKit there timing a step to whole milliseconds; a key there is mostly the frame that draws it, 6 to 8 ms at the median and 13 to 15 at the 95th percentile, as a probe of that runner split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::MacOs,
        scenario: "filter",
        statistic: Statistic::P95,
        measured: "15.0 (held), 18.0, 25.0 and 16.0 (held) ms in the four CI runs of 9bf24ef and 3ac3345; a step there is mostly the frame that draws it, 9 to 12 ms at the median and 17 to 24 at the 95th percentile on the slower of the two machines the runner hands out, as a probe split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::MacOs,
        scenario: "registries",
        statistic: Statistic::P95,
        measured: "15.0 (held), 19.0, 26.0 and 20.0 ms in the four CI runs of 9bf24ef and 3ac3345; a step there is mostly the frame that draws it, 9 to 12 ms at the median and 17 to 24 at the 95th percentile on the slower of the two machines the runner hands out, as a probe split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::MacOs,
        scenario: "focus",
        statistic: Statistic::P95,
        measured: "11.0 (held), 17.0, 17.0 and 14.0 (held) ms in the four CI runs of 9bf24ef and 3ac3345; a focus change there is the frame that draws it, 15 to 17 ms at the 95th percentile on the slower of the two machines the runner hands out, as a probe split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "cold",
        statistic: Statistic::Every,
        measured: "3061.6, 3904.7, 3867.0 and 3807.3 ms in the four CI runs of 9bf24ef and 3ac3345, the first of five cold starts each time: its webview took 2.4 to 3.4 s to be made, `WebView2` starting for the install's new folder after the gate's suites, against 0.3 to 0.5 s for the four cold starts after it, and 0.4 to 0.9 s for a first one in two probes that ran the benchmark alone",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "filter",
        statistic: Statistic::P95,
        measured: "16.6, 11.0 (held), 12.3 (held) and 16.0 (held, at its limit) ms in the four CI runs of 9bf24ef and 3ac3345; a step there is mostly the window's own round trip, 6 ms at the median and 10 at the 95th percentile, and the frame that draws it 2, as a probe of that runner split them",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "registries",
        statistic: Statistic::P95,
        measured: "16.1 and 22.1 ms in the push runs of 81590e0 and ab76cb9, 11.9 and 12.2 (held) in the pull requests' runs of 81590e0 and ab76cb9, and 11.7 to 14.8 (held) in the eight CI runs of 2d0a333, 2f4973f, 9bf24ef and 3ac3345 before them; in the push run of 81590e0 the slow steps spread through it, 8.3 to 22.6 ms against 10.6 at the median, its shows at 54.0 ms at the median against 34.1 in the pull request's run of 81590e0, and in the push run of ab76cb9 they filled its first 140 steps, 13.9 ms at their median against 9.4 for the 60 after them",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "show",
        statistic: Statistic::P95,
        measured: "201.1 ms in the push run of e363a44, its median 77.2 and its shows 54.8 to 405.6 ms, the slow ones spread through it, its reopenings at 196.0 (held) at the 95th percentile and the first of its cold starts' webviews made 3.3 s after its window started, against 49.2 (held) in the pull request's run of e363a44 and 37.6 to 111.4 (held) in the sixteen CI runs of 2d0a333, 2f4973f, 9bf24ef, 3ac3345, 81590e0, ab76cb9, 016c42f and f19e4e6; a show there is the Leader's command through the daemon to the window's first frame, which e363a44 changed nothing of on Windows",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "crash",
        statistic: Statistic::P95,
        measured: "239.5 ms in the second pull request's run of 802c6b9, its median 38.0 and its reopenings 32.7 to 286.5 ms, its eighth and its eleventh shown 237.0 and 279.7 ms after the Leader's command against 27.6 to 93.3 for the rest, their windows loaded 107 and 108 ms before that command, and its shows at 120.5 (held) at the 95th percentile and up to 421.4 ms, its reopenings after a close up to 402.5; against 58.9 (held) in the push run of 802c6b9 and in the first pull request's run of 802c6b9, the same code, and 37.8 to 101.5 (held) in the eighteen CI runs of 2d0a333, 2f4973f, 9bf24ef, 3ac3345, 81590e0, ab76cb9, 016c42f, f19e4e6 and e363a44; a reopening after a crash there is timed from the Leader's command to the first frame of a window loaded before it, so its slow ones took a show's time, from that command through the daemon to the window shown",
    },
    Unheld {
        system: nc_platform::clipboard::System::Windows,
        scenario: "reopen",
        statistic: Statistic::P95,
        measured: "334.0 ms in the pull request's run of cdccd85, 302.7 in the pull request's run of d46c634 and 288.2 in the push run of c241ec0, their medians 71.7, 78.4 and 66.1 and their reopenings 58.6 to 629.3, 58.6 to 642.5 and 52.3 to 3330.0 ms — the slow ones spread through the first and the second, seven of them at 299.3 to 629.3 ms and eleven of them at 209.7 to 642.5, and in the third, shows and reopenings taken in turn, every step from its 67th reopening to its 94th slow, at 91.8 to 3330.0 ms with 1109.7 among them, and of the steps after them only the ones from its 97th reopening to its 99th, at 186.3 to 271.7, the rest back at 52.4 to 86.8, against 52.3 to 87.4 for every step before its 67th reopening but its 31st show, at 346.9, and its 33rd reopening, at 181.2 — and their shows at 359.7, 312.0 and 247.9 at the 95th percentile, past the show's row too; against 93.2 and 107.2 (held) in the push runs of cdccd85 and d46c634, the code of d46c634 that of c241ec0 on Windows, and 196.0 (held) in the push run of e363a44; a reopening there is the Leader's command through the daemon to the first frame of a window a close put away, a show's path, which d46c634 changed nothing of on Windows, cdccd85 only by a patch release of serde, and c241ec0 by that and the token a show hands, which a window there takes none of",
    },
];

/// The variable GitHub sets on each of its runners, and what it says on one
/// GitHub hosts.
const RUNNER_ENVIRONMENT: (&str, &str) = ("RUNNER_ENVIRONMENT", "github-hosted");

/// Whether this run is on a runner GitHub hosts, as `variable` reads the
/// environment: [`RUNNER_ENVIRONMENT`] saying `github-hosted`, and nothing
/// else — a runner of one's own says `self-hosted`, and a machine that is no
/// runner says nothing.
pub(crate) fn on_a_hosted_runner(variable: impl Fn(&str) -> Option<String>) -> bool {
    variable(RUNNER_ENVIRONMENT.0).as_deref() == Some(RUNNER_ENVIRONMENT.1)
}

/// The row of `unheld` that says `target` is not applicable here: one
/// written for `system`, where the run is on a hosted runner (`hosted`);
/// none on any other machine.
pub(crate) fn not_applicable_here(
    target: Target,
    (system, hosted): (nc_platform::clipboard::System, bool),
    unheld: &[Unheld],
) -> Option<&Unheld> {
    if !hosted {
        return None;
    }
    unheld.iter().find(|row| {
        row.system == system && row.scenario == target.scenario && row.statistic == target.statistic
    })
}

/// One scenario's samples, in the order taken: microseconds, or none for one
/// nothing answered.
pub(crate) type Taken = (String, Vec<Option<u64>>);

/// The samples `text` holds, by scenario in the order each first appears,
/// where it is [`SAMPLES`] as the suite writes it: its first line, its header,
/// and rows of a scenario some target judges, its sample's number — counted
/// from 1 in that scenario, one after the other — and the microseconds it
/// took in decimal digits, or `-`, set apart by tabs.
///
/// # Errors
///
/// The line, and what is wrong with it, for any other text.
pub(crate) fn read(text: &str) -> Result<Vec<Taken>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(SAMPLES_SAY) || lines.next() != Some(SAMPLES_HEADER) {
        return Err(format!(
            "`{SAMPLES}` does not open with the line naming what it holds and its header, \
             `{SAMPLES_HEADER}`"
        ));
    }
    let mut taken: Vec<Taken> = Vec::new();
    for (at, line) in lines.enumerate() {
        let number = at + 3;
        let [scenario, sample, took] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!(
                "line {number} of `{SAMPLES}` is not three fields set apart by tabs: {line:?}"
            ));
        };
        if !TARGETS.iter().any(|target| target.scenario == scenario) {
            return Err(format!(
                "line {number} of `{SAMPLES}` is of `{scenario}`, which no target judges"
            ));
        }
        let took = match took {
            "-" => None,
            digits if !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()) => {
                Some(digits.parse::<u64>().map_err(|error| {
                    format!("line {number} of `{SAMPLES}` took {digits:?}: {error}")
                })?)
            }
            other => {
                return Err(format!(
                    "line {number} of `{SAMPLES}` took {other:?}, which is neither \
                     microseconds nor `-`"
                ));
            }
        };
        let index = if let Some(index) = taken.iter().position(|(seen, _)| seen == scenario) {
            index
        } else {
            taken.push((scenario.to_owned(), Vec::new()));
            taken.len() - 1
        };
        let samples = &mut taken[index].1;
        if sample != (samples.len() + 1).to_string() {
            return Err(format!(
                "line {number} of `{SAMPLES}` is sample {sample:?} of `{scenario}`, and the \
                 next is {}",
                samples.len() + 1
            ));
        }
        samples.push(took);
    }
    Ok(taken)
}

/// What a percentile of some samples is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ranked {
    /// A sample that took this many microseconds.
    Took(u64),
    /// A sample nothing answered.
    Unanswered,
}

/// The sample at the `percent`-th percentile of `samples`, by nearest rank —
/// the smallest at least `percent` in a hundred of them are at or below — a
/// sample nothing answered ranking above every time; none for no samples.
pub(crate) fn at_rank(samples: &[Option<u64>], percent: u64) -> Option<Ranked> {
    let mut ranked: Vec<Ranked> = samples
        .iter()
        .map(|sample| sample.map_or(Ranked::Unanswered, Ranked::Took))
        .collect();
    ranked.sort_unstable_by_key(|ranked| match ranked {
        Ranked::Took(took) => (false, *took),
        Ranked::Unanswered => (true, 0),
    });
    let count = u64::try_from(ranked.len()).ok()?;
    let rank = (count * percent).div_ceil(100).max(1);
    ranked.get(usize::try_from(rank - 1).ok()?).copied()
}

/// One target's statistic, taken of its scenario's samples, and whether it
/// held.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Judged {
    /// The target.
    pub(crate) target: Target,
    /// How many samples its scenario holds.
    pub(crate) samples: usize,
    /// Its statistic, in microseconds; none where that sample was one
    /// nothing answered.
    pub(crate) measured: Option<u64>,
    /// The fastest and the slowest sample nothing failed to answer, the
    /// spread its statistic sits in; none where no sample was answered.
    pub(crate) spread: Option<(u64, u64)>,
}

impl Judged {
    /// Whether the statistic is within its target.
    pub(crate) fn held(&self) -> bool {
        self.measured
            .is_some_and(|measured| measured <= self.target.limit)
    }
}

/// Every target's statistic of `taken`, in the order of [`TARGETS`], where
/// each scenario holds the count `counts` names for it.
///
/// # Errors
///
/// A scenario holding another count than `counts` names for it — none among
/// them, so a target with nothing to judge has not held — and one `counts`
/// does not name.
pub(crate) fn judged(taken: &[Taken], counts: &[(&str, usize)]) -> Result<Vec<Judged>, String> {
    if let Some((scenario, _)) = taken
        .iter()
        .find(|(scenario, _)| !counts.iter().any(|(named, _)| named == scenario))
    {
        return Err(format!(
            "`{SAMPLES}` holds samples of `{scenario}`, which the benchmark takes none of"
        ));
    }
    for (scenario, count) in counts {
        let held = taken
            .iter()
            .find(|(seen, _)| seen == scenario)
            .map_or(0, |(_, samples)| samples.len());
        if held != *count {
            return Err(format!(
                "`{SAMPLES}` holds {held} sample(s) of `{scenario}`, and the benchmark takes \
                 {count}, so none of its targets was judged"
            ));
        }
    }
    TARGETS
        .iter()
        .map(|target| {
            let samples = taken
                .iter()
                .find(|(scenario, _)| scenario == target.scenario)
                .map(|(_, samples)| samples.as_slice())
                .unwrap_or_default();
            let measured = match at_rank(samples, target.statistic.percent()) {
                Some(Ranked::Took(took)) => Some(took),
                Some(Ranked::Unanswered) => None,
                None => {
                    return Err(format!(
                        "`{SAMPLES}` holds no sample of `{}`, so its {} was not judged",
                        target.scenario,
                        target.statistic.word()
                    ));
                }
            };
            let answered = samples.iter().flatten();
            let spread = answered.clone().min().copied().zip(answered.max().copied());
            Ok(Judged {
                target: *target,
                samples: samples.len(),
                measured,
                spread,
            })
        })
        .collect()
}

/// `judged` as [`SUMMARY`] holds it: the line naming what it holds, its
/// header, and one row for each target — the scenario, the statistic, how
/// many samples, the statistic in microseconds or `-`, the limit, and
/// `held`, `missed`, or `not-applicable-here` for a target of `unheld` that
/// missed — set apart by tabs.
pub(crate) fn summary(judged: &[Judged], unheld: &[Target]) -> String {
    let mut text = format!("{SUMMARY_SAY}\n{SUMMARY_HEADER}\n");
    for one in judged {
        let verdict = if one.held() {
            "held"
        } else if unheld.contains(&one.target) {
            "not-applicable-here"
        } else {
            "missed"
        };
        let measured = one
            .measured
            .map_or_else(|| "-".to_owned(), |measured| measured.to_string());
        let row = [
            one.target.scenario.to_owned(),
            one.target.statistic.word().to_owned(),
            one.samples.to_string(),
            measured,
            one.target.limit.to_string(),
            verdict.to_owned(),
        ];
        text.push_str(&row.join("\t"));
        text.push('\n');
    }
    text
}

/// Microseconds as milliseconds, to the tenth at or above them.
fn ms(microseconds: u64) -> String {
    format!("{} ms", tenths(microseconds))
}

/// Microseconds as a number of milliseconds, to the tenth at or above them.
///
/// **Never below the time**, so a time past a limit of whole tenths is never
/// said as that limit: cut to the tenth below, a filter step of 16 050 µs was
/// said as `16.0` against its target of 16.0 ms, and a sample past it read as
/// one that held.
fn tenths(microseconds: u64) -> String {
    let tenths = microseconds.div_ceil(100);
    format!("{}.{}", tenths / 10, tenths % 10)
}

/// How many samples a line of [`missed_samples`] says.
const SAID_EACH_LINE: usize = 20;

/// The samples of each scenario a target of `judged` missed, as the log says
/// them: every one, in the order the suite took them — from `taken` — in
/// milliseconds to the tenth at or above them ([`tenths`]), `-` for one
/// nothing answered, a scenario once
/// however many of its targets it missed, [`SAID_EACH_LINE`] to a line;
/// nothing where every target held.
///
/// **A failing run's samples are in its log alone**: CI keeps
/// [`DIRECTORY`] once the gate passed, and a step runs only once the one
/// before it passed, so a run that missed a target keeps no file. Its
/// statistic and its spread say neither which samples were slow nor when —
/// the first of the cold starts, say, or every reopening after a crash — and
/// that is what tells a slow machine from a slow window.
pub(crate) fn missed_samples(judged: &[Judged], taken: &[Taken]) -> Vec<String> {
    let mut lines = Vec::new();
    let mut said: Vec<&str> = Vec::new();
    for one in judged.iter().filter(|one| !one.held()) {
        let scenario = one.target.scenario;
        if said.contains(&scenario) {
            continue;
        }
        said.push(scenario);
        let Some((_, samples)) = taken.iter().find(|(seen, _)| seen == scenario) else {
            continue;
        };
        for (line, some) in samples.chunks(SAID_EACH_LINE).enumerate() {
            let first = line * SAID_EACH_LINE + 1;
            let each: Vec<String> = some
                .iter()
                .map(|sample| sample.map_or_else(|| "-".to_owned(), tenths))
                .collect();
            lines.push(format!(
                "{scenario} samples {first} to {}, in the order taken, in ms: {}",
                first + some.len() - 1,
                each.join(" ")
            ));
        }
    }
    lines
}

/// The phases `text` holds, sample by sample in the order taken, where it is
/// [`PHASES`] as the suite writes it: its first line, its header, and rows of
/// a scenario [`PHASED_FROM`] names, its sample's number — counted from 1 in
/// that scenario, one after the other — a phase of [`PHASED`] and the
/// microseconds from the sample's zero to it in decimal digits, set apart by
/// tabs; each sample's rows together, its phases in [`PHASED`]'s order, none
/// twice; and as many samples of each scenario as `counts` names.
///
/// # Errors
///
/// The line, and what is wrong with it, for any other text; and a scenario
/// holding another count of samples.
pub(crate) fn read_phases(text: &str, counts: &[(&str, usize)]) -> Result<Vec<Phased>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(PHASES_SAY) || lines.next() != Some(PHASES_HEADER) {
        return Err(format!(
            "`{PHASES}` does not open with the line naming what it holds and its header, \
             `{PHASES_HEADER}`"
        ));
    }
    let mut each_sample: Vec<Phased> = Vec::new();
    for (at, line) in lines.enumerate() {
        let number = at + 3;
        let [scenario, sample, phase, took] = line.split('\t').collect::<Vec<_>>()[..] else {
            return Err(format!(
                "line {number} of `{PHASES}` is not four fields set apart by tabs: {line:?}"
            ));
        };
        if !PHASED_FROM.iter().any(|(named, _)| *named == scenario) {
            return Err(format!(
                "line {number} of `{PHASES}` is of `{scenario}`, whose phases are not written"
            ));
        }
        let Some(rank) = PHASED.iter().position(|one| *one == phase) else {
            return Err(format!(
                "line {number} of `{PHASES}` names `{phase}`, which is no phase of {PHASED:?}"
            ));
        };
        if took.is_empty() || !took.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(format!(
                "line {number} of `{PHASES}` took {took:?}, which is not microseconds"
            ));
        }
        let took = took
            .parse::<u64>()
            .map_err(|error| format!("line {number} of `{PHASES}` took {took:?}: {error}"))?;
        let next = each_sample
            .iter()
            .filter(|(seen, ..)| seen == scenario)
            .count()
            + 1;
        let same = each_sample
            .last()
            .filter(|(seen, held, _)| seen == scenario && held.to_string() == sample);
        match same {
            Some((_, _, phases)) => {
                let before = phases
                    .last()
                    .and_then(|(last, _)| PHASED.iter().position(|one| one == last));
                if before.is_some_and(|before| before >= rank) {
                    return Err(format!(
                        "line {number} of `{PHASES}` says `{phase}` of {scenario} sample \
                         {sample} after a phase it comes before, or again"
                    ));
                }
            }
            None if sample == next.to_string() => {
                each_sample.push((scenario.to_owned(), next, Vec::new()));
            }
            None => {
                return Err(format!(
                    "line {number} of `{PHASES}` is of {scenario} sample {sample:?}, and the \
                     next is {next}"
                ));
            }
        }
        if let Some((_, _, phases)) = each_sample.last_mut() {
            phases.push((phase.to_owned(), took));
        }
    }
    for (scenario, _) in PHASED_FROM {
        let count = counts
            .iter()
            .find(|(named, _)| *named == scenario)
            .map_or(0, |(_, count)| *count);
        let held = each_sample
            .iter()
            .filter(|(seen, ..)| seen == scenario)
            .count();
        if held != count {
            return Err(format!(
                "`{PHASES}` holds the phases of {held} sample(s) of `{scenario}`, and the \
                 benchmark takes {count}"
            ));
        }
    }
    Ok(each_sample)
}

/// Where each sample of `phased` went, as the log says it: a line each, in
/// the order taken — its scenario and number, what its phases are measured
/// from, and each phase with its time, in milliseconds to the tenth at or
/// above it ([`tenths`]).
///
/// **Said in every run, whatever the verdict**: the statistic of a cold
/// start or a reopening after a crash says how long it took, and only its
/// phases say whether the daemon, the window's webview or its first frame
/// took it — and on a hosted runner, which part of it was the machine's.
pub(crate) fn phases_said(phased: &[Phased]) -> Vec<String> {
    phased
        .iter()
        .map(|(scenario, number, phases)| {
            let from = PHASED_FROM
                .iter()
                .find(|(named, _)| named == scenario)
                .map_or("its start", |(_, from)| from);
            let each: Vec<String> = phases
                .iter()
                .map(|(phase, took)| format!("{phase} {}", tenths(*took)))
                .collect();
            format!(
                "{scenario} {number}, in ms from {from}: {}",
                each.join(", ")
            )
        })
        .collect()
}

/// The sentence a target judged is said in: its scenario, statistic and
/// time, its limit, and the samples and their spread.
pub(crate) fn said(one: &Judged) -> String {
    let measured = one
        .measured
        .map_or_else(|| "answered by nothing".to_owned(), ms);
    let spread = one.spread.map_or_else(
        || "none answered".to_owned(),
        |(fastest, slowest)| format!("{} to {}", ms(fastest), ms(slowest)),
    );
    format!(
        "{} {} {measured}, {} {} — {} sample(s), {spread}",
        one.target.scenario,
        one.target.statistic.word(),
        if one.held() { "within" } else { "past" },
        ms(one.target.limit),
        one.samples,
    )
}

/// The desktop's binary as the release profile builds it — the profile that
/// ships, whose window the targets are for — built now; none, said and
/// pushed to `failures`, where the build failed or said it made none.
///
/// **The window the suite measures and nothing else is built so**: the
/// daemon it measures the window over is the suite's own binary, built as
/// the tests are, which a release build would only make faster.
fn the_binary_that_ships(
    root: &Path,
    offline: bool,
    failures: &mut Vec<String>,
) -> Option<std::path::PathBuf> {
    let built = crate::check::cargo(
        root,
        &[
            "build",
            "--locked",
            "--release",
            "--message-format=json-render-diagnostics",
            "--package",
            SUITE[0],
            "--bin",
            "noctua-desktop",
        ],
        offline,
    );
    let found = match built {
        Ok(built) => crate::dev::executable_in(&built, "noctua-desktop"),
        Err(output) => {
            ui::failure("the desktop's binary did not build in the release profile");
            for line in crate::check::what_cargo_said(&output) {
                ui::detail(line);
            }
            failures.push("the benchmark's binary did not build".to_owned());
            return None;
        }
    };
    if found.is_none() {
        ui::failure("the release build said it made no `noctua-desktop`, so nothing was measured");
        failures.push("the benchmark's binary did not build".to_owned());
    }
    found
}

/// Where this run is judged: this system, and whether it is on a runner
/// GitHub hosts, as this process's environment says ([`on_a_hosted_runner`])
/// — the one place the benchmark reads which machine it is on.
fn here() -> (nc_platform::clipboard::System, bool) {
    (
        nc_platform::clipboard::SYSTEM,
        on_a_hosted_runner(|name| std::env::var(name).ok()),
    )
}

/// Each target of `judged` said, and written to [`SUMMARY`] in `directory`:
/// one held said so, one missed a failure of the gate — **but where `here`
/// is a runner GitHub hosts, one row of `unheld` names for its system**,
/// said not applicable there with what that runner measured of it
/// ([`not_applicable_here`]); on any other machine every miss fails.
fn say_the_verdicts(
    directory: &Path,
    judged: &[Judged],
    (here, rows): ((nc_platform::clipboard::System, bool), &[Unheld]),
    failures: &mut Vec<String>,
) {
    let unheld: Vec<(Target, &Unheld)> = judged
        .iter()
        .filter_map(|one| not_applicable_here(one.target, here, rows).map(|row| (one.target, row)))
        .collect();
    let named: Vec<Target> = unheld.iter().map(|(target, _)| *target).collect();
    if let Err(error) = std::fs::write(directory.join(SUMMARY), summary(judged, &named)) {
        ui::failure(&format!(
            "`{DIRECTORY}/{SUMMARY}` could not be written: {error}"
        ));
        failures.push("the benchmark's summary could not be written".to_owned());
    }
    for one in judged {
        let row = unheld.iter().find(|(target, _)| *target == one.target);
        match (one.held(), row) {
            (true, _) => ui::ok(&said(one)),
            (false, Some((_, row))) => ui::unheld(&format!("{} — {}", said(one), row.measured)),
            (false, None) => {
                ui::failure(&said(one));
                failures.push("a startup or response target was missed".to_owned());
            }
        }
    }
}

/// `directory` made, and every file of the benchmark's an earlier run left
/// in it removed, so no verdict is read off one; whether it was, each that
/// was not said and pushed to `failures`.
fn made_fresh(directory: &Path, failures: &mut Vec<String>) -> bool {
    for file in [SAMPLES, SUMMARY, PHASES] {
        match std::fs::remove_file(directory.join(file)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                ui::failure(&format!(
                    "`{DIRECTORY}/{file}` an earlier run left could not be removed: {error}"
                ));
                failures.push("the benchmark's files could not be made fresh".to_owned());
                return false;
            }
            _ => {}
        }
    }
    if let Err(error) = std::fs::create_dir_all(directory) {
        ui::failure(&format!("`{DIRECTORY}` could not be made: {error}"));
        failures.push("the benchmark's directory could not be made".to_owned());
        return false;
    }
    true
}

/// Where each cold start's and each reopening after a crash's time went,
/// read from [`PHASES`] in `directory` and said, a sample to a line
/// ([`phases_said`]); a file that could not be read, a failure of the gate.
fn say_the_phases(directory: &Path, failures: &mut Vec<String>) {
    match std::fs::read_to_string(directory.join(PHASES))
        .map_err(|error| format!("`{DIRECTORY}/{PHASES}` could not be read: {error}"))
        .and_then(|text| read_phases(&text, &TAKEN))
    {
        Ok(phased) => {
            for line in phases_said(&phased) {
                ui::detail(&line);
            }
        }
        Err(problem) => {
            ui::failure(&problem);
            failures.push("the benchmark's phases could not be read".to_owned());
        }
    }
}

/// Runs the benchmark and judges it: the files under [`DIRECTORY`] removed,
/// the window's suite run telling it to write its samples there, the samples
/// read and every target judged, the summary written beside them, and each
/// target said — a missed one, the suite's failure, and a file that could not
/// be read or written each a failure of the gate.
pub(crate) fn check(root: &Path, offline: bool, failures: &mut Vec<String>) {
    ui::heading("benchmark");
    let directory = root.join(DIRECTORY);
    if !made_fresh(&directory, failures) {
        return;
    }
    let [package, suite, test] = SUITE;
    let Some(binary) = the_binary_that_ships(root, offline, failures) else {
        return;
    };
    let mut command = crate::check::cargo_command(
        root,
        &[
            "test",
            "--locked",
            "--package",
            package,
            "--test",
            suite,
            "--",
            "--exact",
            test,
            "--test-threads=1",
        ],
        None,
        crate::check::Stack::Asked,
        offline,
    );
    command
        .env(WRITES, &directory)
        .env(BUILT, &binary)
        .env(TAKES, takes(&TAKEN));
    let ran = command.output();
    match ran {
        Ok(output) if output.status.success() => {}
        Ok(output) => {
            ui::failure("the window's benchmark suite failed, so nothing was judged");
            let mut said = String::from_utf8_lossy(&output.stdout).into_owned();
            said.push_str(&String::from_utf8_lossy(&output.stderr));
            for line in crate::check::what_cargo_said(&said) {
                ui::detail(line);
            }
            failures.push("the benchmark did not run".to_owned());
            return;
        }
        Err(error) => {
            ui::failure(&format!(
                "cargo could not be started for the benchmark: {error}"
            ));
            failures.push("the benchmark did not run".to_owned());
            return;
        }
    }
    let judged = std::fs::read_to_string(directory.join(SAMPLES))
        .map_err(|error| format!("`{DIRECTORY}/{SAMPLES}` could not be read: {error}"))
        .and_then(|text| read(&text))
        .and_then(|taken| judged(&taken, &TAKEN).map(|judged| (taken, judged)));
    let (taken, judged) = match judged {
        Ok(judged) => judged,
        Err(problem) => {
            ui::failure(&problem);
            failures.push("the benchmark's samples could not be judged".to_owned());
            return;
        }
    };
    say_the_verdicts(
        &directory,
        &judged,
        (here(), &UNHELD_ON_A_HOSTED_RUNNER),
        failures,
    );
    for line in missed_samples(&judged, &taken) {
        ui::detail(&line);
    }
    say_the_phases(&directory, failures);
    ui::detail(&format!(
        "every sample is in `{DIRECTORY}/{SAMPLES}`, every target's statistic in \
         `{DIRECTORY}/{SUMMARY}`, and where each cold start's and reopening after a crash's \
         time went in `{DIRECTORY}/{PHASES}`"
    ));
}

#[cfg(test)]
mod tests {
    use super::Ranked::{Took, Unanswered};
    use super::{
        PHASES_HEADER, PHASES_SAY, SAMPLES_HEADER, SAMPLES_SAY, SUMMARY, Statistic, TAKEN, TARGETS,
        Taken, UNHELD_ON_A_HOSTED_RUNNER, Unheld, at_rank, here, judged, missed_samples,
        not_applicable_here, on_a_hosted_runner, phases_said, read, read_phases, said,
        say_the_verdicts, summary, takes,
    };

    /// The targets are §12.10's table, as it states them, and no other
    /// number: every cold start within 2 s; a show, a reopening and a
    /// reopening after a crash within 100 ms at the median and 200 ms at the
    /// 95th percentile; and a key, a filter step on either list and a focus
    /// change within one frame, 16 ms, at the 95th.
    #[test]
    fn the_targets_are_the_ones_the_table_states() {
        let stated: Vec<(&str, &str, u64)> = TARGETS
            .iter()
            .map(|target| (target.scenario, target.statistic.word(), target.limit))
            .collect();
        assert_eq!(
            stated,
            [
                ("cold", "max", 2_000_000),
                ("show", "p50", 100_000),
                ("show", "p95", 200_000),
                ("reopen", "p50", 100_000),
                ("reopen", "p95", 200_000),
                ("crash", "p50", 100_000),
                ("crash", "p95", 200_000),
                ("key", "p95", 16_000),
                ("filter", "p95", 16_000),
                ("registries", "p95", 16_000),
                ("focus", "p95", 16_000),
            ]
        );
        assert_eq!(
            [Statistic::Median, Statistic::P95, Statistic::Every].map(Statistic::percent),
            [50, 95, 100]
        );
    }

    /// Each scenario a target judges, in the order of [`TAKEN`], taken
    /// `count` times.
    const fn every(count: usize) -> [(&'static str, usize); TAKEN.len()] {
        let mut counted = TAKEN;
        let mut at = 0;
        while at < counted.len() {
            counted[at].1 = count;
            at += 1;
        }
        counted
    }

    /// The benchmark takes the counts this tree states — five cold starts, a
    /// hundred shows and a hundred reopenings, two hundred steps of each kind
    /// and twenty reopenings after a crash — of every scenario a target
    /// judges and of no other, and tells the suite them in the one shape it
    /// reads.
    #[test]
    fn the_counts_are_the_ones_the_documents_state() {
        assert_eq!(
            TAKEN,
            [
                ("cold", 5),
                ("show", 100),
                ("reopen", 100),
                ("key", 200),
                ("focus", 200),
                ("filter", 200),
                ("registries", 200),
                ("crash", 20),
            ]
        );
        let judged: std::collections::BTreeSet<&str> =
            TARGETS.iter().map(|target| target.scenario).collect();
        let counted: std::collections::BTreeSet<&str> =
            TAKEN.iter().map(|(scenario, _)| *scenario).collect();
        assert_eq!(judged, counted);
        assert_eq!(
            takes(&TAKEN),
            "cold=5 show=100 reopen=100 key=200 focus=200 filter=200 registries=200 crash=20"
        );
    }

    /// A scenario holding another count than the benchmark takes is refused
    /// before any target is judged — one sample short among them — and so is
    /// one it takes none of.
    #[test]
    fn a_scenario_holding_another_count_is_refused() {
        let mut short = taken(1, 3, None);
        short[0].1.pop();
        let refused = judged(&short, &every(3)).expect_err("a cold start short");
        assert!(
            refused.contains("holds 2 sample(s) of `cold`, and the benchmark takes 3"),
            "{refused}"
        );
        let mut more = taken(1, 3, None);
        more[1].1.push(Some(1));
        let refused = judged(&more, &every(3)).expect_err("a show too many");
        assert!(refused.contains("holds 4 sample(s) of `show`"), "{refused}");
        let mut other = taken(1, 3, None);
        other.push(("warm".to_owned(), vec![Some(1)]));
        let refused = judged(&other, &every(3)).expect_err("a scenario not taken");
        assert!(
            refused.contains("`warm`, which the benchmark takes none of"),
            "{refused}"
        );
        assert!(judged(&taken(1, 3, None), &every(3)).is_ok());
    }

    /// `rows` as the suite writes them, under its first line and its header.
    fn samples(rows: &[&str]) -> String {
        let mut text = format!("{SAMPLES_SAY}\n{SAMPLES_HEADER}\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        text
    }

    /// Samples every target holds by, in microseconds: `each` for every
    /// scenario, as many as `count`, with `slowed` added to the scenario it
    /// names.
    fn taken(each: u64, count: usize, slowed: Option<(&str, u64)>) -> Vec<Taken> {
        let mut scenarios: Vec<&str> = TARGETS.iter().map(|target| target.scenario).collect();
        scenarios.dedup();
        scenarios
            .into_iter()
            .map(|scenario| {
                let more = slowed
                    .filter(|(name, _)| *name == scenario)
                    .map_or(0, |(_, by)| by);
                (scenario.to_owned(), vec![Some(each + more); count])
            })
            .collect()
    }

    /// A percentile is a sample, by nearest rank: the smallest at least that
    /// share are at or below, the 100th the slowest, and a sample nothing
    /// answered ranking above every time.
    #[test]
    fn a_percentile_is_the_nearest_rank() {
        let hundred: Vec<Option<u64>> = (1..=100).map(Some).collect();
        assert_eq!(at_rank(&hundred, 50), Some(Took(50)));
        assert_eq!(at_rank(&hundred, 95), Some(Took(95)));
        assert_eq!(at_rank(&hundred, 100), Some(Took(100)));
        let shuffled: Vec<Option<u64>> = [7, 3, 9, 1, 5].into_iter().map(Some).collect();
        assert_eq!(at_rank(&shuffled, 50), Some(Took(5)));
        assert_eq!(at_rank(&shuffled, 95), Some(Took(9)));
        assert_eq!(at_rank(&[Some(4)], 50), Some(Took(4)));
        assert_eq!(at_rank(&[], 50), None);
        let mut five_unanswered = hundred.clone();
        for sample in five_unanswered.iter_mut().take(5) {
            *sample = None;
        }
        assert_eq!(at_rank(&five_unanswered, 95), Some(Took(100)));
        five_unanswered[5] = None;
        assert_eq!(at_rank(&five_unanswered, 95), Some(Unanswered));
        assert_eq!(at_rank(&[Some(1), None], 100), Some(Unanswered));
    }

    /// The samples are read as the suite writes them and refused in any other
    /// shape, naming the line.
    #[test]
    fn the_samples_are_read_in_one_shape_alone() {
        assert_eq!(
            read(&samples(&["cold\t1\t412000", "key\t1\t-", "cold\t2\t9"])),
            Ok(vec![
                ("cold".to_owned(), vec![Some(412_000), Some(9)]),
                ("key".to_owned(), vec![None]),
            ])
        );
        for (text, said) in [
            ("cold\t1\t1\n".to_owned(), "does not open"),
            (
                format!("{SAMPLES_SAY}\nscenario\tms\ncold\t1\t1\n"),
                "does not open",
            ),
            (
                format!("# other samples\n{SAMPLES_HEADER}\ncold\t1\t1\n"),
                "does not open",
            ),
            (samples(&["cold\t1"]), "line 3"),
            (samples(&["cold\t1\t1\t1"]), "three fields"),
            (samples(&["warm\t1\t1"]), "no target judges"),
            (samples(&["cold\t1\t1.5"]), "neither"),
            (samples(&["cold\t1\t-1"]), "neither"),
            (samples(&["cold\t1\t"]), "neither"),
            (samples(&["cold\t1\t99999999999999999999"]), "took"),
            (samples(&["cold\t2\t1"]), "the next is 1"),
            (samples(&["cold\t1\t1", "cold\t1\t1"]), "the next is 2"),
            (samples(&["cold\t1\t1", "show\t2\t1"]), "line 4"),
        ] {
            let refused = read(&text).expect_err(said);
            assert!(refused.contains(said), "{said}: {refused}");
        }
    }

    /// Every target is judged by its own statistic of its own scenario, and
    /// holds when that is at most its limit.
    #[test]
    fn every_target_is_judged_by_its_statistic_and_holds_at_its_limit() {
        let judged =
            judged(&taken(1_000, 20, None), &every(20)).expect("every scenario has samples");
        assert_eq!(
            judged.iter().map(|one| one.target).collect::<Vec<_>>(),
            TARGETS
        );
        assert!(judged.iter().all(super::Judged::held));
        for target in TARGETS {
            for (took, holds) in [(target.limit, true), (target.limit + 1, false)] {
                let mut everything = taken(1, 3, None);
                everything.retain(|(scenario, _)| scenario != target.scenario);
                everything.push((target.scenario.to_owned(), vec![Some(took); 3]));
                let judged = super::judged(&everything, &every(3)).expect("judged");
                let one = judged
                    .iter()
                    .find(|one| one.target == target)
                    .expect("every target is judged");
                assert_eq!(one.held(), holds, "{target:?} at {took}");
            }
        }
    }

    /// A planted slowdown fails the judgement: what this machine measured — a
    /// show taking 9 ms, a reopening after a crash 65 ms, a cold start
    /// 430 ms, a step 5 ms — slowed past each
    /// target by the least that crosses it fails that target and no other;
    /// and a target whose scenario holds no sample is refused.
    #[test]
    fn a_planted_slowdown_fails_the_judgement() {
        let measured = |scenario: &str| match scenario {
            "cold" => 430_000,
            "show" | "reopen" => 9_000,
            "crash" => 65_000,
            _ => 5_000,
        };
        for target in TARGETS {
            let mut planted = taken(0, 100, None);
            for (scenario, samples) in &mut planted {
                let base = measured(scenario);
                let slowed = scenario == target.scenario;
                *samples = (0..100)
                    .map(|at| {
                        let crosses = match target.statistic {
                            // Fifty-one in a hundred move the median.
                            Statistic::Median => at >= 49,
                            // Six in a hundred move the 95th.
                            Statistic::P95 => at >= 94,
                            // One moves the slowest.
                            Statistic::Every => at == 99,
                        };
                        Some(if slowed && crosses {
                            target.limit + 1
                        } else {
                            base
                        })
                    })
                    .collect();
            }
            let judged = judged(&planted, &every(100)).expect("judged");
            let missed: Vec<_> = judged
                .iter()
                .filter(|one| !one.held())
                .map(|one| one.target)
                .collect();
            assert!(missed.contains(&target), "{target:?}: {judged:?}");
            assert!(
                missed.iter().all(|one| one.scenario == target.scenario),
                "{target:?}: {missed:?}"
            );
        }
        let mut none_of_one = taken(1, 3, None);
        none_of_one.retain(|(scenario, _)| scenario != "filter");
        let refused = judged(&none_of_one, &every(3)).expect_err("filter holds no sample");
        assert!(
            refused.contains("holds 0 sample(s) of `filter`, and the benchmark takes 3"),
            "{refused}"
        );
        let mut none_taken = every(3);
        for (scenario, count) in &mut none_taken {
            if *scenario == "filter" {
                *count = 0;
            }
        }
        let refused = judged(&none_of_one, &none_taken).expect_err("filter holds no sample");
        assert!(refused.contains("no sample of `filter`"), "{refused}");
        let unanswered = vec![("cold".to_owned(), vec![Some(1), None])];
        let mut everything = taken(1, 3, None);
        everything.retain(|(scenario, _)| scenario != "cold");
        everything.extend(unanswered);
        let mut counted = every(3);
        counted[0].1 = 2;
        let judged = judged(&everything, &counted).expect("judged");
        assert!(!judged[0].held(), "{:?}", judged[0]);
        assert!(
            said(&judged[0]).contains("answered by nothing"),
            "{}",
            said(&judged[0])
        );
    }

    /// The summary names each target's scenario, statistic, samples,
    /// measured time, limit and verdict, in microseconds; and each target is
    /// said in milliseconds with its spread.
    #[test]
    fn the_summary_and_the_lines_say_each_target() {
        let judged = judged(&taken(9_440, 4, Some(("filter", 12_000))), &every(4)).expect("judged");
        let text = summary(&judged, &[]);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2 + TARGETS.len(), "{text}");
        assert!(lines[0].starts_with("# "), "{text}");
        assert_eq!(lines[2], "cold\tmax\t4\t9440\t2000000\theld");
        assert_eq!(lines[7], "crash\tp50\t4\t9440\t100000\theld");
        assert_eq!(lines[10], "filter\tp95\t4\t21440\t16000\tmissed");
        assert_eq!(
            said(&judged[1]),
            "show p50 9.5 ms, within 100.0 ms — 4 sample(s), 9.5 ms to 9.5 ms"
        );
        assert_eq!(
            said(&judged[8]),
            "filter p95 21.5 ms, past 16.0 ms — 4 sample(s), 21.5 ms to 21.5 ms"
        );
    }

    /// A target is not applicable only on a runner GitHub hosts, and only
    /// where a row names it for that runner's system — its scenario and its
    /// statistic both — and on any other machine every target is judged.
    #[test]
    fn a_target_is_not_applicable_only_where_a_hosted_runner_of_its_system_is_written_down() {
        use nc_platform::clipboard::System;
        let rows = [Unheld {
            system: System::MacOs,
            scenario: "crash",
            statistic: Statistic::P95,
            measured: "measured twice",
        }];
        let target = |scenario: &str, statistic: Statistic| {
            *TARGETS
                .iter()
                .find(|one| one.scenario == scenario && one.statistic == statistic)
                .expect("a target")
        };
        let crash = target("crash", Statistic::P95);
        assert_eq!(
            not_applicable_here(crash, (System::MacOs, true), &rows),
            Some(&rows[0])
        );
        for (system, hosted) in [
            (System::MacOs, false),
            (System::Linux, true),
            (System::Windows, true),
        ] {
            assert_eq!(
                not_applicable_here(crash, (system, hosted), &rows),
                None,
                "{system:?}, hosted {hosted}"
            );
        }
        for other in [
            target("crash", Statistic::Median),
            target("show", Statistic::P95),
        ] {
            assert_eq!(
                not_applicable_here(other, (System::MacOs, true), &rows),
                None,
                "{other:?}"
            );
        }
    }

    /// A run is on a hosted runner only where GitHub's variable says
    /// `github-hosted`, written so: a runner of one's own, a machine that is
    /// no runner and another spelling are not.
    #[test]
    fn a_hosted_runner_is_one_github_says_it_hosts() {
        let saying = |value: Option<&'static str>| {
            move |name: &str| {
                (name == "RUNNER_ENVIRONMENT")
                    .then_some(value)
                    .flatten()
                    .map(str::to_owned)
            }
        };
        assert!(on_a_hosted_runner(saying(Some("github-hosted"))));
        for other in [Some("self-hosted"), Some("GitHub-hosted"), Some(""), None] {
            assert!(!on_a_hosted_runner(saying(other)), "{other:?}");
        }
        assert!(!on_a_hosted_runner(|name: &str| {
            (name == "RUNNER_ENVIRONMENTS").then(|| "github-hosted".to_owned())
        }));
    }

    /// A target missed fails the gate on every machine but a hosted runner of
    /// the system a row names it for, where it is said not applicable and
    /// fails nothing, and the summary says each verdict; a run whose every
    /// target held fails nothing anywhere.
    #[test]
    fn a_target_missed_fails_the_gate_but_on_a_hosted_runner_of_the_system_it_is_named_for() {
        use nc_platform::clipboard::System;
        let rows = [Unheld {
            system: System::Linux,
            scenario: "filter",
            statistic: Statistic::P95,
            measured: "measured there",
        }];
        let missed = judged(&taken(1_000, 4, Some(("filter", 20_000))), &every(4)).expect("judged");
        let held = judged(&taken(1_000, 4, None), &every(4)).expect("judged");
        let kept = crate::check::LeavesNothingBehind::new("bench-verdicts");
        let directory = kept.root.clone();
        for (here, fails, verdict) in [
            ((System::Linux, false), true, "missed"),
            ((System::Linux, true), false, "not-applicable-here"),
            ((System::MacOs, true), true, "missed"),
            ((System::Windows, false), true, "missed"),
        ] {
            let mut failures = Vec::new();
            say_the_verdicts(&directory, &missed, (here, &rows), &mut failures);
            assert_eq!(!failures.is_empty(), fails, "{here:?}: {failures:?}");
            let summary = std::fs::read_to_string(directory.join(SUMMARY)).expect("the summary");
            let row = format!("filter\tp95\t4\t21000\t16000\t{verdict}");
            assert!(
                summary.lines().any(|line| line == row),
                "{here:?}: {summary}"
            );
            let mut failures = Vec::new();
            say_the_verdicts(&directory, &held, (here, &rows), &mut failures);
            assert!(failures.is_empty(), "{here:?}: {failures:?}");
        }
    }

    /// This run is judged on this system, and on a hosted runner exactly where
    /// its own environment says GitHub hosts it — read from that environment,
    /// so a run on any other machine judges every target.
    #[test]
    fn a_run_is_judged_where_its_own_environment_says_it_is() {
        assert_eq!(
            here(),
            (
                nc_platform::clipboard::SYSTEM,
                std::env::var("RUNNER_ENVIRONMENT").as_deref() == Ok("github-hosted")
            )
        );
    }

    /// Every row written as a hosted runner's is a target the table states,
    /// once for its system, saying what was measured of it; and a target it
    /// names that missed is said so in the summary, where one it names that
    /// held is said held.
    #[test]
    fn every_target_written_as_a_hosted_runners_is_one_the_table_states() {
        for (at, row) in UNHELD_ON_A_HOSTED_RUNNER.iter().enumerate() {
            assert!(
                TARGETS
                    .iter()
                    .any(|target| target.scenario == row.scenario
                        && target.statistic == row.statistic),
                "{row:?}"
            );
            assert!(!row.measured.is_empty(), "{row:?}");
            assert!(
                !UNHELD_ON_A_HOSTED_RUNNER[..at].iter().any(|before| {
                    (before.system, before.scenario, before.statistic)
                        == (row.system, row.scenario, row.statistic)
                }),
                "{row:?} twice"
            );
        }
        let judged = judged(&taken(1_000, 4, Some(("filter", 20_000))), &every(4)).expect("judged");
        let lines: Vec<String> = summary(&judged, &[TARGETS[1]])
            .lines()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            lines[10], "filter\tp95\t4\t21000\t16000\tmissed",
            "a target missed that no row names"
        );
        let named = [TARGETS[8], TARGETS[1]];
        let text = summary(&judged, &named);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines[10],
            "filter\tp95\t4\t21000\t16000\tnot-applicable-here"
        );
        assert_eq!(lines[3], "show\tp50\t4\t1000\t100000\theld");
        assert_eq!(lines[11], "registries\tp95\t4\t1000\t16000\theld");
    }

    /// Each target a hosted run read for the table missed while no row wrote
    /// it, with no root in the code found, and whose row was then written
    /// from that run — a run of 3ac3345, whose runs first judged rows, or of
    /// a later commit — as its log said it.
    ///
    /// The run and its job, its runner's system, the scenario it missed,
    /// and that scenario's samples in the order taken, in milliseconds,
    /// twenty to a line. Not what the runs of 2d0a333, 2f4973f and 9bf24ef
    /// missed before any row was written, nor the reopening after a crash
    /// on macOS that the eight runs of 81590e0, ab76cb9, 016c42f and f19e4e6
    /// missed, its root in the code: neither is said not applicable.
    const MISSED_UNWRITTEN: [(&str, nc_platform::clipboard::System, &str, &[&str]); 6] = [
        (
            "the push run of 81590e0, job 143136253263",
            nc_platform::clipboard::System::Windows,
            "registries",
            &[
                "20.3 17.4 22.6 10.9 9.5 9.8 11.3 10.0 11.5 12.0 10.2 11.0 9.2 11.8 17.6 10.2 9.9 13.0 12.6 10.9",
                "10.8 12.3 13.7 16.7 9.2 9.1 8.9 10.3 10.5 9.9 10.6 10.5 10.6 9.9 13.1 15.6 10.6 9.6 10.9 11.3",
                "10.3 11.0 9.8 9.1 15.7 9.8 8.8 8.8 14.9 11.1 11.7 12.5 13.9 10.5 10.1 11.9 9.2 19.8 10.1 9.5",
                "10.3 16.5 9.8 8.9 11.9 10.5 16.3 10.6 9.9 10.8 10.4 11.1 10.6 12.4 14.7 9.9 9.7 12.0 14.4 10.4",
                "10.4 9.3 13.1 12.0 9.9 9.9 9.5 12.3 9.5 10.8 8.6 9.5 10.7 10.2 9.8 9.9 11.5 10.8 10.3 12.4",
                "10.6 13.4 9.9 8.9 11.3 16.1 10.2 8.8 10.4 14.8 16.9 9.8 10.9 11.2 12.9 11.1 8.9 11.2 12.2 10.1",
                "10.3 9.8 9.6 11.4 10.5 9.4 8.7 11.0 10.0 10.0 13.6 11.6 10.3 10.4 10.7 11.1 12.3 10.4 9.4 10.0",
                "11.5 10.0 10.5 8.5 11.6 15.7 12.3 10.8 11.3 14.0 11.4 10.2 13.6 8.4 10.6 11.3 8.6 10.8 14.6 9.9",
                "9.3 9.4 14.8 9.7 10.1 8.3 11.1 13.3 10.4 9.5 10.4 11.8 10.3 10.1 10.0 11.6 12.9 11.1 11.3 11.2",
                "10.2 10.9 10.7 13.2 12.3 10.4 9.5 10.7 11.6 10.7 10.3 8.9 12.4 20.2 12.4 11.1 10.0 11.3 10.4 10.3",
            ],
        ),
        (
            "the push run of e363a44, job 143742772547",
            nc_platform::clipboard::System::Windows,
            "show",
            &[
                "405.6 166.5 82.0 77.7 157.0 114.7 104.9 86.1 109.0 109.5 132.7 113.3 121.2 137.6 152.6 109.8 97.8 201.1 182.2 235.5",
                "111.5 122.9 73.7 71.8 94.8 66.2 66.8 70.9 78.9 89.4 170.0 67.0 60.8 63.8 136.0 86.3 89.0 75.8 58.3 107.7",
                "72.1 62.1 76.9 66.6 58.9 94.7 65.7 82.2 81.0 64.0 89.3 86.5 83.7 62.2 55.0 54.8 304.4 70.2 70.7 63.3",
                "84.5 82.7 60.0 83.1 77.0 83.5 57.5 65.7 75.7 59.5 57.0 69.1 165.2 67.4 64.4 74.5 78.7 204.3 64.4 76.2",
                "63.4 64.7 63.7 95.4 74.2 65.1 62.5 61.8 127.6 225.8 78.2 76.5 112.6 57.2 68.8 72.0 95.4 77.2 62.2 56.8",
            ],
        ),
        (
            "the second pull request's run of 802c6b9, job 143992699214",
            nc_platform::clipboard::System::Windows,
            "crash",
            &[
                "32.7 33.7 38.0 96.7 35.3 39.5 49.7 239.5 36.1 39.8 286.5 40.3 35.6 41.9 36.9 34.0 34.1 69.0 43.7 36.5",
            ],
        ),
        (
            "the pull request's run of cdccd85, job 147941094150",
            nc_platform::clipboard::System::Windows,
            "reopen",
            &[
                "69.8 81.7 71.8 71.4 74.6 69.2 74.4 80.2 84.6 75.5 75.6 65.9 77.6 74.3 75.9 72.0 94.5 77.4 74.6 88.4",
                "567.3 76.3 629.3 69.7 71.7 72.0 65.5 73.7 90.0 69.1 75.9 71.8 73.7 69.7 72.8 92.3 412.8 74.2 69.0 78.9",
                "66.2 73.4 70.6 90.7 75.9 71.0 74.4 73.3 66.3 334.0 60.3 58.8 64.4 473.4 61.6 63.7 60.8 74.9 62.4 59.6",
                "86.2 79.6 64.7 63.2 78.1 65.1 64.2 88.1 68.4 68.4 68.9 64.8 65.5 68.6 64.3 62.3 63.7 66.1 71.7 68.1",
                "67.3 69.4 61.7 58.6 64.1 80.3 70.9 67.5 71.0 71.5 299.3 67.1 71.9 72.0 75.8 375.3 86.0 70.6 81.7 70.6",
            ],
        ),
        (
            "the pull request's run of d46c634, job 148034516107",
            nc_platform::clipboard::System::Windows,
            "reopen",
            &[
                "60.2 63.6 58.6 80.6 96.7 64.0 151.5 66.2 63.0 68.3 67.0 68.3 60.4 183.8 156.4 402.5 183.9 62.5 78.4 141.9",
                "361.5 67.3 95.9 66.0 636.3 78.9 76.8 86.6 68.1 69.7 76.0 71.1 88.6 64.0 73.1 99.1 78.0 123.5 68.1 642.5",
                "98.7 100.9 85.5 84.1 64.2 68.2 70.7 217.7 124.4 302.7 175.4 93.8 125.3 472.6 220.9 209.7 151.8 102.0 65.9 90.4",
                "102.4 74.8 109.4 126.6 128.2 98.1 74.7 77.3 72.9 86.4 75.0 95.8 96.3 71.2 67.9 76.5 70.2 73.5 89.6 79.4",
                "69.9 74.4 68.5 89.2 79.2 214.4 77.7 70.5 219.9 71.3 67.8 75.5 85.4 66.0 82.2 70.9 69.7 79.9 68.8 61.4",
            ],
        ),
        (
            "the push run of c241ec0, job 148053404186",
            nc_platform::clipboard::System::Windows,
            "reopen",
            &[
                "54.4 53.9 52.4 52.9 54.7 57.1 55.4 57.7 52.3 64.9 59.6 53.9 53.7 71.9 58.4 60.2 58.3 64.6 58.6 71.0",
                "60.2 62.7 58.3 56.6 58.0 58.2 61.7 63.4 80.1 62.2 62.7 66.1 181.2 66.3 74.7 65.7 62.6 59.5 60.0 58.7",
                "61.6 75.3 66.5 71.4 62.1 57.8 70.0 56.1 62.8 74.5 55.1 54.9 56.9 67.3 66.1 59.5 58.1 56.4 59.1 74.2",
                "56.4 76.4 55.1 74.0 73.8 69.3 116.9 155.1 250.9 1109.7 139.6 117.1 202.2 261.4 105.1 3330.0 195.7 166.3 190.4 249.8",
                "291.1 151.9 115.0 238.2 108.4 182.8 604.6 146.2 166.5 191.6 288.2 186.5 176.9 358.6 52.4 65.9 229.5 186.3 242.5 86.8",
            ],
        ),
    ];

    /// Each miss a row was written from is said not applicable on its runner
    /// now, and still fails the gate on any other machine of its system.
    ///
    /// **A hosted run that misses a target not written reopens the table**,
    /// and the second pull request's run of 802c6b9 failed the gate on the
    /// hosted Windows runner at the reopening after a crash's 95th
    /// percentile, a target no row wrote, while the table counted no run of
    /// 802c6b9. So each such run's samples of the scenario it missed
    /// ([`MISSED_UNWRITTEN`]), every other scenario held, are judged as its
    /// runner judges them: each target of that scenario they miss is one a
    /// row writes for that system, and passes there. **And each is a miss a
    /// row was written from**, as its doc says, where it once said it held
    /// every target a run read missed while no row wrote it, which the eight
    /// runs of 81590e0, ab76cb9, 016c42f and f19e4e6 made false: each run is
    /// of 3ac3345, whose runs first judged rows, or of a commit
    /// [`HOSTED_RUNS_READ`] gives after it, and the row of its system and
    /// scenario names that commit.
    #[test]
    fn each_miss_a_row_was_written_from_is_said_not_applicable_on_its_runner_now() {
        let kept = crate::check::LeavesNothingBehind::new("bench-missed-unwritten");
        let first_rows = HOSTED_RUNS_READ
            .iter()
            .position(|(commit, ..)| *commit == "3ac3345")
            .expect("the commit whose runs first judged rows is one read");
        for (run, system, scenario, lines) in MISSED_UNWRITTEN {
            let commit = HOSTED_RUNS_READ[first_rows..]
                .iter()
                .map(|(commit, ..)| *commit)
                .find(|commit| {
                    run.split(|c: char| !c.is_alphanumeric())
                        .any(|word| word == *commit)
                });
            let row = UNHELD_ON_A_HOSTED_RUNNER
                .iter()
                .find(|row| (row.system, row.scenario) == (system, scenario));
            assert!(
                commit.is_some_and(|commit| row.is_some_and(|row| row.measured.contains(commit))),
                "{run} is no run of 3ac3345 or a later commit read, or the row of `{scenario}` \
                 on {system:?} does not name its commit, so no row was written from it: {row:?}"
            );
            let samples: Vec<Option<u64>> = lines
                .iter()
                .flat_map(|line| line.split_whitespace())
                .map(|said| {
                    let (whole, tenth) = said.split_once('.').expect("a time to the tenth");
                    let whole: u64 = whole.parse().expect("whole milliseconds");
                    let tenth: u64 = tenth.parse().expect("a tenth");
                    Some(whole * 1_000 + tenth * 100)
                })
                .collect();
            let taken: Vec<Taken> = TAKEN
                .iter()
                .map(|(named, count)| {
                    let samples = if *named == scenario {
                        samples.clone()
                    } else {
                        vec![Some(1_000); *count]
                    };
                    ((*named).to_owned(), samples)
                })
                .collect();
            let judged = judged(&taken, &TAKEN).expect("judged");
            assert!(
                judged
                    .iter()
                    .any(|one| one.target.scenario == scenario && !one.held()),
                "{run}: its samples of `{scenario}` miss nothing"
            );
            let mut failures = Vec::new();
            say_the_verdicts(
                &kept.root,
                &judged,
                ((system, true), &UNHELD_ON_A_HOSTED_RUNNER),
                &mut failures,
            );
            assert!(
                failures.is_empty(),
                "{run} missed `{scenario}` on the hosted {system:?} runner, which no row of \
                 `UNHELD_ON_A_HOSTED_RUNNER` writes: {failures:?}"
            );
            let mut failures = Vec::new();
            say_the_verdicts(
                &kept.root,
                &judged,
                ((system, false), &UNHELD_ON_A_HOSTED_RUNNER),
                &mut failures,
            );
            assert!(
                !failures.is_empty(),
                "{run}: what it missed passed the gate on {system:?} off a runner GitHub hosts"
            );
        }
    }

    /// The repository this crate is in, as the gates walk it.
    fn repository() -> &'static std::path::Path {
        std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/.."))
    }

    /// A file's text, or nothing where it is not text and holds no prose.
    fn text_of(file: &std::path::Path) -> Option<String> {
        let bytes = std::fs::read(file)
            .unwrap_or_else(|error| panic!("`{}` is readable: {error}", file.display()));
        String::from_utf8(bytes).ok()
    }

    /// A file as [`passages`] names it: its path in the repository, or the
    /// whole of it where it is outside, as the workspace's `NOCTUA.md` is.
    fn named(file: &std::path::Path) -> String {
        file.strip_prefix(repository())
            .unwrap_or(file)
            .display()
            .to_string()
    }

    /// The workspace's `NOCTUA.md` as [`passages`] names it, where the
    /// workspace is above this repository.
    ///
    /// Nothing where it is not, as in a checkout of this repository
    /// alone, which is CI's.
    fn the_workspace_manual() -> Option<String> {
        crate::sections::workspace_of(repository())
            .map(|workspace| named(&workspace.join("NOCTUA.md")))
    }

    /// A line's words: the line trimmed, with a comment's marker taken out.
    fn words_of(line: &str) -> &str {
        let line = line.trim();
        ["//!", "///", "//", "#", "--"]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))
            .unwrap_or(line)
            .trim()
    }

    /// The repository's prose a passage at a time, with the file it is in.
    ///
    /// Read from every file the gates walk that is text, whatever its kind —
    /// Markdown, a workflow, a Rust source, a manifest or a catalog, a script,
    /// a migration, `xtask/mutants.py` — and from `NOCTUA.md` wherever the
    /// workspace is above this repository: each passage is its words in lower
    /// case, a comment's marker and a quote's backticks taken out and its
    /// lines joined, cut where a line holds nothing else and, in Markdown,
    /// where a list's item or a table's row begins.
    fn passages() -> Vec<(String, String)> {
        let root = repository();
        let mut files = Vec::new();
        crate::gates::walk(root, &mut |path| files.push(path.to_path_buf()))
            .expect("the repository is walked");
        files.extend(
            crate::sections::workspace_of(root).map(|workspace| workspace.join("NOCTUA.md")),
        );
        let mut found = Vec::new();
        for file in files {
            let Some(text) = text_of(&file) else {
                continue;
            };
            let markdown = file.extension().is_some_and(|extension| extension == "md");
            let named = named(&file);
            let mut passage: Vec<&str> = Vec::new();
            for line in text.lines().chain([""]) {
                let words = words_of(line);
                let begins = markdown
                    && ["- ", "* ", "| "]
                        .iter()
                        .any(|item| words.starts_with(item));
                if (words.is_empty() || begins) && !passage.is_empty() {
                    let joined = passage.join(" ").replace('`', "").to_lowercase();
                    found.push((named.clone(), joined));
                    passage.clear();
                }
                if !words.is_empty() {
                    passage.push(words);
                }
            }
        }
        found
    }

    /// Every file the walk reaches that holds a word is read for its passages.
    ///
    /// **The manual says the two guards below read every passage of the
    /// tree's prose**, and they read Markdown, workflows and Rust sources
    /// alone, while the comments of `xtask/mutants.py` — which describe the
    /// same exception — of the manifests and catalogs, of the scripts and of
    /// the migrations went unread, and a copy of either
    /// claim left behind there would have passed both. So every file the
    /// walk reaches that is text is read, whatever its kind, and one of each
    /// of those kinds is among what was read, so a walk that reaches none of
    /// them fails rather than passes.
    ///
    /// **And `NOCTUA.md`, which the walk never reaches.** The manual says the
    /// two read it where the workspace is above, and §12.10 writes the claim;
    /// yet the line that adds it to what is read could go with every test
    /// passing, and a stale copy planted in it passed both guards. So where
    /// the workspace is above, its `NOCTUA.md` is among what was read.
    #[test]
    fn every_file_of_the_tree_holding_a_word_is_read_for_its_passages() {
        let root = repository();
        let read: std::collections::BTreeSet<String> =
            passages().into_iter().map(|(file, _)| file).collect();
        let mut unread = Vec::new();
        crate::gates::walk(root, &mut |path| {
            let named = named(path);
            if text_of(path).is_some_and(|text| text.lines().any(|line| !words_of(line).is_empty()))
                && !read.contains(&named)
            {
                unread.push(named);
            }
        })
        .expect("the repository is walked");
        unread.extend(the_workspace_manual().filter(|manual| !read.contains(manual)));
        assert!(
            unread.is_empty(),
            "the walk reaches files holding words whose passages are not read, or the \
             workspace above has a `NOCTUA.md` they are not read from: {unread:?}"
        );
        for kind in [
            ".md", ".rs", ".yml", ".toml", ".py", ".sh", ".sql", ".cedar",
        ] {
            assert!(
                read.iter().any(|file| file.ends_with(kind)),
                "no `{kind}` file was read for its passages: {read:?}"
            );
        }
    }

    /// Every passage that says a real machine judges a hosted runner's rows
    /// says in it that the rows of macOS and Windows are judged by no gate.
    ///
    /// **This project runs that gate on Linux alone.** The claim is written
    /// wherever the exception is — the manual, CI's gate step, the table
    /// above, `ui::unheld` and `NOCTUA.md §12.10` — and it was corrected in
    /// all of them but `ui::unheld`, which went on saying that a real
    /// machine's gate judges a hosted runner's row, as though one did on every
    /// system. So a passage naming a real machine where a runner is hosted
    /// says the words the corrected ones share, that the rows of macOS and
    /// Windows are judged by no gate until a Mac or a Windows machine runs it;
    /// and each text known to say it is read — `NOCTUA.md §12.10` among them
    /// where the workspace is above, though the walk never reaches it — so a
    /// walk that reaches none of them fails rather than passes.
    #[test]
    fn every_passage_saying_a_real_machine_judges_the_rows_says_no_gate_judges_macos_and_windows() {
        let (claim, hosted, owed) = ("real machine", "host", "judged by no gate");
        let mut saying = std::collections::BTreeSet::new();
        for (file, passage) in passages() {
            if let Some(at) = passage.find(claim)
                && passage.contains(hosted)
            {
                let from = passage[..at]
                    .char_indices()
                    .rev()
                    .nth(200)
                    .map_or(0, |(from, _)| from);
                assert!(
                    passage.contains(owed),
                    "`{file}` says a real machine judges a hosted runner's rows, and not that \
                     the rows of macOS and Windows are judged by no gate until a Mac or a \
                     Windows machine runs it: …{}",
                    &passage[from..]
                );
                saying.insert(file);
            }
        }
        for written in ["AGENTS.md", "ci.yml", "bench.rs", "ui.rs"] {
            assert!(
                saying.iter().any(|file| file.ends_with(written)),
                "no passage of `{written}` was found saying who judges a hosted runner's rows, \
                 so the walk did not read it: {saying:?}"
            );
        }
        if let Some(manual) = the_workspace_manual() {
            assert!(
                saying.contains(&manual),
                "the workspace is above, and no passage of `{manual}` was found saying who \
                 judges a hosted runner's rows, as §12.10 does, so it was not read: {saying:?}"
            );
        }
    }

    /// What a hosted runner says not applicable is named where a sentence says
    /// it, and never pointed at.
    ///
    /// **It is the table's rows that missed**, and a word like `these` before
    /// it names whatever list stands nearest:
    /// a list of targets judged on the runner and not written, put in front
    /// of one such sentence, changed what it said with no word of it
    /// touched. So in every passage of the repository's prose the four words
    /// before a verb of saying followed by `not applicable` are none of
    /// `these`, `those`, `they` and `them`; and the texts known to say it are
    /// each read, `NOCTUA.md §12.10` among them where the workspace is above.
    #[test]
    fn what_a_hosted_runner_says_not_applicable_is_named_and_never_pointed_at() {
        let pointing = ["these", "those", "they", "them"];
        let mut saying = std::collections::BTreeSet::new();
        for (file, passage) in passages() {
            let words: Vec<&str> = passage
                .split_whitespace()
                .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))
                .collect();
            for (at, three) in words.windows(3).enumerate() {
                let [verb, "not", "applicable"] = three else {
                    continue;
                };
                if !["said", "says", "say"].contains(verb) {
                    continue;
                }
                let before = &words[at.saturating_sub(4)..at];
                assert!(
                    !before.iter().any(|word| pointing.contains(word)),
                    "`{file}` points at what is {verb} not applicable with {before:?} rather \
                     than naming it: …{}…",
                    words[at.saturating_sub(24)..(at + 12).min(words.len())].join(" ")
                );
                saying.insert(file.clone());
            }
        }
        for written in ["AGENTS.md", "bench.rs"] {
            assert!(
                saying.iter().any(|file| file.ends_with(written)),
                "no passage of `{written}` was found saying what is not applicable, so the \
                 walk did not read it: {saying:?}"
            );
        }
        if let Some(manual) = the_workspace_manual() {
            assert!(
                saying.contains(&manual),
                "the workspace is above, and no passage of `{manual}` was found saying what is \
                 not applicable, as §12.10 does, so it was not read: {saying:?}"
            );
        }
    }

    /// The hosted runs of the gate the table was read across, by their
    /// commits: each commit, and how many of its push runs and of its pull
    /// request's runs were read, each on every system.
    ///
    /// A push run and a pull request's of each, and a second pull request's
    /// of 802c6b9: its pull request was edited once both had run, and an
    /// edit runs the gate again (`.github/workflows/ci.yml`). And a push run
    /// alone of c241ec0, a merge into `dev`, which no pull request ran.
    const HOSTED_RUNS_READ: [(&str, usize, usize); 13] = [
        ("2d0a333", 1, 1),
        ("2f4973f", 1, 1),
        ("9bf24ef", 1, 1),
        ("3ac3345", 1, 1),
        ("81590e0", 1, 1),
        ("ab76cb9", 1, 1),
        ("016c42f", 1, 1),
        ("f19e4e6", 1, 1),
        ("e363a44", 1, 1),
        ("802c6b9", 1, 2),
        ("cdccd85", 1, 1),
        ("d46c634", 1, 1),
        ("c241ec0", 1, 0),
    ];

    /// How many runs of [`HOSTED_RUNS_READ`] were read on each system.
    fn runs_read_a_system() -> usize {
        HOSTED_RUNS_READ
            .iter()
            .map(|(_, push, pull)| push + pull)
            .sum()
    }

    /// Whether `listed` names every commit of [`HOSTED_RUNS_READ`].
    fn lists_every_commit_read(listed: &[&str]) -> bool {
        HOSTED_RUNS_READ
            .iter()
            .all(|(commit, ..)| listed.contains(commit))
    }

    /// The push runs and the pull request's runs read of `word`, where it is
    /// a commit of [`HOSTED_RUNS_READ`].
    fn runs_read_of(word: &str) -> Option<(usize, usize)> {
        HOSTED_RUNS_READ
            .iter()
            .find(|(commit, ..)| *commit == word)
            .map(|(_, push, pull)| (*push, *pull))
    }

    /// A passage's words, as the guards on the prose match them.
    ///
    /// Split at white space, each trimmed of what is neither a letter, a
    /// digit nor an apostrophe.
    fn words(passage: &str) -> Vec<&str> {
        passage
            .split_whitespace()
            .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric() && c != '\''))
            .collect()
    }

    /// The number `word` writes, as this tree's prose writes one.
    ///
    /// Two to ninety-nine — `sixteen`, `twenty-two` — or none: `one` is as
    /// often a pronoun as a count.
    fn number(word: &str) -> Option<usize> {
        /// The numbers below twenty, each at its own place.
        const ONES: [&str; 20] = [
            "zero",
            "one",
            "two",
            "three",
            "four",
            "five",
            "six",
            "seven",
            "eight",
            "nine",
            "ten",
            "eleven",
            "twelve",
            "thirteen",
            "fourteen",
            "fifteen",
            "sixteen",
            "seventeen",
            "eighteen",
            "nineteen",
        ];
        /// The tens from twenty, each at the place of its tens.
        const TENS: [&str; 10] = [
            "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
        ];
        if let Some(at) = ONES.iter().position(|one| *one == word) {
            return (at >= 2).then_some(at);
        }
        let (tens, ones) = word
            .split_once('-')
            .map_or((word, None), |(tens, ones)| (tens, Some(ones)));
        let tens = TENS
            .iter()
            .position(|ten| !ten.is_empty() && *ten == tens)?;
        match ones {
            None => Some(tens * 10),
            Some(ones) => ONES[1..10]
                .iter()
                .position(|one| *one == ones)
                .map(|at| tens * 10 + at + 1),
        }
    }

    /// The numbers the prose writes are read as it writes them.
    #[test]
    fn a_count_is_read_as_the_prose_writes_it() {
        for (word, read) in [
            ("two", Some(2)),
            ("eight", Some(8)),
            ("fourteen", Some(14)),
            ("sixteen", Some(16)),
            ("nineteen", Some(19)),
            ("twenty", Some(20)),
            ("twenty-two", Some(22)),
            ("ninety-nine", Some(99)),
            ("one", None),
            ("zero", None),
            ("twenty-ten", None),
            ("-two", None),
            ("system", None),
            ("16", None),
        ] {
            assert_eq!(number(word), read, "{word}");
        }
    }

    /// What a row counts beside the runs it quotes.
    ///
    /// Each is in the words that name it: the cold starts of a run, the
    /// probes run beside the gate and the machines a runner hands out.
    const COUNTED_BESIDE_RUNS: [&str; 3] = ["cold starts", "probes", "machines"];

    /// What `measured`, a row's account of the runs it was written from,
    /// says of a CI run without naming it by its commit, if anything.
    ///
    /// Each `run` or `runs` it says is followed by `of` and the commits of
    /// the runs. Each count it writes in words, from two as [`number`] reads
    /// one, and each `those` or `these`, is followed by what it counts, past
    /// `ci`, `hosted`, `push`, `pull`, `request's` and `requests'`: by `run`
    /// or `runs`, or straight by `of`, and the commits of the runs, a count of
    /// them the runs [`HOSTED_RUNS_READ`] gives the commits named — their push
    /// runs and their pull requests' both, or only those where it counts only
    /// push runs or only pull requests'; by `of them`, or `of` and a count
    /// with or without `the`, a part of a whole; or by one of
    /// [`COUNTED_BESIDE_RUNS`]. So `in the eight before them` and `in those
    /// before them` are refused as `in the eight CI runs before them` is, and
    /// it names one run by its commit.
    fn what_quotes_a_run_unnamed(measured: &str) -> Option<String> {
        /// The words that may stand between a count and the runs it counts.
        const QUALIFYING: [&str; 6] = ["ci", "hosted", "push", "pull", "request's", "requests'"];
        let measured = measured.to_lowercase();
        let words = words(&measured);
        let around = |at: usize| words[at.saturating_sub(6)..(at + 10).min(words.len())].join(" ");
        let named = |of: usize| -> Vec<(usize, usize)> {
            if words.get(of) != Some(&"of") {
                return Vec::new();
            }
            words[of + 1..]
                .iter()
                .take_while(|word| **word == "and" || runs_read_of(word).is_some())
                .filter_map(|word| runs_read_of(word))
                .collect()
        };
        let mut quoted = false;
        for (at, word) in words.iter().enumerate() {
            if matches!(*word, "run" | "runs") {
                if named(at + 1).is_empty() {
                    return Some(format!(
                        "quotes runs without naming each by its commit: …{}…",
                        around(at)
                    ));
                }
                quoted = true;
                continue;
            }
            let count = number(word);
            if count.is_none() && !matches!(*word, "those" | "these") {
                continue;
            }
            let qualified = words[at + 1..]
                .iter()
                .take_while(|word| QUALIFYING.contains(*word))
                .count();
            let next = at + 1 + qualified;
            let runs = matches!(words.get(next), Some(&("run" | "runs")));
            let commits = named(next + usize::from(runs));
            if !commits.is_empty() {
                quoted = true;
                let between = &words[at + 1..next];
                let (push, pull) = (between.contains(&"push"), between.contains(&"pull"));
                let read: usize = commits
                    .iter()
                    .map(|(pushed, pulled)| match (push, pull) {
                        (true, false) => *pushed,
                        (false, true) => *pulled,
                        _ => pushed + pulled,
                    })
                    .sum();
                if let Some(count) = count.filter(|count| *count != read) {
                    return Some(format!(
                        "counts {count} runs where the runs read of the commits it names are \
                         {read}, their push runs and their pull requests' where it counts both: \
                         …{}…",
                        around(at)
                    ));
                }
                continue;
            }
            if runs {
                // The `run` or `runs` after it says what is missing.
                continue;
            }
            let part = words.get(next) == Some(&"of")
                && words[next + 1..]
                    .iter()
                    .find(|word| **word != "the")
                    .is_some_and(|word| *word == "them" || number(word).is_some());
            let beside = COUNTED_BESIDE_RUNS.iter().any(|thing| {
                let thing: Vec<&str> = thing.split_whitespace().collect();
                words[next..].starts_with(&thing)
            });
            if !(part || beside) {
                return Some(format!(
                    "says `{word}` with no runs and commits after it, a part of a whole or a \
                     thing a row counts beside runs, so what it quotes goes unnamed: …{}…",
                    around(at)
                ));
            }
        }
        (!quoted).then(|| "names none of the runs it was written from by its commit".to_owned())
    }

    /// A row's account is refused each run it quotes without its commit,
    /// whatever word quotes it.
    ///
    /// **A count with nothing it counts after it quoted runs unseen**: `in
    /// the eight before them`, planted in the Windows registries row, passed
    /// a guard that found a quoted run by `run` or `runs` alone. So each
    /// plant below, written beside runs named as a row names them, is
    /// refused, and the ways the table's rows quote runs, parts of them and
    /// what else they count each pass.
    ///
    /// **And a commit's runs read are not always two**: an edit of 802c6b9's
    /// pull request ran the gate a third time, so `the two CI runs of
    /// 802c6b9` counts one run fewer than were read, and is refused, where a
    /// count held to twice the commits passed it.
    #[test]
    fn a_run_quoted_without_its_commit_is_refused_whatever_word_quotes_it() {
        let named = "15.0 ms in the four CI runs of 9bf24ef and 3ac3345, and 11.7 to 14.8";
        for plant in [
            "in the eight before them",
            "in those before them",
            "in these before them",
            "in eight of the others",
            "in the eight CI runs before them",
            "in the eight runs before them",
            "in the six CI runs of 2d0a333, 2f4973f, 9bf24ef and 3ac3345",
            "in the four push runs of 81590e0 and ab76cb9",
            "at its limit in three and past it in two",
            "for the four after it",
            "in the two CI runs of 802c6b9",
            "in the two push runs of 802c6b9",
            "in the three pull requests' runs of 802c6b9",
            "in the twenty CI runs of 2d0a333, 2f4973f, 9bf24ef, 3ac3345, 81590e0, ab76cb9, \
             016c42f, f19e4e6, e363a44 and 802c6b9",
        ] {
            assert!(
                what_quotes_a_run_unnamed(&format!("{named} {plant}")).is_some(),
                "{plant}"
            );
        }
        assert!(what_quotes_a_run_unnamed("1.3 to 2.2 s in two probes").is_some());
        assert_eq!(
            what_quotes_a_run_unnamed("18.0 and 16.0 ms in those of 2f4973f"),
            None
        );
        for passed in [
            "in the two push runs of 81590e0 and ab76cb9, 11.9 and 12.2 in the pull requests' runs \
             of 81590e0 and ab76cb9, and 12.0 in the eight CI runs of 2d0a333, 2f4973f, 9bf24ef \
             and 3ac3345 before them",
            "in those of 2f4973f, at its limit in three of them and past it in two of them",
            "for the first of five cold starts, in eleven of the twenty cold starts, against three \
             of twenty cold starts in two probes on the slower of the two machines",
            "in the three CI runs of 802c6b9, in the two pull requests' runs of 802c6b9 and in the \
             push run of 802c6b9",
            "in the twenty-one CI runs of 2d0a333, 2f4973f, 9bf24ef, 3ac3345, 81590e0, ab76cb9, \
             016c42f, f19e4e6, e363a44 and 802c6b9",
        ] {
            assert_eq!(
                what_quotes_a_run_unnamed(&format!("{named} {passed}")),
                None,
                "{passed}"
            );
        }
    }

    /// The hosted runs the table was read across are counted alike wherever
    /// a passage counts them, and named alike wherever one lists them.
    ///
    /// **`NOCTUA.md §12.10` went on counting eight runs to a system** once
    /// the table and the manual counted fourteen, and two of the table's rows
    /// went on counting four runs from the moment every face was asked for at
    /// once when ten had followed it: a count of runs, written once, ages
    /// with every run after it. So every passage that counts the runs read a
    /// system — a
    /// number of them followed by `a system` — counts the runs
    /// [`HOSTED_RUNS_READ`] gives its commits, a push run and a pull
    /// request's of each but c241ec0's push run alone, and a second pull
    /// request's of 802c6b9; a list of
    /// runs between that count and the next dash names every one of them;
    /// no passage counts runs since a moment rather than naming them; and
    /// **every such count is bounded by its commits** — a list after it, or
    /// the first and the last of them in the twelve words before it — and
    /// never said as every run there has been, `so far` or `every` run, one
    /// or such run before it, which the runs of the commit that wrote such a
    /// count made false as soon as they ended; and
    /// each text known to count them is read — the manual, the table and,
    /// where the workspace is above, `NOCTUA.md §12.10`.
    ///
    /// **And a row of the table quoted the eight CI runs before them**, by
    /// count alone, while the guard asked only that a row name one run read;
    /// held then at each `run` or `runs`, a row could still quote them as
    /// `the eight before them`. So in every row each `run` or `runs` is
    /// followed by `of` and the commits of the runs, and each count from two
    /// written in words and each `those` or `these` by what it counts: runs
    /// and their commits, a count of them the runs read of the commits named,
    /// or of their push runs or their pull requests' alone where it counts
    /// only those; a part of a whole, `of them` or `of` and a count; or a
    /// thing a row counts beside runs ([`what_quotes_a_run_unnamed`]).
    #[test]
    fn the_hosted_runs_read_are_counted_and_named_alike_everywhere() {
        let runs = runs_read_a_system();
        let mut counting = std::collections::BTreeSet::new();
        for (file, passage) in passages() {
            let tokens: Vec<&str> = passage.split_whitespace().collect();
            let words = words(&passage);
            let around =
                |at: usize| words[at.saturating_sub(12)..(at + 24).min(words.len())].join(" ");
            for (at, word) in words.iter().enumerate() {
                let Some(count) = number(word) else {
                    continue;
                };
                let after = |by: usize| words.get(at + by).copied();
                if (after(1), after(2)) == (Some("a"), Some("system")) {
                    assert_eq!(
                        count,
                        runs,
                        "`{file}` counts {count} hosted runs read a system, where {runs} were: \
                         …{}…",
                        around(at)
                    );
                    let listed: Vec<&str> = words[at + 3..]
                        .iter()
                        .zip(&tokens[at + 3..])
                        .take_while(|(_, token)| **token != "—")
                        .map(|(word, _)| *word)
                        .filter(|word| runs_read_of(word).is_some())
                        .collect();
                    assert!(
                        listed.is_empty() || lists_every_commit_read(&listed),
                        "`{file}` lists the hosted runs read as {listed:?}, where they are \
                         {HOSTED_RUNS_READ:?}: …{}…",
                        around(at)
                    );
                    let before = &words[at.saturating_sub(12)..at];
                    let ever = before.windows(2).any(|two| {
                        two == ["so", "far"]
                            || (two[0] == "every"
                                && ["run", "runs", "such", "one", "hosted", "ci"].contains(&two[1]))
                    });
                    assert!(
                        !ever,
                        "`{file}` counts the hosted runs read as every run there has been, which \
                         the runs of the commit that writes it make false once they end, rather \
                         than bounding them by their commits: …{}…",
                        around(at)
                    );
                    let (first, last) = (
                        HOSTED_RUNS_READ[0].0,
                        HOSTED_RUNS_READ[HOSTED_RUNS_READ.len() - 1].0,
                    );
                    assert!(
                        !listed.is_empty() || (before.contains(&first) && before.contains(&last)),
                        "`{file}` counts the hosted runs read a system without naming them by \
                         their commits — every one in a list after the count, or the first, \
                         {first}, and the last, {last}, before it: …{}…",
                        around(at)
                    );
                    counting.insert(file.clone());
                }
                let by = if matches!(after(1), Some("ci" | "hosted")) {
                    2
                } else {
                    1
                };
                let since_a_moment =
                    matches!(after(by), Some("runs" | "run")) && after(by + 1) == Some("since");
                assert!(
                    !since_a_moment,
                    "`{file}` counts runs since a moment, which ages with every run after it, \
                     rather than naming them by their commits: …{}…",
                    around(at)
                );
            }
        }
        for row in &UNHELD_ON_A_HOSTED_RUNNER {
            let unnamed = what_quotes_a_run_unnamed(row.measured);
            assert!(
                unnamed.is_none(),
                "{row:?} {}",
                unnamed.as_deref().unwrap_or_default()
            );
        }
        for written in ["AGENTS.md", "bench.rs"] {
            assert!(
                counting.iter().any(|file| file.ends_with(written)),
                "no passage of `{written}` was found counting the hosted runs read, so the \
                 walk did not read it: {counting:?}"
            );
        }
        if let Some(manual) = the_workspace_manual() {
            assert!(
                counting.contains(&manual),
                "the workspace is above, and no passage of `{manual}` was found counting the \
                 hosted runs read, as §12.10 does, so it was not read: {counting:?}"
            );
        }
    }

    /// Claims measured false, each in the words it was written in, and what
    /// measured it false; the one passage of the tree that holds them.
    const REFUTED: [(&str, &str); 27] = [
        (
            "first drawing is done",
            "a window is said ready once its page says it drew, which the hosted macOS runner \
             measured said before the window drew in 50 of 120 reopenings after a crash \
             (`nc_desktop::page::DREW`)",
        ),
        ("its first drawing done", "the same word, the same runs"),
        (
            "has drawn a frame with every typeface",
            "the same word, the same runs",
        ),
        ("first drawing was done", "the same word, the same runs"),
        ("waits for no first drawing", "the same word, the same runs"),
        (
            "no drawing still to be made",
            "the same word, the same runs",
        ),
        ("webview has already drawn", "the same word, the same runs"),
        ("webview has drawn already", "the same word, the same runs"),
        (
            "the first of them drawn by then",
            "the same word, the same runs",
        ),
        ("the first has been drawn", "the same word, the same runs"),
        (
            "first show is then in time",
            "the benchmark missed that reopening's 95th percentile on the hosted macOS runner \
             in every run of 81590e0 to f19e4e6",
        ),
        ("said ready only once drawn", "the same word, the same runs"),
        (
            "each with its root in the code fixed since",
            "the second root of that reopening on macOS was not fixed in any run of 81590e0 to \
             f19e4e6",
        ),
        (
            "fix no hosted run has measured yet",
            "eight hosted runs measured it, of 81590e0, ab76cb9, 016c42f and f19e4e6",
        ),
        (
            "registries step on windows in the push runs of the first two",
            "the push run of ab76cb9 said it not applicable, a row since that of 81590e0 \
             (job 143204030009), and only that of 81590e0 missed it unwritten (job 143136253263)",
        ),
        (
            "did in the push runs of 81590e0 and ab76cb9",
            "the same two jobs",
        ),
        (
            "main window meanwhile",
            "`nc_platform::macos::in_sight_again` reads whether the window is the key or the \
             main one as it is put away, and at no moment before",
        ),
        ("main one while out of sight", "the same reading"),
        (
            "dev-dependencies would bring the feature back",
            "no dev-dependency of `nc-daemon` or `nc-cli` turns on `nc-platform`'s `webview` \
             (`cargo tree -e features,normal,dev,build -i nc-platform --target all`)",
        ),
        (
            "came 15 to 588 ms after the window was drawn out of sight",
            "the probe that measured it, of commit 04a151f in run 46877393205, asked for the \
             repaint as the window was drawn out of sight, and its completion came before the \
             page's word in some reopenings, at 15.3 ms against a word at 262.9 in one; the \
             window that ships asks for it at that word",
        ),
        (
            "measured past the numbers those rows say on macos",
            "the runs of 81590e0, ab76cb9, 016c42f and f19e4e6 measured some of them within \
             their rows' numbers: on macOS a cold start at 2.41 s against 3.97, a filter step \
             at 19 ms against 25, a registries step at 21 against 26, a key at 17 against 18 \
             and a focus change at 17 against 17, and on Windows first cold starts at 3.04 to \
             3.82 s against 3.90",
        ),
        (
            "measured past them too on macos",
            "the runs of e363a44 measured on macOS a filter step at 24 ms against its row's 25, \
             a key at 17 against 18 and a focus change at 17 against 17",
        ),
        (
            "a registries step at 19 to 39 ms",
            "the push run of f19e4e6 measured on macOS a filter step at 19 ms and a registries \
             step at 21, within the 25 and 26 their rows say",
        ),
        (
            "each window loaded 107 ms before that command",
            "in the second pull request's run of 802c6b9 the eleventh reopening after a crash \
             loaded 108.1 ms before the Leader's command, at 625.9 against 734.0, and the eighth \
             107.1, at 624.1 against 731.2 (job 143992699214)",
        ),
        (
            "each hosted run read for the table that missed a target no row wrote",
            "the eight runs of 81590e0, ab76cb9, 016c42f and f19e4e6 missed the reopening after \
             a crash on macOS while no row wrote it, at 1017.8 ms at the 95th percentile in the \
             push run of 81590e0 (job 143136253066), its root in the code; and the push run of \
             2d0a333 missed macOS's cold start, key, filter and registries steps before any row \
             was written (job 141530634990); `MISSED_UNWRITTEN` holds neither",
        ),
        (
            "missed while no row wrote it is said not applicable",
            "the same runs: the reopening after a crash on macOS is judged there, never said \
             not applicable",
        ),
        (
            "as each earlier run's that reopened the table",
            "the same runs: a run that misses a target not written reopens the table, and the \
             eight of 81590e0, ab76cb9, 016c42f and f19e4e6 did with a root in the code, which \
             was fixed; only a miss a row was written from is held to pass the hosted runner",
        ),
    ];

    /// No passage says a claim measured false.
    ///
    /// **A claim corrected in one text lived on in the others**: that a
    /// window said ready has drawn, written in the window's docs, its
    /// suite, the manual and `NOCTUA.md §12.10` after the hosted runs
    /// measured otherwise, and corrected in one doc block beside a paragraph
    /// still saying it. So no passage of the tree's prose — and of
    /// `NOCTUA.md` where the workspace is above — says one of [`REFUTED`] in
    /// the words it was written in, its emphasis taken out; the table is the
    /// one passage that holds them, and is read.
    #[test]
    fn no_passage_says_a_claim_measured_false() {
        // Built here, so that this line is not the table's own words.
        let table = format!("const {}: [", "refuted");
        let mut tables = 0;
        for (file, passage) in passages() {
            if file.ends_with("bench.rs") && passage.contains(&table) {
                tables += 1;
                continue;
            }
            let passage = passage.replace('*', "");
            for (claim, why) in REFUTED {
                assert!(
                    !passage.contains(claim),
                    "`{file}` says that {claim}, which was measured false: {why}"
                );
            }
        }
        assert_eq!(
            tables, 1,
            "the table of claims measured false is not read as one passage of its own"
        );
    }

    /// The words a passage names each scenario's target by.
    ///
    /// **Words no other row's account says**: a show was named by `show`
    /// alone, which the Windows account's registries step says of the shows
    /// of its push run, so an account that left the show's row out passed.
    const NAMED_BY: [(&str, &str); 8] = [
        ("cold", "cold start"),
        ("show", "a show at"),
        ("reopen", "a reopening at"),
        ("key", "key"),
        ("filter", "filter step"),
        ("registries", "registries step"),
        ("focus", "focus change"),
        ("crash", "reopening after a crash"),
    ];

    /// Whether `account` says `named`, word for word, each word once or
    /// more: `cold starts` says a cold start, and `keyboard` no key.
    fn says(account: &str, named: &str) -> bool {
        let named: Vec<&str> = named.split(' ').collect();
        words(account).windows(named.len()).any(|said| {
            said.iter()
                .zip(&named)
                .all(|(said, word)| said == word || said.strip_suffix('s') == Some(word))
        })
    }

    /// Every account of what a hosted runner cannot hold names every target
    /// written for it.
    ///
    /// **`NOCTUA.md §12.10` named a cold start and a filter step for the
    /// hosted Windows runner** after the table wrote its registries step
    /// too. So every sentence that says what a hosted runner of a system
    /// names — from `hosted <system> runner` to the next such words or the
    /// sentence's end, holding `names` — and every one of the manual's
    /// account beside the table, from the system's name in bold, names each
    /// row written for that system by the words its scenario is said with;
    /// and the manual, and `NOCTUA.md` where the workspace is above, hold
    /// such an account of each system the table writes a row for.
    #[test]
    fn every_account_of_a_hosted_runner_names_every_target_written_for_it() {
        let systems = [
            (nc_platform::clipboard::System::Linux, "linux"),
            (nc_platform::clipboard::System::MacOs, "macos"),
            (nc_platform::clipboard::System::Windows, "windows"),
        ];
        let mut accounts = std::collections::BTreeSet::new();
        for (file, passage) in passages() {
            let besides = passage.contains("bench::unheld_on_a_hosted_runner");
            let mut starts: Vec<(usize, usize, bool)> = Vec::new();
            for (index, (_, word)) in systems.iter().enumerate() {
                for (at, _) in passage.match_indices(&format!("hosted {word} runner")) {
                    starts.push((at, index, false));
                }
                if besides {
                    for (at, _) in passage.match_indices(&format!("**{word}**")) {
                        starts.push((at, index, true));
                    }
                }
            }
            starts.sort_unstable();
            for (nth, &(at, index, bold)) in starts.iter().enumerate() {
                let next = starts
                    .get(nth + 1)
                    .map_or(passage.len(), |(next, ..)| *next);
                let sentence = passage[at..]
                    .find(". ")
                    .map_or(passage.len(), |end| at + end);
                let account = &passage[at..next.min(sentence)];
                if !bold && !words(account).contains(&"names") {
                    continue;
                }
                let (system, word) = systems[index];
                for row in UNHELD_ON_A_HOSTED_RUNNER
                    .iter()
                    .filter(|row| row.system == system)
                {
                    let Some((_, named)) = NAMED_BY
                        .iter()
                        .find(|(scenario, _)| *scenario == row.scenario)
                    else {
                        panic!("no words name the scenario `{}`", row.scenario);
                    };
                    assert!(
                        says(account, named),
                        "`{file}` says what the hosted {word} runner cannot hold and leaves out \
                         its `{}` row, which the table writes for it and a passage names by \
                         `{named}`: {account}",
                        row.scenario
                    );
                }
                accounts.insert((file.clone(), word));
            }
        }
        let mut texts = vec!["AGENTS.md".to_owned()];
        texts.extend(the_workspace_manual());
        for text in texts {
            for (system, word) in systems {
                if UNHELD_ON_A_HOSTED_RUNNER
                    .iter()
                    .any(|row| row.system == system)
                {
                    assert!(
                        accounts.contains(&(text.clone(), word)),
                        "no account in `{text}` says what the hosted {word} runner cannot hold, \
                         so it was not read: {accounts:?}"
                    );
                }
            }
        }
    }

    /// A time is said at the tenth of a millisecond at or above it, so one
    /// past a target is never said as its limit, and one at the limit is
    /// said as it.
    #[test]
    fn a_time_past_its_target_is_never_said_as_its_limit() {
        let past = judged(&taken(1_000, 4, Some(("filter", 15_050))), &every(4)).expect("judged");
        assert!(!past[8].held(), "{:?}", past[8]);
        assert_eq!(
            said(&past[8]),
            "filter p95 16.1 ms, past 16.0 ms — 4 sample(s), 16.1 ms to 16.1 ms"
        );
        let at = judged(&taken(1_000, 4, Some(("filter", 15_000))), &every(4)).expect("judged");
        assert!(at[8].held(), "{:?}", at[8]);
        assert_eq!(
            said(&at[8]),
            "filter p95 16.0 ms, within 16.0 ms — 4 sample(s), 16.0 ms to 16.0 ms"
        );
        for (microseconds, tenths) in [
            (0, "0.0"),
            (1, "0.1"),
            (100, "0.1"),
            (101, "0.2"),
            (16_000, "16.0"),
            (16_001, "16.1"),
            (16_050, "16.1"),
            (16_099, "16.1"),
            (16_100, "16.1"),
            (2_000_000, "2000.0"),
        ] {
            assert_eq!(super::tenths(microseconds), tenths, "{microseconds} µs");
        }
    }

    /// `rows` as the suite writes its phases, under their first line and
    /// their header.
    fn phases(rows: &[&str]) -> String {
        let mut text = format!("{PHASES_SAY}\n{PHASES_HEADER}\n");
        for row in rows {
            text.push_str(row);
            text.push('\n');
        }
        text
    }

    /// Each cold start's and each reopening after a crash's phases are read
    /// as the suite writes them, and said a sample to a line, in the order
    /// taken, each phase in milliseconds to the tenth at or above it from
    /// what the scenario's samples are measured from.
    #[test]
    fn where_a_samples_time_went_is_said_a_sample_to_a_line() {
        let text = phases(&[
            "cold\t1\tanswered\t136200",
            "cold\t1\tstore\t1571300",
            "cold\t1\tkernel\t1815000",
            "cold\t1\tstart\t140450",
            "cold\t1\tmade\t520300",
            "cold\t1\tloaded\t780200",
            "cold\t1\ttapped\t1815600",
            "cold\t1\tshown\t2470000",
            "cold\t1\tframed\t2651000",
            "crash\t1\tstart\t25100",
            "crash\t1\tmade\t1210000",
            "crash\t1\tloaded\t1480000",
            "crash\t1\tunseen\t1480900",
            "crash\t1\tdrew\t1601200",
            "crash\t1\trepainted\t2350400",
            "crash\t1\tseen\t2350500",
            "crash\t1\ttapped\t2450000",
            "crash\t1\tshown\t2451000",
            "crash\t1\tframed\t2490000",
            "cold\t2\tanswered\t90000",
            "cold\t2\tframed\t400000",
        ]);
        let counted = [("cold", 2), ("show", 9), ("crash", 1)];
        let read = read_phases(&text, &counted).expect("read");
        assert_eq!(
            read.iter()
                .map(|(scenario, number, phases)| (scenario.as_str(), *number, phases.len()))
                .collect::<Vec<_>>(),
            [("cold", 1, 9), ("crash", 1, 10), ("cold", 2, 2)]
        );
        assert_eq!(
            phases_said(&read),
            [
                "cold 1, in ms from the daemon's start: answered 136.2, store 1571.3, kernel \
                 1815.0, start 140.5, made 520.3, loaded 780.2, tapped 1815.6, shown 2470.0, \
                 framed 2651.0",
                "crash 1, in ms from the end of the window killed before it: start 25.1, made \
                 1210.0, loaded 1480.0, unseen 1480.9, drew 1601.2, repainted 2350.4, seen \
                 2350.5, tapped 2450.0, shown 2451.0, framed 2490.0",
                "cold 2, in ms from the daemon's start: answered 90.0, framed 400.0",
            ]
        );
    }

    /// The phases are refused in any other shape than the suite writes them,
    /// naming the line, and where a scenario holds another count of samples
    /// than the benchmark takes.
    #[test]
    fn the_phases_are_read_in_one_shape_alone() {
        let counted = [("cold", 1), ("crash", 1)];
        let one = ["cold\t1\tanswered\t1", "crash\t1\tstart\t1"];
        assert!(read_phases(&phases(&one), &counted).is_ok());
        for (text, said) in [
            ("cold\t1\tanswered\t1\n".to_owned(), "does not open"),
            (
                format!("{PHASES_SAY}\nscenario\tsample\tmicroseconds\n"),
                "does not open",
            ),
            (
                format!("# other phases\n{PHASES_HEADER}\ncold\t1\tanswered\t1\n"),
                "does not open",
            ),
            (phases(&["cold\t1\tanswered"]), "four fields"),
            (phases(&["cold\t1\tanswered\t1\t1"]), "four fields"),
            (phases(&["show\t1\tanswered\t1"]), "phases are not written"),
            (phases(&["cold\t1\tbegun\t1"]), "no phase"),
            (phases(&["cold\t1\tanswered\t1.5"]), "not microseconds"),
            (phases(&["cold\t1\tanswered\t-1"]), "not microseconds"),
            (phases(&["cold\t1\tanswered\t"]), "not microseconds"),
            (phases(&["cold\t1\tanswered\t99999999999999999999"]), "took"),
            (phases(&["cold\t2\tanswered\t1"]), "the next is 1"),
            (
                phases(&["cold\t1\tloaded\t1", "cold\t1\tmade\t1"]),
                "after a phase it comes before",
            ),
            (
                phases(&["cold\t1\tmade\t1", "cold\t1\tmade\t2"]),
                "after a phase it comes before",
            ),
            (
                phases(&[
                    "cold\t1\tmade\t1",
                    "crash\t1\tmade\t1",
                    "cold\t1\tframed\t1",
                ]),
                "the next is 2",
            ),
            (
                phases(&["crash\t1\tstart\t1"]),
                "holds the phases of 0 sample(s) of `cold`",
            ),
            (
                phases(&[
                    "cold\t1\tstart\t1",
                    "cold\t2\tstart\t1",
                    "crash\t1\tstart\t1",
                ]),
                "holds the phases of 2 sample(s) of `cold`, and the benchmark takes 1",
            ),
        ] {
            let refused = read_phases(&text, &counted).expect_err(said);
            assert!(refused.contains(said), "{said}: {refused}");
        }
    }

    /// A target missed has its scenario's samples said, every one, in the
    /// order the suite took them, `-` for one nothing answered, a scenario
    /// once however many of its targets it missed, twenty to a line; and a
    /// run whose every target held says none.
    #[test]
    fn a_missed_target_says_its_samples_in_the_order_taken() {
        let held = taken(1_000, 3, None);
        assert_eq!(
            missed_samples(&judged(&held, &every(3)).expect("judged"), &held),
            Vec::<String>::new()
        );
        let mut crashed = taken(1_000, 3, None);
        crashed.retain(|(scenario, _)| scenario != "crash");
        crashed.push(("crash".to_owned(), vec![Some(250_000), Some(9_050), None]));
        assert_eq!(
            missed_samples(&judged(&crashed, &every(3)).expect("judged"), &crashed),
            ["crash samples 1 to 3, in the order taken, in ms: 250.0 9.1 -"],
            "both of the crash's targets missed, and its samples said once"
        );
        let mut slow = taken(1_000, 45, None);
        slow.retain(|(scenario, _)| scenario != "filter");
        slow.push((
            "filter".to_owned(),
            (1..=45).map(|at| Some(at * 1_000)).collect(),
        ));
        let lines = missed_samples(&judged(&slow, &every(45)).expect("judged"), &slow);
        assert_eq!(lines.len(), 3, "{lines:?}");
        assert!(
            lines[0].starts_with("filter samples 1 to 20, in the order taken, in ms: 1.0 2.0 "),
            "{lines:?}"
        );
        assert_eq!(
            lines[2],
            "filter samples 41 to 45, in the order taken, in ms: 41.0 42.0 43.0 44.0 45.0"
        );
    }
}
