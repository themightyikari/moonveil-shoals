"""Blender 4.5, run headless with -- <Pine Study output> <woodland library> <game/assets/woodland>."""
import bpy as b
import bmesh
from mathutils import Vector
from pathlib import Path
import struct, sys
pine, forest, out = map(Path, sys.argv[sys.argv.index('--') + 1:])
b.ops.wm.read_factory_settings(use_empty=True)

def read(path):
    old=set(b.context.scene.objects)
    b.ops.import_scene.gltf(filepath=str(path))
    b.context.view_layer.update()
    return sorted((ob for ob in set(b.context.scene.objects)-old if ob.type=='MESH'),key=lambda ob:ob.name)

def floats(*args):return struct.pack('<'+'f'*len(args),*args)
def xyz(p):return p.x,p.z,-p.y
def pack(shapes,layer=-1,ratio=1):
    vertices=bytearray()
    refs={}
    indices=[]
    dg=b.context.evaluated_depsgraph_get()
    for ob in shapes:
        if ratio<1:
            mod=ob.modifiers.new('Detail reduction','DECIMATE')
            mod.ratio=ratio
        b.context.view_layer.update()
        obj=ob.evaluated_get(dg)
        m=obj.data
        transform=obj.matrix_world
        normal=transform.to_3x3().inverted().transposed()
        uv=m.uv_layers.active
        for f in m.loop_triangles:
            slot=layer
            color=1.
            if slot<0:
                material=m.materials[f.material_index]
                name=material.name.split('.')[0]
                if name.startswith("Whorl"):slot=40+int(name[-1])
                elif name.startswith("Far silhouette"):slot=48+int(name[-1])
                elif name.startswith("knotted"):slot=44
                else:slot=63;color=material.diffuse_color[0]
                if slot in [40,41,42,48,49]:
                    color=.62 if slot>=48 else (.74 if len(shapes)==3 else 1.)
            for loop in f.loops:
                v=m.vertices[m.loops[loop].vertex_index]
                p=transform@v.co
                if layer>=0:p=(p-pivot)/diameter
                n=normal@m.corner_normals[loop].vector
                u,w=uv.data[loop].uv if uv else [0.,0.]
                data=floats(*xyz(p),*xyz(n.normalized()),u,1.-w,slot,color)
                if data not in refs:
                    refs[data]=len(refs)
                    vertices.extend(data)
                indices.append(refs[data])
        if ratio<1:ob.modifiers.remove(mod)
    dst.write(struct.pack('<II',len(refs),len(indices)))
    dst.write(vertices);dst.write(struct.pack('<'+'I'*len(indices),*indices))
    print('MESH',shapes[0].name,layer,len(refs),len(indices)//3,flush=True)
with (out/'stands.bin').open('wb') as dst:
    for name in ['near','mid','far']:
        pack(read(pine/('Pine-'+name+'.glb')))
    for name,layer in [('rock_moss_set_02',50),('tree_stump_01',52),('tree_stump_02',54),('dead_tree_trunk',56),('dry_branches_medium_01',58)]:
        for ob in read(forest/name/(name+'_1k.gltf')):
            bounds=[ob.matrix_world@Vector(x) for x in ob.bound_box]
            pivot=sum(bounds,Vector())/8
            pivot.z=min(x.z for x in bounds)
            diameter=max((bounds[i]-bounds[j]).length for i in range(8) for j in range(i))
            # glTF splits texture seams into disconnected vertices. Keep UVs
            # per loop, joining the geometry before applying any reduction.
            mesh=ob.data
            work=bmesh.new()
            work.from_mesh(mesh)
            bmesh.ops.remove_doubles(work,verts=work.verts[:],dist=0.000001)
            edges=[e for e in work.edges if e.is_boundary]
            if edges and len(edges)<=6:
                bmesh.ops.holes_fill(work,edges=edges,sides=6)
            work.to_mesh(mesh)
            work.free()
            mesh.update()
            mesh.calc_loop_triangles()
            size=len(mesh.loop_triangles)
            for budget in [18000,1850,245]:
                pack([ob],layer,min(1.,budget/size))
