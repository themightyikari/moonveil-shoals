@group(1) @binding(0) var beauty:texture_2d<f32>;
@group(1) @binding(1) var zbuf:texture_depth_2d;
@group(1) @binding(2) var bilinear:sampler;
@vertex fn vs_post(@builtin(vertex_index)i:u32)->@builtin(position) vec4<f32>{
 return vec4<f32>(f32((i<<1u)&2u)*2.-1.,f32(i&2u)*2.-1.,0.,1.);
}
fn pic(uv:vec2<f32>)->vec3<f32>{return textureSampleLevel(beauty,bilinear,uv,0.).rgb;}
fn dist(uv:vec2<f32>)->f32{
 let xy=vec2<i32>(clamp(uv*g.viewport.xy,vec2<f32>(0.),g.viewport.xy-1.));
 let d=textureLoad(zbuf,xy,0);
 return .043/(1.-d*(1.-.043/1100.));
}
fn rand(p:vec2<f32>)->f32{
 var v=fract(p.xyx*vec3<f32>(.1323,.1031,.13787));
 v+=dot(v,v.yzx+33.33);
 return fract((v.x+v.y)*v.z);
}
fn lumin(c:vec3<f32>)->f32{return dot(c,vec3<f32>(.27,.61,.12));}
@group(3) @binding(0) var halo:texture_2d<f32>;
@group(2) @binding(0) var shadowMap:texture_depth_2d;
@group(2) @binding(1) var shadowFilter:sampler_comparison;
// Integrate sunlight along the underwater section. Rock and canopy silhouettes
// modulate the beams as the eye passes through the shadow of a ledge.
fn light_noise(p:vec2<f32>)->f32{
 let o=floor(p);
 let f=fract(p);let u=f*f*(3.-2.*f);
 return mix(mix(rand(o),rand(o+vec2<f32>(1.,0.)),u.x),
            mix(rand(o+vec2<f32>(0.,1.)),rand(o+1.),u.x),u.y);
}
fn sunshafts(dir:vec3<f32>,len:f32,seed:f32)->vec2<f32>{
 let reach=min(42.,len);
 let a=g.light*vec4<f32>(g.eye.xyz,1.);
 let d=g.light*vec4<f32>(dir*reach,0.);
 let dx=vec2<f32>(.5,-.5);
 var sum=vec2<f32>(0.);
 // Integrate the low-frequency moving shadow along the beam. Use two
 // anchors for each sightline instead of re-evaluating it at every tap.
 let aCloud=g.solar.w*sky_shadow(g.eye.xyz+dir*(.11*reach));
 let bCloud=g.solar.w*sky_shadow(g.eye.xyz+dir*(.82*reach));
 for(var it=0;it<16;it++){
   let k=(f32(it)+.5+(seed-.5)*.54)*.0625;
   let pos=(a+d*k).xyz;
   let uv=pos.xy*dx+.5;
   let edge=smoothstep(.89,1.,max(abs(pos.x),abs(pos.y)));
   let sun=mix(textureSampleCompareLevel(shadowMap,shadowFilter,uv,pos.z-.0002),1.,edge);
   // Project true surface light along the solar direction. Unlike
   // shadow-map UVs this pattern stays in place during camera travel.
   let samplePoint=g.eye.xyz+dir*(reach*k);
   let solarFoot=samplePoint.xz-g.sun.xz*(samplePoint.y/max(.21,g.sun.y));
   let p=mix(pos.xy*43.,solarFoot*.59,g.ocean.y)+vec2<f32>(.082,-.19)*g.eye.w;
   let caustic=light_noise(p+sin(p.yx*2.4+g.eye.w*.37)*.126);
   let sheet=light_noise(p*.48+vec2<f32>(.57,-.21)*sin(p.y*.39+g.eye.w*.26));
   let focus=smoothstep(.27,.84,caustic)*mix(1.,.41+1.15*sheet,g.ocean.y);
   let shade=mix(aCloud,bCloud,smoothstep(.11,.82,k));
   sum+=vec2<f32>(sun*(1.-.28*shade),sun*focus*(1.-.72*shade))*.0625;
 }
 return sum;
}
fn drift(dir:vec3<f32>,range:f32)->f32{
 if g.visibility.x>.5 && g.visibility.x<1.5 {return 0.;}
 let sparse=g.visibility.x<.5;
 var motes=0.;
 for(var j=0;j<select(4,3,sparse);j++){
    let scale=.82+f32(j)*.91;
    let driftWind=vec3<f32>(g.wind.x,0.,g.wind.y)*g.wind.z*g.solar.w;
    let p=g.eye.xyz+dir*scale+vec3<f32>(g.eye.w*-.064,-g.eye.w*.031,g.eye.w*.017)
        -driftWind*(.064*scale*sin(g.eye.w*.67+scale));
    let weights=abs(dir);
    let slice=j%3;
    let coords=select(select(p.xy,p.zy,slice==1),p.xz,slice==2);
    let view=select(select(weights.z,weights.x,slice==1),weights.y,slice==2);
    let uv=coords*(7.7+f32(j));
    let u=rand(floor(uv));
    let q=fract(uv)-vec2<f32>(.16+.66*u,.16+fract(7.*u)*.66);
    let rad=.016+.024*u;
    motes+=smoothstep(.21,.67,view)*smoothstep(select(.60,.933,sparse),.998,u)*exp(-dot(q,q)/(rad*rad))*smoothstep(scale-.5,scale+.32,range);
 }
 return motes*select(1.,.42,sparse);
}
// Thin shells of snow, advected through the same world-space wind as
// the grass. Occlude by the scene depth, including the player's shelter.
fn flurries(dir:vec3<f32>,distance_to_surface:f32,time:f32)->f32 {
 var amount=0.;
 for(var layer=0;layer<4;layer++){
    let k=f32(layer);
    let d=1.29+1.42*k+.28*k*k;
    if distance_to_surface<d-.4 {break;}
    let drift=g.wind.xy*(.48+.11*k)*time+vec2<f32>(.21*sin(.77*time+.8*k),.09*cos(.55*time+k));
    let p=(g.eye.xyz+dir*d-vec3<f32>(drift.x*.31,-time*(.43+.064*k),drift.y*.31))*(1.68-.22*k);
    let tile=floor(p);
    let r=rand(tile.xz+vec2<f32>(4.1,8.4)*tile.y+vec2<f32>(k));
    let flakeCenter=vec3<f32>(r,fract(9.41*r),fract(51.24*r))*.78+.11;
    let delta=fract(p)-flakeCenter;
    let zd=dot(delta,dir);
    let radius=.014+.015*r+.0032*k;
    let k2=delta-dir*zd;
    let edge=1.-smoothstep(radius*.19,radius,dot(k2,k2)/radius);
    amount+=edge*(1.-smoothstep(.04,.29,abs(zd)))*smoothstep(d-.22,d+.25,distance_to_surface);
 }
 return min(1.,amount);
}
fn rain(p:vec2<f32>,t:f32)->f32{
 var result=0.;
 for(var i=0;i<3;i++){
    let k=f32(i);
    let q=p*vec2<f32>(65.+28.*k,4.+3.*k);
    let s=q+vec2<f32>(0.,t*(-4.-k*1.1)+rand(vec2<f32>(floor(q.x),k))*22.);
    let r=rand(floor(s));
    let u=fract(s);
    let streak=1.-smoothstep(.0,.072,abs(u.x-.2-.61*r));
    result+=streak*smoothstep(.42,.73,r)*max(0.,1.-abs(u.y-.5)*7.4);
 }
 return result;
}
// Integrate a tapered rain streak over roughly one pixel. Vary the
// inclination, speed and start time independently in each depth band.
fn shower(p:vec2<f32>,t:f32)->f32{
    let tangent=normalize(vec2<f32>(-g.gaze.z,g.gaze.x)+vec2<f32>(.000001));
    let crosswind=dot(g.wind.xy,tangent)*g.wind.z;
    var result=0.;
    for(var j=0;j<3;j++){
        let k=f32(j);
        let lean=(.49+.024*k)*crosswind+.031*sin(t*.36+k);
        let pitch=mix(.18+.042*k+.019*sin(t*.36+k),lean,g.solar.w);
        let spacing=59.+32.*k;
        let column=(p.x-p.y*pitch)*spacing+19.74*k;
        let wind=rand(vec2<f32>(floor(column),17.+k));
        let y=p.y*(4.4+2.85*k)-t*(4.8+1.65*k+wind*2.61)+wind*23.;
        let q=vec2<f32>(column,y);
        let id=floor(q);
        let len=.071+.16*rand(id+2.85);
        let head=(fract(y)-.5)/len;
        let axis=abs(fract(column)-.231-.542*rand(id+41.96));
        let width=spacing*g.viewport.w*(1.46-.171*k);
        let taper=smoothstep(-1.,.08,head)*(1.-smoothstep(.14,.42,head));
        let blur=1.-smoothstep(.0,width,axis);
        result+=blur*taper*smoothstep(.53,.79,rand(id))*(.63-.11*k);
    }
    return result;
}
// Turbid eddies form a loose layer in moving, shallow water. Sampling in
// world coordinates lets the camera swim through each rising veil.
fn sediment(dir:vec3<f32>,reach:f32)->vec3<f32>{
    let strength=g.wind.z*(1.-smoothstep(2.,17.,-g.eye.y))*smoothstep(.19,.83,g.wind.z);
    if strength<.01 || reach<.5{return vec3<f32>(0.);}
    let t=g.weather.z;
    let crosswind=vec2<f32>(-g.wind.y,g.wind.x);
    var load=0.;
    for(var i=0;i<3;i++){
        let d=(1.28+2.45*f32(i));
        let p=g.eye.xyz+d*dir;
        let q=vec2<f32>(dot(p.xz,g.wind.xy)-t*.37,dot(p.xz,crosswind));
        let ripple=light_noise(q*vec2<f32>(.63,1.14)+vec2<f32>(.15,-.067)*t);
        let veil=light_noise(q*vec2<f32>(.21,.56)+p.y*vec2<f32>(-.55,.38)+.21*ripple);
        let layer=smoothstep(0.,1.1,-p.y)*(1.-smoothstep(7.,15.,-p.y));
        let cover=smoothstep(.37,.83,veil+.16*ripple)*smoothstep(d-.82,d+.44,reach)*layer;
        let sand=(1.-smoothstep(1.,7.,reach-d))*(.35+.65*smoothstep(.08,.62,-dir.y));
        load+=cover*(.084+sand*(.19+.21*ripple));
    }
    return vec3<f32>(.62,.49,.296)*(.24+.76*g.sun.w)*strength*load;
}
// Fine spray is concentrated at the water surface and blown off crests.
// A silhouette closer than the sampled plume occludes it.
fn thrown_salt(dir:vec3<f32>,reach:f32)->f32{
    if g.wind.z<.29 || dir.y>.44 || g.eye.y>4.8{return 0.;}
    let t=g.weather.z;
    var salt=0.;
    for(var i=0;i<3;i++){
        let d=2.8+3.15*f32(i);
        if d>reach+.27 {continue;}
        let p=g.eye.xyz+dir*d;
        let z=sea_wave(p.xz);
        let h=p.y-z;
        let foam=smoothstep(.15,.54,z)*exp(-max(.0,h)*5.39)*smoothstep(-.11,.095,h);
        let q=p.xz-g.wind.xy*(1.72*t+.47*h);
        let mist=light_noise(q*3.72+h*1.2);
        let beads=light_noise(q*76.3+h*35.8);
        salt+=foam*(.57*mist+.37*smoothstep(.47,.96,beads))*smoothstep(d-.32,d+.72,reach);
    }
    return salt*smoothstep(.29,.87,g.wind.z);
}
// A short-lived layer of refracting water on the lens. Several different
// velocities keep small pinned drops and heavier moving beads independent.
fn water_beads(uv:vec2<f32>,elapsed:f32,grain:f32)->vec4<f32>{
    let ratio=g.viewport.x/g.viewport.y;
    let seed=floor((g.eye.w-elapsed)*.311+.5)+12.7*grain;
    let scale=6.45+grain*4.9;
    let p=vec2<f32>(uv.x*ratio,uv.y)*scale+vec2<f32>(3.11*seed,1.76*seed);
    let flow=rand(vec2<f32>(floor(p.x),seed));
    let age=max(0.,elapsed-.03-.38*flow);
    let speed=(.095+.49*flow*flow)/(1.+grain*.68);
    let moving=age*age*scale*speed;
    let q=p-vec2<f32>(0.,moving+flow*5.91);
    let key=floor(q);
    let k=rand(key+seed);
    let offset=fract(q)-.5+(vec2<f32>(rand(key+3.72),rand(key-8.17))-.5)*.52;
    let bend=.056*sin(uv.y*26.+seed+flow*14.);
    let axis=vec2<f32>(offset.x+bend,offset.y/(1.+.32*age));
    let radius=(.036+.124*k*k)*(1.-smoothstep(.78,2.44,elapsed));
    let v=axis/max(radius,.005);
    let r2=dot(v,v);
    let mask=(1.-smoothstep(.66,1.08,r2))*smoothstep(.55,.77,rand(key+22.3));
    let rim=smoothstep(.52,.98,r2);
    let shine=exp(-dot(v-vec2<f32>(-.33,-.48),v-vec2<f32>(-.33,-.48))*23.)+.33*rim;
    let refraction=vec2<f32>(1./ratio,1.)*v*radius/scale*1.26;
    return vec4<f32>(refraction,shine,mask);
}
fn surface_film(uv:vec2<f32>,c:vec3<f32>,elapsed:f32)->vec3<f32>{
    let fade=(1.-smoothstep(1.03,2.25,elapsed))*smoothstep(.0,.08,elapsed);
    let a=water_beads(uv,elapsed,0.);
    let b=water_beads(uv,elapsed,1.);
    let drop=select(a,b,b.w>a.w);
    let streak=light_noise(vec2<f32>(uv.x*12.7,(uv.y-elapsed*.4)*1.73));
    let sheet=(1.-smoothstep(.11,.62,elapsed))*smoothstep(.42,.79,streak);
    let runnel=vec2<f32>(.0041*sin(uv.x*68.+elapsed),.015)*sheet;
    let transmit=pic(clamp(uv+runnel-drop.xy*drop.w,vec2<f32>(.001),vec2<f32>(.999)));
    let sparkle=vec3<f32>(.62,.81,.92)*(.06+.41*g.sun.w);
    let through=transmit*(1.-drop.w*.18)+sparkle*(drop.z*drop.w+sheet*.14);
    return mix(c,through,fade*max(drop.w,.69*sheet));
}
// Surface air carried downward on descent rises and disperses past the lens.
fn released_air(uv:vec2<f32>,c:vec3<f32>,elapsed:f32)->vec3<f32>{
    let aspect=g.viewport.x/g.viewport.y;
    let seed=floor((g.eye.w-elapsed)*.37+.5)*17.23;
    let fade=(1.-smoothstep(.47,1.66,elapsed))*smoothstep(.0,.114,elapsed);
    var col=c;
    for(var layer=0;layer<3;layer++){
        let k=f32(layer);
        let scale=8.16+7.2*k;
        let x=uv.x*aspect*scale+k*13.+seed;
        let shift=rand(vec2<f32>(floor(x),seed+k));
        let speed=.35+.53*shift+.15*k;
        let q=vec2<f32>(x,(uv.y+elapsed*speed+.092*elapsed*elapsed)*scale);
        let cell=floor(q);
        let radius=.044+.12*rand(cell+seed+4.6);
        let off=fract(q)-.5+.33*(vec2<f32>(rand(cell+3.),rand(cell+6.))-.5);
        let bend=.107*sin(elapsed*7.4+shift*13.+uv.y*3.1);
        let u=vec2<f32>(off.x+bend,off.y*1.15)/radius;
        let size=dot(u,u);
        if(size<1.14 && rand(cell+seed)>.829){
            let rim=smoothstep(.42,.93,size);
            let glint=exp(-20.*dot(u+vec2<f32>(.31,.48),u+vec2<f32>(.31,.48)));
            let transmitted=pic(uv-u*vec2<f32>(1./aspect,1.)*radius*1.6/scale);
            let rgb=transmitted*(.8-rim*.28)+vec3<f32>(.31,.75,.94)*(.96*glint+.39*rim+.074)*(.33+.67*g.sun.w);
            col=mix(col,rgb,fade*(1.-smoothstep(.83,1.14,size)));
        }
    }
    return col;
}

