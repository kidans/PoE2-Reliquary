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
# ---- feet and plinth
for sx in(-1,1):
    for sy in(-1,1):
        T=Matrix.Translation((sx*1.2,sy*.70,0))
        prof=[(-.24,0),(.24,0),(.24,.05),(.20,.075),(.17,.14),(.20,.2),(-.20,.2),(-.17,.14),(-.20,.075),(-.24,.05)]
        plate([prof],0,.40,bev=.014,T=T)
box(-1.46,1.46,-.93,.93,.18,.255,bev=.016);box(-1.39,1.39,-.86,.86,.25,.315,'gold2',.01);box(-1.34,1.34,-.81,.81,.31,.365,bev=.014)
box(-.86,.86,-1.13,-.80,.18,.255,bev=.016);box(-.80,.80,-1.07,-.78,.25,.315,'gold2',.01);box(-.76,.76,-1.03,-.76,.31,.365,bev=.014)
plate([[(-.55,.0),(-.38,.0),(-.36,.06),(-.30,.12),(-.16,.15),(0,.115),(.16,.15),(.30,.12),(.36,.06),(.38,.0),(.55,.0),(.57,.2),(-.57,.2)]],-1.03,.08,bev=.012)
for sx in(-1,1):scrolls(Matrix.Translation((sx*1.2,-.905,0)),[(-.09,.10,.05,0,1),(.09,.10,.05,3.14,-1)],1,.012,False)
beads((-1.33,-.865,.283),(-.86,-.865,.283),14,.018);beads((.86,-.865,.283),(1.33,-.865,.283),14,.018);beads((-.80,-1.075,.283),(.80,-1.075,.283),46,.018)
for sx in(-1,1):beads((sx*1.395,-.82,.283),(sx*1.395,.82,.283),46,.018)
# ---- shell
W,D=1.25,.70
box(-W,W,D-.07,D,.36,1.44);box(-W,-W+.07,-D,D,.36,1.44);box(W-.07,W,-D,D,.36,1.44)
for sx in(-1,1):a,b=sorted((sx*.60,sx*W));box(a,b,-D,-D+.07,.36,1.44)
# interior liner
box(-.60,.60,.30,.34,.36,1.5,'velvet',0);box(-.62,-.58,-.80,.32,.36,1.5,'velvet',0);box(.58,.62,-.80,.32,.36,1.5,'velvet',0);box(-.60,.60,-.95,.32,.345,.372,'gold2',0);box(-.60,.60,-.80,.32,1.44,1.5,'velvet',0)
# ---- cornice
for z0,z1,e,m in((1.42,1.475,.05,'gold'),(1.47,1.53,.09,'gold2'),(1.525,1.58,.15,'gold')):
    box(-W-e,W+e,-.62,D+e,z0,z1,m,.012)
    for sx in(-1,1):a,b=sorted((sx*.62,sx*(W+e)));box(a,b,-D-e,-.60,z0,z1,m,.012)
for sx in(-1,1):beads((sx*.80,-D-.095,1.5),(sx*(W+.08),-D-.095,1.5),15,.019);beads((sx*(W+.095),-D-.06,1.5),(sx*(W+.095),D+.06,1.5),42,.019)
# ---- corner columns
col=[(.095,0),(.095,.03),(.075,.05),(.088,.075),(.07,.10),(.056,.13),(.054,.45),(.064,.47),(.072,.49),(.064,.51),(.054,.53),(.052,.86),(.066,.885),(.06,.905),(.078,.94),(.094,.985),(.094,1.03),(.08,1.06)]
for sx in(-1,1):
    for sy in(-1,1):lathe(col,(sx*W,sy*D,.36))
    # portal columns (doubled, taller)
    lathe([(r,z*1.02) for r,z in col],(sx*.66,-.93,.36));lathe([(r*.8,z*1.02) for r,z in col],(sx*.80,-.84,.36))
    pin=[(.10,0),(.10,.04),(.07,.06),(.085,.09),(.05,.15),(.058,.18),(.03,.30),(.044,.335),(.05,.365),(.03,.40),(.012,.43),(.0,.46)]
    lathe(pin,(sx*.68,-.93,1.44))
