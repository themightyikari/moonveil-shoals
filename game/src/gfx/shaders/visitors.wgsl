// Single static mesh per animal. World placement, limb phase and mouth
// aperture are functions of time, shared by colour, shadow and velocity.
@group(0) @binding(6) var visitor_bed: texture_2d<f32>;

struct VIn {
    @location(0) p: vec3<f32>,
    @location(1) n: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) tags: vec4<f32>,
    @location(4) id: u32,
};
struct Surface {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) model: vec3<f32>,
    @location(3) uv: vec2<f32>,
    @location(4) @interpolate(flat) species: u32,
    @location(5) @interpolate(flat) material: u32,
    @location(6) tissue: vec3<f32>,
};
struct Motion {
    @builtin(position) clip: vec4<f32>,
    @location(0) previous: vec4<f32>,
};
struct Pose {
    p: vec3<f32>,
    n: vec3<f32>,
    tissue: vec3<f32>,
};

fn spin(v:vec2<f32>, angle:f32)->vec2<f32> {
    return v*cos(angle)+vec2<f32>(-v.y,v.x)*sin(angle);
}

// The short power stroke and slower refill share a clock, even between
// passes. The mantle, fins and arms feel that impulse at different times.
fn squid_clock(t:f32)->f32 {
    return 2.51*t+.38*sin(.72*t);
}

// Spherical tangents keep each segment at its rest length while the
// muscular arms fan, furl and catch up to the jet. The two much longer
// feeding tentacles carry a slower wave into their paddle-shaped clubs.
fn arm_tangent(u:f32,axis:vec2<f32>,clock:f32,phase:f32,roll:f32,long:bool)->vec3<f32> {
    let push=cos(clock-u*select(2.5,4.25,long));
    if long {
        let side=sign(axis.y);
        let w=phase-7.7*u;
        let club=smoothstep(.67,.96,u);
        let lift=side*.295-.151 + (.51+.42*u)*sin(w)
               + .23*cos(clock-5.5*u+side*.49) + .68*club*sin(roll-2.6*u);
        let yaw=axis.y*(.19-.13*push)+.36*sin(roll-5.2*u)+.15*club*cos(w);
        let bend=lift*(.40+.60*smoothstep(.0,.26,u))*(1.-.23*push);
        return vec3<f32>(-cos(bend)*cos(yaw),sin(bend),cos(bend)*sin(yaw));
    }
    // Open the short arms as the jet releases, then trail the next
    // contraction down each arm so the fan reads even in silhouette.
    let fan=.90-.48*u-.42*push;

    let opening=smoothstep(0.,.25,u);
    let flare=opening*(.64+.30*u)*sin(phase-6.7*u);
    let hook=smoothstep(.55,1.,u)*(-1.22+.68*cos(roll-4.*u));
    let bend=clamp(fan+flare+hook,-2.30,1.45);
    let twist=opening*(.23+.35*u)*sin(roll-6.1*u)+.12*cos(phase-4.*u);
    let sweep=axis*sin(bend)*cos(twist)+vec2<f32>(-axis.y,axis.x)*sin(twist);
    return vec3<f32>(-cos(bend)*cos(twist),sweep);
}

// Shortest rotation from the rest axis (-X) to the current local tangent.
// Transport the cross-section, suckers and surface normals together.
fn turn_arm(v:vec3<f32>,dir:vec3<f32>)->vec3<f32> {
    let axis=vec3<f32>(0.,dir.z,-dir.y);
    let f=cross(axis,v);
    return v+f+cross(axis,f)/max(.08,1.-dir.x);
}

