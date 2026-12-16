@group(0) @binding(0) var old:texture_2d<f32>;
@group(0) @binding(1) var current:texture_2d<f32>;
@group(0) @binding(2) var flow:texture_2d<f32>;
@group(0) @binding(3) var previous_depth:texture_2d<f32>;
@group(0) @binding(4) var info:texture_2d<f32>;
@group(0) @binding(5) var linear:sampler;
@group(0) @binding(6) var<uniform> jitter:vec4<f32>;
struct Point{@builtin(position) pos:vec4<f32>, @location(0) uv:vec2<f32>, @location(1) @interpolate(flat) interpolate:u32};
@vertex fn vs(@builtin(vertex_index) i:u32,@builtin(instance_index) mode:u32)->Point{
 let p=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
 return Point(vec4<f32>(p*2.-1.,0.,1.),vec2<f32>(p.x,1.-p.y),mode);
}
fn output(rgb:vec3<f32>)->vec4<f32>{
 let color=select(pow((rgb+.055)/1.055,vec3<f32>(2.4)),rgb/12.92,rgb<vec3<f32>(.04045));
 return vec4<f32>(color,1.);
}
@fragment fn fs(p:Point)->@location(0) vec4<f32>{
 let b=textureSampleLevel(current,linear,p.uv,0.).rgb;
 if p.interpolate==0u{return output(b);}
 let dim=vec2<f32>(textureDimensions(flow));
 let pixel=p.uv*dim+jitter.xy;
 let start=clamp(vec2<i32>(pixel),vec2<i32>(0),vec2<i32>(dim)-1);
 var delta=textureLoad(flow,start,0).xy;
 var q=pixel-.5*delta;
 if any(q<vec2<f32>(0.))||any(q>=dim){return output(b);}
 let follow=textureLoad(flow,vec2<i32>(q),0).xy;
 if length(delta-follow)>.88+.13*length(delta){return output(b);}
 delta=follow;
 q=pixel-.5*delta;
 let a=p.uv*dim+jitter.zw+.5*delta;
 if any(min(q,a)<vec2<f32>(0.))||any(max(q,a)>=dim)||length(delta)>.19*dim.y{return output(b);}
 let e=textureLoad(info,vec2<i32>(q),0);
 let z=textureLoad(previous_depth,vec2<i32>(a),0).x;
 // Reject new crests, disoccluded rock and silhouettes crossing the lens.
 if e.y<.5||e.x*z<=0.||abs(z-e.z)>max(.074,abs(e.z)*.07){return output(b);}
 let prev=textureSampleLevel(old,linear,p.uv+.5*delta/dim,0.).rgb;
 let next=textureSampleLevel(current,linear,p.uv-.5*delta/dim,0.).rgb;
 let err=abs(next-prev);
 let disagreement=smoothstep(.12,.36,max(max(err.r,err.g),err.b));
 return output(mix(.5*(prev+next),next,disagreement));
}