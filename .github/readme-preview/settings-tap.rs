pub(super) unsafe fn readme_equalizer(owner: HWND, prefs: &music::Preferences) -> Option<HWND> {
    if !open(owner, prefs) { return None; }
    settle_motion();
    let hwnd = WINDOW.get();
    update(hwnd, Sheet::build(prefs, 1));
    RedrawWindow(hwnd, null(), null_mut(), RDW_INVALIDATE | RDW_UPDATENOW | RDW_ALLCHILDREN);
    Some(hwnd)
}
