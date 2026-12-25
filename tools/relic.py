"""Rebuild the railway watch with Blender 5.2 or newer.

blender -b --factory-startup -P tools/relic.py

All dimensions in the drawing are in millimetres. Each part has its own
editable mesh in a separate scene. No changes to the current scene or file.
"""
import bpy
import struct
from math import cos, sin, pi, tau, radians
from mathutils import Vector
from pathlib import Path

root = Path(__file__).resolve().parents[1]
scene = bpy.data.scenes.new("Last Service • 23.59")
scene.unit_settings.system = 'METRIC'
materials = []


def paint(name, color, metal=False, gleam=0):
    mat = bpy.data.materials.new(name)
    rgb = bytes.fromhex(color)
    mat.diffuse_color = (*[(x / 255) ** 2.2 for x in rgb], 1)
    mat.metallic = .78 if metal else .0
    mat.roughness = .27 if metal else .54
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = mat.diffuse_color
    shader.inputs["Metallic"].default_value = mat.metallic
    shader.inputs["Roughness"].default_value = mat.roughness
    materials.append((mat, rgb + bytes([6 if metal else 2, round(gleam * 255)])))
    return len(materials)-1


black = paint('Blued steel', '111427')
shadow = paint('Recess', '371c19', True)
oxide = paint('Oxidation', '88502d', True)
gold = paint('Antique brass', 'd2924c', True)
bright = paint('Polished brass', 'ffcf77', True, .09)
glint = paint('Glancing light', 'fff5be', True, .45)
white = paint('Enamel', 'ffebc7')
edge = paint('Aged enamel', 'ddbe8b')
shade = paint('Shade on ivory', 'e7c5a1')
stain = paint('Reflected scarlet', 'dda487')
inlay = paint('Tea stain', 'af7343')
blood = paint('Carmine', 'a41427')
red = paint('Vermilion', 'ed102d', False, .17)
silk = paint('Lily', 'ff3850', False, .23)
pale = paint('Lily rim', 'ff9370', False, .18)
ice = paint('Glass chip', 'f7ffff', True, .66)
slate = paint('Fracture', '51536a')
verts, faces, labels = [], [], []
cache = {}


def point(p):
    p = tuple(round(v * .001, 7) for v in p)
    if p not in cache:
        cache[p] = len(verts)
        verts.append(p)
    return cache[p]


def face(m, *points):
    loop = tuple(dict.fromkeys(point(p) for p in points))
    if len(loop) >= 3:
        faces.append(loop)
        labels.append(m)


def finish(name, smooth=False):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    for mat, _ in materials:
        mesh.materials.append(mat)
    for poly, label in zip(mesh.polygons, labels):
        poly.material_index = label
        poly.use_smooth = smooth
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(obj)
    verts.clear()
    faces.clear()
    labels.clear()
    cache.clear()


def turn(profile, count=96, center=(0, 0), stem=False):
    # Each point carries the finish for the band leading into it.
    def at(i, p):
        r, h, _ = p
        a = i * tau / count
        x, y = r*cos(a), r*sin(a)
        if stem:
            return x, h, 29-y
        return x+center[0], y+center[1], h
    for low, high in zip(profile, profile[1:]):
        for i in range(count):
            face(high[2], at(i, low), at(i+1, low), at(i+1, high), at(i, high))


def line(m, a, b, width, z):
    x, y = a
    X, Y = b
    dx, dy = Vector((Y-y, x-X)).normalized() * width/2
    face(m, (x+dx,y+dy,z), (X+dx,Y+dy,z), (X-dx,Y-dy,z), (x-dx,y-dy,z))


def ring(m, r, w, h, center=(0,0), count=80):
    turn([(r+w/2,h,m), (r-w/2,h,m)], count, center)


def dial(a, x, y):
    return x*cos(a)+y*sin(a), y*cos(a)-x*sin(a)


# The highest ridges frame a dark narrow groove on either side of the bezel.
turn([(0,0,shadow), (168,0,shadow), (191,4,oxide), (202,9,gold),
      (208,15,bright), (209,20,oxide), (206,22,shadow), (206,26,oxide),
      (210,28,bright), (210,35,gold), (208,38,oxide), (202,40,shadow),
      (205,43,gold), (204,48,bright), (200,53,gold), (197,55,bright),
      (194,55,oxide), (192,54,shadow), (190,54,gold), (187,58,bright),
      (183,59,glint), (179,58,bright), (175,54,oxide), (173,51,shadow),
      (172,50,bright), (161,50,edge), (0,50,white)])
finish("01 • Rounded brass case", True)
for i in range(128):
    a = tau*i/128
    for d, color, h in [(-.008,oxide,55.1),(.004,bright,56.4),(.012,gold,55.1)]:
        if d > -.008:
            face(color, last1, last2, (*dial(a+d,0,197),h), (*dial(a+d,0,193),h))
        last1, last2 = (*dial(a+d,0,193),h), (*dial(a+d,0,197),h)
finish("02 • Rope milling")

