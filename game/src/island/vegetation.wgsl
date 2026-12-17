// Each frond carries a local ribbon coordinate, a colony phase and an
// elastic displacement budget. At a branch junction both pieces ride
// exactly the same current. Roots remain fixed in their bed triangles.
fn algae_sway(v:Model,p:vec3<f32>)->vec3<f32>{
 let age=v.motion.w;
 let phi=v.motion.z*6.28318+dot(p,vec3<f32>(1.334,-2.7,1.49));
 let roll=sin(g.eye.w*1.32+phi);
 let wobble=vec3<f32>(cos(phi*.4+g.eye.w*.91),.48*roll,roll);
 let drag=reef_current(p)*.83+.21*wobble;
 return p+limited_bend(drag,1.)*age;
}
fn algae_surface(v:Model,p:vec3<f32>)->Surface{
 let q=algae_sway(v,p);
 let n=normalize(v.normal+(q-p)*.58);
 return Surface(g.vp*vec4<f32>(q,1.),q-g.eye.xyz,n,v.color,v.data,0.,v.motion.xyz);
}
fn algae_pigment(i:Surface,base:vec3<f32>,foot:f32)->vec3<f32>{
 let u=i.rest.x;
 let t=i.rest.y;
 let phase=i.rest.z;
 let a=abs(u);
 let species=round(i.info.x);
 let strands=1.-smoothstep(.004,.026,foot);
 let tele=1.-smoothstep(.023,.11,foot);
 let tip=smoothstep(.88,1.,t);
 let line=1.-smoothstep(.017,.083+.34*foot,a);
 let v=vec2<f32>(u,t);
 let bloom=noise(v*vec2<f32>(3.4,4.7)+phase*14.7);
 let cell=noise(v*vec2<f32>(22.,42.)+bloom*1.7+phase*30.);
 let pore=noise(v*vec2<f32>(49.,109.)+cell*1.3+phase*99.);
 let bands=cos(u*29.+t*2.11+3.2*bloom);
 if species==27. {
    let vesicle=.89+.42*(bloom-.5)+.14*(cell-.5)*strands+.18*t+.27*tip;
    return base*vesicle;
 }
 let pin=pow(max(.0,cos(t*53.7-a*8.1-.58*bloom+phase*2.04)),6.);
 let edge=smoothstep(.80,.998,a);
 var ribs=.44*line+.36*pin+.12*bands;
 if species==25.{
    let margin=smoothstep(.65,.96,a);
    ribs+=margin*(.44+.17*cos(t*21.+phase*7.))+.29*tip-.17*abs(sin(t*18.+u*6.+bloom*3.));
 }
 if species==28.{
    let pleat=cos(t*32.+a*a*3.39+phase*1.14);
    ribs=.18*pleat+.14*bands+.17*line;
 }else if species==29.{
    ribs=.31*line+.11*cos(16.*u+.77*bloom)+.09*bands;
 }
 let dots=smoothstep(.66,.89,.7*cell+.3*pore);
 let relief=1.+.49*(bloom-.5)*tele+strands*(.44*(cell-.5)+.28*(pore-.5)-.36*dots)+ribs*tele;
 let blade=base*max(.23,relief);
 let lime=vec3<f32>(.69,.71,.39)*.21;
 return blade+(.46*base+lime)*(.48*edge+.21*tip+.13*line*tele);
}
fn algae_light(i:Surface,base:vec3<f32>,lit:vec3<f32>,n:vec3<f32>,v:vec3<f32>)->vec3<f32>{
 let thin=1.-clamp(abs(dot(n,v)),0.,1.);
 let uv=i.rest.xy;
 let rim=smoothstep(.81,1.,abs(uv.x));
 let lip=max(smoothstep(.82,1.,uv.y),.54*rim);
 let sun=clamp(-dot(v,g.sun.xyz),0.,1.);
 let glow=.035+.22*g.biomes.x+.32*g.depths.y+.19*g.biomes.w;
 let phase=.84+.16*sin(uv.y*5.4+3.4*i.rest.z-g.eye.w*.87);
 if round(i.info.x)==27.{
    let catchLight=pow(clamp(dot(n,normalize(v+vec3<f32>(.18,.63,.39))),0.,1.),57.);
    let sheen=(.071+.36*thin*thin)*base+vec3<f32>(.091,.113,.103)*catchLight;
    return lit+base*(.12+glow*(.13+.36*lip))+sheen;
 }
 let transmission=(.14+.55*sun)*(.54+.46*thin)*g.sun.w;
 let color=base*(.18+transmission+glow*phase*(lip+.22))*i.info.y;
 return lit+color+thin*thin*(.18*base+vec3<f32>(.018,.032,.03));
}

