"""Bake both related face sculpts in Blender. Design coordinates are millimetres.
blender -b --factory-startup -P tools/brood_knell.py
"""
import bpy, bmesh
from mathutils import Vector
from math import sqrt, hypot, sin, cos, exp, tau
from random import Random
from pathlib import Path
from struct import pack

data = bytearray()
scene = bpy.data.scenes.new('Last Service • Parasitic faces')
points, faces, paint, sockets = [], [], [], []
counts = {}


def mix(a, b, t):
    t = min(1, max(0, t))
    return tuple(x+(y-x)*t for x,y in zip(a,b))


def point(p, color):
    points.append(tuple(p))
    paint.append(tuple(min(255,max(0,round(x))) for x in color))
    return len(points)-1


def bake(label, x):
    mesh = bpy.data.meshes.new(label)
    mesh.from_pydata([(-a/1000, c/1000, b/1000) for a,b,c in points], [], faces)
    mesh.update()
    assert not mesh.validate()
    ob = bpy.data.objects.new(label,mesh)
    scene.collection.objects.link(ob)
    ob.location.x = x
    color = mesh.color_attributes.new('Pigment','BYTE_COLOR','POINT')
    for i,rgb in enumerate(paint):
        color.data[i].color_srgb = (*[k/255 for k in rgb], 1)
    for f in mesh.polygons:
        f.use_smooth = True
    mesh.calc_loop_triangles()
    counts[label] = len(mesh.loop_triangles)
    data.extend(pack('<3H',len(points),len(mesh.loop_triangles),len(sockets)))
    for i,p in enumerate(points):
        a,c,b = mesh.vertices[i].normal
        data.extend(pack('<3h3b3B',*[round(k*16) for k in p],*[round(k*127) for k in (-a,b,c)],*paint[i]))
    for tri in mesh.loop_triangles:
        data.extend(pack('<3H', *tri.vertices))
    for p,n,r in sockets:
        data.extend(pack('<3h3bB',*[round(k*16) for k in p],*[round(k*127) for k in n],round(r)))
    points.clear()
    faces.clear()
    paint.clear()
    sockets.clear()


def face(x,y,scream):
    """Return depth in front of the cheek plane and pigment at that point."""
    x = abs(x)
    def bump(cx,cy,w,h):
        return exp(-((x-cx)/w)**2-((y-cy)/h)**2)
    def blend(t, target):
        nonlocal color
        color = mix(color,target,t)
    color = (198,157,114) if scream else (221,181,161)
    # Tensed glabella, inner brows lifted into a shallow vertical furrow.
    ridge = 234+30*sin(x*.011)-.12*x
    brow = bump(211,ridge,170,45)
    z = 45*brow-19*bump(40,275,16,78)+9*bump(0,279,17,75)
    blend(bump(214,ridge+7,164,23)*1.12,(68,43,42))
    z -= 9*bump(203,301+11*sin(x*.009),196,12)
    # Orbital hollow and two concentric eyelid folds.
    u = (x-225)/107
    v = (y-111+u*4)/(61 if y>111 else 47)
    r = hypot(u,v)
    z -= 42*bump(219,113,152,107) + 59*exp(-(r/.93)**4)
    z += 15*exp(-((r-1.15)/.19)**2)-9*exp(-((r-1.48)/.13)**2)
    blend(.85*bump(225,102,145,125),(75,40,48))
    blend(.59*exp(-((r-1.21)/.18)**2),(205,133,118))
    blend(1.3*exp(-(r/1.06)**6),(37,16,27))
    blend(.39*exp(-((r-1.49)/.13)**2),(72,35,36))
    # Cheekbone, nasolabial fold, philtrum.
    z += 35*bump(292,-55,125,90)+35*bump(0,-226,208,96)
    crease = bump(163-.36*(y+160),-206,23,102)
    z -= 11*crease + 10*bump(0,-219,16,45)
    blend(.32*crease,(74,37,37))
    # Bridge, alae, nostrils, septum.
    z += 96*bump(0,-7,58,170)+113*bump(0,-110,70,57)+72*bump(78,-140,40,39)
    z += 21*bump(0,-156,20,34)
    nostril = bump(57,-156+.23*(x-55),25,16)
    z -= 37*nostril
    blend(.33*bump(0,-132,130,67),(177,86,86))
    blend(nostril*1.79,(25,10,14))
    if scream:
        r = hypot(x/139,(y+329)/179)
        z += 41*exp(-((r-1.02)/.17)**2)-70*exp(-(r/.90)**7)
        blend(1.3*exp(-((r-.97)/.2)**2),(104,51,43))
        blend(1.6*exp(-(r/.91)**8),(19,9,13))
        if r<.92 and x<108 and (y>-207 or y<-451):
            blend(.91*min(1,(r-.68)*8)*(.85+.15*cos(x*.16)),(247,215,156))
        z += 36*bump(0,-566,124,45)
    else:
        # Cupid's bow, lip seam, labiomental groove and chin.
        seam = -313-18*(x/156)**2+6*exp(-((x-43)/31)**2)
        top = bump(49,seam+27,97,28)
        bottom = bump(0,seam-29,126,27)
        lip = bump(0,seam,145,9)
        z += 33*top+36*bottom-10*lip-10*bump(0,-392,122,21)+59*bump(0,-492,138,80)
        blend(1.35*top,(132,57,67))
        blend(1.35*bottom,(179,89,93))
        blend(1.9*lip,(40,17,28))
        blend(.56*bump(150,-336,18,17),(84,35,38))
    return z,color


