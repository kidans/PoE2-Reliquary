import bpy,math,sys
from mathutils import Vector
kind=sys.argv[-1];open_=105;spp=128;banner=kind=='banner';W,H=(2560,720) if banner else (2560,1280)
S=bpy.context.scene;S.render.engine='CYCLES';p=bpy.context.preferences.addons['cycles'].preferences;p.compute_device_type='OPTIX';p.get_devices()
for d in p.devices:d.use=True
S.cycles.device='GPU';S.cycles.samples=spp;S.cycles.use_denoising=True
D=bpy.data.objects;D['doorL'].rotation_euler.z=-math.radians(open_);D['doorR'].rotation_euler.z=math.radians(open_)
w=bpy.data.worlds.new('w');S.world=w;w.use_nodes=True;w.node_tree.nodes['Background'].inputs[0].default_value=(.0075,.020,.125,1)
def area(loc,size,e,c,t=(0,0,1.4)):
    l=bpy.data.lights.new('a','AREA');l.size=size;l.energy=e;l.color=c;o=D.new('a',l);S.collection.objects.link(o);o.location=loc;o.rotation_euler=(Vector(t)-Vector(loc)).to_track_quat('-Z','Y').to_euler()
area((-4,-4.5,4.5),2.5,420,(1,.80,.55));area((4.5,-3,2.2),1.4,200,(1,.55,.26));area((1,4,5),3,500,(.62,.74,1));area((0,-6,1.2),4,70,(1,.86,.7))
if open_:
    l=bpy.data.lights.new('in','POINT');l.energy=30;l.color=(1,.6,.25);l.shadow_soft_size=.15;o=D.new('in',l);S.collection.objects.link(o);o.location=(0,-.25,1.0)
bpy.ops.mesh.primitive_plane_add(size=200);g=bpy.context.object;m=bpy.data.materials.new('g');m.use_nodes=True;b=m.node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(.0075,.020,.125,1);b.inputs['Roughness'].default_value=.30;g.data.materials.append(m)
nt=m.node_tree;gc=nt.nodes.new('ShaderNodeNewGeometry');ln=nt.nodes.new('ShaderNodeVectorMath');ln.operation='LENGTH';mr=nt.nodes.new('ShaderNodeMapRange');mr.interpolation_type='SMOOTHERSTEP';mr.inputs[1].default_value=2.2;mr.inputs[2].default_value=7.5;tr=nt.nodes.new('ShaderNodeBsdfTransparent');mx=nt.nodes.new('ShaderNodeMixShader');out_=nt.nodes['Material Output']
nt.links.new(gc.outputs['Position'],ln.inputs[0]);nt.links.new(ln.outputs['Value'],mr.inputs[0]);nt.links.new(mr.outputs[0],mx.inputs[0]);nt.links.new(b.outputs[0],mx.inputs[1]);nt.links.new(tr.outputs[0],mx.inputs[2]);nt.links.new(mx.outputs[0],out_.inputs[0])

from mathutils import Matrix
cx=4.0 if banner else 0;e=D.new('e',None);S.collection.objects.link(e)
for n in('body','doorL','doorR'):D[n].parent=e
for o in list(S.objects):
    if o.type=='LIGHT':
        if o.data.type=='POINT':o.parent=e
        else:o.location.x+=cx
e.rotation_euler.z=math.radians(16 if banner else 14);e.location.x=cx
w=D['word'];w.hide_render=False;s=6.9 if banner else 8.5;w.scale=(s,s,s);w.location=(-2.15,0,2.12) if banner else (0,1.3,3.83)
b=w.data.materials[0].node_tree.nodes['Principled BSDF'];b.inputs['Base Color'].default_value=(.95,.90,.78,1);b.inputs['Emission Color'].default_value=(.95,.88,.74,1);b.inputs['Emission Strength'].default_value=.22
if banner:area((-3,-7,5),4,420,(1,.9,.76),(-2.2,0,2))
else:area((0,-8,6),5,420,(1,.9,.76),(0,1.3,3.8))
mr.inputs[1].default_value=3.0;mr.inputs[2].default_value=9
c=bpy.data.cameras.new('c');c.lens=70;c.clip_end=200;o=D.new('c',c);S.collection.objects.link(o);r=23.6 if banner else 19.6;tz=1.5 if banner else 2.06;o.location=(0,-r,tz+1.1);o.rotation_euler=(Vector((0,0,tz))-o.location).to_track_quat('-Z','Y').to_euler();S.camera=o
S.render.resolution_x=W;S.render.resolution_y=H;S.view_settings.view_transform='AgX';S.view_settings.look='AgX - Medium High Contrast';S.render.filepath=f'C:/Projects/reliquary-3d/{kind}_raw.png';bpy.ops.render.render(write_still=True)
