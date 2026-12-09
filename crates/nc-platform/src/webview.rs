//! The one call that puts a webview into a window, and the one address a
//! custom protocol's pages are at, which each system makes its own way
//! (`NOCTUA.md §2.7`, §4): behind the `webview` feature, which only the
//! desktop interface turns on.
//!
//! **Linux builds it through GTK**, into the box `tao` keeps in every window,
//! because `wry`'s other path takes the window's raw handle, which is an X
//! window's alone — a Wayland session would have no webview at all. **macOS
//! and Windows build it on the window's own handle**, which is the only path
//! `wry` has there. **A custom protocol's page is at `<scheme>://localhost/`
//! on Linux and macOS, and at `http://<scheme>.localhost/` on Windows**
//! (`origin`), where `WebView2` serves a custom scheme under a host of its
//! own. **A webview keeps nothing of its own** (`Kept`): its store is
//! ephemeral on every system, and Windows alone, whose `WebView2` keeps a
//! user data folder even then, is handed the folder to keep it in — on Linux
//! no store with a folder is built at all, since `WebKitGTK` given one still
//! makes its cache and its HSTS store under the user's own directories, by the
//! executable's name. **On macOS a window kept hidden can be drawn before its
//! first show** (`unoccluded`, `Unseen`, `repaint`): `WebKit`'s window
//! occlusion detection turned off on its webview, the window drawn once out
//! of sight, and its page repainted whole there, through what `macos.rs`
//! sends and calls, where nothing is done on any other system. Every other decision about the window and its webview —
//! when a window is drawn out of sight among them — is the desktop's, made
//! the same on every system.
//!
//! # What this answers (`§2.4`)
//!
//! A window whose GTK box is gone — a webview built nowhere — refused by name
//! rather than built into a window it is not in. What the webview loads, and
//! what it may ask of the process, are the desktop's to decide.
//!
//! **No test is written here**, since a test in a module the feature hides is
//! a test hidden from every run that leaves the feature off: the desktop's own
//! suites build a window and its webview through this, on each system, in a
//! process of their own — `apps/desktop/tests/the_window_opens_hidden.rs`
//! loads the document from `origin` through `into` and `Kept`, so an address
//! another system's spelling answers nothing and fails the probe, and both it
//! and `apps/desktop/tests/the_window_follows_its_daemon.rs` hand the window a
//! home of their own and hold that nothing was written in it.

#![cfg(feature = "webview")]

use core::fmt;

/// Why a webview was not put into a window.
#[derive(Debug)]
pub enum Unbuilt {
    /// The window holds no box a webview could be put in: on Linux, `tao`
    /// keeps one in every window it builds, so this is a window not built by
    /// it.
    NoBox,
    /// The system's webview refused, saying why.
    Refused(wry::Error),
}

impl fmt::Display for Unbuilt {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoBox => formatter.write_str(
                "the window holds no box a webview could be put in, so no webview was built",
            ),
            Self::Refused(error) => {
                write!(formatter, "the system's webview was not built: {error}")
            }
        }
    }
}

impl core::error::Error for Unbuilt {}

/// The webview `builder` describes, built into `window` the way this system
/// builds one: into the window's GTK box on Linux, on its handle elsewhere.
///
/// # Errors
///
/// [`Unbuilt::NoBox`] for a window with no box to put it in, and
/// [`Unbuilt::Refused`] with what the system's webview said.
pub fn into<'a>(
    builder: wry::WebViewBuilder<'a>,
    window: &'a tao::window::Window,
) -> Result<wry::WebView, Unbuilt> {
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowExtUnix as _;
        use wry::WebViewBuilderExtUnix as _;
        let container = window.default_vbox().ok_or(Unbuilt::NoBox)?;
        builder.build_gtk(container).map_err(Unbuilt::Refused)
    }
    #[cfg(not(target_os = "linux"))]
    {
        builder.build(window).map_err(Unbuilt::Refused)
    }
}

/// What a webview keeps of its own: built to keep nothing — its store
/// ephemeral on every system, `WebKitGTK`'s ephemeral context, `WKWebView`'s
/// store kept in memory, `WebView2` in private — and, where the system's
/// webview keeps a folder even so, Windows' `WebView2`, the folder it was
/// handed.
#[derive(Debug)]
pub struct Kept(Option<wry::WebContext>);

