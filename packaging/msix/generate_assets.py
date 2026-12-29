"""Generate Windows .ico and Microsoft Store MSIX visual assets from assets/logo.png."""

import argparse
from collections import deque
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageFilter

BG_DARK = (13, 31, 22, 255)      # #0d1f16 dark emerald PCB background
BG_TRACE = (24, 64, 44, 255)     # subtle PCB trace green
ACCENT_GOLD = (212, 175, 55, 255)
TEXT_PRIMARY = (238, 248, 242, 255)
TEXT_MUTED = (146, 196, 168, 255)


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [
            "C:/Windows/Fonts/segoeuib.ttf",
            "C:/Windows/Fonts/arialbd.ttf",
            "C:/Windows/Fonts/calibrib.ttf",
        ]
        if bold
        else [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/arial.ttf",
            "C:/Windows/Fonts/calibri.ttf",
        ]
    )
    for path in candidates:
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def fit_square_logo(src: Image.Image, size: int, pad_ratio: float = 0.0) -> Image.Image:
    canvas = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    inner = max(1, int(round(size * (1.0 - 2.0 * pad_ratio))))
    resized = src.resize((inner, inner), Image.Resampling.LANCZOS)
    offset = (size - inner) // 2
    canvas.alpha_composite(resized, (offset, offset))
    return canvas


