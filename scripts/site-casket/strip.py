import bpy, bmesh, math, random, sys
from mathutils import Vector, Matrix
random.seed(7)
bpy.ops.wm.read_factory_settings(use_empty=True)
S=bpy.context.scene
def mat(n,c,m,r,**k):
    x=bpy.data.materials.new(n);x.use_nodes=True;b=x.node_tree.nodes['Principled BSDF']
    b.inputs['Base Color'].default_value=(*c,1);b.inputs['Metallic'].default_value=m;b.inputs['Roughness'].default_value=r
    for a,v in k.items():b.inputs[a.replace('_',' ')].default_value=v
    return x
M={'gold':mat('gold',(.90,.64,.27),1,.24),'gold2':mat('gold2',(.74,.47,.17),1,.40),'enamel':mat('enamel',(.010,.035,.24),0,.20,Coat_Weight=1.0),
   'garnet':mat('garnet',(.13,.001,.006),0,.05,Coat_Weight=1.0),'velvet':mat('velvet',(.16,.012,.014),0,.95)}
PARTS={'body':[],'doorL':[],'doorR':[]};cur='body'
def reg(o,m,smooth=True):
    o.data.materials.clear();o.data.materials.append(M[m]);PARTS[cur].append(o)
    if o.type=='MESH':
        for p in o.data.polygons:p.use_smooth=smooth
    return o
def mesh(n,bm,m,smooth=True):
    d=bpy.data.meshes.new(n);bm.to_mesh(d);bm.free();o=bpy.data.objects.new(n,d);S.collection.objects.link(o);return reg(o,m,smooth)
def box(x0,x1,y0,y1,z0,z1,m='gold',bev=.012,seg=2):
    bm=bmesh.new();bmesh.ops.create_cube(bm,size=1)
    for v in bm.verts:v.co=Vector(((x0+x1)/2+v.co.x*(x1-x0),(y0+y1)/2+v.co.y*(y1-y0),(z0+z1)/2+v.co.z*(z1-z0)))
    if bev:bmesh.ops.bevel(bm,geom=bm.edges[:],offset=bev,segments=seg,profile=.6,affect='EDGES')
    return mesh('box',bm,m)
def lathe(prof,pos,m='gold',n=20,axis='Z',scale=1):
    bm=bmesh.new();rings=[]
    for r,z in prof:rings.append([bm.verts.new((max(r,.0004)*math.cos(2*math.pi*i/n),max(r,.0004)*math.sin(2*math.pi*i/n),z)) for i in range(n)])
    for a,b in zip(rings,rings[1:]):
        for i in range(n):bm.faces.new((a[i],a[(i+1)%n],b[(i+1)%n],b[i]))
    bm.faces.new(rings[0][::-1]);bm.faces.new(rings[-1])
    R=Matrix.Rotation(math.pi/2,4,'Y') if axis=='X' else Matrix.Rotation(-math.pi/2,4,'Y') if axis=='-X' else Matrix.Rotation(math.pi/2,4,'X') if axis=='-Y' else Matrix()
    bm.transform(Matrix.Translation(pos)@R@Matrix.Scale(scale,4));return mesh('lathe',bm,m)
def tomesh(o,m):
    d=o.evaluated_get(bpy.context.evaluated_depsgraph_get()).to_mesh().copy() if False else bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    n=bpy.data.objects.new(o.name,d);n.matrix_world=o.matrix_world.copy();S.collection.objects.link(n);bpy.data.objects.remove(o)
    n.data.transform(n.matrix_world);n.matrix_world=Matrix();return reg(n,m)
def plate(loops,y,th,m='gold',bev=.01,T=None):
    """2D outline(s) in XZ extruded along Y (holes allowed)"""
    c=bpy.data.curves.new('pl','CURVE');c.dimensions='2D';c.fill_mode='BOTH';c.extrude=th/2-bev;c.bevel_depth=bev;c.bevel_resolution=1
    for L in loops:
        s=c.splines.new('POLY');s.points.add(len(L)-1);s.use_cyclic_u=True
        for p,q in zip(s.points,L):p.co=(q[0],q[1],0,1)
    o=bpy.data.objects.new('pl',c);S.collection.objects.link(o)
    o.matrix_world=(T or Matrix())@Matrix.Translation((0,y,0))@Matrix.Rotation(math.pi/2,4,'X');bpy.context.view_layer.update();return tomesh(o,m)
def tube(paths,r,m='gold',T=None,cyc=False,res=2,taper=None):
    """3D wires; points (x,z[,y])"""
    c=bpy.data.curves.new('tb','CURVE');c.dimensions='3D';c.bevel_depth=r;c.bevel_resolution=res;c.use_fill_caps=True
    for L in paths:
        s=c.splines.new('POLY');s.points.add(len(L)-1);s.use_cyclic_u=cyc
        for i,(p,q) in enumerate(zip(s.points,L)):
            p.co=(q[0],q[2] if len(q)>2 else 0,q[1],1);p.radius=taper(i/(len(L)-1)) if taper else 1
    o=bpy.data.objects.new('tb',c);S.collection.objects.link(o);o.matrix_world=T or Matrix();bpy.context.view_layer.update();return tomesh(o,m)