impl Kept {
    /// What a webview keeps, `folder` the one it keeps a folder in where its
    /// system's webview keeps one at all: on Windows alone. Elsewhere no
    /// store with a folder is built, since `WebKitGTK` given one still writes
    /// under the user's own directories.
    #[must_use]
    pub fn in_folder(folder: &std::path::Path) -> Self {
        Self(cfg!(windows).then(|| wry::WebContext::new(Some(folder.to_path_buf()))))
    }

    /// What a webview that keeps nothing of its own is built with: in
    /// private, and handed the folder where one is kept; every other
    /// attribute the system's own, for its caller to set.
    pub fn attributes(&mut self) -> wry::WebViewAttributes<'_> {
        let mut attributes = wry::WebViewAttributes::default();
        attributes.context = self.0.as_mut();
        attributes.incognito = true;
        attributes
    }
}

/// On macOS, `WebKit`'s window occlusion detection turned off on
/// `webview`, where `WebKit` answers its switch: whether it was — never on
/// any other system, whose webview has no such detection to turn off.
///
/// **Why** (`NOCTUA.md §12.10`): `WKWebView` marks its page visible only once
/// `AppKit` reports its window no longer occluded, which a probe on the hosted
/// macOS runner measured about 30 ms after each show, and 150 ms to over a
/// second after some first shows; with it off, the page learned it was
/// visible 3 to 5 ms after the show. And a window drawn out of sight
/// ([`Unseen`]) is drawn only so, since a window `AppKit` counts as occluded
/// is one `WebKit` does not draw. **What it costs**: with it off, `WebKit`
/// counts a page visible whenever its window is ordered in and its view is
/// not hidden — its own `isViewVisible` asks the window's occlusion only
/// while the detection is on, and never asks which Space the window is on —
/// so a shown window's page runs as one in view, its timers, its animation
/// frames and the prompt's caret at their full rate, wherever that window is:
/// covered by other windows, on another Space, under a locked screen or on a
/// display that sleeps. That is a Mac's power, spent on every window this
/// opens, shown or drawn out of sight; whether a person's Mac slows such a
/// page by other means is what only a person at one can check (`AGENTS.md`,
/// What is deliberately not claimed).
///
/// **The switch is `WebKit`'s own and not of its published interface**
/// (`_setWindowOcclusionDetectionEnabled:`), so it is sent only once the
/// view answers that it responds to it: a `WebKit` without it is left as it
/// is, and its window drawn as it was before this existed — never drawn out
/// of sight, which the answer here decides.
#[must_use]
pub fn unoccluded(webview: &wry::WebView) -> bool {
    #[cfg(target_os = "macos")]
    {
        use wry::WebViewExtMacOS as _;
        let view = webview.webview();
        crate::macos::occlusion_detection_off(std::ptr::from_ref(&*view).cast_mut().cast())
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = webview;
        false
    }
}

