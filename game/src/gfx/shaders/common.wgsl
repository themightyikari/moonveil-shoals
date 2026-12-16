// Bütün sahne gölgelendiricilerinin paylaştığı genel veriler.

struct Globals {
    view_proj: mat4x4<f32>,
    inv_view_proj: mat4x4<f32>,
    light_vp: mat4x4<f32>,
    cam_pos: vec4<f32>,     // xyz, w = zaman (sn)
    sun_dir: vec4<f32>,     // xyz = ışığın gittiği yön, w = güneş şiddeti
    sun_col: vec4<f32>,     // rgb, w = kostik gücü
    amb_up: vec4<f32>,      // rgb, w = su yüzeyi y
    amb_dn: vec4<f32>,      // rgb, w = taban y
    water_deep: vec4<f32>,  // rgb, w = kullanılmıyor
    water_mid: vec4<f32>,   // rgb, w = sisin başladığı uzaklık
    water_top: vec4<f32>,   // rgb, w = bulanıklık (0..1)
    screen: vec4<f32>,      // genişlik, yükseklik, 1/g, 1/y
    misc: vec4<f32>,        // x = gece (0..1), y = akıntı, z = ışık hüzmesi gücü, w = pozlama
    absorb: vec4<f32>,      // rgb = birim uzaklıkta sönüm, w = ışıltı (biyolüminesans)
    cam_right: vec4<f32>,   // xyz = camera right, w = Studio reef index
    cam_up: vec4<f32>,      // xyz = camera up, w = coral garden enabled
    deep: vec4<f32>,
    previous: mat4x4<f32>,
    jitter: vec4<f32>,
    ocean: vec4<f32>, // wreck, visitor mode, prehistoric encounters, previous time
    wake: vec4<f32>, // nearest giant and its scaled body length
    visitor_style: vec4<f32>, // per-visitor scale and color
    coral: vec4<f32>, // strength, pulse pattern, speed, reserved
    shore: vec4<f32>, // position on the selected bed, slope
    prior_shore: vec4<f32>,
    gait: vec4<f32>,
    prior_gait: vec4<f32>,
    stance: vec4<f32>,
    feet:array<vec4<f32>,8>,
    prior_feet:array<vec4<f32>,8>,
    berth:vec4<f32>,
    imprints:array<vec4<f32>,8>,
};

@group(0) @binding(0) var<uniform> G: Globals;

// Flow is stable current-to-previous pixel displacement. A rapid turn,
// close swim-by or camera cut can put the old vertex behind the eye.
// Bound freshly exposed geometry before the RG16F resolve and reconstruction.
fn screen_flow(old: vec4<f32>, pixel: vec2<f32>) -> vec2<f32> {
    if old.w <= 0.00001 || G.jitter.z <= 0.0 { return vec2<f32>(0.); }
    let prior_uv = old.xy / old.w * vec2<f32>(0.5,-0.5) + 0.5;
    let motion = prior_uv * G.screen.xy - pixel + G.jitter.xy;
    return clamp(motion, -G.screen.xy, G.screen.xy);
}

// Recover the eye from the orthogonal rows of the stable perspective
// transform. The two screen axes include the FOV and aspect scales.
fn previous_eye() -> vec3<f32> {
    let rows = transpose(G.previous);
    let x = rows[0];
    let y = rows[1];
    let f = rows[3];
    return -x.xyz * (x.w / dot(x.xyz,x.xyz)) - y.xyz * (y.w / dot(y.xyz,y.xyz)) - f.xyz * f.w;
}

const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;

fn hash11(p: f32) -> f32 {
    var x = fract(p * 0.1031);
    x = x * (x + 33.33);
    x = x * (x + x);
    return fract(x);
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 = p3 + dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

// Su altında bir yöne bakınca görülen ışıma: yukarı aydınlık, aşağı karanlık.
fn water_radiance(dir: vec3<f32>) -> vec3<f32> {
    let up = dir.y;
    var c = mix(G.water_deep.rgb, G.water_mid.rgb, smoothstep(-0.55, 0.12, up));
    c = mix(c, G.water_top.rgb, pow(smoothstep(0.02, 0.85, up), 1.6));
    let s = max(dot(dir, -G.sun_dir.xyz), 0.0);
    c = c + G.sun_col.rgb * G.sun_dir.w * (0.035 * pow(s, 5.0) + 0.2 * pow(s, 48.0)) * smoothstep(-0.1, 0.4, up);
    if G.cam_right.w == 2. {
        // Moonveil's deep indigo picks up scattered cyan towards the surface.
        // A broad opening in the shelf guides the eye past the wreck.
        let axis = normalize(vec3<f32>(0.175,0.26,-1.));
        let opening = pow(saturate(dot(axis,dir)), 23.);
        let horizon = smoothstep(-.38,.21,up);
        let ceiling = smoothstep(.04,.43,up);
        let lower = mix(vec3<f32>(.008,.004,.028),vec3<f32>(.014,.018,.079),horizon);
        let upper = vec3<f32>(.009,.035,.093)*ceiling;
        let eastern = pow(saturate(dot(normalize(vec3<f32>(1.,.3,-.07)),dir)), 14.);
        let western = pow(saturate(dot(normalize(vec3<f32>(-1.,.17,.32)),dir)), 11.);
        let back = pow(saturate(dot(normalize(vec3<f32>(-.28,.31,1.)),dir)), 19.);
        let moon = (vec3<f32>(.007,.061,.084)*opening
               + vec3<f32>(.009,.083,.091)*back
               + vec3<f32>(.041,.026,.097)*western
               + vec3<f32>(.012,.044,.094)*eastern) * smoothstep(-.23,.31,up);
        c = mix(c, lower + upper + moon, .86 * G.misc.x);
    }
    return c;
}

// Piksel ve kare numarasından 0..1 arası gürültü. Tam sayılarla çalışır: sin() tabanlı
// gürültü büyük sayılarda duyarlığını yitirip düzenli çizgiler üretir, bu üretmez.
fn pixel_noise(px: vec2<f32>, frame: f32) -> f32 {
    let p = vec2<u32>(px);
    var x = p.x * 1664525u + p.y * 1013904223u + u32(frame) * 747796405u + 2891336453u;
    x = ((x >> ((x >> 28u) + 4u)) ^ x) * 277803737u;
    x = (x >> 22u) ^ x;
    return f32(x >> 8u) * (1.0 / 16777216.0);
}
