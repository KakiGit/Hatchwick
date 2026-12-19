"""Build the Termagotchi character models in Blender and export `.tmesh`.

Run inside Blender (for example through the Blender Lab MCP add-on):

    exec(compile(open("tools/blender/build_termagotchi.py").read(),
                 "build_termagotchi.py", "exec"))

The script rebuilds a clean scene with one collection per companion variant,
saves `assets/models/termagotchi.blend`, and writes the deterministic mesh
export consumed by `termforge`'s `sprite_pipeline` example.
"""

import math
import os

import bmesh
import bpy
from mathutils import Euler, Matrix, Vector

try:
    ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
except NameError:
    # Executed through the Blender Lab MCP add-on without a file path.
    ROOT = "/home/kaki/Github/Termagotchi"
MODEL_DIR = os.path.join(ROOT, "assets", "models")
TMESH_PATH = os.path.join(MODEL_DIR, "termagotchi.tmesh")
BLEND_PATH = os.path.join(MODEL_DIR, "termagotchi.blend")

STRETCH_X = 1.28
STRETCH_Y = 1.0
LEG_LIFT = 0.14

# Rendering prototypes: well-separated hues so shading-invariant pixel-art
# classification can recover each semantic class from a lit 3D render.
PROTOTYPES = [
    ("o", (12, 12, 12)),
    ("b", (190, 30, 110)),
    ("l", (220, 190, 20)),
    ("d", (85, 18, 180)),
    ("p", (20, 150, 200)),
    ("c", (180, 45, 12)),
    ("e", (15, 45, 155)),
    ("w", (225, 225, 225)),
    ("a", (20, 185, 45)),
    ("h", (20, 170, 120)),
    ("m", (220, 120, 20)),
]

# Camera framing per variant: target height, visible world height.
FRAMING = {
    "Egg": (0.74, 1.98),
    "Baby": (0.81, 2.10),
    "Child": (0.97, 2.34),
    "Teen": (1.05, 2.46),
    "AdultSpark": (1.13, 2.56),
    "AdultDewdrop": (1.13, 2.56),
    "AdultPebble": (1.13, 2.56),
}

# Per-variant stretch keeps every stage round and chubby from every angle.
X_SCALE = {
    "Egg": 1.24,
    "Baby": 1.36,
    "Child": 1.56,
    "Teen": 1.72,
    "Adult": 1.86,
}
Y_SCALE = {
    "Egg": 1.30,
    "Baby": 1.78,
    "Child": 1.78,
    "Teen": 1.76,
    "Adult": 1.74,
}

FAMILIES = ("classic", "floaty", "ember", "tide", "sprout")
FAMILY_FRAME = {
    "classic": 1.0,
    "floaty": 1.02,
    "ember": 1.12,
    "tide": 1.07,
    "sprout": 1.06,
}

# Shape language per sprite family. Classic is the legged chibi; Floaty hovers
# without legs; Ember, Tide, and Sprout are original elemental critters.
STYLES = {
    "classic": {
        "floats": False, "ears": "cone", "tail": "puff",
    },
    "floaty": {
        "floats": True, "ears": "cone", "ear_scale": 1.08, "tail": "wisp",
    },
    "ember": {
        "floats": False, "ears": "tall", "ear_scale": 1.05, "ear_h_mult": 1.25,
        "tail": "flame", "muzzle": True, "forehead_tuft": True, "cheek_fluff": True,
    },
    "tide": {
        "floats": False, "ears": "fin", "tail": "fin", "head_fin": True,
    },
    "sprout": {
        "floats": False, "ears": "leaf", "tail": "leaf", "head_leaf": True,
    },
}


def clear_scene():
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for collection in list(bpy.data.collections):
        bpy.data.collections.remove(collection)
    for mesh in list(bpy.data.meshes):
        bpy.data.meshes.remove(mesh)
    for material in list(bpy.data.materials):
        bpy.data.materials.remove(material)


def material_for(symbol):
    name = f"cls_{symbol}"
    material = bpy.data.materials.get(name)
    if material is not None:
        return material
    material = bpy.data.materials.new(name)
    rgb = dict(PROTOTYPES)[symbol]
    material.diffuse_color = (rgb[0] / 255.0, rgb[1] / 255.0, rgb[2] / 255.0, 1.0)
    return material


