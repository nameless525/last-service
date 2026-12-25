"""Blender export for the two faces of the Choir. Run with blender -b -P tools/choir.py."""
from pathlib import Path
from math import sin, cos, pi, exp
import bpy, struct

archive = bytearray()
# height, half width, facial plane, occiput, nose, mouth aperture
skull = [(136,7,4,22,0,0),(126,55,55,69,0,0),(94,89,91,103,0,0),
         (62,100,105,117,0,0),(44,101,108,119,4,0),(31,100,105,118,7,0),
         (16,99,102,115,12,0),(3,98,105,112,18,0),(-10,96,107,104,27,0),
         (-20,94,105,97,31,0),(-26,92,105,85,13,0),(-33,90,104,81,0,0)]
still = [(-45,87,105,69,2,0),(-57,84,110,60,0,0),(-62,80,107,50,0,0),
         (-67,76,110,40,0,0),(-83,69,102,23,0,0),(-102,51,105,-8,0,0),
         (-120,29,94,-39,0,0),(-124,9,80,-60,0,0)]
open_jaw = [(-41,89,110,73,0,6),(-49,87,113,66,0,26),(-66,84,111,55,0,44),
            (-91,80,106,35,0,51),(-134,73,99,7,0,50),(-181,64,90,-12,0,42),
            (-219,52,84,-26,0,32),(-241,41,81,-40,0,19),(-248,32,79,-48,0,3),
            (-254,24,74,-50,0,0),(-258,8,68,-54,0,0)]


def bake(screaming, reduced):
    pts, paint, faces = [], [], []
    rows = skull + (open_jaw if screaming else still)
    if reduced:
        rows = rows[::2] + ([rows[-1]] if len(rows)%2 == 0 else [])
    half = 4 if reduced else 8
    n = half*3
    for j,(y,w,f,b,nose,gap) in enumerate(rows):
        for i in range(-half,2*half):
            y_corner = 0
            k = abs(i)/half
            if k <= 1:
                u = k if not gap else (k*2*gap/w if k <= .5 else gap/w+(2*k-1)*(1-gap/w))
                x = w*u
                z = f - (f+b)*.5*u**3 + nose*exp(-(x/13)**2)
                orbit = exp(-((x-43)/31)**2 - ((y-17)/22)**2)
                z -= 11*orbit
                shade = 1-.68*orbit-.16*u**4-.12*exp(-((x-59)/14)**2-((y+42)/59)**2)
                rgb = tuple(round(col*shade) for col in (222,215,207))
                if gap:
                    if k <= .5:
                        z += 7-min(47, (gap+3)*1.9)*(1-(2*k)**5)
                        rgb = (94,52,66) if k == .5 else ((38,16,31) if k >= .375 else (6,4,14))
                    elif k <= .625:
                        rgb = (163,124,121)
                elif not screaming and -70<=y<=-54 and x<34:
                    rgb = (74,35,58) if y == -62 else (162,100,111)
                if not screaming and -70 <= y <= -54:
                    y_corner = -5*(x/33)**2 if x<34 else 0
                    red = max(0,1-(x/33)**3)
                    rgb = tuple(round(c*red+b*(1-red)) for c,b in zip(rgb,(208,192,190)))
                if i < 0: x = -x
            else:
                a = pi*(k-1)
                x,z = w*cos(a), (f-b)/2-(f+b)/2*sin(a)
                rgb = (132,126,141)
            pts.append((-x*.001,-z*.001,(y+y_corner)*.001))
            paint.append(rgb)
        if j:
            for i in range(n):
                a = (j-1)*n+i
                b = (j-1)*n+(i+1)%n
                faces.append((a,b,b+n,a+n))
    mesh = bpy.data.meshes.new('Choir • stretched jaw' if screaming else 'Choir • soloist')
    try:
        mesh.from_pydata(pts, [], faces)
        mesh.update()
        assert not mesh.validate()
        stain = mesh.color_attributes.new('Porcelain','BYTE_COLOR','POINT')
        for s,rgb in zip(stain.data,paint):
            s.color_srgb = (*[c/255 for c in rgb],1)
        mesh.calc_loop_triangles()
        archive.extend(struct.pack('<HH',len(pts),len(mesh.loop_triangles)))
        for pt in mesh.vertices:
            x,z,y = pt.co
            nx,nz,ny = pt.normal
            rgba = stain.data[pt.index].color_srgb
            archive.extend(struct.pack('<3h3b3B', *[round(30000*u) for u in (-x,y,z)],
                                       *[round(127*u) for u in (-nx,ny,nz)],
                                       *[round(255*u) for u in rgba[:3]]))
        for face in mesh.loop_triangles:
            archive.extend(struct.pack('<3H',*face.vertices))
    finally:
        bpy.data.meshes.remove(mesh)


for reduced in (False, True):
    for screaming in (False, True):
        bake(screaming,reduced)
(Path(__file__).resolve().parents[1]/'assets'/'choir.bin').write_bytes(archive)
