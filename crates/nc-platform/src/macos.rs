//! The macOS half of the Leader's delivery: Carbon's hotkey registration, the
//! one global hotkey macOS gives a program that is not an accessibility
//! client ([`crate::leader`], `NOCTUA.md §12.8`); **and the messages a
//! window kept hidden is drawn by before its first show** ([`crate::webview`],
//! `NOCTUA.md §12.10`): `WebKit`'s window occlusion detection turned off on a
//! `WKWebView`, an `NSWindow` drawn once out of sight and put away again as it
//! was, and `WebKit` asked to repaint the view's page whole and say when that
//! drawing was presented (`WKPageForceRepaint`); **and the keyboard layout's
//! labels** ([`crate::keyboard`], `NOCTUA.md §12.9`), read by `UCKeyTranslate`
//! over the current layout's own table ([`layout_texts`]), which Core
//! Foundation answers the bytes of.
//!
//! **`RegisterEventHotKey` with a handler on the application's event
//! target.** The system sends a `kEventHotKeyPressed` event to the
//! application when the chord goes down, whichever application has the
//! focus, and nothing of any other key: no event tap is made, and no
//! permission of the person's is asked for or needed. The event is dispatched
//! from the main thread's run loop, so a registration delivers nothing until
//! the main thread runs the application's event loop, and it is made and
//! dropped on that thread.
//!
//! **Why the declarations are written here**, where the Windows half takes
//! `windows-sys`: Carbon's hotkey calls are six functions and two structures
//! of two integers each, fixed since Mac OS X 10.0, and the crates that
//! declare them bring the rest of Carbon and Core Foundation with them.
//!
//! **And why the Objective-C runtime is asked by hand**: the messages are
//! fourteen, each to an object `tao` or `wry` already made and holds, and the
//! crates that declare `AppKit` and `WebKit` bring the rest of both with
//! them. Each message is sent through `objc_msgSend` as a function of the
//! exact signature of the method it reaches ([`Message`]), so no argument
//! and no answer is read as a type the method does not take or give. **The
//! one function of `WebKit`'s own that is called, `WKPageForceRepaint`, is
//! found by `dlsym` while the program runs** and called as the signature
//! `WebKit`'s `WKPage.h` gives it, with a plain C function as its completion,
//! so no block is written: a `WebKit` without it, or a view without the page
//! it is called on, is asked nothing.
//!
//! **Every `unsafe` block says, beside it, why each pointer it hands the
//! system is valid for the call, and what is freed where.** What a handler is
//! handed back is one allocation, a [`Pressed`], which the [`HotKey`] holds
//! and lets go only when it is dropped, after the handler that reads it is
//! removed; and what a repaint's completion is handed back is one box, made
//! as the repaint is asked and freed by the completion as it runs, once.
//! No message allocates: a selector the runtime registers is never freed,
//! and every object a message names is one its caller holds.

#![cfg(target_os = "macos")]

#[cfg(feature = "webview")]
use std::ffi::{CStr, c_char};
use std::ffi::{c_ulong, c_void};
use std::ptr::null_mut;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::leader::{Call, OnPress};

/// Carbon's status: zero, or why not.
type OsStatus = i32;

/// The class keyboard events are of (`kEventClassKeyboard`, `'keyb'`).
const EVENT_CLASS_KEYBOARD: u32 = u32::from_be_bytes(*b"keyb");

/// A registered hotkey going down (`kEventHotKeyPressed`).
const EVENT_HOT_KEY_PRESSED: u32 = 5;

/// The parameter a hotkey event carries its identifier in: its direct
/// object, `kEventParamDirectObject`, `'----'`.
const PARAM_DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

/// The type of that parameter (`typeEventHotKeyID`, `'hkid'`).
const TYPE_EVENT_HOT_KEY_ID: u32 = u32::from_be_bytes(*b"hkid");

/// What a handler answers for an event that is not its own, so the next
/// handler is asked (`eventNotHandledErr`).
const EVENT_NOT_HANDLED: OsStatus = -9874;

/// The signature every hotkey of this module carries: its identifiers are
/// told from another library's by it.
const SIGNATURE: u32 = u32::from_be_bytes(*b"ncLK");

/// The identifier the next hotkey takes, so two registered in one process are
/// two.
static NEXT: AtomicU32 = AtomicU32::new(1);

