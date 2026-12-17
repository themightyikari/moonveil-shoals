// Rows are the engine's 60-byte interleaved Vertex. Always rotate from
// the saved, unmodified tree to prevent cumulative drift and bent normals.
struct Saw {
    spin: vec4<f32>,
    hinge: vec4<f32>,
}
@group(0) @binding(0) var<uniform> cut: Saw;
@group(0) @binding(1) var<storage, read> orig: array<f32>;
@group(0) @binding(2) var<storage, read_write> dest: array<f32>;
fn swing(p:vec3<f32>,axis:vec3<f32>,theta:f32)->vec3<f32>{
    let c=cos(theta);
    return p*c+cross(axis,p)*sin(theta)+axis*dot(axis,p)*(1.-c);
}
@compute @workgroup_size(64)
fn hew(@builtin(global_invocation_id) id:vec3<u32>){
    let base=id.x*15u;
    if base+14u>=arrayLength(&orig){return;}
    for(var k=0u;k<15u;k++){dest[base+k]=orig[base+k];}
    let dir=vec3<f32>(cut.spin.x,0.,cut.spin.y);
    let up=vec3<f32>(0.,1.,0.);
    let axis=cross(up,dir);
    let r=cut.spin.w;
    let pivot=cut.hinge.xyz;
    let theta=cut.spin.z;
    let depth=cut.hinge.w;
    var p=vec3<f32>(orig[base],orig[base+1u],orig[base+2u])-pivot;
    var n=vec3<f32>(orig[base+3u],orig[base+4u],orig[base+5u]);
    let height=p.y;
    let bite=1.-smoothstep(.021,.21+r*.69,abs(height));
    let front=1.-smoothstep(-r*.77,r*.24,dot(p,dir));
    let wedge=front*bite*depth*(1.-smoothstep(r*2.,r*3.,length(p.xz)));
    p+=dir*wedge*r*1.05;
    if wedge>.018{
        let fresh=mix(vec3<f32>(.26,.092,.037),vec3<f32>(.9,.54,.19),smoothstep(.08,.31,wedge));
        dest[base+6u]=fresh.x;dest[base+7u]=fresh.y;dest[base+8u]=fresh.z;
    }
    // The stump is stationary. Bend the hinge only at the split.
    let angle=theta*smoothstep(-.068,.085,height);
    p=pivot+swing(p,axis,angle);
    n=swing(n,axis,angle);
    dest[base]=p.x;dest[base+1u]=p.y;dest[base+2u]=p.z;
    dest[base+3u]=n.x;dest[base+4u]=n.y;dest[base+5u]=n.z;
}
