// Pressed beech leaves and trailing ivy settle in the hollows beside
// wet trails. Advect the litter field by terrain moisture, never time.
// Each specimen has a single rotation and a warped midrib in local UVs.
fn forest_floor(p:vec2<f32>,dx:vec2<f32>,dy:vec2<f32>,px:f32,humidity:f32,canopy:f32,path:f32,bank:f32)->vec4<f32>{
    let shade=clamp(.18+.59*canopy+.33*humidity-.73*path,0.,1.);
    let close=1.-smoothstep(.016,.062,px);
    if shade*close<.02{return vec4<f32>(0.);}
    let cell=3.71;
    let corners=spin(p,-.63)*cell;
    let address=vec2<i32>(floor(corners));
    let seed=corner(address+vec2<i32>(42,-31));
    let wax=corner(address+vec2<i32>(-73,-7));
    let broad=corner(address+vec2<i32>(17,234));
    let growth=smoothstep(.34,.73,seed*.54+bank*.61+canopy*.14+.16*humidity);
    if growth<.012{return vec4<f32>(0.);}
    let twist=6.283185*broad;
    let offset=spin(fract(corners)-.5+vec2<f32>(wax-.5,seed-.5)*.146,twist);
    let size=.40+.41*wax;
    let uv=offset/size+.5;
    if max(abs(uv.x-.5),abs(uv.y-.5))>.496{return vec4<f32>(0.);}
    let ivy=broad>.78;
    let index=i32(floor(wax*8.99));
    let origin=vec2<f32>(f32(index%3),f32(index/3));
    let rate=cell/(size*3.);
    let leaf=textureSampleGrad(strataMaps,strataWrap,(uv+origin)/3.,select(46,47,ivy),spin(dx,twist-.63)*rate,spin(dy,twist-.63)*rate);
    let coverage=smoothstep(.29,.77,leaf.a)*growth*close*shade;
    let pigment=dot(leaf.rgb,vec3<f32>(.33,.56,.11));
    let tint=mix(vec3<f32>(.073,.026,.008),vec3<f32>(.361,.158,.037),seed);
    let green=vec3<f32>(.058,.127,.025);
    let wet=mix(tint,green,smoothstep(.47,.89,humidity+wax*.23-.19*seed));
    let light=wet*(.36+2.17*pow(pigment,1.45))*(.78+.34*uv.y);
    return vec4<f32>(light*coverage,coverage);
}

// Downed straw and short basal shoots. Skew their direction with the
// slope and wind. Filter the thinnest threads before they shimmer.
fn mown_grass(p:vec2<f32>,foot:f32,swath:f32,damp:f32)->vec4<f32>{
    let close=1.-smoothstep(.009,.037,foot);
    if close<.01{return vec4<f32>(0.);}
    let along=spin(p,.41);
    let flow=vec2<f32>(along.x*9.3,along.y*22.6+swath*4.);
    let ij=vec2<i32>(floor(flow));
    let warp=corner(ij+vec2<i32>(580,-149));
    let fade=corner(ij+vec2<i32>(31,69));
    let samplePos=fract(flow)-.5;
    let x=samplePos.x;
    let width=.047+.029*fade;
    let straw=abs(samplePos.y+(warp-.5)*x+.39*x*x-.096);
    let edge=max(straw-width,abs(x)-.416);
    let weight=(1.-smoothstep(-.035,foot*16.+.015,edge))*close;
    let cut=mix(vec3<f32>(.297,.176,.052),vec3<f32>(.072,.143,.034),damp);
    let accent=cut*(.65+.93*warp+.22*x);
    return vec4<f32>(accent*weight,weight);
}

