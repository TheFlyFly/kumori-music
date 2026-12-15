pub(super) unsafe fn readme_capture_offset(parent: HWND, elapsed_ms: u64) -> i32 {
    SCROLL.with_borrow_mut(|slot| {
        if let Some(scroll) = slot.as_mut().filter(|x| x.owner == parent) {
            scroll.started = Instant::now() - Duration::from_millis(elapsed_ms);
        }
    });
    tick(parent);
    offset()
}
