//! The interface follows its daemon's state over a watch, asks over a
//! connection of its own, and waits for a daemon that went away rather than
//! give up on it (`NOCTUA.md §12.1`, §11.1).
//!
//! **A scripted daemon, through the real endpoint and the real handshake**
//! (`nc_ipc::testing`): the answers are the script's, and every request the
//! interface sent is handed back, so what it asked is held as well as what it
//! read. No daemon process is started.

use core::time::Duration;
use std::time::Instant;

use nc_canon::Value;
use nc_desktop::client::{
    Asker, Flow, Heard, NOT_RUNNING_YET_AGAIN, Standing, again_after, again_once, announce,
    environment, follow, found_dead, secret_from, watch_wait,
};
use nc_ipc::client::Unasked;
use nc_ipc::testing::{Scratch, Script, Scripted};
use nc_ipc::{Answer, Note, Refusal, RefusalKind, Request, Token};

/// A state as the kernel writes the first run's, `next` naming the next
/// identifier, so two states tell apart.
fn state(next: i64) -> Value {
    Value::object([
        (
            "windows",
            Value::Array(vec![Value::object([
                ("id", Value::Integer(1)),
                ("shown", Value::Bool(false)),
                ("pages", Value::Array(Vec::new())),
            ])]),
        ),
        ("pages", Value::Array(Vec::new())),
        (
            "drawer",
            Value::object([
                ("pages", Value::Array(Vec::new())),
                ("collapsed", Value::Bool(false)),
                ("toward", Value::text("workspace")),
                ("flipped", Value::Bool(false)),
                ("share", Value::Integer(33)),
            ]),
        ),
        ("sidebar", Value::object([("shown", Value::Bool(false))])),
        ("footer", Value::object([("shown", Value::Bool(true))])),
        ("info", Value::object([("expanded", Value::Bool(false))])),
        ("prompt", Value::object([("draft", Value::text(""))])),
        ("seats", Value::Array(Vec::new())),
        (
            "settings",
            Value::object([
                ("language", Value::text("system")),
                ("mode", Value::text("system")),
                ("visibility", Value::text("always")),
            ]),
        ),
        ("next", Value::Integer(next)),
    ])
}

fn changed(revision: u64, state: Option<Value>) -> Answer {
    Answer::Changed { revision, state }
}

/// What the interface heard, written so a test compares it whole.
fn written(heard: &Heard) -> String {
    match heard {
        Heard::Reached => "reached".to_owned(),
        Heard::Changed(changed) => format!(
            "changed {} {}",
            changed.revision,
            changed
                .state
                .as_ref()
                .map_or_else(|| "nothing".to_owned(), Value::to_canonical)
        ),
        Heard::Lost(_) => "lost".to_owned(),
    }
}

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .expect("a runtime")
}

/// Each state is handed over once, at its revision, and a wait that ended
/// with nothing changed is not; each watch names the revision the one before
/// it was answered at, and asks the daemon's own bound; a connection that
/// closes is lost, and the daemon is asked again after the heartbeat, its
/// watch having seen nothing.
#[test]
fn each_state_is_handed_over_once_and_a_lost_daemon_is_asked_again() {
    let installed = Scratch::new("follow");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                vec![
                    changed(1, Some(state(2))),
                    changed(1, None),
                    changed(2, Some(state(3))),
                ],
                vec![changed(1, Some(state(4)))],
            ],
        },
    );
    let mut heard: Vec<String> = Vec::new();
    let mut lost_at = None;
    let mut reached_again_at = None;
    runtime().block_on(follow(&installed.found, &mut |one| {
        if matches!(one, Heard::Lost(_)) {
            lost_at = Some(std::time::Instant::now());
        }
        if matches!(one, Heard::Reached) && lost_at.is_some() {
            reached_again_at = Some(std::time::Instant::now());
        }
        heard.push(written(&one));
        if heard.len() == 6 {
            Flow::Stop
        } else {
            Flow::Go
        }
    }));
    assert_eq!(
        heard,
        [
            "reached".to_owned(),
            format!("changed 1 {}", state(2).to_canonical()),
            format!("changed 2 {}", state(3).to_canonical()),
            "lost".to_owned(),
            "reached".to_owned(),
            format!("changed 1 {}", state(4).to_canonical()),
        ]
    );
    let waited = reached_again_at.expect("reached again") - lost_at.expect("lost");
    let heartbeat = std::time::Duration::from_millis(nc_catalog::DAEMON.ipc_heartbeat_ms);
    assert_eq!(again_after(), heartbeat);
    assert!(
        waited >= heartbeat,
        "the daemon was asked again after {waited:?}, before the heartbeat"
    );
    let wait_ms = u64::try_from(watch_wait().as_millis()).expect("a wait");
    assert_eq!(wait_ms, nc_catalog::DAEMON.ipc_watch_wait_ms);
    let watch = |seen| Request::Watch { seen, wait_ms };
    assert_eq!(
        daemon.heard(),
        [watch(None), watch(Some(1)), watch(Some(1)), watch(None)],
        "each watch names the revision the one before it was answered at, and a \
         connection made again has seen nothing"
    );
}