/// `EventTypeSpec`: an event's class and kind.
#[repr(C)]
struct EventTypeSpec {
    /// The event's class.
    class: u32,
    /// The event's kind within it.
    kind: u32,
}

/// `EventHotKeyID`: whose a hotkey is, and which of theirs.
#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq)]
struct EventHotKeyId {
    /// Whose.
    signature: u32,
    /// Which.
    id: u32,
}

/// `EventHandlerUPP`: what Carbon calls with an event.
type Handler = extern "C" fn(call: *mut c_void, event: *mut c_void, data: *mut c_void) -> OsStatus;

// SAFETY: these are Carbon's own declarations (`CarbonEvents.h`,
// `CarbonEventsCore.h`), layout for layout: every `…Ref` is a pointer to a
// structure only Carbon reads, `ItemCount` and `ByteCount` are `unsigned
// long`, `OSStatus`, `OSType`, `OptionBits` and the event's names are 32-bit
// integers, and `EventHotKeyID` is passed by value as two of them.
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetApplicationEventTarget() -> *mut c_void;
    fn InstallEventHandler(
        target: *mut c_void,
        handler: Handler,
        count: c_ulong,
        types: *const EventTypeSpec,
        data: *mut c_void,
        installed: *mut *mut c_void,
    ) -> OsStatus;
    fn RemoveEventHandler(installed: *mut c_void) -> OsStatus;
    fn RegisterEventHotKey(
        code: u32,
        modifiers: u32,
        id: EventHotKeyId,
        target: *mut c_void,
        options: u32,
        registered: *mut *mut c_void,
    ) -> OsStatus;
    fn UnregisterEventHotKey(registered: *mut c_void) -> OsStatus;
    fn GetEventParameter(
        event: *mut c_void,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        size: c_ulong,
        actual_size: *mut c_ulong,
        data: *mut c_void,
    ) -> OsStatus;
}

// SAFETY: these are the system's own declarations, layout for layout — Text
// Input Sources' (`TextInputSources.h`), the keyboard type's
// (`LowMem.h`) and the key's translation by a layout's table
// (`UnicodeUtilities.h`), which Carbon's umbrella exports: a
// `TISInputSourceRef`, a `CFStringRef` and a `CFDataRef` are pointers to
// objects only the system reads, `UCKeyboardLayout` a table the call reads,
// `UInt16`, `UInt32` and `OptionBits` integers of 16 and 32 bits, `UniChar` 16
// bits, `UniCharCount` an `unsigned long`, and the keyboard's type a byte.
#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    #[link_name = "kTISPropertyUnicodeKeyLayoutData"]
    static UNICODE_KEY_LAYOUT_DATA: *const c_void;
    fn TISCopyCurrentKeyboardLayoutInputSource() -> *mut c_void;
    fn TISGetInputSourceProperty(source: *mut c_void, key: *const c_void) -> *mut c_void;
    fn LMGetKbdType() -> u8;
    fn UCKeyTranslate(
        layout: *const c_void,
        code: u16,
        action: u16,
        modifiers: u32,
        keyboard: u32,
        options: u32,
        dead: *mut u32,
        most: c_ulong,
        length: *mut c_ulong,
        text: *mut u16,
    ) -> OsStatus;
}

// SAFETY: Core Foundation's own declarations (`CFData.h`, `CFBase.h`): a
// `CFDataRef` and a `CFTypeRef` are pointers to objects only the system
// reads, and the bytes of a data object are answered as a pointer to them.
#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFDataGetBytePtr(data: *const c_void) -> *const u8;
    fn CFRelease(object: *const c_void);
}

