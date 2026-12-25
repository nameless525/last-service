"""Blender -b --factory-startup -P tools/hart_mask.py
Bake two resolutions of the Hart's porcelain death mask. The coordinates below
are in millimetres in the game's frame. No scene objects or selection required.
"""
import bpy
import struct
from math import sin, cos, exp, pi
from pathlib import Path

# Height, half-width, front, temple, bridge relief and cheekbone.
profile = [
    (-214,  4,  92,  91, 0,   0),
    (-205, 44, 135,  76, 0,   0),
    (-184, 68, 151,  48, 0,   0),
    (-158, 84, 148,  17, 0,  -4),
    (-130,102, 143,   0, 0,  -8),
    (-100,117, 146, -10, 0, -10),
    ( -68,128, 149, -19, 3, -10),
    ( -44,136, 151, -22,13,   0),
    ( -33,141, 153, -20,40,   6),
    ( -22,144, 153, -18,54,  13),
    (  -8,147, 153, -16,42,  17),
    (   6,147, 152, -13,35,  16),
    (  24,145, 150, -12,29,   0),
    (  45,143, 149, -15,24, -12),
    (  63,142, 150, -19,18,  -8),
    (  80,144, 155, -17, 9,   8),
    (  98,147, 160, -20, 2,  13),
    ( 120,146, 158, -26, 0,   8),
    ( 153,133, 144, -31, 0,   4),
    ( 184,111, 115, -37, 0,   2),
    ( 203, 86,  88, -46, 0,   0),
    ( 214, 41,  47, -53, 0,   0),
    ( 217,  6, -16, -46, 0,   0)]
out = bytearray()
for n in (36, 14):
    points, faces, paint = [], [], []
    for j, (y, width, front, temple, bridge, bone) in enumerate(profile):
        if n == 14 and j % 2:
            continue
        start = len(points)
        for k in range(n+1):
            u = 2*k/n - 1
            a = u*(1.24+0.33*u*u)
            x = width*sin(a)
            f = abs(x)
            gaussian = lambda x, w: exp(-(x/w)**2)
            wing = gaussian(f-22,10)*gaussian(y+30,11)
            orbit = gaussian(f-68,44)*gaussian(y-47,32)
            z = temple + (front-temple)*cos(a)**0.65
            z += bridge*gaussian(f,19) + bone*gaussian(f-85,39) + 21*wing - 17*orbit
            shade = 1 - .6*orbit - .29*abs(u)**4 - .22*gaussian(f-93,23)*gaussian(y+56,43)
            shade -= .37*gaussian(y+39,8)*gaussian(f-17,18)
            points.append((x/1000,z/1000,y/1000))
            paint.append([round(t*shade) for t in (228,212,202)])
            if start and k:
                i = start+k
                faces.append((i-n-2,i-1,i,i-n-1))
    mesh = bpy.data.meshes.new("Hart • grin")
    try:
        mesh.from_pydata(points, [], faces)
        mesh.update()
        assert not mesh.validate()
        mesh.calc_loop_triangles()
        out.extend(struct.pack('<HH', len(points),len(mesh.loop_triangles)))
        for pt, color in zip(mesh.vertices, paint):
            x,z,y = pt.co
            a,c,b = pt.normal
            assert pt.normal.length > .99
            out.extend(struct.pack('<3h3b3B', *[round(t*30000) for t in (x,y,-z)],
                                   *[round(t*127) for t in (a,b,-c)],*color))
        for tri in mesh.loop_triangles:
            out.extend(struct.pack('<3H',*tri.vertices))
    finally:
        bpy.data.meshes.remove(mesh)
result = {'bytes': (Path(__file__).resolve().parents[1]/'assets/hart.bin').write_bytes(out)}