/// No daemon at all is lost, and asked again, for as long as the caller goes
/// on.
#[test]
fn no_daemon_is_lost_and_asked_again() {
    let installed = Scratch::new("none");
    installed.token(&Token::fresh().expect("a token"));
    let mut lost = 0;
    runtime().block_on(follow(&installed.found, &mut |one| {
        assert!(matches!(one, Heard::Lost(_)), "{}", written(&one));
        lost += 1;
        if lost == 2 { Flow::Stop } else { Flow::Go }
    }));
    assert_eq!(lost, 2);
}

/// A daemon that answered a watch that its kernel does not run yet is lost,
/// and asked again soon rather than after the heartbeat, so a window started
/// with its daemon is drawn from the state its kernel holds once it runs:
/// twice not running, then the state, all within one heartbeat.
#[test]
fn a_daemon_whose_kernel_does_not_run_yet_is_asked_again_soon() {
    let installed = Scratch::new("soon");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let not_yet = || {
        Answer::Refused(Refusal {
            code: nc_catalog::ErrorCode::DaemonNotRunning,
            kind: RefusalKind::Unavailable,
            sentence: "the daemon is recovering and does not run its kernel yet".to_owned(),
        })
    };
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                vec![not_yet()],
                vec![not_yet()],
                vec![changed(1, Some(state(2)))],
            ],
        },
    );
    let mut heard: Vec<String> = Vec::new();
    let mut first_lost = None;
    let mut drawn = None;
    runtime().block_on(follow(&installed.found, &mut |one| {
        if matches!(one, Heard::Lost(_)) && first_lost.is_none() {
            first_lost = Some(Instant::now());
        }
        let stop = matches!(one, Heard::Changed(_));
        if stop {
            drawn = Some(Instant::now());
        }
        heard.push(written(&one));
        if stop { Flow::Stop } else { Flow::Go }
    }));
    assert_eq!(
        heard,
        [
            "reached".to_owned(),
            "lost".to_owned(),
            "reached".to_owned(),
            "lost".to_owned(),
            "reached".to_owned(),
            format!("changed 1 {}", state(2).to_canonical()),
        ]
    );
    let waited = drawn.expect("drawn") - first_lost.expect("lost");
    assert!(
        waited < again_after(),
        "a daemon whose kernel did not run yet was asked again only after {waited:?}, a \
         heartbeat or more"
    );
    let wait_ms = u64::try_from(watch_wait().as_millis()).expect("a wait");
    let watch = Request::Watch {
        seen: None,
        wait_ms,
    };
    assert_eq!(
        daemon.heard(),
        [watch.clone(), watch.clone(), watch],
        "each connection made again watches having seen nothing"
    );
}

