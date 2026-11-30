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
/// `held` or `missed` — set apart by tabs.
pub(crate) fn summary(judged: &[Judged]) -> String {
    let mut text = format!("{SUMMARY_SAY}\n{SUMMARY_HEADER}\n");
    for one in judged {
        let measured = one
            .measured
            .map_or_else(|| "-".to_owned(), |measured| measured.to_string());
        let row = [
            one.target.scenario.to_owned(),
            one.target.statistic.word().to_owned(),
            one.samples.to_string(),
            measured,
            one.target.limit.to_string(),
            if one.held() { "held" } else { "missed" }.to_owned(),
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

/// Runs the benchmark and judges it: the files under [`DIRECTORY`] removed,
/// the window's suite run telling it to write its samples there, the samples
/// read and every target judged, the summary written beside them, and each
/// target said — a missed one, the suite's failure, and a file that could not
/// be read or written each a failure of the gate.
pub(crate) fn check(root: &Path, offline: bool, failures: &mut Vec<String>) {
    ui::heading("benchmark");
    let directory = root.join(DIRECTORY);
    for file in [SAMPLES, SUMMARY] {
        match std::fs::remove_file(directory.join(file)) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                ui::failure(&format!(
                    "`{DIRECTORY}/{file}` an earlier run left could not be removed: {error}"
                ));
                failures.push("the benchmark's files could not be made fresh".to_owned());
                return;
            }
            _ => {}
        }
    }
    if let Err(error) = std::fs::create_dir_all(&directory) {
        ui::failure(&format!("`{DIRECTORY}` could not be made: {error}"));
        failures.push("the benchmark's directory could not be made".to_owned());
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
    if let Err(error) = std::fs::write(directory.join(SUMMARY), summary(&judged)) {
        ui::failure(&format!(
            "`{DIRECTORY}/{SUMMARY}` could not be written: {error}"
        ));
        failures.push("the benchmark's summary could not be written".to_owned());
    }
    for one in &judged {
        if one.held() {
            ui::ok(&said(one));
        } else {
            ui::failure(&said(one));
            failures.push("a startup or response target was missed".to_owned());
        }
    }
    for line in missed_samples(&judged, &taken) {
        ui::detail(&line);
    }
    ui::detail(&format!(
        "every sample is in `{DIRECTORY}/{SAMPLES}`, and every target's statistic in \
         `{DIRECTORY}/{SUMMARY}`"
    ));
}

#[cfg(test)]
mod tests {
    use super::Ranked::{Took, Unanswered};
    use super::{
        SAMPLES_HEADER, SAMPLES_SAY, Statistic, TAKEN, TARGETS, Taken, at_rank, judged,
        missed_samples, read, said, summary, takes,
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
        let text = summary(&judged);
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