/// What the current keyboard layout types at each key of the vocabulary that
/// prints a character, with nothing held ([`crate::keyboard`], `NOCTUA.md
/// §12.8`): **`UCKeyTranslate` over the layout's own Unicode table**, for the
/// key's virtual keycode, as a key cap would show it (`kUCKeyActionDisplay`)
/// and with no dead key begun (`kUCKeyTranslateNoDeadKeysMask`), so a dead
/// key answers its own accent.
///
/// **Called on the main thread**, where macOS reads its input sources; the
/// source it copies is released before this returns, and the table it reads
/// is that source's, read while the source is held.
///
/// # Errors
///
/// Why no layout was read: macOS answered no current keyboard layout, or one
/// with no Unicode table.
pub(crate) fn layout_texts() -> Result<Vec<(nc_schema::keys::Key, Option<String>)>, String> {
    /// The action of a key drawn on a key cap (`kUCKeyActionDisplay`).
    const DISPLAY: u16 = 3;
    /// A dead key translated as its accent, with no state begun
    /// (`kUCKeyTranslateNoDeadKeysMask`).
    const NO_DEAD_KEYS: u32 = 1;
    // SAFETY: the call takes nothing and answers a source this holds a
    // reference to, released below, or null.
    let source = unsafe { TISCopyCurrentKeyboardLayoutInputSource() };
    if source.is_null() {
        return Err("macOS answered no current keyboard layout".to_owned());
    }
    // SAFETY: `source` is the source copied above, held; the key is the
    // system's own constant; the data answered is the source's, not this
    // one's to release, and valid while the source is held.
    let data = unsafe { TISGetInputSourceProperty(source, UNICODE_KEY_LAYOUT_DATA) };
    let texts = if data.is_null() {
        Err("the current keyboard layout has no Unicode table to read".to_owned())
    } else {
        // SAFETY: `data` is the source's data object, held with it.
        let table = unsafe { CFDataGetBytePtr(data) };
        // SAFETY: the call takes nothing and answers a byte.
        let keyboard = u32::from(unsafe { LMGetKbdType() });
        Ok(nc_schema::keys::Key::ALL
            .into_iter()
            .filter(|key| crate::keyboard::prints(*key))
            .map(|key| {
                let mut dead = 0_u32;
                let mut typed = [0_u16; 4];
                let mut length: c_ulong = 0;
                let room = c_ulong::try_from(typed.len()).unwrap_or(0);
                let code = u16::from(crate::leader::physical(key).mac);
                let typed_at = typed.as_mut_ptr();
                // SAFETY: `table` is the layout's table, read while its
                // source is held; `dead`, `length` and `typed_at`, the start of
                // `typed`, are locals the call writes, `typed` of the length
                // it is told; the rest are integers.
                let status = unsafe {
                    UCKeyTranslate(
                        table.cast(),
                        code,
                        DISPLAY,
                        0,
                        keyboard,
                        NO_DEAD_KEYS,
                        &raw mut dead,
                        room,
                        &raw mut length,
                        typed_at,
                    )
                };
                let written = usize::try_from(length).unwrap_or(0).min(typed.len());
                let text = (status == 0)
                    .then(|| String::from_utf16(&typed[..written]).ok())
                    .flatten();
                (key, text)
            })
            .collect())
    };
    let held = source.cast_const();
    // SAFETY: `held` is the copy made above, released once, here, after the
    // last read of its table.
    unsafe { CFRelease(held) };
    texts
}

/// What a handler is handed back with each event: which hotkey is its own,
/// and what a press of it is handed to.
struct Pressed {
    /// The hotkey this handler answers for.
    id: EventHotKeyId,
    /// What its press is handed to.
    on_press: OnPress,
}

/// The handler: calls `on_press` for a press of its own hotkey, and passes
/// every other event on.
extern "C" fn handler(_call: *mut c_void, event: *mut c_void, data: *mut c_void) -> OsStatus {
    // SAFETY: `data` is the `Pressed` this handler was installed with, which
    // its `HotKey` holds until it has removed the handler, and nothing writes
    // it in between.
    let pressed = unsafe { &*data.cast::<Pressed>() };
    let mut id = EventHotKeyId {
        signature: 0,
        id: 0,
    };
    // SAFETY: `event` is the event Carbon is dispatching, valid for this
    // call; `id` is a local of the size handed beside it, which is all Carbon
    // writes; and the two outputs not asked for are null, which it allows.
    let status = unsafe {
        GetEventParameter(
            event,
            PARAM_DIRECT_OBJECT,
            TYPE_EVENT_HOT_KEY_ID,
            null_mut(),
            size_of::<EventHotKeyId>() as c_ulong,
            null_mut(),
            (&raw mut id).cast(),
        )
    };
    if status != 0 || id != pressed.id {
        return EVENT_NOT_HANDLED;
    }
    (pressed.on_press)();
    0
}

/// A hotkey registered with Carbon: unregistered, and its handler removed,
/// when this drops.
///
/// It holds raw pointers, so it is not `Send`: Carbon's event target is the
/// main thread's, where this is made and dropped.
pub(crate) struct HotKey {
    /// Carbon's registration (`EventHotKeyRef`).
    registered: *mut c_void,
    /// Carbon's handler (`EventHandlerRef`).
    installed: *mut c_void,
    /// What the handler reads, let go once this has removed the handler.
    pressed: Rc<Pressed>,
}

