#!/usr/bin/env python3
"""Builds the example pack's sheet form, docs/packs/example/form/sheet.pdf.

One A4 page of plain boxes and labels in the standard Helvetica font, with one text field in each box, one
check box, and a row of nine check boxes whose fifth printed box holds two widgets (two fields, one over the other), and the
label of the spot where the field map's marks go (the app draws them; no field).
The bytes are the same on every run, so a test can compare a fresh build with the stored file.
No script, link or embedded file: a pack is data only. Run `python3 scripts/build_example_form.py` to rewrite it.

`--pad-to BYTES --out PATH` writes the same form grown to exactly BYTES by one unused stream of bytes that do not
compress, to time the pack checker on a form near the size limit (docs/packs/safety.md). It is never stored here.
"""
import argparse
import random
from pathlib import Path

PAGE = (595, 842)
MULTILINE = 1 << 12
# name, label, [x, y, width, height], field flags, font size (0 = fit)
FIELDS = [
    ("Name", "Name", [40, 770, 250, 24], 0, 12),
    ("Grit", "Grit", [40, 710, 70, 30], 0, 14),
    ("Wits", "Wits", [130, 710, 70, 30], 0, 14),
    ("Nerve", "Nerve", [220, 710, 70, 30], 0, 14),
    ("Stamina", "Stamina", [40, 650, 70, 30], 0, 14),
    ("Guard", "Guard", [130, 650, 70, 30], 0, 14),
    ("Oil", "Oil (now / most)", [220, 650, 100, 30], 0, 14),
    ("Gear", "Gear", [40, 500, 250, 110], MULTILINE, 10),
    ("Notes", "Notes", [320, 500, 235, 110], MULTILINE, 10),
]
# Check boxes: one single box, and a row of nine; the fifth printed box of the row has a second field under it.
BOX = 16
SINGLE = ("Grit Mark", "Grit marked", 330, 715)
ROW = [(f"Oil {i + 1}", 340 + 22 * i, 655) for i in range(9)]
UNDER = ("Oil 5 under", ROW[4][1], ROW[4][2])
BOXES = [(SINGLE[0], SINGLE[2], SINGLE[3])] + ROW + [UNDER]
# The spot of the field map's marks (rules 1.2): a label only; the app draws the marks, the form holds no field there.
MARKS = ("Stamina marks", 344, 630)


def build(pad_to: int = 0) -> bytes:
    objs: list[bytes] = []

    def add(body: str) -> int:
        objs.append(body.encode("latin-1"))
        return len(objs)

    # Object numbers are fixed by this order: 1 catalog, 2 pages, 3 font, 4 page, 5 content, 6 acroform, 7.. widgets.
    first_widget = 7
    on_obj = first_widget + len(FIELDS)  # then the off appearance, then one widget per check box
    refs = " ".join(f"{first_widget + i} 0 R" for i in range(len(FIELDS)))
    refs += "".join(f" {on_obj + 2 + i} 0 R" for i in range(len(BOXES)))
    add("<< /Type /Catalog /Pages 2 0 R /AcroForm 6 0 R >>")
    add("<< /Type /Pages /Kids [4 0 R] /Count 1 >>")
    add("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>")
    add(f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE[0]} {PAGE[1]}] /Resources << /Font << /F1 3 0 R >> >> "
        f"/Contents 5 0 R /Annots [{refs}] >>")
    ops = ["BT /F1 20 Tf 40 810 Td (Lantern Road) Tj ET", "0.5 w"]
    for _, label, (x, y, w, h), _, _ in FIELDS:
        ops.append(f"{x} {y} {w} {h} re S")
        ops.append(f"BT /F1 8 Tf {x} {y + h + 3} Td ({label}) Tj ET")
    for _, x, y in [SINGLE[:1] + SINGLE[2:]] + ROW:
        ops.append(f"{x} {y} {BOX} {BOX} re S")
    ops.append(f"BT /F1 8 Tf {SINGLE[2]} {SINGLE[3] + BOX + 3} Td ({SINGLE[1]}) Tj ET")
    ops.append(f"BT /F1 8 Tf {ROW[0][1]} {ROW[0][2] + BOX + 3} Td (Oil boxes) Tj ET")
    ops.append(f"BT /F1 8 Tf {MARKS[1] - 4} {MARKS[2] + 8} Td ({MARKS[0]}) Tj ET")
    stream = "\n".join(ops)
    add(f"<< /Length {len(stream)} >>\nstream\n{stream}\nendstream")
    add(f"<< /Fields [{refs}] /DR << /Font << /Helv 3 0 R >> >> /DA (/Helv 0 Tf 0 g) >>")
    for name, _, (x, y, w, h), flags, size in FIELDS:
        add(f"<< /Type /Annot /Subtype /Widget /FT /Tx /T ({name}) /Ff {flags} /F 4 /P 4 0 R "
            f"/Rect [{x} {y} {x + w} {y + h}] /DA (/Helv {size} Tf 0 g) >>")
    mark = f"2 2 m {BOX - 2} {BOX - 2} l {BOX - 2} 2 m 2 {BOX - 2} l S"
    for body in (mark, ""):
        add(f"<< /Type /XObject /Subtype /Form /BBox [0 0 {BOX} {BOX}] /Length {len(body)} >>\nstream\n{body}\nendstream")
    for name, x, y in BOXES:
        add(f"<< /Type /Annot /Subtype /Widget /FT /Btn /T ({name}) /V /Off /AS /Off /F 4 /P 4 0 R "
            f"/Rect [{x} {y} {x + BOX} {y + BOX}] /AP << /N << /Yes {on_obj} 0 R /Off {on_obj + 1} 0 R >> >> >>")
    out = assemble(objs)
    n = pad_to - len(out)
    while n > 0:
        # The padding object's frame and the longer xref offset take bytes too: shrink the data by the overshoot.
        padded = assemble(objs + [f"<< /Length {n:010d} >>\nstream\n".encode() + random.Random(0).randbytes(n)
                                  + b"\nendstream"])
        if len(padded) <= pad_to:
            return padded
        n -= len(padded) - pad_to
    return out


def assemble(objs: list[bytes]) -> bytes:
    out = bytearray(b"%PDF-1.7\n")
    offsets = []
    for i, body in enumerate(objs, 1):
        offsets.append(len(out))
        out += f"{i} 0 obj\n".encode() + body + b"\nendobj\n"
    xref = len(out)
    out += f"xref\n0 {len(objs) + 1}\n0000000000 65535 f \n".encode()
    for off in offsets:
        out += f"{off:010d} 00000 n \n".encode()
    out += f"trailer\n<< /Size {len(objs) + 1} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode()
    return bytes(out)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--pad-to", type=int, default=0, help="grow the form to exactly this many bytes")
    ap.add_argument("--out", type=Path, help="where to write (default: the example pack's form)")
    args = ap.parse_args()
    if args.pad_to and not args.out:
        ap.error("--pad-to needs --out: a padded form is never stored in the example pack")
    target = args.out or Path(__file__).resolve().parents[1] / "docs" / "packs" / "example" / "form" / "sheet.pdf"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(build(args.pad_to))
    print(f"wrote {target} ({target.stat().st_size} bytes)")
