#!/usr/bin/env python3
"""Generate assets/chart-proof-audit-trap.png (Phase 6 proof audit, Post 4 visual)."""
from PIL import Image, ImageDraw, ImageFont

S = 2  # 1600x900 logical at 2x => 3200x1800
W, H = 1600 * S, 900 * S
BG = "#0b0f17"; CARD = "#101725"; BORDER = "#252d3d"; ROW = "#151c2a"
FG = "#f8fafc"; MUTED = "#94a3b8"; DIM = "#64748b"
GREEN = "#4ade80"; GREEN_BG = "#0c211e"; GREEN_BD = "#1e553a"
RED = "#fb7185"; AMBER = "#fbbf24"; BLUE = "#7dd3fc"

INTER = "/usr/share/fonts/truetype/sand-box/google/Inter/Inter-VariableFont_opsz,wght.ttf"
MONO = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
MONOB = "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"

def f(size, weight="Regular"):
    ft = ImageFont.truetype(INTER, size * S)
    try:
        ft.set_variation_by_name(weight)
    except Exception:
        pass
    return ft

def mono(size, bold=False):
    return ImageFont.truetype(MONOB if bold else MONO, size * S)

im = Image.new("RGB", (W, H), BG)
d = ImageDraw.Draw(im)

def text(x, y, s, font, fill, anchor="la"):
    d.text((x * S, y * S), s, font=font, fill=fill, anchor=anchor)

def rrect(x0, y0, x1, y1, r, fill=None, outline=None, width=1):
    d.rounded_rectangle([x0 * S, y0 * S, x1 * S, y1 * S], radius=r * S, fill=fill, outline=outline, width=width * S)

def tw(s, font):
    return d.textlength(s, font=font) / S

# Header
text(56, 44, "CHART 5 OF 5  ·  PROOF AND SOUNDNESS AUDIT (EXPERIMENT N)", f(15, "SemiBold"), BLUE)
text(56, 72, "Rattle's Prover Caught 8 of 8 Planted Bugs. Three Gaps Remain.", f(42, "Bold"), FG)
text(56, 132, "Bazel proved mode vs rattle build --unproved, plus AnTT rechecks. Pinned Rattle 3237c149 on Intel Xeon, Ubuntu 24.04.", f(19), MUTED)

# Panels
LX0, LX1 = 56, 788
RX0, RX1 = 812, 1544
PY0, PY1 = 180, 826
rrect(LX0, PY0, LX1, PY1, 18, CARD, BORDER, 1)
rrect(RX0, PY0, RX1, PY1, 18, CARD, BORDER, 1)

# Left panel
text(LX0 + 30, PY0 + 24, "Prover Caught 8/8 Planted Bugs", f(26, "Bold"), FG)
text(LX0 + 30, PY0 + 62, "Each probe rejected in Bazel proved mode. --unproved compiled all 8 (exit 0).", f(17), MUTED)

# column headers
hy = PY0 + 100
text(LX0 + 30, hy, "PLANTED BUG OR CHEAT", f(13, "SemiBold"), DIM)
text(LX1 - 190, hy, "PROVED BUILD", f(13, "SemiBold"), DIM, anchor="ma")
text(LX1 - 62, hy, "--UNPROVED RUN", f(13, "SemiBold"), DIM, anchor="ma")

rows = [
    ("Out-of-bounds array read", "1.70 s", "exit 50, no message"),
    ("i32 signed overflow", "1.63 s", "exit 0, silent"),
    ("Divide by zero", "1.44 s", "SIGFPE crash"),
    ("False ensures postcondition", "1.59 s", "exit 1"),
    ("Proof hole (sorry)", "1.69 s", "exit 42"),
    ("Non-terminating #[total] loop", "1.47 s", "hung past 3 s"),
    ("unsafe null pointer dereference", "1.73 s", "SIGSEGV crash"),
    ("Violated caller requires", "1.64 s", "exit 2"),
]
y = PY0 + 122
rh, gap = 46, 7
for name, t, un in rows:
    rrect(LX0 + 22, y, LX1 - 22, y + rh, 10, ROW)
    cy = y + rh / 2
    text(LX0 + 42, cy, name, f(19, "Medium"), FG, anchor="lm")
    # caught badge
    bx1, bx0 = LX1 - 140, LX1 - 240
    rrect(bx0, cy - 15, bx1, cy + 15, 15, GREEN_BG, GREEN_BD, 1)
    d.line([(bx0 + 14) * S, cy * S, (bx0 + 19) * S, (cy + 5) * S], fill=GREEN, width=3 * S)
    d.line([(bx0 + 19) * S, (cy + 5) * S, (bx0 + 28) * S, (cy - 6) * S], fill=GREEN, width=3 * S)
    text(bx0 + 36, cy, t, f(16, "SemiBold"), GREEN, anchor="lm")
    text(LX1 - 62, cy, un, f(16), RED, anchor="mm")
    y += rh + gap