impl core::fmt::Debug for HotKey {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("HotKey")
            .field("id", &self.pressed.id.id)
            .finish_non_exhaustive()
    }
}

impl HotKey {
    /// Registers the key macOS numbers `code`, held with `modifiers` as
    /// they are written for Carbon, and hands each press to `on_press`.
    ///
    /// # Errors
    ///
    /// The call that failed and the status Carbon gave it, with nothing left
    /// installed.
    pub(crate) fn register(
        code: u32,
        modifiers: u32,
        on_press: OnPress,
    ) -> Result<Self, (Call, OsStatus)> {
        let id = EventHotKeyId {
            signature: SIGNATURE,
            id: NEXT.fetch_add(1, Ordering::Relaxed),
        };
        let pressed = Rc::new(Pressed { id, on_press });
        let kinds = [EventTypeSpec {
            class: EVENT_CLASS_KEYBOARD,
            kind: EVENT_HOT_KEY_PRESSED,
        }];
        let mut installed = null_mut();
        // SAFETY: the target is the application's own, which Carbon makes and
        // keeps; `kinds` is one `EventTypeSpec`, as the count beside it says,
        // and Carbon copies it before returning; the data is the address of
        // the `Pressed` the `Rc` holds, which does not move and is let go
        // only after the handler is removed, and which the handler only
        // reads; and `installed` is a local Carbon writes the handler's
        // reference to.
        let status = unsafe {
            InstallEventHandler(
                GetApplicationEventTarget(),
                handler,
                1,
                kinds.as_ptr(),
                Rc::as_ptr(&pressed).cast_mut().cast(),
                &raw mut installed,
            )
        };
        if status != 0 {
            return Err((Call::InstallEventHandler, status));
        }
        let mut registered = null_mut();
        // SAFETY: the target is the application's own again, `id` is passed
        // by value, and `registered` is a local Carbon writes the hotkey's
        // reference to.
        let status = unsafe {
            RegisterEventHotKey(
                code,
                modifiers,
                id,
                GetApplicationEventTarget(),
                0,
                &raw mut registered,
            )
        };
        if status != 0 {
            // SAFETY: `installed` is the handler installed above, removed
            // once, here; `pressed` is let go after it, as this returns.
            unsafe { RemoveEventHandler(installed) };
            return Err((Call::RegisterEventHotKey, status));
        }
        Ok(Self {
            registered,
            installed,
            pressed,
        })
    }

    /// Nothing: a test may not send a press on macOS, which the test that
    /// asks says in its output, by the system's name.
    #[cfg(test)]
    #[expect(
        clippy::unused_self,
        reason = "every system's registration answers this, and this one has nothing to send"
    )]
    pub(crate) const fn press(&self) -> bool {
        false
    }
}

impl Drop for HotKey {
    /// Gives the chord back and removes the handler; what the handler read
    /// is let go after it, with this.
    fn drop(&mut self) {
        // SAFETY: `registered` and `installed` are the references Carbon
        // handed `register`, each given back once, here.
        unsafe {
            UnregisterEventHotKey(self.registered);
            RemoveEventHandler(self.installed);
        }
    }
}

// **The Objective-C half is compiled with the webview alone** (`crate::webview`,
// behind the `webview` feature, which only the desktop interface turns on): each
// item below is the window's and its webview's, so a build of this crate for the
// daemon or the CLI, which link no webview, holds none of them — and none left
// there unused, which a build that lints them alone refuses on macOS.
//
// SAFETY: these are the Objective-C runtime's own declarations (`objc.h`,
// `message.h`): a selector is a pointer the runtime keeps, made from a C
// string it copies, and `objc_msgSend` is declared here taking nothing and
// answering nothing, which it never is called as — [`Message`] gives it the
// signature of the one method each message reaches before it is called.
#[cfg(feature = "webview")]
#[link(name = "objc", kind = "dylib")]
unsafe extern "C" {
    fn sel_registerName(name: *const c_char) -> *mut c_void;
    fn objc_msgSend();
}