def uv_sphere(radii, segments=12, rings=7):
    rx, ry, rz = radii
    verts = [(0.0, 0.0, rz)]
    for ring in range(1, rings):
        phi = math.pi / 2.0 - ring * math.pi / rings
        cp, sp = math.cos(phi), math.sin(phi)
        for seg in range(segments):
            theta = seg * math.tau / segments
            verts.append((cp * math.cos(theta) * rx, cp * math.sin(theta) * ry, sp * rz))
    verts.append((0.0, 0.0, -rz))
    faces = []
    bottom = len(verts) - 1
    for seg in range(segments):
        nxt = (seg + 1) % segments
        faces.append((0, 1 + seg, 1 + nxt))
        last = 1 + (rings - 2) * segments
        faces.append((bottom, last + nxt, last + seg))
    for ring in range(rings - 2):
        start = 1 + ring * segments
        below = start + segments
        for seg in range(segments):
            nxt = (seg + 1) % segments
            faces.append((start + seg, below + seg, below + nxt, start + nxt))
    return verts, faces


def cone(radius, height, segments=10):
    verts = []
    for seg in range(segments):
        theta = seg * math.tau / segments
        verts.append((math.cos(theta) * radius, math.sin(theta) * radius, 0.0))
    apex = len(verts)
    verts.append((0.0, 0.0, height))
    base_center = len(verts)
    verts.append((0.0, 0.0, 0.0))
    faces = []
    for seg in range(segments):
        nxt = (seg + 1) % segments
        faces.append((seg, nxt, apex))
        faces.append((base_center, nxt, seg))
    return verts, faces


def transform(verts, center=(0.0, 0.0, 0.0), rotation=(0.0, 0.0, 0.0)):
    matrix = Euler(rotation, "XYZ").to_matrix()
    out = []
    for x, y, z in verts:
        p = matrix @ Vector((x, y, z))
        out.append((p.x + center[0], p.y + center[1], p.z + center[2]))
    return out


def add_part(collection, name, geometry, center=(0.0, 0.0, 0.0), rotation=(0.0, 0.0, 0.0), cls="b", auto_shade=False):
    verts, faces = geometry
    verts = transform(verts, center, rotation)
    # Stretch for a round, chubby chibi silhouette from front and profile.
    verts = [(x * STRETCH_X, y * STRETCH_Y, z) for x, y, z in verts]
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new(name, mesh)
    collection.objects.link(obj)
    if auto_shade:
        symbols = ["b", "l", "d"]
        for symbol in symbols:
            mesh.materials.append(material_for(symbol))
        for poly in mesh.polygons:
            n = poly.normal
            if n.z > 0.38 and n.x < 0.15:
                poly.material_index = 1
            elif n.x > 0.60:
                poly.material_index = 2
            else:
                poly.material_index = 0
    else:
        mesh.materials.append(material_for(cls))
    return obj


def ellipsoid(collection, name, center, radii, cls="b", segments=12, rings=7, rotation=(0.0, 0.0, 0.0), auto_shade=False):
    return add_part(collection, name, uv_sphere(radii, segments, rings), center, rotation, cls, auto_shade)


def spike(collection, name, base, radius, height, rotation, cls="a", segments=10):
    return add_part(collection, name, cone(radius, height, segments), base, rotation, cls)


def face(collection, prefix, eye_x, eye_y, eye_z, eye_r, cheek_x, cheek_y, cheek_z, mouth_y, mouth_z, eye_spacing=1.0):
    for side, label in ((-1.0, "L"), (1.0, "R")):
        ellipsoid(
            collection,
            f"{prefix}_eye_{label}",
            (side * eye_x * eye_spacing, eye_y, eye_z),
            (eye_r[0] * 1.1, eye_r[1], eye_r[2] * 1.1),
            cls="e",
            segments=10,
            rings=6,
        )
        ellipsoid(
            collection,
            f"{prefix}_eye_hi_{label}",
            (side * (eye_x - 0.03) * eye_spacing, eye_y - 0.045, eye_z + 0.06),
            (eye_r[0] * 0.58, eye_r[1] * 0.55, eye_r[2] * 0.40),
            cls="w",
            segments=8,
            rings=5,
        )
        ellipsoid(
            collection,
            f"{prefix}_cheek_{label}",
            (side * cheek_x, cheek_y, cheek_z),
            (0.115, 0.06, 0.08),
            cls="c",
            segments=10,
            rings=5,
        )
    ellipsoid(
        collection,
        f"{prefix}_mouth",
        (0.0, mouth_y, mouth_z),
        (0.065, 0.045, 0.055),
        cls="m",
        segments=8,
        rings=5,
    )


