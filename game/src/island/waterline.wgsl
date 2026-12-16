// Combine the view through air with the refracted view inside the water.
// Both eyes occupy the same XZ position. The waterline crosses the field
// of view progressively even if the near plane clips a wave crest.
@group(1) @binding(0) var lower:texture_2d<f32>;
@group(1) @binding(1) var upper:texture_2d<f32>;
@group(1) @binding(2) var glass:sampler;
@vertex fn vs_line(@builtin(vertex_index)i:u32)->@builtin(position) vec4<f32>{
 return vec4<f32>(f32((i<<1u)&2u)*2.-1.,f32(i&2u)*2.-1.,0.,1.);
}
// The split lies on a small curved lens in front of the real eye. Each
// pixel tests the local water height, including pitch and swell direction.
// The edge reaches zero before either of the single-view passes takes over.
fn split_view(uv:vec2<f32>)->vec3<f32>{
    let boundary=waterline_lens(uv);
    let d=boundary.x;
    let fade=boundary.y;
    let normal=vec2<f32>(dpdx(d),dpdy(d));
    let grad=normal/(.000002+length(normal));
    let width=clamp(3.31*fwidth(d),.00041,.00172);
    let line=exp(-abs(d)*260.)*fade;
    let rim=1.-smoothstep(width*.27,width*1.53,abs(d-.00142));
    let edge=exp(-abs(d+.0036)*471.);
    let air=smoothstep(-width,width,d);
    let shift=grad*vec2<f32>(g.viewport.y/g.viewport.x,1.)*.0148*line;
    let glass_top=textureSampleLevel(upper,glass,uv-shift,0.).rgb;
    let glass_bed=textureSampleLevel(lower,glass,uv+shift*.78,0.).rgb;
    let dull=mix(g.weather.x,g.squall.y,g.solar.w);
    let silver=vec3<f32>(.63,.87,.94)*(.075+.29*g.sun.w+.21*sky_flash())*(1.-.5*dull);
    let body=mix(glass_bed,glass_top,air)*(1.-.16*line-.22*edge);
    return body+silver*rim*fade+vec3<f32>(.022,.086,.105)*line;
}

@fragment fn fs_line(@builtin(position) frag:vec4<f32>)->@location(0) vec4<f32>{
 let uv=frag.xy*g.viewport.zw;
 if(g.ocean.y>.5){return vec4<f32>(split_view(uv),1.);}
 let x=(uv.x-.5)*g.viewport.x*g.viewport.w;
 let level=(g.eye.y-g.weather.w)/.205;
 let t=g.weather.z;
 let line=.5+level*.94+g.gaze.y*.31;
 let wobble=.022*sin(x*6.-t*3.)+.012*sin(x*19.+t*2.)+.0035*sin(x*54.+t*5.);
 let dist=line-uv.y+wobble*(1.+g.weather.x);
 let edge=exp(-abs(dist)*33.);
 let shift=vec2<f32>(wobble*.32,.023)*edge;
 let top=textureSampleLevel(upper,glass,uv+shift,0.).rgb;
 let bed=textureSampleLevel(lower,glass,uv-shift,0.).rgb;
 let crest=exp(-abs(dist-.009)*256.)*.29;
 let col=mix(bed,top,smoothstep(-.015,.016,dist))*(1.-edge*.31);
 return vec4<f32>(col+vec3<f32>(.61,.89,.95)*crest,1.);
}
