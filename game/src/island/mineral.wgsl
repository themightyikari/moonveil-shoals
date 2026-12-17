// Paired linear data and sRGB pigment, projected on three axes.
// Gradients are taken in camera-relative metres in fs_land before branching.
@group(1) @binding(2) var strataMaps:texture_2d_array<f32>;
@group(1) @binding(3) var strataWrap:sampler;
struct Coat { pigment:vec3<f32>, slope:vec3<f32> };
fn scan(layer:i32, uv:vec2<f32>,dx:vec2<f32>,dy:vec2<f32>,axis:i32)->Coat {
 let c=textureSampleGrad(strataMaps,strataWrap,uv,layer*2,dx,dy).rgb;
 let q=textureSampleGrad(strataMaps,strataWrap,uv,layer*2+1,dx,dy).xy*2.-1.;
 var d=vec3<f32>(q.x,0.,-q.y);
 if axis==0 {d=vec3<f32>(0.,-q.y,q.x);}
 if axis==2 {d=vec3<f32>(q.x,-q.y,0.);}
 return Coat(c*c,d);
}
fn deposit(a:Coat,b:Coat,x:f32)->Coat{return Coat(mix(a.pigment,b.pigment,x),mix(a.slope,b.slope,x));}
fn sampleCliff(layer:i32,p:vec3<f32>,wt:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>)->Coat{
 let x=scan(layer,p.zy,dx.zy,dy.zy,0);
 let y=scan(layer,p.xz,dx.xz,dy.xz,1);
 let z=scan(layer,p.xy,dx.xy,dy.xy,2);
 return Coat(x.pigment*wt.x+y.pigment*wt.y+z.pigment*wt.z,x.slope*wt.x+y.slope*wt.y+z.slope*wt.z);
}
// Coherent zones of exposed stone, forest litter and damp ground. The
// rock bedding is independent of the local mesh normals and the camera.
fn islandCoat(p:vec3<f32>,n:vec3<f32>,w:vec3<f32>,x:vec3<f32>,y:vec3<f32>,substrate:vec3<f32>,tags:vec3<f32>,hasSoil:bool,bark:bool)->Coat {
 let bank=noise(p.xz*.56+p.y*.25);
 let seam=noise(vec2<f32>(p.x-p.z*.79,p.y*2.+p.z*.13)*1.4+bank*.6);
 let age=noise(vec2<f32>(p.x+p.z,p.y-p.z)*.14);
 let offset=vec3<f32>(age,seam,bank)*.06;
 let peak=smoothstep(9.,22.,p.y+(age-.5)*6.);
 if bark {
   let a=sampleCliff(4,p*.61,w,x*.61,y*.61);
   let species=select(11,10,p.y>10.+6.*age);
   let rate=vec3<f32>(.91,.57,.91);
   let outer=sampleCliff(species,p*rate+offset*.25,w,x*rate,y*rate);
   let barkMap=deposit(a,outer,.28+.65*smoothstep(.14,.71,.55*age+.39*bank+.26*peak));
   let bright=barkMap.pigment*vec3<f32>(1.24,1.11,.94);
   return Coat(mix(substrate,bright*(.51+.92*bank),.69),barkMap.slope*.98);
 }
 let bare=sampleCliff(0,p*.21+offset,w,x*.21,y*.21);
 let ledge=sampleCliff(3,p*.49+vec3<f32>(.41,.78,.92),w,x*.49,y*.49);
 let wet=smoothstep(.45,.84,.48*age+.37*seam+.36*bank+.16*n.y)*smoothstep(-1.6,2.7,p.y);
 let bed=deposit(bare,ledge,.11+.79*wet);
 let luma=dot(bed.pigment,vec3<f32>(.21,.72,.07));
 let glaze=bed.pigment*mix(vec3<f32>(.87,.94,1.),vec3<f32>(.79,.89,.68),wet);
 var rock=Coat(substrate*clamp(.36+luma*2.5,.45,1.69)+glaze*.45,bed.slope*1.26);
 if !hasSoil || n.y<.86 {
    let grit=sampleCliff(8,p*.36+offset*.64,w,x*.36,y*.36);
    let wall=sampleCliff(select(15,14,p.y<-.4),p*.255-offset*.47,w,x*.255,y*.255);
    let cuts=deposit(wall,grit,smoothstep(.35,.75,.38*seam+.52*age+.39*peak+.17*bank));
    let moss=sampleCliff(9,p*.39,w,x*.39,y*.39);
    let mixRock=deposit(cuts,moss,wet*(.83-.66*peak));
    let tint=mix(vec3<f32>(1.31,1.37,1.5),vec3<f32>(.97,1.04,.88),wet);
    let patina=mixRock.pigment*tint;
    rock=deposit(rock,Coat(patina+substrate*(.23+.16*seam),mixRock.slope*1.34),.67-.27*smoothstep(.55,.86,n.y));
 }
 if p.y<1.85 && n.y>.36 {
    let dark=scan(17,p.xz*.51,x.xz*.51,y.xz*.51,1);
    let shore=scan(16,p.xz*.46,x.xz*.46,y.xz*.46,1);
    let contact=deposit(dark,shore,smoothstep(-1.,1.,p.y+age*1.07-.44));
    rock=deposit(rock,Coat(contact.pigment*.56+substrate*.65,contact.slope),.74*(1.-smoothstep(.32,1.85,p.y))*smoothstep(.4,.83,n.y));
 }
 if hasSoil && n.y>.42 && p.y>.18 {
    let trail=clamp(tags.z*1.16+.32*(seam-.5)+.25*(bank-.5),0.,1.);
    let d=scan(1,p.xz*.48,x.xz*.48,y.xz*.48,1);
    let meadow=scan(5,p.xz*.32,x.xz*.32,y.xz*.32,1);
    let gravel=scan(2,p.xz*.385,x.xz*.385,y.xz*.385,1);
    let duff=smoothstep(.16,.83,tags.x+.53*(age-.51)+.28*(seam-.5));
    let cover=smoothstep(.2,.85,tags.y*.62+bank*.39+seam*.23-.4*trail);
    let duffMap=scan(12,p.xz*.39+offset.xz,x.xz*.39,y.xz*.39,1);
    let fallen=scan(18,p.zx*.58-offset.zx,x.zx*.58,y.zx*.58,1);
    let litter=deposit(duffMap,fallen,smoothstep(.35,.71,.47*age+.38*bank+.32*seam));
    let herbs=scan(13,p.xz*.71,x.xz*.71,y.xz*.71,1);
    let moor=scan(19,p.xz*.31+offset.xz,x.xz*.31,y.xz*.31,1);
    let wild=deposit(meadow,deposit(moor,herbs,cover),.27+.57*cover);
    let track=deposit(deposit(wild,deposit(d,litter,.67),duff),gravel,smoothstep(.09,.78,trail));
    let grit=dot(track.pigment,vec3<f32>(.23,.63,.14));
    let ground=Coat(substrate*clamp(.22+grit*3.7,.23,1.33)+track.pigment*.57,track.slope*1.24);
    rock=deposit(rock,ground,smoothstep(.53,.85,n.y+.13*(seam-.5))*smoothstep(.25,1.48,p.y)*smoothstep(.025,.19,tags.y));
 }
 return rock;
}
