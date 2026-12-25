"""Rebake the Rat King's porcelain, craquelure and colony.
blender -b --factory-startup -P tools/king.py
The original scene stays untouched. All design dimensions in millimetres.
"""
import bpy
import struct
import random
from math import sin,cos,tau,sqrt,exp,hypot
from mathutils import Vector
from mathutils.geometry import delaunay_2d_cdt
from pathlib import Path

scene=bpy.data.scenes.new("Last Service • Rat King")
scene.unit_settings.system='METRIC'
data=bytearray()
counts={}
points=[]
faces=[]
colors=[]

def point(x,y,z,rgb):
    points.append((-x*.001,z*.001,y*.001))
    colors.append(rgb)
    return len(points)-1

def bridge(a,b):
    for i in range(len(a)):
        faces.append((a[i-1],a[i],b[i],b[i-1]))

def bake(label,x):
    mesh=bpy.data.meshes.new(label)
    mesh.from_pydata(points,[],faces)
    mesh.update()
    assert not mesh.validate()
    obj=bpy.data.objects.new(label,mesh)
    scene.collection.objects.link(obj)
    obj.location=(x,0,1.94)
    color=mesh.color_attributes.new("Glaze",'BYTE_COLOR','POINT')
    for i,rgb in enumerate(colors):
        color.data[i].color_srgb=(*[v/255 for v in rgb],1)
    for p in mesh.polygons:
        p.use_smooth=True
    mesh.calc_loop_triangles()
    counts[label]=len(mesh.loop_triangles)
    data.extend(struct.pack('<HH',len(points),counts[label]))
    for v in mesh.vertices:
        x,z,y=v.co
        a,c,b=v.normal
        data.extend(struct.pack('<3h3b3B',*[round(45000*t) for t in (-x,y,z)],
            *[round(t*127) for t in (-a,b,c)],*colors[v.index]))
    for tri in mesh.loop_triangles:
        data.extend(struct.pack('<3H',*tri.vertices))
    faces.clear()
    points.clear()
    colors.clear()

def relief(x,y):
    x=abs(x)
    def bell(a,b,w,h):
        return exp(-((x-a)/w)**2-((y-b)/h)**2)
    r=hypot(x-139,y-68)
    z=145*(x/306)**2+64*(y/423)**2
    z+=46*bell(136,67,98,83)-31*bell(138,173,106,45)
    z-=38*bell(174,-42,85,80)+52*bell(0,1,34,128)
    z-=92*bell(0,-72,41,36)+48*bell(48,-83,29,25)
    z+=33*bell(32,-97,17,11)+12*bell(0,-143,13,27)
    z-=27*bell(0,-188+x*x*.0013,118,16)+30*bell(0,-360,86,46)
    z+=16*bell(137,-160,19,42)
    z-=13*exp(-((r-95)/13)**2)
    stain=1-.28*exp(-((r-81)/12)**2)-.55*bell(33,-98,15,9)-.2*bell(135,-151,19,43)
    return z,tuple(round(k*stain) for k in (241,229,203))

def mask(fine):
    # Constrained edges preserve the shape of the sockets and smiling lip.
    rng=random.Random(531)
    pts=[]
    loops=[]
    n=32 if fine else 14
    for loop in range(4):
        rim=[]
        for i in range(n*2 if loop==0 else n):
            a=tau*i/(n*2 if loop==0 else n)
            s,c=sin(a),cos(a)
            if loop==0:
                x,y=309*c*(1+.171*s-.16*min(s,0)**2),414*s-23
            elif loop==3:
                x=123*c*(1+.29*s)
                y=-261+65*s+66*c*c
            else:
                x,y=(1 if loop==1 else -1)*139+86*c,68+78*s
            rim.append(len(pts))
            pts.append(Vector((x,y)))
        loops.append(rim)
    step=23 if fine else 55
    for y in range(-400,390,step):
        for x in range(-303,310,step):
            pts.append(Vector((x+step*rng.uniform(-.24,.24),y+step*rng.uniform(-.24,.24))))
    if fine:
        for y in range(-123,-32,10):
            for x in range(-71,75,10):
                pts.append(Vector((x,y)))
    verts,_,tris,_,_,regions=delaunay_2d_cdt(pts,[],loops,0,.001)
    lookup={}
    for tri,ids in zip(tris,regions):
        if ids!=[0]:
            continue
        for i in tri:
            if i not in lookup:
                x,y=verts[i]
                lookup[i]=point(x,y,*relief(x,y))
        faces.append(tuple(lookup[i] for i in tri))
    for j,row in enumerate(loops):
        front=[]
        back=[]
        for i in row:
            x,y=pts[i]
            front.append(point(x,y,relief(x,y)[0],(163,134,98)))
            back.append(point(x*.98,y*.98,relief(x,y)[0]+(48 if j else 83),(65,42,33)))
        bridge(front,back)
    bake("Cracked porcelain" if fine else "Porcelain • distance",0 if fine else -.8)
    if fine:
        # Shallow angular fractures with tapering offshoots, projected onto the glaze.
        for k in range(58):
            x=rng.uniform(-252,252)
            y=rng.uniform(-333,327)
            a=rng.random()*tau
            prev=None
            for i in range(13):
                x+=8*cos(a)
                y+=8*sin(a)
                a+=rng.uniform(-.77,.77)
                if (x/(292*(1+.22*y/430)))**2+((y+23)/409)**2>1 or hypot(abs(x)-139,y-68)<89 or (abs(x)<130 and -337<y<-165) or (abs(x)<74 and -120<y<85):
                    break
                w=(1-i/14)*1.7
                z=relief(x,y)[0]-2.1
                edge=[point(x+s*w*sin(a),y-s*w*cos(a),z,(128,99,72)) for s in [-1,1]]
                if prev:
                    faces.append((*prev,*edge[::-1]))
                prev=edge
        bake("Hairline fractures",0)

mask(True)
mask(False)
for detail in (False,True):
    # Haunch, arched spine, ears and pointed muzzle in one local frame.
    prev=None
    n=10 if detail else 5
    profile=[(130,2,5,4),(94,11,51,53),(16,23,65,64),(-52,15,49,44),
             (-94,8,44,39),(-155,-9,11,11)]
    if detail:
        profile.insert(2,(58,22,67,63))
        profile.insert(-1,(-127,0,29,24))
    for z,y,w,h in profile:
        row=[]
        for i in range(n):
            a=tau*i/n
            l=round(46+19*cos(a)+4*sin(i*7.1+z))
            row.append(point(w*sin(a),y+h*cos(a),z,(l,l-1,l+9)))
        if prev:
            bridge(prev,row)
        prev=row
    for s in [-1,1]:
        center=point(s*38,47,-75,(138,78,69))
        ring=[]
        for i in range(10 if detail else 5):
            a=tau*i/(10 if detail else 5)
            ring.append(point(s*(38+19*cos(a)+5*sin(a)),49+22*sin(a),-82+8*cos(a),(223,157,131)))
        for i in range(len(ring)):
            faces.append((center,ring[i-1],ring[i]))
    bake("Courtier" if detail else "Colony",.62 if detail else .88)
(Path(__file__).resolve().parents[1]/'assets/king.bin').write_bytes(data)
