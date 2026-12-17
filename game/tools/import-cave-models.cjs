// Convert the ten Poly Haven objects one at a time. Node translations in
// these two glTFs only lay out a catalogue. Retain each mesh's local origin.
const fs = require('fs'), path = require('path'), assert = require('assert/strict');
const root = process.argv[2];
for (let id of ['fern_02','rock_moss_set_01']){
 const dir=path.join(root,id), gltf=JSON.parse(fs.readFileSync(path.join(dir,id+'_1k.gltf'),'utf8'));
 const raw=fs.readFileSync(path.join(dir,id+'.bin'));
 const unpack=(ref,type,dim)=>{
   const a=gltf.accessors[ref],v=gltf.bufferViews[a.bufferView];
   assert.equal(v.buffer,0); assert.equal(a.type,type);assert(!a.sparse);
   const size=({5126:4,5123:2,5125:4})[a.componentType];
   const width=v.byteStride||dim*size;
   return Array.from({length:a.count},(_,i)=>Array.from({length:dim},(_,j)=>{
      const p=(v.byteOffset||0)+(a.byteOffset||0)+i*width+j*size;
      return a.componentType===5126?raw.readFloatLE(p):raw.readUIntLE(p,size);
   }));
 };
 const pieces=[];
 for (const mesh of gltf.meshes){
   const prim=mesh.primitives[0], attr=prim.attributes;
   assert.equal(mesh.primitives.length,1);
   const pos=unpack(attr.POSITION,'VEC3',3),normal=unpack(attr.NORMAL,'VEC3',3),uv=unpack(attr.TEXCOORD_0,'VEC2',2),idx=unpack(prim.indices,'SCALAR',1).flat();
   const chunk=Buffer.alloc(8+32*pos.length+2*idx.length);
   chunk.writeUInt32LE(pos.length,0);chunk.writeUInt32LE(idx.length,4);
   let o=8;
   for(let i=0;i<pos.length;i++)for(let v of [...pos[i],...normal[i],...uv[i]]){
      assert(Number.isFinite(v));chunk.writeFloatLE(v,o);o+=4;
   }
   for(let k of idx){assert(k>=0&&k<pos.length);chunk.writeUInt16LE(k,o);o+=2}
   assert.equal(idx.length%3,0);assert.equal(o,chunk.length);
   pieces.push(chunk);
 }
 const packed=Buffer.concat(pieces);
 fs.writeFileSync(path.join(__dirname,'..','assets','islands',id+'.mesh'),packed);
 console.log(id,pieces.length,packed.length);
}