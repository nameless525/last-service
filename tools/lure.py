"""blender -b --factory-startup -P tools/lure.py
Bake the Lure's face in millimetres. The temporary mesh never enters a scene.
"""
import bpy
from math import sin, cos, pi, exp
from pathlib import Path
from struct import pack

# Height, half-width, depth at centre, base complexion, nose projection.
sections = [
    (-229, 12, 88, '573342', 0), (-218, 56, 127, 'a26866', 0),
    (-196, 87, 148, 'db9e8d', 0), (-165, 122, 150, 'e8b8a1', 0),
    (-141, 141, 147, 'bf7c7a', 0), (-117, 150, 152, 'e39e90', 0),
    (-90, 163, 149, 'e4aa97', 1), (-70, 168, 150, 'd8958e', 11),
    (-62, 171, 151, 'c68780', 29), (-52, 177, 151, 'edb49c', 46),
    (-36, 181, 150, 'ffcdb3', 41), (-5, 185, 149, 'efbfa9', 28),
    (15, 185, 149, 'c98987', 21), (41, 185, 148, '935563', 17),
    (62, 187, 149, 'a1626c', 13), (79, 187, 154, 'db998a', 7),
    (100, 188, 158, 'e3ac9d', 3), (142, 187, 156, 'd0978b', 0),
    (174, 179, 143, 'a57174', 0), (211, 163, 120, '593746', 0),
    (245, 118, 92, '241420', 0), (274, 40, 31, '160e1d', 0),
]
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


head = []
for y, width, depth, col, bridge in sections:
    row = []
    for i in range(-16, 17):
        a = i*pi/29
        x = width*sin(a)
        d = depth*(1 - .78*(1-cos(a))**1.5)
        d += bridge*exp(-(x/22)**2)
        d -= 21*exp(-((abs(x)-81)/49)**2 - ((y-42)/35)**2)
        d += 9*exp(-((abs(x)-105)/42)**2 - ((y+24)/42)**2)
        d += 12*exp(-((abs(x)-29)/13)**2 - ((y+58)/13)**2)
        shade = 1 - .73*(i/16)**4
        # Keep the orbital bruising and the nasolabial crease local. The
        # cheek fades to a cool blush near the temples.
        skin = (225, 166, 149)
        local = max(exp(-((abs(x)-80)/56)**2-((y-43)/38)**2),
                    exp(-(x/35)**2-((y+55)/28)**2),
                    min(1, max(0, (abs(y)-120)/65)))
        colour = bytes(round((c*local+b*(1-local))*shade)
                       for c, b in zip(bytes.fromhex(col),skin)).hex()
        row.append((x, y, d, colour))
    head.append(row)
surface(head)

# The eyes are ribbons, with the lash line folded over the sclera.
for side in [-1, 1]:
    rows = []
    for h, bulge, col in [
            (-1.65, -9, 'e6a598'), (-1.25, 4, 'a15c66'),
            (-.94, 4, '300e21'), (-.85, 5, 'efe4d6'),
            (0, 12, 'fff8e9'), (.74, 6, 'd6bcc1'), (.78, 8, '170918'),
            (1.1, 8, '110815'), (1.22, 5, '6e3547'), (1.65, -5, 'b67777')]:
        row = []
        for i in range(15):
            t = i/7-1
            x, r = 81+50*t, (1-t*t)**.68
            row.append((side*x, 36+8*t+r*h*27, 154-19*t+r*bulge, col))
        rows.append(row)
    surface(rows, side < 0)
    rows = []
    for h, col in [(-1,'c1847e'), (-.83,'2b111d'), (.8,'331526'), (1,'99585b')]:
        row = []
        for i in range(12):
            u = i/11
            row.append((side*(26+124*u), 83+23*sin(pi*u)+h*(8-7*u),
                        165-32*u**3, col))
        rows.append(row)
    surface(rows, side < 0)
    surface([[(side*(20+15*t), -65+4*t+h*(1-t*t), 170-14*t, col)
              for t in [-1,-.5,0,.5,1]]
             for h,col in [(-6,'b87068'),(-3,'350f20'),(3,'401623'),(5,'c4887b')]],side<0)

smile = []
for h, bulge, col in [(-1,-3,'bb6b6a'),(-.8,6,'bf5960'),(-.45,10,'f49390'),
                      (-.13,7,'85233f'),(-.1,6,'25091a'),(.12,6,'190715'),
                      (.17,9,'781c35'),(.65,8,'a32e4c'),(.85,-2,'d78f87')]:
    row = []
    for i in range(-12,13):
        t = i/12
        y = -120+20*t*t+h*(1-t*t)*(18+7*sin(abs(t)*6))
        row.append((78*t, y, 154+bulge*(1-t*t)-6*t*t, col))
    smile.append(row)
surface(smile)

mesh = bpy.data.meshes.new('Lure • bait')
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
    path = Path(__file__).resolve().parents[1]/'assets'/'lure.bin'
    path.write_bytes(data)
    result = {'file':str(path),'triangles':len(data)//36}
finally:
    bpy.data.meshes.remove(mesh)