// SAFETY: the dynamic linker's own declaration (`dlfcn.h`), in `libSystem`,
// which every program on macOS links: a handle — here [`EVERY_IMAGE`] — and
// the C string of a symbol's name, which it reads and keeps nothing of,
// answering the symbol's address, or null where no image loaded holds it.
#[cfg(feature = "webview")]
#[link(name = "System", kind = "dylib")]
unsafe extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}

/// The handle `dlsym` searches every image loaded with, in the order they
/// were loaded: `RTLD_DEFAULT`, which `dlfcn.h` writes as `(void *)-2`.
#[cfg(feature = "webview")]
const EVERY_IMAGE: *mut c_void = core::ptr::without_provenance_mut(usize::MAX - 1);

/// The selector `name` names, as the runtime registers it once for the
/// process.
#[cfg(feature = "webview")]
fn selector(name: &CStr) -> *mut c_void {
    // SAFETY: `name` is a C string ending in its NUL, which the runtime reads
    // and copies; the selector it answers is the runtime's, never freed.
    unsafe { sel_registerName(name.as_ptr()) }
}

/// A message sent to an object, by the signature of the method it reaches:
/// what it hands the method beside the receiver and the selector, and what
/// the method answers.
///
/// `BOOL` is one byte on every Mac — a `signed char` on Intel, a `bool` on
/// Apple silicon — and is read and written as one, `0` or `1`; `CGFloat` is a
/// `double`, `NSUInteger` an unsigned word and a pointer a word.
#[cfg(feature = "webview")]
#[derive(Clone, Copy)]
enum Message {
    /// A method taking nothing and answering a `BOOL`.
    AnswersBool,
    /// A method taking nothing and answering a `CGFloat`.
    AnswersFloat,
    /// A method taking nothing and answering an `NSUInteger`.
    AnswersWord,
    /// A method taking nothing and answering a pointer.
    AnswersPointer,
    /// `respondsToSelector:`: a selector, answering a `BOOL`.
    RespondsTo(*mut c_void),
    /// A method taking a `BOOL` and answering nothing.
    TakesBool(bool),
    /// A method taking a `CGFloat` and answering nothing.
    TakesFloat(f64),
    /// A method taking an `NSUInteger` and answering nothing.
    TakesWord(usize),
    /// A method taking an object — here always `nil` — and answering nothing.
    TakesNil,
}

/// What a method answered: its `BOOL` as `0` or `1`, its `CGFloat`, its
/// `NSUInteger`, or its pointer; nothing for a method that answers nothing.
#[cfg(feature = "webview")]
#[derive(Debug, Clone, Copy, PartialEq)]
enum Answer {
    /// Nothing.
    Nothing,
    /// A `BOOL`, read as true where it is not zero.
    Bool(bool),
    /// A `CGFloat`.
    Float(f64),
    /// An `NSUInteger`.
    Word(usize),
    /// A pointer, which the receiver keeps.
    Pointer(*mut c_void),
}

