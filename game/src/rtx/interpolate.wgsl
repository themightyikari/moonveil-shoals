// Endpoints are unjittered, full-resolution, UI-free colors. Motion and depth
// live at render resolution. Every flow points from the new pose to the old.
@group(0) @binding(0) var before: texture_2d<f32>;
@group(0) @binding(1) var after: texture_2d<f32>;
@group(0) @binding(2) var velocity: texture_2d<f32>;
@group(0) @binding(3) var z0: texture_2d<f32>;
@group(0) @binding(4) var z1: texture_2d<f32>;
@group(0) @binding(5) var old_velocity: texture_2d<f32>;
@group(0) @binding(6) var linear_sampler: sampler;
struct Camera {
    to_prior: mat4x4<f32>,
    offsets: vec4<f32>,
}
@group(0) @binding(7) var<uniform> camera: Camera;

struct V {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) @interpolate(flat) t: f32,
    @location(2) @interpolate(flat) jitter: vec4<f32>,
}

// Same 16-sample Halton cycle used by the renderer. Evaluate at the three
// triangle vertices. Previous and current pixel grids have different offsets.
fn jitter(index: u32) -> vec2<f32> {
    var n = vec2<u32>(index);
    let base = vec2<u32>(2u, 3u);
    var weight = vec2<f32>(1.0);
    var offset = vec2<f32>(0.0);
    for (var i=0u; i<5u; i++) {
        weight /= vec2<f32>(base);
        offset += vec2<f32>(n % base) * weight;
        n /= base;
    }
    return offset - 0.5;
}

@vertex fn vs(@builtin(vertex_index) i:u32, @builtin(instance_index) packed:u32)->V {
    let p = vec2<f32>(f32((i<<1u)&2u), f32(i&2u));
    let index = packed >> 3u;
    let offsets = vec4<f32>(jitter(((index+15u)&15u)+1u), jitter(index+1u))*camera.offsets.x;
    return V(vec4<f32>(p*2.0-1.0,0.0,1.0), vec2<f32>(p.x,1.0-p.y), f32(packed&7u)/6.0, offsets);
}

fn coord(px:vec2<f32>, size:vec2<f32>) -> vec2<i32> {
    return clamp(vec2<i32>(px),vec2<i32>(0),vec2<i32>(size)-1);
}

fn z_tolerance(z:f32, speed:f32) -> f32 {
    // Match Camera::framed (near 0.12, far 220). Use relative eye
    // distance, with tolerance for a moving fish approaching the camera.
    return clamp((220.0/219.88-z)*(0.015+0.0028*min(12.0,speed)),0.000035,0.005);
}

fn prior_depth(uv:vec2<f32>,z:f32) -> f32 {
    // A stationary post changes device depth when the swimmer advances.
    // Compare both endpoints in the same view before rejecting a match.
    let old=camera.to_prior*vec4<f32>(uv*vec2<f32>(2.,-2.)+vec2<f32>(-1.,1.),z,1.);
    return select(-1.,old.z/max(old.w,0.00001),old.w>0.00001);
}

