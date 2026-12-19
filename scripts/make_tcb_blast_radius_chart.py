#!/usr/bin/env python3
"""Generate assets/chart-tcb-blast-radius.png (Phase 6 TCB threat model, Post 6 visual)."""
from PIL import Image, ImageDraw, ImageFont

S = 2  # 1600x900 logical at 2x => 3200x1800
W, H = 1600 * S, 900 * S
BG = "#0b0f17"; CARD = "#101725"; BORDER = "#252d3d"; ROW = "#151c2a"
FG = "#f8fafc"; MUTED = "#94a3b8"; DIM = "#64748b"
GREEN = "#4ade80"; GREEN_BG = "#0c211e"; GREEN_BD = "#1e553a"
RED = "#fb7185"; RED_BG = "#23121a"; RED_BD = "#5a2333"
AMBER = "#fbbf24"; AMBER_BG = "#231d0c"; AMBER_BD = "#5a4a1a"
BLUE = "#7dd3fc"; BLUE_BG = "#0d1c2a"; BLUE_BD = "#1f4763"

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
text(56, 40, "PHASE 6  ·  TCB BLAST RADIUS AND THREAT GRAMMAR ANALYSIS (EXPERIMENT N)", f(15, "SemiBold"), BLUE)
text(56, 66, "Rattle TCB: Assume-Breach Blast Radius", f(42, "Bold"), FG)
text(56, 124, "17 pipeline nodes, 11 formal threat statements, 5 rated CRITICAL (commit 3237c149)", f(19), MUTED)

# Legend (top right)
leg = [("Trusted, unverified", RED, RED_BG, RED_BD), ("Verified source", GREEN, GREEN_BG, GREEN_BD),
       ("Human reviewed", BLUE, BLUE_BG, BLUE_BD), ("Binary edge", AMBER, AMBER_BG, AMBER_BD)]
lx = 1544
for name, col, bg, bd in reversed(leg):
    w = tw(name, f(14, "Medium")) + 34
    lx -= w
    rrect(lx, 124, lx + w, 150, 13, bg, bd, 1)
    d.ellipse([(lx + 11) * S, 132.5 * S, (lx + 21) * S, 142.5 * S], fill=col)
    text(lx + 27, 137, name, f(14, "Medium"), col, anchor="lm")
    lx -= 10

# Pipeline panel
PX0, PX1 = 56, 1544
FY0, FY1 = 166, 494
rrect(PX0, FY0, PX1, FY1, 18, CARD, BORDER, 1)
text(PX0 + 28, FY0 + 20, "Trust Boundaries Along a Proved Build", f(24, "Bold"), FG)
text(PX0 + 28, FY0 + 54, "Red stages are trusted but unchecked. A fault there yields a normal-looking verdict for the wrong program.", f(16), MUTED)

nodes = [
    dict(tag="HUMAN REVIEWED", col=BLUE, bg=BLUE_BG, bd=BLUE_BD, title=["Source &", "Contracts"],
         lines=[("Spec trap: Some LIMIT", AMBER), ("passed proved mode", AMBER), ("with 0 warnings.", AMBER)], tagmono=False),
    dict(tag="UNVERIFIED / CRITICAL", col=RED, bg=RED_BG, bd=RED_BD, title=["Trusted Frontend"],
         stat=("786,930 LOC", RED),
         lines=[("33x the main kernel.", MUTED), ("Larger than the verified", MUTED), ("backend source.", MUTED),
                ("69 silent-miscompile", RED), ("cases listed by docs.", RED)]),
    dict(tag="VERIFIED", col=GREEN, bg=GREEN_BG, bd=GREEN_BD, title=["Backend Source"],
         stat=("431,838 LOC", GREEN),
         lines=[("+ 1.69M .antt proof", MUTED), ("lines.", MUTED), ("Proved relative to MIR", MUTED),
                ("semantics and the", MUTED), ("machine model.", MUTED)]),
    dict(tag="UNVERIFIED / CRITICAL", col=RED, bg=RED_BG, bd=RED_BD, title=["AnTT Elaborator", "& Proof Cache"],
         stat=("620,051 LOC", RED),
         lines=[("Decides which", MUTED), ("statement is proved.", MUTED), ("Stale-cache risk: a yes", RED),
                ("can rest on earlier", RED), ("sources.", RED)]),
    dict(tag="UNVERIFIED / CRITICAL", col=RED, bg=RED_BG, bd=RED_BD, title=["AnTT Main Kernel"],
         stat=("23,754 LOC", RED),
         lines=[("Never read line by line.", MUTED), ("8 open holes (docs).", RED), ("4 fixed Dec 11 to 14.", MUTED),
                ("nat extension made", MUTED), ("trust.clean false.", AMBER)]),
    dict(tag="BINARY EDGE", col=AMBER, bg=AMBER_BG, bd=AMBER_BD, title=["ELF / FFI &", "--unproved"],
         lines=[("FFI verdict: 7 axioms,", AMBER), ("\"No theorem covers", AMBER), ("the executable.\"", AMBER),
                ("--unproved: no", MUTED), ("guarantee claimed.", MUTED)]),
]