/// How soon the daemon is asked again: soon after each answer that its
/// kernel does not run yet, for a heartbeat from the first of them in a row,
/// and after the heartbeat once that heartbeat passed and for every other
/// loss, which ends the row.
#[test]
fn a_kernel_not_running_yet_is_asked_again_soon_for_a_heartbeat_at_most() {
    let refused = |code| {
        Unasked::Refused(Refusal {
            code,
            kind: RefusalKind::Unavailable,
            sentence: String::new(),
        })
    };
    let not_yet = refused(nc_catalog::ErrorCode::DaemonNotRunning);
    let heartbeat = again_after();
    assert!(
        NOT_RUNNING_YET_AGAIN * 10 <= heartbeat,
        "soon is a small part of a heartbeat"
    );
    let first = Instant::now();
    let mut since = None;
    assert_eq!(
        again_once(&not_yet, &mut since, first),
        NOT_RUNNING_YET_AGAIN
    );
    assert_eq!(since, Some(first), "the row begins at its first answer");
    assert_eq!(
        again_once(
            &not_yet,
            &mut since,
            first + (heartbeat.saturating_sub(Duration::from_millis(1)))
        ),
        NOT_RUNNING_YET_AGAIN,
        "soon, within a heartbeat of the first"
    );
    assert_eq!(
        again_once(&not_yet, &mut since, first + heartbeat),
        heartbeat,
        "a heartbeat after the first, as any loss"
    );
    for other in [
        refused(nc_catalog::ErrorCode::DaemonStopping),
        Unasked::Unread(String::new()),
    ] {
        assert_eq!(
            again_once(&other, &mut since, first + heartbeat),
            heartbeat,
            "{other:?}"
        );
        assert_eq!(since, None, "another loss ends the row: {other:?}");
    }
    assert_eq!(
        again_once(&not_yet, &mut since, first + heartbeat * 2),
        NOT_RUNNING_YET_AGAIN,
        "a row begun again"
    );
}

/// A command is dispatched as asked, and its answer handed back; a note the
/// daemon refused keeps the connection, which the next request goes over;
/// and a connection that failed is made again by the next request.
#[test]
fn an_asker_dispatches_and_notes_and_makes_its_connection_again_once_it_failed() {
    let installed = Scratch::new("ask");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let refusal = Refusal {
        code: nc_catalog::ErrorCode::ValidationArgumentsInvalid,
        kind: RefusalKind::Invalid,
        sentence: "a note says one fact at least".to_owned(),
    };
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                vec![
                    Answer::Result(Value::object([("closed", Value::Bool(true))])),
                    Answer::Refused(refusal.clone()),
                    Answer::Noted,
                ],
                vec![Answer::Noted],
            ],
        },
    );
    let draft = || {
        Note::new(Value::object([(
            "draft",
            Value::object([("text", Value::text("a"))]),
        )]))
    };
    let mut asker = Asker::new(installed.found.clone());
    let close = Value::object([("window", Value::Integer(1))]);
    runtime().block_on(async {
        let answered = asker
            .dispatch("window.close", close.clone())
            .await
            .expect("asked");
        assert_eq!(answered, Ok(Value::object([("closed", Value::Bool(true))])));
        let refused = asker
            .note(draft().expect("a note"))
            .await
            .expect_err("refused");
        assert!(
            matches!(&refused, nc_ipc::client::Unasked::Refused(said) if *said == refusal),
            "{refused:?}"
        );
        asker
            .note(draft().expect("a note"))
            .await
            .expect("taken over the connection the refusal kept");
        // The script ends the first connection here: the next request finds
        // it closed, fails, and the one after it makes another.
        let failed = asker.note(draft().expect("a note")).await;
        assert!(failed.is_err(), "the closed connection fails: {failed:?}");
        asker
            .note(draft().expect("a note"))
            .await
            .expect("taken over a connection made again");
    });
    let note = Request::Note(draft().expect("a note"));
    let heard = daemon.heard();
    assert_eq!(
        heard,
        [
            Request::Dispatch {
                command: "window.close".to_owned(),
                args: close,
            },
            note.clone(),
            note.clone(),
            note,
        ]
    );
}