fn squid_arm(a:VIn,t:f32,long:bool)->Pose {
    let s=a.tags.z;
    let w=a.tags.w;
    let axis=vec2<f32>(cos(w),sin(w));
    let root=vec3<f32>(-.014,axis*select(.036,.020,long));
    let span=a.uv.y*s;
    let d=a.p-root+vec3<f32>(span,0.,0.);
    let clock=squid_clock(t);
    let phase=t*(select(2.77,2.08,long)+.24*sin(w*3.7))+w*2.71+.47*sin(t*.83+w);
    let roll=t*(1.69+.27*axis.x)+w*3.34;
    // Fixed-cost midpoint integration for a continuous centerline. The
    // root remains fixed; increasing distance accumulates more phase lag.
    var sum=vec3<f32>(0.);
    for(var j=0; j<8; j++) {
        sum+=arm_tangent(s*(f32(j)+.5)*.125,axis,clock,phase,roll,long);
    }
    let dir=arm_tangent(s,axis,clock,phase,roll,long);
    let center=root+sum*(span*.125);
    let p=center+turn_arm(d,dir);
    return journey(1u,t,p,turn_arm(a.n,dir));
}

// Two rotations in the arm's radial plane keep the end coils free to
// unfurl past a half turn without a normal flip. x is the radial bend,
// y is a smaller lateral reach that sweeps the arm through the water.
fn octo_angles(u:f32,phase:f32,beat:f32,hook:f32,side:f32)->vec2<f32> {
    let phase_lag=phase-5.9*u;
    let fan=.66-.49*u-.29*cos(beat-2.8*u);
    let wave=(.23+.67*u)*sin(phase_lag)+.19*sin(phase_lag*1.57+side);
    let wrist=max(0.,u-.60);
    let bend=fan+wave-wrist*hook;
    let sweep=(.14+.36*u)*cos(phase*.81-4.4*u+side);
    return vec2<f32>(bend,sweep);
}

fn octo_rotate(v:vec3<f32>,axis:vec2<f32>,angles:vec2<f32>)->vec3<f32> {
    let lateral=vec2<f32>(-axis.y,axis.x);
    let xz=spin(vec2<f32>(v.x,dot(v.yz,lateral)),-angles.y);
    let xy=spin(vec2<f32>(xz.x,dot(v.yz,axis)),-angles.x);
    return vec3<f32>(xy.x,axis*xy.y+lateral*xz.y);
}

fn octo_local(a:VIn,t:f32)->Pose {
    let u=a.tags.z;
    let w=a.tags.w;
    let axis=vec2<f32>(cos(w),sin(w));
    let root=vec3<f32>(-.033,-.031,0.)+vec3<f32>(0.,axis*.088);
    let span=a.uv.y*u;
    let offset=a.p-root+vec3<f32>(span,0.,0.);
    let phase=t*(2.08+.26*axis.y)+2.58*w+.33*sin(.77*t+w);
    let hook=7.75+5.6*sin(1.41*t+2.17*w)+1.23*cos(phase);
    let beat=2.54*t;
    var sum=vec3<f32>(0.);
    for (var j=0; j<10; j++) {
        let ang=octo_angles(u*(f32(j)+.5)*.1,phase,beat,hook,w);
        sum+=octo_rotate(vec3<f32>(-1.,0.,0.),axis,ang);
    }
    let end=octo_angles(u,phase,beat,hook,w);
    let p=root+sum*(span*.1)+octo_rotate(offset,axis,end);
    return Pose(p,octo_rotate(a.n,axis,end),root);
}

fn web_point(a:VIn,t:f32,k:f32)->Pose {
    var b=a;
    let w=(k+.31)*TAU/8.;
    let axis=vec2<f32>(cos(w),sin(w));
    let span=.695+.073*cos(k*2.39);
    b.tags.w=w;
    b.uv.y=span;
    b.p=vec3<f32>(-.033-span*a.tags.z,vec2<f32>(-.031,0.)+.088*axis);
    b.n=vec3<f32>(0.,axis);
    return octo_local(b,t);
}