def ball(pos,r,m='gold',sub=2,sc=(1,1,1),T=None):
    bm=bmesh.new();bmesh.ops.create_icosphere(bm,subdivisions=sub,radius=r)
    bm.transform((T or Matrix())@Matrix.Translation(pos)@Matrix.Diagonal((*sc,1)));return mesh('ball',bm,m)
def beads(a,b,n,r):
    a,b=Vector(a),Vector(b);bm=bmesh.new()
    for i in range(n):
        t=bmesh.ops.create_icosphere(bm,subdivisions=1,radius=r);bmesh.ops.translate(bm,verts=t['verts'],vec=a.lerp(b,(i+.5)/n))
    return mesh('beads',bm,'gold')
def P(T,x,z,y=0):return T@Vector((x,y,z))
def gem(T,rx,rz,dep=.55):
    """cabochon with bezel + bead ring; T: local plane XZ facing -Y"""
    bm=bmesh.new();bmesh.ops.create_uvsphere(bm,u_segments=28,v_segments=16,radius=1)
    bmesh.ops.delete(bm,geom=[v for v in bm.verts if v.co.y>.25],context='VERTS')
    bm.transform(T@Matrix.Diagonal((rx,min(rx,rz)*dep,rz,1)));mesh('gem',bm,'garnet')
    E=lambda k,n=36:[(rx*k*math.cos(2*math.pi*i/n),rz*k*math.sin(2*math.pi*i/n)) for i in range(n)]
    tube([E(1.05)],min(rx,rz)*.13,T=T,cyc=True)
    tube([E(1.42)],min(rx,rz)*.07,T=T,cyc=True,res=1)
    n=max(14,int(2*math.pi*(rx+rz)/2*1.24/(min(rx,rz)*.24)));bm=bmesh.new()
    for i in range(n):
        a=2*math.pi*i/n;t=bmesh.ops.create_icosphere(bm,subdivisions=1,radius=min(rx,rz)*.1);bmesh.ops.translate(bm,verts=t['verts'],vec=T@Vector((rx*1.24*math.cos(a),0,rz*1.24*math.sin(a))))
    mesh('gb',bm,'gold')
def spiral(x,z,a0,turn,size,ccw=1,n=34):
    """volute starting at x,z heading a0, curling in"""
    pts=[(x,z)];a=a0
    for i in range(n):
        t=i/n;step=size*(.16*(1-t)**1.15+.012);a+=ccw*turn*(.03+.115*t);pts.append((pts[-1][0]+math.cos(a)*step,pts[-1][1]+math.sin(a)*step))
    return pts
tap=lambda t:1.0-.62*t
def scrolls(T,C,sx=1,r=.0115,chain=True):
    """contained volutes: (cx,cz,R,startangle,dir); chained by curling stems"""
    st=[]
    for cx,cz,R,a0,d in C:
        pts=[]
        for i in range(44):
            t=i/43;rr=R*(1-t)**.85*.93+R*.07;a=a0+d*t*math.pi*3.1;pts.append((sx*(cx+rr*math.cos(a)),cz+rr*math.sin(a)))
        tube([pts],r*min(1.15,.55+R*4.5),T=T,taper=lambda t:1-.45*t);ball((pts[-1][0],-.004,pts[-1][1]),r*1.7,sub=1,T=T);st.append(pts[0])
        for k,q in((8,.9),(15,1.0)):
            p=pts[k];p2=pts[k+1];an=math.atan2(p2[1]-p[1],p2[0]-p[0]);leaf(T,p[0],p[1],an-d*sx*.9,R*.55*q,R*.17)
    if chain:
        for a,b in zip(st,st[1:]):
            mx,mz=(a[0]+b[0])/2,(a[1]+b[1])/2;ox,oz=(b[1]-a[1])*.18,-(b[0]-a[0])*.18
            tube([[((1-t)**2*a[0]+2*t*(1-t)*(mx+ox)+t*t*b[0],(1-t)**2*a[1]+2*t*(1-t)*(mz+oz)+t*t*b[1]) for t in[i/12 for i in range(13)]]],r*.9,T=T)
def leaf(T,x,z,ang,L,w):
    bm=bmesh.new();n=7;rows=[]
    for i in range(n+1):
        t=i/n;ww=w*math.sin(math.pi*min(1,t**.7))*(1-.25*t);h=.35*w*math.sin(math.pi*t)
        row=[]
        for s in(-1,-.5,0,.5,1):
            lx,lz=t*L,s*ww;px=x+lx*math.cos(ang)-lz*math.sin(ang);pz=z+lx*math.sin(ang)+lz*math.cos(ang)
            row.append(bm.verts.new(T@Vector((px,-(h*(1-.75*s*s)+(.25*w if s==0 else 0)*math.sin(math.pi*t))-.001,pz))))
        rows.append(row)
    for a,b in zip(rows,rows[1:]):
        for i in range(4):
            try:bm.faces.new((a[i],a[i+1],b[i+1],b[i]))
            except ValueError:pass
    bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]);mesh('leaf',bm,'gold')