/// A secret is 32 bytes and then the input's end, and nothing else is one:
/// an input that is empty, shorter or longer — a window started by hand or
/// by a test reads none, and stays an ordinary client.
#[test]
fn a_secret_is_thirty_two_bytes_and_then_the_end() {
    let bytes = [7_u8; 40];
    let read = secret_from(&bytes[..32]).expect("32 bytes are a secret");
    assert_eq!(read.as_bytes(), &[7_u8; 32]);
    for length in [0, 1, 31, 33, 40] {
        assert!(
            secret_from(&bytes[..length]).is_none(),
            "{length} bytes were read as a secret"
        );
    }
}

/// The environment a window announces is what its own names of the
/// protocol's variables, where one names a display; none where none does,
/// and none of a variable that is empty.
#[test]
fn the_environment_announced_is_the_windows_own_where_it_names_a_display() {
    let of = |pairs: &'static [(&'static str, &'static str)]| {
        environment(&|name| {
            pairs
                .iter()
                .find(|(named, _)| *named == name)
                .map(|(_, value)| std::ffi::OsString::from(value))
        })
    };
    let announced = of(&[("DISPLAY", ":7"), ("XAUTHORITY", ""), ("HOME", "/home/x")])
        .expect("a display is announced");
    assert_eq!(announced.pairs().collect::<Vec<_>>(), [("DISPLAY", ":7")]);
    assert!(of(&[("XAUTHORITY", "/run/x")]).is_none(), "no display");
    assert!(of(&[]).is_none(), "nothing");
}

/// An asker handed a secret attaches each connection it makes by it, before
/// what it was asked, and answers a held call only once attached; a window
/// with no secret asks the daemon nothing for an answer; and a secret a
/// daemon refuses is let go for good — the asker retires, an ordinary
/// client on a connection made again, which attaches no more and announces
/// nothing.
#[test]
fn an_asker_attaches_by_its_secret_answers_once_attached_and_retires_when_refused() {
    let installed = Scratch::new("attach");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let refusal = Refusal {
        code: nc_catalog::ErrorCode::DaemonAttachRefused,
        kind: RefusalKind::Denied,
        sentence: "the connection did not prove it is the desktop".to_owned(),
    };
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                // A plain window: its one dispatch.
                vec![Answer::Result(Value::Null)],
                // Attached: the attach, a confirm and a decline.
                vec![Answer::Attached, Answer::Settled, Answer::Settled],
                // Made again by `renew`: the attach, refused.
                vec![Answer::Refused(refusal)],
                // Retired: the dispatch it was asked, no attach, and nothing
                // announced.
                vec![Answer::Result(Value::Null)],
            ],
        },
    );
    let none = || Value::object(Vec::<(&str, Value)>::new());
    runtime().block_on(async {
        let mut plain = Asker::new(installed.found.clone());
        let refused = plain.settle(4, true).await.expect_err("not attached");
        assert!(
            matches!(
                &refused,
                nc_ipc::client::Unasked::Refused(said)
                    if said.code == nc_catalog::ErrorCode::DaemonNotAttached
            ),
            "{refused:?}"
        );
        assert_eq!(plain.standing(), Standing::Plain);
        plain
            .dispatch("shell.read", none())
            .await
            .expect("asked")
            .expect("answered");
        drop(plain);

        let mut asker = Asker::new(installed.found.clone());
        asker.hand(secret_from(&[9_u8; 32][..]).expect("a secret"));
        assert_eq!(asker.standing(), Standing::Plain, "nothing proven yet");
        assert_eq!(
            asker.attached().await.expect("attached"),
            Standing::Attached
        );
        asker.settle(4, true).await.expect("confirmed");
        asker.settle(5, false).await.expect("declined");
        asker.renew();
        assert_eq!(
            asker.standing(),
            Standing::Plain,
            "a connection let go proves nothing"
        );
        assert_eq!(asker.attached().await.expect("asked"), Standing::Retired);
        asker.hand(secret_from(&[9_u8; 32][..]).expect("a secret"));
        asker
            .dispatch("shell.read", none())
            .await
            .expect("asked")
            .expect("answered");
        assert_eq!(asker.standing(), Standing::Retired, "retired for good");
        assert!(
            asker.settle(6, true).await.is_err(),
            "a retired window answers nothing"
        );
    });
    let heard = daemon.heard();
    let shape: Vec<&str> = heard
        .iter()
        .map(|request| match request {
            Request::Dispatch { .. } => "dispatch",
            Request::AttachDesktop { .. } => "attach",
            Request::Confirm { pending: 4 } => "confirm 4",
            Request::Decline { pending: 5 } => "decline 5",
            Request::Display(announced)
                if announced.pairs().collect::<Vec<_>>() == [("DISPLAY", ":7")] =>
            {
                "display :7"
            }
            _ => "another",
        })
        .collect();
    assert_eq!(
        shape,
        [
            "dispatch",
            "attach",
            "confirm 4",
            "decline 5",
            "attach",
            "dispatch"
        ],
        "{heard:?}"
    );
}