// A visitor travels between two points beyond the viewport. The same
// crossing number is used for the prior sample at a clock boundary.
fn journey(id:u32,t:f32,p:vec3<f32>,n:vec3<f32>)->Pose {
    let k=f32(id);
    let lap=floor((G.cam_pos.w+18.)/58.);
    let seed=hash11(lap+0.3*k)*TAU;
    let preview=G.ocean.y>1.5 && G.ocean.y<7.5;
    let octo=id==2u;
    let turtle=id==0u;
    let squid=id==1u;
    let shark=id==3u || id==4u;
    let crossing=(t-58.*lap)/18.;
    let clock=select(t+seed,t,preview);
    let pace=array<f32,6>(.83,1.65,1.38,1.24,.62,.91);
    let speed=pace[id];
    let wave=sin(clock*.43*speed);
    // Cruise along the open channel in front of the high fans. The opening
    // view is 40 degrees at z=16. Keep the animal's physical dimensions and
    // world route independent of the diver's zoom, FOV and output aspect.
    let z=select(2.1+1.3*cos(crossing*2.9)+.65*wave,5.24+.73*sin(t*.39),preview);
    let height=(16.-5.24)*tan(20.*PI/180.);
    let width=height*16./9.;
    var size=4.78;
    var level=.41;
    if turtle {size=3.52;level=.72;}
    if squid {size=5.93;level=-1.37;}
    if octo {size=3.17;level=-3.18;}
    if id==4u {size=7.27;level=.21;}
    if id==5u {size=6.79;level=-.43;}
    let aspect_limit=min(width*1.33,height*2.07);
    if preview {
        size=aspect_limit*select(1.,.80,turtle || octo);
        if squid {size*=.92;}
        level=-.52-select(0.,.19,id==5u)+select(0.,.41,octo || turtle);
    }
    let way=select(select(-1.,1.,cos(seed)>0.),-1.,preview);
    size*=G.visitor_style.x;
    let extent=26.2;
    var x=crossing*extent*way;
    let arc=array<f32,6>(.427,.319,.418,.556,.241,.317);
    var yaw=-arc[id]*sin(crossing*2.9)+.12*wave;
    if preview {
        x=-.147*width*sin(t*.31)+select(0.,-.08*size,squid);
        yaw=.39+.21*sin(t*.36)+select(0.,.09,shark);
    }
    var jet=select(0.,.057*sin(t*2.54),octo);
    if squid {
        let pump=squid_clock(t);
        jet=.178*(sin(pump)+.245*sin(2.*pump));
    }
    // Rise over the two outer shelves as the animal enters or leaves.
    let bank=smoothstep(.8,8.6,abs(x));
    let cruise=mix(level,max(.84, level),bank)+2.3*smoothstep(10.,20.,abs(x));
    let y=select(cruise,level,preview)+select(.54,.22,preview)*wave+jet*select(1.,.24,squid);
    let center=vec3<f32>(x+way*jet,y,z);
    let pitch=select(.12,.054,shark)*cos(clock*.43*speed);
    let f=normalize(vec3<f32>(way*cos(yaw),pitch,sin(yaw)));
    let side=normalize(cross(f,vec3<f32>(0.,1.,0.)));
    let up=cross(side,f);
    let tilt=select(.10,.16,preview)+select(.0,.33,turtle)+select(.0,.10,id==5u);
    var roll=way*(tilt+.14*sin(clock*.61));
    if id==3u {
        // A slow bank reveals the ventral slit beneath the cephalofoil.
        roll=way*(-.20-.38*cos(clock*.46));
    }
    let frame=mat3x3<f32>(f,up*cos(roll)+side*sin(roll),side*cos(roll)-up*sin(roll));
    return Pose(center+frame*p*size,frame*n,center);
}

