// Shared by every instance and tier. A world-space phase keeps the upper
// crown moving through a transition. Timber and stone do not sway.
struct StandVertex {
 @location(0) p:vec3<f32>, @location(1) n:vec3<f32>, @location(2) chart:vec4<f32>,
 @location(5) root:vec4<f32>, @location(6) spin:vec4<f32>,
 @location(7) fall:vec4<f32>, @location(8) split:vec4<f32>,
};
// Same milliradian hinge and wound depth as the edited procedural stems.
// The uncut majority bypasses this path without sampling extra textures.
fn swing_stand(v:StandVertex,p:vec3<f32>,altitude:f32)->vec3<f32>{
 let axis=vec3<f32>(v.fall.y,0.,-v.fall.x);
 let theta=v.fall.z*smoothstep(-.068,.085,altitude);
 let c=cos(theta);
 return p*c+cross(axis,p)*sin(theta)+axis*dot(axis,p)*(1.-c);
}
fn bend_stand(v:StandVertex,world:vec3<f32>)->vec3<f32>{
 let p=world-v.split.xyz;
 let dir=vec3<f32>(v.fall.x,0.,v.fall.y);
 let r=v.fall.w;
 let bite=1.-smoothstep(.021,.21+r*.69,abs(p.y));
 let front=1.-smoothstep(-r*.77,r*.24,dot(p,dir));
 let wedge=front*bite*v.split.w*(1.-smoothstep(r*2.,r*3.,length(p.xz)));
 return v.split.xyz+swing_stand(v,p+dir*wedge*r*1.05,p.y);
}
fn stand_rotate(d:vec3<f32>,cs:vec2<f32>)->vec3<f32>{
 return vec3<f32>(cs.x*d.x+cs.y*d.z,d.y,cs.x*d.z-cs.y*d.x);
}
fn stand_cut(layer:i32)->bool{
 return (layer>=40&&layer<=42)||layer==48||layer==49||(layer>=200&&layer<=202);
}
// The extra bank uses tagged material numbers. Keep alpha and colour
// samples on the same layer for both the light and the camera.
fn stand_layer(id:i32)->i32{return select(id,id-128,id>=128);}
fn reserve_wind(v:StandVertex,local:vec3<f32>)->vec3<f32>{
 let slot=stand_layer(i32(round(v.chart.z)));
 if slot<44 || slot==62 || slot==86 || slot==87 || slot==88 || slot==89 || slot==76 {
   return vec3<f32>(0.);
 }
 let at=v.root.xyz;
 let phase=g.eye.w*1.18+dot(at.xz,vec2<f32>(.23,.14));
 let wind=sin(phase)+.36*sin(phase*1.67+local.y*.63);
 let gust=.014+.018*g.weather.x;
 let stroke=sin(g.eye.w*3.4+local.x*2.14-local.z*3.71+phase);
 let grip=select(.72,.32,v.root.w<1.95);
 let bend=smoothstep(.01,grip,v.p.y);
 let flutter=select(.0,.0042,slot==84||slot==85||(slot>=72&&slot<=74));
 return vec3<f32>(.8,.056,.53)*bend*min(v.root.w,7.2)*(wind*gust+flutter*stroke);
}
fn slab_grade(tag:f32)->vec2<f32>{
 let packedGrade=u32(round(-tag));
 return vec2<f32>(f32(packedGrade&2047u),f32((packedGrade>>11u)&2047u))/2047.-vec2<f32>(.5);
}
@vertex fn vs_pine(v:StandVertex)->Surface{
 let local=stand_rotate(v.p*v.root.w,v.spin.xy);
 let chart=i32(round(v.chart.z));
 var p=local+v.root.xyz;
 var tint=vec3<f32>(v.chart.w);
 if chart>=128{
   p+=reserve_wind(v,local);
   let bits=u32(round(v.chart.w));
   let rgb=vec3<f32>(f32(bits&255u),f32((bits>>8u)&255u),f32((bits>>16u)&255u))*(1./255.);
   let green=chart==212||chart==213||chart==217||(chart>=200&&chart<=202);
   let root=select(.84,.59,green);
   let shade=mix(root,1.08,smoothstep(-.045,.44,v.p.y));
   let salt=fract(dot(v.root.xz,vec2<f32>(.191,.282)))-.5;
   let season=select(vec3<f32>(1.),vec3<f32>(1.+.31*salt,1.+.09*salt,1.-.34*salt),green);
   tint=rgb*rgb*shade*season;
 }else if chart<50 || chart==63 {
   let t=g.eye.w;
   let w=sin(t*1.24+v.root.x*.15+v.root.z*.23);
   let flex=smoothstep(.1,8.6,v.p.y);
   let small=select(0.,.013*sin(t*3.+local.x*2.3+local.z*1.24),chart<=42);
   p+=vec3<f32>(.84,.03,.56)*v.root.w*(flex*w*(.091+.13*g.weather.x)+small);
 }
 var n=stand_rotate(v.n,v.spin.xy);
 var value=v.spin.z;
 if value<0.{
    let grade=slab_grade(value);
    p.y+=dot(grade,local.xz);
    n=normalize(n-n.y*vec3<f32>(grade.x,0.,grade.y));
    value=.86+.28*fract(.28*v.root.x+.89*v.root.z);
 }
 if v.fall.w>0.{
   n=swing_stand(v,n,p.y-v.split.y);
   p=bend_stand(v,p);
 }
 // Stand coverage is a signed LOD mask. These meshes never emit light.
 return Surface(g.vp*vec4<f32>(p,1.),p-g.eye.xyz,n,tint*value,vec2<f32>(102.,v.spin.w),0.,v.chart.xyz);
}
struct StandCast {
 @builtin(position) clip:vec4<f32>, @location(0) chart:vec3<f32>,
};
@vertex fn vs_pine_shadow(v:StandVertex)->StandCast{
 let local=stand_rotate(v.p*v.root.w,v.spin.xy);
 var p=local+v.root.xyz;
 if v.chart.z>=128.{p+=reserve_wind(v,local);}
 if v.spin.z<0.{p.y+=dot(slab_grade(v.spin.z),local.xz);}
 if v.fall.w>0.{p=bend_stand(v,p);}
 return StandCast(g.light*vec4<f32>(p,1.),v.chart.xyz);
}
@fragment fn fs_pine_shadow(v:StandCast){
 let id=i32(round(v.chart.z));
 if stand_cut(id) && textureSampleLevel(strataMaps,strataWrap,v.chart.xy,stand_layer(id),0.).a<.34{discard;}
}