def draw_pcb_backdrop(width: int, height: int) -> Image.Image:
    img = Image.new("RGBA", (width, height), BG_DARK)
    draw = ImageDraw.Draw(img)

    # Subtle diagonal / orthogonal PCB traces along top/bottom margins
    step = max(18, height // 8)
    for x in range(-height, width + height, step * 2):
        draw.line([(x, 0), (x + height // 4, height // 4)], fill=BG_TRACE, width=1)
        draw.line([(x, height), (x + height // 4, height - height // 4)], fill=BG_TRACE, width=1)

    # Subtle gold accent bar at bottom edge
    draw.rectangle([(0, height - 3), (width, height)], fill=ACCENT_GOLD)
    return img


def make_wide_tile(src: Image.Image, width: int = 310, height: int = 150) -> Image.Image:
    img = draw_pcb_backdrop(width, height)
    draw = ImageDraw.Draw(img)

    logo_size = int(height * 0.64)
    logo = src.resize((logo_size, logo_size), Image.Resampling.LANCZOS)

    title_font = load_font(24, bold=True)
    sub_font = load_font(12, bold=False)

    title = "MicoSIM5186"
    sub = "MDA-8086 & MDA-8051"

    tb = draw.textbbox((0, 0), title, font=title_font)
    sb = draw.textbbox((0, 0), sub, font=sub_font)
    text_w = max(tb[2] - tb[0], sb[2] - sb[0])
    gap = 14
    total_w = logo_size + gap + text_w
    start_x = max(12, (width - total_w) // 2)
    logo_y = (height - logo_size) // 2

    img.alpha_composite(logo, (start_x, logo_y))

    text_x = start_x + logo_size + gap
    title_h = tb[3] - tb[1]
    sub_h = sb[3] - sb[1]
    block_h = title_h + 6 + sub_h
    text_y = (height - block_h) // 2 - 2

    draw.text((text_x, text_y), title, font=title_font, fill=TEXT_PRIMARY)
    draw.text((text_x, text_y + title_h + 6), sub, font=sub_font, fill=TEXT_MUTED)
    return img


def make_splash(src: Image.Image, width: int = 620, height: int = 300) -> Image.Image:
    img = draw_pcb_backdrop(width, height)
    draw = ImageDraw.Draw(img)

    logo_size = 148
    logo = src.resize((logo_size, logo_size), Image.Resampling.LANCZOS)
    logo_x = (width - logo_size) // 2
    logo_y = 38
    img.alpha_composite(logo, (logo_x, logo_y))

    title_font = load_font(32, bold=True)
    sub_font = load_font(15, bold=False)

    title = "MicoSIM5186"
    sub = "MIDAS MDA-8086 & MDA-8051 Microprocessor Simulator"

    tb = draw.textbbox((0, 0), title, font=title_font)
    sb = draw.textbbox((0, 0), sub, font=sub_font)
    tw = tb[2] - tb[0]
    sw = sb[2] - sb[0]

    draw.text(((width - tw) // 2, logo_y + logo_size + 14), title, font=title_font, fill=TEXT_PRIMARY)
    draw.text(((width - sw) // 2, logo_y + logo_size + 56), sub, font=sub_font, fill=TEXT_MUTED)
    return img


def extract_clean_badge(src: Image.Image) -> Image.Image:
    """Remove solid white/drop-shadow outer background and return a crisp 512x512 RGBA badge."""
    rgba = src.convert("RGBA")
    w, h = rgba.size
    px = rgba.load()

    # Check if corners are already transparent
    corners = [px[0, 0][3], px[w - 1, 0][3], px[0, h - 1][3], px[w - 1, h - 1][3]]
    if all(a < 10 for a in corners):
        return rgba.resize((512, 512), Image.Resampling.LANCZOS)

    # Flood-fill from outer border through white & soft gray drop-shadow pixels
    visited = bytearray(w * h)
    q = deque()

    def is_outer_bg(x: int, y: int) -> bool:
        r, g, b, _ = px[x, y]
        sat = max(r, g, b) - min(r, g, b)
        return sat < 26 and min(r, g, b) > 135

    for x in range(w):
        for y in (0, h - 1):
            idx = y * w + x
            if not visited[idx] and is_outer_bg(x, y):
                visited[idx] = 1
                q.append((x, y))
    for y in range(h):
        for x in (0, w - 1):
            idx = y * w + x
            if not visited[idx] and is_outer_bg(x, y):
                visited[idx] = 1
                q.append((x, y))

    while q:
        cx, cy = q.popleft()
        for nx, ny in ((cx - 1, cy), (cx + 1, cy), (cx, cy - 1), (cx, cy + 1)):
            if 0 <= nx < w and 0 <= ny < h:
                nidx = ny * w + nx
                if not visited[nidx] and is_outer_bg(nx, ny):
                    visited[nidx] = 1
                    q.append((nx, ny))

    # Find tight bounding box of the non-background badge
    min_x, min_y, max_x, max_y = w, h, 0, 0
    for y in range(h):
        row = y * w
        for x in range(w):
            if not visited[row + x]:
                if x < min_x:
                    min_x = x
                if x > max_x:
                    max_x = x
                if y < min_y:
                    min_y = y
                if y > max_y:
                    max_y = y

    # Inset slightly to remove any residual gray/white anti-alias fringe from the JPEG source
    inset = max(2, int(round((max_x - min_x) * 0.008)))
    crop_box = (
        min(w - 1, min_x + inset),
        min(h - 1, min_y + inset),
        max(min_x + inset + 1, max_x - inset + 1),
        max(min_y + inset + 1, max_y - inset + 1),
    )
    badge = rgba.crop(crop_box)
    bw, bh = badge.size
    side = max(bw, bh)
    badge = badge.resize((side, side), Image.Resampling.LANCZOS)

    # Detect approximate corner radius along the top edge (distance from left edge to first badge pixel)
    top_y = min_y + inset + 2
    corner_px = 0
    for x in range(min_x, (min_x + max_x) // 2):
        if visited[top_y * w + x]:
            corner_px += 1
        else:
            break
    radius_ratio = max(0.14, min(0.24, corner_px / max(1, (max_x - min_x))))

    # Build 4x supersampled anti-aliased rounded-rectangle mask
    ss = 4
    mask_hi = Image.new("L", (side * ss, side * ss), 0)
    mdraw = ImageDraw.Draw(mask_hi)
    rad = int(round(side * ss * radius_ratio))
    mdraw.rounded_rectangle([(0, 0), (side * ss - 1, side * ss - 1)], radius=rad, fill=255)
    mask = mask_hi.resize((side, side), Image.Resampling.LANCZOS)
    badge.putalpha(mask)

    # Compose onto 512x512 transparent canvas with ~7% transparent padding
    canvas = Image.new("RGBA", (512, 512), (0, 0, 0, 0))
    inner = int(round(512 * 0.86))
    badge_resized = badge.resize((inner, inner), Image.Resampling.LANCZOS)
    off = (512 - inner) // 2
    canvas.alpha_composite(badge_resized, (off, off))
    return canvas


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", required=True, help="Path to source high-res logo PNG/JPG")
    parser.add_argument("--repo-root", default=".", help="Path to repository root")
    args = parser.parse_args()

    root = Path(args.repo_root).resolve()
    src_path = Path(args.source).resolve()
    assets_dir = root / "assets"
    msix_assets = root / "packaging" / "msix" / "Assets"
    assets_dir.mkdir(parents=True, exist_ok=True)
    msix_assets.mkdir(parents=True, exist_ok=True)

    raw = Image.open(src_path)
    master_logo = extract_clean_badge(raw)

    # 1. Master logo (512x512 transparent PNG for eframe icon & repo asset)
    master_logo_path = assets_dir / "logo.png"
    master_logo.save(master_logo_path, format="PNG")

    # 2. Multi-resolution Windows .ico (16, 24, 32, 48, 64, 128, 256)
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    ico_path = assets_dir / "micosim5186.ico"
    master_logo.save(ico_path, format="ICO", sizes=ico_sizes)

    # 3. MSIX Visual Assets (master_logo already has ~7% padding, so keep extra padding modest)
    square_targets = {
        "StoreLogo.png": (50, 0.0),
        "StoreLogo.scale-200.png": (100, 0.0),
        "Square44x44Logo.png": (44, 0.0),
        "Square44x44Logo.scale-200.png": (88, 0.0),
        "Square44x44Logo.targetsize-24_altform-unplated.png": (24, 0.0),
        "Square44x44Logo.targetsize-48_altform-unplated.png": (48, 0.0),
        "Square150x150Logo.png": (150, 0.08),
        "Square150x150Logo.scale-200.png": (300, 0.08),
        "Square310x310Logo.png": (310, 0.10),
    }
    for fname, (size, pad) in square_targets.items():
        fit_square_logo(master_logo, size, pad_ratio=pad).save(msix_assets / fname, format="PNG")

    make_wide_tile(master_logo, 310, 150).save(msix_assets / "Wide310x150Logo.png", format="PNG")
    make_splash(master_logo, 620, 300).save(msix_assets / "SplashScreen.png", format="PNG")

    print(f"Generated {master_logo_path}")
    print(f"Generated {ico_path}")
    print(f"Generated {len(square_targets) + 2} MSIX assets in {msix_assets}")


if __name__ == "__main__":
    main()