/// Where a window that retired runs is announced on a connection of its own,
/// an ordinary client's, which attaches nothing; and nothing is announced, nor
/// any connection made, where no display is named.
#[test]
fn a_window_that_retired_announces_where_it_runs_on_a_connection_of_its_own() {
    let installed = Scratch::new("announce");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![vec![Answer::Displayed]],
        },
    );
    let runs_at = environment(&|name| (name == "DISPLAY").then(|| std::ffi::OsString::from(":7")));
    runtime().block_on(async {
        announce(&installed.found, runs_at)
            .await
            .expect("announced");
        announce(&installed.found, None)
            .await
            .expect("nothing to announce");
    });
    let heard = daemon.heard();
    let displayed: Vec<Vec<(&str, &str)>> = heard
        .iter()
        .filter_map(|request| match request {
            Request::Display(announced) => Some(announced.pairs().collect()),
            _ => None,
        })
        .collect();
    assert_eq!(displayed, [[("DISPLAY", ":7")]], "{heard:?}");
    assert_eq!(heard.len(), 1, "{heard:?}");
}

/// A command and an answer to a held call whose connection the daemon
/// closed under them are asked once more, on a connection made anew and
/// attached again — and only once: one whose second connection closes as
/// well fails, and a third is made by the next request, not by this one. A
/// refusal, a daemon never reached and an answer unread are no connection
/// found dead.
#[test]
fn a_request_whose_connection_was_found_dead_is_asked_once_more() {
    let installed = Scratch::new("again");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                // The attach, and a command: then the daemon closes it.
                vec![Answer::Attached, Answer::Result(Value::Integer(1))],
                // Made anew under the next command: attached, and answered;
                // then closed again.
                vec![Answer::Attached, Answer::Result(Value::Integer(2))],
                // Made anew under an answer to a held call.
                vec![Answer::Attached, Answer::Settled],
                // Made anew under a command, and closed before it answers,
                // as the one before it was: the command fails.
                vec![Answer::Attached],
                // The next request's.
                vec![Answer::Attached, Answer::Result(Value::Integer(3))],
            ],
        },
    );
    let none = || Value::object(Vec::<(&str, Value)>::new());
    runtime().block_on(async {
        let mut asker = Asker::new(installed.found.clone());
        asker.hand(secret_from(&[9_u8; 32][..]).expect("a secret"));
        let first = asker.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(first, Ok(Value::Integer(1)));
        let second = asker.dispatch("shell.read", none()).await;
        assert!(
            matches!(&second, Ok(Ok(Value::Integer(2)))),
            "a command whose connection was closed under it is asked once more: {second:?}"
        );
        assert_eq!(asker.standing(), Standing::Attached, "attached again");
        asker
            .settle(4, true)
            .await
            .expect("an answer whose connection was closed under it is sent once more");
        let twice = asker.dispatch("shell.read", none()).await;
        assert!(
            twice.is_err(),
            "a connection found dead twice fails: {twice:?}"
        );
        let third = asker.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(third, Ok(Value::Integer(3)));
    });
    let heard = daemon.heard();
    let shape: Vec<&str> = heard
        .iter()
        .map(|request| match request {
            Request::Dispatch { .. } => "dispatch",
            Request::AttachDesktop { .. } => "attach",
            Request::Confirm { pending: 4 } => "confirm 4",
            _ => "another",
        })
        .collect();
    assert_eq!(
        shape,
        [
            "attach",
            "dispatch",
            "attach",
            "dispatch",
            "attach",
            "confirm 4",
            "attach",
            "attach",
            "dispatch"
        ],
        "{heard:?}"
    );
    let refused: Result<(), nc_ipc::client::Unasked> =
        Err(nc_ipc::client::Unasked::Refused(Refusal {
            code: nc_catalog::ErrorCode::DaemonNotAttached,
            kind: RefusalKind::Denied,
            sentence: "refused".to_owned(),
        }));
    let unread: Result<(), nc_ipc::client::Unasked> =
        Err(nc_ipc::client::Unasked::Unread("unread".to_owned()));
    let silent: Result<(), nc_ipc::client::Unasked> =
        Err(nc_ipc::client::Unasked::Asking(nc_ipc::IpcError::Silent));
    let never: Result<(), nc_ipc::client::Unasked> = Err(nc_ipc::client::Unasked::Connecting(
        nc_ipc::IpcError::Lost("never made".to_owned()),
    ));
    for (what, asked) in [
        ("a refusal", refused),
        ("an answer unread", unread),
        ("a daemon silent", silent),
        ("a daemon never reached", never),
        ("an answer", Ok(())),
    ] {
        assert!(!found_dead(&asked), "{what} is no connection found dead");
    }
    for dead in [
        nc_ipc::IpcError::Lost("closed".to_owned()),
        nc_ipc::IpcError::TurnedAway(nc_catalog::ErrorCode::IpcSilent),
    ] {
        let asked: Result<(), nc_ipc::client::Unasked> = Err(nc_ipc::client::Unasked::Asking(dead));
        assert!(found_dead(&asked), "{asked:?}");
    }
}