n = len(nodes)
gap = 30
bw = (PX1 - PX0 - 2 * 24 - gap * (n - 1)) / n
BY0, BY1 = FY0 + 80, FY1 - 8
for i, nd in enumerate(nodes):
    x0 = PX0 + 24 + i * (bw + gap)
    x1 = x0 + bw
    rrect(x0, BY0, x1, BY1, 14, nd["bg"], nd["bd"], 2)
    d.rounded_rectangle([x0 * S, BY0 * S, x1 * S, (BY0 + 6) * S], radius=3 * S, fill=nd["col"])
    cx = (x0 + x1) / 2
    # tag pill
    tf = f(11, "Bold")
    pw = tw(nd["tag"], tf) + 18
    rrect(cx - pw / 2, BY0 + 18, cx + pw / 2, BY0 + 40, 11, BG, nd["bd"], 1)
    text(cx, BY0 + 29, nd["tag"], tf, nd["col"], anchor="mm")
    ty = BY0 + 52
    for t in nd["title"]:
        text(cx, ty, t, f(19, "Bold"), FG, anchor="ma")
        ty += 25
    if len(nd["title"]) == 1:
        ty += 25
    if "stat" in nd:
        text(cx, ty + 2, nd["stat"][0], f(18, "Bold"), nd["stat"][1], anchor="ma")
        ty += 30
    else:
        ty += 6
    d.line([(x0 + 18) * S, (ty + 4) * S, (x1 - 18) * S, (ty + 4) * S], fill=nd["bd"], width=1 * S)
    ly = ty + 14
    for ln, lc in nd["lines"]:
        lf = mono(13) if ("Some LIMIT" in ln or ".antt" in ln or "--unproved" in ln or "nat " in ln) else f(14)
        if tw(ln, lf) > bw - 20:
            print("OVERFLOW", i, ln, tw(ln, lf), bw - 20)
        text(cx, ly, ln, lf, lc, anchor="ma")
        ly += 18
    print("node", i, "end", ly, "bottom", BY1)
    if i < n - 1:
        ax0 = x1 + 6
        ax1 = x1 + gap - 6
        ay = (BY0 + BY1) / 2
        d.line([ax0 * S, ay * S, (ax1 - 6) * S, ay * S], fill=DIM, width=3 * S)
        d.polygon([((ax1 - 8) * S, (ay - 7) * S), (ax1 * S, ay * S), ((ax1 - 8) * S, (ay + 7) * S)], fill=DIM)

# Bottom cards
LX0, LX1 = 56, 788
RX0, RX1 = 812, 1544
CY0, CY1 = 510, 836
rrect(LX0, CY0, LX1, CY1, 18, CARD, BORDER, 1)
rrect(RX0, CY0, RX1, CY1, 18, CARD, BORDER, 1)
d.rounded_rectangle([LX0 * S, (CY0 + 18) * S, (LX0 + 5) * S, (CY1 - 18) * S], radius=2 * S, fill=RED)
d.rounded_rectangle([(RX1 - 5) * S, (CY0 + 18) * S, RX1 * S, (CY1 - 18) * S], radius=2 * S, fill=GREEN)

text(LX0 + 30, CY0 + 22, "5 Silent, Wide Blast-Radius Choke Points", f(24, "Bold"), FG)
text(LX0 + 30, CY0 + 56, "Nothing downstream catches these. Later stages check the IR or terms they were handed.", f(16), MUTED)

