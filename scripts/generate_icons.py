"""Generate crisp minimalist Lekt app icons (SVG, PNG, ICO) using pure Python stdlib."""

from __future__ import annotations

import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
ICONS_DIR = ROOT / "app" / "src-tauri" / "icons"
PUBLIC_DIR = ROOT / "app" / "public"

# E-Ink Swiss Lekt palette
BG = (20, 20, 20, 255)        # #141414
PAGE = (243, 243, 239, 255)   # #f3f3ef
SPINE = (20, 20, 20, 255)     # #141414
ACCENT = (234, 88, 12, 255)   # #ea580c


def render_lekt_rgba(size: int) -> bytes:
    """Render a sharp geometric open book icon with an orange bookmark bar."""
    buf = bytearray(size * size * 4)

    def put_px(x: int, y: int, c: tuple[int, int, int, int]) -> None:
        idx = (y * size + x) * 4
        buf[idx : idx + 4] = bytes(c)

    # Fill dark background
    for y in range(size):
        for x in range(size):
            put_px(x, y, BG)

    # Outer book page rectangle (normalized coordinates)
    left = round(size * 0.22)
    right = round(size * 0.78)
    top = round(size * 0.18)
    bottom = round(size * 0.82)

    for y in range(top, bottom):
        for x in range(left, right):
            put_px(x, y, PAGE)

    # Center crisp spine gap
    spine_w = max(2, round(size * 0.055))
    cx = size // 2
    s_left = cx - spine_w // 2
    s_right = s_left + spine_w
    for y in range(top, bottom):
        for x in range(s_left, s_right):
            put_px(x, y, SPINE)

    # Orange vertical bookmark ribbon on right page
    bm_left = round(size * 0.62)
    bm_right = max(bm_left + 2, round(size * 0.695))
    bm_bottom = round(size * 0.60)
    for y in range(top, bm_bottom):
        for x in range(bm_left, bm_right):
            put_px(x, y, ACCENT)

    return bytes(buf)


def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def encode_png(size: int, rgba: bytes) -> bytes:
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)  # filter type None
        raw.extend(rgba[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", idat) + png_chunk(b"IEND", b"")


def encode_ico(png_entries: list[tuple[int, bytes]]) -> bytes:
    """Wrap PNG-compressed images into a multi-size Windows ICO file."""
    count = len(png_entries)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + count * 16
    dirs = bytearray()
    payload = bytearray()
    for size, png_data in png_entries:
        w = 0 if size >= 256 else size
        h = 0 if size >= 256 else size
        dirs.extend(struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(png_data), offset))
        payload.extend(png_data)
        offset += len(png_data)
    return header + bytes(dirs) + bytes(payload)


def main() -> None:
    ICONS_DIR.mkdir(parents=True, exist_ok=True)
    PUBLIC_DIR.mkdir(parents=True, exist_ok=True)

    # Write SVG icon for web favicon / docs
    svg = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">
  <rect width="128" height="128" fill="#141414"/>
  <rect x="28" y="23" width="72" height="82" fill="#f3f3ef"/>
  <rect x="60" y="23" width="7" height="82" fill="#141414"/>
  <rect x="79" y="23" width="10" height="54" fill="#ea580c"/>
</svg>
"""
    (PUBLIC_DIR / "lekt.svg").write_text(svg, encoding="utf-8")

    targets = [
        (32, "32x32.png"),
        (128, "128x128.png"),
        (256, "128x128@2x.png"),
        (512, "icon.png"),
    ]
    ico_entries: list[tuple[int, bytes]] = []
    for size, fname in targets:
        png_bytes = encode_png(size, render_lekt_rgba(size))
        (ICONS_DIR / fname).write_bytes(png_bytes)
        if size in (32, 128, 256):
            ico_entries.append((size, png_bytes))
    ico_entries.insert(0, (16, encode_png(16, render_lekt_rgba(16))))
    ico_entries.insert(2, (48, encode_png(48, render_lekt_rgba(48))))
    (ICONS_DIR / "icon.ico").write_bytes(encode_ico(ico_entries))
    print("Generated Lekt SVG, PNGs, and multi-size ICO.")


if __name__ == "__main__":
    main()
