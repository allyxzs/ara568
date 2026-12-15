#!/usr/bin/env python3
"""Gera assets/print.png e assets/demo.gif (820x460) da saída real da demo:
a calculadora de juros à esquerda, o carnê de parcelas à direita."""
import json
import os
import subprocess

from PIL import Image, ImageDraw, ImageFont

W, H = 820, 460
FELTRO, FELTRO_ESC, CORPO, LCD, PAPEL, TINTA, VERMELHO, VERDE, AMBAR, CREME = (
    (61, 90, 70), (36, 53, 43), (49, 70, 58), (207, 227, 184),
    (255, 250, 240), (36, 53, 43), (179, 64, 46), (31, 111, 84),
    (217, 138, 43), (247, 240, 220))


def fonte(tamanho, negrito=False, mono=False):
    if mono:
        candidatos = ("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"
                      if negrito else
                      "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",)
    else:
        candidatos = ("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
                      if negrito else
                      "/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf",
                      "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    for caminho in candidatos:
        if os.path.exists(caminho):
            return ImageFont.truetype(caminho, tamanho)
    return ImageFont.load_default()


def reais(v):
    return "R$ " + f"{v:,.2f}".replace(",", "X").replace(".", ",").replace("X", ".")


def pct(v, casas=1):
    return f"{v:.{casas}f}".replace(".", ",") + "%"


def cena(demo, canhotos=5, carimbo=False):
    im = Image.new("RGB", (W, H), FELTRO_ESC)
    d = ImageDraw.Draw(im)
    d.ellipse([-220, -260, W + 220, 300], fill=FELTRO)
    d.text((W // 2, 30), "ARA 568 — Crédito & Empréstimos",
           font=fonte(28, True), fill=CREME, anchor="mm")
    d.text((W // 2, 57), "a calculadora de juros e o carnê de parcelas",
           font=fonte(15), fill=(207, 220, 187), anchor="mm")
    sim = demo["comparacao"]["price"]
    sac = demo["comparacao"]["sac"]
    saude = demo["saude"]

    # ---- calculadora de mesa ----
    d.rounded_rectangle([48, 84, 318, 396], 18, fill=CORPO,
                        outline=(22, 36, 28), width=3)
    d.text((183, 102), "ARA·568 · CALCULADORA DE JUROS", font=fonte(11, True),
           fill=(207, 220, 187), anchor="mm")
    d.rounded_rectangle([66, 116, 300, 182], 6, fill=LCD,
                        outline=(138, 168, 115), width=3)
    d.text((76, 128), "PARCELA PRICE (HIPOTÉTICA)", font=fonte(10, True, mono=True),
           fill=(76, 102, 60), anchor="lm")
    d.text((292, 152), reais(sim["primeira_parcela"]),
           font=fonte(25, True, mono=True), fill=TINTA, anchor="rm")
    d.text((292, 172),
           f"{pct(sim['taxa_mensal_pct'], 2)}/mês = {pct(sim['taxa_anual_pct'])} ao ano",
           font=fonte(12, mono=True), fill=(61, 87, 48), anchor="rm")
    # teclas
    rotulos = [("PRICE", VERDE), ("SAC", (232, 223, 200)), ("C", VERMELHO),
               ("30.000", (232, 223, 200)), ("24×", (232, 223, 200)),
               ("%", (232, 223, 200))]
    for i, (rotulo, cor) in enumerate(rotulos):
        x = 66 + (i % 3) * 80
        y = 198 + (i // 3) * 52
        d.rounded_rectangle([x, y, x + 70, y + 42], 8, fill=cor,
                            outline=(22, 36, 28), width=2)
        d.text((x + 35, y + 21), rotulo, font=fonte(15, True),
               fill=CREME if cor != (232, 223, 200) else TINTA, anchor="mm")
    d.rounded_rectangle([66, 306, 216, 352], 8, fill=AMBAR,
                        outline=(22, 36, 28), width=2)
    d.text((141, 329), "= CALCULAR", font=fonte(17, True),
           fill=(255, 247, 232), anchor="mm")
    d.rounded_rectangle([226, 306, 300, 352], 8, fill=(232, 223, 200),
                        outline=(22, 36, 28), width=2)
    d.text((263, 329), "todas", font=fonte(14, True), fill=TINTA, anchor="mm")
    d.text((183, 376),
           f"SAC {reais(sac['primeira_parcela'])} → {reais(sac['ultima_parcela'])}",
           font=fonte(13, mono=True), fill=(207, 220, 187), anchor="mm")

    # ---- carnê de parcelas ----
    d.rounded_rectangle([348, 84, 772, 396], 5, fill=PAPEL,
                        outline=(201, 181, 134), width=2)
    for y in range(104, 388, 34):  # furos da espiral
        d.ellipse([360, y, 374, y + 14], fill=FELTRO, outline=(201, 181, 134), width=2)
    d.text((392, 108), "Carnê de parcelas", font=fonte(20, True),
           fill=TINTA, anchor="lm")
    d.text((392, 130),
           f"simulação hipotética Price de {reais(sim['principal'])} em {sim['meses']} meses",
           font=fonte(12), fill=(107, 90, 51), anchor="lm")
    d.line([392, 142, 756, 142], fill=TINTA, width=2)
    y = 158
    for p in sim["parcelas"][:canhotos]:
        d.rounded_rectangle([392, y - 12, 452, y + 12], 4, fill=TINTA)
        d.text((422, y), f"{p['numero']:02d}/{sim['meses']}",
               font=fonte(13, True, mono=True), fill=CREME, anchor="mm")
        d.text((464, y), f"juros {reais(p['juros'])}",
               font=fonte(12), fill=(93, 76, 42), anchor="lm")
        d.text((756, y), reais(p["pagamento"]),
               font=fonte(16, True, mono=True), fill=TINTA, anchor="rm")
        for x in range(392, 756, 12):  # picote
            d.line([x, y + 20, x + 6, y + 20], fill=(201, 181, 134), width=2)
        y += 38
    if canhotos >= 5:
        d.text((392, 352),
               f"juros Price {reais(sim['total_juros'])} · SAC {reais(sac['total_juros'])}",
               font=fonte(13, True), fill=TINTA, anchor="lm")
    if carimbo:
        selo = Image.new("RGBA", (230, 46), (0, 0, 0, 0))
        sd = ImageDraw.Draw(selo)
        sd.rounded_rectangle([2, 2, 228, 44], 6, outline=VERMELHO + (255,), width=4)
        sd.text((115, 23), "NÃO É OFERTA", font=fonte(21, True),
                fill=VERMELHO + (255,), anchor="mm")
        im.paste(selo.rotate(4, expand=True), (528, 360),
                 selo.rotate(4, expand=True))

    d.text((W // 2, 420),
           f"dívidas: {pct(saude['comprometimento_pct'])} da renda comprometidos · "
           f"ordem por taxa: cartão → carnê → pessoal → moto",
           font=fonte(15, True), fill=CREME, anchor="mm")
    d.text((W // 2, 443),
           "simulação educacional — não é oferta nem recomendação · 100% local",
           font=fonte(13), fill=(185, 203, 164), anchor="mm")
    return im


def main():
    raiz = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    saida = subprocess.run([os.path.join(raiz, "bin/ara568"), "demo"],
                           capture_output=True, text=True, check=True)
    demo = json.loads(saida.stdout)
    cena(demo, 5, carimbo=True).save(os.path.join(raiz, "assets/print.png"))
    quadros = ([cena(demo, n) for n in range(0, 7)]
               + [cena(demo, 6)] * 2
               + [cena(demo, 5, carimbo=True)] * 3)
    quadros[0].save(os.path.join(raiz, "assets/demo.gif"), save_all=True,
                    append_images=quadros[1:], duration=420, loop=0)
    print(f"print.png e demo.gif gerados ({len(quadros)} quadros)")


if __name__ == "__main__":
    main()