# ---- roof (hipped)
zb,zt,yb,yt,xb,xt=1.58,2.56,.80,.055,1.34,1.02
bm=bmesh.new();v=[bm.verts.new(p) for p in((-xb,-yb,zb),(xb,-yb,zb),(xb,yb,zb),(-xb,yb,zb),(-xt,-yt,zt),(xt,-yt,zt),(xt,yt,zt),(-xt,yt,zt))]
for f in((0,1,5,4),(1,2,6,5),(2,3,7,6),(3,0,4,7),(4,5,6,7),(3,2,1,0)):bm.faces.new([v[i] for i in f])
bmesh.ops.bevel(bm,geom=bm.edges[:],offset=.014,segments=2,affect='EDGES');mesh('roof',bm,'gold2')
V=lambda *a:Vector(a)
for sx in(-1,1):
    for sy in(-1,1):
        a,b=V(sx*xb,sy*yb,zb),V(sx*xt,sy*yt,zt);tube([[(a.lerp(b,i/8).x,a.lerp(b,i/8).z,a.lerp(b,i/8).y) for i in range(9)]],.034)
        for i in range(1,8):p=a.lerp(b,i/8);ball(p+V(sx*.02,sy*.03,.02),.032,sub=1)
fn=V(0,-(zt-zb),yb-yt).normalized()  # front slope normal
fn=V(0,-(zt-zb),(yb-yt)).normalized()
def slope(sy,x,t):
    c=V(x,sy*(yb+(yt-yb)*t),zb+(zt-zb)*t);n=V(0,sy*(zt-zb),(yb-yt));return plane(c+n.normalized()*.006,n)
Ls=math.hypot(zt-zb,yb-yt)
for sy in(-1,1):
    for sx in(-1,1):
        T=slope(sy,sx*.90,.40);gem(T,.095,.125);
        for k in range(6):
            a=math.pi/3*k+math.pi/6;leaf(T,math.cos(a)*.155,math.sin(a)*.20,a,.09,.034)
        T=slope(sy,0,.5);q=sx if sy<0 else sx
        # border and scrolls
        tr=lambda x,z:(x,z)
        x0,x1,xm=.52,1.23,.95;tube([[(sx*x0,-Ls*.44),(sx*x1,-Ls*.44),(sx*xm,Ls*.44),(sx*x0,Ls*.44)]],.014,T=T,cyc=True)
        scrolls(T,[(.66,-.40,.105,2.6,-1),(.90,-.43,.09,3.1,1),(1.12,-.40,.09,2.8,-1),(1.12,-.17,.075,-1.4,1),(1.06,.05,.085,-1.2,-1),(.90,.22,.10,-1.0,1),(.66,.09,.10,.2,-1),(.65,.33,.10,-1.4,1),(.86,.43,.075,3.2,-1)],sx)
        scrolls(T,[(.63,-.15,.075,0,1)],sx)
for sx in(-1,1):  # hip ends
    n=V(sx*(zt-zb),0,(xb-xt));T=plane(V(sx*(xb+xt)/2,0,(zb+zt)/2)+n.normalized()*.004,n);gem(plane(V(sx*(xb+(xt-xb)*.36),0,zb+(zt-zb)*.36)+n.normalized()*.006,n),.10,.13)
    for s in(-1,1):
        scrolls(T,[(.12,-.47,.085,0,1),(.34,-.45,.10,3.1,-1),(.54,-.44,.08,3.1,1),(.40,-.20,.10,-1.4,-1),(.33,.05,.09,-1.4,1),(.13,.17,.10,0,-1),(.11,.38,.075,-1.5,1)],s)
