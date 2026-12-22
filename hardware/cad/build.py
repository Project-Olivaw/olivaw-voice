"""Printed parts for the voice: a buzzer pod, a KY-006 cradle and a ported speaker box.

Reads ../params.toml, writes step/<part>.step and stl/<part>.stl (print orientation) and
CAD_REPORT.md with sizes, the speaker cavity's air volume and its Helmholtz frequency.

    ./cad.sh            build everything
    ./cad.sh --check    checks only, writes nothing
"""

import math
import sys
import tomllib
from pathlib import Path

import cadquery as cq

HERE = Path(__file__).parent
P = tomllib.loads((HERE.parent / "params.toml").read_text())
B, K, S, X, PR = P["buzzer"], P["ky006"], P["speaker"], P["box"], P["print"]
WALL = X["wall_mm"]
TAB = X["flange_tab_mm"]


def tabs(body: cq.Workplane, length: float, z0: float, t: float) -> cq.Workplane:
    """Two mounting tabs along x with M3 clearance holes, flush with the bottom."""
    for sx in (-1, 1):
        tab = (
            cq.Workplane("XY")
            .box(TAB, TAB, t, centered=(True, True, False))
            .translate((sx * (length / 2 + TAB / 2 - 0.5), 0, z0))
            .faces(">Z")
            .workplane()
            .hole(X["clearance_hole_mm"])
        )
        body = body.union(tab)
    return body


def buzzer_pod() -> cq.Workplane:
    """A cup for the 12 mm buzzer: face against a sound hole, leads out of the open bottom.
    Printed upside down (sound hole on the bed)."""
    bore = B["diameter_mm"] + 2 * B["fit_mm"]
    outer = bore + 2 * WALL
    top = 1.6
    h = B["height_mm"] + top
    cup = cq.Workplane("XY").circle(outer / 2).extrude(h)
    cup = cup.cut(cq.Workplane("XY").circle(bore / 2).extrude(B["height_mm"]))
    cup = cup.cut(cq.Workplane("XY").circle(2.0).extrude(h + 1))
    return tabs(cup, outer, 0, 2.4)


def ky006_cradle() -> cq.Workplane:
    """A plate with a pocket for the KY-006 board, a window for its buzzer and an insert hole."""
    bx, by = K["board_x_mm"] + 0.4, K["board_y_mm"] + 0.4
    ox, oy = bx + 2 * WALL, by + 2 * WALL
    t = 2.0 + K["board_t_mm"]
    plate = cq.Workplane("XY").box(ox, oy, t, centered=(True, True, False))
    plate = plate.cut(cq.Workplane("XY").box(bx, by, K["board_t_mm"], centered=(True, True, False)).translate((0, 0, 2.0)))
    plate = plate.cut(cq.Workplane("XY").circle(K["buzzer_diameter_mm"] / 2 - 1.0).extrude(t + 1))
    hx = -bx / 2 + K["hole_from_edge_mm"]
    plate = plate.cut(cq.Workplane("XY").circle(X["insert_hole_mm"] / 2).extrude(t).translate((hx, 0, 0)))
    return tabs(plate, ox, 0, 2.0)


def box_dims() -> tuple[float, float, float]:
    """Inside length, width and height of the speaker cavity, sized for the target volume."""
    h = X["cavity_height_mm"]
    x = S["length_mm"] + 2 * S["fit_mm"] + 4.0
    y = max(S["width_mm"] + 4.0, X["cavity_cm3"] * 1000 / (x * h))
    return x, y, h


BOSS = 7.0  # insert boss side in the corners


def speaker_back() -> cq.Workplane:
    """The cavity: a cup with corner bosses for M3 inserts, a port tube and mounting tabs."""
    x, y, h = box_dims()
    ox, oy = x + 2 * WALL, y + 2 * WALL
    body = cq.Workplane("XY").box(ox, oy, h + WALL, centered=(True, True, False))
    body = body.cut(cq.Workplane("XY").box(x, y, h, centered=(True, True, False)).translate((0, 0, WALL)))
    for sx in (-1, 1):
        for sy in (-1, 1):
            cx, cy = sx * (x / 2 - BOSS / 2), sy * (y / 2 - BOSS / 2)
            boss = cq.Workplane("XY").box(BOSS, BOSS, h, centered=(True, True, False)).translate((cx, cy, WALL))
            body = body.union(boss).cut(
                cq.Workplane("XY").circle(X["insert_hole_mm"] / 2).extrude(6.0).translate((cx, cy, WALL + h - 6.0))
            )
    d, length = X["port_diameter_mm"], X["port_length_mm"]
    inner = length - WALL
    zc = WALL + h / 2
    if inner > 0:
        tube = cq.Workplane("YZ").circle(d / 2 + 1.2).extrude(inner).translate((-x / 2, 0, zc))
        body = body.union(tube)
    port = cq.Workplane("YZ").circle(d / 2).extrude(length + 0.2).translate((-x / 2 - WALL - 0.1, 0, zc))
    body = body.cut(port)
    return tabs(body, ox, 0, WALL)


