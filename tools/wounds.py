"""Bake the close-up infected details with Blender 5.2.

blender -b --factory-startup -P tools/wounds.py

Model in hundredths of the distance between the attachment points.
X follows the cut, Y crosses it and positive Z rises off the surface.
The four material slots are recess, root, body and edge. The game supplies
the actual materials. All geometry is built in standalone Blender BMeshes.
"""
import bmesh
from math import sin, cos, tau
from mathutils import Vector
from pathlib import Path
from struct import pack


def sheet(bm, rows, slots):
    prev = None
    for row in rows:
        run = [bm.verts.new(p) for p in row]
        if prev:
            for i, mat in enumerate(slots):
                face = bm.faces.new((prev[i], run[i], run[i+1], prev[i+1]))
                face.material_index = mat
        prev = run


def tube(bm, path, sides, slot, edge):
    """Transport the cross-section along a bent staple, tendon or tusk."""
    ref = Vector((0, 1, 0))
    prev = None
    for i, (x, y, z, r) in enumerate(path):
        p = Vector((x, y, z))
        d = Vector(path[min(len(path)-1, i+1)][:3]) - Vector(path[max(0, i-1)][:3])
        w = d.cross(ref).normalized()
        ref = w.cross(d).normalized()
        run = []
        for j in range(sides):
            a = tau * j / sides
            run.append(bm.verts.new(p + r * (cos(a)*ref + sin(a)*w)))
        if prev:
            for j in range(sides):
                face = bm.faces.new((prev[j-1], prev[j], run[j], run[j-1]))
                face.material_index = edge if j == 1 else slot
        else:
            bm.faces.new(run[::-1]).material_index = slot
        prev = run
    bm.faces.new(prev).material_index = edge


def rent(bm):
    # Raised lips, ridged tissue and open center. One margin peels back.
    rows = []
    for x, y, w, h in [(0, 0, 1, 1), (18, -4, 6, 4), (34, 2, 10, 8),
                       (51, -3, 6, 6), (64, 3, 9, 11), (79, 6, 4, 5),
                       (99, 0, 1, 1)]:
        rows.append([(x, y-w*1.5, -7), (x-1, y-w, h),
                     (x, y-w*.58, 3), (x, y+w*.54, 3),
                     (x+2, y+w, h*.7), (x, y+w*2, -10)])
    sheet(bm, rows, (1, 2, 0, 3, 1))


def staples(bm):
    sheet(bm, [[(x, y-w, 0), (x, y, 4), (x, y+w, 0)]
               for x, y, w in [(0, 0, 1), (19, -4, 6), (42, 2, 4),
                               (60, -2, 7), (75, 4, 4), (100, 0, 1)]], (0, 1))
    for x, slant, rise in [(21, 3, 8), (47, -2, 11), (72, 4, 9)]:
        tube(bm, [(x-slant, -13, -7, 2), (x, -11, rise, 2.1),
                  (x+slant, 11, rise-1, 2.1), (x+slant+1, 13, -6, 1.6)], 4, 2, 3)


def flake(bm):
    # Cracked glaze, exposed broken edge and a sunken backing.
    for x, y, size, ang in [(40, 3, 1, .05), (75, -7, .62, -.36), (62, 16, .4, .84)]:
        def pt(u, v, h):
            return (x+size*(u*cos(ang)-v*sin(ang)), y+size*(u*sin(ang)+v*cos(ang)), h*size)
        loop = [(-39, -4), (-18, -16), (3, -12), (19, -20), (6, 0), (17, 14), (-12, 11)]
        rows = []
        for u, v in loop:
            rows.append([pt(u, v, -11), pt(u, v, 5+u*.15),
                         pt(u*.83, v*.78, 7+u*.21)])
        sheet(bm, rows+[rows[0]], (0, 3))
        top = [bm.verts.new(row[-1]) for row in rows]
        bm.faces.new(top).material_index = 2
        center = bm.verts.new(pt(-2, 1, 8))
        for i in range(2, 6, 2):
            bm.faces.new((top[i-1], center, top[i])).material_index = 1


