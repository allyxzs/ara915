#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) do ARA 915 com PIL.
Cena: estante de biblioteca pública; o GIF carimba selos nos livros."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont

RAIZ = Path(__file__).resolve().parent.parent
W, H = 820, 460
CORES = ["#8c3b2e", "#2e6b6b", "#c98a2d", "#4a5d8c", "#6b8c3b", "#7a4a7e", "#a85a2d", "#3b6b8c"]
NOMES = ["Licença", "Dados", "Código", "Métodos", "Pré-reg.", "Ambiente", "Metadados", "Hashes"]
OK = [True, True, True, True, False, True, True, True]


def fonte(tam):
    for caminho in ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf",
                    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"):
        try:
            return ImageFont.truetype(caminho, tam)
        except OSError:
            continue
    return ImageFont.load_default()


def cena(quadro=11):
    img = Image.new("RGB", (W, H), "#2e1f12")
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([30, 20, W - 30, H - 20], 10, fill="#4a2f1b", outline="#3a2413", width=8)
    d.text((W // 2, 52), "ARA 915 · Ciência Aberta", font=fonte(30), fill="#f3e9d2", anchor="mm")
    d.text((W // 2, 86), "estante da biblioteca pública · completude 87,5% · QUASE LÁ",
           font=fonte(17), fill="#d9bc85", anchor="mm")
    base = 372
    for i, (cor, nome, ok) in enumerate(zip(CORES, NOMES, OK)):
        x = 72 + i * 86
        altura = 225 if ok else 118
        y = base - altura
        d.rounded_rectangle([x, y, x + 64, base], 6, fill=cor, outline="#2e1f12", width=3)
        d.rectangle([x, y + 16, x + 64, y + 28], fill="#e8d5a8")
        if ok and i < quadro:
            cx, cy = x + 32, y + 62
            d.ellipse([cx - 17, cy - 17, cx + 17, cy + 17], outline="#fff3d6", width=4)
            d.line([cx - 8, cy, cx - 2, cy + 7], fill="#fff3d6", width=4)
            d.line([cx - 2, cy + 7, cx + 9, cy - 8], fill="#fff3d6", width=4)
        elif not ok:
            d.text((x + 32, y + 58), "?", font=fonte(26), fill="#fff3d6", anchor="mm")
        d.text((x + 32, base + 26), nome, font=fonte(14), fill="#e8d5a8", anchor="mm")
    d.rectangle([52, base, W - 52, base + 16], fill="#6b4423")
    # marcador do carimbo deslizando pela prateleira (anima o GIF)
    mx = 72 + min(quadro, 11) * 58
    d.ellipse([mx, 104, mx + 14, 118], fill="#c98a2d", outline="#fff3d6", width=2)
    d.text((W // 2, H - 34), "pacote de exemplo fictício · selo = item cumprido do checklist",
           font=fonte(14), fill="#d9bc85", anchor="mm")
    return img


def main():
    assets = RAIZ / "assets"
    assets.mkdir(exist_ok=True)
    cena().save(assets / "print.png")
    quadros = [cena(q) for q in range(12)]
    quadros[0].save(assets / "demo.gif", save_all=True, append_images=quadros[1:],
                    duration=260, loop=0)
    print("assets gerados:", assets / "print.png", assets / "demo.gif")


if __name__ == "__main__":
    main()