// mm-cm scale detail locked to island coordinates. Return linear albedo
// and signed relief together so each chip catches light on its raised edge.
fn fallen(p:vec2<f32>,pixel:f32,canopy:f32,damp:f32,patina:f32,straw:f32) -> vec4<f32> {
    var paint=vec4<f32>(0.);
    if pixel>.067 {return paint;}
    let uv=spin(p,.82)*5.35;
    let ij=vec2<i32>(floor(uv));
    let local=fract(uv)-.5;
    let aa=clamp(pixel*5.35,.009,.24);
    // Each leaf is a lance folded along a curved midrib. Its full outline
    // fits even in a cell with displaced centre and random rotation.
    let id=corner(ij);
    let shape=corner(ij+vec2<i32>(40,27));
    let ink=corner(ij+vec2<i32>(-19,73));
    let d=spin(local-.207*vec2<f32>(id-.5,ink-.5),shape*6.2832);
    let width=.15+.24*ink;
    let a=d.x/width;
    let b=d.y-.044*(1.-a*a)*(shape-.5)*2.;
    let edge=abs(b)-width*(.12+.22*shape)*max(0.,1.-abs(a)*abs(a)*.66-abs(a)*.34);
    let spine=1.-smoothstep(.001,.01+aa*.4,abs(b));
    let veins=(1.-smoothstep(.03,.29,abs(fract(a*3.61-abs(b)*10.)-.5)))*(1.-smoothstep(.018,.086,aa));
    let leaf=(1.-smoothstep(-aa,aa,edge))*(1.-smoothstep(.86,1.,abs(a)))*smoothstep(.41,.66,id+.32*canopy+.39*(patina-.5));
    let red=mix(vec3<f32>(.086,.031,.014),vec3<f32>(.43,.193,.036),shape);
    let tint=mix(red,vec3<f32>(.25,.22,.046),smoothstep(.67,.91,ink))*mix(1.19,.66,damp);
    let weight=(1.-smoothstep(.014,.06,pixel))*clamp(.18+.96*canopy+.64*straw,0.,1.)*leaf;
    return vec4<f32>((tint*(.78+.25*veins+.31*spine+.33*sign(b)*a))*weight,weight);
}
fn trail_chips(p:vec2<f32>,pixel:f32,amount:f32)->vec4<f32>{
    if amount<.01 || pixel>.072 {return vec4<f32>(0.);}
    let uv=spin(p,-.57)*10.4;
    let cell=vec2<i32>(floor(uv));
    let a=corner(cell);
    let b=corner(cell+vec2<i32>(-83,71));
    let c=corner(cell+vec2<i32>(117,31));
    let q=spin(fract(uv)-.5-.296*(vec2<f32>(a,b)-.5),c*6.28)*vec2<f32>(1.,1.15+.82*a);
    let l=max(length(q)*.86,max(abs(q.y-.18*q.x),abs(q.x+.24*q.y)));
    let aa=clamp(pixel*8.,.012,.28);
    let r=.067+.193*b;
    let stone=(1.-smoothstep(r-aa,r+aa,l))*smoothstep(.42,.87,c+.21*amount)*amount*(1.-smoothstep(.015,.059,pixel));
    let chip=mix(vec3<f32>(.046,.039,.028),vec3<f32>(.41,.39,.32),a)*(.48+.59*smoothstep(0.,.21,r-l)+q.x);
    return vec4<f32>(chip*stone,stone);
}
fn mountain_finish(p:vec3<f32>,wt:vec3<f32>,up:f32,foot:f32,hue:vec3<f32>,raw:vec3<f32>,mass:f32,water:f32) -> vec4<f32>{
    let uv=p+vec3<f32>(.052,.073,.044)*mass;
    let scale=vec3<f32>(.83,2.21,1.13);
    let weathered=stone_noise(scale*uv*1.7);
    let layers=stone_noise(vec3<f32>(uv.x*1.1,uv.y*6.32+1.12*uv.z+.75*uv.x,uv.z*.78)+.98*weathered);
    let chip=pore_noise(uv*.79,wt,foot,67.);
    let frost=stone_noise(uv*18.3+layers*.62);
    let fine=1.-smoothstep(.022,.14,foot);
    let separation=abs(.48-weathered+(layers-.5)*.18+.135*(frost-.5)*fine);
    let crack=1.-smoothstep(.007,.042+.17*min(foot,.25),separation);
    let chalk=smoothstep(.62,.85,layers+.25*(frost-.5));
    let moss=smoothstep(.56,.75,water*.42+weathered*.29+mass*.21+frost*.14+up*.06);
    let lichen=smoothstep(.55,.81,.74*layers+.27*weathered+.36*(chip-.5)+.32*(frost-.5));
    let rock=mix(vec3<f32>(.057,.061,.07),vec3<f32>(.34,.315,.26),.41*layers+.59*mass);
    let tone=mix(mix(raw,rock,.41),hue,.21)*(1.+.57*(layers-.5)+.51*(chip-.5)*fine+.27*chalk);
    let rind=mix(mix(tone,vec3<f32>(.13,.144,.069),lichen*.76),vec3<f32>(.057,.111,.036)*(.63+frost),moss*.84);
    return vec4<f32>(rind*(1.-.54*crack),.036*layers+.0065*chip*fine-.014*crack+.004*lichen);
}

