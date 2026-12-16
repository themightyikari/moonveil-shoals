// Son işleme: hacimsel ışık hüzmeleri, bloom, ton eşleme, hafif mercek etkileri.

@group(1) @binding(0) var hdr_tex: texture_2d<f32>;
@group(1) @binding(1) var depth_tex: texture_depth_multisampled_2d;
@group(1) @binding(2) var bloom_tex: texture_2d<f32>;
@group(1) @binding(3) var samp_lin: sampler;

struct PostOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_post(@builtin(vertex_index) i: u32) -> PostOut {
    var o: PostOut;
    let p = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    o.pos = vec4<f32>(p * 2.0 - vec2<f32>(1.0, 1.0), 0.0, 1.0);
    o.uv = vec2<f32>(p.x, 1.0 - p.y);
    return o;
}

fn tonemap(x: vec3<f32>) -> vec3<f32> {
    // Filmsel eğri: parlak bölgeler yumuşakça doyar.
    let a = 2.51;
    let b = 0.03;
    let c = 2.43;
    let d = 0.59;
    let e = 0.14;
    return saturate((x * (a * x + vec3<f32>(b))) / (x * (c * x + vec3<f32>(d)) + vec3<f32>(e)));
}

@fragment
fn fs_post(in:PostOut)-> @location(0) vec4<f32> {return shade(in,false);}
// Match the non-jittered, current-to-previous pixel offsets on animated geometry.
// Reconstruct with this frame's jittered inverse, then project with the old stable view.
@fragment
fn fs_camera_motion(in: PostOut) -> @location(0) vec2<f32> {
    let depth = textureLoad(depth_tex,vec2<i32>(in.pos.xy),0);
    let ndc = vec4<f32>(in.uv * vec2<f32>(2.0,-2.0) + vec2<f32>(-1.0,1.0), depth, 1.0);
    let old = G.previous * (G.inv_view_proj * ndc);
    return screen_flow(old, in.pos.xy);
}

