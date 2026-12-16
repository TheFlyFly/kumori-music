"""Add test-only capture hooks to the disposable v0.1.16 Windows checkout."""
from pathlib import Path

def append(p, text):
    with p.open("a", encoding="utf-8", newline="\n") as f:
        f.write(text)

native = Path("src/ui/native.rs")
append(native, '\n#[cfg(test)]\n#[path = "../../.github/readme-multiplayer/native-fixture.rs"]\nmod multiplayer_fixture;\n')

room = Path("src/ui/lan_room.rs")
s = room.read_text(encoding="utf-8")
a = s.index("unsafe fn paint_surface(hwnd: HWND) {")
i = s.index("    if let Some((palette, dpi, role, route, focus))", a)
j = s.index("    EndPaint(hwnd, &ps);", i)
end = s.index("\n}\n", j) + 3
# The native window and the fixture call the exact same extracted painter.
paint = s[i:j].replace("ps.rcPaint", "dirty")
assert paint.count("dirty") == 2
s = s[:i] + """    paint_room_surface(hwnd, target, ps.rcPaint);
    EndPaint(hwnd, &ps);
}
unsafe fn paint_room_surface(hwnd: HWND, target: HDC, dirty: RECT) {
""" + paint + "}\n" + s[end:]
room.write_text(s, encoding="utf-8", newline="\n")
append(room, '\n#[cfg(test)]\n#[path = "../../.github/readme-multiplayer/room-fixture.rs"]\npub(super) mod multiplayer_fixture;\n')

