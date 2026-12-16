@group(1) @binding(0) var source:texture_2d<f32>;
@group(1) @binding(2) var linear:sampler;
struct V{@builtin(position) clip:vec4<f32>, @location(0) uv:vec2<f32>,};
@vertex fn vs_bloom(@builtin(vertex_index)i:u32)->V{
 let q=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
 return V(vec4<f32>(q*2.-1.,0.,1.),vec2<f32>(q.x,1.-q.y));
}
fn emit(uv:vec2<f32>)->vec3<f32>{
 let col=textureSampleLevel(source,linear,uv,0.).rgb;
 let peak=max(col.r,max(col.b,col.g));
 let saturation=peak-min(col.r,min(col.b,col.g));
 return min(col,vec3<f32>(3.5))*smoothstep(.25,1.,peak)*smoothstep(.11,.58,saturation);
}
@fragment fn extract(v:V)->@location(0) vec4<f32>{
 let px=g.viewport.zw;
 let bright=emit(v.uv-px)+emit(v.uv+px)+emit(v.uv+vec2<f32>(px.x,-px.y))+emit(v.uv+vec2<f32>(-px.x,px.y));
 return vec4<f32>(bright*.25,1.);
}
fn spread(uv:vec2<f32>,axis:vec2<f32>)->vec4<f32>{
 let step=axis*g.viewport.zw*(g.viewport.y/720.)*4.1;
 var color=textureSampleLevel(source,linear,uv,0.).rgb;
 var weight=1.;
 for(var i=1;i<9;i++){
    let k=f32(i);
    let w=exp(-k*k*.06);
    let a=textureSampleLevel(source,linear,uv+step*k,0.).rgb;
    let b=textureSampleLevel(source,linear,uv-step*k,0.).rgb;
    color+=(a+b)*w;
    weight+=2.*w;
 }
 return vec4<f32>(color/weight,1.);
}
@fragment fn blur_x(v:V)->@location(0) vec4<f32>{return spread(v.uv,vec2<f32>(1.,0.));}
@fragment fn blur_y(v:V)->@location(0) vec4<f32>{return spread(v.uv,vec2<f32>(0.,1.));}