struct DLInput {
 @location(0) color:vec4<f32>,
 @location(1) depth:f32,
}
@fragment
fn fs_input(in:PostOut)->DLInput{
 let rgb=shade(in,true).rgb;
 return DLInput(vec4<f32>(pow(max(rgb,vec3<f32>(0.0)),vec3<f32>(1.0/2.2)),1.0),textureLoad(depth_tex,vec2<i32>(in.uv * G.screen.xy),0));
}
// Paired horizons at two physical scales, measured in view space. Opposing
// slopes cancel on flat sand. Reject disjoint surfaces behind a silhouette.
fn basin_z(d:f32)->f32 {
    return 26.4 / (220. - d * 219.88);
}
fn basin_tap(px:vec2<i32>, z:f32, radius:f32)->f32 {
    let d = textureLoad(depth_tex,clamp(px,vec2<i32>(0),vec2<i32>(G.screen.xy)-1),0);
    let dz = z - basin_z(d);
    return dz*inverseSqrt(radius*radius + dz*dz) * (1.-smoothstep(radius*1.46,radius*4.8,abs(dz)));
}
fn contact_veil(px:vec2<i32>,depth:f32)->f32 {
    let z=basin_z(depth);
    if(z>36.) {return 1.;}
    var shade=0.;
    for(var i=0;i<12;i++){
        let a=f32(i)*1.94161;
        let r=.042*exp2(f32(i)*.32);
        let delta=vec2<i32>(round(vec2<f32>(cos(a),sin(a))*max(1.,r*G.screen.y*1.31/z)));
        let paired=basin_tap(px+delta,z,r)+basin_tap(px-delta,z,r);
        shade+=clamp(paired-.065,0.,1.);
    }
    return 1.-.63*shade/12.*(1.-smoothstep(21.,36.,z));
}
fn shade(in: PostOut, temporal:bool) -> vec4<f32> {
    let t = G.cam_pos.w;
    let c = in.uv - vec2<f32>(0.5, 0.5);
    var col=textureSampleLevel(hdr_tex,samp_lin,in.uv,0.0).rgb;
    // Temporal color must line up with depth and velocity. Keep chromatic
    // displacement and lens wobble out of the inputs to reconstruction.
    if (!temporal) {
    // Suyun kırılmasından gelen çok hafif dalgalanma.
    let wob = vec2<f32>(sin(in.uv.y * 9.0 + t * 0.7), cos(in.uv.x * 7.0 + t * 0.6)) * 0.0007;
    let uv = in.uv + wob;
    let ca = c * dot(c, c) * 0.00039;
    col = textureSampleLevel(hdr_tex, samp_lin, uv, 0.0).rgb;
    col.r = textureSampleLevel(hdr_tex, samp_lin, uv + ca, 0.0).r;
    col.b = textureSampleLevel(hdr_tex, samp_lin, uv - ca, 0.0).b;

    let dx=vec2<f32>(G.screen.z,0.0);
    let dy=vec2<f32>(0.0,G.screen.w);
    let av=0.25*(textureSampleLevel(hdr_tex,samp_lin,uv+dx,0.0).rgb+textureSampleLevel(hdr_tex,samp_lin,uv-dx,0.0).rgb+textureSampleLevel(hdr_tex,samp_lin,uv+dy,0.0).rgb+textureSampleLevel(hdr_tex,samp_lin,uv-dy,0.0).rgb);
    let bound=0.35*col+vec3<f32>(0.001);
    col+=G.deep.w*clamp(col-av,-bound,bound);
    }
    // Hacimsel ışık hüzmeleri: bakış ışını boyunca yürüyüp hüzme maskesini topla.
    let px = vec2<i32>(in.uv * G.screen.xy);
    let depth = textureLoad(depth_tex, px, 0);
    col*=contact_veil(px,depth);
    let ndc = vec4<f32>(in.uv.x * 2.0 - 1.0, 1.0 - in.uv.y * 2.0, depth, 1.0);
    let wp4 = G.inv_view_proj * ndc;
    let wp = wp4.xyz / wp4.w;
    let ro = G.cam_pos.xyz;
    let full = wp - ro;
    let dist = min(length(full), 75.0);
    let rd = normalize(full);
    // Integrate a refracted light column in world space. Both surface
    // projection and optical depth are affine along a submerged ray.
    let frame = floor(t * 60.);
    // Long rays cover many water cells. Limit the screen-space dither
    // in world units so the background does not glitter behind the reef.
    let sample_offset = 0.5 + (pixel_noise(in.pos.xy, 0.) - 0.5) * min(0.06, 0.50/max(dist,1.));
    let submerged = min(dist, (G.amb_up.w - ro.y) / max(rd.y, 0.001));
    let steps = 14;
    let stride = submerged / f32(steps);
    let origin = surface_hit(ro);
    let travel = surface_hit(ro + rd * submerged) - origin;
    let attenuation = G.absorb.g - rd.y * 0.090;
    var trans = exp(-(G.amb_up.w - ro.y)*0.090 - attenuation * stride * sample_offset);
    let falloff = exp(-stride * attenuation);
    var acc = 0.0;
    for (var j = 0; j < steps; j++) {
        let s = (f32(j) + sample_offset) / f32(steps);
        let caustic = textureSampleLevel(caustic_tex, samp_repeat, (origin + travel * s) * 0.027, 0.0);
        let beam = smoothstep(0.12, 0.90, caustic.g);
        let focus = 0.68 + 0.32 * saturate(caustic.r);
        acc += beam * beam * trans * focus;
        trans *= falloff;
    }
    let toward_sun = pow(saturate(dot(rd, -G.sun_dir.xyz)), 3.0);
    let scatter = G.sun_col.rgb * vec3<f32>(0.50, 0.91, 1.0) * G.sun_dir.w * G.misc.z;
    col += scatter * acc * stride * 0.017 * (0.51 + 0.98 * toward_sun);
    col += textureSampleLevel(bloom_tex, samp_lin, in.uv, 0.0).rgb * 0.10 * G.deep.z;

    // Fold the narrow crest into wider converging shafts. The streaks
    // follow the sun and fade out before foreground subjects.
    let ray_axis = rd.x - rd.y * (0.18 + G.sun_dir.x / min(G.sun_dir.y, -0.18));
    let q = ray_axis * 0.83 + 0.016 * sin(0.21*t + 2.4*ray_axis);
    let v = textureSampleLevel(noise_tex,samp_repeat,vec2<f32>(q * 0.89,0.027*t),1.2).rg;
    let fluted = 0.5 + 0.5*cos(47.0*q + 2.8*v.r - t*0.09);
    let bands = smoothstep(0.32,0.87,v.r) * (0.31+1.12*fluted*fluted)
              + 0.63 * smoothstep(0.57,0.88,v.g);
    let veil = pow(smoothstep(-.16,.37,rd.y), 2.4) * smoothstep(5.0,32.0,dist);
    col += scatter * 0.085 * bands * veil;

    // A local cloud is stirred up under and just downstream of a large
    // swimmer. Sample its column at the depth of the swimmer and stop at
    // opaque scenery. Fine ripples stay on the geometry in the scene pass.
    if (abs(G.wake.w) > 0.01 && rd.y < 0.0) {
        let along = clamp(dot(G.wake.xyz-ro,rd),0.,dist);
        let p = ro + rd * along;
        let amount = wake_strength(p);
        if (amount > 0.001 && p.y < G.amb_dn.w + 3.45) {
            let drift = vec2<f32>(sign(G.wake.w) * 0.022, -0.035) * t;
            let cloud = textureSampleLevel(noise_tex,samp_repeat,p.xy * vec2<f32>(0.092,0.133) + drift,1.35);
            let above = max(p.y - G.amb_dn.w, 0.);
            let thickness = 0.55 + 1.93 * cloud.r;
            let mask = 1. - smoothstep(0.10,thickness,above);
            let silt = 0.18 * G.amb_up.rgb + 0.059 * G.sun_col.rgb + vec3<f32>(0.022,0.019,0.015);
            col = mix(col,silt,amount*mask*(0.17+0.42*cloud.g));
        }
    }
    col = tonemap(col * G.misc.w);
    let lum=dot(col,vec3<f32>(0.2126,0.7152,0.0722));
    col=max(vec3<f32>(0.),mix(vec3<f32>(lum),col,1.032));
    col=mix(col,col*vec3<f32>(.94,.90,1.083),1.-smoothstep(.05,.4,lum));
    col = col * (1.0 - dot(c, c) * 0.5);
    // Çok hafif kumlanma, ekranın gördüğü (gama) uzayda eklenir: koyu tonlarda da açık tonlarda
    // da aynı incelikte kalır ve yumuşak geçişlerdeki basamaklanmayı örter.
    if(temporal){return vec4<f32>(col,1.0);}
    let grain = pixel_noise(in.pos.xy, frame + 7.0) - 0.5;
    let shown = pow(max(col, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2)) + vec3<f32>(grain * 0.006);
    col = pow(max(shown, vec3<f32>(0.0)), vec3<f32>(2.2));
    return vec4<f32>(col, 1.0);
}
