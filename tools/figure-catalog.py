"""Export posed meshes, labels, lights and cameras for offline Blender review.

Run in a clean Blender background file after the export_rigs test. Optional
global OUTPUT specifies a new .blend file. Existing files are left alone.
"""
from pathlib import Path
import runpy
import bpy
from mathutils import Quaternion
from math import pi

root = Path(__file__).resolve().parents[1]
path = Path(globals().get("OUTPUT",root/"Last Service - Cast.blend"))
if path.exists():
    raise FileExistsError(path)
if not bpy.app.background or any(scene.objects for scene in bpy.data.scenes):
    raise RuntimeError("Use an empty, disposable background file")
catalog = runpy.run_path(str(root/"tools/rig-review.py"),init_globals={"SHEETS":["measurements"]})
scene = catalog["scene"]
scene.name = "Last Service | Cast studies"
scene.render.resolution_x = 2800
scene.render.resolution_y = 4846
scene.render.filepath = "//cast.png"
scene.camera.name = "All figures"
scene.camera.data.ortho_scale = 12.95
# These studies normalize each silhouette for comparison. The actual lengths
# in metres are kept on the mesh for blocking scenes at the engine scale.
names = catalog["names"]
groups = {}
for idx,name in enumerate(names):
    x,z = ((idx%7)-(min(7,len(names)-idx//7*7)-1)/2)*1.04,(4-(idx//7))*1.4
    caption = f"{idx:02d}    {name.upper()}"
    catalog["figure"](idx,x,z,False,None,caption)
    group = "Hotel guests" if idx>=49 else "District hunters" if idx>=37 else "Rin" if idx==29 else "Visitors" if idx>=25 else "Infected"
    if group not in groups:
        groups[group] = bpy.data.collections.new(group)
        scene.collection.children.link(groups[group])
    actor=scene.objects[name]
    actor['game_dimensions_metres'] = catalog["report"][name]["size"]
    # The contact sheet predates the Hound moving ahead of Seraph in the book.
    case = idx+1 if idx<25 else idx+2 if idx<28 else 26 if idx==28 else idx
    actor["case"] = "Rin" if idx==29 else str(case)
    for ob in (actor,scene.objects[caption]):
        groups[group].objects.link(ob)
        scene.collection.objects.unlink(ob)
    actor.data.color_attributes.active_color=actor.data.color_attributes['Pigment']
    actor.data.color_attributes.render_color_index=0
for window in bpy.context.window_manager.windows:
    window.scene=scene
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type=='VIEW_3D':
            view=area.spaces.active
            view.overlay.show_overlays=False
            view.shading.type='SOLID'
            view.shading.color_type='VERTEX'
            view.shading.background_type='WORLD'
            view.region_3d.view_rotation=Quaternion((1,0,0),pi/2)
            view.region_3d.view_perspective='ORTHO'
            view.region_3d.view_distance=9.
            view.region_3d.view_location=(0.,0.,0.)
bpy.ops.wm.save_as_mainfile(filepath=str(path),compress=True,copy=True)