/// A connection lent to a command is the attached one, which the command asks
/// over as it stands and hands back once it ran, attached still, so the next
/// request goes over it with no attach again; and while it is lent, the asker
/// lending it is what it was to its daemon until it asks again — then, with
/// the lent one let go, on a connection made anew and attached again.
#[test]
fn a_connection_lent_is_handed_back_attached_or_made_again_attached() {
    let installed = Scratch::new("lend");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![
                // The attach, the lent command, the next request once it was
                // handed back, and a second lent command, let go.
                vec![
                    Answer::Attached,
                    Answer::Result(Value::Integer(1)),
                    Answer::Result(Value::Integer(2)),
                    Answer::Result(Value::Integer(3)),
                ],
                // Made anew by the next request: attached, and answered.
                vec![Answer::Attached, Answer::Result(Value::Integer(4))],
            ],
        },
    );
    let none = || Value::object(Vec::<(&str, Value)>::new());
    runtime().block_on(async {
        let mut asker = Asker::new(installed.found.clone());
        asker.hand(secret_from(&[9_u8; 32][..]).expect("a secret"));
        assert_eq!(
            asker.attached().await.expect("attached"),
            Standing::Attached
        );
        let mut lent = asker.lend();
        assert_eq!(
            (asker.standing(), lent.standing()),
            (Standing::Attached, Standing::Attached),
            "lent, the connection is still the attached one"
        );
        let first = lent.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(first, Ok(Value::Integer(1)));
        asker.take_back(lent);
        let second = asker.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(second, Ok(Value::Integer(2)));
        assert_eq!(asker.standing(), Standing::Attached);
        let mut gone = asker.lend();
        let third = gone.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(third, Ok(Value::Integer(3)));
        drop(gone);
        assert_eq!(asker.standing(), Standing::Attached, "nothing asked yet");
        let fourth = asker.dispatch("shell.read", none()).await.expect("asked");
        assert_eq!(fourth, Ok(Value::Integer(4)));
        assert_eq!(asker.standing(), Standing::Attached, "attached again");
    });
    let shape: Vec<&str> = daemon
        .heard()
        .iter()
        .map(|request| match request {
            Request::Dispatch { .. } => "dispatch",
            Request::AttachDesktop { .. } => "attach",
            _ => "another",
        })
        .collect();
    assert_eq!(
        shape,
        [
            "attach", "dispatch", "dispatch", "dispatch", "attach", "dispatch"
        ]
    );
}

