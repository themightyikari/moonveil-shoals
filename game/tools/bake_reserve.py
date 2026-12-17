"""Bake the enhanced Blender Reserve GLBs into Shoals' static stand bank.

python tools/bake_reserve.py <Reserve directory> assets/woodland <report.json>
Requires Python 3.10+, NumPy, SciPy and Pillow. Does not modify the sources.
"""
import argparse
import json
import struct
import hashlib
from io import BytesIO
from pathlib import Path
import numpy as np
from scipy.sparse import csr_matrix
from scipy.sparse.csgraph import connected_components
from PIL import Image

KEYS = ("Grass Plant_Small Rock Rock_Flat Rock_Flat_Grass Rock_Formation Tree "
        "Tree_Fall Tree_Large Autumn_Tree Bush Dead_Trees Fern Pine_Trees Tree Twisted_Tree").split()
NAMES = [('Kenney-' if j < 9 else 'Quaternius-')+key for j, key in enumerate(KEYS)]
# Split the Blender specimens laid out side by side. Group complete connected
# components, never triangle centroids, so neither bark nor foliage tears.
ROOTS = np.array([[-.6139,-.6037],[-.0728,-.6489],[-.4968,-.0755],[-.186,.416],
                  [-.6704,.6893],[.6904,-.6371],[.2437,-.0972],[.3533,.4122],
                  [.7629,-.1049],[.6984,.6935]])
ATLAS = {"Leaves":(72,'fern'),"Texture_Leaves":(73,'bush'),"Leaves_TwistedTree":(74,'canopy'),
         "Pine":(75,'pine'),"MapleTree_Bark":(76,'maple'),"Bark_TwistedTree":(78,'twisted')}
TIERS = ('near','mid','far')


def components(pos, tri):
    graph = csr_matrix((np.ones(tri.size,dtype=np.uint8),
                       (tri.ravel(),tri[:,[1,2,0]].ravel())), shape=(len(pos),)*2)
    count, labels = connected_components(graph,directed=False)
    centers = np.column_stack([np.bincount(labels,weights=a) for a in pos.T]) / np.bincount(labels)[:,None]
    return labels, centers


def leaf_uv(pos, labels, centers):
    # Principal axes of each individual leaf/tuft. Keep its veins and
    # colour gradient attached to the geometry as it bends in the wind.
    d = pos - centers[labels]
    cov = np.zeros((len(centers),3,3))
    for j in range(3):
        for k in range(j,3):
            cov[:,j,k] = cov[:,k,j] = np.bincount(labels,weights=d[:,j]*d[:,k])
    axes = np.linalg.eigh(cov)[1][:,:,1:]
    axes[:,:,1] *= np.where(axes[:,1,1] < 0,-1,1)[:,None]
    uv = np.einsum('ni,nij->nj', d, axes[labels])
    width = np.full((len(centers),2),.00001)
    np.maximum.at(width, labels, abs(uv))
    return .5+.5*uv/width[labels]


def extract(mat, doc, view, output):
    slot, name = ATLAS[mat['name']]
    maps = [('',mat['pbrMetallicRoughness']['baseColorTexture'])]
    if slot in (76,78):
        maps.append(('_norm',mat['normalTexture']))
    for suffix, handle in maps:
        image = doc['images'][doc['textures'][handle['index']]['source']]
        pic = Image.open(BytesIO(view(image['bufferView'])))
        pic = pic.convert('RGBA' if slot <= 74 else 'RGB')
        if pic.size != (1024,1024):
            pic = pic.resize((1024,1024), Image.Resampling.LANCZOS)
        if slot<=74:
            lo, hi = pic.getchannel("A").getextrema()
            assert lo < 125 < hi
        pic.save(output / ('reserve_'+name+suffix+'.png'))


def partition(source, j, out):
    raw = source.read_bytes()
    magic, version, length, size, kind = struct.unpack_from('<4sIII4s',raw)
    assert magic == b'glTF' and version==2 and length==len(raw) and kind == b'JSON'
    doc = json.loads(raw[20:20+size])
    assert not any(set(n)&{'translation','rotation','scale','matrix'} for n in doc['nodes'])
    def view(idx):
        info = doc['bufferViews'][idx]
        base = 28+size+info.get('byteOffset',0)
        assert 'byteStride' not in info
        return memoryview(raw)[base:base+info['byteLength']]
    def read(idx):
        a = doc['accessors'][idx]
        dims = {'SCALAR':1, 'VEC2':2, 'VEC3':3}[a['type']]
        return np.frombuffer(view(a['bufferView']),dtype={5121:'u1',5123:'<u2',5125:'<u4',5126:'<f4'}[a['componentType']],
                             count=a['count']*dims,offset=a.get('byteOffset',0)).reshape(-1,dims)
    forms = [j]+({11:list(range(16,20)),13:list(range(20,29))}.get(j,[]))
    parts = {i:[] for i in forms}
    for mesh in doc['meshes']:
        for pr in mesh['primitives']:
            assert pr.get('mode',4)==4
            mat = doc['materials'][pr['material']]
            name = mat['name']
            attrs = pr['attributes']
            pos, norm = read(attrs['POSITION']),read(attrs['NORMAL'])
            t = read(pr['indices']).reshape(-1,3)
            assert t.max()<len(pos)
            labels, centers = components(pos,t)
            if j==13:
                nearest = np.argmin(((centers[:,None,[0,2]]-ROOTS)**2).sum(-1), axis=1)
                group = nearest[labels[t[:,0]]]
            elif j==11:
                group = np.searchsorted([18.,20.7,29.55,36.34],centers[labels[t[:,0]],0])
            else:
                group = np.zeros(len(t),dtype=np.int32)
            color = mat['pbrMetallicRoughness'].get('baseColorFactor',[1.,1.,1.,1.])[:3]
            if name.startswith("Pigment "):
                pid = int(name[8:])
                slot = 84 if pid<3 else 85 if pid==3 else {1:86,11:88}.get(j,87)
                if j in (2,3,4,5,11) and pid<3:
                    slot = 89  # attached foliage on stone and snags stays rooted
                uv = leaf_uv(pos,labels,centers)
            else:
                if name in ATLAS:
                    slot = ATLAS[name][0]
                    if out:
                        extract(mat,doc,view,out)
                else:
                    slot = {'Cork':44,'Basalt':62 if j in (3,4) else 30}[name]
                uv = read(attrs['TEXCOORD_0'])
            packed = sum(round(np.sqrt(c)*255)<<(8*k) for k,c in enumerate(color))
            for k, form in enumerate(forms):
                sub = t[group==k].ravel()
                if sub.size:
                    used, indices = np.unique(sub,return_inverse=True)
                    verts = np.column_stack([pos[used],norm[used],uv[used],np.full(len(used),128+slot),np.full(len(used),packed)])
                    parts[form].append((verts,indices))
    return parts


