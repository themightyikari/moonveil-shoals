// Arayüz katmanı: yuvarlak köşeli paneller, yazı ve bayrak simgeleri.

struct UiGlobals {
    screen: vec4<f32>,   // genişlik, yükseklik, 1/g, 1/y
};

@group(0) @binding(0) var<uniform> U: UiGlobals;
@group(0) @binding(1) var glyph_tex: texture_2d<f32>;
@group(0) @binding(2) var image_tex: texture_2d<f32>;
@group(0) @binding(4) var portraits: texture_2d<f32>;
@group(0) @binding(5) var habitats: texture_2d<f32>;
@group(0) @binding(3) var samp_ui: sampler;

struct UIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) col: vec4<f32>,
    @location(3) par: vec4<f32>,   // x = kip (0 panel, 1 yazı, 2 resim, 3 yuvarlak resim), y = köşe yarıçapı, zw = yarı boyut / yerel konum
};

struct UOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) col: vec4<f32>,
    @location(2) par: vec4<f32>,
};

@vertex
fn vs_ui(in: UIn) -> UOut {
    var o: UOut;
    o.clip = vec4<f32>(in.pos.x * U.screen.z * 2.0 - 1.0, 1.0 - in.pos.y * U.screen.w * 2.0, 0.0, 1.0);
    o.uv = in.uv;
    o.col = in.col;
    o.par = in.par;
    return o;
}

@fragment
fn fs_ui(in: UOut) -> @location(0) vec4<f32> {
    if (in.par.x > 3.5) {
        let d = length(max((abs(in.par.zw)-vec2<f32>(0.92,0.86))*vec2<f32>(1.78,1.),vec2<f32>(0.)));
        let alpha = 1.-smoothstep(0.11,0.16,d);
        if(in.par.x > 4.5){
            let x = max(textureSampleLevel(habitats,samp_ui,in.uv,0.).rgb*in.col.rgb,vec3<f32>(0.));
            let rgb = (x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14);
            return vec4<f32>(rgb,alpha);
        }
        return vec4<f32>(textureSampleLevel(portraits,samp_ui,in.uv,0.).rgb,alpha);
    }
    let glyph = textureSampleLevel(glyph_tex, samp_ui, in.uv, 0.0).r;
    let img = textureSampleLevel(image_tex, samp_ui, in.uv, 0.0);
    let mode = in.par.x;
    if (mode < 0.5) {
        let half = in.par.zw;
        let r = min(in.par.y, min(half.x, half.y));
        let q = abs(in.uv) - (half - vec2<f32>(r, r));
        let d = length(max(q, vec2<f32>(0.0, 0.0))) + min(max(q.x, q.y), 0.0) - r;
        let a = 1.0 - smoothstep(-0.7, 0.7, d);
        if(mode < -0.5){
            let uv=in.uv+half;
            let plank=floor(uv.y/77.);
            let x=uv.x+plank*173.;
            let y=uv.y+1.7*sin(x*0.019+uv.y*0.031)+0.52*sin(x*0.05+uv.y*0.155);
            let ring=length(vec2<f32>((x%239.-113.)*0.115,(y%77.-33.)*0.48));
            let grain=y+sin(y*0.22+x*0.005)*1.9+sin(ring*2.)*2.*exp(-ring*0.24);
            let vein=0.09*sin(grain*1.35)+0.062*cos(grain*2.52+x*0.008)+0.1*sin(grain*0.227)+0.049*sin(x*0.115+grain*4.);
            let rim=1.-smoothstep(0.4,1.65,-d);
            let gleam=1.-smoothstep(0.,1.,abs(d+3.));
            let albedo=in.col.rgb*(1.03+vein-0.16*in.uv.y/half.y);
            let tint=albedo+vec3<f32>(0.28,0.135,0.034)*(rim+0.18*gleam);
            return vec4<f32>(tint,in.col.a*a);
        }
        return vec4<f32>(in.col.rgb, in.col.a * a);
    } else if (mode < 1.5) {
        return vec4<f32>(in.col.rgb, in.col.a * glyph);
    } else if (mode < 2.5) {
        return vec4<f32>(img.rgb * in.col.rgb, img.a * in.col.a);
    }
    let a = 1.0 - smoothstep(0.88, 1.0, length(in.par.zw));
    return vec4<f32>(img.rgb * in.col.rgb, img.a * in.col.a * a);
}