# ridge
lathe([(.0,-1.24),(.03,-1.235),(.055,-1.21),(.06,-1.18),(.035,-1.15),(.08,-1.12),(.095,-1.09),(.08,-1.05),(.066,-1.03),(.066,-.40),(.085,-.38),(.085,-.33),(.066,-.31),(.066,.31),(.085,.33),(.085,.38),(.066,.40),(.066,1.03),(.08,1.05),(.095,1.09),(.08,1.12),(.035,1.15),(.06,1.18),(.055,1.21),(.03,1.235),(0,1.24)],(0,0,2.60),axis='X',n=24)
for i in range(13):
    x=-.96+i*.16
    if abs(x)>.2:lathe([(.022,0),(.014,.03),(.026,.05),(.012,.075),(0,.10)],(x,0,2.655),n=10)
# ---- portal gable
hw,zs,za=.50,.80,1.41
gab=[(-.74,.36),(-.74,1.50),(0,2.44),(.74,1.50),(.74,.36)];hole=arch(hw,.36,zs,za)
plate([gab,hole],-.86,.12,'gold2',.012)
box(-.74,-.60,-.86,-.62,.36,1.5,'gold2',.0);box(.60,.74,-.86,-.62,.36,1.5,'gold2',.0)
# gable side roof back to main roof
bm=bmesh.new()
pts=[(-.74,1.50),(0,2.44),(.74,1.50)];f=[bm.verts.new((x,-.82,z)) for x,z in pts];b=[bm.verts.new((x,-.05,z)) for x,z in pts]
for i in(0,1):bm.faces.new((f[i],f[i+1],b[i+1],b[i]))
bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:]);mesh('gr',bm,'gold2',False)
Tf=Matrix.Translation((0,-.925,0))
for k,(o,r) in enumerate(((.0,.030),(.075,.013))):  # raking mouldings
    e=[(-.78+o*1.1,1.47),(0,2.50-o*1.6),(.78-o*1.1,1.47)];tube([[(e[0][0]+(e[1][0]-e[0][0])*i/10,e[0][1]+(e[1][1]-e[0][1])*i/10) for i in range(11)]+[(e[1][0]+(e[2][0]-e[1][0])*i/10,e[1][1]+(e[2][1]-e[1][1])*i/10) for i in range(1,11)]],r,T=Tf)
for sx in(-1,1):
    a,b=V(sx*.80,-.925,1.50),V(sx*.03,-.925,2.49)
    for i in range(1,8):  # crockets
        p=a.lerp(b,i/8.2);ang=math.atan2(.60,sx*1.0);leaf(Matrix.Translation((0,-.93,0)),p.x-sx*.01,p.z,ang+sx*.25,.13,.036);ball(p+V(sx*.075,-.01,.075),.026,sub=1)
# arch mouldings
A=lambda d:arch(hw+d,.38,zs,za+d*1.25)
for d,r in((.028,.020),(.075,.012),(.115,.018)):tube([A(d)],r,T=Tf)
arcpts=A(.052)[1:-1];bm=bmesh.new()
for x,z in arcpts:
    t=bmesh.ops.create_icosphere(bm,subdivisions=1,radius=.014);bmesh.ops.translate(bm,verts=t['verts'],vec=(x,-.93,z))
mesh('ab',bm,'gold')
# gable quatrefoil and scrolls
Tq=Matrix.Translation((0,-.925,1.86));plate([quatre(I,(0,0),.17)],0,.02,'enamel',.004,T=Tq);tube([quatre(I,(0,0),.182)],.017,T=Tq,cyc=True);tube([quatre(I,(0,0),.142)],.007,T=Matrix.Translation((0,-.012,0))@Tq,cyc=True,res=1)
gem(Matrix.Translation((0,-.94,1.86)),.052,.066)
for sx in(-1,1):
    scrolls(Tf,[(.085,2.17,.05,1.6,1),(.27,1.95,.065,1.6,-1),(.33,1.75,.075,1.6,1),(.52,1.57,.075,1.9,-1),(.33,1.56,.075,.2,1),(.16,1.63,.05,.2,-1)],sx,.010)
