"""blender -b --factory-startup -P tools/anatomy.py

The orbital fold and brow are drawn in head space (metres). Teeth and nails
are drawn at unit length to fit the moving endpoints in the game. Each grid
has a hand-painted cross-section. Bake the Blender normals and vertex colours
into a compact indexed stream, in the same order as infected/anatomy.rs.
"""
from pathlib import Path
from math import sin, cos, tau
import bpy
import struct

root = Path(__file__).resolve().parents[1]
scene = bpy.data.scenes.new("Last Service • The three nightmares")
scene.unit_settings.system = 'METRIC'
archive = bytearray()
counts = {}


def surface(name, rows, wrap, location, scale=1):
    n = len(rows[0])
    points = [(-x, z, y) for row in rows for x, y, z, _ in row]
    faces = []
    for i in range(len(rows) - 1):
        for k in range(n if wrap else n-1):
            a, b = i*n+k, i*n+(k+1)%n
            faces.append((a, b, b+n, a+n))
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points, [], faces)
    mesh.update()
    assert not mesh.validate()
    ob = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(ob)
    ob.location = location
    ob.scale = (scale,)*3
    for p in mesh.polygons:
        p.use_smooth = True
    paint = mesh.color_attributes.new('Stain', 'BYTE_COLOR', 'POINT')
    for i, (_, _, _, rgb) in enumerate(pt for row in rows for pt in row):
        paint.data[i].color_srgb = (*[v/255 for v in bytes.fromhex(rgb)], 1)
    mesh.calc_loop_triangles()
    counts[name] = len(mesh.loop_triangles)
    archive.extend(struct.pack('<HH', len(points), counts[name]))
    for v in mesh.vertices:
        x, z, y = v.co
        a, c, b = v.normal
        assert v.normal.length > .999
        rgb = [round(t*255) for t in paint.data[v.index].color_srgb[:3]]
        archive.extend(struct.pack('<3h3b3B', *[round(t*30000) for t in (-x,y,z)],
                                   *[round(t*127) for t in (-a,b,c)], *rgb))
    for tri in mesh.loop_triangles:
        archive.extend(struct.pack('<3H', *tri.vertices))


# Seraph. The upper half of the eye is hooded. The lower half divides into
# finer cords at the corner of the nose. Leave space for the blinking lid.
orbit = []
for j, (w, h, depth, col) in enumerate([
    (116, 66, 198, '602a34'), (124, 72, 219, 'cfae95'),
    (134, 79, 204, '9d7774'), (132, 83, 189, '583f4b'),
    (143, 91, 200, 'c4a598'), (151, 98, 183, '8c6667'),
    (143, 107, 162, '543747'), (157, 116, 163, 'b09a90'),
    (170, 131, 108, '927373'), (154, 150, 44, '6f5559')]):
    row = []
    for i in range(32):
        a = tau*i/32
        u, v = cos(a), sin(a)
        furrow = sin(a*9 + .7*j) + .45*cos(a*17 - .22*j)
        r = 1 + furrow*.006*j
        low = max(0, -v)
        row.append((.001*w*u*r, .001*(88+h*v*(1-.22*abs(u))*r + low*j*2),
                    -.001*(depth - u*u*j*2.1 + furrow*(1+.42*j) - low*j*2), col))
    orbit.append(row)
surface("Seraph • orbital fascia", orbit, True, (-.48, 0, .5))

# Nail. A central keel rises from a dark torn cuticle, flattens into a
# hook and rolls forward over the fingertip. Local -Y runs from root to tip.
nail = []
for j, (length, w, bend, depth, col) in enumerate([
        (-.057,.114,0,.105,'713945'), (.074,.188,.026,.174,'ad7969'),
        (.155,.171,.051,.165,'51313b'), (.348,.153,.113,.15,'916b60'),
        (.634,.095,.131,.105,'78605a'), (.876,.043,.076,.054,'49353f'),
        (1,.004,0,.004,'2b1b2c')]):
    nail.append([(w*x, -length, depth*z+bend, 'd4b592' if i == 0 and 1 < j < 5 else col)
                 for i, (x,z) in enumerate([(0,-1.16),(.92,-.47),(.86,.68),(0,.91),
                                             (-.86,.68),(-.92,-.47)])])
surface("Seraph • sickle claw", nail, True, (-.48, 0, .34), .25)

# Maw. Flattened incisors alternate with sharply recurved canines.
for canine in (False, True):
    tooth = []
    for y, w, depth, z, col in [
            (-.12, .87, .23, 0, '9f4c38'), (.26, 1., .28, -.04, 'd8b07e'),
            (.81, .50 if canine else .89, .17, .01, 'f7e4c2'),
            (1., .032 if canine else .69, .034, .11, 'efd1a3')]:
        tooth.append([(w*x, -y+(.032*abs(x) if y == 1 else 0), z+depth*d, col)
                      for x,d in [(-.89,-.52),(0,-1),(.89,-.52),(.93,.68),(-.93,.68)]])
    surface("Maw • " + ("canine" if canine else "incisor"), tooth, True,
            (-.12 + .21*canine, 0, .6), .1)

# Procession. Cross-sections of the frontalis run over the brow bone.
# Compression around the bridge pulls the inner eyebrow into a peak.
brow = []
for x, h, depth, w in [
    (1,225,473,31),(14,229,503,48),(28,236,498,58),(41,240,506,67),
    (52,244,516,66),(66,246,505,61),(82,241,512,58),(105,232,510,53),
    (129,223,505,49),(157,215,491,47),(186,202,480,42),(207,183,469,38),
    (222,162,442,30),(238,148,395,18)]:
    col = []
    for f, dz, stain in [
        (-1.12,72,'4f3943'),(-.83,23,'754d56'),(-.62,7,'ad8985'),
        (-.47,11,'836065'),(-.28,3,'cca996'),(.04,0,'e2cdb4'),
        (.37,8,'c3a59c'),(.48,16,'977575'),(.63,10,'ddc3af'),
        (.98,28,'bea299'),(1.36,62,'ac948c'),(1.8,148,'847079')]:
        col.append((.001*(x+f*min(10,x*.24)), .001*(h+w*f),
                    -.001*(depth-dz + 3*sin(x*.078+f)), stain))
    brow.append(col)
surface("Procession • corrugator", brow, False, (.62, 0, .35))
(root/'assets/anatomy.bin').write_bytes(archive)