def pivot(form, verts):
    p = verts[:,:3]
    lo,hi = p.min(0),p.max(0)
    anchor = (lo+hi)*.5
    anchor[1] = lo[1]
    if form in (10,12):
        anchor[1] = max(0.,lo[1])
    elif form >=6:
        bark = p[np.isin(verts[:,8]-128,[44,75,76,78])]
        assert len(bark)
        base = bark[:,1].min()
        root = bark[bark[:,1] < base+(hi[1]-base)*.022]
        anchor = (root.min(0)+root.max(0))*.5
        anchor[1] = base
    return anchor, max(hi-lo)


def main(src,output,report):
    info = {row['id']:row for row in json.loads((src/'inventory.json').read_text())}
    assert set(info)==set(NAMES)
    output.mkdir(exist_ok=True,parents=True)
    models = {}
    spare_trunks = {}
    for j,name in enumerate(NAMES):
        for i,tier in enumerate(TIERS):
            path = src/name/(name+'-'+tier+'.glb')
            by_form = partition(path, j, output if not i else None)
            counted = 0
            for form, parts in by_form.items():
                # Blender's lowest decimation dropped the complete wooden
                # stem from three conifers. Preserve every original face,
                # and carry over only the missing trunk from the middle tier.
                counted += sum(t.size//3 for _,t in parts)
                if i==1 and form in (6,7,8):
                    spare_trunks[form] = [(v,t) for v,t in parts if v[0,8]==128+44]
                added = 0
                if i==2 and form in spare_trunks and not any(v[0,8]==128+44 for v,t in parts):
                    parts.extend(spare_trunks[form])
                    added = sum(t.size//3 for v,t in spare_trunks[form])
                verts = np.vstack([v for v,t in parts])
                offsets = np.cumsum([0]+[len(v) for v,t in parts])
                idx = np.concatenate([t+int(o) for o,(v,t) in zip(offsets,parts)]).astype('<u4')
                if form>=6 and form not in (10,12):
                    assert np.isin(verts[:,8]-128,[44,75,76,78]).any(), (name,tier,'missing bark')
                assert 0 < len(idx) and idx.max()<len(verts)
                if not i:
                    a, sz = pivot(form,verts)
                    models[form] = dict(source=name,license=info[name]['license'],link=info[name]['source'],
                                        pivot=a.tolist(),size=float(sz),tiers=[],binary=[])
                m = models[form]
                verts[:,:3] = (verts[:,:3]-m['pivot']) / m['size']
                lens = np.linalg.norm(verts[:,3:6], axis=1)
                verts[lens<1e-6,3:6]=[0,1,0]
                verts[:,3:6] /= np.maximum(np.linalg.norm(verts[:,3:6],axis=1)[:,None],1e-6)
                assert np.isfinite(verts).all()
                m['tiers'].append(dict(triangles=int(len(idx)//3),restored_trunk_triangles=int(added),vertices=len(verts),
                                      lo=verts[:,:3].min(0).round(4).tolist(),hi=verts[:,:3].max(0).round(4).tolist()))
                m['binary'].append(struct.pack('<II',len(verts),len(idx))+verts.astype('<f4').tobytes()+idx.tobytes())
            assert counted == info[name]['triangles'][i+1], (name,tier,counted)
    assert set(models)==set(range(29))
    packed = output/'reserve.bin'
    with packed.open('wb') as out:
        for f in sorted(models):
            model=models[f]
            print(f,model['source'],[t['triangles'] for t in model['tiers']],model['tiers'][0]['lo'],model['tiers'][0]['hi'])
            for tier in model.pop('binary'):
                out.write(tier)
    report.write_text(json.dumps(dict(sha256=hashlib.sha256(packed.read_bytes()).hexdigest(),models=models),indent=2)+'\n')


if __name__=='__main__':
    args = argparse.ArgumentParser(description=__doc__)
    for key in ('src','output','report'):
        args.add_argument(key,type=Path)
    main(**vars(args.parse_args()))