def add_ear_pair(collection, prefix, base_x, base_y, base_z, radius, height, tilt, z_rot=0.0):
    for side, label in ((-1.0, "L"), (1.0, "R")):
        rotation = (0.0, side * tilt, z_rot)
        base = (side * base_x, base_y, base_z)
        spike(collection, f"{prefix}_ear_{label}", base, radius, height, rotation, cls="a")
        inner_base = (side * (base_x + 0.015), base_y - 0.05, base_z + 0.02)
        spike(
            collection,
            f"{prefix}_ear_inner_{label}",
            inner_base,
            radius * 0.52,
            height * 0.62,
            rotation,
            cls="h",
            segments=8,
        )


def build_egg(collection):
    ellipsoid(collection, "egg_body", (0.0, 0.0, 0.80), (0.58, 0.56, 0.78), segments=14, rings=9, auto_shade=True)
    ellipsoid(collection, "egg_belly", (0.0, -0.32, 0.68), (0.36, 0.28, 0.46), cls="l", segments=12, rings=7)
    spots = [
        ((-0.30, -0.42, 1.05), (0.15, 0.10, 0.17), "a"),
        ((0.28, -0.43, 1.13), (0.12, 0.09, 0.12), "h"),
        ((0.34, -0.39, 0.67), (0.14, 0.10, 0.15), "a"),
        ((-0.34, -0.38, 0.62), (0.11, 0.09, 0.12), "h"),
        ((0.02, -0.50, 1.30), (0.09, 0.07, 0.08), "a"),
        ((0.12, -0.46, 0.42), (0.10, 0.08, 0.08), "h"),
    ]
    for index, (center, radii, cls) in enumerate(spots):
        ellipsoid(collection, f"egg_spot_{index}", center, radii, cls=cls, segments=8, rings=5)


def add_style_ears(collection, prefix, p, lift, style):
    kind = style["ears"]
    if kind == "cone":
        scale = style.get("ear_scale", 1.0)
        add_ear_pair(
            collection, prefix, p["ear_x"], -0.02, p["ear_z"] + lift,
            p["ear_r"] * scale, p["ear_h"] * scale, p["ear_tilt"],
        )
    elif kind == "tall":
        scale = style.get("ear_scale", 1.0)
        add_ear_pair(
            collection, prefix, p["ear_x"] * 0.94, -0.02, p["ear_z"] + lift,
            p["ear_r"] * scale, p["ear_h"] * style.get("ear_h_mult", 1.2),
            p["ear_tilt"] * 0.72,
        )
    elif kind == "leaf":
        for side, label in ((-1.0, "L"), (1.0, "R")):
            rot = (0.0, side * (p["ear_tilt"] + 0.30), 0.0)
            ellipsoid(
                collection, f"{prefix}_ear_{label}",
                (side * p["ear_x"] * 0.92, -0.02, p["ear_z"] + lift + 0.15),
                (0.17, 0.11, p["ear_h"] * 0.66), cls="a", segments=10, rings=6, rotation=rot,
            )
            ellipsoid(
                collection, f"{prefix}_ear_inner_{label}",
                (side * p["ear_x"] * 0.86, -0.08, p["ear_z"] + lift + 0.14),
                (0.09, 0.06, p["ear_h"] * 0.42), cls="h", segments=8, rings=5, rotation=rot,
            )
    elif kind == "fin":
        for side, label in ((-1.0, "L"), (1.0, "R")):
            ellipsoid(
                collection, f"{prefix}_ear_{label}",
                (side * (p["head_r"][0] + 0.06), -0.02, p["head_z"] + lift + 0.13),
                (0.21, 0.13, 0.28), cls="a", segments=10, rings=6,
                rotation=(0.0, side * 0.62, 0.0),
            )
            ellipsoid(
                collection, f"{prefix}_ear_inner_{label}",
                (side * (p["head_r"][0] + 0.01), -0.08, p["head_z"] + lift + 0.11),
                (0.11, 0.07, 0.17), cls="h", segments=8, rings=5,
                rotation=(0.0, side * 0.62, 0.0),
            )