# finial: fleur-de-lis
Tl=Matrix.Translation((0,-.90,2.50));lathe([(.07,0),(.075,.03),(.04,.055),(.055,.085),(.026,.11),(.024,.15)],(0,-.90,2.48))
def petal(pts,w):tube([pts],w,T=Tl,taper=lambda t:.12+1.15*math.sin(math.pi*min(1,t*.97+.03))**.8,res=3)
petal([(0,.12+.36*i/12) for i in range(13)],.042)
for sx in(-1,1):petal([(sx*(.02+.15*math.sin(t*2.7)),.14+.27*t-.42*max(0,t-.5)**1.5) for t in[i/14 for i in range(15)]],.028)
tube([[(-.075,.17),(.075,.17)]],.018,T=Tl);ball((0,-.90,3.01),.022,sub=2)
# ---- flank and side panels
def panel(T,w,h,g):
    plate([[(-w,-h),(w,-h),(w,h),(-w,h)]],-.004,.02,'enamel',.003,T=T)
    tube([[(-w,-h),(w,-h),(w,h),(-w,h)]],.022,T=T,cyc=True);tube([[(-w*.86,-h*.93),(w*.86,-h*.93),(w*.86,h*.93),(-w*.86,h*.93)]],.007,T=Matrix.Translation(T.to_3x3()@V(0,-.012,0))@T,cyc=True,res=1)
    r=min(w,h)*.80;Tq=Matrix.Translation(T.to_3x3()@V(0,-.016,0))@T;tube([quatre(I,(0,0),r)],.016,T=Tq,cyc=True);tube([quatre(I,(0,0),r*.80)],.007,T=Tq,cyc=True,res=1);gem(Tq,r*.27,r*.36)
    rem=h*.90-r;R=min(w*.36,rem*.46);n=max(1,int(rem/(R*2.1)))
    for sx in(-1,1):
        for sz in(-1,1):
            C=[(w*.42,sz*(r+R*.9+k*R*2.1),R*.9,(math.pi*.5 if sz<0 else -math.pi*.5),(1 if (k%2==0)==(sz>0) else -1)) for k in range(n)]
            scrolls(Tq,C,sx,.009)
for sx in(-1,1):
    panel(plane((sx*1.02,-D-.006,.90),(0,-1,0)),.145,.42,1)
    for y in(-.34,.34):panel(plane((sx*(W+.006),y,.90),(sx,0,0)),.24,.42,1)
