// Keep depth and motion registered on a fixed neural input grid when
// adaptive quality changes only the raster grid. No mixing across silhouettes.
@group(0) @binding(0) var velocity: texture_2d<f32>;

struct V {
    @builtin(position) pos:vec4<f32>,
    @location(0) uv:vec2<f32>,
};
@vertex fn vs(@builtin(vertex_index) i:u32)->V{
    let p=vec2<f32>(f32((i<<1u)&2u),f32(i&2u));
    return V(vec4<f32>(2.*p-1.,0.,1.),vec2<f32>(p.x,1.-p.y));
}
@fragment fn fs(v:V)->@location(0) vec2<f32> {
    let size=vec2<f32>(textureDimensions(velocity));
    let factor=1./(size*vec2<f32>(dpdx(v.uv.x),dpdy(v.uv.y)));
    return textureLoad(velocity,vec2<i32>(v.uv*size),0).xy*factor;
}
