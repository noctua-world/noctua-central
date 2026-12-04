//! What stands over the interface: the confirmation of a call the daemon
//! holds for the person (`NOCTUA.md §11.1`, §12.1), and the daemon alert line
//! (§12.17) — the design system's `Dialog`, as an alert, and its `MessageBar`
//! in its line form.
//!
//! **A held call is drawn as the question it is** ([`Pending`], [`view`]):
//! the command by its display name, the command's name and its arguments as
//! the kernel holds them, who asks — an agent, by its identifier, or the
//! person's own call, from outside this window or in it ([`here`]) — and, for
//! a command declared
//! irreversible, the mark that says so in words beside a glyph. A held switch
//! of MCP to on is drawn the same way, without that mark, since undo takes it
//! back. Declining is where the keyboard starts, and Escape declines: both
//! are the design system's (`dialog.js`).
//!
//! **Only an attached window asks it.** A window the daemon did not start
//! holds no secret, attaches nothing and can answer nothing
//! ([`crate::client::Standing`]), so it draws no question it could not take
//! the answer to. One call is asked at a time, the oldest held that was not
//! answered here first ([`asked`]) — so the next is asked as soon as one is
//! answered — and the question says which call it is, by its serial, and how
//! many more wait behind it, so two questions in a row never look the same; a
//! call the state lists no longer is asked about no longer ([`kept`]).
//!
//! **A question is asked where the person can see it** ([`raises`]): a call
//! held while the window is hidden shows the window as the state shows it —
//! `window.show`, dispatched as the person, which the kernel's state then
//! says, as a Leader's tap would — once for each call, and the keyboard is on
//! declining there, where the design system's dialog puts it. The daemon
//! holds the call rather than refuse it because a desktop is attached, and a
//! desktop attaches only once its window is made (`crate::host::run`), so a
//! call is held only where a window can be shown. A person who hides the
//! window again has it stay hidden for that call.
//!
//! **The answer is the person's own press, and nothing else gives it.** The
//! page says an answer only for a press the engine reports as the person's
//! own on the dialog's own control, or its own Escape
//! ([`crate::page::SCRIPT`]); the window takes it only for the serial of the
//! question it is drawing, once ([`answered`]); and what it sends is a
//! confirm or a decline on its attached connection — no command, so no
//! binding, list, control, plugin's surface or dispatched command reaches it
//! ([`crate::host`]). **And the press is of the question the person read**
//! ([`ANSWER_AFTER`], [`stood`]): a question takes no answer until it has
//! stood in a window shown for the catalog's `[daemon]
//! interface_answer_after_ms`, counted again for each question, on the page
//! and in the window both, so the second press of a double press, a key held
//! down, or a press already under way when a question appears answers nothing
//! — a second call's question drawn where the first one's was is not
//! confirmed by the hand that confirmed the first. An answer the daemon did
//! not take — its connection lost under it, and lost again when made anew —
//! is asked again ([`settled`]).
//!
//! **The alert line is the client's, drawn here** ([`line()`]): what
//! `nc_ipc::alert` decided at this moment — what it says, what it offers, and
//! the deadline its countdown ends at, an absolute time the design system's
//! line counts down to and acts on nothing. The window keeps the timer and
//! runs what the line decides ([`crate::host`]).
//!
//! **Every word of both is the interface's own text** (`catalog/interface.toml`,
//! said by `crate::text`), in the window's locale: the dialog's two answers,
//! its mark, who asks and which call it is, and the line's two sentences, its
//! two offers and its countdown ([`countdown`]). **Decided here, where
//! `NOCTUA.md` is silent**: what the next undo takes back is said on the info
//! line as the step's label, and the agent whose call kept it where one did
//! ([`step_said`]).

use core::time::Duration;

use dioxus::prelude::*;
use nc_canon::Value;
use nc_catalog::Locale;
use nc_catalog::interface::Text;
use nc_ipc::alert::{Line, Offer, Said};
use noctua_design::{Dialog, DialogSize, MessageBar, MessageBarPresentation};

use crate::text::{said, said_with};

/// The region's id in the document, which a draw brings it by.
pub const ID: &str = "noctua-over";

/// What a dialog asking for a confirmation is named before its call's
/// serial, so the page reads which call an answer is for off the dialog
/// itself.
pub const ASKS: &str = "confirm-";

/// A call the kernel holds for the person's confirmation, as
/// `confirmations.read` answers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pending {
    /// The serial it is held as, which an answer names.
    pub serial: u64,
    /// The command called.
    pub command: String,
    /// The agent whose session called it; none for the person's own call.
    pub agent: Option<String>,
    /// Whether the command is declared irreversible.
    pub irreversible: bool,
    /// Its arguments, in their canonical form.
    pub args: String,
    /// Whether it is this window's own call ([`here`]): the kernel says
    /// nothing of where a call came from, so a call read is none until the
    /// window finds it among its own.
    pub here: bool,
}

