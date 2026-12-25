"""Blender export of the faces pressing up from below Medusa's bell."""
from pathlib import Path
from math import exp
import bpy
import struct

# Height across the face, cheek section, central projection, nasal bridge.
profile = [(164,34,-48,0),(134,81,3,0),(100,102,38,0),
           (67,111,57,0),(51,114,65,6),(39,113,57,10),
           (24,111,51,15),(12,110,56,21),(3,108,62,31),
           (-8,106,60,35),(-14,104,58,23),(-20,102,57,2),
           (-27,98,66,0),(-37,94,63,0),(-51,90,61,0),
           (-70,83,57,0),(-88,78,53,0),(-103,69,48,0),
           (-115,58,47,0),(-124,48,46,0),(-138,36,22,0),
           (-154,28,-40,0)]
n = 19
pts, colors, faces = [], [], []
for j,(y,width,z,nose) in enumerate(profile):
    for i in range(n):
        x = width*(i/(n-1)*2-1)
        u = abs(x)
        socket = exp(-((u-45)/24)**2-((y-25)/17)**2)
        hole = ((y+69)/40)**2+(x/33)**2
        lip = exp(-((hole-1)/.34)**2)
        skin = (1-.47*socket-.35*lip-.32*(u/width)**2)
        col = [round(skin*c) for c in (199,179,167)]
        d = z-99*(x/width)**2 + nose*exp(-(x/14)**2) + 8*lip
        d -= 12*socket+20*max(0,1-hole)
        if hole < .87:
            col = (30,21,34) if hole < .59 else (65,36,47)
        if ((u-45)/20)**2+((y-25)/10)**2 < 1.1:
            d += 8
            col = (212,227,226)
        if -19<y<-12 and 8<u<20:
            col = (53,33,41)
        pts.append((-x*.001,-d*.001,y*.001))
        colors.append(col)
        if i and j:
            a = j*n+i
            faces.append((a-n-1,a-n,a,a-1))

mesh = bpy.data.meshes.new('Medusa • drowned soul')
try:
    mesh.from_pydata(pts,[],faces)
    mesh.update()
    assert not mesh.validate()
    stain = mesh.color_attributes.new('Suffocation','BYTE_COLOR','POINT')
    for s,rgb in zip(stain.data,colors):
        s.color_srgb = (*[v/255 for v in rgb],1)
    mesh.calc_loop_triangles()
    archive = bytearray(struct.pack('<H',len(pts)))
    for pt in mesh.vertices:
        x,z,y=pt.co
        nx,nz,ny=pt.normal
        archive.extend(struct.pack('<3h3b3B',*[round(30000*t) for t in (-x,y,z)],
                                   *[round(127*t) for t in (-nx,ny,nz)],
                                   *[round(t*255) for t in stain.data[pt.index].color_srgb[:3]]))
    for tri in mesh.loop_triangles:
        archive.extend(struct.pack('<3H',*tri.vertices))
    (Path(__file__).resolve().parents[1]/'assets'/'medusa.bin').write_bytes(archive)
finally:
    bpy.data.meshes.remove(mesh)