def add_style_head_extras(collection, prefix, p, lift, style):
    head_z = p["head_z"] + lift
    head_rx, head_ry, head_rz = p["head_r"]
    if style.get("forehead_tuft"):
        spike(
            collection, f"{prefix}_forehead_tuft",
            (0.0, -0.10, head_z + head_rz * 0.72), 0.14, 0.40,
            (0.26, 0.0, 0.0), cls="a",
        )
        spike(
            collection, f"{prefix}_forehead_tuft_inner",
            (0.0, -0.13, head_z + head_rz * 0.76), 0.075, 0.25,
            (0.26, 0.0, 0.0), cls="h", segments=8,
        )
    if style.get("cheek_fluff"):
        for side, label in ((-1.0, "L"), (1.0, "R")):
            ellipsoid(
                collection, f"{prefix}_cheek_fluff_{label}",
                (side * (head_rx + 0.05), -0.04, head_z - 0.03),
                (0.21, 0.15, 0.19), cls="a", segments=10, rings=6,
                rotation=(0.0, side * 0.35, 0.0),
            )
            ellipsoid(
                collection, f"{prefix}_cheek_fluff_hi_{label}",
                (side * (head_rx + 0.02), -0.11, head_z - 0.02),
                (0.10, 0.07, 0.10), cls="h", segments=8, rings=5,
            )
    if style.get("head_fin"):
        spike(
            collection, f"{prefix}_head_fin",
            (0.0, 0.02, head_z + head_rz * 0.78), 0.18, 0.40,
            (-0.22, 0.0, 0.0), cls="a",
        )
        spike(
            collection, f"{prefix}_head_fin_inner",
            (0.0, -0.02, head_z + head_rz * 0.80), 0.09, 0.25,
            (-0.22, 0.0, 0.0), cls="h", segments=8,
        )
    if style.get("head_leaf"):
        for side, label in ((-1.0, "L"), (1.0, "R")):
            ellipsoid(
                collection, f"{prefix}_sprout_leaf_{label}",
                (side * 0.17, -0.02, head_z + head_rz * 0.90),
                (0.12, 0.08, 0.23), cls="a", segments=8, rings=5,
                rotation=(0.0, side * 0.55, 0.0),
            )
            ellipsoid(
                collection, f"{prefix}_sprout_leaf_hi_{label}",
                (side * 0.15, -0.05, head_z + head_rz * 0.93),
                (0.065, 0.045, 0.15), cls="h", segments=8, rings=5,
                rotation=(0.0, side * 0.55, 0.0),
            )


def add_style_tail(collection, prefix, p, lift, pose, style):
    body_y = p["body_r"][1]
    tail_z = p["tail_z"] + lift
    sway = 0.0
    if pose == "step_a":
        sway = 0.07
    elif pose == "step_b":
        sway = -0.07
    kind = style["tail"]
    if kind == "puff":
        ellipsoid(
            collection, f"{prefix}_tail",
            (0.0, body_y + 0.12 + sway, tail_z), p["tail_r"],
            cls="a", segments=10, rings=6, rotation=(0.55, 0.0, 0.0),
        )
        ellipsoid(
            collection, f"{prefix}_tail_tip",
            (0.0, body_y + 0.26 + sway, tail_z + 0.12),
            (p["tail_r"][0] * 0.55, p["tail_r"][1] * 0.48, p["tail_r"][2] * 0.52),
            cls="h", segments=8, rings=5,
        )
    elif kind == "wisp":
        ellipsoid(
            collection, f"{prefix}_tail",
            (0.0, body_y + 0.14 + sway, tail_z + 0.04),
            (p["tail_r"][0] * 0.85, p["tail_r"][1] * 0.95, p["tail_r"][2] * 0.72),
            cls="a", segments=10, rings=6, rotation=(0.55, 0.0, 0.0),
        )
        ellipsoid(
            collection, f"{prefix}_tail_tip",
            (0.0, body_y + 0.28 + sway, tail_z + 0.15),
            (p["tail_r"][0] * 0.48, p["tail_r"][1] * 0.46, p["tail_r"][2] * 0.44),
            cls="h", segments=8, rings=5,
        )
    elif kind == "flame":
        ellipsoid(
            collection, f"{prefix}_tail",
            (0.0, body_y + 0.16 + sway, tail_z + 0.12),
            (0.23, 0.25, 0.30), cls="a", segments=10, rings=6,
            rotation=(-0.50, 0.0, 0.0),
        )
        spike(
            collection, f"{prefix}_flame_tail",
            (0.0, body_y + 0.27 + sway, tail_z + 0.22), 0.21, 0.56,
            (-0.62, 0.0, 0.0), cls="a",
        )
        spike(
            collection, f"{prefix}_flame_tail_inner",
            (0.0, body_y + 0.18 + sway, tail_z + 0.25), 0.11, 0.36,
            (-0.62, 0.0, 0.0), cls="h", segments=8,
        )
    elif kind == "fin":
        ellipsoid(
            collection, f"{prefix}_tail",
            (0.0, body_y + 0.14 + sway, tail_z + 0.06),
            (0.16, 0.24, 0.22), cls="a", segments=10, rings=6,
            rotation=(-0.45, 0.0, 0.0),
        )
        spike(
            collection, f"{prefix}_fin_tail",
            (0.0, body_y + 0.20 + sway, tail_z + 0.10), 0.19, 0.42,
            (-0.80, 0.0, 0.0), cls="h",
        )
    elif kind == "leaf":
        for label, dy, dz, rz, cls in (
            ("A", 0.15, 0.16, -0.72, "a"),
            ("B", 0.24, 0.24, -0.38, "h"),
        ):
            ellipsoid(
                collection, f"{prefix}_leaf_tail_{label}",
                (0.0, body_y + dy + sway, tail_z + dz),
                (0.12, 0.28, 0.13), cls=cls, segments=10, rings=6,
                rotation=(rz, 0.0, 0.0),
            )