# Winding crown with knurled flutes.
turn([(16,204,oxide), (17,216,gold), (11,219,bright), (11,231,oxide),
      (19,234,gold), (23,240,bright), (23,248,gold), (19,253,bright),
      (13,254,oxide), (0,254,bright)], 32, stem=True)
for i in range(24):
    a = tau*i/24
    face(bright, *[(23.6*cos(a+k),y,29-23.6*sin(a+k))
                   for k,y in [(-.045,239),(.045,239),(.045,249),(-.045,249)]])
finish("03 • Fluted crown", True)


def loop(pos, a, tilt, length, width, tube, n, sides):
    u = Vector((cos(a), sin(a), 0))
    v = Vector((-sin(a)*cos(tilt),cos(a)*cos(tilt),sin(tilt)))
    w = u.cross(v)
    def section(i,j):
        t, phi = tau*i/n, tau*j/sides
        p = Vector(pos)+u*(length*cos(t))+v*(width*sin(t))
        radial = (u*(width*cos(t))+v*(length*sin(t))).normalized()
        return p + tube*(cos(phi)*radial+sin(phi)*w)
    for i in range(n):
        for j in range(sides):
            mat = bright if j == 1 else (oxide if j >= sides//2 else gold)
            face(mat,section(i,j),section(i+1,j),section(i+1,j+1),section(i,j+1))


loop((0,260,18),0,-.25,45,38,7,36,8)
finish("04 • Bow", True)
for i in range(23):
    a = .115*i
    pos = (-13-21*i, 297+33*sin(2*a)-26*sin(3*a), 8+max(0,5-i))
    angle = -0.0055*(66*cos(2*a)-78*cos(3*a))
    loop(pos,angle,(.89 if i%2 else -.60)+.21*sin(i),13,7,2.25,10,5)
finish("05 • Interlocking chain", True)

# Chapter ring and hand-lettered Roman hour indices.
ring(edge,169,6,50.2)
ring(black,164,1.45,50.4)
ring(inlay,151,1.1,50.4)
ring(inlay,101,.95,50.4)
ring(inlay,98,.8,50.4)
for i in range(60):
    a = i*tau/60
    major = i%5 == 0
    line(blood if i == 0 else black, dial(a,0,150 if major else 155),
         dial(a,0,164), 4.2 if major else 2.1,50.65)
    if major:
        face(gold,*[(*dial(a,x,y),50.8) for x,y in [(0,93),(3,99),(0,105),(-3,99)]])

for i, numeral in enumerate(("XII","I","II","III","IV","V","","VII","VIII","IX","X","XI")):
    a = tau*i/12
    widths = [13 if c == 'I' else 26 for c in numeral]
    left = -sum(widths)/2
    for c,w in zip(numeral,widths):
        center = left+w/2
        left += w
        def stroke(x1,y1,x2,y2,d):
            line(blood if i==0 else black, dial(a,center+x1,127+y1),
                 dial(a,center+x2,127+y2),d,51)
        if c == "I":
            stroke(0,-17,0,17,5)
            for h in (-17,17):
                stroke(-5,h,5,h,2.1)
        else:
            for sign in (-1,1):
                x = sign*9
                foot = 0 if c=="V" else -x
                stroke(x,17,foot,-17,5 if x<0 else 2.6)
                stroke(x-4,17,x+4,17,2.1)
                stroke(foot-3,-17,foot+3,-17,2.1)
finish("06 • Fired enamel chapter ring")

# A winged railway crest with a four-point signal star.
ring(black,14,2,51,(0,-37),32)
for s in (-1,1):
    for j in range(3):
        h = -29-j*7
        face(black,*[(s*x,y,51) for x,y in
                     [(17,h),(65-11*j,h+4),(59-11*j,h-1),(17,h-4)]])
for i in range(4):
    points = [dial(i*pi/2,x,y) for x,y in [(0,0), (12,0), (4,4), (0,12)]]
    face(blood,*[(x,y-37,51) for x,y in points])
finish("07 • Railway rescue insignia")

# Recessed subsidiary seconds.
sub = (0,-94)
turn([(39,51,oxide),(37,52,gold),(35,52,bright),(34,51.4,shadow),
      (28,51.4,edge),(0,51.4,white)],48,sub)
for i in range(30):
    a = tau*i/30
    def sec(r):
        return (r*sin(a),r*cos(a)+sub[1])
    line(black,sec(27 if i%5==0 else 30),sec(34),1.3,51.7)
line(blood,(7,-86),(-20,-116),2.3,52.2)
turn([(4,52.4,gold),(0,53,bright)],12,sub)
finish("08 • Small seconds")

# Stopped at 23:59. The hands are separated vertically and have different tips.
for hour in (True, False):
    a = radians(-.5 if hour else -6)
    z = 53.5 if hour else 55
    tip, w = (94,8) if hour else (150,5)
    for s in (-1,1):
        p = [(0,-18),(s*3,-14),(s*2.7,tip*.47),(s*w,tip*.69),(0,tip)]
        face(black,*[(*dial(a,x,y),z) for x,y in p])
        face(shade,*[(*dial(a,x+3,y-3),50.2) for x,y in p])
    line(bright,dial(a,0,tip*.61),dial(a,0,tip*.79),2.5,z+.2)
turn([(12,55.3,black),(10,56,gold),(8,57,bright),(5,57,oxide),(0,58,blood)],20)
turn([(1.6,58.1,ice),(0,58.2,ice)],10,(-1,1))
finish("09 • Blued hands")

# An impact near nine o'clock. Dark and pale edges suggest splintered glass.
for fissure in [
    [(-170,23),(-140,26),(-125,14),(-112,17),(-91,4),(-49,16),(-35,13),(-23,24),(22,30),(47,42)],
    [(-91,4),(-89,18),(-70,48),(-80,57),(-63,80),(-68,97),(-61,104),(-58,132),(-44,161)],
    [(-91,4),(-86,-15),(-95,-38),(-85,-42),(-93,-54),(-85,-74),(-106,-125)],
    [(-95,-38),(-120,-43),(-128,-52),(-158,-60)],
    [(-112,17),(-121,38),(-112,53),(-136,94)],
    [(-140,26),(-153,6),(-145,-11),(-120,-43)],
    [(-91,4),(-108,-3),(-126,-21),(-145,-11)],
    [(-91,4),(-67,-9),(-67,-20),(-47,-28)],
    [(-70,48),(-44,53),(-33,64),(-10,65)],
]:
    for i, (a,b) in enumerate(zip(fissure,fissure[1:])):
        line(slate,a,b,1.9,56.5)
        line(ice,(a[0]+1,a[1]+1),(b[0]+1,b[1]+1),1.4 if i%2 else .85,56.7)
finish("10 • Fractured crystal")

# Rain beads still clinging to the damaged glass.
for x,y,r in [(-73,12,4.1),(-66,9,1.8),(-56,18,1.1),(93,19,5.3),(88,29,2),
              (81,24,1.7),(46,74,3.2),(-42,-52,4.5),(-36,-53,2.4),(-30,-66,1.7)]:
    turn([(r,56.8,edge),(.82*r,57,slate),(.55*r,58,edge),(0,58.2,white)],10,(x,y))
    turn([(.35*r,58.3,ice),(0,58.6,ice)],8,(x-.31*r,y+.25*r))
finish("10b • Rain beads",True)

# Narrow recurved spider lily petal, with a raised rib and rippled margins.
def petal(t,s):
    width = 21*sin(pi*t)**.72*(1-.28*t)
    x = 30+181*t+26*sin(pi*t)
    y = -109-30*t+50*sin(2*pi*t-.6)
    angle = 1.4*cos(2*pi*t-.6)
    z = 60+7*sin(pi*t)+20*t**7
    return (x-s*width*sin(angle), y+s*width*cos(angle),
            z+width*(.39*abs(s)+.21*sin(t*18+s)*s+.11*(s==0)))
for i in range(36):
    for a,b,m in [(-1,-.88,red),(-.88,-.22,blood),(-.22,0,red),
                  (0,.08,pale),(.08,.86,red),(.86,1,silk)]:
        face(m,petal(i/36,a),petal((i+1)/36,a),petal((i+1)/36,b),petal(i/36,b))
finish("11 • Red spider lily",True)

# The game's district-scale shadow map cannot resolve this tiny contact patch.
for i in range(16):
    def projected(t,s):
        x,y,_ = petal(t,s)
        return x+5,y-8,50.15
    for a,b,m in [(-1.2,-.85,shade),(-.85,.85,stain),(.85,1.2,shade)]:
        patch = [projected(i/36,a),projected((i+1)/36,a),
                 projected((i+1)/36,b),projected(i/36,b)]
        if all(x*x+y*y<164**2 for x,y,_ in patch):
            face(m,*patch)
finish("12 • Reflected petal")

# Indexed stream. Quantize position to 1/40 mm and normal to signed bytes.
# Blender's Z is up. Sapphire's Y is up, and north runs down its Z axis.
vertices, indices = {}, []
for obj in scene.objects:
    mesh = obj.data
    mesh.calc_loop_triangles()
    for tri in mesh.loop_triangles:
        for corner in tri.loops:
            x,y,z = mesh.vertices[mesh.loops[corner].vertex_index].co
            u,v,w = mesh.corner_normals[corner].vector
            packed = struct.pack('<3h3bB', round(x*40000),round(z*40000),round(-y*40000),
                                 round(u*127),round(w*127),round(-v*127),tri.material_index)
            indices.append(vertices.setdefault(packed,len(vertices)))

with (root/'assets/relic.bin').open('wb') as f:
    f.write(struct.pack('<BH',len(materials),len(vertices)))
    for mat, packed in materials:
        f.write(packed)
    f.write(b''.join(vertices))
    f.write(struct.pack(f'<{len(indices)}H',*indices))
