//! Show the system touch keyboard for the window that will receive its input.
use super::*;
use windows::{
    UI::ViewManagement::InputPane,
    Win32::{
        Foundation::HWND as Window,
        System::{Com::CLSCTX_LOCAL_SERVER, WinRT::IInputPaneInterop},
        UI::Shell::{FrameworkInputPane, IFrameworkInputPane},
    },
};
use windows_core::{GUID, HRESULT, IUnknown, IUnknown_Vtbl, interface};

const UI_HOST_NO_LAUNCH: GUID = GUID::from_u128(0x4ce576fa_83dc_4f88_951c_9d0782b4e376);

// The local TabletTip COM server uses the requesting window to route this explicit user action.
#[interface("37c994e7-432b-4834-a2f7-dce1f13b834b")]
unsafe trait ITipInvocation: IUnknown {
    fn toggle(&self, target: Window) -> HRESULT;
}

unsafe fn visible() -> bool {
    CoCreateInstance::<_, IFrameworkInputPane>(&FrameworkInputPane, None, CLSCTX_ALL)
        .and_then(|pane| pane.Location())
        .is_ok_and(|r| r.right > r.left && r.bottom > r.top)
}

unsafe fn invoke(target: HWND) -> bool {
    CoCreateInstance::<_, ITipInvocation>(&UI_HOST_NO_LAUNCH, None, CLSCTX_LOCAL_SERVER)
        .is_ok_and(|host| host.toggle(Window(target)).is_ok())
}

struct Request {
    target: HWND,
    ticks: u8,
    invoked: bool,
}

thread_local! {
    static REQUEST: RefCell<Option<Request>> = const { RefCell::new(None) };
}

unsafe fn try_input_pane(target: HWND) -> bool {
    windows::core::factory::<InputPane, IInputPaneInterop>()
        .and_then(|factory| factory.GetForWindow::<InputPane>(Window(target)))
        .and_then(|pane| pane.TryShow())
        .unwrap_or(false)
}

unsafe fn unavailable() {
    let message = wide("Windows could not show the touch keyboard. Check the touch keyboard settings under Time & language > Typing.");
    MessageBoxW(null_mut(), message.as_ptr(), wide("WinRust").as_ptr(), MB_OK | MB_ICONINFORMATION);
}

unsafe extern "system" fn check_request(_: HWND, _: u32, timer: usize, _: u32) {
    let Some(mut req) = REQUEST.take() else {
        KillTimer(null_mut(), timer);
        return;
    };
    if visible() || GetForegroundWindow() != req.target || IsWindow(req.target) == 0 {
        KillTimer(null_mut(), timer);
        return;
    }
    req.ticks += 1;
    // A cold TabTip server can take a few message-loop turns to register. A successful
    // toggle must never be repeated: the next one would dismiss the opening keyboard.
    if !req.invoked && req.ticks >= 3 {
        req.invoked = invoke(req.target);
    }
    if req.ticks == 8 {
        try_input_pane(req.target);
    }
    if req.ticks >= 16 {
        KillTimer(null_mut(), timer);
        unavailable();
        return;
    }
    REQUEST.set(Some(req));
}

pub unsafe fn show(target: HWND) {
    if target.is_null() || REQUEST.with_borrow(Option::is_some) || visible() {
        return;
    }
    let invoked = invoke(target);
    if !invoked && !try_input_pane(target) {
        if let Some(dir) = std::env::var_os("CommonProgramFiles") {
            let tip = PathBuf::from(dir).join(r"microsoft shared\ink\TabTip.exe");
            if tip.is_file() {
                ShellExecuteW(null_mut(), null(), wide(&tip.to_string_lossy()).as_ptr(), null(), null(), SW_SHOWNOACTIVATE);
            }
        }
    }
    REQUEST.set(Some(Request { target, ticks: 0, invoked }));
    if SetTimer(null_mut(), 0, 160, Some(check_request)) == 0 {
        REQUEST.set(None);
    }
}