// Bedrock and the scree broken off it use the same pigment. A broad
// oxidized layer is cut by oblique joints and weathered on wet ledges.
// Filter the cut faces and the mineral dust separately at a distance.
fn scarp_face(p:vec3<f32>, w:vec3<f32>, up:f32, px:f32, wet:f32, under:vec3<f32>) -> vec4<f32> {
    let dip=p.y+dot(p.xz,vec2<f32>(.162,-.219));
    let warp=stone_noise(p*.24);
    let rock=stone_noise(p*vec3<f32>(.69,.82,.66)+warp*.65);
    let grain=pore_noise(p,w,px,11.7);
    let grit=pore_noise(p,w,px,47.3);
    let ridge=stone_noise(vec3<f32>(p.x*.26,dip*.81+warp*.61,p.z*.41));
    let block=abs(rock+.074*(grain-.5)+.031*(grit-.5)-.476);
    let fault=abs(ridge+.072*(rock-.5)+.031*(grain-.5)-.497);
    let line=min(.8*block,fault);
    let light=(1.-smoothstep(.013,.06+.07*px,line))*(1.-smoothstep(.21,1.35,px));
    let split=(1.-smoothstep(.004,.019+px*.039,line))*(1.-smoothstep(.062,.69,px));
    let beds=stone_noise(vec3<f32>(p.x*.79,dip*4.91+1.73*ridge+.91*grain,p.z*1.3));
    let band=(beds-.5)*(1.-smoothstep(.064,.38,px));
    let waterline=1.-smoothstep(.21,2.38,p.y+.96*rock);
    let streak=stone_noise(p*vec3<f32>(1.34,.088,1.5)+.27*rock);
    let wash=smoothstep(.49,.82,streak+.23*(warp-.5));
    let rust=smoothstep(.42,.72,.46*rock+.54*warp+.26*band);
    let rockcol=mix(vec3<f32>(.102,.125,.146),vec3<f32>(.336,.253,.181),rust);
    let sunbleached=smoothstep(.41,.78,.46*ridge+.31*warp+.23*beds+.2*(up-.5));
    var chalk=mix(rockcol,vec3<f32>(.51,.467,.362),sunbleached);
    let mantle=mix(.13,.61,up)*.64+wet*.23+.53*streak+.26*warp+.31*(grain-.5)+.27*(grit-.5);
    let sponge=smoothstep(.63,.87,mantle)*smoothstep(.22,1.8,p.y);
    let moss=mix(vec3<f32>(.041,.072,.028),vec3<f32>(.17,.213,.046),smoothstep(.21,.78,grain));
    chalk=mix(mix(chalk,under,.29),moss,sponge);
    let albedo=chalk*(1.-.31*wash-.29*waterline)*(1.+.69*band+.26*(grit-.5)+.29*(grain-.5))*(1.-.25*split-.105*light);
    return vec4<f32>(albedo,.064*ridge+.033*band+.017*grain+.005*grit-.032*light-.009*split+.013*sponge);
}

// Warped patches of gravel, not a uniform dusting over every footpath.
// Near pebbles have a raised rim, an occluded foot and independent hue.
fn scree(p:vec2<f32>,px:f32,density:f32) -> vec4<f32> {
    if px>.093 || density<.005 {return vec4<f32>(0.);}
    let uv=spin(p,1.21)*5.23;
    let ij=vec2<i32>(floor(uv));
    var result=vec4<f32>(0.);
    let aa=clamp(px*4.2,.01,.24);
    for(var y=-1;y<=1;y++){
        for(var x=-1;x<=1;x++){
            let k=vec2<i32>(x,y);
            let key=ij+k;
            let j=corner(key);
            let b=corner(key+vec2<i32>(-81,93));
            let c=corner(key+vec2<i32>(132,39));
            let z=corner(key+vec2<i32>(-59,221));
            let offset=fract(uv)-vec2<f32>(k)-vec2<f32>(j,b);
            let q=spin(offset,z*6.283185);
            let edge=max(abs(q.x+.17*q.y),abs(q.y-.085*q.x)*(1.16+.71*b));
            let r=(.057+.256*c*c)*(.48+.67*density);
            let metric=mix(length(q),edge,.7);
            let span=r-metric;
            let pebble=smoothstep(-aa,aa,span);
            let toe=smoothstep(-aa-.074,-.005,span)*(1.-pebble);
            let bulge=clamp(span/r,0.,1.);
            let chalk=mix(vec3<f32>(.064,.044,.027),vec3<f32>(.355,.287,.204),z);
            let albedo=mix(chalk,vec3<f32>(.145,.149,.156),b*.79)*(.78+.33*bulge-.36*dot(offset,vec2<f32>(2.,1.3)));
            result+=vec4<f32>(pebble*albedo,pebble+.47*toe);
        }
    }
    return min(result,vec4<f32>(1.))*density*(1.-smoothstep(.018,.091,px));
}