fn pose(a:VIn,t:f32)->Pose {
    var p=a.p;
    var n=a.n;
    let id=a.id;
    let joint=u32(round(a.tags.y));
    let s=a.tags.z;
    let side=a.tags.w;
    if id==0u || id==5u {
        // Turtles fly through the water with a slow recovery stroke.
        // The plesiosaur has two active pairs, driven out of phase.
        if joint==1u || joint==2u {
            let rear=joint==2u;
            let plesio=id==5u;
            let anchor=select(select(.116,.113,rear),.06,plesio);
            let phase=t*select(2.21,1.77,plesio)-s*.72-select(0.,2.43,rear);
            let beat=select(select(.95,.37,rear),.77,plesio);
            let angle=side*beat*(.89*sin(phase)+.11*sin(2.*phase)) * smoothstep(.0,.34,s);
            let root=vec2<f32>(select(-.042,-.018,plesio),anchor*side);
            let yz=root+spin(p.yz-root,angle);
            p=vec3<f32>(p.x+.047*s*s*cos(phase),yz);
            n=vec3<f32>(n.x,spin(n.yz,angle));
        }
        // Intermittent nips on a slow glide. The two halves hinge
        // before the head pose so the palate follows every neck bend.
        if joint==7u && (a.tags.x==0. || a.tags.x==12.) {
            let plesio=id==5u;
            let pivot=select(vec2<f32>(.436,.016),vec2<f32>(.409,.163),plesio);
            let phase=select(1.86,1.17,plesio)*t+.64*sin(.93*t);
            let nip=pow(.5+.5*sin(phase),6.);
            let jaw=-s*(.015+select(.315,.457,plesio)*nip);
            p=vec3<f32>(pivot+spin(p.xy-pivot,jaw),p.z);
            n=vec3<f32>(spin(n.xy,jaw),n.z);
        }
        if id==5u {
            let neck=smoothstep(.036,.452,p.x);
            let tail=1.-smoothstep(-.57,-.26,p.x);
            p.y+=.028*neck*sin(t*1.51-4.4*p.x);
            p.z+=.043*neck*cos(t*1.06-4.*p.x)+.078*tail*sin(t*2.16+7.*p.x);
        } else if joint==7u {
            let bend=.16*sin(.84*t)*smoothstep(.18,.38,p.x);
            p=vec3<f32>(vec2<f32>(.24,0.)+spin(p.xy-vec2<f32>(.24,0.),bend),p.z);
            n=vec3<f32>(spin(n.xy,bend),n.z);
        }
    }
    if id==1u {
        if joint==3u || joint==9u { return squid_arm(a,t,joint==9u); }
        // Preserve the head and the tentacle sockets. The broad fins
        // undulate from the same contracting mantle as the body.
        let clock=squid_clock(t);
        let pulse=.5+.5*cos(clock+.56-p.x*1.31);
        let breath=smoothstep(.072,.203,p.x)*(pulse*pulse*pulse-.19);
        let radius=1.-.144*breath;
        p=vec3<f32>(p.x+.024*breath,p.yz*radius);
        n=normalize(vec3<f32>(n.x,n.yz/radius));
        if joint==4u {
            let ripple=clock+.63*sin(t*.88)-p.x*14.-s*1.44;
            let angle=side*(.57*sin(ripple)+.145*sin(2.*ripple-4.7*s))*s;
            p=vec3<f32>(p.x,spin(p.yz,angle));
            n=vec3<f32>(n.x,spin(n.yz,angle));
        }
    }
    if id==2u {
        let pulse=2.54*t;
        let squeeze=pow(.5+.5*cos(pulse),3.);
        if joint==3u {
            let arm=octo_local(a,t);
            return journey(2u,t,arm.p,arm.n);
        } else if joint==10u {
            let k=round(side*8./TAU-.31);
            let left=web_point(a,t,k);
            let right=web_point(a,t,select(k+1.,0.,k>6.5));
            let w=a.uv.y;
            let normal=normalize(mix(left.n,right.n,w));
            let cup=.018*sin(PI*w)*(.52+.48*cos(pulse-8.*s+side));
            return journey(2u,t,mix(left.p,right.p,w)-normal*cup,normal);
        } else if joint==6u {
            let breath=smoothstep(.07,.21,p.x)*squeeze;
            let pivot=.125;
            p.y=pivot+(p.y-pivot)*(1.-.089*breath);
            p.z*=1.-.084*breath;
            p.x+=.02*breath;
        }
    }
    if id==3u || id==4u {
        let whale=id==4u;
        if joint==5u {
            // The oral roof remains rigid. The jaw pulls the inner lining
            // down as water is filtered across the branchial basket.
            let pump=.5+.5*sin(.99*t+.44);
            let snap=pow(.5+.5*sin(1.58*t+sin(.43*t)),8.);
            let gape=-s*select(.019+.387*snap,.052+.277*pump*pump,whale);
            let pivot=select(vec2<f32>(.253,-.041),vec2<f32>(.262,-.021),whale);
            p=vec3<f32>(pivot+spin(p.xy-pivot,gape),p.z);
            n=vec3<f32>(spin(n.xy,gape),n.z);
        }
        if joint==1u || joint==2u {
            let angle=side*(.097*sin(1.72*t-.75*s)+.06*side*cos(.91*t))*s;
            p=vec3<f32>(p.x,spin(p.yz,angle));
            n=vec3<f32>(n.x,spin(n.yz,angle));
        }
        // Travelling wave through the narrow wrist. A little shortening
        // along X preserves projected spine length during a hard flex.
        let h=clamp(.28-p.x,0.,.89);
        let phase=select(3.17,2.12,whale)*t-7.3*h;
        let amp=select(.185,.153,whale);
        let angle=amp*(2.*h*sin(phase)-7.3*h*h*cos(phase));
        p.z+=amp*h*h*sin(phase);
        p.x+=.052*h*h*(.4+.6*sin(phase)*sin(phase))+p.z*.24*angle;
        let xz=spin(n.xz,-angle);
        n=vec3<f32>(xz.x,n.y,xz.y);
    }
    return journey(id,t,p,n);
}