// A negative alpha signals the cutout test. Keep signed relief in a
// separate range so dark grooves never punch holes in the foliage.
fn living_leaf(ink:vec3<f32>,relief:f32)->vec4<f32>{
    return vec4<f32>(max(ink,vec3<f32>(0.)),max(0.,relief+.00031));
}

// These blades are curved in the model. Use the coordinates *before* wind
// movement to give each blade its own margin, ribs and weathering.
fn blade_material(uv:vec3<f32>,ink:vec3<f32>,px:f32)->vec4<f32>{
    let ivy=round(uv.z)==15.;
    let id=round(fract(uv.z)*96.);
    let variegation=grit(vec2<f32>(id,16.));
    let t=clamp(uv.y,0.,1.);
    let x=uv.x;
    let a=abs(x);
    let side=select(1.,0.,x<0.);
    let detail=1.-smoothstep(.018,.114,px);
    let fine=1.-smoothstep(.004,.043,px);
    let field=uv.xy*vec2<f32>(.58,1.);
    let tilt=grit(vec2<f32>(id,side+6.));
    let curl=.09*tilt*sin(t*10.+3.7*side);
    let weather=noise(field*5.6+id*.73);
    let grain=noise(field*39.+weather+.29*id);
    let bladeWidth=select(.818-.136*t,.66+.14*t,ivy);
    let ribs=t*(8.+3.*variegation)-a*(.79+.71*t)+curl+.34*side;
    let nub=.5+.5*cos(6.283185*ribs);
    let notch=.086*nub+.031*sin(t*153.+id)*detail+.036*(grain-.5)*detail;
    let lobes=.176*cos(11.83*t-.75+tilt*.39);
    let boundary=bladeWidth+select(.1+notch,lobes+.39*notch,ivy);
    let margin=a/max(.12,boundary);
    if margin>=1. {return vec4<f32>(0.,0.,0.,-1.);}
    let rib=smoothstep(.91,.999,nub)*detail;
    let main=1.-smoothstep(.006,.066-.037*t+.26*px,a);
    let offshoot=abs(fract(12.*a+.85*ribs+.32*grain)-.5);
    let net=(1.-smoothstep(0.,.115,offshoot))*fine;
    let rim=smoothstep(.896,.993,margin);
    let stain=smoothstep(.65,.83,weather+.27*(grain-.5)+.076*margin);
    let fan=1.-smoothstep(.0,.034+.19*px,abs(a-1.57*t));
    let veins=main+.53*rib+.136*net+select(0.,.81*fan,ivy);
    let gold=vec3<f32>(.141,.129,.025);
    let flush=vec3<f32>(.034,.086,.019);
    let tissue=mix(flush,gold,variegation);
    let fold=.19*sin(3.14*x+curl)+.073*nub+.23*t;
    var color=ink*(.81+fold+.41*(weather-.5)+.27*(grain-.5)*fine);
    color=mix(color,color*vec3<f32>(1.26,.72,.55)+gold*.16,stain*.91);
    color+=(tissue+ink*.22)*(.59*veins+.39*rim)*(.4+.6*detail);
    return living_leaf(color,.0008*main+.00042*veins+.00029*nub+.00016*grain);
}

