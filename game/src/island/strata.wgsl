// Densely packed individual fragments under a thinner layer of drift sand.
// The distance field has no texture coordinates tied to the projected mesh.
// Each fragment has a separate long axis, size, lip and crushed end.
fn clasts(uv:vec2<f32>,aa:f32)->vec4<f32> {
 let cell=vec2<i32>(floor(uv));
 let p=fract(uv);
 var rock=vec4<f32>(0.);
 for(var j=-1;j<=1;j++){
   for(var k=-1;k<=1;k++){
     let turn=vec2<i32>(j,k);
     let id=cell+turn;
     let seed=corner(id);
     let wobble=corner(id+vec2<i32>(31,-47));
     let tint=corner(id+vec2<i32>(74,13));
     let offset=vec2<f32>(turn)+.05+.90*vec2<f32>(seed,wobble);
     let r=p-offset;
     let span=.105+.33*tint*tint;
     let axis=normalize(vec2<f32>(wobble-.5,.137+seed*1.28-wobble));
     let side=vec2<f32>(axis.y,-axis.x);
     let chip=vec2<f32>(dot(r,axis),dot(r,side)*(.88+1.6*wobble));
     let edge=max(length(chip),abs(dot(chip,vec2<f32>(.71,1.05)))+.09*span*seed);
     let d=(edge-span);
     let cover=1.-smoothstep(-aa,aa,d);
     // Shade the sheltered edge more than the sunward lip.
     let rim=(1.-smoothstep(-aa,.022+aa,abs(d)))*smoothstep(-.16,.17,r.x*.82-r.y*.52);
     let height=span*sqrt(max(0.,1.-pow(min(edge/span,1.),2.)));
     rock=max(rock,vec4<f32>(cover,cover*seed,rim,height));
   }
 }
 return rock;
}