@vertex
fn vs_main(a:VIn)->Surface {
    let d=pose(a,G.cam_pos.w);
    return Surface(G.view_proj*vec4<f32>(d.p,1.),d.p,d.n,a.p,a.uv,a.id,u32(a.tags.x),d.tissue);
}
@vertex
fn vs_shadow(a:VIn)->@builtin(position) vec4<f32> {
    return G.light_vp*vec4<f32>(pose(a,G.cam_pos.w).p,1.);
}
@vertex
fn vs_motion(a:VIn)->Motion {
    let now=G.view_proj*vec4<f32>(pose(a,G.cam_pos.w).p,1.);
    var prior=now;
    if G.jitter.z>0. {
        prior=G.previous*vec4<f32>(pose(a,G.ocean.w).p,1.);
    }
    return Motion(now,prior);
}
@fragment
fn fs_velocity(a:Motion)->@location(0) vec2<f32> {
    return screen_flow(a.previous, a.clip.xy);
}

// Cell distance and identity for overlapping keratin scutes. Two offset
// rectangular grids form a hexagonal lattice without an iterative search.
fn scute(q:vec2<f32>)->vec3<f32> {
    let unit=vec2<f32>(1.,1.73205);
    let a=(fract(q/unit+.5)-.5)*unit;
    let b=(fract(q/unit)-.5)*unit;
    let r=select(b,a,dot(a,a)<dot(b,b));
    let id=hash21(floor((q-r)*2.+.5));
    let h=max(abs(r.x),dot(abs(r),vec2<f32>(.5,.866025)));
    return vec3<f32>(h,id,length(r));
}

