"""blender -b --factory-startup -P tools/hush.py
Sculpt and bake Hush's outer ear and three sizes of satellite ears.
The whorl and lobule share one continuous folded cartilage surface.
"""
import bpy
import struct
from math import sin, cos, pi
from pathlib import Path
from mathutils import Vector

# Helix outline in the plane of the ear. Origin at auditory canal.
outline = [(-31, 0), (-33, 46), (-9, 78), (20, 138),
           (76, 169), (139, 168), (195, 133), (223, 76),
           (218, 23), (180,-18), (108,-47), (71,-77),
           (42,-120), (12,-121), (-6,-81), (-13,-43)]
# Center to the tragus, through the concha and helix, then back to center.
rings = [
    (.003,25,'170d19'), (.094,21,'25111b'), (.15,5,'4c262e'),
    (.213,-12,'945452'), (.29,-15,'c38076'), (.37,-6,'744143'),
    (.45,10,'663033'), (.54,4,'985955'), (.641,-5,'be796a'),
    (.707,1,'945854'), (.783,5,'ac635f'), (.86,-7,'cf8d7b'),
    (.915,-19,'e5b49f'), (.968,-16,'d6a494'), (1,-3,'ba8176'),
    (.981,9,'a9746d'), (.904,16,'b88880'), (.68,24,'c38d7d'),
    (.45,30,'af756c'), (.20,37,'bc8777'), (.003,40,'916560')]
out=bytearray()
for count, indices in [(56,range(21)),(28,[0,2,4,6,8,10,12,14,16,18,20]),
                       (14,[0,3,6,9,12,14,17,20]),(8,[0,3,6,12,14,20])]:
    coords, colors, faces=[],[],[]
    for j,r in enumerate(indices):
        radius,z,color=rings[r]
        for i in range(count):
            t=i*16/count
            q=t-int(t)
            a,b,c,d=[Vector(outline[(int(t)+k)%16]) for k in (-1,0,1,2)]
            x,y=(2*b+(c-a)*q+(2*a-5*b+4*c-d)*q*q+(-a+3*b-3*c+d)*q**3)*(.5*radius)
            fold=sin(t*2.41+.56*r)*sin(pi*radius)
            x+=8*fold
            y+=4*fold
            depth=z+.057*x+4*fold+1.5*sin(6*t-.44*r)
            coords.append((x/225,-depth/225,y/225))
            colors.append([round(v*(1+.067*fold+.037*cos(5.5*t))) for v in bytes.fromhex(color)])
            if j:
                k=j*count+i
                l=j*count+(i+1)%count
                faces.append((k-count,k,l,l-count))
    mesh=bpy.data.meshes.new('Hush • pinna')
    try:
        mesh.from_pydata(coords,[],faces)
        mesh.update()
        assert not mesh.validate()
        mesh.calc_loop_triangles()
        out.extend(struct.pack('<HH',len(coords),len(mesh.loop_triangles)))
        for pt,color in zip(mesh.vertices,colors):
            x,z,y=pt.co
            a,c,b=pt.normal
            assert pt.normal.length>.999
            out.extend(struct.pack('<3h3b3B',*[round(v*30000) for v in (x,y,-z)],
                                   *[round(t*127) for t in (a,b,-c)],*color))
        for tri in mesh.loop_triangles:
            out.extend(struct.pack('<3H',*tri.vertices))
    finally:
        bpy.data.meshes.remove(mesh)
result={'bytes':(Path(__file__).resolve().parents[1]/'assets/hush.bin').write_bytes(out)}