/// `message` sent to `receiver` by the selector named `name`.
///
/// # Safety
///
/// `receiver` is a live object the caller holds for the call, on the thread
/// `AppKit` asks it on — the main thread, for a window and its view — and it
/// answers `name` with a method of exactly the signature `message` gives.
#[cfg(feature = "webview")]
unsafe fn send(receiver: *mut c_void, name: &CStr, message: Message) -> Answer {
    // SAFETY: the type `objc_msgSend` is declared as above, which it is
    // never called as; each type below is the signature of one method, and
    // `objc_msgSend` is called as one only where the caller's promise says
    // the receiver answers the selector with that method.
    type Plain = unsafe extern "C" fn();
    type Bool = extern "C" fn(*mut c_void, *mut c_void) -> i8;
    type Float = extern "C" fn(*mut c_void, *mut c_void) -> f64;
    type Word = extern "C" fn(*mut c_void, *mut c_void) -> usize;
    type Pointer = extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type Responds = extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i8;
    type SetBool = extern "C" fn(*mut c_void, *mut c_void, i8);
    type SetFloat = extern "C" fn(*mut c_void, *mut c_void, f64);
    type SetWord = extern "C" fn(*mut c_void, *mut c_void, usize);
    type SetObject = extern "C" fn(*mut c_void, *mut c_void, *mut c_void);
    let sending = selector(name);
    let plain: Plain = objc_msgSend;
    // SAFETY: `objc_msgSend` is the runtime's trampoline, which jumps to the
    // method the receiver answers the selector with, leaving every argument
    // where the caller put it: called as that method's own signature — the
    // caller's promise above — it is that method called. Each transmute is
    // between two function pointers, which are one word on every target.
    unsafe {
        match message {
            Message::AnswersBool => {
                Answer::Bool(core::mem::transmute::<Plain, Bool>(plain)(receiver, sending) != 0)
            }
            Message::AnswersFloat => Answer::Float(core::mem::transmute::<Plain, Float>(plain)(
                receiver, sending,
            )),
            Message::AnswersWord => Answer::Word(core::mem::transmute::<Plain, Word>(plain)(
                receiver, sending,
            )),
            Message::AnswersPointer => Answer::Pointer(core::mem::transmute::<Plain, Pointer>(
                plain,
            )(receiver, sending)),
            Message::RespondsTo(asked) => Answer::Bool(
                core::mem::transmute::<Plain, Responds>(plain)(receiver, sending, asked) != 0,
            ),
            Message::TakesBool(value) => {
                core::mem::transmute::<Plain, SetBool>(plain)(receiver, sending, i8::from(value));
                Answer::Nothing
            }
            Message::TakesFloat(value) => {
                core::mem::transmute::<Plain, SetFloat>(plain)(receiver, sending, value);
                Answer::Nothing
            }
            Message::TakesWord(value) => {
                core::mem::transmute::<Plain, SetWord>(plain)(receiver, sending, value);
                Answer::Nothing
            }
            Message::TakesNil => {
                core::mem::transmute::<Plain, SetObject>(plain)(
                    receiver,
                    sending,
                    core::ptr::null_mut(),
                );
                Answer::Nothing
            }
        }
    }
}

/// `WebKit`'s window occlusion detection turned off on the `WKWebView` at
/// `view`, through its own switch, `_setWindowOcclusionDetectionEnabled:`,
/// **only where the view answers that it responds to it**; whether it was
/// turned off.
///
/// A `WebKit` without the switch — or a null view — is left as it is, and the
/// window drawn as it was before this existed.
///
/// `view` is a `WKWebView` `wry` made and the caller holds for the call, on
/// the main thread.
#[cfg(feature = "webview")]
pub(crate) fn occlusion_detection_off(view: *mut c_void) -> bool {
    if view.is_null() {
        return false;
    }
    let switch = selector(c"_setWindowOcclusionDetectionEnabled:");
    // SAFETY: `view` is a live `WKWebView` (above); every `NSObject` answers
    // `respondsToSelector:` with a selector, answering a `BOOL`.
    let responds = unsafe { send(view, c"respondsToSelector:", Message::RespondsTo(switch)) };
    if responds != Answer::Bool(true) {
        return false;
    }
    // SAFETY: the view answered that it responds to the switch, a method
    // taking a `BOOL` and answering nothing.
    unsafe {
        send(
            view,
            c"_setWindowOcclusionDetectionEnabled:",
            Message::TakesBool(false),
        )
    };
    true
}

/// What a repaint's completion runs, once, on the main thread.
#[cfg(feature = "webview")]
pub(crate) type Then = Box<dyn FnOnce()>;

/// `WKPageForceRepaintFunction`, the completion `WKPageForceRepaint` calls.
///
/// Called once the page it was handed was painted whole and that drawing
/// presented, with an error, `WebKit`'s own and never read here, and the
/// context it was handed.
#[cfg(feature = "webview")]
type Repainted = extern "C" fn(error: *mut c_void, context: *mut c_void);

/// `WKPageForceRepaint`, as `WKPage.h` declares it: a page, the context its
/// completion is handed back, and that completion.
///
/// # Safety
///
/// Called on the main thread with a page `WebKit` keeps live for the call
/// and a context the completion alone takes back, once.
#[cfg(feature = "webview")]
type ForceRepaint = unsafe extern "C" fn(page: *mut c_void, context: *mut c_void, then: Repainted);

/// The completion [`repaint`] hands `WKPageForceRepaint`: the [`Then`] the
/// context holds, taken back and run, and freed as it ends.
#[cfg(feature = "webview")]
extern "C" fn repainted(_error: *mut c_void, context: *mut c_void) {
    // SAFETY: `context` is the box `repaint` made of a `Then` and let go of
    // for this completion alone, which `WebKit` calls once, on the main
    // thread; taken back here, it is freed as this returns.
    let then = unsafe { Box::from_raw(context.cast::<Then>()) };
    then();
}