// A bowed cedar spray carries overlapping sprays on both sides. Needles
// in successive rows angle towards the tip, lifting on the newest wood.
fn cedar_material(uv:vec3<f32>,ink:vec3<f32>,px:f32)->vec4<f32>{
    let x=uv.x;
    let t=clamp(uv.y,0.,1.);
    let a=abs(x);
    let id=round(fract(uv.z)*96.);
    let left=select(0.,1.,x<0.);
    let salt=grit(vec2<f32>(id,2.+left));
    let fall=1.-smoothstep(.035,.138,px);
    let f=t*(1.-t)*4.;
    let shift=1.32*a*sqrt(max(.0,f))*(.64+.82*t);
    let rib=t*(8.1+salt*3.)-shift-.54*a*a+.45*left+.084*sin(8.*t+id);
    let row=floor(rib);
    let age=grit(vec2<f32>(row+10.+left,id));
    let throat=fract(rib)-.5;
    let reach=.49+.48*age;
    let u=a/reach;
    let whisker=cos(6.283185*(u*13.7-abs(throat)*2.35+age));
    let teeth=.156*whisker*fall+.087*(1.-fall);
    let width=(.347+teeth)*(.91+.12*age)*max(.0,1.02-u*u*u);
    let mid=.061-.045*t;
    if a>mid && (u>1. || abs(throat)>width || t<.065) {
        return vec4<f32>(0.,0.,0.,-1.);
    }
    let fold=1.-smoothstep(.01,.086,abs(throat));
    let twig=1.-smoothstep(.14*mid,mid,a);
    let bright=smoothstep(.38,1.,u)*(.53+.47*age);
    let edge=vec3<f32>(.051,.081,.009)*bright*(.26+.74*t);
    let color=ink*(.69+age*.33+.42*throat+.27*fold+.122*whisker*fall)+edge;
    let wood=mix(ink,vec3<f32>(.117,.071,.029),.71-.48*t);
    return living_leaf(mix(color,wood,.87*twig),.00041*fold+.00063*twig+.00013*fall*whisker);
}

// Colour and alpha come from the same mip. Gradients are computed before
// branching in fs_land, so a shoot may share a quad with sky or another
// species without flickering between texture levels at its edge.
fn cluster_cutout(texel:vec4<f32>, tint:vec3<f32>, px:f32, age:f32)->vec4<f32>{
    let fade=smoothstep(.012,.085,px);
    if texel.a < .34-.15*fade {return vec4<f32>(0.,0.,0.,-1.);}
    let sampleColor=texel.rgb*texel.rgb;
    let vein=dot(sampleColor,vec3<f32>(.28,.62,.10));
    let grain=clamp(.40+3.6*vein,.45,1.92);
    let reflectance=tint*grain;
    // Preserve the stand colour in the shaded inner crown. Bright new tips
    // pick up the natural lighter green of each scanned blade.
    let maturity=.76+.41*age;
    let wax=sampleColor*(.43+1.1*sqrt(max(.0,tint.g)))*maturity;
    return living_leaf(mix(reflectance,wax,.43),.0027*vein*(1.-fade));
}

// Whole shoots rendered from the study pine's needle geometry. The
// three images use the same attachment point, a little above the bottom
// of the texture. The upright juvenile shoots alternate with the lower
// sweeping boughs. The rest of the cedars carry shorter scale leaves.
fn study_sprig(st:vec2<f32>,id:f32,ink:vec3<f32>,px:f32,x:vec2<f32>,y:vec2<f32>)->vec4<f32>{
    let reverse=select(-1.,1.,id>21.);
    let uvScale=vec2<f32>(.499*reverse,-.934);
    let uv=vec2<f32>(.50,.956)+st*uvScale;
    let sampleID=40+(i32(id)%3);
    let sprig=textureSampleGrad(strataMaps,strataWrap,uv,sampleID,x*uvScale,y*uvScale);
    let tip=smoothstep(.53,.941,st.y);
    let tint=ink*mix(vec3<f32>(.78,.88,.94),vec3<f32>(1.21,1.13,.84),tip);
    return cluster_cutout(sprig,tint,px,st.y);
}

