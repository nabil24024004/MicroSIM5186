"""Generate Microsoft Partner Center Store Listing artwork for MicoSIM5186."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont, ImageFilter

BG_TOP = (8, 22, 16)          # deep forest emerald
BG_BOTTOM = (15, 42, 30)      # rich dark PCB green
TRACE_COLOR = (26, 74, 50, 140)
TRACE_PAD = (212, 175, 55, 110)
GOLD = (218, 180, 62, 255)
TEXT_WHITE = (242, 250, 245, 255)
TEXT_SUB = (158, 212, 182, 255)
TEXT_FOOTER = (118, 168, 142, 255)
PILL_BG = (18, 52, 37, 210)
PILL_BORDER = (52, 128, 88, 180)


def load_font(size: int, bold: bool = False) -> ImageFont.FreeTypeFont | ImageFont.ImageFont:
    candidates = (
        [
            "C:/Windows/Fonts/segoeuib.ttf",
            "C:/Windows/Fonts/arialbd.ttf",
        ]
        if bold
        else [
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/arial.ttf",
        ]
    )
    for path in candidates:
        if Path(path).exists():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def make_pcb_gradient_canvas(width: int, height: int) -> Image.Image:
    # Vertical gradient
    img = Image.new("RGBA", (width, height))
    px = img.load()
    for y in range(height):
        t = y / max(1, height - 1)
        r = int(BG_TOP[0] + (BG_BOTTOM[0] - BG_TOP[0]) * t)
        g = int(BG_TOP[1] + (BG_BOTTOM[1] - BG_TOP[1]) * t)
        b = int(BG_TOP[2] + (BG_BOTTOM[2] - BG_TOP[2]) * t)
        for x in range(width):
            px[x, y] = (r, g, b, 255)

    # Subtle radial emerald glow near upper-center
    glow = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    gdraw = ImageDraw.Draw(glow)
    cx, cy = width // 2, int(height * 0.36)
    rad = int(min(width, height) * 0.42)
    gdraw.ellipse([(cx - rad, cy - rad), (cx + rad, cy + rad)], fill=(34, 125, 78, 85))
    glow = glow.filter(ImageFilter.GaussianBlur(radius=max(30, rad // 3)))
    img.alpha_composite(glow)

    # Subtle PCB traces & via pads on outer margins
    overlay = Image.new("RGBA", (width, height), (0, 0, 0, 0))
    odraw = ImageDraw.Draw(overlay)
    step = max(44, min(width, height) // 16)
    for i in range(-height, width + height, step * 2):
        # Top-left & bottom-right diagonal traces
        odraw.line([(i, 0), (i + step * 2, step * 2)], fill=TRACE_COLOR, width=2)
        odraw.line([(i + step * 2, step * 2), (i + step * 2, step * 3)], fill=TRACE_COLOR, width=2)
        odraw.ellipse(
            [(i + step * 2 - 4, step * 3 - 4), (i + step * 2 + 4, step * 3 + 4)],
            outline=TRACE_PAD,
            width=2,
        )

        odraw.line([(i, height), (i + step * 2, height - step * 2)], fill=TRACE_COLOR, width=2)
        odraw.line(
            [(i + step * 2, height - step * 2), (i + step * 2, height - step * 3)],
            fill=TRACE_COLOR,
            width=2,
        )
        odraw.ellipse(
            [
                (i + step * 2 - 4, height - step * 3 - 4),
                (i + step * 2 + 4, height - step * 3 + 4),
            ],
            outline=TRACE_PAD,
            width=2,
        )

    img.alpha_composite(overlay)

    # Thin gold accent bars top & bottom
    draw = ImageDraw.Draw(img)
    draw.rectangle([(0, 0), (width, 5)], fill=GOLD)
    draw.rectangle([(0, height - 6), (width, height)], fill=GOLD)
    return img


def composite_logo_with_shadow(canvas: Image.Image, logo: Image.Image, size: int, cx: int, cy: int) -> None:
    resized = logo.resize((size, size), Image.Resampling.LANCZOS)
    # Soft drop shadow
    shadow = Image.new("RGBA", (size + 48, size + 48), (0, 0, 0, 0))
    alpha = resized.split()[3]
    dark = Image.new("RGBA", (size, size), (0, 0, 0, 140))
    dark.putalpha(alpha)
    shadow.paste(dark, (24, 30))
    shadow = shadow.filter(ImageFilter.GaussianBlur(radius=14))
    canvas.alpha_composite(shadow, (cx - (size + 48) // 2, cy - (size + 48) // 2))
    canvas.alpha_composite(resized, (cx - size // 2, cy - size // 2))


def draw_centered_text(
    draw: ImageDraw.ImageDraw, text: str, font: ImageFont.ImageFont, cx: int, y: int, fill
) -> int:
    bb = draw.textbbox((0, 0), text, font=font)
    w = bb[2] - bb[0]
    h = bb[3] - bb[1]
    draw.text((cx - w // 2, y), text, font=font, fill=fill)
    return h


def make_poster_art(logo: Image.Image) -> Image.Image:
    W, H = 720, 1080
    img = make_pcb_gradient_canvas(W, H)
    cx = W // 2

    composite_logo_with_shadow(img, logo, size=360, cx=cx, cy=360)

    draw = ImageDraw.Draw(img)
    title_font = load_font(68, bold=True)
    sub_font = load_font(28, bold=False)
    pill_font = load_font(19, bold=True)
    footer_font = load_font(22, bold=False)

    y = 588
    th = draw_centered_text(draw, "MicoSIM5186", title_font, cx, y, TEXT_WHITE)
    y += th + 24
    sh = draw_centered_text(draw, "MDA-8086 & MDA-8051 Simulator", sub_font, cx, y, TEXT_SUB)

    # Subtle feature badges
    pills = ["8086 & 8051 CPU", "Interactive PCB", "Built-in Lab Manuals"]
    y += sh + 52
    pill_h = 40
    pill_pad_x = 18
    gap = 14
    widths = []
    for p in pills:
        bb = draw.textbbox((0, 0), p, font=pill_font)
        widths.append((bb[2] - bb[0]) + pill_pad_x * 2)
    total_w = sum(widths) + gap * (len(pills) - 1)
    px = cx - total_w // 2
    for p, pw in zip(pills, widths):
        draw.rounded_rectangle(
            [(px, y), (px + pw, y + pill_h)],
            radius=20,
            fill=PILL_BG,
            outline=PILL_BORDER,
            width=2,
        )
        bb = draw.textbbox((0, 0), p, font=pill_font)
        tw, th_p = bb[2] - bb[0], bb[3] - bb[1]
        draw.text((px + (pw - tw) // 2, y + (pill_h - th_p) // 2 - 2), p, font=pill_font, fill=TEXT_WHITE)
        px += pw + gap

    # Gold divider line above footer
    draw.rectangle([(cx - 60, H - 118), (cx + 60, H - 115)], fill=GOLD)
    draw_centered_text(draw, "by NeoSparkX", footer_font, cx, H - 92, TEXT_FOOTER)
    return img


def make_box_art(logo: Image.Image) -> Image.Image:
    W, H = 1080, 1080
    img = make_pcb_gradient_canvas(W, H)
    cx = W // 2

    composite_logo_with_shadow(img, logo, size=470, cx=cx, cy=405)

    draw = ImageDraw.Draw(img)
    title_font = load_font(88, bold=True)
    sub_font = load_font(34, bold=False)
    footer_font = load_font(26, bold=False)

    y = 685
    th = draw_centered_text(draw, "MicoSIM5186", title_font, cx, y, TEXT_WHITE)
    y += th + 24
    draw_centered_text(draw, "MDA-8086 & MDA-8051 Simulator", sub_font, cx, y, TEXT_SUB)

    draw.rectangle([(cx - 72, H - 110), (cx + 72, H - 106)], fill=GOLD)
    draw_centered_text(draw, "by NeoSparkX", footer_font, cx, H - 84, TEXT_FOOTER)
    return img


def main() -> None:
    root = Path(__file__).resolve().parents[2]
    logo_path = root / "assets" / "logo.png"
    out_dir = root / "dist" / "store_listing"
    out_dir.mkdir(parents=True, exist_ok=True)

    logo = Image.open(logo_path).convert("RGBA")

    # 1. Poster Art (720x1080)
    poster = make_poster_art(logo)
    poster.save(out_dir / "PosterArt_720x1080.png", format="PNG")

    # 2. Box Art (1080x1080)
    box = make_box_art(logo)
    box.save(out_dir / "BoxArt_1080x1080.png", format="PNG")

    # 3. App Tile Icons (300x300, 150x150, 71x71)
    for size in (300, 150, 71):
        tile = logo.resize((size, size), Image.Resampling.LANCZOS)
        tile.save(out_dir / f"AppTileIcon_{size}x{size}.png", format="PNG")

    print(f"Generated Store listing artwork in {out_dir}")


if __name__ == "__main__":
    main()
