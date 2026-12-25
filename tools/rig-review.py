"""Render the high-detail snapshots in Blender 5.2, in a disposable scene.

cargo test --offline export_rigs -- --ignored
blender --background --factory-startup --python tools/rig-review.py

Run the same script using runpy.run_path in Blender MCP background mode.
To render just one plate, pass init_globals={"SHEETS": ["detail-37"]}.
The new portrait/profile plates are detail-37, detail-41 and detail-45.
Each character is independently framed. Refer to measurements.json for
absolute dimensions in metres and any non-finite or degenerate triangles.
"""
from pathlib import Path
from math import pi, sin, cos
import json
import bpy
from mathutils import Vector
import numpy as np

folder = Path(__file__).resolve().parents[1] / "target/sculpt"
names = ("Walker Runner Brute Spider Leaper Spitter Screamer Bulwark Bloater Reaper "
         "Warden Medic Crusher Ghost Undertow Widow Director Furnace Ringmaster Harrier "
         "Mantis Mourner Ram Matron Bellman Seraph Maw Procession Hound Rin "
         "Hart Lure Choir Hush Medusa Crooked").split() + ["Rat King"]
names += "Vesper Ossuary Muzzle Bisque Auntie Brood Tenant Pall Pelt Skim Knell Slicker".split()
names += "Porter Baggage Brocade Voyeur Linen Drain Lullaby Operator Threshold Heir".split()
portraits = {
    int(row[0]): (row[1:4], row[4])
    for row in np.loadtxt(folder / "portraits.txt", dtype="f", ndmin=2)
}
if set(portraits) != set(range(37, len(names))):
    raise ValueError("Run export_rigs again to refresh the portrait axes")
fmt = np.dtype([("p","<3f"),("n","<3f"),("rgb","4u1"),("data","<4f")])
assert fmt.itemsize == 44


def obj(name, data):
    ob = bpy.data.objects.new(name, data)
    scene.collection.objects.link(ob)
    return ob


def stage():
    sc = bpy.data.scenes.new("Last Service • Figure study")
    sc.render.engine = "CYCLES"
    sc.cycles.samples = 7
    sc.cycles.max_bounces = 1
    sc.cycles.use_denoising = True
    sc.render.image_settings.file_format = 'PNG'
    sc.render.resolution_percentage = 100
    sc.view_settings.view_transform = 'AgX'
    sc.view_settings.look = 'AgX - Medium High Contrast'
    sc.world = bpy.data.worlds.new('Slate')
    sc.world.node_tree.nodes.get('Background').inputs[0].default_value = (.025,.035,.064,1)
    return sc


def enamel():
    mat = bpy.data.materials.new("Vertex pigment")
    nt = mat.node_tree
    bs = nt.nodes.get("Principled BSDF")
    attr = nt.nodes.new("ShaderNodeVertexColor")
    attr.layer_name = "Pigment"
    nt.links.new(attr.outputs["Color"],bs.inputs["Base Color"])
    nt.links.new(attr.outputs["Color"],bs.inputs["Emission Color"])
    nt.links.new(attr.outputs["Alpha"],bs.inputs["Emission Strength"])
    opacity = nt.nodes.new("ShaderNodeAttribute")
    opacity.attribute_name = "Opacity"
    nt.links.new(opacity.outputs["Fac"],bs.inputs["Alpha"])
    bs.inputs["Roughness"].default_value = .51
    bs.inputs["Specular IOR Level"].default_value = .25
    return mat


def light(direction, power, color):
    sun = bpy.data.lights.new('Silhouette',type='SUN')
    sun.energy, sun.color, sun.angle = power, color, .21
    ob = obj('Lamp',sun)
    ob.rotation_euler = Vector(direction).to_track_quat('-Z','Y').to_euler()


def label(text, x, z):
    data = bpy.data.curves.new(text,'FONT')
    data.body = text
    data.size = .081
    data.align_x = "CENTER"
    data.materials.append(ink)
    tag = obj(text,data)
    tag.rotation_euler.x = pi/2
    tag.location = (x,-3,z)
    tag.visible_shadow = False