fn scanned_leaf(st:vec2<f32>,id:f32,ivy:bool,ink:vec3<f32>,px:f32,x:vec2<f32>,y:vec2<f32>)->vec4<f32>{
    // Three by three scans. Ivy was photographed sideways, with the
    // attachment on the left. Leave a border at each edge of the cell.
    let index=i32(id)%9;
    let origin=vec2<f32>(f32(index%3),f32(index/3));
    let flip=select(-1.,1.,fract(id*.5)>.25);
    let leafScale=vec2<f32>(flip*.421,-.951);
    let ivyScale=vec2<f32>(.875,flip*.48);
    let cell=select(vec2<f32>(.5,.966)+st*leafScale,vec2<f32>(.073,.5)+st.yx*ivyScale,ivy);
    let dx=select(x*leafScale,x.yx*ivyScale,ivy)/3.;
    let dy=select(y*leafScale,y.yx*ivyScale,ivy)/3.;
    let s=textureSampleGrad(strataMaps,strataWrap,(cell+origin)/3.,select(46,47,ivy),dx,dy);
    let rib=1.-smoothstep(.009,.058+.19*px,abs(st.x));
    let stalk=st.y<.23 && abs(st.x)<.029;
    if stalk && s.a<.36 {return living_leaf(ink*.8,.0009);}
    let shine=vec3<f32>(.027,.023,.003)*rib*(1.-st.y);
    return cluster_cutout(s,ink+shine,px,st.y);
}

// The bottom strip of grass_medium_01 contains five folded tufts. Using
// the individual UV rectangles avoids sampling the loose stalks above.
fn bank_grass(st:vec2<f32>,id:f32,ink:vec3<f32>,px:f32,x:vec2<f32>,y:vec2<f32>)->vec4<f32>{
    var rect=vec4<f32>(.342,.874,.132,.120);
    if id<15. {rect=vec4<f32>(.111,.976,.089,.105);}
    if id<12. {rect=vec4<f32>(.379,.986,.124,.096);}
    if id<8. {rect=vec4<f32>(.71,.851,.106,.091);}
    if id<5. {rect=vec4<f32>(.682,.993,.106,.112);}
    let w=vec2<f32>(rect.z*select(1.,-1.,fract(id*.5)>.25),-rect.w);
    let tuft=textureSampleGrad(strataMaps,strataWrap,rect.xy+st*w,43,x*w,y*w);
    if tuft.a < .38-.17*smoothstep(.021,.094,px) {return vec4<f32>(0.,0.,0.,-1.);}
    let fiber=dot(tuft.rgb,vec3<f32>(.32,.55,.13));
    let thread=ink*(.56+fiber*1.19);
    let flax=smoothstep(.38,.64,fiber)*st.y;
    return living_leaf(thread+vec3<f32>(.123,.085,.026)*flax,.00054*fiber);
}

