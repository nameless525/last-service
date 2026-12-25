"""blender -b --factory-startup -P tools/crooked.py
Bake the Crooked's face in millimetres. The temporary mesh never enters a scene.
"""
import bpy
from math import sin, cos, pi, exp
from pathlib import Path
from struct import pack

verts, colours, faces = [], [], []


def surface(rows, flip=False):
    n, base = len(rows[0]), len(verts)
    for j, row in enumerate(rows):
        for i, (x, y, depth, rgb) in enumerate(row):
            verts.append((x, -depth, y))
            colours.append(bytes.fromhex(rgb))
            if i and j:
                k = base+j*n+i
                q = (k-n-1, k-n, k, k-1)
                faces.append(q[::-1] if flip else q)


# Inverted death mask. Build the orbits and teeth into the painted relief.
head = []
for j in range(37):
    y = -248 + j*13
    w = 181*(1-((y+12)/247)**2)**.44
    if y > 115:
        w *= 1-(y-115)*.0018
    row = []
    for i in range(-21,22):
        a = i*pi/40
        x = w*sin(a)
        d = 157*(1-((y+12)/247)**2)**.35*(1-.84*(1-cos(a))**1.36)
        orbit = (((abs(x)-82)/60)**2+((y+60)/62)**2)**.5
        socket = exp(-orbit**3)
        cheek = exp(-((abs(x)-115)/34)**2 - ((y-2)/36)**2)
        groove = sin(14*orbit)*exp(-((orbit-1.12)/.37)**2)
        wrinkle = sin(.38*y+2*cos(.039*x))*max(0,min(1,(-y-123)/34))
        chin = exp(-((y-187)/23)**2)
        d += -39*socket + 12*cheek + 5*groove + 3*wrinkle + 11*chin
        d += 14*exp(-(x/22)**2-((y+34)/56)**2)
        d -= 36*exp(-((y-93+.003*x*x)/42)**2)
        shade = (1-.69*socket + .1*groove + .094*wrinkle + .059*cheek) * (1-.5*(i/21)**4)
        shade *= 1+.043*sin(x*.34+y*.21)
        col = bytes(round(c*shade) for c in (190,139,128)).hex()
        row.append((x,y,d,col))
    head.append(row)
surface(head)

for side in [-1, 1]:
    rows=[]
    for radius,depth,tint in [(31,129,'1b0a11'),(39,151,'431726'),(44,157,'a76d69'),
                                (50,154,'ce9081'),(54,146,'5e333d'),(62,147,'b7786b'),
                                (69,130,'955858')]:
        row=[]
        for i in range(29):
            a=i*pi/14
            x=82+radius*sin(a)
            y=-60+radius*cos(a)
            z=depth-.28*(x-82)+.13*(y+60)+2*sin(9*a)
            row.append((x*side,y,z,tint))
        rows.append(row)
    surface(rows,side<0)

# A rolled lip framing two ranks of displaced, yellowed teeth.
def smile(t):
    return 99-82*t*t, 168-68*t*t, (1-t*t)**.75

lip=[]
for h,b,col in [(-77,-24,'995958'),(-69,7,'c48e80'),(-61,9,'924e4a'),
        (-54,8,'411520'),(-48,4,'65242a'),(-34,1,'230811'),(0,0,'10050b'),
        (39,0,'240713'),(52,5,'8c3435'),(57,7,'441a25'),(63,11,'c98577'),
        (70,5,'a66863'),(83,-20,'673742')]:
    row=[]
    for i in range(-20,21):
        t=i/20
        y,d,r=smile(t)
        row.append((164*t,y+h*r,d+b+3*sin(i*2.1),col))
    lip.append(row)
surface(lip)
for side in [-1,1]:
    for k in range(-6,7):
        rows=[]
        for h,b,w,col in [(0,3,.78,'8d694f'),(.09,10,.96,'e9cf9b'),(.28,13,1,'fff0c2'),
                          (.79,10,.91,'d6ad72'),(1,2,.64,'97624b')]:
            row=[]
            for i in range(-2,3):
                u=i/2
                t=(k+u*.48*w+side*.1)/7.25
                y,d,r=smile(t)
                y+=side*(2+r*h*(42+5*sin(k*7+side))+1.7*u*u)
                row.append((164*t,y,d+b+3-5*u*u,col))
            rows.append(row)
        surface(rows,side<0)
mesh = bpy.data.meshes.new('Crooked • rictus')
try:
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    assert not mesh.validate()
    mesh.calc_loop_triangles()
    data = bytearray()
    for tri in mesh.loop_triangles:
        for i in tri.vertices:
            vert = mesh.vertices[i]
            x, z, y = vert.co
            a, c, b = vert.normal
            data.extend(pack('<3h3b3s', round(x),round(y),round(z),
                             round(a*127),round(b*127),round(c*127),colours[i]))
    path = Path(__file__).resolve().parents[1]/'assets'/'crooked.bin'
    path.write_bytes(data)
    result = {'file':str(path),'triangles':len(data)//36}
finally:
    bpy.data.meshes.remove(mesh)
