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


def generate_logo():
    import math

    # Render at 4x (1024px) and downsample for crisp antialiasing.
    scale = 4
    s = 256 * scale
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img, "RGBA")

    # Dark rounded square base with crisp crimson border.
    pad = 12 * scale
    radius = 56 * scale
    d.rounded_rectangle(
        [pad, pad, s - pad, s - pad],
        radius=radius,
        fill=(18, 19, 24, 255),
        outline=(229, 72, 77, 175),
        width=4 * scale,
    )

    # Subtle alpha-composited glow behind the drop.
    glow = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    gd = ImageDraw.Draw(glow)
    cx, cy = s // 2, int(s * 0.56)
    for r, alpha in [(88, 18), (68, 22), (50, 26)]:
        rr = r * scale
        gd.ellipse([cx - rr, cy - rr, cx + rr, cy + rr], fill=(229, 72, 77, alpha))
    img = Image.alpha_composite(img, glow)
    d = ImageDraw.Draw(img, "RGBA")

    # Mathematically tangent teardrop (zero seam between cone and sphere).
    drop_r = 56 * scale
    tip_y = int(s * 0.19)
    dist = cy - tip_y
    sin_a = drop_r / dist
    angle = math.asin(sin_a)
    left_x = cx - drop_r * math.cos(angle)
    right_x = cx + drop_r * math.cos(angle)
    tan_y = cy - drop_r * math.sin(angle)

    d.ellipse([cx - drop_r, cy - drop_r, cx + drop_r, cy + drop_r], fill=(229, 72, 77, 255))
    d.polygon([(cx, tip_y), (left_x, tan_y), (right_x, tan_y)], fill=(229, 72, 77, 255))

    # Clean white upward chevron ("up") with rounded caps inside the drop.
    stroke = 18 * scale
    chev_y = int(s * 0.585)
    chev_w = int(s * 0.095)
    chev_h = int(s * 0.092)
    p1 = (cx - chev_w, chev_y + chev_h // 2)
    p2 = (cx, chev_y - chev_h // 2)
    p3 = (cx + chev_w, chev_y + chev_h // 2)
    d.line([p1, p2, p3], fill=(255, 255, 255, 255), width=stroke, joint="curve")
    cr = stroke // 2
    for px, py in [p1, p2, p3]:
        d.ellipse([px - cr, py - cr, px + cr, py + cr], fill=(255, 255, 255, 255))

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