@fragment fn fs(v:V)->@location(0) vec4<f32> {
    let size=vec2<f32>(textureDimensions(velocity));
    let uv=v.uv;
    let t=v.t;
    let a=textureSampleLevel(before,linear_sampler,uv,0.0).rgb;
    let b=textureSampleLevel(after,linear_sampler,uv,0.0).rgb;
    let still=mix(a,b,t);
    let p0=uv*size+v.jitter.xy;
    let p1=uv*size+v.jitter.zw;
    let i0=coord(p0,size);
    let i1=coord(p1,size);
    let za=textureLoad(z0,i0,0).x;
    let zb=textureLoad(z1,i1,0).x;
    let zb_old=prior_depth(uv,zb);
    let current=textureLoad(velocity,i1,0).xy;
    let prior=textureLoad(old_velocity,i0,0).xy;
    let speed2=max(dot(current,current),dot(prior,prior));

    // Find a neighboring fin vector even when this texel contains only
    // background. A nearby vector is only a proposal until both tests pass.
    let dx=textureGather(0,velocity,linear_sampler,p1/size);
    let dy=textureGather(1,velocity,linear_sampler,p1/size);
    let lengths=dx*dx+dy*dy;
    let local=max(max(lengths.x,lengths.y),max(lengths.z,lengths.w));
    if (max(local,speed2)<0.0144) {
        return vec4<f32>(still,1.0);
    }
    let strongest=select(select(3u,2u,lengths.z>=lengths.w),select(1u,0u,lengths.x>=lengths.y),
                          max(lengths.x,lengths.y)>=max(lengths.z,lengths.w));
    let edge=vec2<f32>(dx[strongest],dy[strongest]);

    // Invert the current velocity at the requested time. Never average
    // opposing motions across a silhouette. Validate the previous vector
    // against the current flow too, since a fin may have reversed direction.
    var motion=current;
    var best_z=2.0;
    var best_error=1e6;
    let reach=clamp(sqrt(max(speed2,local))*0.52+0.6,1.0,5.5);
    for(var i=0u;i<8u;i++) {
        var flow=current;
        if(i==1u) {flow=prior;}
        if(i==2u) {flow=edge;}
        if(i==3u) {flow=textureLoad(velocity,coord(p1-(1.0-t)*current,size),0).xy;}
        if(i>=4u) {
            let d=select(-reach,reach,(i&1u)!=0u);
            let delta=select(vec2<f32>(d,0.0),vec2<f32>(0.0,d),i>=6u);
            flow=textureLoad(velocity,coord(p1+delta,size),0).xy;
        }
        let speed=length(flow);
        if(speed>=0.23*size.y) {continue;}
        let src=p1-(1.0-t)*flow;
        let dst=p0+t*flow;
        if(any(min(src,dst)<vec2<f32>(0.0)) || any(max(src,dst)>=size)) {continue;}
        let q=coord(src,size);
        let residual=textureLoad(velocity,q,0).xy-flow;
        let err=dot(residual,residual);
        if(err>0.53+0.052*speed) {continue;}
        let new_z=textureLoad(z1,q,0).x;
        let old_z=textureLoad(z0,coord(dst,size),0).x;
        let expected=prior_depth((src-v.jitter.zw)/size,new_z);
        let tol=z_tolerance(min(old_z,expected),speed);
        let depth_error=abs(old_z-expected)/tol;
        if(depth_error>1.0) {continue;}

        // Prefer a genuinely nearer layer. On a continuous surface the
        // least flow/depth error wins, including a bias to the center sample.
        let score=err+0.33*depth_error+select(0.09,0.0,i==0u);
        if(new_z+tol<best_z || (abs(best_z-new_z)<=tol && score<best_error)) {
            best_z=new_z;
            best_error=score;
            motion=flow;
        }
        if(i==0u && score<0.11 && abs(za-zb_old)<tol && abs(local-speed2)<0.08 && local>0.02) {
            break;
        }
    }
    if(best_z>1.0) {
        // Use exposed water when one endpoint is occluded. Where both
        // endpoints agree, retain temporal blending instead of a hard cut.
        let tol=z_tolerance(min(za,zb_old),sqrt(speed2));
        let exposed=select(b,a,za>zb_old && zb_old>=0.);
        return vec4<f32>(mix(still,exposed,smoothstep(tol,2.0*tol,abs(za-zb_old))),1.0);
    }
    let offset=motion/size;
    let old_color=textureSampleLevel(before,linear_sampler,uv+t*offset,0.0).rgb;
    let new_color=textureSampleLevel(after,linear_sampler,uv-(1.0-t)*offset,0.0).rgb;
    // Fade the correction continuously around subpixel motion so remote
    // foliage and slow camera drift do not toggle between two filters.
    let moving=smoothstep(0.12,0.38,length(motion));
    return vec4<f32>(mix(still,mix(old_color,new_color,t),moving),1.0);
}