/// `WebKit` asked to paint the page of the `WKWebView` at `view` whole and
/// present that drawing, `then` run once it has — once, on the main thread —
/// through `WebKit`'s own `WKPageForceRepaint`, called on the page the view
/// answers `_pageRefForTransitionToWKWebView` with, **only where the view
/// answers that it responds to it and `dlsym` finds the function**; whether
/// it was asked.
///
/// Where it was not, `then` is let go and never runs. A completion `WebKit`
/// never makes keeps the one box it was handed, and its `then` never runs.
///
/// `view` is a `WKWebView` `wry` made and the caller holds for the call, on
/// the main thread.
#[cfg(feature = "webview")]
pub(crate) fn repaint(view: *mut c_void, then: Then) -> bool {
    if view.is_null() {
        return false;
    }
    let page_of = selector(c"_pageRefForTransitionToWKWebView");
    // SAFETY: `view` is a live `WKWebView` (above); every `NSObject` answers
    // `respondsToSelector:` with a selector, answering a `BOOL`.
    let responds = unsafe { send(view, c"respondsToSelector:", Message::RespondsTo(page_of)) };
    if responds != Answer::Bool(true) {
        return false;
    }
    // SAFETY: the view answered that it responds to it, a method taking
    // nothing and answering a `WKPageRef`, a pointer to the page the view
    // keeps for as long as it lives.
    let answered = unsafe {
        send(
            view,
            c"_pageRefForTransitionToWKWebView",
            Message::AnswersPointer,
        )
    };
    let Answer::Pointer(page) = answered else {
        return false;
    };
    if page.is_null() {
        return false;
    }
    // SAFETY: `EVERY_IMAGE` is the handle `dlsym` searches every image loaded
    // with, and the name is a C string ending in its NUL.
    let found = unsafe { dlsym(EVERY_IMAGE, c"WKPageForceRepaint".as_ptr()) };
    if found.is_null() {
        return false;
    }
    // SAFETY: `found` is the address of `WKPageForceRepaint`, a function of
    // exactly the signature `ForceRepaint` writes, as `WKPage.h` declares it;
    // the transmute is between a pointer and a function pointer, each one
    // word.
    let force = unsafe { core::mem::transmute::<*mut c_void, ForceRepaint>(found) };
    let context = Box::into_raw(Box::new(then)).cast::<c_void>(); // allow-logging: Box::into_raw hands WebKit the completion's box as its context, a closure and no string, which `repainted` takes back once
    // SAFETY: `page` is the view's own, live for the call; `context` is the
    // box above, which `repainted` alone takes back, once; and `repainted` is
    // a function of the signature the completion takes.
    unsafe { force(page, context, repainted) };
    true
}

/// What an `NSWindow` was before it was drawn out of sight, set back exactly
/// once it is put away: its alpha, its collection behaviour, whether it lets
/// every click through, and whether it can become the key window — which
/// `tao` answers, and sets, for the window it made, and which the window is
/// kept from while out of sight.
#[cfg(feature = "webview")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Was {
    /// `alphaValue`.
    alpha: f64,
    /// `collectionBehavior`.
    behaviour: usize,
    /// `ignoresMouseEvents`.
    ignores: bool,
    /// `canBecomeKeyWindow`.
    focusable: bool,
}

#[cfg(feature = "webview")]
impl Was {
    /// Whether the window could become the key window.
    pub(crate) const fn focusable(self) -> bool {
        self.focusable
    }
}

/// What the `NSWindow` at `window` is now, of what [`Was`] keeps; nothing
/// for a null window, or where an answer was not of its type.
///
/// `window` is an `NSWindow` `tao` made, which the caller holds on the main
/// thread.
#[cfg(feature = "webview")]
pub(crate) fn was(window: *mut c_void) -> Option<Was> {
    if window.is_null() {
        return None;
    }
    // SAFETY: `window` is a live `NSWindow` on the main thread (above);
    // `alphaValue` answers a `CGFloat`, `collectionBehavior` an `NSUInteger`,
    // and `ignoresMouseEvents` and `canBecomeKeyWindow` a `BOOL`.
    let (alpha, behaviour, ignores, focusable) = unsafe {
        (
            send(window, c"alphaValue", Message::AnswersFloat),
            send(window, c"collectionBehavior", Message::AnswersWord),
            send(window, c"ignoresMouseEvents", Message::AnswersBool),
            send(window, c"canBecomeKeyWindow", Message::AnswersBool),
        )
    };
    match (alpha, behaviour, ignores, focusable) {
        (
            Answer::Float(alpha),
            Answer::Word(behaviour),
            Answer::Bool(ignores),
            Answer::Bool(focusable),
        ) => Some(Was {
            alpha,
            behaviour,
            ignores,
            focusable,
        }),
        _ => None,
    }
}