def load(index):
    path = folder / f"{index:02d}.mesh"
    if path.stat().st_size % (3*fmt.itemsize):
        raise ValueError(f"Incomplete triangle in {path}")
    buf = np.fromfile(path,dtype=fmt)
    finite = np.logical_and.reduce([np.isfinite(buf[k]).all(axis=1) for k in ("p","n","data")])
    buf = buf[finite.reshape(-1,3).all(axis=1).repeat(3)]
    if len(buf) == 0:
        raise ValueError(f"No finite triangles in {path}")
    xyz = buf["p"]
    A,B,C = xyz.reshape(-1,3,3).transpose(1,0,2)
    area = np.linalg.norm(np.cross(B-A,C-A),axis=1)
    report[names[index]] = dict(
        tris=len(area), bad_vertices=int((~finite).sum()),
        degenerate=int((area<1e-10).sum()),
        zero_normals=int((np.linalg.norm(buf["n"],axis=1)<1e-6).sum()),
        size=[round(float(d),4) for d in np.ptp(xyz,axis=0)],
        base=round(float(xyz[:,1].min()),4),
    )
    # Keep the raw engine diagnostics above. Omit coincident seam faces
    # from editable Blender objects and repair missing corner normals.
    good = area >= 1e-10
    buf = buf[good.repeat(3)]
    empty = np.linalg.norm(buf["n"], axis=1) < 1e-6
    if empty.any():
        face_normal = np.cross(B[good] - A[good], C[good] - A[good]) / area[good, None]
        buf["n"][empty] = face_normal.repeat(3, axis=0)[empty]
    return buf


def clip(triangles, axis, sign, limit):
    # Cut only the contact sheet copies. Keep UV-independent vertex lighting
    # continuous across new edges, including large faces of shields and coats.
    inside = triangles[:,:,axis] * sign <= limit
    full = inside.all(axis=1)
    cut = []
    for tri, mask in zip(triangles[~full & inside.any(axis=1)],inside[~full & inside.any(axis=1)]):
        poly = []
        for i, b in enumerate(tri):
            a = tri[i-1]
            if mask[i-1] != mask[i]:
                u = (sign*limit-a[axis]) / (b[axis]-a[axis])
                poly.append(a + u*(b-a))
            if mask[i]:
                poly.append(b)
        for i in range(2,len(poly)):
            cut.append((poly[0],poly[i-1],poly[i]))
    return np.concatenate([triangles[full],np.array(cut,dtype='f').reshape(-1,3,triangles.shape[2])])