/// What the window runs for the person is run as the person: before an
/// undo, what `kernel.history` names as the step it takes back, and the
/// agent that made it, is said on the info line, and only then is the undo
/// run; a refusal of what it runs is said on the info line in the window's
/// locale; and a command run for the prompt clears it once it ran.
#[test]
fn what_the_window_runs_says_the_undo_first_and_its_refusal_after() {
    let installed = Scratch::new("person");
    let token = Token::fresh().expect("a token");
    installed.token(&token);
    let refusal = Refusal {
        code: nc_catalog::ErrorCode::KernelNothingToUndo,
        kind: RefusalKind::Denied,
        sentence: "nothing to undo".to_owned(),
    };
    let step = Value::object([(
        "undo",
        Value::object([
            ("label", Value::text("Set the footer")),
            ("agent", Value::text("agent-1")),
        ]),
    )]);
    let daemon = Scripted::serve(
        &installed,
        Script {
            token,
            welcome: installed.welcome(),
            connections: vec![vec![
                // The undo: the history read, the step said, the undo run.
                Answer::Result(step),
                Answer::Result(Value::Null),
                Answer::Result(Value::Null),
                // A command refused: its refusal said.
                Answer::Refused(refusal),
                Answer::Result(Value::Null),
                // A command run for the prompt: then the prompt cleared.
                Answer::Result(Value::Null),
                Answer::Result(Value::Null),
            ]],
        },
    );
    let none = || Value::object(Vec::<(&str, Value)>::new());
    let answered = runtime().block_on(async {
        let mut asker = Asker::new(installed.found.clone());
        let mut answered = Vec::new();
        for (command, clear) in [
            ("kernel.undo", false),
            ("kernel.redo", false),
            ("page.help", true),
        ] {
            let run = asker.run((command, none()), clear, nc_catalog::Locale::En);
            answered.push(run.await);
        }
        answered
    });
    let heard: Vec<String> = daemon
        .heard()
        .iter()
        .map(|request| match request {
            Request::Dispatch { command, args } => format!("{command} {}", args.to_canonical()),
            other => format!("{other:?}"),
        })
        .collect();
    let said = |text: &str| {
        format!(
            "info.say {}",
            Value::object([("text", Value::text(text))]).to_canonical()
        )
    };
    let undone = nc_desktop::over::step_said(
        &Value::object([(
            "undo",
            Value::object([
                ("label", Value::text("Set the footer")),
                ("agent", Value::text("agent-1")),
            ]),
        )]),
        nc_catalog::Locale::En,
    )
    .expect("a step said");
    let refused = nc_desktop::host::refused_said(
        &Refusal {
            code: nc_catalog::ErrorCode::KernelNothingToUndo,
            kind: RefusalKind::Denied,
            sentence: "nothing to undo".to_owned(),
        },
        nc_catalog::Locale::En,
    );
    assert!(
        undone.contains("Set the footer") && undone.contains("agent-1"),
        "{undone}"
    );
    assert_eq!(
        heard,
        [
            "kernel.history {}".to_owned(),
            said(&undone),
            "kernel.undo {}".to_owned(),
            "kernel.redo {}".to_owned(),
            said(&refused),
            "page.help {}".to_owned(),
            "prompt.clear {}".to_owned(),
        ],
        "the undo's step is said before the undo runs, and a refusal after"
    );
    assert_eq!(
        answered,
        [None, Some(refused), None],
        "the refusal answered"
    );
}