def add_float_wisp(collection, prefix, p, lift, pose):
    body_z = p["body_z"] + lift
    body_rz = p["body_r"][2]
    base_z = body_z - body_rz * 0.42
    height = max(0.26, base_z - 0.02)
    sway = 0.05 if pose == "step_a" else (-0.05 if pose == "step_b" else 0.0)
    spike(
        collection, f"{prefix}_wisp",
        (0.0, 0.05 + sway, base_z), 0.26, height,
        (math.pi, 0.0, 0.0), cls="a",
    )
    spike(
        collection, f"{prefix}_wisp_inner",
        (0.0, -0.02 + sway * 0.5, base_z - 0.01), 0.14, height * 0.72,
        (math.pi, 0.0, 0.0), cls="h", segments=8,
    )


def build_creature(collection, prefix, p, pose="idle", family="classic"):
    style = STYLES[family]
    # Side-profile walk poses: one foot reaches forward while the other trails
    # back; the arms swing in opposition so the stride reads clearly.
    match pose:
        case "step_a":
            near_foot_dy, far_foot_dy = -0.22, 0.14
            near_arm_dy, far_arm_dy = 0.12, -0.12
        case "step_b":
            near_foot_dy, far_foot_dy = 0.14, -0.22
            near_arm_dy, far_arm_dy = -0.12, 0.12
        case _:
            near_foot_dy = far_foot_dy = 0.0
            near_arm_dy = far_arm_dy = 0.0

    lift = LEG_LIFT
    # Feet planted on the ground; in side walk frames the near and far paws
    # use different palette classes so the alternating stride reads clearly.
    if not style["floats"]:
        for side, label in ((-1.0, "L"), (1.0, "R")):
            foot_dy = near_foot_dy if side < 0.0 else far_foot_dy
            foot_cls = "d"
            foot_size = 1.0
            if pose != "idle":
                if side > 0.0:
                    foot_cls = "l"
                    foot_size = 0.92
                else:
                    foot_size = 1.08
            ellipsoid(
                collection,
                f"{prefix}_foot_{label}",
                (side * p["foot_x"], -0.06 + foot_dy, p["foot_z"] + 0.02),
                (p["foot_rx"] * foot_size, 0.20, 0.18),
                cls=foot_cls,
                segments=10,
                rings=6,
            )
    # Body and belly.
    ellipsoid(collection, f"{prefix}_body", (0.0, 0.02, p["body_z"] + lift), p["body_r"], segments=14, rings=9, auto_shade=True)
    ellipsoid(
        collection,
        f"{prefix}_belly",
        (0.0, -p["body_r"][1] * 0.62, p["body_z"] + lift - p["belly_drop"]),
        (p["belly_rx"], 0.20, p["body_r"][2] * 0.70),
        cls="p",
        segments=12,
        rings=7,
    )
    # Arms.
    for side, label in ((-1.0, "L"), (1.0, "R")):
        arm_dy = near_arm_dy if side < 0.0 else far_arm_dy
        ellipsoid(
            collection,
            f"{prefix}_arm_{label}",
            (side * p["arm_x"], -0.06 + arm_dy, p["arm_z"] + lift),
            p["arm_r"],
            segments=10,
            rings=6,
            rotation=(0.0, side * 0.25, 0.0),
            auto_shade=True,
        )
    add_style_tail(collection, prefix, p, lift, pose, style)
    if style["floats"]:
        add_float_wisp(collection, prefix, p, lift, pose)
    # Head overlapping the body.
    ellipsoid(collection, f"{prefix}_head", (0.0, -0.02, p["head_z"] + lift), p["head_r"], segments=14, rings=9, auto_shade=True)
    add_style_head_extras(collection, prefix, p, lift, style)
    add_style_ears(collection, prefix, p, lift, style)
    mouth_y = -p["head_r"][1] * 1.04
    mouth_z = p["mouth_z"] + lift
    if style.get("muzzle"):
        ellipsoid(
            collection, f"{prefix}_muzzle",
            (0.0, -p["head_r"][1] * 0.96 - 0.02, p["head_z"] + lift - 0.10),
            (0.24, 0.18, 0.16), cls="p", segments=10, rings=6,
        )
        mouth_y = -p["head_r"][1] * 0.96 - 0.22
        mouth_z = p["head_z"] + lift - 0.12
    face(
        collection,
        prefix,
        p["eye_x"],
        p["head_r"][1] * -0.98 - 0.015,
        p["eye_z"] + lift,
        (p["eye_rx"], 0.065, p["eye_rz"]),
        p["cheek_x"],
        -p["head_r"][1] * 0.84,
        p["cheek_z"] + lift,
        mouth_y,
        mouth_z,
    )