impl Pending {
    /// The call `answered` is, read strictly: the seven fields
    /// `confirmations.read` writes and no other, each of its kind, the
    /// reversibility one of the kernel's three words.
    #[must_use]
    pub fn read(answered: &Value) -> Option<Self> {
        let Value::Object(fields) = answered else {
            return None;
        };
        if fields.len() != 7 {
            return None;
        }
        let serial = match fields.get("serial")? {
            Value::Integer(serial) => u64::try_from(*serial).ok()?,
            _ => return None,
        };
        let Value::Text(command) = fields.get("command")? else {
            return None;
        };
        let Value::Text(_) = fields.get("person")? else {
            return None;
        };
        let agent = match fields.get("agent")? {
            Value::Null => None,
            Value::Text(agent) => Some(agent.clone()),
            _ => return None,
        };
        let irreversible = match fields.get("reversibility")? {
            Value::Text(word) if word == "irreversible" => true,
            Value::Text(word) if word == "write" || word == "read" => false,
            _ => return None,
        };
        let Value::Integer(_) = fields.get("deadline_ms")? else {
            return None;
        };
        let args = fields.get("args")?.to_canonical();
        Some(Self {
            serial,
            command: command.clone(),
            agent,
            irreversible,
            args,
            here: false,
        })
    }
}

/// `pending`, told whether it is this window's own call: the person's — no
/// agent's — naming a command the window runs and still waits on, of those
/// `called`, each by its name and its arguments' canonical text, with the very
/// arguments the kernel holds. **What the kernel holds says nothing of where
/// a call came from**, so a call from outside the window naming the same
/// command with the same arguments while the window's own waits is taken for
/// the window's too.
#[must_use]
pub fn here(mut pending: Pending, called: &[(String, String)]) -> Pending {
    pending.here = pending.agent.is_none()
        && called
            .iter()
            .any(|(command, args)| *command == pending.command && *args == pending.args);
    pending
}

/// What the next undo takes back, as `kernel.history` answers it, said for
/// the info line in `locale`: the step's label, and the agent whose call kept
/// it where one did; that there is nothing to undo where it answers none;
/// and nothing for an answer of another shape.
#[must_use]
pub fn step_said(answered: &Value, locale: Locale) -> Option<String> {
    let Value::Object(fields) = answered else {
        return None;
    };
    match fields.get("undo")? {
        Value::Null => Some(said(Text::HistoryNothingToUndo, locale)),
        Value::Object(step) => {
            let Value::Text(label) = step.get("label")? else {
                return None;
            };
            match step.get("agent")? {
                Value::Null => Some(said_with(
                    Text::HistoryUndoTakesBack,
                    locale,
                    &[("step", label)],
                )),
                Value::Text(agent) => Some(said_with(
                    Text::HistoryUndoOfAnAgent,
                    locale,
                    &[("step", label), ("agent", agent)],
                )),
                _ => None,
            }
        }
        _ => None,
    }
}

/// The question a held call is drawn as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    /// The dialog's name: [`ASKS`] and the call's serial.
    pub name: String,
    /// What is asked: the command's display name.
    pub heading: String,
    /// The command's name and its arguments, as the kernel holds them.
    pub description: String,
    /// Who asks.
    pub requester: String,
    /// Which call it is, by its serial, and how many more wait behind it
    /// where any does.
    pub call: String,
    /// The mark of a call that cannot be taken back, where it is one.
    pub irreversible: Option<String>,
    /// The words on the control that confirms.
    pub confirm: String,
    /// The words on the control that declines.
    pub decline: String,
}

/// The alert line, as it is drawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Alert {
    /// What it says.
    pub said: String,
    /// The word what it says is named by: `nc_ipc::alert::Said::word`,
    /// written on the region for a test's witness to read.
    pub word: &'static str,
    /// The words on its control.
    pub offer: String,
    /// The word its control is found by: [`Offer::word`].
    pub action: String,
    /// The moment its countdown ends, in milliseconds since the Unix epoch,
    /// where it counts down.
    pub deadline: Option<String>,
    /// What it says of the time left, where it counts down.
    pub countdown: Option<String>,
}

/// What stands over the interface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct View {
    /// The question asked, while one is.
    pub question: Option<Question>,
    /// The alert line, while the daemon is lost.
    pub alert: Option<Alert>,
}