# left callout
cy0 = y + 6
rrect(LX0 + 22, cy0, LX1 - 22, PY1 - 22, 12, GREEN_BG, GREEN_BD, 1)
text(LX0 + 42, cy0 + 14, "Proved rattle-assembly zlib, exprc, and the control binary: 0 custom axioms.", f(17, "SemiBold"), GREEN)
text(LX0 + 42, cy0 + 42, "AnTT --no-cache recheck of antt/lib/native rejected every 1-byte tamper.", f(16), "#bbf7d0")
print("left callout", cy0, PY1 - 22)

# Right panel
text(RX0 + 30, PY0 + 24, "Where the Proof Stops: 3 Real Gaps", f(26, "Bold"), FG)
text(RX0 + 30, PY0 + 62, "A proof covers the contract and the MIR the trusted frontend produced, not more.", f(17), MUTED)

gaps = [
    ("1", "Spec Trap: Some LIMIT in a Pattern", AMBER, [
        "Contract: ensures with pattern [ Some LIMIT | None ]. Returns Some(0),",
        "while LIMIT = 7. LIMIT silently binds a fresh variable, so any Some matches.",
        "Passed Bazel proved mode (exit 0) with 0 warnings.",
        "The honest check, result = Some types.LIMIT, was rejected.",
    ]),
    ("2", "786,930-Line Trusted Frontend", RED, [
        "Source to MIR is unverified: 786,930 non-empty lines (715,407 excluding tests).",
        "Larger than the 431,838-line verified backend source.",
        "THREAT_MODEL_DETAILS.md lists 69 silent-miscompile cases,",
        "so a valid proof can cover MIR that differs from the source.",
    ]),
    ("3", "23,754-Line AnTT Kernel, Never Audited", RED, [
        "Main kernel kernels/judge: 23,754 lines. Docs: no person has read it line by line.",
        "antt/docs/soundness-record.md lists 8 open false-statement holes",
        "(stale caches, mounts, inferred or hidden axioms, plugin fallbacks).",
        "Recheck of antt/lib/native: 0 axioms, 0 holes, but trust.clean: false (nat).",
    ]),
]
gy = PY0 + 100
gh, ggap = 166, 12
for num, title, col, lines in gaps:
    rrect(RX0 + 22, gy, RX1 - 22, gy + gh, 12, ROW)
    d.ellipse([(RX0 + 42) * S, (gy + 18) * S, (RX0 + 78) * S, (gy + 54) * S], fill=BG, outline=col, width=2 * S)
    text(RX0 + 60, gy + 36, num, f(18, "Bold"), col, anchor="mm")
    text(RX0 + 94, gy + 36, title, f(22, "Bold"), FG, anchor="lm")
    ly = gy + 68
    for ln in lines:
        text(RX0 + 94, ly, ln, mono(15) if num == "1" and ly == gy + 68 else f(16), MUTED if not ln.startswith("Passed") else AMBER)
        ly += 22
    gy += gh + ggap
print("right end", gy - ggap, PY1)

# Footer
text(56, 858, "Pinned Rattle 3237c149 · Proved rejections took 1.44 to 1.73 s · Sources: results/phase6/report.md", f(16), DIM)
text(W / S - 56, 858, "weklund/rattle-bench | Phase 6 Proof & TCB Audit (Dec 2026)", f(16, "SemiBold"), BLUE, anchor="ra")

im.save("assets/chart-proof-audit-trap.png", optimize=True)
print("saved")
