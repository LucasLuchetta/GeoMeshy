"""Stack a reference image above our critique sheet: python tools/compare.py ref.png sheet.png out.png"""
import sys
from PIL import Image
ref, ours = Image.open(sys.argv[1]).convert("RGB"), Image.open(sys.argv[2]).convert("RGB")
w = max(ref.width, ours.width)
ref = ref.resize((w, round(ref.height * w / ref.width)))
ours = ours.resize((w, round(ours.height * w / ours.width)))
out = Image.new("RGB", (w, ref.height + ours.height), "white")
out.paste(ref, (0, 0)); out.paste(ours, (0, ref.height)); out.save(sys.argv[3])
