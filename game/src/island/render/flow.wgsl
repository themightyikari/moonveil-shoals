// All velocities run from a new, unjittered pixel to its prior location.
// The water is a moving surface even if the swimmer has stopped.
struct Flow {
 inv:mat4x4<f32>, old:mat4x4<f32>, offset:vec4<f32>, tide:vec4<f32>,
};
@group(0) @binding(1) var<uniform> f:Flow;
@group(0) @binding(2) var graded:texture_2d<f32>;
@group(0) @binding(3) var wet:texture_depth_2d;
@group(0) @binding(4) var dry:texture_depth_2d;
@group(0) @binding(5) var last:texture_2d<f32>;
@group(0) @binding(6) var bottom:texture_depth_2d;
@vertex fn vs(@builtin(vertex_index) i:u32)->@builtin(position) vec4<f32>{
 return vec4<f32>(f32((i<<1u)&2u)*2.-1.,f32(i&2u)*2.-1.,0.,1.);
}
fn previous_wave(p:vec2<f32>)->f32 {
 let t=f.tide.x; let a=(.16+.43*f.tide.y)*sea_exposure(p);
 return a*(sin(dot(p,vec2<f32>(.255,.169))-1.73*t)+.47*sin(dot(p,vec2<f32>(-.34,.408))-2.28*t)+.22*sin(dot(p,vec2<f32>(.835,.233))-2.92*t)+.09*sin(dot(p,vec2<f32>(-.62,1.21))-3.65*t));
}
struct Product {
 @location(0) color:vec4<f32>, @location(1) z:f32, @location(2) flow:vec2<f32>, @location(3) info:vec4<f32>
};
@fragment fn fs(@builtin(position) pos:vec4<f32>)->Product{
 let ij=vec2<i32>(pos.xy);
 let p=pos.xy*g.viewport.zw;
 var z=textureLoad(wet,ij,0);
 var ocean=z<textureLoad(dry,ij,0);
 var eye_delta=0.;
 var meniscus=false;
 if f.tide.w>.5{
    let d=waterline_lens(p).x;
    if d<0. {z=textureLoad(bottom,ij,0);ocean=false;}
    eye_delta=g.weather.w+select(-.205,.205,d>=0.)-g.eye.y;
    meniscus=abs(d)<.0035;
 }
 let ndc=p*vec2<f32>(2.,-2.)+vec2<f32>(-1.,1.);
 let h=f.inv*vec4<f32>(ndc,z,1.);
 var point=h.xyz/max(h.w,.00001);
 var dist=1./max(h.w,.00001);
 if f.tide.w>.5 {
    // Each half was rendered from a virtual camera above/below the
    // physical eye. Convert both depths back to the same clip space.
    point.y+=eye_delta;
    let phys=g.vp*vec4<f32>(point+g.eye.xyz,1.);
    dist=phys.w;
    z=select(clamp(phys.z/max(phys.w,.00001),0.,1.),1.,meniscus||z>=1.||phys.w<=.001);
 }
 let kind=select(1.,-1.,ocean);
 if ocean {
    // Retain the tessellation residual while advecting the vertical
    // displacement of the same sea column at its previous wave phase.
    point.y+=previous_wave(point.xz+g.eye.xz)-sea_wave(point.xz+g.eye.xz);
 }
 let clip=f.old*vec4<f32>(point,1.);
 let uv=vec2<f32>(.5,-.5)*clip.xy/max(clip.w,.001)+.5;
 let before=uv*g.viewport.xy+f.offset.zw;
 let prev=textureLoad(last,clamp(vec2<i32>(before),vec2<i32>(0),vec2<i32>(g.viewport.xy)-1),0);
 let v=uv*g.viewport.xy-(pos.xy-f.offset.xy);
 let allowed=all(before>=vec2<f32>(0.))&&all(before<g.viewport.xy)&&clip.w>.001&&f.tide.z<.5;
 let tol=max(.055,clip.w*select(.033,.061,ocean));
 let visible=allowed && abs(clip.w*kind-prev.x)<tol;
 let vel=select(vec2<f32>(0.),clamp(v,-g.viewport.xy,g.viewport.xy),allowed);
 let rgb=textureLoad(graded,ij,0).rgb;
 let display=select(pow(max(rgb,vec3<f32>(0.)),vec3<f32>(1./2.4))*1.055-.055,rgb*12.92,rgb<vec3<f32>(.0031308));
 return Product(vec4<f32>(display,1.),z,vel,vec4<f32>(dist*kind,select(0.,1.,visible),clip.w*kind,0.));
}