/// The question `pending` is drawn as in `locale`, its command called
/// `title` where the registry names it, `waiting` more calls held behind it.
#[must_use]
pub fn question(
    pending: &Pending,
    title: Option<&str>,
    waiting: usize,
    locale: Locale,
) -> Question {
    let serial = pending.serial.to_string();
    Question {
        call: if waiting == 0 {
            said_with(Text::ConfirmCallAlone, locale, &[("serial", &serial)])
        } else {
            said_with(
                Text::ConfirmCallWithMore,
                locale,
                &[("serial", &serial), ("count", &waiting.to_string())],
            )
        },
        name: format!("{ASKS}{}", pending.serial),
        heading: title.unwrap_or(pending.command.as_str()).to_owned(),
        description: format!("{} {}", pending.command, pending.args),
        requester: match (&pending.agent, pending.here) {
            (Some(agent), _) => said_with(Text::ConfirmAskedByAgent, locale, &[("agent", agent)]),
            (None, true) => said(Text::ConfirmAskedHere, locale),
            (None, false) => said(Text::ConfirmAskedByYou, locale),
        },
        irreversible: pending
            .irreversible
            .then(|| said(Text::ConfirmIrreversible, locale)),
        confirm: said(Text::ConfirmConfirm, locale),
        decline: said(Text::ConfirmDecline, locale),
    }
}

/// The alert line `line` is drawn as in `locale`.
#[must_use]
pub fn line(line: Line, locale: Locale) -> Alert {
    let said_of = match line.said {
        Said::NotRunning => Text::AlertNotRunning,
        Said::Stopped => Text::AlertStopped,
    };
    let offered = match line.offer {
        Offer::RestoreNow => Text::AlertRestoreNow,
        Offer::Start => Text::AlertStart,
    };
    Alert {
        said: said(said_of, locale),
        word: line.said.word(),
        offer: said(offered, locale),
        action: line.offer.word().to_owned(),
        deadline: line.deadline_ms.map(|deadline| deadline.to_string()),
        countdown: line.deadline_ms.map(|_| countdown(locale)),
    }
}

/// What the line says of the time left in `locale`, in the design system's
/// two forms — `one:` the sentence for one second, `|other:` the sentence for
/// any other number — each the registry's sentence with its `{count}` left as
/// written, for the line's script to fill as it counts down.
#[must_use]
pub fn countdown(locale: Locale) -> String {
    format!(
        "one:{}|other:{}",
        said(Text::AlertCountdownOne, locale),
        said(Text::AlertCountdownOther, locale)
    )
}

/// What stands over the interface: the question for `pending` — the call,
/// its command's title where the registry names it, and how many more wait
/// behind it — where this
/// window is `attached` as the desktop its daemon started and the call was
/// not `answered` here already, and the alert line `alert`, where the daemon
/// is lost. **A daemon that is lost holds no call**, so no question is drawn
/// beside the line.
#[must_use]
pub fn view(
    pending: Option<(&Pending, Option<&str>, usize)>,
    attached: bool,
    answered: Option<u64>,
    alert: Option<Line>,
    locale: Locale,
) -> View {
    View {
        question: pending
            .filter(|(pending, ..)| attached && alert.is_none() && answered != Some(pending.serial))
            .map(|(pending, title, waiting)| question(pending, title, waiting, locale)),
        alert: alert.map(|alert| line(alert, locale)),
    }
}

/// The offer a control of the alert line names by `word`, where it is one.
#[must_use]
pub fn offer_of(word: &str) -> Option<Offer> {
    [Offer::RestoreNow, Offer::Start]
        .into_iter()
        .find(|offer| offer.word() == word)
}

/// How long a question stands in a window shown before it takes an answer:
/// the catalog's `[daemon] interface_answer_after_ms`, which no caller hands
/// in — long enough that the second press of a double press, at the speed
/// every system calls one by default, and a press under way when the
/// question appeared, land before it does.
pub const ANSWER_AFTER: Duration =
    Duration::from_millis(nc_catalog::DAEMON.interface_answer_after_ms);

/// A question stands far less than a held call waits, so every call held is
/// answerable before its wait ends.
const _: () = assert!(
    nc_catalog::DAEMON.interface_answer_after_ms * 10 < nc_catalog::KERNEL.confirmation_ttl_ms
);

/// The call asked about, of those `held`, the oldest first, once the one
/// `answered` here is set aside: one at a time, the oldest, and the next as
/// soon as one is answered.
#[must_use]
pub fn asked(held: &[u64], answered: Option<u64>) -> Option<u64> {
    held.iter()
        .copied()
        .find(|serial| Some(*serial) != answered)
}

/// How many calls of those `held` wait behind the one asked about, the one
/// `answered` here set aside.
#[must_use]
pub fn waiting(held: &[u64], answered: Option<u64>) -> usize {
    held.iter()
        .filter(|serial| Some(**serial) != answered)
        .count()
        .saturating_sub(1)
}

