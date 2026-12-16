//! Uses the freshly built released Win32 room, never the Windows desktop.
use super::*;

pub(in crate::ui) unsafe fn window(owner: HWND) -> HWND {
    find(owner).expect("native room window")
}

pub(in crate::ui) unsafe fn surface(room: HWND, target: HDC, canvas: RECT) {
    paint_room_surface(room, target, canvas);
}

pub(in crate::ui) unsafe fn list_contents(room: HWND, dc: HDC) {
    for id in [MEMBERS, CHATS] {
        let control = GetDlgItem(room, id);
        if IsWindowVisible(control) == 0 { continue; }
        let extent = client(control);
        let scroll = scroll_info(control).nPos;
        let mut bounds = RECT::default();
        assert_ne!(GetWindowRect(control, &mut bounds), 0);
        MapWindowPoints(null_mut(), room, (&mut bounds as *mut RECT).cast::<POINT>(), 2);
        let saved = SaveDC(dc);
        assert_ne!(saved, 0);
        SetViewportOrgEx(dc, bounds.left, bounds.top, null_mut());
        IntersectClipRect(dc, 0, 0, extent.right, extent.bottom);
        SetBkMode(dc, TRANSPARENT as i32);
        read(room, |p| {
            FillRect(dc, &extent, if id == MEMBERS { p.background } else { p.panel });
            let m = p.model.as_ref().expect("demo room model");
            if id == MEMBERS {
                draw_members(dc, p, m, extent.right, extent.bottom, scroll, false);
            } else {
                draw_chat(dc, p, m, extent.right, extent.bottom, scroll);
            }
        });
        RestoreDC(dc, saved);
    }
}

pub(in crate::ui) unsafe fn chat(owner: HWND, line: &str) {
    let room = window(owner);
    set_text(GetDlgItem(room, MESSAGE), line);
    SendMessageW(GetDlgItem(room, SEND), BM_CLICK, 0, 0);
    assert_eq!(take_actions(owner), vec![Action::Chat { text: line.into() }]);
}
pub(in crate::ui) unsafe fn request(owner: HWND) {
    SendMessageW(GetDlgItem(window(owner), SUBMIT_CURRENT), BM_CLICK, 0, 0);
    assert_eq!(take_actions(owner), vec![Action::SubmitCurrent]);
}
pub(in crate::ui) unsafe fn approve(owner: HWND) {
    SendMessageW(GetDlgItem(window(owner), APPROVE), BM_CLICK, 0, 0);
    assert_eq!(take_actions(owner), vec![Action::Decide { epoch: 17, request_id: 5, approve: true }]);
}


#[derive(Clone, Copy)]
pub(in crate::ui) enum Mode {
    Lan, Virtual, Forward, Split,
}

const LAN_EXAMPLE: &str = "192.168.50.25:48370";
const VIRTUAL_EXAMPLE: &str = "192.0.2.24"; // RFC 5737 documentation block; resolves nowhere.
const LOCAL_TUNNEL_EXAMPLE: &str = "127.0.0.1:48370";
const TUNNEL_EXAMPLE: &str = "room.example.org:4437"; // RFC 2606 documentation domain.

pub(in crate::ui) unsafe fn select_mode(owner: HWND, mode: Mode, fill: bool) {
    let room = window(owner);
    let click = |id| { SendMessageW(GetDlgItem(room, id), BM_CLICK, 0, 0); };
    let fixture = Model { default_nick: "风铃".into(), bind_hint: LAN_EXAMPLE.into(), ..Default::default() };
    super::update(owner, &fixture);
    click(LAN);
    match mode {
        Mode::Lan => (),
        Mode::Virtual => { click(REMOTE); click(VPN); },
        Mode::Forward => { click(REMOTE); click(TCP); },
        Mode::Split => { click(REMOTE); click(SPLIT_MODE); },
    }
    assert_eq!(get_text(GetDlgItem(room, INVITE_INPUT)), "");
    assert!(take_actions(owner).is_empty());
    if fill {
        let value = match mode {
            Mode::Lan => LAN_EXAMPLE,
            Mode::Virtual => VIRTUAL_EXAMPLE,
            Mode::Forward | Mode::Split => LOCAL_TUNNEL_EXAMPLE,
        };
        set_text(GetDlgItem(room, ADDRESS), value);
        if matches!(mode, Mode::Forward | Mode::Split) {
            set_text(GetDlgItem(room, ENDPOINT), TUNNEL_EXAMPLE);
        }
    }
}

pub(in crate::ui) unsafe fn verify_host(owner: HWND, mode: Mode) {
    let room = window(owner);
    SendMessageW(GetDlgItem(room, HOST), BM_CLICK, 0, 0);
    let (bind, endpoint) = match mode {
        Mode::Lan => (LAN_EXAMPLE.to_owned(), ""),
        Mode::Virtual => (format!("{VIRTUAL_EXAMPLE}:0"), ""),
        Mode::Forward | Mode::Split => (LOCAL_TUNNEL_EXAMPLE.to_owned(), TUNNEL_EXAMPLE),
    };
    assert_eq!(take_actions(owner), vec![Action::Host {
        bind, nickname:"风铃".into(), remote: !matches!(mode, Mode::Lan),
        split: matches!(mode, Mode::Split), endpoint: endpoint.into()
    }]);
    // The fixture is deliberately not an App or a room server. Actions were
    // drained here and cannot open any listener, process or network session.
}

pub(in crate::ui) unsafe fn verify_splitter_button(owner: HWND) {
    let room = window(owner);
    SendMessageW(GetDlgItem(room, OPEN_SPLITTER), BM_CLICK, 0, 0);
    assert_eq!(take_actions(owner), vec![Action::OpenSplitter]);
    // Verify the user-visible entry only; never launch the process.
}