def figure(index, x, z, crop=False, angle=None, caption=None):
    buf = raws[index]
    # The Sapphire figures face -Z. Rotate to face the camera, then turn 29 degrees.
    a = pi + (angle if angle is not None else (.5 if not crop else -.42))
    matrix = np.array(((cos(a),sin(a),0),(0,0,1),(sin(a),-cos(a),0)),dtype='f')
    # Read the expression on Skim's upper surface and the mouth in Knell's palm.
    tilt = {46: .40, 47: .18}.get(index, 0.)
    if tilt:
        matrix = matrix @ np.array(((1,0,0),(0,cos(tilt),-sin(tilt)),(0,sin(tilt),cos(tilt))), dtype='f')
    p = buf["p"] @ matrix
    n = buf["n"] @ matrix
    low, high = p.min(axis=0), p.max(axis=0)
    h = high[2]-low[2]
    center = (high+low)*.5
    scale = min(1.15/h,.95/(high[0]-low[0]))
    if crop and index in portraits:
        pivot, span = portraits[index]
        center = pivot @ matrix
        scale = 1.4 / span
    elif crop:
        # The Harrier's wingtips, the Furnace stacks and the Ringmaster's
        # hat extend well above the face. Set the portrait axis per character.
        fraction = {2:.744, 4:.76, 6:.77, 10:.78, 11:.765, 15:.75, 17:.705,
                    18:.705, 19:.627, 20:.695, 21:.77, 25:.754, 27:.752,
                    28:.758, 29:.875, 30:.69, 31:.477, 32:.827,
                    33:.645, 34:.775, 35:.325, 36:.792}.get(index,.815)
        center[2] = low[2]+h*fraction
        scale = {29:3.92, 31:1.87, 32:2.21, 33:1.94, 34:1.92, 35:2.40, 36:2.31}.get(index,2.86)/h
        center[0] = np.median(p[abs(p[:,2]-center[2])<h*.105,0])
        if index in (0,1,3,4,7,9,13,14,25,26,27):
            center[0] = np.median(p[p[:,2]>high[2]-h*.27,0])
        if index == 19:
            center[0] = -.20
        center[0] = {30:-.42, 31:-.2, 33:-.29, 34:-.34, 35:-.32}.get(index,center[0])
    p = (p-center)*scale
    colors = (buf["rgb"].astype("f")/255)**2.2
    opacity = buf["rgb"][:,3].astype("f")/255
    colors[:,3] = np.clip(buf["data"][:,0],.08,2.0)
    if crop:
        faces = np.column_stack((p,n,colors,opacity)).reshape(-1,3,11)
        for axis, limit in [(0,.485),(2,.57)]:
            for side in (-1,1):
                faces = clip(faces,axis,side,limit)
        p, n, colors, opacity = np.split(faces.reshape(-1,11),[3,6,10],axis=1)
    mesh = bpy.data.meshes.new(names[index])
    size = len(p)
    mesh.vertices.add(size)
    mesh.vertices.foreach_set("co",p.ravel())
    mesh.loops.add(size)
    mesh.loops.foreach_set("vertex_index",np.arange(size,dtype=np.int32))
    mesh.polygons.add(size//3)
    mesh.polygons.foreach_set("loop_start",np.arange(0,size,3,dtype=np.int32))
    mesh.polygons.foreach_set("use_smooth",np.ones(size//3,dtype=bool))
    mesh.update()
    mesh.normals_split_custom_set_from_vertices(n.tolist())
    layer = mesh.color_attributes.new(name="Pigment",domain="POINT",type="FLOAT_COLOR")
    layer.data.foreach_set("color",colors.ravel())
    mesh.attributes.new("Opacity","FLOAT","POINT").data.foreach_set("value",opacity.ravel())
    mesh.materials.append(paint)
    actor = obj(names[index],mesh)
    actor.location = (x,0,z+.05)
    label(caption or f"{index:02d}    {names[index].upper()}",x,z-.612)


def sheet(prefix, indices, columns, detail=False, pixels=410, studies=None):
    if globals().get('SHEETS') and prefix not in SHEETS:
        return
    rows = (len(indices)+columns-1)//columns
    w, h = columns*1.04, rows*1.4
    scene.render.resolution_x = int(w*pixels)
    scene.render.resolution_y = int(h*pixels)
    cam.ortho_scale = max(w,h)
    for i,index in enumerate(indices):
        in_row = min(columns, len(indices) - (i//columns)*columns)
        x = 1.04*(i%columns+.5-in_row/2)
        z = h/2-1.4*(i//columns+.5)
        if studies is None:
            figure(index,x,z,detail)
        else:
            figure(index,x,z,*studies[i])
    scene.render.filepath = str(folder / (prefix+".png"))
    bpy.ops.render.render(scene=scene.name,write_still=True)
    # The plates can contain millions of unindexed vertices. Release each
    # plate's private copies before building the next one in this scene.
    copies = [ob for ob in scene.objects if ob.type in ('MESH','FONT')]
    bpy.data.batch_remove(ids=copies + [ob.data for ob in copies])


if not bpy.app.background:
    raise RuntimeError("Use a disposable background process for character review")

report = {}
raws = [load(i) for i in range(len(names))]
(folder / "measurements.json").write_text(json.dumps(report,indent=2))
scene = stage()
cam = bpy.data.cameras.new('Parallel projection')
cam.type = 'ORTHO'
scene.camera = obj('Observer',cam)
scene.camera.location = (0,-12,0)
scene.camera.rotation_euler.x = pi/2
paint = enamel()
ink = bpy.data.materials.new("Caption")
ink.node_tree.nodes.get('Principled BSDF').inputs["Base Color"].default_value = (.76,.8,.89,1)
light((.75,1,-.81),4.3,(1,.89,.76))
light((-.58,1,-.14),1.9,(.56,.77,1))
light((-.73,-1,-.58),5.4,(.58,.87,1))
sheet("cast",range(len(names)),7,pixels=380)
for start in range(0,30,10):
    sheet(f"detail-{start:02d}",range(start,start+10),5,True,pixels=500)
sheet("detail-30",[30,31,32]*2,3,pixels=640,studies=[
    (crop, angle, f"{i:02d}    {names[i].upper()}")
    for crop,angle in [(True,-.42),(False,1.06)]
    for i in (30,31,32)
])
for start in range(33, len(names), 4):
    group = list(range(start, min(start + 4,len(names))))
    sheet(f"detail-{start}", group * 2, len(group), pixels=590, studies=[
        (True, -.42 if i < 37 else -.21, f"{i:02d}    {names[i].upper()}")
        for i in group
    ] + [(False, 1.06, f"{i:02d}    {names[i].upper()}") for i in group])
sheet("rin", [29]*6, 3, pixels=680, studies=[
    (False,.45,"RIN    /    FRONT"), (False,1.57,"PROFILE"), (False,2.71,"REAR"),
    (True,.03,"PORTRAIT"), (True,-.76,"THREE-QUARTER"), (True,2.48,"HAIR"),
])