/// On macOS, `WebKit` asked to paint `webview`'s page whole and present that
/// drawing, `then` run once it has — once, on the event loop's thread —
/// whether it was asked: never on any other system, where `then` is let go
/// and never runs, as it is where `WebKit` does not answer the call.
///
/// **Why** (`NOCTUA.md §12.10`): a window drawn out of sight ([`Unseen`]) is
/// put away once its page says it drew a frame there, a word the hosted
/// macOS runner measured said 36 to 96 ms after the window was drawn so in 50
/// of 120 reopenings after a crash, and 42 of those 50 shows then waited 161
/// ms to 1.34 s for their first drawing. A probe of that runner found where
/// the time went: with no GPU process of its own, the page's web process
/// paints its layers itself, and its first accelerated flush blocks its main
/// thread once, for 0.3 to 1.3 s, anchored to the page's first paint, not to
/// the window — so the page's two animation frames, with nothing new to
/// paint, say their word before that flush is done, and the next paint, the
/// show's, pays for it. **A forced repaint paints every layer again**, so its
/// flush waits for the one still running, and `WebKit` runs its completion
/// once the drawing after it was presented: the desktop puts the window away
/// only then (`nc_desktop::host`). Measured by that probe on the runner's
/// other machine, where the stall does not happen — asked as the window was
/// drawn out of sight, not at the page's word as the desktop asks it — the
/// completion came 15 to 588 ms after that, in some reopenings before the
/// page's word.
///
/// **`WKPageForceRepaint` is `WebKit`'s own and not of its published
/// interface**, and the page it is called on is reached by
/// `_pageRefForTransitionToWKWebView`, which the view is asked only once it
/// answers that it responds to it: a `WebKit` without either is asked
/// nothing, and the window is put away at its page's word as it was before
/// this existed.
#[must_use]
pub fn repaint(webview: &wry::WebView, then: Box<dyn FnOnce()>) -> bool {
    #[cfg(target_os = "macos")]
    {
        use wry::WebViewExtMacOS as _;
        let view = webview.webview();
        crate::macos::repaint(std::ptr::from_ref(&*view).cast_mut().cast(), then)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = (webview, then);
        false
    }
}

/// Whether this system draws a window kept hidden out of sight before its
/// first show ([`Unseen`]): macOS alone, where `WebKit` answers its occlusion
/// switch ([`unoccluded`]) — which the benchmark's suite holds of every
/// window the daemon keeps ready there, and of none elsewhere.
pub const DRAWS_OUT_OF_SIGHT: bool = cfg!(target_os = "macos");

/// Whether a webview built focused takes the system's focus for its window,
/// hidden as it is built: Windows alone.
///
/// There `wry` focuses a webview it builds by `WebView2`'s `MoveFocus`. On
/// Linux a webview built focused is GTK's `grab_focus` on it, the widget of
/// its window that keys reach, which takes no focus from the system; macOS
/// reads no such setting.
pub const BUILT_FOCUSED_TAKES_THE_FOCUS: bool = cfg!(windows);