// A shoot has a curved three-dimensional midrib and two cambered margins.
// Work in its moving coordinates. Each side grows a different sequence of
// leaflets. A hidden surface has a negative height in the last channel.
fn shoot_material(uv:vec3<f32>,pigment:vec3<f32>,px:f32,texX:vec2<f32>,texY:vec2<f32>)->vec4<f32>{
    let style=round(uv.z);
    let id=round(fract(uv.z)*96.);
    let t=clamp(uv.y,0.,1.);
    let x=uv.x;
    let a=abs(x);
    let fine=1.-smoothstep(.008,.071,px);
    let hidden=vec4<f32>(0.,0.,0.,-1.);
    if style==11. || (style==16. && id>8.) {
        return study_sprig(uv.xy,id,pigment,px,texX,texY);
    }
    if (style==14. || style==15.) && id>4. {
        return scanned_leaf(uv.xy,id,style==15.,pigment,px,texX,texY);
    }
    if style==7. && id<18. {return bank_grass(uv.xy,id,pigment,px,texX,texY);}
    if style==16. {return cedar_material(uv,pigment,px);}
    if style==14. || style==15. {return blade_material(uv,pigment,px);}
    if style<8.5 {
        // The culms bend together in a gust but each has its own height,
        // thickness, growth angle, seed head and folded highlight.
        let count=8.+floor(id*.125);
        let seed=grit(vec2<f32>(id,35.));
        let strip=(x*.5+.5)*count;
        let bend=t*(1.76*seed-.88)+.33*t*t*sin(strip*1.7+id);
        let slot=strip+bend;
        let row=floor(slot);
        let local=grit(vec2<f32>(row,id));
        let spike=style>7.5 && local>.73;
        let height=(.51+.46*local)*(1.-a*a*.17);
        let tip=t/height;
        let u=fract(slot)-.5+(.41-local)*(.39+.39*t);
        let across=abs(u);
        let w=(.102+.107*grit(vec2<f32>(id+5.,row))+.041*(1.-fine))*(1.-.95*tip*tip);
        let bulb=smoothstep(.65,.76,tip)*(1.-smoothstep(.89,1.,tip));
        let width=select(w,.41*w+.122*bulb,spike);
        if tip>=1. || across>width || a>.98 {return hidden;}
        let rib=1.-smoothstep(.004,.048,across);
        let crease=1.+.94*u+.54*(local-.48)+.17*rib*fine;
        let tone=mix(vec3<f32>(.77,.76,.84),vec3<f32>(1.22,1.13,.86),seed);
        var grass=pigment*tone*crease;
        if spike {
            let kernel=.84+.16*sin(210.*tip-9.8*across);
            grass=mix(grass,vec3<f32>(.55,.38,.14)*kernel,.76*bulb);
        }
        return vec4<f32>(grass,.00038*rib*fine);
    }
    let fern=style==9.;
    let palm=style==12.;
    let thorn=style==13.;
    let left=select(0.,1.,x<0.);
    let salt=grit(vec2<f32>(id,26.+left));
    var pairs=4.+2.*salt;
    if fern {pairs=12.+7.*salt+4.*f32(i32(id)%3);}
    if palm {pairs=19.+6.*salt+5.*f32(i32(id)%3);}
    if thorn {pairs=8.+3.*salt;}
    let f=t*(1.-t)*4.;
    let stepL=select(.73,1.64,palm)+.42*salt;
    let sweep=stepL*a*sqrt(max(.0,f))*(.57+.72*t);
    let curl=sin(9.*t+salt*5.)*.17+sin(19.*t+id)*.085;
    let comb=t*pairs-sweep-.17*a*a+.21*left+curl*(.43+a);
    let which=floor(comb);
    let local=grit(vec2<f32>(which+83.*left,id));
    let dent=grit(vec2<f32>(which+11.,id+left));
    let len=.59+.39*dent;
    let progress=clamp(a/len,0.,1.);
    let offset=fract(comb)-.5+(.5-dent)*.68*(progress-.61);
    let vein=abs(offset);
    let oval=sqrt(max(.0,4.*progress*(1.-progress)));
    let needle=palm;
    var shape=mix(.44*oval,.38*(1.-progress*progress),select(0.,1.,needle));
    if fern {
        let pinna=cos(83.*progress-17.*vein+4.*local);
        let notch=select(.044,.098,id>23.);
        shape=.321*oval*(1.11-.43*progress)+notch*pinna*fine;
    }
    if palm {
        // Wind tears only the outer portion of the pleat. Older fronds
        // split into a pair of fluttering tips, still joined at their base.
        let split=smoothstep(.41,.78,progress)*smoothstep(.51,.86,local)*fine;
        if vein<split*.068 && a>.14 {return hidden;}
        shape*=1.11-.22*split+.073*fine*sin(83.*progress+12.*dent);
    }
    if thorn {shape=.445*oval;}
    // Widen the silhouettes as a leaflet crosses the pixel threshold.
    // Distant foliage reads as small overlapping pads instead of static.
    let pad=select(.0,.061*(1.-fine),palm||fern);
    let taper=shape*(.76+.32*local+.19*(1.-fine))+pad;
    let stalk=.043-.031*t;
    let limit=select(.032,.065,needle);
    if a>stalk && (vein>taper || a>=len || t<limit) {return hidden;}
    let stem=1.-smoothstep(stalk*.24,stalk,a);
    let fold=(1.-smoothstep(.005,.037,vein))*fine;
    let outline=smoothstep(.73,1.,vein/max(.01,taper));
    let veinlets=cos(69.*(progress-.47*vein)+.85*local)*fine;
    let translucent=vec3<f32>(.32,.38,.081);
    let facing=.94+offset*.83+fold*.42+.13*veinlets;
    var leaf=pigment*(.68+.54*local+.21*progress+.061*left)*facing;
    let pigmentAge=clamp(.57*local+.36*t+.24*salt-.14,0.,1.);
    leaf*=mix(vec3<f32>(.79,.79,1.11),vec3<f32>(1.24,1.01,.64),pigmentAge);
    leaf+=translucent*(.07*outline+.075*fold)*fine;
    leaf=mix(leaf,pigment*.87+translucent*.16,stem);
    let patina=noise(vec2<f32>(x*7.+t*3.,19.*t)+id+local);
    let spot=smoothstep(.68,.9,patina+.083*outline);
    let surface=mix(vec3<f32>(1.03,.96,.87),vec3<f32>(.88,.93,1.),salt);
    leaf*=surface*(1.+.31*(patina-.5)*fine-.22*spot*fine);
    if style==10. && fine>.005 && a>stalk {
        // Project the leaf scans onto individual laurel leaflets. Work
        // in the leaflet's frame so a curled blade retains its veins.
        let cell=i32(floor(local*8.99));
        let origin=vec2<f32>(f32(cell%3),f32(cell/3));
        let width=max(.14,taper);
        let coord=vec2<f32>(.5+.314*offset/width,.924-.821*progress);
        let multiplier=.314/width;
        let sense=select(1.,-1.,x<0.);
        let dx=vec2<f32>(multiplier*(texX.y*pairs-texX.x*sense*stepL),-.821*texX.x/len);
        let dy=vec2<f32>(multiplier*(texY.y*pairs-texY.x*sense*stepL),-.821*texY.x/len);
        let mapped=textureSampleGrad(strataMaps,strataWrap,(origin+coord)/3.,46,dx/3.,dy/3.);
        let strength=smoothstep(.11,.96,mapped.a)*fine;
        let lightness=dot(mapped.rgb,vec3<f32>(.26,.65,.09));
        leaf*=1.+strength*clamp(1.84*(lightness-.463),-.31,.47);
        leaf=mix(leaf,leaf*vec3<f32>(1.18,.93,.81),.67*strength*smoothstep(.78,1.09,mapped.r/max(.05,mapped.g)));
    }
    if palm {
        let dry=smoothstep(.67,.98,progress+(.21*local-.15))*(.22+.62*dent);
        let fiber=(.5+.5*cos(76.*offset+5.9*progress+local))*fine;
        leaf=mix(leaf,leaf*vec3<f32>(1.27,.77,.61)+vec3<f32>(.087,.024,.003),dry);
        leaf*=1.+.18*fiber;
    } else if fern || !thorn {
        let blade=cos(6.283185*(5.7*progress-2.27*vein+.27*local));
        let veins=smoothstep(.86,.998,blade)*fine*(1.-outline);
        let freckles=grit(floor(vec2<f32>(progress,vein)*vec2<f32>(46.,41.))+id);
        let spore=smoothstep(.94,.998,freckles)*fine*smoothstep(.39,.82,local);
        leaf=leaf*(1.+.14*veins-.32*spore)+vec3<f32>(.016,.023,.001)*veins;
        if fern {
           // Paired rows of rusty sori follow the leaflet veins.
           let rows=abs(fract(progress*8.+.21*local)-.5);
           let bead=length(vec2<f32>(rows,6.*(vein-.124)));
           let dust=(1.-smoothstep(.085,.211,bead))*smoothstep(.57,.82,dent)*fine;
           leaf=mix(leaf,vec3<f32>(.25,.092,.019),dust*.79);
        }
    }
    return living_leaf(leaf,.00033*fold+.00015*veinlets+.001*stem);
}

