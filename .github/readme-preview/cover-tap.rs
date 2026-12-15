pub(super) unsafe fn readme_capture_layer(parent: HWND, target: HDC, elapsed_ms: u64) -> bool {
    LAYER.with_borrow_mut(|slot| {
        if let Some(layer) = slot.as_mut().filter(|x| x.owner == parent) {
            layer.started = Instant::now().checked_sub(Duration::from_millis(elapsed_ms));
        }
    });
    tick(parent);
    LAYER.with_borrow(|slot| {
        let Some(layer) = slot.as_ref().filter(|x| x.owner == parent) else { return false };
        let surface = match layer.shown {
            Shot::Gallery => &layer.surfaces.gallery,
            Shot::Detail => &layer.surfaces.detail,
            _ => &layer.surfaces.canvas,
        };
        BitBlt(target, layer.bounds.left, layer.bounds.top,
            surface.width, surface.height, surface.dc, 0, 0, SRCCOPY) != 0
    })
}