// Trace only the short columns of mixing water above real smokers.
// Test against opaque depth before displacing a tap, so a fish or a
// rock passing in front of a vent remains sharp.
fn vent_refraction(dir:vec3<f32>,rayLength:f32)->vec2<f32>{
 var displacement=vec2<f32>(0.);
 let t=g.eye.w;
 for(var j=0u;j<u32(g.visibility.y);j++){
   let root=g.jets[2u*j];
   let setup=g.jets[2u*j+1u];
   let axis=vec3<f32>(setup.x,1.,setup.y);
   let crossRay=axis-dir*dot(axis,dir);
   let projected=root.xyz-dir*dot(root.xyz,dir);
   let rise=clamp(-dot(projected,crossRay)/max(.012,dot(crossRay,crossRay)),0.,root.w);
   let u=rise/root.w;
   let broad=root.xyz+rise*axis;
   let front=dot(broad,dir);
   if front<.48 || front>rayLength+.5 || length(broad-dir*front)>1.2+rise*.56 {continue;}
   let spin=12.3*u-1.83*t+setup.w;
   let twist=vec2<f32>(sin(spin+.46*sin(t+setup.w)),cos(spin*1.26));
   let path=rise*(setup.xy*(.35+.89*u)+twist*(.047+.048*u));
   let mid=root.xyz+vec3<f32>(path.x,rise,path.y);
   let line=dot(mid,dir);
   let lateral=line*dir-mid;
   let width=.18+setup.z*2.8+rise*.235;
   let mask=(1.-smoothstep(.22,1.,length(lateral)/width))*smoothstep(.02,.17,rise)
       *(1.-smoothstep(.45,1.,u))*smoothstep(-.11,.21,rayLength-line)
       *smoothstep(.65,2.6,line)*(1.-smoothstep(16.,35.,line));
   if mask<=0.001 {continue;}
   let q=vec2<f32>(lateral.x-lateral.z*.83,rise+lateral.z*.38)-vec2<f32>(0.,t*.97);
   let stream=q*vec2<f32>(6.,3.4)+setup.w;
   let wav=light_noise(stream+2.3*light_noise(stream*.52+vec2<f32>(1.,t*.43)));
   let curl=light_noise(stream*1.96+wav*1.6+vec2<f32>(t*.33,7.));
   displacement+=mask*vec2<f32>(wav-.5,curl-.5)*vec2<f32>(.015,.008);
 }
 return clamp(displacement,vec2<f32>(-.006),vec2<f32>(.006));
}
// Integrate flame and smoke only where the pixel's view ray intersects an
// active hearth. Stop at the real surface depth so that individual branches,
// grate bars and foreground objects cut through the light correctly.
fn fire_segment(eye:vec3<f32>,ray:vec3<f32>,radius:vec3<f32>,limit:f32)->vec2<f32>{
    let a=eye/radius;
    let b=ray/radius;
    let inv=1./dot(b,b);
    let closest=-dot(a,b)*inv;
    let axis=a+b*closest;
    let disc=1.-dot(axis,axis);
    if disc<=0.{return vec2<f32>(0.);}
    let r=sqrt(disc*inv);
    let start=max(.025,closest-r);
    return vec2<f32>(start,max(0.,min(limit,closest+r)-start));
}
fn fire_noise(q:vec3<f32>)->f32{
    // Oblique slices follow the rising plume with no view-aligned billboards.
    let u=sky_noise(vec2<f32>(q.x+.54*q.z,q.y+.21*q.z));
    let v=sky_noise(vec2<f32>(q.z-.39*q.x,q.y-.26*q.x));
    return .56*u+.44*v;
}
fn hearth_volume(ray:vec3<f32>,limit:f32,background:vec3<f32>,grain:f32)->vec3<f32>{
    if g.hearth[0].w==0.{return background;}
    let t=g.eye.w;
    let wind=g.wind.xy*(.045+.135*g.wind.z);
    var color=background;
    for(var j=0u;j<8u;j++){
        let lamp=g.hearth[j];
        if lamp.w==0.{break;}
        if lamp.w>2.{continue;} // sealed glowpot, no hot plume
        let forge=lamp.w<0.;
        let power=abs(lamp.w);
        let q=g.eye.xyz-lamp.xyz;
        // Quick rejection before any noise. Orthogonal distance to the
        // plume also bounds the thin region of visible scattered light.
        let smokeCentre=q-vec3<f32>(wind.x*2.,1.48,wind.y*2.);
        let nearest=smokeCentre+ray*clamp(-dot(smokeCentre,ray),.0,limit);
        if dot(nearest,nearest)>4.95{continue;}
        let phase=fract(dot(lamp.xz,vec2<f32>(.153,.398)))*8.;
        let air=smoothstep(0.,.61,power);
        let reach=length(q);
        let quality=1.-smoothstep(4.,16.,reach);
        let haze=fire_segment(smokeCentre,ray,vec3<f32>(1.19,1.74,1.19),limit);
        if haze.y>.001 && reach<41. && power>.77{
            var mist=.0;
            let count=select(5,10,quality>.55);
            let stepSize=haze.y/f32(count);
            for(var k=0;k<count;k++){
                let pos=q+ray*(haze.x+(f32(k)+.32+.36*grain)*stepSize);
                let y=pos.y;
                let flow=wind*(.41+.87*y)*y;
                let wisp=pos.xz-flow+.096*vec2<f32>(sin(2.43*y-t*2.1+phase),cos(3.11*y-1.7*t));
                let density=fire_noise(vec3<f32>(wisp*4.,2.47*y-2.6*t+phase));
                let radius=.061+.122*y+.24*density;
                let cloud=1.-smoothstep(0.,max(.02,radius),length(wisp));
                let fall=smoothstep(.32,.98,y)*(1.-smoothstep(1.17,3.05,y));
                mist+=cloud*fall*smoothstep(.22,.74,density)*stepSize;
            }
            let smoke=vec3<f32>(.042,.035,.032)+g.sun.w*vec3<f32>(.235,.236,.248);
            color=mix(color,smoke,air*(1.-exp(-mist*1.08))*(1.-smoothstep(18.,41.,reach)));
        }
        let scale=select(select(1.,.77,forge),select(.20,.33,power>.53),!forge&&power<.77);
        let fireCentre=q-vec3<f32>(wind.x*.45,.56,wind.y*.45)*scale;
        let flame=fire_segment(fireCentre,ray,vec3<f32>(.714,.91,.714)*scale,limit);
        if flame.y>.0001{
            // Sample dark-to-hot layers in front-to-back order. The cooler
            // outer sheet remains transparent enough to see the ember bed.
            let taps=select(12,21,quality>.43);
            let stepSize=flame.y/f32(taps);
            let wobble=.034*sin(phase+8.46*t)+.054*sin(4.36*t+.63*phase);
            let moment=t*1.71+phase;
            var radiance=vec3<f32>(0.);
            var through=1.;
            for(var k=0;k<taps;k++){
                let pos=(q+ray*(flame.x+(f32(k)+.39+.22*grain)*stepSize))/scale;
                let y=pos.y;
                if y< -.065 || y>1.38{continue;}
                let rise=y*(1.26-.32*power);
                let body=pos.xz-wind*y*y*.9-vec2<f32>(wobble,.061*cos(moment*2.-y*6.3))*y;
                let field=vec3<f32>(body.x*4.97,2.31*rise-moment,body.y*4.97);
                let wave=fire_noise(field);
                let core=body+.079*vec2<f32>(sin(7.4*y-2.3*moment),cos(5.1*y-2.7*moment))*y;
                let turbulence=fire_noise(field.zxy*vec3<f32>(2.01,2.38,1.32)+1.84*wave);
                let filaments=fire_noise(field.yzx*vec3<f32>(2.83,4.03,4.03)+2.17*turbulence);
                let tongues=.28*(wave-.5)+.25*(turbulence-.5)+.11*(filaments-.5);
                let distance=length(core);
                let rift=length(core+vec2<f32>(.162+.053*sin(moment*4.+rise*6.),.04));
                let spur=length(core-vec2<f32>(.243,-.077+.052*sin(moment*3.1)));
                let plume=max(.31-.29*rise-distance+tongues*1.3,max(.191-rift-.202*rise-tongues,.164-spur-.242*rise+tongues*.78));
                let feed=smoothstep(-.065,.096,y);
                let coverage=smoothstep(-.007,.059,plume)*feed;
                let density=coverage*stepSize/scale;
                let heat=clamp(.16+plume*2.62-.27*y+.64*(turbulence-.5),0.,1.);
                let red=vec3<f32>(3.48,.154,.006);
                let gold=vec3<f32>(7.2,2.25,.047);
                let cream=vec3<f32>(13.2,8.03,1.25);
                let emission=mix(mix(red,gold,smoothstep(.01,.51,heat)),cream,smoothstep(.49,.93,heat));
                radiance+=through*density*emission;
                through*=exp(-density*2.15);
            }
            color=color*through+radiance*power;
        }
        // The glowing air should not shine through a solid wall. The
        // closest visible point must come close to the emitter in 3D.
        let hot=q-vec3<f32>(.0,.41*scale,.0);
        let nearRay=hot+ray*clamp(-dot(hot,ray),0.,limit);
        let d2=dot(nearRay,nearRay);
        let scatter=exp(-d2*3.8)*.138+exp(-d2*1.43)*.031;
        color+=vec3<f32>(1.,.284,.047)*scatter*power*(1.-.47*g.sun.w);
    }
    return color;
}
@fragment fn fs_post(@builtin(position) frag:vec4<f32>)->@location(0) vec4<f32>{
 let px=g.viewport.zw;
 var uv=frag.xy*px;
 let offset=uv-.5-g.visibility.zw*px;
 let ndc=offset*vec2<f32>(2.,-2.);
 // Construct the view ray without subtracting two distant world coordinates.
 let right=normalize(cross(g.gaze.xyz,vec3<f32>(0.,1.,0.)));
 let up=cross(right,g.gaze.xyz);
 let dir=normalize(g.gaze.xyz+(right*ndc.x*g.viewport.x*px.y+up*ndc.y)*g.gaze.w);
 let t=g.eye.w;
 let z=dist(uv);
 if g.visibility.y>.5 && g.eye.y<g.weather.w-.2 {
    let flow=vent_refraction(dir,z/max(.12,dot(dir,g.gaze.xyz)));
    let bend=uv+flow*vec2<f32>(g.viewport.y*px.x,1.);
    uv=mix(uv,bend,1.-smoothstep(.16,1.1,abs(z-dist(bend))));
 }
 let above=g.eye.y-g.weather.w;
 let wet=1.-smoothstep(-.025,.025,above);
 var c=pic(uv);
 let pairX=pic(uv+vec2<f32>(px.x,0.))+pic(uv-vec2<f32>(px.x,0.));
 let pairY=pic(uv+vec2<f32>(0.,px.y))+pic(uv-vec2<f32>(0.,px.y));
 let avg=.25*(pairX+pairY);
 let contrast=abs(lumin(avg-c));
 let h=lumin(pairX)-2.*lumin(c);
 let v=lumin(pairY)-2.*lumin(c);
 let along=select(pairX,pairY,abs(h)>abs(v))*.5;
 c=mix(c,mix(avg,along,.54),.58*smoothstep(.009,.098,contrast));
 var bloom=vec3<f32>(0.);
 var ao=0.;
 let radius=clamp(88./max(z,1.),2.,23.);
 // Small silhouettes need a contact shadow in the last few centimetres.
 // Use opposite rays to cancel the apparent occlusion on an even slope.
 var contact=0.;
 let footprint=clamp(g.viewport.y*.19/max(z,.45),2.,48.);
 let rot=rand(floor(frag.xy));
 for(var j=0;j<12;j++){
   let i=f32(j);
   let d=vec2<f32>(cos(i*2.4+rot),sin(i*2.4+rot))*px;
   let tap=pic(uv+d*(2.+i*i*.136));
   let glow=max(max(tap.r,tap.g),tap.b);
   bloom+=tap*smoothstep(.51,1.6,glow)*mix(.012,.029,wet);
   let dz=z-dist(uv+d*radius*(.28+.06*i));
   if (wet>.03 || g.lighting.w>2.5) && g.ocean.y>.5 && z<33.{
     let offsetPx=footprint*(.091+.0093*i*i);
     let scale=max(.005,offsetPx*z/g.viewport.y);
     let a=z-dist(uv+d*offsetPx);
     let b=z-dist(uv-d*offsetPx);
     let tangent=vec2<f32>(a,b)/scale;
     let horizon=tangent*inverseSqrt(tangent*tangent+vec2<f32>(1.));
     let slope=max(.0,horizon.x+horizon.y-.095);
     let reach=1.-smoothstep(.21,.79,max(abs(a),abs(b)));
     contact+=reach*slope;
   }
   ao+=smoothstep(.021,.19,dz)*(1.-smoothstep(.29,1.15,dz));
 }
 let glow=textureSampleLevel(halo,bilinear,uv,0.).rgb;
 let lowLight=mix(select(0.,1.,g.habitat.x==0.||g.habitat.x==5.),g.water.a,g.habitat.y);
 let localAO=wet*g.ocean.y*(1.-smoothstep(12.,33.,z));
 // Prevent contact darkening from tracing the pixel-scale changes
 // of a continuous sloping surface while turning the camera.
 let landAO=select(0.,(1.-wet)*(1.-smoothstep(19.,33.,z)),g.lighting.w>2.5);
 let cavity=1.-min(.18,.034*contact)*localAO-min(.32,.063*contact)*landAO;
 let relief=mix(1.-.037*ao,1.-.013*ao,localAO);
 c=c*mix(1.,relief,1.-g.ocean.y*smoothstep(18.,47.,z))*cavity+bloom+glow*(.04+wet*(.105+lowLight*(.54-.19*g.habitat.y)+smoothstep(8.,27.,-g.eye.y)*(.51-.32*g.habitat.y)));
 // Only sharpen highlights. Negative lobes outline bright ribbons in
 // dark ink after the underwater toe and temporal upscaling.
 c+=wet*.082*max(vec3<f32>(0.),c-avg);
 let storm=sea_rain(g.eye.xz)*(1.-g.lighting.y)*(1.-.35*g.lighting.z);
 if wet>.01{
   let beam=sunshafts(dir,z/max(.21,dot(dir,g.gaze.xyz)),rot);
   let sky=smoothstep(0.,13.,z);
   let under=1.-beam.x;
   let penetration=mix(1.,exp(.042*min(g.eye.y,0.)),g.solar.w);
   // Volume shafts only contribute scattered light. Their unlit gaps
   // must never multiply the underlying rock or sand by a moving shadow.
   c+=wet*sky*beam.x*.008*penetration*sky_direct()*vec3<f32>(.29,.73,1.);
   let shaft=pow(max(beam.y,0.),2.3)*exp(min(g.eye.y,0.)*.068)*g.sun.w*(1.-storm*mix(.88,.77,g.solar.w))*sky_direct()
      *smoothstep(1.,21.,z)*(.18+.82*smoothstep(-.43,.48,dir.y));
   let rays=shaft*(1.+g.habitat.y*(.55*g.physical.z+.52*g.depths.z+.51*g.biomes.z+.49*g.depths.x));
   // More sun along the viewing direction, with ragged edges from the
   // integrated focus and cloud shadows. Keep the deep biomes dark.
   let causticLit=smoothstep(.08,.58,beam.y)*smoothstep(.3,.97,beam.x);
   let forward=pow(max(0.,dot(dir,g.sun.xyz)),3.);
   let beamTone=mix(vec3<f32>(.15,.55,.74),vec3<f32>(.86,1.,.75),.72*forward+.18*g.biomes.z);
   let rim=pow(max(0.,beam.y-.18),1.65)*(.25+.75*causticLit);
   let pathGlow=exp(min(0.,g.eye.y)*.067)*sky_direct()*(1.-.82*storm)*g.sun.w;
   let direction=.25+.75*smoothstep(-.34,.41,dir.y);
   let portal=direction*pathGlow*smoothstep(.3,14.,z);
   c+=wet*g.ocean.y*portal*(beamTone*reef_tint()*(rim*.94+.068*forward));
   // Broad, faint ribbons of light show the intervening water. Advect
   // them slowly across a world-anchored volume, only up to the first hit.
   let deepSea=g.ocean.y*max(.47*g.depths.x*smoothstep(7.,31.,-g.eye.y),smoothstep(24.,55.,-g.eye.y));
   if deepSea>.001 {
      let layerDist=min(43.,z/max(.24,dot(dir,g.gaze.xyz)));
      let axis=normalize(vec3<f32>(-.59,.59,.49));
      let halfLight=smoothstep(-.48,.83,dot(dir,axis));
      var veil=0.;
      for(var j=0;j<9;j++){
          let distance=(f32(j)+.5)*layerDist/9.;
          let sampleP=g.eye.xyz+distance*dir;
          let a=sampleP.x+.61*sampleP.y;
          let b=sampleP.z-.34*sampleP.y;
          let tide=sin(.21*a+.27*b+.058*t);
          let band=sin(.53*a-.19*b+1.95*tide+.082*t);
          let beamlet=smoothstep(.52,1.,band)*(.48+.52*tide);
          veil+=beamlet*exp(-.037*distance);
      }
      let depthLight=deepSea*wet*(.13+.87*halfLight)*(.43+.57*g.sun.w);
      c+=depthLight*(veil*layerDist/9.)*vec3<f32>(.00038,.0035,.0049);
   }
   let mote=mix(vec3<f32>(.075,.121,.13),vec3<f32>(.46,.121,.055),g.biomes.w*g.habitat.y);
   c+=wet*(vec3<f32>(.146,.26,.245)*reef_tint()*rays*(1.+g.ocean.x*.49)+mote*drift(dir,z)*(1.+select(0.,g.habitat.y*(g.physical.y*.73+g.depths.y*1.44),g.visibility.x>1.5)));
 }
 if g.solar.w>.5 {
   let reach=z/max(.19,dot(dir,g.gaze.xyz));
   if wet>.01{
      c+=wet*sediment(dir,reach)*.26;
   }
   if wet<.99{
      c+=(1.-wet)*vec3<f32>(.332,.409,.491)*(.24+.76*g.sun.w)*thrown_salt(dir,reach);
   }
 }
 if wet<.99 && g.hearth[0].w!=0.{
   c=mix(c,hearth_volume(dir,z/max(.08,dot(dir,g.gaze.xyz)),c,rot),1.-wet);
 }
 // Clip the sightline at the eaves. A wall or floor inside that boundary
 // is dry, while the visible strip of street beyond the doorway stays wet.
 let reachAir=z/max(.19,dot(dir,g.gaze.xyz));
 var exposed=1.;
 if g.shelter.x>0. {
   let span=select(g.shelter.zw,g.shelter.xy,dir.xz>=vec2<f32>(0.));
   let exitAt=span/max(abs(dir.xz),vec2<f32>(.001));
   let outside=reachAir-min(exitAt.x,exitAt.y);
   exposed=smoothstep(.18,2.7,outside);
 }else if g.shelter.x<0. {
   exposed=smoothstep(13.,21.,reachAir);
 }
 let frost=smoothstep(11.2,16.8,g.eye.y);
 if frost>.001 && wet<.1 && exposed>.001 {
   let flakes=flurries(dir,z/max(.19,dot(dir,g.gaze.xyz)),t);
   c=mix(c,vec3<f32>(.79,.9,1.)*(.38+.62*g.sun.w),exposed*(1.-g.lighting.y)*frost*flakes*(.56+.39*storm));
 }
 if wet<.99 && storm>.001 && exposed>.001 {
   let q=vec2<f32>(frag.x/ g.viewport.y-.21*uv.y,uv.y);
   let overhang=1.-smoothstep(2.,9.,length((g.eye.xz-vec2<f32>(52.,8.))*vec2<f32>(1.3,.84)));
   let sheltered=select(overhang,.13*g.squall.z,g.solar.w>.5);
   var streaks=0.;
   if(g.ocean.y>.5){streaks=shower(vec2<f32>(frag.x/g.viewport.y,uv.y),t);}else{streaks=rain(q,t);}
   let drops=exposed*streaks*(1.-frost)*storm*(1.-wet)*(1.-sheltered)*smoothstep(.19,1.1,z);
   let glowRain=mix(1.,.32+.69*g.sun.w+.36*sky_flash(),g.solar.w);
   c+=vec3<f32>(.38,.47,.52)*drops*glowRain;
 }
 if(g.ocean.y>.5){
    if(wet<.98 && g.ocean.z<2.25){c=surface_film(uv,c,g.ocean.z);}
    if(wet>.02 && g.ocean.w<1.66){c=released_air(uv,c,g.ocean.w);}
 }
 // A soft toe in deep water separates lit edges from the blue midtones.
 let near=1.-smoothstep(6.,29.,z);
 let clarity=wet*g.ocean.y;
 let black=mix(vec3<f32>(.003,.010,.017),vec3<f32>(.002,.003,.007),lowLight);
 let shaped=max(c-black*smoothstep(.003,.066,lumin(c)),vec3<f32>(0.));
 let lifted=shaped*(1.03+.087*near+.034*lowLight);
 let sparkle=glow*(.095+.19*lowLight)*smoothstep(.006,.095,lumin(glow));
 c=mix(c,lifted+sparkle,clarity);
 let lens=1.-(.29+.18*clarity)*dot(offset,offset);
 c=max(vec3<f32>(0.),c*lens);
 let tint=mix(vec3<f32>(1.),vec3<f32>(.98,1.03,1.045),wet);
 // Soft highlight shoulder keeps bright surf and clouds distinct from the sun.
 c*=tint*1.02;
 let film=(c*(1.77*c+.19))/(c*(1.64*c+.73)+.174);
 let vivid=mix(vec3<f32>(lumin(film)),film,1.096+.056*g.ocean.x);
 return vec4<f32>(clamp(vivid+vec3<f32>((rot-.5)*.002),vec3<f32>(0.),vec3<f32>(1.)),1.);
}