/// Whether the `NSWindow` at `window` is the key window or the main one.
///
/// # Safety
///
/// `window` is a live `NSWindow` its caller holds, on the main thread.
#[cfg(feature = "webview")]
unsafe fn focused(window: *mut c_void) -> bool {
    // SAFETY: the caller's promise; both methods answer a `BOOL`.
    let (key, main) = unsafe {
        (
            send(window, c"isKeyWindow", Message::AnswersBool),
            send(window, c"isMainWindow", Message::AnswersBool),
        )
    };
    key == Answer::Bool(true) || main == Answer::Bool(true)
}

/// The `NSWindow` at `window`, which `was` as [`was`] read it and which its
/// caller has made unable to become the key window, drawn out of sight:
/// ordered in so its view paints, fully transparent, letting every click
/// through, out of Mission Control, `Exposé` and the window cycle
/// ([`crate::unseen_behaviour`]), and ordered behind every other window by
/// `orderBack:`, which changes neither the key window nor the main one.
///
/// [`in_sight_again`] puts it away.
///
/// `window` is the same `NSWindow`, hidden, which the caller holds on the
/// main thread.
#[cfg(feature = "webview")]
pub(crate) fn out_of_sight(window: *mut c_void, was: Was) {
    if window.is_null() {
        return;
    }
    // SAFETY: `window` is a live `NSWindow` on the main thread (above);
    // `setAlphaValue:` takes a `CGFloat`, `setIgnoresMouseEvents:` a `BOOL`,
    // `setCollectionBehavior:` an `NSUInteger` with no two bits of one group,
    // as `unseen_behaviour` gives it, and `orderBack:` an object, `nil` here;
    // each answers nothing.
    unsafe {
        send(window, c"setAlphaValue:", Message::TakesFloat(0.0));
        send(window, c"setIgnoresMouseEvents:", Message::TakesBool(true));
        send(
            window,
            c"setCollectionBehavior:",
            Message::TakesWord(crate::unseen_behaviour(was.behaviour)),
        );
        send(window, c"orderBack:", Message::TakesNil);
    }
}

/// The `NSWindow` at `window`, drawn out of sight by [`out_of_sight`], put
/// away: ordered out, and its collection behaviour, its clicks and its alpha
/// set back to what it `was`, in that order, so it is never seen on its way
/// out; whether it was neither the key window nor the main one as it was put
/// away, read just before it is ordered out and at no moment before, so a
/// window that was the key window for a while out of sight, and no longer
/// is, reads as neither.
///
/// Its caller gives it back whether it can become the key window, and asks
/// [`reads_as`] whether it is then as it was.
///
/// `window` is the same `NSWindow`, which the caller holds on the main
/// thread.
#[cfg(feature = "webview")]
pub(crate) fn in_sight_again(window: *mut c_void, was: Was) -> bool {
    if window.is_null() {
        return false;
    }
    // SAFETY: `window` is a live `NSWindow` on the main thread (above).
    let unfocused = !unsafe { focused(window) };
    // SAFETY: the same window; `orderOut:` takes an object, `nil` here, and
    // each setter the value of the type `was` read it as; each answers
    // nothing.
    unsafe {
        send(window, c"orderOut:", Message::TakesNil);
        send(
            window,
            c"setCollectionBehavior:",
            Message::TakesWord(was.behaviour),
        );
        send(
            window,
            c"setIgnoresMouseEvents:",
            Message::TakesBool(was.ignores),
        );
        send(window, c"setAlphaValue:", Message::TakesFloat(was.alpha));
    }
    unfocused
}

/// Whether the `NSWindow` at `window` reads now exactly as it `was`.
///
/// `window` is an `NSWindow` its caller holds on the main thread.
#[cfg(feature = "webview")]
pub(crate) fn reads_as(window: *mut c_void, was: Was) -> bool {
    self::was(window) == Some(was)
}