/// Whether the system holds `window` in front, read off the system itself —
/// on Windows, whether it is the foreground window; nothing elsewhere, where
/// the windowing library's word that a window took or lost the focus is the
/// system's own.
///
/// **Windows gives the foreground back to a window with no word to it.** On
/// the hosted runner, once a second desktop that had taken the foreground
/// ended, Windows put the first window back in front with its own handle
/// holding the keyboard, and the window was told nothing: no activation, no
/// focus — read with the activation and focus messages its window procedure
/// was sent logged, and `tao` said no `Focused` — so it went on acting as one
/// that lost the focus, its page holding no keyboard, and a Leader tap on it,
/// whose ask `tao` answers by nothing for a window already in front, changed
/// neither. The desktop reads this where it asks for the focus.
#[must_use]
pub fn in_front(window: &tao::window::Window) -> Option<bool> {
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowExtWindows as _;
        Some(crate::windows::in_front(window.hwnd()))
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

/// `window`, shown, handed the token of a compositor's activation that came
/// with the Leader's tap that raised it (`crate::leader::ACTIVATION_VARIABLE`),
/// so the system gives it the keyboard and brings it in front: through GTK on
/// Linux, nothing elsewhere, where no such token is handed a program.
///
/// **GTK hands it to the compositor at once** (`gtk_window_set_startup_id`):
/// on Wayland, for a window GTK holds shown, it activates the window's
/// surface by it (`xdg_activation_v1.activate`), which a compositor honours
/// for a token it holds valid; on X11 it names the window's startup, which no
/// tap of this tree hands a token to. A window not shown yet is handed
/// nothing, since GTK hands on a token only for a window it holds shown —
/// which is why the desktop calls this where it asks for the focus, once the
/// system holds the window visible. A token that is not one
/// (`crate::leader::is_activation`) is handed nothing, since GTK takes it as
/// a C string.
///
/// **Asking for the focus after it is still the caller's**: GTK's own ask, with
/// no token left, makes one of its own, which a compositor that honoured the
/// first answers by nothing.
pub fn activated(window: &tao::window::Window, token: &str) {
    if !crate::leader::is_activation(token) {
        return;
    }
    #[cfg(target_os = "linux")]
    {
        use gtk::prelude::GtkWindowExt as _;
        use tao::platform::unix::WindowExtUnix as _;
        window.gtk_window().set_startup_id(token);
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = window;
    }
}

/// A window kept hidden, drawn once out of sight before its first show, on
/// macOS — so its first drawing can be made before its first show rather
/// than at it — until [`Unseen::ended`] puts it away as it was.
///
/// **Why** (`NOCTUA.md §12.10`): a `WKWebView` window that was never shown
/// makes its first drawing at its first show, which on the hosted macOS
/// runner sometimes took 150 ms to nearly a second — the window the daemon
/// keeps ready, measured by a probe as a reopening after a crash at 415 and
/// 534 ms at the 95th percentile, its median 78 and 101; drawn once out of
/// sight first, in the same job, 51 and 52 ms, its median 35 and 37. **That
/// probe's window asked for no typeface at once**, where the one that ships
/// asks for every one (`nc_desktop::page::SCRIPT`), and ran the benchmark
/// alone. The one that ships, after the gate's other suites, drew its first
/// frame 514 to 752 ms after it was drawn out of sight in 38 of the 73
/// reopenings the four CI runs that measured it showed while it was, and each
/// show waited for that frame; where the 600 ms it was then drawn for had
/// passed first, all 7 were drawn in time. **So the desktop puts it away once
/// its page says it drew a frame** — every face it asked for settled first,
/// then two animation frames — **and `WebKit`, asked then to repaint the
/// page whole, says it presented that drawing** ([`repaint`]), since the
/// page's word alone was measured said before the window drew
/// (`nc_desktop::page::DREW`); or at a bound, and calls the window ready
/// only then. When it is drawn is the desktop's to decide
/// (`nc_desktop::host::draws_unseen`).
///
/// **Drawn so that no person sees it, or reaches it**: unable to become the
/// key window — and so the main one — its alpha nought, every click let
/// through, out of Mission Control, `Exposé` and the window cycle, and
/// ordered behind every other window; and put away by being ordered out and
/// given back its alpha, its clicks, its collection behaviour and whether it
/// can become the key window exactly as they were.
#[derive(Debug)]
pub struct Unseen {
    /// What the window was, which it is given back.
    #[cfg(target_os = "macos")]
    was: crate::macos::Was,
    /// Nothing: no window is drawn out of sight on any other system, so
    /// none is ever made there.
    #[cfg(not(target_os = "macos"))]
    never: core::convert::Infallible,
}

impl Unseen {
    /// `window`, hidden, drawn out of sight; nothing on any system but
    /// macOS, where a window is drawn as it is first shown and nothing is
    /// done.
    #[must_use]
    pub fn drawn(window: &tao::window::Window) -> Option<Self> {
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::WindowExtMacOS as _;
            let was = crate::macos::was(window.ns_window())?;
            window.set_focusable(false);
            crate::macos::out_of_sight(window.ns_window(), was);
            Some(Self { was })
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = window;
            None
        }
    }

    /// `window`, drawn out of sight by [`Unseen::drawn`], put away as it
    /// was — able to become the key window again where it was: whether it
    /// reads back exactly as it was, and was neither the key window nor the
    /// main one as it was put away.
    #[must_use]
    pub fn ended(self, window: &tao::window::Window) -> bool {
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::WindowExtMacOS as _;
            let unfocused = crate::macos::in_sight_again(window.ns_window(), self.was);
            window.set_focusable(self.was.focusable());
            unfocused && crate::macos::reads_as(window.ns_window(), self.was)
        }
        #[cfg(not(target_os = "macos"))]
        {
            let _ = window;
            match self.never {}
        }
    }
}

/// The address of the root of the pages a custom protocol named `scheme`
/// serves, as this system's webview loads them, ending in `/`:
/// `<scheme>://localhost/` on Linux and macOS, and `http://<scheme>.localhost/`
/// on Windows.
#[must_use]
pub fn origin(scheme: &str) -> String {
    if cfg!(windows) {
        format!("http://{scheme}.localhost/")
    } else {
        format!("{scheme}://localhost/")
    }
}