PARAMS = {
    "Baby": {
        "foot_x": 0.24, "foot_z": 0.12, "foot_rx": 0.21,
        "body_z": 0.46, "body_r": (0.45, 0.38, 0.42), "belly_rx": 0.30, "belly_drop": 0.02,
        "arm_x": 0.43, "arm_z": 0.56, "arm_r": (0.15, 0.16, 0.25),
        "tail_z": 0.40, "tail_r": (0.19, 0.22, 0.21),
        "head_z": 0.92, "head_r": (0.52, 0.45, 0.44),
        "ear_x": 0.35, "ear_z": 1.22, "ear_r": 0.14, "ear_h": 0.34, "ear_tilt": 0.32,
        "eye_x": 0.21, "eye_z": 0.95, "eye_rx": 0.095, "eye_rz": 0.15,
        "cheek_x": 0.38, "cheek_z": 0.80, "mouth_z": 0.79,
    },
    "Child": {
        "foot_x": 0.26, "foot_z": 0.12, "foot_rx": 0.22,
        "body_z": 0.56, "body_r": (0.44, 0.38, 0.48), "belly_rx": 0.29, "belly_drop": 0.04,
        "arm_x": 0.43, "arm_z": 0.66, "arm_r": (0.14, 0.15, 0.24),
        "tail_z": 0.46, "tail_r": (0.19, 0.22, 0.21),
        "head_z": 1.10, "head_r": (0.50, 0.43, 0.42),
        "ear_x": 0.35, "ear_z": 1.40, "ear_r": 0.15, "ear_h": 0.46, "ear_tilt": 0.30,
        "eye_x": 0.20, "eye_z": 1.13, "eye_rx": 0.090, "eye_rz": 0.14,
        "cheek_x": 0.37, "cheek_z": 0.97, "mouth_z": 0.96,
    },
    "Teen": {
        "foot_x": 0.27, "foot_z": 0.12, "foot_rx": 0.23,
        "body_z": 0.62, "body_r": (0.44, 0.38, 0.53), "belly_rx": 0.29, "belly_drop": 0.05,
        "arm_x": 0.44, "arm_z": 0.74, "arm_r": (0.14, 0.15, 0.25),
        "tail_z": 0.52, "tail_r": (0.20, 0.23, 0.22),
        "head_z": 1.22, "head_r": (0.50, 0.43, 0.42),
        "ear_x": 0.36, "ear_z": 1.52, "ear_r": 0.15, "ear_h": 0.56, "ear_tilt": 0.28,
        "eye_x": 0.20, "eye_z": 1.25, "eye_rx": 0.090, "eye_rz": 0.14,
        "cheek_x": 0.37, "cheek_z": 1.09, "mouth_z": 1.08,
    },
    "Adult": {
        "foot_x": 0.28, "foot_z": 0.12, "foot_rx": 0.24,
        "body_z": 0.66, "body_r": (0.45, 0.39, 0.56), "belly_rx": 0.30, "belly_drop": 0.06,
        "arm_x": 0.46, "arm_z": 0.78, "arm_r": (0.15, 0.16, 0.26),
        "tail_z": 0.55, "tail_r": (0.21, 0.24, 0.23),
        "head_z": 1.30, "head_r": (0.52, 0.44, 0.43),
        "ear_x": 0.37, "ear_z": 1.62, "ear_r": 0.16, "ear_h": 0.60, "ear_tilt": 0.27,
        "eye_x": 0.21, "eye_z": 1.33, "eye_rx": 0.095, "eye_rz": 0.145,
        "cheek_x": 0.38, "cheek_z": 1.16, "mouth_z": 1.15,
    },
}


