
// Hinged valves, flexible rays, and skin details share the same rest pose.
// The shadow and visible passes use the same deformation on each vertex.
// x is shelter response to a passing body. y follows smaller prey at the den.
fn passing(p:vec3<f32>)->vec2<f32>{
 let diver=1.-smoothstep(.63,2.37,distance(g.eye.xyz,p));
 if distance(g.eye.xyz,p)>34.{return vec2<f32>(0.);}
 var drive=vec2<f32>(diver,0.);
 for(var j=0u;j<20u;j++){
    let other=g.neighbors[j];
    let span=distance(p,other.xyz);
    let weight=smoothstep(.023,.18,other.w);
    let large=smoothstep(.17,.48,other.w);
    let wake=1.-smoothstep(.81+other.w,2.24+2.65*other.w,span);
    drive=max(drive,weight*vec2<f32>(wake*large,(1.-large)*(1.-smoothstep(1.04,3.2,span))));
 }
 return drive;
}
// A star takes several seconds to extend a leading arm. The bivalve
// snaps down on the final approach and tests the water before reopening.
fn star_tide(clock:f32)->f32{
 let seed=fract(clock*.618034);
 let t=fract(seed+g.eye.w/(21.+8.*fract(clock*.415)));
 return smoothstep(.04,.48,t)*(1.-smoothstep(.61,.89,t));
}
fn valve_turn(v:Model,p:vec3<f32>,r:vec3<f32>)->vec3<f32>{
 let y=v.data.y;
 let c=sqrt(max(0.,1.-y*y));
 let clock=round(v.motion.w*.125);
 let yaw=v.motion.w-clock*8.;
 let axis=vec3<f32>(c*cos(yaw),y,c*sin(yaw));
 let root=p-v.motion.xyz;
 let phase=dot(v.pos-v.motion.xyz,vec3<f32>(.617,.774,1.205));
 let breath=sin(g.eye.w*(.58+.11*sin(phase))+phase);
 var close=passing(root).x;
 if distance(root,g.eye.xyz)<19. {
    let memory=learned_caution(root,1.);
    let zone=clamp(1.+.67*memory,.52,1.74);
    let flee=1.-smoothstep(.64*zone,2.37*zone,distance(root,g.eye.xyz));
    close=max(flee,max(.59*max(memory,0.),close*(1.+.65*min(memory,0.))));
 }
 if clock>0. {close=max(close,smoothstep(.78,.92,star_tide(clock)));}
 let spread=.074+(.943*smoothstep(-.91,.08,breath)+.039*sin(g.eye.w*1.6+phase))*(1.-.94*close);
 let a=cos(spread);
 return r*a-cross(axis,r)*sin(spread)+axis*dot(axis,r)*(1.-a);
}
fn tide_point(v:Model,p:vec3<f32>)->vec3<f32>{
 let mat=v.data.x;
 if mat==73.{return p+valve_turn(v,p,v.motion.xyz)-v.motion.xyz;}
 if mat==72. || mat==74.{return p;}
 let side=vec3<f32>(cos(v.motion.x),0.,sin(v.motion.x));
 let along=vec3<f32>(-side.z,0.,side.x);
 let y=vec3<f32>(0.,1.,0.);
 let scale=v.motion.y;
 let w=v.data.y;
 let a=v.motion.w;
 let t=g.eye.w;
 let f=v.motion.z;
 let contact=passing(p);
 let wary=contact.x;
 var d=vec3<f32>(0.);
 if mat==70.{
    let tip=w*w*w;
    if f<0. {
        let clock=floor(-f);
        let slope=(fract(-f)-.5)/.49;
        let advance=star_tide(clock);
        let track=side*sqrt(max(0.,1.-slope*slope))+y*slope;
        let lead=tip*max(0.,cos(a));
        d+=track*((.164+.028*lead)*advance-.026);
        d+=y*(lead*advance*.064);
    }
    d+=tip*(1.-.85*wary)*(y*.026*(.55+.45*sin(t*.88+f+a*2.))+along*.008*cos(t*.66+f+a));
 }else if mat==71.{
    let reach=sin(.217*t+f+.29*sin(.61*t+f));
    d+=along*(.034*reach-.024*w*w*wary);
    d-=y*w*.016*wary;
    d+=w*(1.-wary*.76)*(side*.032*sin(1.38*t+f+a)+y*.019*cos(1.75*t+f+a));
 }else if mat==75. || mat==76.{
    // Mantle contraction leads the drifting arms. Each arm has its own
    // propagation velocity, phase and cross-axis sweep, strongest at its tip.
    let pace=t*1.15+f;
    let beat=pace+.53*sin(pace*.57);
    let jet=smoothstep(.49,.94,sin(beat));
    d=along*(.132*sin(.47*t+f)-.114*mix(jet,1.,wary))
      +y*.133*cos(.62*t+f+.4*sin(.52*t));
    if mat==76.{
       let sweep=t*(1.53+.24*cos(a*3.))+f+a*3.71-w*8.4;
       let shear=.89*t+f+a*2.31-w*4.8;
       d+=w*(.43+.57*w)*(1.-.38*jet-.20*wary)*(side*(.223*cos(sweep)+.096*sin(shear))+
           y*(.217*sin(sweep)+.153*cos(shear))+along*.105*sin(shear*1.2));
    }else{
       d+=y*w*.138*sin(t*2.45+f+dot(p,along)*4.2/scale);
    }
 }else if mat==77.{
    let snap=smoothstep(.56,.96,sin(2.6*t+f)) * contact.y*(1.-wary);
    let lean=.099*(1.-snap)*sin(.74*t+.65*sin(.56*t)+f-w*1.7);
    let gape=.011+.024*(.5+.5*sin(t*1.83+f))+.018*snap;
    let withdraw=vec3<f32>(0.,-.116,0.)-along*.052;
    let strike=side*lean+y*.024*cos(1.21*t+f)+along*(.044*cos(.66*t+f)+.074*snap);
    d+=w*mix(strike,withdraw,wary)-y*a*gape*(1.-wary*.81);
 }else if mat==78.{
    let hold=sin(.43*t+f);
    let cling=1.-.73*wary-.22*smoothstep(.67,.98,hold);
    d+=cling*(side*.103*sin(1.12*t+f)+y*.085*sin(1.43*t+f+.33*hold)+along*.051*cos(.72*t+f))-y*.102*wary;
    d+=side*.079*w*sin(t*29.+p.y*26.+f);
 }else if mat==79.{
    d+=side*.036*w*w*sin(1.48*t+f+p.x*.59);
 }
 return p+scale*d;
}
// tidepool::skin_payload stores the pigment and the undeformed, unscaled
// body coordinate in one Float32x3 attribute. Decode in the vertex stage.
// The original garden pearl shares material 74 but uses plain color.
fn tide_paint(c:vec3<f32>)->vec3<f32>{
 return select(c,floor(c/4096.)/1024.,any(c>vec3<f32>(8.)));
}
fn tide_rest(c:vec3<f32>)->vec3<f32>{return 16.*fract(c/4096.)-8.;}
fn tide_surface(v:Model,p:vec3<f32>)->Surface{
 let q=tide_point(v,p);
 var n=v.normal;
 if v.data.x==73.{n=valve_turn(v,p,n);}
 return Surface(g.vp*vec4<f32>(q,1.),q-g.eye.xyz,n,tide_paint(v.color),vec2<f32>(v.data.x,.97),v.motion.w,tide_rest(v.color));
}
fn tide_color(i:Surface,lit:vec3<f32>,n:vec3<f32>,v:vec3<f32>,px:f32)->vec3<f32>{
 let mat=round(i.info.x);
 let rim=1.-clamp(dot(n,v),0.,1.);
 let q=i.rest;
 let scale=select(1.,.26,mat==75.||mat==76.);
 let close=1.-smoothstep(.004,.025,px*scale);
 let patches=stone_noise(q*(14.1*scale));
 let freckles=mix(.5,stone_noise(q*(61.37*scale)+vec3<f32>(patches*.41)),close);
 let pores=mix(.5,stone_noise(q*(158.2*scale)),1.-smoothstep(.0015,.006,px*scale));
 let pearl=mat==74.;
 let shell=mat==72.||mat==73.;
 let base=i.color*i.color;
 let shine=normalize(v+vec3<f32>(.32,.73,.60));
 let specular=pow(max(0.,dot(n,shine)),select(41.,83.,pearl));
 var out=lit+base*(.175+.157*max(n.y,0.)+.149*g.sun.w);
 let dots=smoothstep(.621,.731,freckles*.84+patches*.16)*close;
 if pearl{
    // Soft shell bounce below, a cold window of sky above. The optical
    // path through the outer layers varies with the viewing angle.
    let reflection=reflect(-v,n);
    let tilt=dot(n,vec3<f32>(.36,.87,-.25));
    let film=vec3<f32>(.78,.79,.86)+vec3<f32>(.164,.126,.151)*cos(vec3<f32>(.8,3.,4.5)+rim*11.+1.33*tilt);
    let sky=pow(smoothstep(.08,.94,reflection.y),2.);
    let pearlLight=.19+.4*smoothstep(-.8,.93,tilt)+.16*rim;
    let halo=pow(max(0.,dot(n,shine)),11.);
    let bounced=smoothstep(.12,1.,-reflection.y);
    out=film*pearlLight+lit*.14+vec3<f32>(.2,.48,.56)*sky;
    out+=vec3<f32>(.32,.087,.27)*bounced+.32*halo+2.54*specular;
    out+=vec3<f32>(.15,.44,.47)*pow(rim,3.36);
    // The rolled nacre rim is clearest between the blue sky reflection
    // and the warm bounce from the inner shell.
    let lustre=.5+.5*cos(vec3<f32>(.39,2.43,4.96)+rim*22.+1.7*tilt+1.8*patches);
    out+=lustre*(.09+.16*rim)*close*pow(max(0.,1.-abs(tilt)),2.);
 }else if shell{
    let growth=.93+.14*(patches-.5)+.146*(pores-.5);
    let opal=.5+.48*sin(9.3*rim+4.21*patches);
    out=out*growth+rim*rim*(vec3<f32>(.025,.123,.149)+opal*base*.179);
    out+=specular*vec3<f32>(.37,.51,.63);
    out+=max(0.,i.color.g-i.color.r)*vec3<f32>(.025,.29,.35);
    let mantle=smoothstep(.017,.21,i.color.g-i.color.r);
    let islands=1.-smoothstep(.012,.106,abs(freckles-.31+.1*patches));
    out+=mix(vec3<f32>(.106,.041,.017),vec3<f32>(.058,.43,.61),mantle)
         *close*islands*(.34+rim);
 }else{
    let bright=select(.137,.254,mat==77.);
    let mixin=select(vec3<f32>(.94,.64,.36),vec3<f32>(.21,.74,.92),mat==75. || mat==76.);
    let spots=select(dots,1.-smoothstep(.029,.116,abs(patches+.21*freckles-.61)),mat==77.);
    out=out*(.94+.19*(freckles-.5)+.17*(pores-.47))*(1.-bright*.57*spots);
    out+=mixin*(.29+base)*spots*bright;
    out+=specular*vec3<f32>(.37,.47,.53)+rim*rim*vec3<f32>(.041,.103,.138);
    if mat==70. {
       let stipple=smoothstep(.31,.67,pores+.14*(freckles-.5));
       let lace=(1.-smoothstep(.034,.098,abs(freckles+.12*pores-.54)));
       out=out*(.68+.26*stipple+.23*patches);
       out+=vec3<f32>(.34,.25,.16)*lace*stipple*(.21+.16*rim);
    }
    if mat==75. || mat==76. {
       let iridescence=.5+.5*cos(vec3<f32>(1.,3.,4.)+8.1*rim+4.3*patches);
       let flare=.51+.49*sin(1.73*g.eye.w-3.1*q.z+2.*patches);
       out+=vec3<f32>(.041,.181,.214)*iridescence*(rim+flare*.23);
       if mat==75. && i.lum>1.5{out+=vec3<f32>(.023,.89,.901)*(.9+.24*sin(g.eye.w*1.7+q.z*3.));}
    }
 }
 return out;
}



