import bpy,math,sys
from mathutils import Vector
a=sys.argv[sys.argv.index('--')+1:];out,az,open_,spp,W,H=a[0],float(a[1]),float(a[2]),int(a[3]),int(a[4]),int(a[5])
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
c=bpy.data.cameras.new('c');c.lens=70;c.shift_x=-.20;c.shift_y=.03;D['word'].hide_render=True;o=D.new('c',c);S.collection.objects.link(o);r=15.2;z=2.5;o.location=(r*math.sin(math.radians(az)),-r*math.cos(math.radians(az)),z);o.rotation_euler=(Vector((0,0,1.52))-o.location).to_track_quat('-Z','Y').to_euler();S.camera=o
S.render.resolution_x=W;S.render.resolution_y=H;S.view_settings.view_transform='AgX';S.view_settings.look='AgX - Medium High Contrast';S.render.filepath=out;bpy.ops.render.render(write_still=True)