// Pine and palm have separate physical scales. Orient the bark fibres
// up the trunk and keep their local albedo variation in the lichen.
fn tree_coat(p:vec3<f32>,w:vec3<f32>,dx:vec3<f32>,dy:vec3<f32>,base:vec3<f32>,palm:bool)->Coat{
    let rate=select(vec3<f32>(.86,.58,.86),vec3<f32>(1.41,.92,1.41),palm);
    let outer=sampleCliff(select(22,11,palm),p*rate,w,dx*rate,dy*rate);
    let shade=dot(outer.pigment,vec3<f32>(.26,.61,.13));
    let tint=select(vec3<f32>(1.07,.96,.93),vec3<f32>(1.19,1.12,.92),palm);
    let aged=base*clamp(.47+4.*shade,.47,1.89);
    let moss=smoothstep(.01,.052,base.g-base.r);
    return Coat(mix(aged,outer.pigment*tint,.71-.48*moss),outer.slope*1.11);
}

// Bark plates have broad weathered faces and narrow cavities. Follow the
// dominant axis of the bole with two cross-cutting layers of fine fibre.
fn bark_plates(p:vec3<f32>,base:vec3<f32>,n:vec3<f32>,foot:f32)->vec4<f32>{
    let detail=1.-smoothstep(.011,.082,foot);
    let pores=1.-smoothstep(.003,.023,foot);
    let cleft=stone_noise(p*vec3<f32>(3.2,.58,3.2));
    let root=stone_noise(p*vec3<f32>(5.1,1.15,5.1)+cleft*1.33);
    let twist=p+vec3<f32>(.048,.014,-.067)*(1.4*cleft+.47*root);
    let grain=stone_noise(twist*vec3<f32>(12.,1.86,12.)+root*.32);
    let wool=stone_noise(twist*vec3<f32>(52.,9.,52.)+grain*.91);
    let chip=stone_noise(twist*vec3<f32>(84.,53.,84.)+wool*.79);
    let cut=grain+.19*(wool-.5)*detail+.093*(chip-.5)*pores;
    let slice=smoothstep(.58,.73,cut);
    let lip=smoothstep(.49,.59,cut)-slice;
    let seam=abs(wool-.59);
    let split=(1.-smoothstep(.005,.064,seam))*(.24+slice*.93)*detail;
    let ash=smoothstep(.48,.74,cleft*.53+grain*.3+wool*.17);
    let pit=smoothstep(.56,.85,chip)*pores;
    var timber=base*max(.16,.75+root*.58-.48*slice+(.25*lip-.36*split+.6*(wool-.5))*detail
                 +(.37*(chip-.5)-.23*pit)*pores);
    timber=mix(timber,timber*vec3<f32>(.67,.83,.91)+vec3<f32>(.042,.035,.028)*wool,.7*ash);
    let damp=stone_noise(p*1.26+root*.35);
    let flock=stone_noise(p*27.9+wool);
    let moss=smoothstep(.54,.69,damp*.38+root*.27+flock*.18+chip*.17+n.y*.092);
    let mat=vec3<f32>(.066,.124,.021)*(.36+flock*.96+.71*chip);
    let lichenMask=stone_noise(p*7.4+cleft);
    let spore=smoothstep(.62,.74,lichenMask*.58+chip*.21+flock*.21)*detail;
    timber=mix(timber,mat,moss*.94);
    timber=mix(timber,vec3<f32>(.22,.25,.148)*(.67+.68*chip),spore*.69);
    let relief=.029*root+.017*cleft+.012*grain-.016*slice
              +(.003*lip-.0034*split+.003*wool)*detail
              +.004*moss+.002*spore+.0023*chip*pores;
    return vec4<f32>(max(timber,vec3<f32>(.003)),relief);
}