/// The call read, `pending`, while it is still the one `asked` about: a call
/// the state lists no longer — answered, or its wait ended — is asked about
/// no longer.
#[must_use]
pub fn kept(pending: Option<Pending>, asked: Option<u64>) -> Option<Pending> {
    pending.filter(|pending| asked == Some(pending.serial))
}

/// Whether the window is shown for the `question` it draws: where the state
/// says it is hidden — `shown` false, and not where no state says — and it
/// was not `raised` for that call already, so a person who hides it again is
/// not shown it twice for one call.
#[must_use]
pub fn raises(question: Option<u64>, shown: Option<bool>, raised: Option<u64>) -> bool {
    question.is_some() && shown == Some(false) && raised != question
}

/// Since when the `question` drawn has stood in a window `shown`, at `now`:
/// since `was` says where that is the same question, since now where it is
/// another or the window was not shown, and nothing where no question is
/// drawn or the window is hidden.
#[must_use]
pub fn stood<T>(
    was: Option<(u64, T)>,
    question: Option<u64>,
    shown: bool,
    now: T,
) -> Option<(u64, T)> {
    let question = question.filter(|_| shown)?;
    match was {
        Some((serial, since)) if serial == question => Some((serial, since)),
        _ => Some((question, now)),
    }
}

/// Whether the page's answer for the call `serial` is taken: only for the
/// call the window is asking about, `asking`, only where this window is
/// `attached`, only once — not for the call `answered` here already — and
/// only for a question that has `stood` in a window shown for
/// [`ANSWER_AFTER`].
#[must_use]
pub fn answered(
    serial: u64,
    asking: Option<u64>,
    attached: bool,
    answered: Option<u64>,
    stood: Option<Duration>,
) -> bool {
    let (asked_about, once) = (asking == Some(serial), answered != Some(serial));
    let read = stood.is_some_and(|stood| stood >= ANSWER_AFTER);
    attached && asked_about && once && read
}

/// The call answered here, once the daemon said whether it `taken` the
/// answer sent for the call `serial`: still that call where it took it, and
/// none where it did not, so the question is asked again.
#[must_use]
pub fn settled(answered: Option<u64>, serial: u64, taken: bool) -> Option<u64> {
    answered.filter(|answered| taken || *answered != serial)
}

/// The region's markup, as a draw is handed it.
#[must_use]
pub fn markup(view: &View) -> String {
    dioxus_ssr::render_element(rsx! {
        TheOver { view: view.clone() }
    })
}

