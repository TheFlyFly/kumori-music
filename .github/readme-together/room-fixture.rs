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