for x in(-.8,0,.8):panel(plane((x,D+.006,.90),(0,1,0)),.32,.42,1)
# ---- doors
def door(name,sx):
    global cur;cur=name;g=.006
    full=arch(hw-.012,.375,zs,za-.014,16);half=[p for p in full if p[0]*sx>=g]
    zt=max(z for x,z in full);half=([(sx*g,.375)]+sorted([p for p in half],key=lambda p:0) if False else half)
    half=[(x,z) for x,z in full if x*sx>g];
    if sx>0:poly=half+[(g,zt-.008),(g,.375)]
    else:poly=[(-g,.375),(-g,zt-.008)]+half
    T=Matrix.Translation((0,-.885,0));cx=sum(p[0] for p in poly)/len(poly);cz=.86
    plate([poly],0,.045,'gold2',.006,T=T)
    sh=lambda k,kz:[(sx*.24+(x-sx*.24)*k,.87+(z-.87)*kz) for x,z in poly]
    plate([sh(.80,.90)],-.022,.012,'enamel',.002,T=T);F=Matrix.Translation((0,-.915,0))
    tube([sh(.965,.982)],.018,T=F,cyc=True);tube([sh(.82,.91)],.009,T=F,cyc=True,res=1)
    # lancet tracery
    for x0 in(.15,.33):
        tp=1.10 if x0<.2 else .92
        a=arch(.082,.46,tp-.13,tp,8);tube([[(sx*x0+x,z) for x,z in a]],.0105,T=F,cyc=True)
        b=arch(.055,.485,tp-.17,tp-.05,8);tube([[(sx*x0+x,z) for x,z in b]],.005,T=F,cyc=True,res=1);ball((sx*x0,-.92,.60),.022,sub=1);leaf(F,sx*x0,.62,math.pi/2,.13,.026)
    scrolls(F,[(.09,1.19,.05,-1.5,1),(.21,1.09,.055,1.7,-1)],sx,.009)
    for z in(.52,.86):  # hinges
        lathe([(.026,-.055),(.03,-.045),(.022,-.03),(.022,.03),(.03,.045),(.026,.055)],(sx*(hw-.012),-.925,z),n=12)
        tube([[(sx*(hw-.02),z),(sx*.36,z)]],.013,T=F);leaf(F,sx*.37,z,0 if sx<0 else math.pi,.11,.03)
    if sx<0:  # medallion rides the left leaf
        Tm=Matrix.Translation((0,-.955,.86))
        lathe([(.0,0),(.17,0),(.19,.008),(.19,.028),(.16,.036),(0,.04)],(0,-.918,.86),axis='-Y',n=36,m='gold2')
        for k in range(12):
            a=2*math.pi*k/12;leaf(Tm,math.cos(a)*.085,math.sin(a)*.115,a,.17 if k%2 else .13,.036)
        gem(Matrix.Translation((0,-.012,0))@Tm,.074,.115,.7)
    else:
        lathe([(.034,0),(.034,.012),(.014,.02),(.014,.035),(.03,.05),(.03,.066),(.012,.078),(0,.08)],(.235,-.905,.86),axis='-Y',n=16)
    cur='body'
door('doorL',-1);door('doorR',1)
# ---- join
piv={'body':(0,0,0),'doorL':(-hw+.012,-.925,0),'doorR':(hw-.012,-.925,0)}
for n,L in PARTS.items():
    bpy.ops.object.select_all(action='DESELECT')
    for o in L:o.select_set(True)
    bpy.context.view_layer.objects.active=L[0];bpy.ops.object.join();o=bpy.context.object;o.name=n;o.data.name=n
    p=Vector(piv[n]);o.data.transform(Matrix.Translation(-p));o.location=p
    bpy.ops.object.shade_auto_smooth(angle=math.radians(38)) if hasattr(bpy.ops.object,'shade_auto_smooth') else None
    for m in list(o.modifiers):bpy.ops.object.modifier_apply(modifier=m.name)
    print('PART',n,len(o.data.vertices),sum(len(p.vertices)-2 for p in o.data.polygons),[m.name for m in o.data.materials])
#THEWORD
c=bpy.data.curves.new('word','FONT');c.body='RELIQUARY';c.space_character=1.26;c.font=bpy.data.fonts.load('C:/Projects/reliquary-3d/fonts/Grenze-SemiBold.ttf');c.size=2;c.extrude=.05;c.bevel_depth=.012;c.bevel_resolution=1;c.resolution_u=5;c.align_x='CENTER'
o=bpy.data.objects.new('word',c);S.collection.objects.link(o);o.rotation_euler.x=math.pi/2;bpy.context.view_layer.update()
d=bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()));d.transform(o.matrix_world);bpy.data.objects.remove(o)
xs=[v.co.x for v in d.vertices];zs=[v.co.z for v in d.vertices];cx,cz,w=(min(xs)+max(xs))/2,(min(zs)+max(zs))/2,max(xs)-min(xs)
d.transform(Matrix.Scale(1/w,4)@Matrix.Translation((-cx,0,-cz)));n=bpy.data.objects.new('word',d);S.collection.objects.link(n);d.materials.clear();d.materials.append(mat('ivory',(.9,.85,.72),0,.5));print('WORD aspect',(max(zs)-min(zs))/w,len(d.vertices))
bpy.ops.wm.save_as_mainfile(filepath='C:/Projects/reliquary-3d/reliquary.blend')