// Thin radial canals inside the bell carry a slowly moving pulse. The
// oral arms use separate lengthwise coordinates so their edges stay put.
fn bell_light(i:Surface,lit:vec3<f32>,n:vec3<f32>,v:vec3<f32>,px:f32)->vec3<f32>{
 let p=i.rest;
 let rim=pow(1.-clamp(dot(n,v),0.,1.),2.);
 let tint=mix(i.color,vec3<f32>(.44,.83,.98),.29);
 let pearl=vec3<f32>(.61,.95,1.);
 let beat=g.eye.w;
 let close=1.-smoothstep(.011,.055,px);
 if p.z>2. {
    let strand=1.-smoothstep(.04,.31,abs(p.x));
    let flow=.5+.5*sin(p.y*48.-beat*2.37+1.9*p.x);
    let pulse=pow(flow,5.);
    let cord=select(.47,.67,p.z>4.);
    let twist=.5+.5*cos(17.*p.x+21.*p.y-1.2*beat);
    let droplets=pow(.5+.5*cos(82.*p.y+1.07*twist),5.)*close;
    return lit*(.76+.18*flow)+tint*(.18*strand+.19*pulse*cord)
          +pearl*.18*twist*droplets*strand;
 }
 let radius=length(p.xz);
 let az=atan2(p.x,p.z+.00001);
 let wall=smoothstep(.12,.45,radius);
 let wave=sin(radius*15.-1.78*beat+3.*i.lum);
 let spoke=8.*az+.31*sin(4.*az+radius*5.);
 let veins=pow(.5+.5*cos(spoke),19.);
 let ribs=pow(.5+.5*cos(2.*spoke+.9*wave),12.);
 let rim_lamps=pow(.5+.5*cos(48.*az+.91*wave),3.);
 let tide=smoothstep(.79,.96,radius);
 let fire=.5+.5*cos(beat*1.67-radius*8.+i.lum);
 let fold=abs(p.xz);
 let petal=length((fold-vec2<f32>(.253,.251))*vec2<f32>(1.,.89));
 let blush=1.-smoothstep(.013,.043,abs(petal-.145));
 let halo=exp(-51.*(petal-.147)*(petal-.147));
 let diffuse=lit*(.80+.091*wave+.11*halo);
 let caps=tint*wall*(.26*veins+.18*ribs+.057*rim)*(.51+.57*fire);
 let glitter=stone_noise(p*38.);
 let flares=smoothstep(.64,.793,glitter)*(.37+.64*rim);
 // Two diverging branches leave each primary canal at the bell margin.
 let fork=smoothstep(.44,.9,radius);
 let branch=abs(acos(clamp(cos(spoke),-1.,1.))-fork*1.68);
 let branching=(1.-smoothstep(.043,.21,branch))*fork*(1.-tide);
 let edge=1.-smoothstep(.01,.062,abs(radius-.917+.029*cos(az*16.)));
 let refraction=.5+.5*cos(vec3<f32>(.7,2.2,4.9)+7.3*rim+wave);
 return diffuse+tint*(.114*halo+.17*rim+.104*tide)
      +close*(.26*pearl*branching*(.39+.61*fire)+.23*edge*refraction)
      +close*(caps+pearl*(.207*blush+.23*rim_lamps*tide+.16*flares));
}