def add_crown(collection, species, head_z, head_r):
    top = head_z + head_r[2] - 0.04
    if species == "Spark":
        # Flame crest: a central spire plus front/back and side tongues.
        spike(collection, "crown_spark_mid", (0.0, 0.0, top), 0.21, 0.54, (0.0, 0.0, 0.0), cls="a")
        spike(collection, "crown_spark_tip", (0.0, 0.0, top + 0.36), 0.10, 0.30, (0.0, 0.0, 0.0), cls="h", segments=8)
        for side, label in ((-1.0, "L"), (1.0, "R")):
            spike(
                collection,
                f"crown_spark_side_{label}",
                (side * 0.30, 0.0, top - 0.06),
                0.15,
                0.40,
                (0.0, side * 0.48, 0.0),
                cls="a",
            )
        for side, label in ((-1.0, "Front"), (1.0, "Back")):
            spike(
                collection,
                f"crown_spark_flame_{label}",
                (0.0, side * 0.24, top - 0.04),
                0.14,
                0.38,
                (-side * 0.42, 0.0, 0.0),
                cls="a",
            )
    elif species == "Dewdrop":
        # Sprout: central droplet with leaves spreading in both axes.
        ellipsoid(collection, "crown_dew_stem", (0.0, 0.0, top + 0.12), (0.07, 0.07, 0.20), cls="a", segments=8, rings=5)
        ellipsoid(collection, "crown_dew_drop", (0.0, 0.0, top + 0.36), (0.18, 0.16, 0.24), cls="h", segments=10, rings=7)
        for side, label in ((-1.0, "L"), (1.0, "R")):
            ellipsoid(
                collection,
                f"crown_dew_leaf_{label}",
                (side * 0.28, 0.0, top + 0.22),
                (0.24, 0.11, 0.11),
                cls="a",
                segments=10,
                rings=5,
                rotation=(0.0, side * 0.55, 0.0),
            )
        for side, label in ((-1.0, "Front"), (1.0, "Back")):
            ellipsoid(
                collection,
                f"crown_dew_leaf_{label}",
                (0.0, side * 0.28, top + 0.22),
                (0.11, 0.24, 0.11),
                cls="a",
                segments=10,
                rings=5,
                rotation=(side * 0.55, 0.0, 0.0),
            )
    else:
        # Three chunky pebble crests arranged so front and profile both show three.
        bumps = [
            (0.0, 0.0, 0.44, "h", "mid"),
            (-0.24, -0.18, 0.30, "a", "Front"),
            (0.24, 0.18, 0.30, "a", "Back"),
        ]
        for x, y, h, cls, label in bumps:
            ellipsoid(
                collection,
                f"crown_pebble_{label}",
                (x, y, top + h * 0.45),
                (0.19, 0.17, h * 0.62),
                cls=cls,
                segments=8,
                rings=6,
            )


def build_models():
    clear_scene()
    variants = {}
    offsets = {}
    global STRETCH_X, STRETCH_Y

    def new_collection(name, hidden=False, offset=(0.0, 0.0, 0.0)):
        collection = bpy.data.collections.new(f"Model_{name}")
        collection.hide_viewport = hidden
        collection.hide_render = hidden
        bpy.context.scene.collection.children.link(collection)
        offsets[collection.name] = offset
        return collection

    def place(collection, offset):
        for obj in collection.objects:
            obj.location = offset

    def add_creature(family, variant, base_name, prefix, params, x_key, y_key, offset):
        global STRETCH_X, STRETCH_Y
        STRETCH_X = X_SCALE[x_key]
        STRETCH_Y = Y_SCALE[y_key]
        use_prefix = f"{family}_{prefix}" if family != "classic" else prefix
        collection_name = f"{family}_{variant}" if family != "classic" else variant
        base = new_collection(collection_name, offset=offset)
        build_creature(base, use_prefix, params, "idle", family)
        step_a = new_collection(f"{collection_name}_StepA", hidden=True, offset=offset)
        build_creature(step_a, f"{use_prefix}_step_a", params, "step_a", family)
        step_b = new_collection(f"{collection_name}_StepB", hidden=True, offset=offset)
        build_creature(step_b, f"{use_prefix}_step_b", params, "step_b", family)
        for collection in (base, step_a, step_b):
            place(collection, offset)
        return {"base": base, "step_a": step_a, "step_b": step_b}

    variant_order = ("Baby", "Child", "Teen", "AdultSpark", "AdultDewdrop", "AdultPebble")

    # Classic egg is shared by every sprite set (each family tints it with its
    # own egg palette).
    STRETCH_X = X_SCALE["Egg"]
    STRETCH_Y = Y_SCALE["Egg"]
    egg = new_collection("classic_Egg")
    build_egg(egg)
    variants["classic"] = {"Egg": {"base": egg}}

    for family_index, family in enumerate(FAMILIES):
        if family not in variants:
            variants[family] = {}
        for variant_index, variant in enumerate(variant_order):
            offset = (family_index * 3.4, variant_index * 3.4, 0.0)
            if variant.startswith("Adult"):
                species = variant[len("Adult"):]
                params = PARAMS["Adult"]
                x_key = y_key = "Adult"
                prefix = f"adult_{species.lower()}"
            else:
                params = PARAMS[variant]
                x_key = y_key = variant
                prefix = variant.lower()
            entry = add_creature(
                family, variant, variant, prefix, params, x_key, y_key, offset
            )
            variants[family][variant] = entry
            if variant.startswith("Adult"):
                species = variant[len("Adult"):]
                for collection in (entry["base"], entry["step_a"], entry["step_b"]):
                    add_crown(
                        collection,
                        species,
                        PARAMS["Adult"]["head_z"] + LEG_LIFT,
                        PARAMS["Adult"]["head_r"],
                    )
                    place(collection, offset)

    return variants, offsets


