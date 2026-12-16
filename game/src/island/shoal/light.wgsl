// Bind the original Cove material to the same frame, shadow map and
// underwater extinction field as the island. Position includes SR jitter.
struct Rig {
    view_proj:mat4x4<f32>, previous:mat4x4<f32>, light_vp:mat4x4<f32>,
    cam_pos:vec4<f32>, sun_dir:vec4<f32>, jitter:vec4<f32>,
    absorb:vec4<f32>, misc:vec4<f32>, cam_right:vec4<f32>,
};
@group(0) @binding(1) var<uniform> G:Rig;
@group(0) @binding(2) var noise_tex:texture_2d<f32>;
@group(0) @binding(3) var samp_repeat:sampler;
@group(0) @binding(4) var reef_depth:texture_depth_2d;
@group(0) @binding(5) var reef_compare:sampler_comparison;
const PI:f32=3.14159265359;
const TAU:f32=6.28318530718;

fn screen_flow(old:vec4<f32>,pixel:vec2<f32>)->vec2<f32>{
    if old.w<=.001 || G.jitter.z<=0. {return vec2<f32>(0.);}
    let uv=old.xy/old.w*vec2<f32>(.5,-.5)+.5;
    if any(uv<vec2<f32>(0.)) || any(uv>=vec2<f32>(1.)){return vec2<f32>(0.);}
    return clamp(uv*g.viewport.xy-pixel+G.jitter.xy,-g.viewport.xy,g.viewport.xy);
}

fn shaft(p:vec3<f32>)->f32{
    let chart=(p.xz+g.sun.xz*max(0.,-p.y)*.44)*.035;
    return textureSampleLevel(noise_tex,samp_repeat,chart+g.eye.w*.005,1.).g;
}

fn water_radiance(rd:vec3<f32>)->vec3<f32>{
    let sky=pow(max(0.,.5+.5*rd.y),2.4);
    let reflected=mix(vec3<f32>(.052,.11,.16),vec3<f32>(.83,1.14,1.27),sky);
    let depth=max(0.,-g.eye.y);
    let sun=pow(max(0.,dot(rd,g.sun.xyz)),26.);
    return (.82*reflected+.65*sun)*mix(vec3<f32>(1.),reef_tint(),.44)
        *(.36+.64*g.sun.w)*(1.-.46*g.squall.y)*exp(-depth*.033);
}

fn sun_light(p:vec3<f32>)->vec3<f32>{
    let z=g.light*vec4<f32>(p,1.);
    let uv=z.xy*vec2<f32>(.5,-.5)+.5;
    let edge=max(max(abs(z.x),abs(z.y)),abs(2.*z.z-1.));
    let s=textureSampleCompareLevel(reef_depth,reef_compare,uv,z.z-.0001);
    let shadow=mix(.12+.88*s,1.,smoothstep(.90,.995,edge));
    let depth=max(0.,-p.y);
    let q=p.xz+g.sun.xz*depth*.44+p.y*vec2<f32>(.38,.26);
    // Tightly focused lines across the back, filtered out in deep water.
    let uv0=q*.033+vec2<f32>(.007,.004)*g.eye.w;
    let a=textureSampleLevel(noise_tex,samp_repeat,uv0,1.5).r;
    let b=textureSampleLevel(noise_tex,samp_repeat,uv0.yx*.61-g.eye.w*.004,1.).b;
    let lines=exp(-48.*(a+b-1.)*(a+b-1.))*exp(-depth*.065);
    let cloud=sky_shadow(p);
    let clear=(1.-.79*cloud)*(1.-.31*sea_rain(p.xz));
    let daylight=.2+.8*g.sun.w;
    let warm=mix(vec3<f32>(1.,.62,.39),vec3<f32>(1.03,1.,.93),smoothstep(.11,.59,g.sun.y));
    let bright=mix(vec3<f32>(.46,.65,.97),warm,smoothstep(.05,.32,g.sun.w));
    let key=bright*daylight*shadow*clear*(.82+.64*lines);
    return (key+sky_flash()*vec3<f32>(.42,.74,.92))*exp(-depth*vec3<f32>(.063,.036,.022));
}

fn ambient_light(n:vec3<f32>,p:vec3<f32>)->vec3<f32>{
    let d=max(0.,-p.y);
    let day=.42+.58*g.sun.w;
    let glow=vec3<f32>(.065,.126,.19)*g.water.w;
    let color=mix(vec3<f32>(.105,.108,.154),vec3<f32>(.341,.502,.614),.5+.5*n.y);
    return color*day*exp(-d*vec3<f32>(.044,.023,.012))+.055+glow;
}
fn apply_fog(color:vec3<f32>,p:vec3<f32>)->vec3<f32>{
    // Cove's original light is graded for a different bloom curve. Roll
    // bright reflected sunlight off before the island's wide halo pass.
    // Scale all three channels together to preserve hue across the scales.
    let peak=max(max(color.r,color.g),color.b);
    let excess=max(0.,peak-.42);
    let roll=1.+.56*excess/(1.+.32*excess);
    return water_fog(color/roll,p);
}