def shell(q):
    x,y,z = q
    x,y,z = 929*x,810*y,1120*z
    if z<0:
        z -= 48
    # Stretch the anterior patch upright, preserving the orbicular muscles.
    f = min(1,max(0, (679-hypot(x,y*.79))/260))*min(1,max(0,-z/340))
    f = f*f*(3-2*f)
    d, skin = face(x,y,False)
    a = .5+.24*cos(.012*x+.003*y)+.26*sin(.019*z-.007*y)
    b = .5+.5*sin(.028*x+.03*y+cos(.013*z)*4)
    vein = abs(sin(.012*x+.014*z+1.5*sin(.006*y)+.18*cos(.024*x+.03*y)))
    tint = mix((119,72,83),(186,134,119),a*.72+b*.28)
    tint = mix(tint,(87,44,68),.74*exp(-(vein/.18)**2))
    tint = mix(tint,(230,197,141),.69*exp(-((a*b-.74)/.18)**2))
    bulge = (a*.033+b*.021)*(1-f)
    plane = -1020+.00045*x*x+.00020*y*y-d
    p = Vector((x,y,z+(plane-z)*f))*(1+bulge)
    return p,mix(tint,skin,f)


def nursery(lod):
    rng = Random(4040)
    # Triangulate on a sphere. Circular patches are empty caps, so their
    # perimeters survive the convex hull as shared edges around each hole.
    coords, groups, wells = [], [], []
    def add(q,group=-1):
        groups.append(group)
        coords.append(q)
        return len(coords)-1
    trials = [4200,1600,390][lod]
    for i in range(trials):
        y = rng.uniform(-1,1)
        a = rng.random()*tau
        q = Vector((sin(a)*sqrt(1-y*y),y,cos(a)*sqrt(1-y*y)))
        x,y,z = q
        if z<0 and (abs(x)<.30+.16*exp(-((y-.16)/.24)**2)-.29*max(0,min(1,(y-.45)*4)) or (y<-.3 and abs(x)<.42)):
            continue
        if y<-.56 or (abs(z)<.62 and sin(x*8+4*y)+cos(z*9-5*y)<.65):
            continue
        if z>0 and (abs(x)>.56 and y<.5):
            continue
        r = rng.uniform(.053,.107)*[1,1.23,1.85][lod]
        if i>trials*.15:
            r *= .51
        if any((q-k).length < (r+l)*1.05 for k,l,_ in wells):
            continue
        n = [10,7,5][lod] if r>.062 else [6,5,4][lod]
        u = q.orthogonal().normalized()
        w = q.cross(u)
        loop = []
        for j in range(n):
            phi = tau*(j+.19)/n
            loop.append(add(q*sqrt(1-r*r)+(u*cos(phi)+w*sin(phi))*r,len(wells)))
        wells.append((q,r,loop))
        if len(wells)>=[268,122,31][lod]:
            break
    for i in range([940,382,123][lod]):
        y = 2*(i+.5)/[940,382,123][lod]-1
        q = Vector((cos(i*2.39996)*sqrt(1-y*y),y,sin(i*2.39996)*sqrt(1-y*y)))
        if q.z<0 and abs(q.x)<.4 and abs(y)<.68:
            continue
        if not any((q-k).length<l*1.13 for k,l,_ in wells):
            add(q)
    # Adaptive samples preserve the expression through the LOD changes.
    def sample(x,y):
        u,v = x/929,y/810
        q = Vector((u,v,-sqrt(1-u*u-v*v)))
        if not any((q-k).length<l*1.09 for k,l,_ in wells):
            add(q)
    step = [21,34,63][lod]
    for j in range(-588,409,step):
        for i in range(-410,411,step):
            if (abs(i)<134 and -175<j<30) or (abs(i)<171 and -379<j<-257):
                continue
            sample(i+rng.uniform(-3,3),j+rng.uniform(-3,3))
    for w,lo,hi in [(130,-181,32),(173,-380,-256)]:
        stride = [10,14,28][lod]
        for j in range(lo,hi,stride):
            for i in range(-w,w,stride):
                sample(i+rng.uniform(-1,1),j+rng.uniform(-1,1))
    for side in (-1,1):
        for k in [.91,1.12,1.45]:
            n = [22,13,8][lod]
            for i in range(n):
                u,v = cos(i*tau/n)*k,sin(i*tau/n)*k
                sample(side*(225+107*u),111-4*u+v*(61 if v>0 else 47))
    bm = bmesh.new()
    verts = [bm.verts.new(q) for q in coords]
    bm.verts.index_update()
    ids = {v:i for i,v in enumerate(verts)}
    bmesh.ops.convex_hull(bm,input=verts)
    for f in bm.faces:
        a,b,c = [ids[v] for v in f.verts]
        if groups[a]>=0 and groups[a]==groups[b]==groups[c]:
            continue
        faces.append((a,b,c))
    bm.free()
    for q in coords:
        point(*shell(q))
    for q,r,loop in wells:
        p,tint = shell(q)
        normal = Vector((q.x/.929,q.y/.81,q.z/1.12)).normalized()
        radius = r*910
        if r>.060:
            sockets.append((p,normal,radius))
        profile = [(.78,.14,mix(tint,(227,151,134),.61)),(.61,.045,(102,50,51)),(.48,-.5,(19,10,24))]
        if lod==1:
            profile = [profile[0],(.55,-.33,(29,10,16))]
        if lod==2:
            profile = [(.66,-.025,(40,14,20))]
        prev = loop
        for width,h,rgb in profile:
            row = [point(p.lerp(Vector(points[i]),width)+normal*h*radius,rgb) for i in loop]
            for i in range(len(loop)):
                faces.append((prev[i-1],prev[i],row[i],row[i-1]))
            prev = row
        base = point(p-normal*radius*.69,(7,3,11))
        for i in range(len(loop)):
            faces.append((prev[i-1],prev[i],base))
    bake('Nursery '+str(lod),lod*2.35)


def nail(lod):
    # A yellowed plate with the same nose, brow and orbital landmarks.
    nx,ny = [(23,30),(13,19),(7,9)][lod]
    for j in range(ny+1):
        t = j/ny
        for i in range(nx+1):
            u = 2*i/nx-1
            x = u*(.90+.10*sin(t*3.14))*175
            y = 5+499*t-80*u*u*t**5
            z,tint = face(x/.367,(y-261)/.39,True)
            d = -203+67*u*u+32*(2*t-1)**2-.227*z
            tint = mix(tint,(245,220,167),max(abs(u)**7, (1-t)**19)*.75)
            k = point((x,y,d),tint)
            if i and j:
                faces.append((k-2-nx,k-1,k,k-1-nx))
    bake('Trapped '+str(lod),7+lod)


for lod in range(3):
    nursery(lod)
for lod in range(3):
    nail(lod)
(Path(__file__).resolve().parents[1]/'assets'/'brood_knell.bin').write_bytes(data)
print(counts)
