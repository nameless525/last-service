"""Bake Rin's winged railway rescue pins with Blender.

blender -b --factory-startup -P tools/hero_pin.py

Local drawing coordinates are millimetres, enamel faces the local +Z axis.
Only a temporary mesh is required, the active scene and selection stay intact.
"""
import bpy
import bmesh
import struct
from math import cos, sin, tau
from pathlib import Path

root = Path(__file__).resolve().parents[1]
file = root / "assets" / "hero_pin.bin"
# sRGB, local fill light. Bronze, ivory, gold and red enamel over blued steel.
inks = [(0x151626, 0), (0xffb64b, 92), (0xffeca8, 150), (0x761332, 35),
        (0xfd2144, 119), (0xfff8ed, 201), (0x3a4158, 22)]
bm = bmesh.new()


def plate(loop, height, thickness, mat, bevel=0):
    """Extrude and roll the rim of an individual stamping."""
    cap = [bm.verts.new((x, y, height)) for x, y in loop]
    base = [bm.verts.new((x, y, height - thickness)) for x, y in loop]
    faces = [bm.faces.new(cap), bm.faces.new(base[::-1])]
    for i in range(len(cap)):
        faces.append(bm.faces.new([base[i-1], base[i], cap[i], cap[i-1]]))
    for f in faces:
        f.material_index = mat
    if bevel:
        bm.normal_update()
        bmesh.ops.bevel(bm, geom=[*cap, *faces[0].edges], offset=bevel,
                        segments=1, clamp_overlap=True, affect='EDGES')


def disc(x, y, r, h, t, mat, n=24, bevel=0):
    plate([(x + r*cos(i*tau/n), y + r*sin(i*tau/n)) for i in range(n)],
          h, t, mat, bevel)


def stamp():
    for side in (-1, 1):
        y = 8 * side
        plate([(-43, y-4), (42, y-4), (45, y-1), (45, y+1),
               (42, y+4), (-43, y+4), (-46, y+1), (-46, y-1)], 3, 7, 0, 1)
        plate([(-41, y-1), (41, y-1), (41, y+1), (-41, y+1)], 3.3, .5, 6)
        disc(-41, y, 1.9, 4.1, 1, 1, 8, .4)
        disc(41, y, 1.9, 4.1, 1, 1, 8, .4)
        # Stepped wing feathers match the embroidered jacket badge.
        for j in range(3):
            x, y = 26 + 6*j, -10 + 7*j
            poly = [(11, y), (x-4, y), (x, y+6), (11, y+5)]
            if side < 0:
                poly = [(-a,b) for a,b in poly[::-1]]
            plate(poly, 5, 2, 1, .57)
            plate([(a, b*.64 + (y+2.7)*.36) for a,b in poly], 5.2, .3, 2)
    disc(0, 0, 17, 5.4, 7, 0, bevel=1.3)
    disc(0, 0, 15.6, 6.5, 1.3, 1, bevel=.8)
    disc(0, 0, 13.7, 7, .8, 2)
    disc(0, 0, 12.7, 7.3, .5, 3)
    disc(0, 0, 11.7, 7.6, .47, 4)
    for j in range(4):
        a = j*tau/4
        plate([(u*cos(a)-v*sin(a), u*sin(a)+v*cos(a))
               for u,v in [(14,0),(17,-2),(21,0),(17,2)]], 7.2, 3, 2, .45)
    plate([(-3,-9),(3,-9),(3,-3),(9,-3),(9,3),(3,3),(3,9),
           (-3,9),(-3,3),(-9,3),(-9,-3),(-3,-3)], 8.6, 1.2, 5, .43)


mesh = bpy.data.meshes.new("Last Service • Rin • railway rescue insignia")
try:
    stamp()
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bm.to_mesh(mesh)
    mesh.update()
    mesh.calc_loop_triangles()
    blob = bytearray()
    for tri in mesh.loop_triangles:
        rgb, light = inks[tri.material_index]
        for idx in tri.vertices:
            pos = [round(c*100) for c in mesh.vertices[idx].co]
            n = [round(c*127) for c in tri.normal]
            blob.extend(struct.pack('<3h3b3sB', *pos, *n, rgb.to_bytes(3, 'big'), light))
    file.write_bytes(blob)
    result = {"file": str(file), "triangles": len(mesh.loop_triangles),
              "vertices": len(mesh.vertices), "bytes": len(blob)}
finally:
    bm.free()
    bpy.data.meshes.remove(mesh)