struct ReserveSkin {
 pigment:vec3<f32>,up:vec3<f32>,gloss:f32,specularPower:f32,
};
// Separate charts for scanned bark and rock, cutout fronds, individual
// leaves, ceramic, mineral chips and bracket fungi. All details are
// attached to the mesh. Attenuate the finest veins before they alias.
fn reserve_skin(i:Surface,id:i32,n:vec3<f32>,sun:vec3<f32>,du:vec2<f32>,dv:vec2<f32>,
                dx:vec3<f32>,dy:vec3<f32>,rain:f32)->ReserveSkin{
 let uv=i.rest.xy;
 let pixel=max(length(du),length(dv));
 let fine=1.-smoothstep(.014,.075,pixel);
 let slot=stand_layer(id);
 if slot<=79 {
    let texel=textureSampleGrad(strataMaps,strataWrap,uv,slot,du,dv);
    let color=texel.rgb*texel.rgb*i.color;
    if stand_cut(id){
       if texel.a<mix(.18,.36,fine){discard;}
       let through=pow(max(0.,dot(-sun,n)),1.4);
       let leafN=normalize(n*.73+vec3<f32>(0.,.41,0.));
       let veins=noise(uv*91.)-.5;
       return ReserveSkin(color*(vec3<f32>(.97,1.07,1.)+through*vec3<f32>(.67,.57,.26))
                          *(1.+veins*fine*.27),leafN,.043+.058*rain,27.);
    }
    let bark=slot!=30&&slot!=62;
    // Pine has no paired normal. Reuse a fine bark relief, never a
    // neighbouring albedo layer, and preserve the original UV handedness.
    let relief=select(slot+1,45,slot==75);
    let bump=textureSampleGrad(strataMaps,strataWrap,uv,relief,du,dv).xy*2.-1.;
    let hand=select(-1.,1.,du.x*dv.y>du.y*dv.x);
    let tangent=hand*(dx*dv.y-dy*du.y);
    let bitangent=hand*(dy*du.x-dx*dv.x);
    let tu=tangent*inverseSqrt(max(1.e-14,dot(tangent,tangent)));
    let tv=bitangent*inverseSqrt(max(1.e-14,dot(bitangent,bitangent)));
    let reliefN=normalize(n+(bump.x*tu-bump.y*tv)*select(.47+.4*fine,.38,slot==75));
    let p=i.p+g.eye.xyz;
    let dust=smoothstep(.29,.86,n.y)*smoothstep(.38,.81,stone_noise(p*1.83));
    let lichen=vec3<f32>(.063,.09,.032)*(.65+.78*stone_noise(p*10.));
    let albedo=mix(color*select(1.14,1.49,bark),lichen,dust*select(.48,.19,bark));
    return ReserveSkin(albedo,reliefN,.05+.09*rain,33.);
 }
 if slot==84 || slot==85 || slot==89 {
    let across=abs(uv.x-.5);
    let midrib=1.-smoothstep(.009,.033,across);
    let edge=smoothstep(.31,.49,across);
    let ribs=sin((uv.y-across*.36)*74.);
    let dapple=noise(uv*vec2<f32>(13.,23.))-.5;
    let relief=(.19*midrib+.064*ribs+.28*dapple)*fine;
    let through=pow(max(0.,dot(-sun,n)),1.8);
    let pigment=i.color*(.93+uv.y*.21+.085*edge+relief);
    let glow=select(vec3<f32>(.5,.46,.22),vec3<f32>(.67,.44,.14),slot==85);
    let luminous=pigment*(vec3<f32>(1.)+through*glow);
    let leafN=normalize(n*.76+vec3<f32>(0.,.37+.14*relief,0.));
    return ReserveSkin(luminous,leafN,.04+.067*rain,28.);
 }
 let pos=i.p+g.eye.xyz;
 let grain=stone_noise(pos*44.)-.5;
 let wash=stone_noise(pos*5.3)-.5;
 if slot==86 {
    let thrown=sin(pos.y*250.+wash*.86);
    let scuff=smoothstep(.22,.46,wash+.19*grain);
    let clay=i.color*(1.07+.42*wash+(.075*thrown+.26*grain)*fine);
    return ReserveSkin(mix(clay,vec3<f32>(.13,.16,.071),scuff*.7),n,.085+.057*rain,42.);
 }
 if slot==88{
    let ring=sin(46.*length(uv-.5)+2.*wash);
    return ReserveSkin(i.color*(1.+.16*ring*fine+.47*wash),n,.067+.076*rain,22.);
 }
 return ReserveSkin(i.color*(1.07+.46*wash+.32*grain*fine),n,.053+.05*rain,33.);
}
