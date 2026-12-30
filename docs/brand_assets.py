"""Generate crisp brand logo and terminal hero image for BloodUp's README."""

from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent
IMAGES_DIR = ROOT / "images"
IMAGES_DIR.mkdir(parents=True, exist_ok=True)


def load_font(size: int, mono: bool = False, bold: bool = False):
    candidates = []
    if mono:
        if bold:
            candidates += [
                r"C:\Windows\Fonts\CascadiaMono.ttf",
                r"C:\Windows\Fonts\consolab.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf",
            ]
        else:
            candidates += [
                r"C:\Windows\Fonts\CascadiaMono.ttf",
                r"C:\Windows\Fonts\consola.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
            ]
    else:
        if bold:
            candidates += [
                r"C:\Windows\Fonts\segoeuib.ttf",
                r"C:\Windows\Fonts\arialbd.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
            ]
        else:
            candidates += [
                r"C:\Windows\Fonts\segoeui.ttf",
                r"C:\Windows\Fonts\arial.ttf",
                "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            ]
    for path in candidates:
        if Path(path).is_file():
            return ImageFont.truetype(path, size)
    return ImageFont.load_default()


def _vertical_gradient(w: int, h: int, top_rgba, bot_rgba) -> Image.Image:
    grad = Image.new("RGBA", (1, h))
    px = grad.load()
    for y in range(h):
        t = y / max(h - 1, 1)
        px[0, y] = tuple(int(top_rgba[i] + (bot_rgba[i] - top_rgba[i]) * t) for i in range(4))
    return grad.resize((w, h), Image.Resampling.BILINEAR)


def generate_logo():
    import math

    # Render at 4x (2048px) and downsample to 256px for crisp antialiasing.
    scale = 8
    s = 256 * scale
    pad = 80
    radius = 440

    mask_sq = Image.new("L", (s, s), 0)
    ImageDraw.Draw(mask_sq).rounded_rectangle([pad, pad, s - pad, s - pad], radius=radius, fill=255)

    bg_grad = _vertical_gradient(s, s, (24, 25, 33, 255), (12, 13, 18, 255))
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    img.paste(bg_grad, (0, 0), mask_sq)

    rim = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    ImageDraw.Draw(rim).rounded_rectangle(
        [pad, pad, s - pad, s - pad],
        radius=radius,
        outline=(229, 72, 77, 135),
        width=10,
    )
    img = Image.alpha_composite(img, rim)

    # Subtle alpha-composited ruby glow behind the droplet.
    cx, cy = s // 2, int(s * 0.565)
    glow = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    for i in range(12):
        t = i / 12
        r = int(680 * (1.0 - t * 0.72))
        a = int(24 * (t + 0.15) / (12 * 0.55))
        gd.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(229, 72, 77, min(a, 45)))
    img = Image.alpha_composite(img, glow)

    # Mathematically tangent droplet mask with vertical ruby gradient.
    drop_r = 445
    tip_y = int(s * 0.175)
    dist = cy - tip_y
    angle = math.asin(drop_r / dist)
    left_x = cx - drop_r * math.cos(angle)
    right_x = cx + drop_r * math.cos(angle)
    tan_y = cy - drop_r * math.sin(angle)

    drop_mask = Image.new("L", (s, s), 0)
    md = ImageDraw.Draw(drop_mask)
    md.ellipse([cx - drop_r, cy - drop_r, cx + drop_r, cy + drop_r], fill=255)
    md.polygon([(cx, tip_y), (left_x, tan_y), (right_x, tan_y)], fill=255)

    drop_grad = _vertical_gradient(s, s, (248, 92, 96, 255), (168, 24, 32, 255))
    img = Image.composite(drop_grad, img, drop_mask)

    # Subtle specular gleam arc on the left shoulder, clipped to droplet.
    gleam = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    ImageDraw.Draw(gleam).arc(
        [cx - drop_r + 75, cy - drop_r + 75, cx + drop_r - 75, cy + drop_r - 75],
        start=145,
        end=222,
        fill=(255, 220, 222, 115),
        width=28,
    )
    gleam_clipped = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    gleam_clipped.paste(gleam, (0, 0), drop_mask)
    img = Image.alpha_composite(img, gleam_clipped)

    # Bold white upward chevron ("up") with rounded caps.
    ov = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(ov)
    cw, ch, cy2 = 195, 175, int(s * 0.59)
    p1 = (cx - cw, cy2 + ch // 2)
    p2 = (cx, cy2 - ch // 2)
    p3 = (cx + cw, cy2 + ch // 2)
    stroke = 112
    d.line([p1, p2, p3], fill=(255, 255, 255, 255), width=stroke, joint="curve")
    cr = stroke // 2
    for px, py in [p1, p2, p3]:
        d.ellipse([px - cr, py - cr, px + cr, py + cr], fill=(255, 255, 255, 255))
    img = Image.alpha_composite(img, ov)

    _ = scale
    out = img.resize((256, 256), Image.Resampling.LANCZOS)
    out.save(ROOT / "logo.png", "PNG", optimize=True)


def generate_terminal_hero():
    w, h = 1280, 650
    img = Image.new("RGB", (w, h), (13, 15, 20))
    d = ImageDraw.Draw(img)

    # Outer terminal frame.
    margin = 28
    d.rounded_rectangle(
        [margin, margin, w - margin, h - margin],
        radius=16,
        fill=(20, 22, 29),
        outline=(48, 54, 68),
        width=2,
    )

    # Title bar.
    bar_h = 46
    d.rounded_rectangle(
        [margin, margin, w - margin, margin + bar_h + 10],
        radius=16,
        fill=(27, 30, 39),
    )
    d.rectangle([margin, margin + bar_h - 6, w - margin, margin + bar_h + 10], fill=(27, 30, 39))
    d.line([(margin, margin + bar_h + 10), (w - margin, margin + bar_h + 10)], fill=(48, 54, 68), width=1)

    # Window traffic dots.
    dot_y = margin + bar_h // 2 + 3
    for i, color in enumerate([(229, 72, 77), (234, 179, 8), (34, 197, 94)]):
        dx = margin + 24 + i * 22
        d.ellipse([dx - 6, dot_y - 6, dx + 6, dot_y + 6], fill=color)

    f_title = load_font(15, mono=False, bold=True)
    f_mono = load_font(18, mono=True, bold=False)
    f_mono_b = load_font(18, mono=True, bold=True)
    f_small = load_font(15, mono=True, bold=False)

    d.text((w // 2 - 150, margin + 16), "bloodup v0.1.0  |  Windows x64  |  2.18 MB", font=f_title, fill=(168, 176, 194))

    x = margin + 32
    y = margin + bar_h + 30
    lh = 28

    # Command 1: bloodup doctor
    d.text((x, y), "$ ", font=f_mono_b, fill=(229, 72, 77))
    d.text((x + 22, y), "bloodup doctor", font=f_mono_b, fill=(242, 245, 250))
    y += lh + 4
    d.text((x, y), "bloodup doctor (windows-x64)", font=f_mono, fill=(168, 176, 194))
    y += lh + 2

    rows = [
        ("PASS", (34, 197, 94), "target", "Host target windows-x64 has prebuilt Blood compiler releases"),
        ("PASS", (34, 197, 94), "cpu-avx2", "CPU supports AVX2 (required by prebuilt x86-64 Blood compiler)"),
        ("PASS", (34, 197, 94), "blood-home", "Toolchain root aligned with Blood dispatcher (%LOCALAPPDATA%\\Blood)"),
        ("PASS", (34, 197, 94), "cache", "Cache at %LOCALAPPDATA%\\blood\\cache (pkgs path: v1/pkgs)"),
        ("PASS", (34, 197, 94), "windows-msvc", "MSVC C++ Build Tools detected via vswhere"),
        ("PASS", (34, 197, 94), "windows-include", "No conflicting ambient INCLUDE env var set"),
        ("PASS", (34, 197, 94), "windows-long-paths", "Windows LongPathsEnabled is set to 1"),
        ("WARN", (234, 179, 8), "clang", "clang not found on PATH (fix: winget install LLVM.LLVM)"),
        ("WARN", (234, 179, 8), "linker", "lld-link.exe not found on PATH (fix: winget install LLVM.LLVM)"),
    ]

    for tag, color, check_id, desc in rows:
        # Subtle badge box
        d.text((x + 14, y), "[", font=f_mono, fill=(100, 110, 130))
        d.text((x + 25, y), tag, font=f_mono_b, fill=color)
        d.text((x + 71, y), "]", font=f_mono, fill=(100, 110, 130))
        d.text((x + 98, y), f"{check_id:<20}", font=f_mono_b, fill=(214, 222, 235))
        d.text((x + 318, y), desc, font=f_small, fill=(182, 190, 206))
        y += lh

    y += 6
    d.text((x, y), "summary: 7 passed, 2 warnings, 0 failed", font=f_mono, fill=(134, 239, 172))
    y += lh + 18

    # Divider
    d.line([(x, y - 8), (w - margin - 32, y - 8)], fill=(40, 46, 58), width=1)

    # Command 2: bloodup update --check --json
    d.text((x, y), "$ ", font=f_mono_b, fill=(229, 72, 77))
    d.text((x + 22, y), "bloodup update --check --json", font=f_mono_b, fill=(242, 245, 250))
    y += lh + 4
    d.text((x, y), '{ "installed": null, "latest": "0.0.28", "up_to_date": false }', font=f_mono, fill=(125, 211, 252))
    y += lh + 14

    # Command 3: bloodup install
    d.text((x, y), "$ ", font=f_mono_b, fill=(229, 72, 77))
    d.text((x + 22, y), "bloodup install 0.0.28", font=f_mono_b, fill=(242, 245, 250))
    y += lh + 2
    d.text((x, y), "downloading Blood 0.0.28 (windows-x64)... sha256 verified | proof mtimes restored", font=f_small, fill=(156, 163, 175))

    img.save(IMAGES_DIR / "bloodup-doctor.png", "PNG", optimize=True)


if __name__ == "__main__":
    generate_logo()
    generate_terminal_hero()
    print("Generated docs/logo.png and docs/images/bloodup-doctor.png")