left = [
    ("1", "Frontend miscompile", "Wrong MIR is proved correctly. 69 listed cases (documented).", "ALL VERIFIED"),
    ("2", "Elaborator or stale cache", "A yes can rest on earlier sources. AnTT calls the cache its weakest part.", "SILENT GLOBAL"),
    ("3", "Custom axiom misread", "Prints as true while proofs use a false reading (documented, contrived).", "SILENT GLOBAL"),
    ("4", "Main kernel soundness hole", "Any false term can be admitted. J2 to J5 fixed Dec 11 to 14.", "SILENT GLOBAL"),
    ("5", "Compromised rattle binary", "Built with no verdict. Runs every stage, AnTT included.", "SILENT GLOBAL"),
]
y = CY0 + 86
rh, rg = 40, 5
for num, t, sub, badge in left:
    rrect(LX0 + 22, y, LX1 - 22, y + rh, 9, ROW)
    cy = y + rh / 2
    d.ellipse([(LX0 + 34) * S, (cy - 12) * S, (LX0 + 58) * S, (cy + 12) * S], fill=BG, outline=RED, width=2 * S)
    text(LX0 + 46, cy, num, f(13, "Bold"), RED, anchor="mm")
    text(LX0 + 70, cy - 9, t, f(16, "SemiBold"), FG, anchor="lm")
    text(LX0 + 70, cy + 10, sub, f(13), MUTED, anchor="lm")
    bwid = tw(badge, f(11, "Bold")) + 16
    bx1 = LX1 - 34
    bx0 = bx1 - bwid
    widest = LX0 + 70 + max(tw(t, f(16, "SemiBold")), tw(sub, f(13)))
    if widest > bx0 - 10:
        print("LEFT OVERLAP", num, widest, bx0)
    rrect(bx0, cy - 11, bx1, cy + 11, 11, RED_BG, RED_BD, 1)
    text((bx0 + bx1) / 2, cy, badge, f(11, "Bold"), RED, anchor="mm")
    y += rh + rg
print("left end", y - rg, CY1)

text(RX0 + 30, CY0 + 22, "4 Cheapest High-Leverage Fixes", f(24, "Bold"), FG)
text(RX0 + 30 + tw("4 Cheapest High-Leverage Fixes", f(24, "Bold")) + 14, CY0 + 28, "No new proofs needed", f(16, "SemiBold"), GREEN)
text(RX0 + 30, CY0 + 56, "Recommended, not yet implemented or tested by us. Ranks 1, 2, 3 and 5 of the roadmap.", f(16), MUTED)

right = [
    ("1", "Clean-cache verdicts of record", "Use --no-cache or an empty cache folder, plus an antt report gate.", "T1"),
    ("2", "Zero-axiom CI gate on proved binaries", "Fail on non-empty *.verdict.axioms unless allowlisted. Proved zlib, exprc, control: 0.", "T2, T5"),
    ("3", "Differential frontend testing", "Check against an independent compiler and a MIR interpreter.", "T3"),
    ("4", "Warning on shadowed contract bindings", "Flag Some LIMIT style patterns. Print the elaborated contract.", "T6"),
]
y = CY0 + 86
rh, rg = 50, 6
for num, t, sub, th in right:
    rrect(RX0 + 22, y, RX1 - 22, y + rh, 9, ROW)
    cy = y + rh / 2
    d.ellipse([(RX0 + 34) * S, (cy - 13) * S, (RX0 + 60) * S, (cy + 13) * S], fill=GREEN_BG, outline=GREEN_BD, width=2 * S)
    text(RX0 + 47, cy, num, f(14, "Bold"), GREEN, anchor="mm")
    text(RX0 + 72, cy - 10, t, f(16, "SemiBold"), FG, anchor="lm")
    text(RX0 + 72, cy + 11, sub, f(13), MUTED, anchor="lm")
    bw2 = tw(th, f(12, "Bold")) + 18
    rrect(RX1 - 34 - bw2, cy - 12, RX1 - 34, cy + 12, 12, GREEN_BG, GREEN_BD, 1)
    text(RX1 - 34 - bw2 / 2, cy, th, f(12, "Bold"), GREEN, anchor="mm")
    if RX0 + 72 + max(tw(t, f(16, "SemiBold")), tw(sub, f(13))) > RX1 - 34 - bw2 - 10:
        print("RIGHT OVERLAP", num)
    y += rh + rg
print("right end", y - rg, CY1)

# Footer
text(56, 858, "Sources: results/phase6/tcb-threat-model.md  ·  Sizes are non-empty lines  ·  8 open holes are Anthropic's documented rows", f(16), DIM)
text(W / S - 56, 858, "weklund/rattle-bench | Phase 6 TCB Threat Model (Dec 2026)", f(16, "SemiBold"), BLUE, anchor="ra")

im.save("assets/chart-tcb-blast-radius.png", optimize=True)
print("saved")
