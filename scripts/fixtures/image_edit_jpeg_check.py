"""Checks kentos-image-edit's JPEG encoder against Pillow (docs/adr/0887 §3), without KentOS code: Pillow (libjpeg)
reads the crate's JPEG, and the crate's quality is compared with libjpeg's own JPEG of the same picture at the same
quality and the same 4:2:0 colour. The files come from

    cargo test -p kentos-image-edit --test all files_for_the_independent_jpeg_check -- --ignored

    python3 scripts/fixtures/image_edit_jpeg_check.py
"""
import io
import math
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / ".run/image-edit"


def psnr(a, b):
    pa, pb = a.convert("RGB").tobytes(), b.convert("RGB").tobytes()
    mse = sum((x - y) ** 2 for x, y in zip(pa, pb)) / len(pa)
    return 10 * math.log10(255 * 255 / mse) if mse else float("inf")


def main():
    worst = 0.0
    for name in ("resim", "buyuk"):
        source = Image.open(DIR / f"{name}.png")
        ours = Image.open(DIR / f"{name}.jpg")
        ours.load()
        assert ours.size == source.size, (ours.size, source.size)
        buf = io.BytesIO()
        source.convert("RGB").save(buf, "JPEG", quality=92, subsampling=2)
        theirs = Image.open(io.BytesIO(buf.getvalue()))
        a, b = psnr(source, ours), psnr(source, theirs)
        print(f"{name}: KentOS {a:.2f} dB ({(DIR / f'{name}.jpg').stat().st_size} B), "
              f"libjpeg {b:.2f} dB ({len(buf.getvalue())} B)")
        worst = max(worst, b - a)
    if worst > 1.0:
        sys.exit(f"KentOS'un JPEG'i libjpeg'inkinden {worst:.2f} dB kötü")
    print("tamam: Pillow okuyor, kalite libjpeg'inkiyle aynı düzeyde")


if __name__ == "__main__":
    main()