/// What stands over the interface, last in the window's column: the alert
/// line, at the very bottom, below the footer and the drawer, and the
/// question, a modal dialog the engine draws over everything.
///
/// **Its region is no box of its own** (`contents`), so the line stands in
/// the window's own column. **And every text of the question breaks where it
/// must** (`wrap-anywhere`, on the dialog's root, which every text in it
/// inherits): the design system's dialog breaks a line at a space alone, and
/// a call's arguments are canonical JSON, which writes none, so an argument
/// of one long word — a hash, an identifier, a path — would run past the
/// dialog's edge, cut off where the window is small and scrolled sideways,
/// where no keyboard reaches, where it is not; broken anywhere, every
/// argument is read whole at every window size (`NOCTUA.md §11.1`, §12.19).
#[component]
pub fn TheOver(view: View) -> Element {
    let View { question, alert } = view;
    // The one bound a press is held to, written for the page's own script,
    // which holds a press to it as the window does (`crate::page::SCRIPT`).
    let answer_after = ANSWER_AFTER.as_millis().to_string();
    let alerting = alert.as_ref().map(|alert| alert.word);
    rsx! {
        div {
            id: ID,
            class: "contents",
            "data-noctua-answer-after": answer_after,
            "data-noctua-alert": alerting,
            if let Some(alert) = alert {
                MessageBar {
                    tone: "danger",
                    alert: true,
                    presentation: MessageBarPresentation::Line,
                    deadline: alert.deadline,
                    countdown_label: alert.countdown,
                    action_label: alert.offer,
                    action: alert.action,
                    "{alert.said}"
                }
            }
            if let Some(question) = question {
                Dialog {
                    class: "wrap-anywhere",
                    name: question.name,
                    heading: question.heading,
                    description: question.description,
                    size: DialogSize::Small,
                    dismissible: false,
                    shown: true,
                    alert: true,
                    requester: format!("{}. {}.", question.requester, question.call),
                    irreversible_label: question.irreversible,
                    confirm_label: question.confirm,
                    decline_label: question.decline,
                }
            }
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use nc_canon::Value;
    use nc_catalog::Locale;
    use nc_ipc::alert::{Line, Offer, Said};

    use core::time::Duration;

    use nc_catalog::interface::Text;

    use crate::text::said;

    use super::{
        ANSWER_AFTER, ASKS, Pending, View, answered, asked, countdown, kept, line, markup,
        offer_of, question, raises, settled, step_said, stood, view, waiting,
    };

    /// What `confirmations.read` answers for a held call.
    fn held(agent: Option<&str>, reversibility: &str) -> Value {
        Value::object([
            ("serial", Value::Integer(7)),
            ("command", Value::text("reference.wipe")),
            ("person", Value::text("ana")),
            ("agent", agent.map_or(Value::Null, Value::text)),
            ("reversibility", Value::text(reversibility)),
            ("deadline_ms", Value::Integer(60_000)),
            ("args", Value::object([("what", Value::text("<b>all</b>"))])),
        ])
    }

    /// `value` with its field `key` set to `set`, or taken away.
    fn with(value: &Value, key: &str, set: Option<Value>) -> Value {
        let Value::Object(fields) = value else {
            panic!("an object");
        };
        let mut fields = fields.clone();
        match set {
            Some(set) => fields.insert(key.to_owned(), set),
            None => fields.remove(key),
        };
        Value::Object(fields)
    }

    /// A held call is read as itself, its reversibility one of the kernel's
    /// three words and only `irreversible` marked, and an answer of any
    /// other shape — a field missing, one more, one of another kind — is no
    /// call.
    #[test]
    fn a_held_call_is_read_strictly() {
        let read = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        assert_eq!(
            read,
            Pending {
                serial: 7,
                command: "reference.wipe".to_owned(),
                agent: Some("agent-1".to_owned()),
                irreversible: true,
                args: r#"{"what":"<b>all</b>"}"#.to_owned(),
                here: false,
            }
        );
        for (word, marked) in [
            ("write", Some(false)),
            ("read", Some(false)),
            ("gone", None),
        ] {
            assert_eq!(
                Pending::read(&held(None, word)).map(|read| (read.irreversible, read.agent)),
                marked.map(|marked| (marked, None)),
                "{word}"
            );
        }
        let whole = held(None, "write");
        for key in [
            "serial",
            "command",
            "person",
            "agent",
            "reversibility",
            "deadline_ms",
            "args",
        ] {
            assert_eq!(Pending::read(&with(&whole, key, None)), None, "no {key}");
            if key != "args" {
                assert_eq!(
                    Pending::read(&with(&whole, key, Some(Value::Bool(true)))),
                    None,
                    "{key} of another kind"
                );
            }
        }
        assert_eq!(
            Pending::read(&with(&whole, "more", Some(Value::Null))),
            None
        );
        assert_eq!(
            Pending::read(&with(&whole, "serial", Some(Value::Integer(-1)))),
            None
        );
        assert_eq!(Pending::read(&Value::Null), None);
    }

    /// The question names its call by its serial, says who asks — the agent
    /// by its identifier, or the person, from outside this window or in it,
    /// an agent's call never said to be the window's — which call it is and how many more
    /// wait behind it, where any does, and carries the mark only for a call
    /// that cannot be taken back, each in the words the registry gives the
    /// locale.
    #[test]
    fn a_question_says_who_asks_what_and_whether_it_can_be_taken_back() {
        let agents = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        let own = Pending::read(&held(None, "write")).expect("read");
        for (locale, by_the_agent, more, mark, answers, alone, (by_you, by_here)) in [
            (
                Locale::En,
                "Asked by the agent agent-1",
                "Call 7, 2 more waiting",
                "This cannot be undone",
                ("Confirm", "Decline"),
                "Call 7",
                (
                    "Asked by you, from outside this window",
                    "Asked by you, in this window",
                ),
            ),
            (
                Locale::PtBR,
                "Pedido pelo agente agent-1",
                "Chamada 7, 2 a mais aguardando",
                "Isto não pode ser desfeito",
                ("Confirmar", "Recusar"),
                "Chamada 7",
                (
                    "Pedido por você, de fora desta janela",
                    "Pedido por você, nesta janela",
                ),
            ),
        ] {
            let asked = question(&agents, Some("Wipe"), 2, locale);
            assert_eq!(asked.name, format!("{ASKS}7"));
            assert_eq!(asked.heading, "Wipe");
            assert_eq!(asked.description, r#"reference.wipe {"what":"<b>all</b>"}"#);
            assert_eq!(asked.requester, by_the_agent);
            assert_eq!(asked.call, more);
            assert_eq!(asked.irreversible.as_deref(), Some(mark));
            assert_eq!((asked.confirm.as_str(), asked.decline.as_str()), answers);
            let asked = question(&own, None, 0, locale);
            assert_eq!(asked.call, alone);
            assert_eq!(asked.heading, "reference.wipe");
            assert_eq!(asked.requester, by_you);
            assert_eq!(asked.irreversible, None);
            let made_here = Pending {
                here: true,
                ..own.clone()
            };
            assert_eq!(question(&made_here, None, 0, locale).requester, by_here);
            let agents_here = Pending {
                here: true,
                ..agents.clone()
            };
            assert_eq!(
                question(&agents_here, None, 0, locale).requester,
                by_the_agent
            );
        }
    }

    /// A call held is the window's own where it is the person's and names a
    /// command the window still waits on with the very arguments the kernel
    /// holds: never an agent's, whatever it names, and never a call naming
    /// another command, or the same command with other arguments; and a
    /// call read is none until the window finds it among its own.
    #[test]
    fn a_call_held_is_the_windows_own_where_it_names_what_the_window_waits_on() {
        let own = Pending::read(&held(None, "write")).expect("read");
        assert!(!own.here, "a call read is nobody's yet");
        let args = r#"{"what":"<b>all</b>"}"#;
        let waiting = |command: &str, args: &str| vec![(command.to_owned(), args.to_owned())];
        assert!(super::here(own.clone(), &waiting("reference.wipe", args)).here);
        let among = vec![
            ("settings.mcp.set".to_owned(), r#"{"on":true}"#.to_owned()),
            ("reference.wipe".to_owned(), args.to_owned()),
        ];
        assert!(super::here(own.clone(), &among).here);
        for (command, other) in [
            ("reference.wipe", r#"{"what":"<b>some</b>"}"#),
            ("reference.wipe", "{}"),
            ("reference.keep", args),
        ] {
            assert!(
                !super::here(own.clone(), &waiting(command, other)).here,
                "{command} {other}"
            );
        }
        assert!(!super::here(own, &[]).here);
        let agents = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        assert!(!super::here(agents, &waiting("reference.wipe", args)).here);
    }

    /// The line's countdown is the design system's two forms, each the
    /// registry's sentence with its `{count}` left for the line's script to
    /// fill, in every locale.
    #[test]
    fn the_countdown_is_the_two_forms_the_line_counts_down_by() {
        for locale in Locale::ALL.iter().copied() {
            let form = countdown(locale);
            assert!(
                form.starts_with("one:") && form.contains("|other:"),
                "{form}"
            );
            assert_eq!(form.matches("{count}").count(), 2, "{form}");
        }
        assert_eq!(
            countdown(Locale::En),
            "one:Restoring in {count} second|other:Restoring in {count} seconds"
        );
        assert_eq!(
            countdown(Locale::PtBR),
            "one:Restaurando em {count} segundo|other:Restaurando em {count} segundos"
        );
    }

    /// A question is drawn only by a window attached, for a call not
    /// answered here, and never beside the alert line; the line is drawn
    /// whenever the daemon is lost.
    #[test]
    fn a_question_is_drawn_only_where_its_answer_can_be_taken() {
        let pending = Pending::read(&held(None, "irreversible")).expect("read");
        let asked = Some((&pending, None, 0));
        let lost = Line {
            said: Said::NotRunning,
            offer: Offer::RestoreNow,
            deadline_ms: Some(1_000),
        };
        let drawn = |attached, answered, alert| {
            let view = view(asked, attached, answered, alert, Locale::En);
            (view.question.is_some(), view.alert.is_some())
        };
        assert_eq!(drawn(true, None, None), (true, false));
        assert_eq!(drawn(false, None, None), (false, false));
        assert_eq!(drawn(true, Some(7), None), (false, false));
        assert_eq!(drawn(true, Some(8), None), (true, false));
        assert_eq!(drawn(true, None, Some(lost)), (false, true));
        assert_eq!(view(None, true, None, None, Locale::En), View::default());
    }

    /// An answer is taken only for the call asked about, by a window
    /// attached, once, and only for a question that has stood in the window
    /// shown for as long as one is read in.
    #[test]
    fn an_answer_is_taken_only_for_the_call_asked_about() {
        let read = Some(ANSWER_AFTER);
        assert!(answered(7, Some(7), true, None, read));
        assert!(answered(7, Some(7), true, Some(6), read));
        assert!(!answered(7, Some(7), false, None, read));
        assert!(!answered(8, Some(7), true, None, read));
        assert!(!answered(7, None, true, None, read));
        assert!(
            !answered(7, Some(7), true, Some(7), read),
            "a call answered here is answered once"
        );
        assert!(
            !answered(7, Some(7), true, None, None),
            "a question that never stood in a window shown takes no answer"
        );
        assert!(
            !answered(
                7,
                Some(7),
                true,
                None,
                Some(ANSWER_AFTER.saturating_sub(Duration::from_millis(1)))
            ),
            "the second press of a double press answers nothing"
        );
        assert!(
            ANSWER_AFTER >= Duration::from_millis(500),
            "no system calls two presses further apart than this one"
        );
    }

    /// One call is asked at a time, the oldest held first, the rest waiting
    /// behind it, and the next as soon as one is answered here; and a call
    /// read is asked about only while it is that one.
    #[test]
    fn the_oldest_call_held_is_the_one_asked_about() {
        assert_eq!(asked(&[3, 5, 4], None), Some(3));
        assert_eq!(asked(&[5], None), Some(5));
        assert_eq!(asked(&[], None), None);
        assert_eq!(
            asked(&[3, 5, 4], Some(3)),
            Some(5),
            "the next, once answered"
        );
        assert_eq!(asked(&[3, 5, 4], Some(5)), Some(3));
        assert_eq!(asked(&[3], Some(3)), None);
        assert_eq!(
            (
                waiting(&[3, 5, 4], None),
                waiting(&[5], None),
                waiting(&[], None),
                waiting(&[3, 5, 4], Some(3)),
                waiting(&[3], Some(3)),
            ),
            (2, 0, 0, 1, 0)
        );
        let read = Pending::read(&held(None, "write")).expect("read");
        assert_eq!(kept(Some(read.clone()), Some(7)), Some(read.clone()));
        assert_eq!(
            kept(Some(read.clone()), Some(8)),
            None,
            "another call is the oldest"
        );
        assert_eq!(
            kept(Some(read), None),
            None,
            "a call the state lists no longer is asked about no longer"
        );
        assert_eq!(kept(None, Some(7)), None);
    }

    /// The window is shown for a question drawn while the state says it is
    /// hidden, once for each call; never where it is shown, where no state
    /// says, or where nothing is asked.
    #[test]
    fn a_question_drawn_in_a_hidden_window_shows_it_once_for_each_call() {
        assert!(raises(Some(7), Some(false), None));
        assert!(raises(Some(8), Some(false), Some(7)), "another call");
        assert!(
            !raises(Some(7), Some(false), Some(7)),
            "a window hidden again stays hidden for that call"
        );
        assert!(!raises(Some(7), Some(true), None), "shown already");
        assert!(!raises(Some(7), None, None), "no state says");
        assert!(!raises(None, Some(false), None), "nothing asked");
        assert!(!raises(None, Some(false), Some(7)));
    }

    /// A question stands from when it was first drawn in the window shown:
    /// the same question keeps its moment, another begins at now, as does
    /// one whose window was hidden meanwhile, and none stands where nothing
    /// is asked or the window is hidden.
    #[test]
    fn a_question_stands_from_when_it_was_drawn_in_the_window_shown() {
        assert_eq!(stood(None, Some(7), true, 10), Some((7, 10)));
        assert_eq!(stood(Some((7, 10)), Some(7), true, 20), Some((7, 10)));
        assert_eq!(
            stood(Some((7, 10)), Some(8), true, 20),
            Some((8, 20)),
            "another question has not stood yet"
        );
        assert_eq!(stood(Some((7, 10)), Some(7), false, 20), None, "hidden");
        assert_eq!(stood(None, Some(7), false, 20), None);
        assert_eq!(stood(Some((7, 10)), None, true, 20), None, "nothing asked");
    }

    /// An answer the daemon took stays answered, one it did not take is
    /// asked again, and the word for another call changes nothing.
    #[test]
    fn an_answer_the_daemon_did_not_take_is_asked_again() {
        assert_eq!(settled(Some(7), 7, true), Some(7));
        assert_eq!(settled(Some(7), 7, false), None);
        assert_eq!(settled(Some(7), 6, false), Some(7));
        assert_eq!(settled(None, 7, false), None);
        assert_eq!(settled(None, 7, true), None);
    }

    /// The line says what the client decided: its sentence and its offer in
    /// the locale, its control found by the offer's word, and its deadline
    /// and countdown only where it counts down.
    #[test]
    pub(crate) fn the_line_is_what_the_client_decided() {
        for locale in Locale::ALL.iter().copied() {
            let counting = line(
                Line {
                    said: Said::NotRunning,
                    offer: Offer::RestoreNow,
                    deadline_ms: Some(1_234),
                },
                locale,
            );
            assert_eq!(counting.said, said(Text::AlertNotRunning, locale));
            assert_eq!(counting.offer, said(Text::AlertRestoreNow, locale));
            assert_eq!(counting.action, "restore");
            assert_eq!(counting.deadline.as_deref(), Some("1234"));
            assert_eq!(counting.countdown, Some(countdown(locale)));
            let stopped = line(
                Line {
                    said: Said::Stopped,
                    offer: Offer::Start,
                    deadline_ms: None,
                },
                locale,
            );
            assert_eq!(stopped.said, said(Text::AlertStopped, locale));
            assert_eq!(stopped.offer, said(Text::AlertStart, locale));
            assert_eq!(stopped.action, "start");
            assert_eq!((stopped.deadline, stopped.countdown), (None, None));
        }
        assert_eq!(offer_of("restore"), Some(Offer::RestoreNow));
        assert_eq!(offer_of("start"), Some(Offer::Start));
        assert_eq!(offer_of("window.close"), None);
    }

    /// The region is drawn by the design system's components: nothing while
    /// nothing stands over the interface; the line in the danger tone, as a
    /// line, with its deadline and its control; and the question as an alert
    /// dialog shown, with no control that closes it but its two answers,
    /// every text escaped.
    #[test]
    fn the_region_is_drawn_by_the_design_systems_components() {
        assert_eq!(
            markup(&View::default()),
            format!(
                r#"<div id="noctua-over" class="contents" data-noctua-answer-after="{}"></div>"#,
                nc_catalog::DAEMON.interface_answer_after_ms
            ),
            "the region writes the bound a press is held to, for the page"
        );
        let lost = view(
            None,
            true,
            None,
            Some(Line {
                said: Said::NotRunning,
                offer: Offer::RestoreNow,
                deadline_ms: Some(1_234),
            }),
            Locale::En,
        );
        let drawn = markup(&lost);
        for part in [
            r#"class="nd-message-bar""#,
            r#"role="alert""#,
            r#"data-nd-tone="danger""#,
            r#"data-nd-presentation="line""#,
            r#"data-nd-deadline="1234""#,
            r#"data-nd-action="restore""#,
            "The local server is not running",
            "Restore now",
        ] {
            assert!(drawn.contains(part), "{part} in {drawn}");
        }
        assert!(!drawn.contains("nd-dialog"), "{drawn}");
        let pending = Pending::read(&held(Some("agent-1"), "irreversible")).expect("read");
        let drawn = markup(&view(
            Some((&pending, None, 1)),
            true,
            None,
            None,
            Locale::En,
        ));
        assert!(
            drawn.contains(r#"<div class="nd-dialog wrap-anywhere" data-nd-dialog="confirm-7""#),
            "the question's every text breaks where it must, an argument of one long word \
             among them: {drawn}"
        );
        assert!(
            crate::sheet::SHEET.contains(".wrap-anywhere{overflow-wrap:anywhere}"),
            "the question breaks its texts by a utility the sheet holds"
        );
        for part in [
            r#"data-nd-dialog="confirm-7""#,
            r#"data-nd-shown="true""#,
            r#"data-nd-dismissible="false""#,
            r#"role="alertdialog""#,
            "nd-dialog-decline",
            "nd-dialog-confirm",
            "nd-dialog-mark",
            "Asked by the agent agent-1. Call 7, 1 more waiting.",
            "&#60;b&#62;all&#60;/b&#62;",
        ] {
            assert!(drawn.contains(part), "{part} in {drawn}");
        }
        assert!(!drawn.contains("<b>all"), "{drawn}");
        assert!(!drawn.contains("nd-dialog-close"), "{drawn}");
        assert!(!drawn.contains("nd-message-bar"), "{drawn}");
        let own = Pending::read(&held(None, "write")).expect("read");
        let drawn = markup(&view(Some((&own, None, 0)), true, None, None, Locale::En));
        assert!(
            drawn.contains("Asked by you, from outside this window. Call 7."),
            "{drawn}"
        );
        assert!(!drawn.contains("nd-dialog-mark"), "{drawn}");
    }

    /// What the next undo takes back is said by its label, with the agent
    /// whose call kept it; no step is said as none; and an answer of another
    /// shape says nothing.
    #[test]
    fn the_next_undo_is_said_by_its_label_and_its_agent() {
        let step = |agent: Value| {
            Value::object([(
                "undo",
                Value::object([
                    ("agent", agent),
                    ("barrier", Value::Bool(false)),
                    ("committed_at_ms", Value::Integer(1)),
                    ("label", Value::text("Rename a file")),
                    ("unit", Value::text("01")),
                ]),
            )])
        };
        assert_eq!(
            step_said(&step(Value::Null), Locale::En).as_deref(),
            Some("Undo takes back: Rename a file")
        );
        assert_eq!(
            step_said(&step(Value::text("agent-1")), Locale::En).as_deref(),
            Some("Undo takes back: Rename a file (made by the agent agent-1)")
        );
        assert_eq!(
            step_said(&Value::object([("undo", Value::Null)]), Locale::PtBR),
            Some("Não há nada para desfazer".to_owned())
        );
        assert_eq!(step_said(&step(Value::Bool(true)), Locale::En), None);
        assert_eq!(
            step_said(&Value::object([("undo", Value::Bool(true))]), Locale::En),
            None
        );
        assert_eq!(step_said(&Value::Null, Locale::En), None);
    }
}
