import bpy,bmesh
S=bpy.context.scene;S.render.engine='CYCLES';p=bpy.context.preferences.addons['cycles'].preferences;p.compute_device_type='OPTIX';p.get_devices()
for d in p.devices:d.use=True
S.cycles.device='GPU';S.cycles.samples=96
w=bpy.data.worlds.new('w');S.world=w;w.light_settings.distance=.55
O=[bpy.data.objects[n] for n in('body','doorL','doorR')]
for o in O:
    bm=bmesh.new();bm.from_mesh(o.data)
    for L in(.30,.16,.10):
        fs=[f for f in bm.faces if f.calc_area()>.0035 and max(e.calc_length() for e in f.edges)>L]
        es=list({e for f in fs for e in f.edges if e.calc_length()>L})
        bmesh.ops.subdivide_edges(bm,edges=es,cuts=1);bmesh.ops.triangulate(bm,faces=[f for f in bm.faces if len(f.verts)>4])
    bm.to_mesh(o.data);bm.free()
    a=o.data.color_attributes.new('ao','BYTE_COLOR','POINT');o.data.color_attributes.active_color=a;o.data.color_attributes.render_color_index=0
bpy.data.objects['word'].hide_render=True
S.render.bake.target='VERTEX_COLORS'
D=bpy.data.objects
for o in O:
    # doors are baked slightly open and body with doors hidden, so nothing is black once they move
    for q in O:q.hide_render=False
    if o.name=='body':D['doorL'].hide_render=D['doorR'].hide_render=True
    else:
        for q in O:q.hide_render=q is not o
    bpy.ops.object.select_all(action='DESELECT');o.select_set(True);bpy.context.view_layer.objects.active=o
    bpy.ops.object.bake(type='AO');print('PART',o.name,len(o.data.vertices),sum(len(f.vertices)-2 for f in o.data.polygons))
for q in O:q.hide_render=False
bpy.ops.object.select_all(action='DESELECT')
for o in O:o.select_set(True)
D['word'].select_set(True);D['word'].hide_render=False
bpy.ops.export_scene.gltf(filepath='C:/Projects/reliquary-3d/raw.glb',use_selection=True,export_texcoords=False,export_vertex_color='ACTIVE',export_apply=False,export_yup=True)