@fragment
fn fs_main(i:Surface)->@location(0) vec4<f32> {
    let p=i.model;
    var n=normalize(i.normal);
    let eye=normalize(G.cam_pos.xyz-i.world);
    let l=-G.sun_dir.xyz;
    let half_vector=normalize(eye+l);
    let id=i.species;
    let material=i.material;
    let uv=p.xy+vec2<f32>(.32,.68)*p.z;
    // All texture gradients are evaluated uniformly. Fine pattern contrast
    // fades before individual flecks become smaller than a projected pixel.
    let micro=textureSample(noise_tex,samp_repeat,uv*13.92);
    let cells=textureSample(noise_tex,samp_repeat,(uv+p.zx*.29)*3.17);
    let clouds=textureSample(noise_tex,samp_repeat,uv*.947);
    let dx=length(fwidth(p));
    let details=1.-smoothstep(.003,.018,dx);
    let dust=micro.g-.5;
    let grain=cells.r-.5;
    let relief=vec3<f32>(micro.rg-.5,cells.g-.5);
    let soft=select(.153,.34,id==2u || id==0u);
    if material!=3u && material!=4u { n=normalize(n+soft*details*relief); }
    var col=vec3<f32>(.26,.36,.43);
    var rough=.56;
    var shine=.11;
    let t=G.cam_pos.w;
    if id==0u {
        let shell=material==2u || material==10u;
        if shell {
            let model=(p.xz+vec2<f32>(.054,0.))/vec2<f32>(.37,.263);
            let d=length(model*vec2<f32>(1.,1.-.116*model.x));
            let a=atan2(model.y,model.x);
            let tile=scute(model*vec2<f32>(2.62,1.92)+.213*(clouds.rg-.5)+.038*vec2<f32>(grain,dust));
            let rings=53.*tile.z+tile.y*10.+grain*6.;
            let pale_ring=.5+.5*sin(rings);
            n=normalize(n+details*.065*vec3<f32>(cos(rings),0.,sin(rings)));
            let tortoise=mix(vec3<f32>(.029,.018,.006),vec3<f32>(.396,.214,.042),
                clamp(tile.y*.33+.18*pale_ring+grain*.79+.42*clouds.g,0.,1.));
            let edge=smoothstep(.442,.493,tile.x);
            let amber=mix(tortoise,vec3<f32>(.398,.269,.087),smoothstep(.406,.46,tile.x));
            col=mix(amber,vec3<f32>(.033,.021,.012),edge*.93);
            let margin=smoothstep(.816,.85,d);
            let ridge=abs(fract(a*24./TAU+.5)-.5);
            let rim=mix(vec3<f32>(.056,.033,.013),vec3<f32>(.53,.394,.139)*(.78+1.13*grain),
                    (.36+.64*smoothstep(.88,1.,d))*smoothstep(.02,.083,ridge));
            col=mix(col,rim,margin);
            if material==10u { col=rim*1.27; }
            shine=.23;
            rough=.46;
        } else {
            let plane=select(p.xy+vec2<f32>(.27,.51)*p.z,p.xz+.16*p.y,material==7u);
            let tile=scute(plane*vec2<f32>(38.,33.)+.81*(clouds.gb-.5)+.49*(cells.bg-.5));
            let seam=smoothstep(.392,.471,tile.x+.043*grain)*details;
            let pattern=mix(vec3<f32>(.035,.046,.019),vec3<f32>(.246,.201,.068),tile.y);
            col=mix(pattern,vec3<f32>(.69,.561,.274),seam*(.50+.43*cells.r));
            col*=clamp(.82+.72*(clouds.b-.4)+grain*.43,.38,1.47);
            let chin=1.-smoothstep(-.031,.033,p.y);
            if material==1u { col=vec3<f32>(.822,.668,.338); }
            if material==0u { col=mix(col,vec3<f32>(.79,.692,.407),chin*.87); }
        }
    }
    if id==1u || id==2u {
        let stipple=smoothstep(.572,.80,micro.r+.16*grain)*details;
        if id==1u {
            let stripe=smoothstep(.4,.97,cos(165.*uv.y+12.*grain+8.*clouds.g));
            let edge=smoothstep(.03,.092,abs(p.z));
            let top=vec3<f32>(.341,.025,.021);
            let pale=vec3<f32>(.769,.347,.265);
            col=mix(top,pale,clamp(.29-.22*stripe+.89*grain+.23*edge-.39*stipple,0.,1.));
            col=mix(col,vec3<f32>(.799,.485,.361),(.62+.39*grain)*(1.-smoothstep(-.065,.01,p.y)));
            // Skin coordinates stay attached through the bend. A soft
            // chromatophore flush travels from the neck to the clubs.
            if material==0u && p.x < -.06 {
                let flush=.5+.5*cos(squid_clock(t)+10.2*p.x+3.*grain);
                let club=smoothstep(.755,.844,i.uv.x)*smoothstep(.70,.78,i.uv.y);
                let hue=vec3<f32>(.37,.053,.031)*(1.02+.54*grain);
                col=mix(col,hue,(.21*flush+.14*club)*smoothstep(.06,.144,-p.x));
                col+=vec3<f32>(.12,.072,.056)*club*smoothstep(.56,.77,micro.r+.17*cells.g);
            }
            if material==7u {
                let tissue=sin(118.*p.x+51.*p.z+4.*grain);
                let irid=pow(.5+.5*cos(6.*p.x+t*2.51),3.);
                col=mix(top,pale,.36+.38*grain+.14*tissue+.17*irid);
                col+=vec3<f32>(.16,.065,.014)*irid*smoothstep(.48,.66,micro.g);
            }
            if material==1u { col=pale; }
        } else {
            // Sample sediment under the moving animal. Occlusion and chalk
            // shift both hue and fleck contrast as the animal crosses each
            // patch. Banks of chromatophores change a little out of phase.
            let ground=(i.tissue.xz+vec2<f32>(16.,24.))/32.;
            let bed=textureSampleLevel(visitor_bed,samp_repeat,ground,3.);
            let reef=G.cam_right.w;
            var terrain=vec3<f32>(.257,.351,.247);
            if reef==1. {terrain=vec3<f32>(.55,.167,.086);}
            if reef==2. || reef==3. {terrain=vec3<f32>(.22,.164,.384);}
            if reef==4. || reef==5. {terrain=vec3<f32>(.126,.318,.215);}
            if reef==6. {terrain=vec3<f32>(.39,.295,.169);}
            let low=1.-smoothstep(.6,4.,i.tissue.y-G.amb_dn.w);
            let rest=.5+.5*sin(.74*t+clouds.r*2.1);
            let blend=clamp(.15+.47*low+.74*rest,0.,1.);
            let hue=terrain*clamp(.54+.93*bed.b-.46*bed.a,.32,1.33);
            let mottling=smoothstep(.32,.68,clouds.b+.31*grain+.18*rest);
            col=mix(vec3<f32>(.396,.043,.014),hue,blend);
            col*=clamp(.39+.68*mottling+1.08*grain-.62*stipple,.14,1.6);
            col=mix(col,vec3<f32>(.79,.61,.434),smoothstep(.554,.805,cells.b+micro.r*.23-.082)*.72);
        }
        if material==8u {
            let fold=exp(-43.*(i.uv.x-.32)*(i.uv.x-.32));
            col=mix(vec3<f32>(.92,.68,.42),vec3<f32>(.18,.031,.029),smoothstep(.42,.86,i.uv.x));
            col*=.67+.57*fold;
        }
        shine=.17;
        rough=.41;
    }
    if id==3u || id==4u {
        let whale=id==4u;
        let back=select(vec3<f32>(.093,.179,.249),vec3<f32>(.031,.076,.127),whale);
        let pearl=vec3<f32>(.744,.739,.666);
        let belly=1.-smoothstep(-.053,-.022,p.y+.008*grain);
        col=mix(back*(.9+.4*clouds.b),pearl,belly);
        if material==7u || material==0u && p.x < -.31 {
            col=mix(back,pearl,.10+.25*belly);
        }
        if !whale {
            let flank=smoothstep(.009,.058,p.y)*(1.-smoothstep(.09,.18,p.y));
            col*=1.+flank*.93*grain+details*.11*dust;
            col=mix(col,vec3<f32>(.018,.032,.043),.67*smoothstep(.13,.2,p.y));
        }
        if whale {
            let face=material==0u;
            let uv0=select(uv,vec2<f32>(p.x,p.y+p.z*.35),face);
            let grid=uv0*vec2<f32>(39.,58.)+vec2<f32>(.23*sin(19.*p.y),.248*sin(36.*p.x))+.21*(cells.rg-.5);
            let hash=hash21(floor(grid));
            let point=fract(grid)-.5+vec2<f32>(hash-.5,grain)*.42;
            let spots=1.-smoothstep(.066+.068*hash,.178+.080*hash,length(point));
            let lane=1.-smoothstep(.0,.062,abs(fract(grid.x*.5)-.5));
            let ring=1.-smoothstep(.0,.026,abs(fract(grid.y*.50)-.5));
            let mask=select(.74,1.-belly,face)*details;
            col=mix(col,vec3<f32>(.813,.841,.703),mask*(.77*spots+.101*lane+.068*ring));
        }
        if material==0u {
            let y=p.y+.011;
            let g=select((p.x+.83*y*y-.15)/.013,(p.x+1.48*y*y-.209)/.019,whale);
            let count=smoothstep(-.46,-.09,g)*(1.-smoothstep(4.07,4.46,g));
            let reach=select(.058,.084,whale);
            let slit=(1.-smoothstep(.015,.15,abs(g-round(g))))*(1.-smoothstep(.43*reach,reach,abs(y)));
            col*=1.-.78*count*slit;
            if !whale {
                let jaw=abs(p.x-.317+28.*p.z*p.z);
                let slit_width=.0038+.0021*smoothstep(.023,.046,abs(p.z));
                let mouth=(1.-smoothstep(.001,slit_width,jaw))*(1.-smoothstep(.044,.053,abs(p.z)));
                col=mix(col,vec3<f32>(.016,.003,.006),mouth*(1.-smoothstep(-.018,-.011,p.y)));
            }
        }
        if material==11u {
            // Rounded lip roll, dark buccal cavity, fine transverse rakers.
            let u=i.uv.x;
            let bars=pow(.5+.5*cos(52.*TAU*i.uv.y),5.)*details;
            let throat=vec3<f32>(.031,.009,.019)+vec3<f32>(.106,.062,.049)*bars*smoothstep(.24,.58,u);
            col=mix(vec3<f32>(.487,.309,.228),throat,smoothstep(.0,.204,u));
            shine=.037;
        }
    }
    if id==5u {
        let spine=sin(68.*p.x+3.*sin(43.*p.z)+5.3*grain+3.*clouds.r);
        let scale=scute(uv*vec2<f32>(73.,61.)+.39*(cells.rb-.5));
        let marks=smoothstep(.27,.75,spine+1.31*grain);
        let height=p.y-.168*smoothstep(.08,.39,p.x);
        col=mix(vec3<f32>(.019,.107,.117),vec3<f32>(.169,.413,.318),.31+.61*marks);
        col=mix(col,vec3<f32>(.57,.479,.223),.56*smoothstep(.57,.896,cells.g));
        col*=1.-.33*details*smoothstep(.4,.48,scale.x);
        shine=.15; rough=.46;
        if material!=7u {col=mix(col,vec3<f32>(.77,.621,.363),1.-smoothstep(-.033,.003,height));}
    }
    col*=.91+.41*dust+.34*grain;
    if material!=9u && material!=11u {col*=G.visitor_style.yzw;}
    if material==12u {
        let w=i.uv.y;
        let border=abs(w-.5)*2.;
        col=mix(vec3<f32>(.034,.006,.012),vec3<f32>(.34,.126,.068),smoothstep(.45,.97,border));
        col*=1.-.83*smoothstep(.926,1.,border);
        rough=.35;
        shine=.04;
    }
    if material==3u {
        col=select(vec3<f32>(.349,.143,.036),vec3<f32>(.197,.251,.268),id==1u);
        shine=.49; rough=.29;
    }
    if material==4u || material==9u {
        col=vec3<f32>(.006,.004,.006);
        shine=select(.025,.35,material==4u); rough=.189;
    }
    let sun=sun_light(i.world)*vec3<f32>(.72,.84,.91);
    let light=ambient_light(n,i.world);
    let diffuse=max(0.,dot(n,l)*.81+.19);
    let wet=pow(max(0.,dot(n,half_vector)),mix(108.,12.,rough));
    let fresnel=pow(1.-clamp(dot(n,eye),0.,1.),3.);
    let reflection=water_radiance(reflect(-eye,n));
    var radiance=col*(light+sun*diffuse+vec3<f32>(.089+.09*G.absorb.w));
    radiance+=shine*(sun*wet+reflection*(.17+1.55*fresnel));
    if material==5u {radiance=vec3<f32>(1.42,1.63,1.68);}
    return vec4<f32>(apply_fog(radiance,i.world),1.);
}
