"""Génère les icônes KaneDys (32x32, 128x128, 128x128@2x et icon.ico multi-tailles)."""
import math
from pathlib import Path
from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "src-tauri" / "icons"
SIZE = 1024  # supersampling 4x


def lerp(a: int, b: int, t: float) -> int:
    return int(round(a + (b - a) * t))


def draw_capsule(draw: ImageDraw.ImageDraw, p0: tuple[float, float], p1: tuple[float, float], r: float, fill: tuple[int, int, int, int]) -> None:
    x0, y0 = p0
    x1, y1 = p1
    dx, dy = x1 - x0, y1 - y0
    length = math.hypot(dx, dy)
    if length > 0:
        nx, ny = -dy / length * r, dx / length * r
        poly = [(x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny), (x0 - nx, y0 - ny)]
        draw.polygon(poly, fill=fill)
    draw.ellipse([x0 - r, y0 - r, x0 + r, y0 + r], fill=fill)
    draw.ellipse([x1 - r, y1 - r, x1 + r, y1 + r], fill=fill)


def make_icon() -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))

    # 1. Fond squircle dégradé Studio Craft Obsidian -> Bleu nuit profond
    bg = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = bg.load()
    for y in range(SIZE):
        t = y / (SIZE - 1)
        r = lerp(24, 12, t)
        g = lerp(34, 17, t)
        b = lerp(58, 30, t)
        for x in range(SIZE):
            dx = (x - SIZE * 0.28) / SIZE
            dy = (y - SIZE * 0.22) / SIZE
            d = (dx * dx + dy * dy) ** 0.5
            glow = max(0.0, 1.0 - d * 1.4) ** 2
            px[x, y] = (
                min(255, int(r + glow * 42)),
                min(255, int(g + glow * 78)),
                min(255, int(b + glow * 155)),
                255,
            )

    mask = Image.new("L", (SIZE, SIZE), 0)
    md = ImageDraw.Draw(mask)
    pad = 40
    radius = 232
    md.rounded_rectangle([pad, pad, SIZE - pad, SIZE - pad], radius=radius, fill=255)
    img.paste(bg, (0, 0), mask)

    draw = ImageDraw.Draw(img)
    # Bordure lumineuse subtile
    draw.rounded_rectangle(
        [pad + 6, pad + 6, SIZE - pad - 6, SIZE - pad - 6],
        radius=radius - 6,
        outline=(115, 172, 255, 86),
        width=12,
    )

    # 2. Monogramme "K" géométrique en capsules parfaites (blanc glacé + bleu électrique + corail syllabique)
    stroke = 60
    # Branche inférieure corail (#fb7185) — dessinée en premier pour passer proprement sous la jonction
    draw_capsule(draw, (430, 500), (722, 742), stroke, (251, 113, 133, 255))
    # Branche supérieure bleu électrique (#4c9aff)
    draw_capsule(draw, (376, 514), (720, 246), stroke, (76, 154, 255, 255))
    # Barre verticale du K (blanc glacé)
    draw_capsule(draw, (306, 246), (306, 742), stroke, (240, 246, 255, 255))

    # 3. Deux pilules syllabiques signature sous le K
    pill_y = 856
    pill_r = 22
    draw_capsule(draw, (268, pill_y), (468, pill_y), pill_r, (96, 165, 250, 235))
    draw_capsule(draw, (544, pill_y), (744, pill_y), pill_r, (251, 113, 133, 235))

    return img


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    master = make_icon()
    for name, sz in [("32x32.png", 32), ("128x128.png", 128), ("128x128@2x.png", 256)]:
        master.resize((sz, sz), Image.Resampling.LANCZOS).save(OUT / name, format="PNG")
    ico_sizes = [(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]
    master.save(OUT / "icon.ico", format="ICO", sizes=ico_sizes)
    print("Icons regenerated in", OUT)


if __name__ == "__main__":
    main()
