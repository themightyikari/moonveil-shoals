// Bloom: parlak bölgeleri küçülterek bulanıklaştırır, sonra geri büyütüp toplar.

@group(0) @binding(0) var src: texture_2d<f32>;
@group(0) @binding(1) var samp: sampler;

struct BOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_bloom(@builtin(vertex_index) i: u32) -> BOut {
    var o: BOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4<f32>(p * 2.0 - vec2<f32>(1.0, 1.0), 0.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

fn box4(uv: vec2<f32>, texel: vec2<f32>) -> vec3<f32> {
    let a = textureSampleLevel(src, samp, uv + texel * vec2<f32>(-1.0, -1.0), 0.0).rgb;
    let b = textureSampleLevel(src, samp, uv + texel * vec2<f32>(1.0, -1.0), 0.0).rgb;
    let c = textureSampleLevel(src, samp, uv + texel * vec2<f32>(-1.0, 1.0), 0.0).rgb;
    let d = textureSampleLevel(src, samp, uv + texel * vec2<f32>(1.0, 1.0), 0.0).rgb;
    return (a + b + c + d) * 0.25;
}

// İlk küçültme: yalnızca gerçekten parlak olan kısımlar geçer.
fn living(uv:vec2<f32>)->vec3<f32>{
    let tap=textureSampleLevel(src,samp,uv,0.);
    let amount=max(0.,tap.a-1.);
    return amount*min(tap.rgb,vec3<f32>(2.1));
}

@fragment
fn fs_bright(in: BOut) -> @location(0) vec4<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(src));
    let c = box4(in.uv, texel);
    let l = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    let k = smoothstep(0.85, 2.2, l);
    let halfStep=.5*texel;
    let cross=vec2<f32>(halfStep.x,-halfStep.y);
    let bio=(living(in.uv+halfStep)+living(in.uv-halfStep)+living(in.uv+cross)+living(in.uv-cross))*.25;
    return vec4<f32>(min(c*k+bio*.87,vec3<f32>(12.)),1.);
}

@fragment
fn fs_down(in: BOut) -> @location(0) vec4<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(src));
    let c = textureSampleLevel(src, samp, in.uv, 0.0).rgb;
    return vec4<f32>(box4(in.uv, texel) * 0.5 + c * 0.5, 1.0);
}

// Büyütme: çadır süzgeci; hedefe toplanarak yazılır.
@fragment
fn fs_up(in: BOut) -> @location(0) vec4<f32> {
    let texel = 1.0 / vec2<f32>(textureDimensions(src));
    var c = textureSampleLevel(src, samp, in.uv, 0.0).rgb * 4.0;
    c = c + textureSampleLevel(src, samp, in.uv + texel * vec2<f32>(-1.0, 0.0), 0.0).rgb * 2.0;
    c = c + textureSampleLevel(src, samp, in.uv + texel * vec2<f32>(1.0, 0.0), 0.0).rgb * 2.0;
    c = c + textureSampleLevel(src, samp, in.uv + texel * vec2<f32>(0.0, -1.0), 0.0).rgb * 2.0;
    c = c + textureSampleLevel(src, samp, in.uv + texel * vec2<f32>(0.0, 1.0), 0.0).rgb * 2.0;
    c = c + box4(in.uv, texel) * 4.0;
    return vec4<f32>(c / 16.0, 1.0);
}

// One fullscreen triangle. First instance carries the user sharpness percentage.
struct Screen {
    @builtin(position) pos:vec4<f32>,
    @location(0) uv:vec2<f32>,
    @location(1) @interpolate(flat) sharp:f32,
}
@vertex fn vs_display(@builtin(vertex_index) i:u32,@builtin(instance_index) sharp:u32)->Screen{
    let p=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return Screen(vec4<f32>(p*2.0-1.0,0.0,1.0),vec2<f32>(p.x,1.0-p.y),f32(sharp)*0.01);
}
// Overlay the previous clean frame in linear light. The native dock is
// drawn afterwards, and never appears in history or in this texture.
struct Departure {
    @builtin(position) pos:vec4<f32>,
    @location(0) @interpolate(flat) alpha:f32,
}
@vertex fn vs_departure(@builtin(vertex_index) i:u32,@builtin(instance_index) weight:u32)->Departure {
    let p=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return Departure(vec4<f32>(p*2.-1.,0.,1.),f32(weight)/65535.);
}
@fragment fn fs_departure(in:Departure)->@location(0) vec4<f32>{
    return vec4<f32>(textureLoad(src,vec2<i32>(in.pos.xy),0).rgb,in.alpha);
}
@fragment fn fs_display(in:Screen)->@location(0) vec4<f32>{
    let uv=in.uv;
    let c=textureSampleLevel(src,samp,uv,0.0).rgb;
    var color=c;
    if(in.sharp>0.0){
        let d=1.0/vec2<f32>(textureDimensions(src));
        let dx=vec2<f32>(d.x,0.0);
        let dy=vec2<f32>(0.0,d.y);
        let n=textureSampleLevel(src,samp,uv-dy,0.0).rgb;
        let s=textureSampleLevel(src,samp,uv+dy,0.0).rgb;
        let e=textureSampleLevel(src,samp,uv+dx,0.0).rgb;
        let w=textureSampleLevel(src,samp,uv-dx,0.0).rgb;
        // Constrain enhancement both on nearly flat water and bright silhouettes.
        let lo=min(min(n,s),min(e,w));
        let hi=max(max(n,s),max(e,w));
        let span=max(hi,c)-min(lo,c);
        let strength=in.sharp*1.6*(1.0-smoothstep(vec3<f32>(0.12),vec3<f32>(0.65),span));
        let limit=min(vec3<f32>(0.045),0.22*span);
        color=c+clamp((c-0.25*(n+s+e+w))*strength,-limit,limit);
    }
    return vec4<f32>(pow(max(color,vec3<f32>(0.0)),vec3<f32>(2.2)),1.0);
}