def rinceau(T,x0,x1,z,h,n,r=.011):
    """running vine scroll between x0 and x1"""
    w=(x1-x0)/n;main=[(x0+(x1-x0)*i/60,z+h*.42*math.sin(i/60*n*math.pi)) for i in range(61)];tube([main],r*1.15,T=T)
    for k in range(n):
        s=1 if k%2==0 else -1;cx=x0+w*(k+.18)
        tube([spiral(cx,z+s*h*.22,s*.5,3.3,h*1.0,-s)],r,T=T,taper=tap)
        leaf(T,cx+w*.35,z+s*h*.40,s*1.0,h*.42,h*.12);leaf(T,cx+w*.1,z+s*h*.12,s*2.2,h*.32,h*.09)
I=Matrix()
def plane(o,n,up=(0,0,1)):
    """matrix whose -Y looks along n"""
    y=-Vector(n).normalized();z=(Vector(up)-y*Vector(up).dot(y)).normalized();x=y.cross(z);R=Matrix((x,y,z)).transposed().to_4x4();return Matrix.Translation(o)@R
def quatre(T,c,r,k=.0):
    cx,cz=c;out=[]
    for q in range(4):
        a=q*math.pi/2;ox,oz=cx+math.cos(a)*r*.52,cz+math.sin(a)*r*.52
        for i in range(11):
            b=a-math.pi*.62+math.pi*1.24*i/10;out.append((ox+math.cos(b)*r*.5,oz+math.sin(b)*r*.5))
    return out
def arch(hw,z0,zs,za,n=14):
    """closed pointed arch outline; circle arcs through (hw,zs)->(0,za)"""
    h=za-zs;R=(hw*hw+h*h)/(2*hw);c=hw-R;am=math.asin(h/R);right=[(c+R*math.cos(am*i/n),zs+R*math.sin(am*i/n)) for i in range(n+1)]
    return [(hw,z0)]+right+[(-x,z) for x,z in right[::-1][1:]]+[(-hw,z0)]

# tileable gilt and enamel band, 4 units long, .5 high
box(-3,3,.0,.06,-.25,.25,'enamel',0)
for s in(-1,1):
    tube([[(-3,s*.225),(3,s*.225)]],.026);tube([[(-3,s*.155),(3,s*.155)]],.010)
    beads((-3,-.012,s*.19),(3,-.012,s*.19),120,.017)
for k in range(-3,4):
    x=k*1.0;T=Matrix.Translation((x,-.01,0))
    tube([quatre(I,(0,0),.135)],.012,T=T,cyc=True);gem(T,.045,.058)
    for s in(-1,1):scrolls(T,[(.235,.05,.055,math.pi,-1),(.345,-.05,.055,math.pi/2,1),(.452,.045,.04,-math.pi/2,-1)],s,.010)
S.render.engine='CYCLES';p=bpy.context.preferences.addons['cycles'].preferences;p.compute_device_type='OPTIX';p.get_devices()
for d in p.devices:d.use=True
S.cycles.device='GPU';S.cycles.samples=128;S.cycles.use_denoising=True
w=bpy.data.worlds.new('w');S.world=w;w.use_nodes=True;nt=w.node_tree;g=nt.nodes.new('ShaderNodeTexGradient');c=nt.nodes.new('ShaderNodeTexCoord');mp=nt.nodes.new('ShaderNodeMapping');mp.inputs['Rotation'].default_value=(0,math.pi/2,0);r=nt.nodes.new('ShaderNodeValToRGB')
nt.links.new(c.outputs['Generated'],mp.inputs[0]);nt.links.new(mp.outputs[0],g.inputs[0]);nt.links.new(g.outputs[0],r.inputs[0]);nt.links.new(r.outputs[0],nt.nodes['Background'].inputs[0])
r.color_ramp.elements[0].color=(.55,.42,.28,1);r.color_ramp.elements[1].color=(.03,.03,.06,1);nt.nodes['Background'].inputs[1].default_value=.8
l=bpy.data.lights.new('s','SUN');l.energy=3.2;l.angle=.1;l.color=(1,.86,.66);o=bpy.data.objects.new('s',l);S.collection.objects.link(o);o.rotation_euler=(math.radians(38),0,0)
c=bpy.data.cameras.new('c');c.type='ORTHO';c.ortho_scale=2;o=bpy.data.objects.new('c',c);S.collection.objects.link(o);o.location=(0,-5,0);o.rotation_euler=(math.pi/2,0,0);S.camera=o
S.render.resolution_x=1600;S.render.resolution_y=400;S.view_settings.view_transform='AgX';S.view_settings.look='AgX - Medium High Contrast';S.render.filepath='C:/Projects/reliquary-3d/strip.png';bpy.ops.render.render(write_still=True)