def horn(bm):
    tube(bm, [(-3, 0, -9, 13), (19, -3, 4, 17), (28, -3, 16, 13),
              (63, 7, 24, 7), (91, 10, 16, 3), (100, 5, 12, .7)], 6, 2, 3)
    tube(bm, [(28, -8, -3, 9), (39, -13, 8, 8), (73, -22, 11, .8)], 5, 1, 2)
    tube(bm, [(4, 0, -6, 17), (10, -2, 1, 18), (14, -2, 3, 17)], 6, 0, 1)


def vein(bm):
    for bend, sign in [(15, 1), (47, -1), (69, 1)]:
        tube(bm, [(bend, 0, 2, 2.7), (bend+12, sign*9, 4, 2),
                  (bend+15, sign*19, 3, 1.3), (bend+28, sign*25, 0, .4)], 3, 1, 2)
    tube(bm, [(1, 0, -3, 4), (15, 0, 2, 4), (35, 5, 3, 3),
              (47, 0, 2, 3), (69, 0, 3, 2.5), (85, -6, 2, 2),
              (100, 0, -2, .5)], 4, 0, 3)


def fringe(bm):
    for y, width, length in [(-20, 5, 73), (-8, 8, 93), (5, 6, 100), (14, 3, 54)]:
        rows = []
        for x, h, w in [(0, -9, width), (21, 7, width), (.74*length, 10, .7*width),
                        (length, 16+y*.4, .4)]:
            mid = y + sin(.16*y + .034*x)*6
            rows.append([(x, mid-w, h), (x-2, mid, h+3), (x, mid+w, h-1)])
        sheet(bm, rows, (1, 2 if y < 10 else 3))


def rivet(bm):
    # Countersunk ring with a broken slot through the head.
    rows = []
    for i in range(9):
        a = tau * i / 8
        rows.append([(50+cos(a)*r, sin(a)*r, h)
                     for r,h in [(49,-17),(45,3),(38,8),(26,7),(24,2),(17,11)]])
    sheet(bm, rows, (0, 1, 3, 0, 2))
    bm.faces.new([bm.verts.new(row[-1]) for row in rows[:-1]]).material_index = 1
    sheet(bm, [[(x, y-3, 12), (x, y+3, 12)] for x,y in [(32,-7),(51,-1),(70,8)]], (0,))


def blister(bm):
    for x,y,r in [(14,-4,15), (41,8,21), (77,6,16), (63,-13,11), (93,-6,7)]:
        new = bmesh.ops.create_icosphere(bm, subdivisions=1, radius=r)['verts']
        for vertex in new:
            vertex.co.z *= 1.18
            vertex.co += Vector((x,y,-1))
        for vertex in new:
            for face in vertex.link_faces:
                h = face.calc_center_median().z / r
                face.material_index = 0 if h < 0 else 1 if h < .4 else 2 if h < .8 else 3


def bake(output):
    data = bytearray()
    counts = {}
    for part in (rent, staples, flake, horn, vein, fringe, rivet, blister):
        bm = bmesh.new()
        try:
            part(bm)
            bmesh.ops.remove_doubles(bm, verts=list(bm.verts), dist=.001)
            bmesh.ops.triangulate(bm, faces=list(bm.faces), quad_method='BEAUTY')
            bm.verts.index_update()
            assert len(bm.verts) <= 96 and len(bm.faces) <= 160
            data.extend(pack('BB', len(bm.verts), len(bm.faces)))
            for v in bm.verts:
                data.extend(pack('<hhh', *(round(t*100) for t in v.co)))
            for f in bm.faces:
                assert f.calc_area() > 0.0001
                data.extend(pack('BBBB', *(v.index for v in f.verts), f.material_index))
            counts[part.__name__] = (len(bm.verts),len(bm.faces))
        finally:
            bm.free()
    output.write_bytes(data)
    return counts


if __name__ == "__main__":
    result = bake(Path(__file__).resolve().parents[1] / 'assets/wounds.bin')