def speaker_front() -> cq.Workplane:
    """The baffle: the speaker sits in a pocket on the inside, sound leaves through slots.
    Printed outer face down."""
    x, y, _ = box_dims()
    ox, oy = x + 2 * WALL, y + 2 * WALL
    t = X["lid_mm"] + S["flange_mm"]
    lid = cq.Workplane("XY").box(ox, oy, t, centered=(True, True, False))
    sl, sw = S["length_mm"] + 2 * S["fit_mm"], S["width_mm"] + 2 * S["fit_mm"]
    lid = lid.cut(cq.Workplane("XY").box(sl, sw, S["flange_mm"], centered=(True, True, False)).translate((0, 0, X["lid_mm"])))
    slot, n = X["grille_slot_mm"], 0
    span = sl - 4.0
    while (n + 1) * 2 * slot <= span:
        n += 1
    for i in range(n):
        px = -span / 2 + slot / 2 + i * 2 * slot
        lid = lid.cut(cq.Workplane("XY").box(slot, sw - 3.0, X["lid_mm"] + 0.2, centered=(True, True, False)).translate((px, 0, -0.1)))
    for sx in (-1, 1):
        for sy in (-1, 1):
            cx, cy = sx * (x / 2 - BOSS / 2), sy * (y / 2 - BOSS / 2)
            lid = lid.cut(cq.Workplane("XY").circle(X["clearance_hole_mm"] / 2).extrude(t + 1).translate((cx, cy, -0.5)))
    return lid


def port_plug() -> cq.Workplane:
    """Closes the port for the sealed comparison: a light press fit with a grip head."""
    d = X["port_diameter_mm"] - 0.15
    head = cq.Workplane("XY").circle(d / 2 + 1.5).extrude(2.0)
    return head.union(cq.Workplane("XY").circle(d / 2).extrude(6.0).translate((0, 0, 2.0)))


def air_volume_cm3() -> float:
    """Air behind the speaker: cavity minus bosses, port tube and the speaker's back."""
    x, y, h = box_dims()
    v = x * y * h
    v -= 4 * BOSS * BOSS * h
    inner = X["port_length_mm"] - WALL
    if inner > 0:
        v -= math.pi * ((X["port_diameter_mm"] / 2 + 1.2) ** 2 - (X["port_diameter_mm"] / 2) ** 2) * inner
    v -= S["length_mm"] * S["width_mm"] * S["depth_mm"] * 0.6  # magnet and basket, roughly
    return v / 1000


def helmholtz_hz(v_cm3: float) -> float:
    """f = c / (2 pi) * sqrt(A / (V * Leq)), Leq = L + 0.3 D (end correction)."""
    d = X["port_diameter_mm"] / 1000
    a = math.pi * d * d / 4
    leq = X["port_length_mm"] / 1000 + 0.3 * d
    return PR["speed_of_sound_m_s"] / (2 * math.pi) * math.sqrt(a / (v_cm3 * 1e-6 * leq))


PARTS = {
    "buzzer-pod": buzzer_pod,
    "ky006-cradle": ky006_cradle,
    "speaker-back": speaker_back,
    "speaker-front": speaker_front,
    "port-plug": port_plug,
}


def main(check: bool) -> None:
    lines = ["# CAD report", "", "Generated by `build.py` from `../params.toml`. Do not edit. Nothing has been printed yet;", "every bought-part dimension is `[measure]` in the parameters.", "", "| Part | Size x y z (mm) | Solid (cm3) | Fits the bed |", "| --- | --- | ---: | --- |"]
    ok = True
    for name, make in PARTS.items():
        part = make()
        bb = part.val().BoundingBox()
        fits = bb.xlen <= PR["bed_mm"] and bb.ylen <= PR["bed_mm"]
        ok &= fits and part.val().isValid()
        lines.append(f"| {name} | {bb.xlen:.1f} x {bb.ylen:.1f} x {bb.zlen:.1f} | {part.val().Volume() / 1000:.2f} | {'yes' if fits else 'NO'} |")
        if not check:
            (HERE / "step").mkdir(exist_ok=True)
            (HERE / "stl").mkdir(exist_ok=True)
            cq.exporters.export(part, str(HERE / "step" / f"{name}.step"))
            cq.exporters.export(part, str(HERE / "stl" / f"{name}.stl"), tolerance=0.05, angularTolerance=0.2)
    v = air_volume_cm3()
    f = helmholtz_hz(v)
    x, y, h = box_dims()
    lines += [
        "",
        "## Speaker cavity",
        "",
        f"- Inside {x:.1f} x {y:.1f} x {h:.1f} mm; air behind the speaker about {v:.1f} cm3 (gross inside volume {X["cavity_cm3"]} cm3).",
        f"- Port {X['port_diameter_mm']} mm x {X['port_length_mm']} mm: Helmholtz frequency about {f:.0f} Hz.",
        "- The port helps where the speaker runs out of bass: tune it near the speaker's own resonance `[measure]`",
        "  (sweep a tone, find where the speaker gets loud). Longer or narrower port: lower; bigger cavity: lower.",
        "- `port-plug` closes the port: listen both ways (docs/03-amplifier.md).",
    ]
    if not check:
        (HERE / "CAD_REPORT.md").write_text("\n".join(lines) + "\n")
    print("\n".join(lines[5:]))
    if not ok:
        sys.exit("a part is invalid or does not fit the bed")


if __name__ == "__main__":
    main("--check" in sys.argv)
