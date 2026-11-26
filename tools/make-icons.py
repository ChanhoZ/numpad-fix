# 트레이 아이콘(켜짐·꺼짐 PNG)과 실행 파일 아이콘(ICO)을 만든다.
# 실행: py -3 tools/make-icons.py   (Pillow 필요)
# 결과는 assets/ 에 쓰이고 저장소에 커밋한다 — 빌드할 때마다 다시 만들지 않는다.

from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets"
OUT.mkdir(exist_ok=True)

BIG = 256  # 크게 그린 뒤 줄여서 테두리를 부드럽게 한다


def draw(bg, key, accent):
    img = Image.new("RGBA", (BIG, BIG), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    # 바탕: 둥근 사각형
    d.rounded_rectangle([8, 8, BIG - 8, BIG - 8], radius=52, fill=bg)
    # 넘패드 3×3 키, 가운데 아래(1번 자리 대신 눈에 띄게 왼쪽 아래)를 강조색으로
    pad, gap = 44, 14
    size = (BIG - 2 * pad - 2 * gap) // 3
    for row in range(3):
        for col in range(3):
            x = pad + col * (size + gap)
            y = pad + row * (size + gap)
            fill = accent if (row, col) == (2, 0) else key
            d.rounded_rectangle([x, y, x + size, y + size], radius=14, fill=fill)
    return img


on = draw(bg=(37, 99, 235, 255), key=(255, 255, 255, 255), accent=(250, 204, 21, 255))
off = draw(bg=(156, 163, 175, 255), key=(243, 244, 246, 255), accent=(209, 213, 219, 255))

on.resize((32, 32), Image.LANCZOS).save(OUT / "tray-on.png")
off.resize((32, 32), Image.LANCZOS).save(OUT / "tray-off.png")
on.save(OUT / "app.ico", sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (256, 256)])
print("assets/tray-on.png, assets/tray-off.png, assets/app.ico")