// Return linear diffuse and height change in metres. Low frequency pools
// determine sorting. Small components fade before reaching a pixel in size.
fn detritus(q:vec3<f32>,base:vec3<f32>,fine:f32,rock:f32,rough:f32,
            dune:f32,lee:f32,phot:f32,hot:f32,lit:f32)->vec4<f32>{
 let wet=1.-smoothstep(.042,.129,fine);
 let micro=1.-smoothstep(.004,.017,fine);
 let medium=1.-smoothstep(.016,.062,fine);
 if wet<=0. {return vec4<f32>(base,0.);}
 var dyed=base;
 var shift=0.;
 let foliation=dot(q,vec3<f32>(.7,2.83,-.48))+.60*lee+1.21*phot+.11*rough;
 let warped=q+vec3<f32>(.26,.34,.13)*(phot+.35*lee+.084*rough);
 let bed=stone_noise(warped.zxy*vec3<f32>(.8,1.17,1.5));
 let rime=stone_noise(warped.yzx*5.34+.13*rough);
 let micrograin=stone_noise(warped*24.87+.77*rime);
 let granules=stone_noise(q.xzy*67.18+.67*micrograin);
 if rock<.999 {
    let beach=1.-rock;
    let bedload=smoothstep(.37,.74,.57*bed+.14*rime+.23*lee+.19*dune);
    let rake=sin(foliation*3.3+bed*5.3+1.87*lee);
    let scatter=clasts(spin(q.xz,.83)*10.87+.72*bed+.07*rime,clamp(7.*fine,.012,.25));
    let sand=clasts(spin(q.xz,-.38)*39.44+.51*rime+.11*micrograin,clamp(30.*fine,.021,.33));
    let large=bedload*medium*beach;
    let small=(.24+.68*bedload)*micro*beach;
    let sharp=1.-smoothstep(.0009,.006,fine);
    let quartz=stone_noise(q.zxy*224.79+.72*granules);
    let variegated=(.23*(micrograin-.5)*medium+.51*(granules-.5)*micro+.94*(quartz-.5)*sharp);
    let grain=vec3<f32>(1.07,1.017,.90);
    let iron=vec3<f32>(.37,.24,.15);
    let fill=mix(iron,grain,smoothstep(.13,.68,scatter.y));
    dyed*=1.+beach*(variegated+.096*rake*wet);
    dyed=mix(dyed,(.37*base+.47*fill)*(.74+.47*micrograin),large*scatter.x*.91);
    dyed*=1.-.32*scatter.z*large-.25*sand.z*small;
    dyed+=small*sand.x*(grain*(sand.y*.71+.14)-base*.53);
    shift+=.041*large*scatter.w+.009*small*sand.w+beach*(.00062*variegated+.0024*(rime-.5)+.0013*rake)*wet;
 }
 if rock>.001 {
    // Eroded bedding planes cut by pale secondary veins and pinholes.
    let rate=vec3<f32>(.6,1.17,.57);
    let lamina=stone_noise(rate*vec3<f32>(q.z,foliation,q.x)+.104*rime);
    let striae=sin(16.6*foliation+4.78*lamina+.76*rime);
    let cleavage=abs(.17*rough+.49*lamina+.24*lee+.10*rime-.495);
    let hair=abs(.64*bed+.28*rime+.08*micrograin-.47);
    let join=1.-smoothstep(.003,.03+.19*fine,cleavage);
    let shelf=1.-smoothstep(.012,.084,cleavage);
    let inlay=(1.-smoothstep(.003,.019+.41*fine,hair))*smoothstep(.38,.64,lee)*medium;
    let pock=smoothstep(.61,.86,.72*micrograin+.28*granules)*medium;
    let marl=mix(vec3<f32>(.35,.33,.21),vec3<f32>(.71,.36,.094),hot);
    let oxide=smoothstep(.41,.78,.63*rime+.23*granules+.28*phot);
    let glaze=mix(vec3<f32>(.43,.12,.15),vec3<f32>(.038,.29,.18),smoothstep(.16,.69,bed));
    let bloom=smoothstep(.4,.73,.32*lee+.47*bed+.31*micrograin)*oxide;
    let luster=wet*rock;
    dyed=mix(dyed,glaze*(.26+.66*phot),luster*bloom*.68*lit);
    // Stratified stone used to subtract up to 80% of the incoming
    // colour on one narrow contour. The changing pixel footprint and
    // normal made the contour pulse as the eye crossed a ledge.
    let inclusions=smoothstep(.41,.76,.45*micrograin+.41*granules+.18*rime);
    let dent=.32*pock+.063*shelf*inclusions;
    let patina=.17*(bed-.5)+.41*(rime-.5)+medium*(.081*striae+.57*(micrograin-.5));
    let crystals=(.44*micrograin+.56*granules-.5)*micro;
    dyed*=mix(1.,clamp(1.+patina-dent+.64*crystals,.57,1.57),luster);
    dyed+=luster*marl*(inlay*inclusions*(.18+.13*rough)+.05*join*inclusions+.16*smoothstep(.77,.95,granules)*micro);
    shift+=luster*(.021*(rime-.5)-.003*shelf*inclusions-.004*pock+.0019*inlay+.0025*medium*striae+.0018*(granules-.5)*micro);
 }
 return vec4<f32>(max(dyed,vec3<f32>(.0007)),shift);
}

// A dislocated joint network in rock coordinates. Adjacent blocks share
// the same crack and its bevel, even across cliffs and cave ceilings.
// The first two distances give the rim, the nearest centre the block tint.
fn joints14(p:vec3<f32>)->vec3<f32>{
 let cell=vec3<i32>(floor(p));
 let f=fract(p);
 var d=vec2<f32>(8.);
 var tone=0.;
 for(var z=-1;z<=1;z++){
  for(var y=-1;y<=1;y++){
   for(var x=-1;x<=1;x++){
    let delta=vec3<i32>(x,y,z);
    let id=cell+delta;
    let k=corner(id.xy+id.z*vec2<i32>(79,-241));
    let center=vec3<f32>(delta)+.16+.68*fract(k*vec3<f32>(373.17,139.53,601.73));
    let v=f-center;
    let h=dot(v,v);
    if h<d.x { d=vec2<f32>(h,d.x);tone=k; }
    else {d.y=min(d.y,h);}
   }
  }
 }
 let r=sqrt(max(vec2<f32>(0.),d));
 return vec3<f32>(r.y-r.x,r.x,tone);
}