def collection_triangles(collection):
    world_tris = []
    for obj in collection.objects:
        if obj.type != "MESH":
            continue
        mesh = obj.data
        mesh.calc_loop_triangles()
        names = []
        for slot in obj.material_slots:
            mat_name = slot.material.name if slot.material else "cls_b"
            names.append(mat_name.split("_", 1)[1])
        for loop_tri in mesh.loop_triangles:
            poly = mesh.polygons[loop_tri.polygon_index]
            cls = names[poly.material_index]
            coords = []
            for vertex_index in loop_tri.vertices:
                co = mesh.vertices[vertex_index].co
                # Object transforms only carry the viewport grid offset; mesh
                # vertices are already baked in model space.
                coords.append((co.x, co.z, -co.y))
            world_tris.append((cls, coords))
    return world_tris


def export_tmesh(variants):
    os.makedirs(MODEL_DIR, exist_ok=True)
    bpy.context.view_layer.update()
    lines = [
        "# Termagotchi deterministic mesh export (Blender -> Termforge)",
        "grid 21 20 3",
        "bg 255 0 255",
    ]
    for symbol, (r, g, b) in PROTOTYPES:
        lines.append(f"class {symbol} {r} {g} {b}")

    total_tris = 0
    view_count = 0
    sprite_count = 0
    for family in FAMILIES:
        scale = FAMILY_FRAME[family]
        for variant, collections in variants[family].items():
            if family != "classic" and variant == "Egg":
                continue
            target_y, frame_height = FRAMING[variant]
            frame_height *= scale
            target_y *= scale
            base_tris = collection_triangles(collections["base"])
            base = variant.lower()
            if base.startswith("adult"):
                base = "adult_" + base[len("adult"):]
            if family != "classic":
                base = f"{family}_{base}"
            if variant == "Egg":
                sprites = [(base, "front", base_tris)]
            else:
                step_a = collection_triangles(collections["step_a"])
                step_b = collection_triangles(collections["step_b"])
                sprites = [
                    (base, "front", base_tris),
                    (f"{base}_side_a", "side", step_a),
                    (f"{base}_side_b", "side", step_b),
                ]
            for name, view, tris in sprites:
                total_tris += len(tris)
                view_count += 1
                sprite_count += 1
                lines.append(f"sprite {name} {view} {target_y:.3f} {frame_height:.3f}")
                for cls, coords in tris:
                    flat = " ".join(f"{value:.4f}" for point in coords for value in point)
                    lines.append(f"tri {cls} {flat}")
                lines.append("endsprite")

    with open(TMESH_PATH, "w", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")
    bpy.ops.wm.save_as_mainfile(filepath=BLEND_PATH)
    backup = BLEND_PATH + "1"
    if os.path.exists(backup):
        os.remove(backup)
    return {
        "families": list(FAMILIES),
        "sprites": sprite_count,
        "triangles_per_view": total_tris // max(view_count, 1),
        "tmesh": TMESH_PATH,
        "blend": BLEND_PATH,
    }


VARIANTS, OFFSETS = build_models()
result = export_tmesh(VARIANTS)