// Local pigment and relief under the common sun and wave light. Tide
// coordinates are unscaled, and their derivative controls close detail.
fn tide_hide(i:Surface,base:vec3<f32>,px:f32)->vec4<f32>{
 let mat=round(i.info.x);
 let q=i.rest;
 let scale=select(1.,.34,mat==75.||mat==76.);
 let near=1.-smoothstep(.015,.077,px*scale);
 let fine=1.-smoothstep(.002,.013,px*scale);
 if near<.001 || mat==74.{return vec4<f32>(base,0.);}
 let field=q*scale;
 let clouds=stone_noise(field*9.3);
 let flecks=stone_noise(field*39.7+clouds*.37);
 let rough=stone_noise(field*123.8);
 let warp=clouds-.5;
 let grit=rough-.5;
 var body=base;
 var bump=.0007*grit*fine;
 if mat==70. {
    // Radial rosettes between raised ossicles on the starfish arm.
    let u=length(q.xz);
    let az=atan2(q.z,q.x+.00001)-i.lum;
    let along=cos(az)*u;
    let across=abs(sin(az))*u;
    let channel=exp(-3700.*across*across);
    let nodes=pow(.5+.5*cos((along-.055)*94.+2.45*warp),4.)*channel;
    let pin=smoothstep(.57,.72,flecks+.22*grit);
    let lace=1.-smoothstep(.019,.091,abs(clouds+.22*flecks-.613));
    let warm=mix(vec3<f32>(.82,.44,.16),vec3<f32>(1.,.84,.54),clouds);
    body=body*(.78+.27*clouds+.34*grit*fine+.077*channel-.19*lace);
    body=mix(body,warm,.26*nodes+.33*pin*fine);
    bump+=.0033*nodes+.0014*pin*fine-.0009*lace;
    let rail=1.-smoothstep(.003,.018,abs(across-.031));
    let spine=pow(.5+.5*cos(129.*along+.97*warp),4.)*rail*fine;
    body=mix(body,vec3<f32>(.99,.84,.59),.56*spine);
    bump+=.0019*spine;
 }else if mat==71. {
    // Eroded growth bands wrap around each whorl. The foot gets much
    // finer stippling and a wet margin where it touches the substrate.
    let z=q.z+.072;
    let center=q.y-.334;
    let az=atan2(center,z+.00001);
    let spiral=length(vec2<f32>(center,z))-.0159*az;
    let shell=smoothstep(.124,.243,q.y)*(1.-smoothstep(.238,.36,q.z));
    let belts=.5+.5*sin(spiral*74.+1.93*warp);
    let raised=pow(belts,5.);
    let teeth=.5+.5*cos(23.*az+warp+spiral*62.);
    let patina=mix(vec3<f32>(.076,.064,.039),vec3<f32>(.91,.701,.448),teeth);
    body*=.87+.26*clouds+shell*(.34*(belts-.5)+.23*grit*fine);
    body=mix(body,patina,.41*shell*raised*fine);
    bump+=.0019*shell*raised*fine;
    let lip=pow(.5+.5*cos(31.*az+2.7*warp+spiral*39.),5.)*fine;
    let worn=lip*shell*(.24+.76*belts);
    let pedal=(1.-shell)*fine*smoothstep(.53,.78,flecks+.22*grit);
    body=mix(body,vec3<f32>(.89,.79,.57),.46*worn);
    body*=1.-.39*pedal;
    bump+=.0016*worn+.0011*pedal;
 }else if mat==72. || mat==73. {
    let xy=vec2<f32>(q.x/.469,(q.z+.013)/.335);
    let r=length(xy);
    let theta=atan2(xy.y,xy.x+.0001);
    let wash=1.-smoothstep(.13,.52,r);
    let tide=r+.014*warp+.016*sin(6.*theta+r*.53);
    let ring=.5+.5*sin(121.*tide+1.3*flecks);
    let dark=pow(.5+.5*cos(tide*36.+.91*flecks),4.);
    let fiber=.5+.5*cos(theta*66.+warp*1.9);
    let enamel=smoothstep(.2,.67,i.color.b-i.color.r+.3);
    let pale=vec3<f32>(.821,.61,.411);
    let green=vec3<f32>(.023,.135,.139);
    body*=.94+.26*warp+fine*(.24*ring+.24*(fiber-.5)-.22*dark);
    body=mix(body,mix(pale,green,enamel),.24*wash);
    let lip=1.-smoothstep(.012,.042,abs(r-.904));
    body+=vec3<f32>(.068,.056,.039)*lip;
    bump+=fine*.00131*(ring+fiber*.47)+.002*lip;
    let scroll=smoothstep(.34,.75,r)*fine;
    let fan=pow(.5+.5*cos(theta*17.+.62*warp),5.)*scroll;
    let chalk=pow(ring,6.)*fan;
    body=mix(body,vec3<f32>(.9,.75,.57),.37*chalk*(1.-enamel));
    bump+=.00213*fan-.00119*chalk;
 }else if mat==75. || mat==76. {
    // Nested fields of chromatophores. The passing color waves alter
    // expansion and hue, never the location of the spots on the mantle.
    let wave=.5+.5*sin(q.z*6.2+q.y*3.4+g.eye.w*1.78+clouds*2.93);
    let dapple=smoothstep(.43,.81,clouds+.18*grit);
    let spots=smoothstep(.54+.083*wave,.69+.081*wave,flecks+.22*grit);
    let edge=1.-smoothstep(.054,.172,abs(flecks+.21*clouds-.726));
    let grain=smoothstep(.535,.74,rough+.09*warp);
    body*=.85+.31*clouds+.27*grit*fine;
    if max(max(base.r,base.g),base.b)>.019 {
       body=mix(body,vec3<f32>(.136,.019,.052),.56*spots*near);
       body+=vec3<f32>(.063,.044,.016)*edge*(.67+.33*dapple);
       body+=vec3<f32>(.051,.105,.128)*grain*wave*fine;
    }
    bump+=.0022*fine*grain+.0018*spots;
    let cell=1.-smoothstep(.019,.124,abs(flecks+.21*clouds-.714));
    let chromatophore=smoothstep(.31,.74,flecks+.17*grit)*fine;
    let foil=.5+.5*cos(vec3<f32>(.15,2.6,4.3)+3.1*clouds+5.*wave);
    let pale=smoothstep(.13,.39,base.r+base.g);
    let disk=select(.0,pale,mat==76.);
    body+=foil*chromatophore*cell*(.095+.133*disk);
    body*=1.-.17*chromatophore*(1.-cell);
    bump+=.00121*fine*cell+.0019*disk*fine*grain;
 }else if mat==77. {
    let trace=abs(clouds+.125*flecks+.091*grit-.561);
    let lace=1.-smoothstep(.009,.053,trace);
    let cells=smoothstep(.21,.68,flecks-.3*warp);
    let pin=smoothstep(.633,.76,rough+.12*warp);
    let honey=mix(vec3<f32>(.571,.337,.114),vec3<f32>(.943,.82,.49),flecks);
    body*=.47+.78*cells+.35*grit*fine;
    body=mix(body,honey,.37*lace+.22*pin*fine);
    bump+=.00114*lace+.00078*fine*pin;
    let rosette=1.-smoothstep(.018,.071,abs(clouds+.23*flecks-.71));
    let neck=smoothstep(.17,.39,q.y);
    body*=1.-.44*rosette*near*neck;
    body+=vec3<f32>(.083,.075,.022)*smoothstep(.58,.71,clouds)*neck*fine;
    bump-=.00107*rosette*fine;
 }else if mat==78. {
    let rings=.5+.5*sin((q.y-.13*q.z)*87.+.88*warp);
    let reef=pow(rings,5.);
    let spots=smoothstep(.571,.721,flecks+.18*grit);
    body*=.87+.29*clouds+.22*grit*fine;
    body=mix(body,vec3<f32>(.94,.773,.328),.14*reef+.31*spots);
    bump+=.0014*reef+.0013*spots*fine;
    let plate=pow(.5+.5*cos(atan2(q.z+.06,q.x+.0001)*9.+.64*warp),5.);
    let tubercle=plate*reef*fine;
    body=mix(body,vec3<f32>(1.,.79,.43),.41*tubercle+.18*plate*fine);
    bump+=.00241*tubercle+.00147*plate*fine;
 }else{
    body*=.82+.27*clouds+.28*grit*fine;
 }
 return vec4<f32>(mix(base,body,near),bump*near);
}