// Per-habitat sediment mapped in metres. Small double ridges disappear
// into patches of silt. Shell hash accumulates along their trailing edge.
fn seabed14(col:vec3<f32>,q:vec3<f32>,mineral:f32,px:f32,up:f32,
            drift:vec4<f32>,wear:vec4<f32>)->vec4<f32>{
 let near=1.-smoothstep(.053,.24,px);
 if near<=0. {return vec4<f32>(col,0.);}
 let moon=g.biomes.x;
 let cay=g.biomes.y;
 let wood=g.biomes.z;
 let hot=g.biomes.w;
 let reef=g.depths.x;
 let blue=g.depths.y;
 let marble=g.depths.z;
 let pool=drift.x;
 let mass=drift.y;
 let erosion=drift.z;
 let vein=drift.w;
 let grit=wear.x;
 let granule=wear.y;
 let cleft=wear.z;
 let silt=wear.w;
 var c=col;
 var h=0.;
 let m=1.-smoothstep(.018,.092,px);
 let close=1.-smoothstep(.004,.021,px);
 let exposed=clamp(mineral*.9+(1.-smoothstep(.62,.94,up))*.8,0.,1.);
 if exposed<.999 {
    let weight=near*(1.-exposed);
    let dir=spin(q.xz,1.07+.24*fract(g.climate.x));
    let dune=noise(vec2<f32>(dir.x*.43,dir.y*.72)+mass*.6);
    // As the local current turns, shorter cross ripples break up each
    // train. Gravel and sheltered patches interrupt the sand ridges.
    let flow=noise(dir*vec2<f32>(.31,.54)+.47*pool);
    let axis=dir.y*.88+dir.x*.18+.68*dune+.22*(pool-.5)+.56*mass;
    let row=axis*(15.2+4.7*fract(g.climate.y))+2.4*dune+1.29*sin(dir.x*1.44+pool);
    let other=dir.x*9.16-dir.y*14.72+9.8*flow+5.7*mass+2.6*dune;
    let turn=smoothstep(.34,.74,.68*flow+.33*pool+.13*erosion);
    let fork=mix(sin(row)+.19*sin(row*2.+.72),sin(other)+.22*sin(2.*other+.74),turn);
    let light=mix(cos(row),cos(other),turn)+.17*cos(2.*row+.62);
    let tube=smoothstep(.31,.68,.28*mass+.46*dune+.28*pool-.18*erosion);
    let sorted=(.51+.36*cay+.21*moon+.07*reef-.23*wood-.36*hot-.34*blue);
    let ridge=(.121+.89*tube)*sorted;
    let back=smoothstep(.33,1.18,-fork+.39*(erosion-.5));
    let sand=vec3<f32>(.61,.56,.44)*(.88+.47*(silt-.5))
          +moon*vec3<f32>(-.15,-.13,.21)+cay*vec3<f32>(.24,.16,.063)
          +wood*vec3<f32>(-.24,-.22,-.26)+blue*vec3<f32>(-.34,-.3,-.09)
          +hot*vec3<f32>(-.37,-.43,-.36)+marble*vec3<f32>(.08,-.027,-.07);
    // Coarse dark grains and crests share the same flow.
    let bed=smoothstep(.35,.7,.41*pool+.26*erosion+.35*mass+.22*back);
    let chips=clasts(spin(q.xz,.28)*4.4+.52*pool+.086*grit,clamp(px*2.4,.003,.28));
    let grain=clasts(spin(q.xz,.98)*22.65+.24*pool+.049*grit,clamp(px*16.,.015,.27));
    let lace=bed*m;
    let gritColor=mix(vec3<f32>(.12,.066,.037),vec3<f32>(.97,.81,.56),chips.y);
    var bank=mix(c,sand,.31);
    bank*=1.+(.164*light-.19*back+.057*fork)*ridge*m+.30*(granule-.5)*m-.21*bed;
    bank=mix(bank,gritColor*(.61+.62*granule),chips.x*lace*.82);
    bank*=1.-.51*chips.z*lace+.84*(grain.y-.43*grain.x)*close-.32*grain.z*close;
    let bar=stone_noise(vec3<f32>(dir.x,axis*4.01,q.y)*1.98+.38*dune);
    bank*=1.+.26*(bar-.5);
    // A meandering feeding track leaves paired banks in deeper deposits.
    let crawl=q.xz*.34;
    let curl=noise(crawl*1.37+.07*pool)+.067*noise(crawl*3.41);
    let trail=abs(curl-.55);
    let lengthMask=smoothstep(.57,.78,.6*mass+.53*pool)*m*(.27+.73*blue);
    let rut=(1.-smoothstep(.001,.011,trail))*lengthMask;
    let rim=(1.-smoothstep(.001,.006,abs(trail-.013)))*lengthMask;
    bank*=1.-.094*rut+.067*rim;
    c=mix(c,bank,weight);
    h+=weight*(.016*fork*ridge*m+.052*lace*chips.w+.014*close*grain.w+.006*(bar-.5)+.004*rim-.009*rut);
 }
 if exposed>.001 {
    let weight=exposed*near*(.64+.35*smoothstep(.24,.7,.43*mass+.61*pool));
    let bent=q+vec3<f32>(.13,.23,-.18)*mass+vec3<f32>(.129,.137,.18)*pool+.061*erosion+.018*grit;
    let stone=vec3<f32>(bent.x*.83,bent.y*(2.91-1.91*hot-1.05*blue)+bent.x*.32-bent.z*.26,bent.z*1.06);
    let joint=joints14(stone);
    let fiss=1.-smoothstep(.007+.13*px,.036+.31*px,joint.x);
    let edge=1.-smoothstep(.009,.146,joint.x);
    let top=(1.-smoothstep(.012,.065,abs(joint.x-.103)))*smoothstep(.28,.63,vein);
    let bulb=pow(max(0.,1.-joint.y*joint.y),1.8);
    let crust=stone_noise(q*2.68+vec3<f32>(.41,.73,.51)*grit);
    let patina=.37*crust+.26*mass+.28*pool+.21*grit+.10*granule;
    let growth=smoothstep(.53,.654,patina)*(.41+.59*m);
    let ridge=(1.-smoothstep(.002,.017,abs(patina-.614)))*m;
    let veins=smoothstep(.36,.62,joint.z)*(1.-smoothstep(.015,.038,abs(joint.x-.033-.055*erosion)));
    let lava=hot*.76+blue*.57;
    let color=vec3<f32>(.23,.135,.11)+moon*vec3<f32>(.16,-.041,.28)
          +wood*vec3<f32>(-.142,.047,-.071)+hot*vec3<f32>(.066,-.078,-.094)
          +cay*vec3<f32>(.28,.097,.019)+reef*vec3<f32>(.22,-.07,.047)
          +blue*vec3<f32>(-.173,-.034,.078)+marble*vec3<f32>(.028,.116,.019);
    var face=mix(c,color*(.51+.66*crust+.42*mix(.5,joint.z,smoothstep(.0,.21,joint.x))),growth*(.74-.28*blue));
    face=mix(face,vec3<f32>(.058,.043,.042)*(.34+bulb+.13*grit),hot*.52);
    face*=1.+.15*(joint.z-.51)*smoothstep(.0,.21,joint.x)+(.265+.16*lava)*(bulb-.36)+.46*(grit-.5)*m;
    face+=vec3<f32>(.37,.245,.15)*(.061*ridge+.09*top+.15*veins*m*(1.-hot));
    // Porous mineral grains break up the joints. A fully connected
    // network of dark cell boundaries looks like inverted caustics.
    let eroded=smoothstep(.41,.78,.55*crust+.36*grit+.13*erosion);
    face*=1.-(.043*edge+.025*fiss)*eroded;
    face+=vec3<f32>(.036,.043,.046)*(.32+.68*grit)*top;
    c=mix(c,face,weight);
    h+=weight*(.095*bulb*(.7+lava)+.022*growth-.004*edge*eroded-.001*fiss+.004*top+.0025*ridge);
 }
 return vec4<f32>(max(c,vec3<f32>(.0006)),h);
}
