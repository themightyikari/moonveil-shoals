// Shoals-only armatures. part carries the species, flex the moving joint.
// This runs for both current and previous frames. Don't read the wall clock.
fn visitor_pitch(p:vec3<f32>,a:f32)->vec3<f32>{
    let c=cos(a);let s=sin(a);
    return vec3<f32>(c*p.x-s*p.y,s*p.x+c*p.y,p.z);
}
fn visitor_pose(p0:vec3<f32>,n0:vec3<f32>,part:f32,j:f32,sw:vec4<f32>,bite:f32)->Deformed{
    let k=round(part-16.);
    var p=p0;
    var n=n0;
    let hand=select(-1.,1.,p0.z>0.);
    let ph=sw.x;
    let steer=sw.z;
    let timing=sw.w;
    let reach=abs(p0.z);
    // Work is the smoothed speed of this animal. Tuck the hind feet to
    // recover, trail the flippers while coasting, then resume a power stroke.
    let active_stroke=smoothstep(.22,.84,sw.y);
    // Humerus rotates before the wrist. The downstroke is quicker and more
    // extended than recovery. Fold the blade toward the body while gliding.
    if j==1. || j==2. {
        var pivot=vec3<f32>(.14,-.035,.07*hand);
        var yaw=0.;var roll=0.;var pitch=0.;
        if k>=5. {
            if j==1. {
                pivot=vec3<f32>(.19,-.04,.112*hand);
                let distal=smoothstep(.165,.59,reach);
                let cycle=ph-.74*distal+.26*hand*steer;
                let wave=cycle+.22*sin(cycle);
                let power=.32+.71*active_stroke+.082*cos(.56*timing);
                yaw=hand*(-.19+.11*active_stroke+.40*power*cos(wave)-.12*distal+.12*hand*steer);
                roll=hand*(power*.74*sin(wave)-.12+.14*distal*cos(wave)+.13*hand*steer);
                pitch=-.06+.29*distal*cos(wave-.46);
            }else{
                pivot=vec3<f32>(-.246,-.04,.11*hand);
                yaw=.17*hand*cos(ph-1.32)+steer*.46;
                roll=.20*hand*sin(ph-1.02)+steer*.67;
            }
        }else if k<2. {
            if j==1.{
                if k==0. {
                    pivot=vec3<f32>(.196,-.034,.059*hand);
                    yaw=.18*hand*sin(ph+.5);
                    pitch=.18*cos(ph+.8*hand);
                }else{
                    roll=hand*.38*sin(ph+.34*hand);
                    yaw=hand*.28*cos(ph-.51)+steer*.57;
                }
            }else{
                pivot=vec3<f32>(select(-.316,-.221,k==0.),-.004,.021*hand);
                let kick=ph+.54*hand-smoothstep(.28,.5,-p0.x)*.56;
                let effort=.46+.55*active_stroke;
                roll=hand*effort*.56*cos(kick);
                pitch=effort*select(.17,.39,k==0.)*sin(kick);
                yaw=hand*(.16+.17*cos(kick));
            }
        }else{
            if k==2.{pivot=vec3<f32>(.004,-.02,.032*hand);}
            if k==3.{pivot=vec3<f32>(.043,-.006,.172*hand);}
            let scull=select(.135,.43,k==3.);
            roll=hand*scull*sin(ph-reach*4.2)+steer*.43;
            yaw=hand*scull*.68*cos(ph-reach*2.64);
        }
        p=pivot+rot_x(rot_y(visitor_pitch(p-pivot,pitch),yaw),roll);
        n=rot_x(rot_y(visitor_pitch(n,pitch),yaw),roll);
    }else if j==3.{
        var pivot=vec3<f32>(.052,0.,0.);
        var gape=-.39*bite;
        if k==3.{pivot=vec3<f32>(.106,-.068,0.);gape=-bite*.75;}
        if k==4.{pivot=vec3<f32>(.165,-.055,0.);gape=-bite*.43;}
        if k>=5.{pivot=vec3<f32>(.408,.015,0.);gape=-bite*.8;}
        p=pivot+visitor_pitch(p-pivot,gape);
        n=visitor_pitch(n,gape);
    }else if j==4.{
        let pivot=vec3<f32>(.142,.196,0.);
        let angle=sin(timing*.56)*.18+.084*cos(timing*1.82)-bite*.18;
        let trim=sin(timing*.79+.8)*.145+.048*sin(timing*2.6);
        p=pivot+rot_x(visitor_pitch(p-pivot,trim),angle);
        n=rot_x(visitor_pitch(n,trim),angle);
    }else if j==5.{
        p.z+=.02*smoothstep(.15,.28,-p0.y)*sin(ph+p0.x*24.+14.*p0.y);
    }

    // Whales and otters undulate vertically. Harbor seals drive the hind
    // flippers from a lateral hip stroke. The turtle's shell remains rigid.
    if k<5.{
        let vertical=k==0. || k==4.;
        let start=select(.078,.18,k==3.);
        let span=.5+start;
        let h=clamp((start-p0.x)/span,0.,1.08);
        var strength=.10;
        if k==3.{strength=.061;}
        if k==4.{strength=.118;}
        let amp=strength*clamp(.71+.54*sw.y,.6,1.28);
        let freq=select(3.1,4.24,k==2.);
        let a=freq*h-ph;
        let wave=amp*h*h*sin(a);
        let slope= -amp*h*(2.*sin(a)+h*freq*cos(a))/span;
        let inv=inverseSqrt(1.+slope*slope);
        if vertical{
            p=vec3<f32>(p.x-p.y*slope*inv,wave+p.y*inv,p.z);
            n=vec3<f32>(n.x-n.y*slope,n.x*slope+n.y,n.z/inv)*inv;
        }else{
            p=vec3<f32>(p.x-p.z*slope*inv,p.y,wave+p.z*inv);
            n=vec3<f32>(n.x-n.z*slope,n.y/inv,n.x*slope+n.z)*inv;
        }
        let arc=turn_arc(steer,.147-p0.x);
        p.x+=arc.x;p.z+=arc.y;
    }
    var bank=.06*cos(ph)+.37*steer;
    if k==0.{
        let rest=1.-active_stroke;
        bank+=.17*sin(.38*timing)+.082*sin(ph)+rest*rest*(.93+.24*sin(.19*timing));
    }
    if k==4.{bank*=.45;}
    if k>=5.{bank=.057*sin(ph-.8)+.51*steer;}
    return Deformed(rot_x(p,bank),normalize(rot_x(n,bank)));
}

// Triplanar, unbent rest coordinates carry speckling, scars and scutes
// through turns. The noise lookup has an explicit LOD for divergent pixels.
fn visitor_skin(i:VOut,n0:vec3<f32>,v:vec3<f32>,l:vec3<f32>,px:f32,shell:ShellFinish)->vec4<f32>{
    let k=round(i.part-16.);
    let m=round(i.uv.x);
    let p=i.aux;
    let seed=i.identity.x;
    let q=vec2<f32>(p.x+.47*abs(p.z),p.y+.76*abs(p.z));
    let pores=hide_noise(q*vec2<f32>(5.3,7.9)+seed*.41,px*8.3);
    let tiny=hide_noise(q*vec2<f32>(11.3,14.7)+seed*.85,px*15.7);
    let a=hide_noise(q*1.54+seed,px*1.9);
    let b=hide_noise(q*.49+seed*.63,px*.67);
    let c=hide_noise(q*vec2<f32>(1.8,9.3)+seed*.65,px*9.65);
    var n=normalize(n0);
    if dot(n,v)<0.{n=-n;}
    let nv=clamp(dot(n,v),0.,1.);
    let glancing=pow(1.-nv,3.);
    var paint=vec3<f32>(.35,.33,.29);
    var gloss=.18;
    var sharp=49.;
    var emitted=vec3<f32>(0.);
    let freckles=smoothstep(.654,.815,b.g+.09*(a.b-.5));
    let detail=1.-smoothstep(.002,.013,px);
    let tiny_grain=1.-smoothstep(.00045,.0034,px);
    let ripple=detail*sin(257.*p.x+4.11*a.r+56.*p.y);
    if k==0.{
        let face=smoothstep(.269,.449,p.x+.055*(a.r-.5)+.044*(pores.b-.5));
        let bib=smoothstep(.16,.342,p.x)*(1.-smoothstep(-.069,.001,p.y));
        paint=mix(vec3<f32>(.084,.042,.023),vec3<f32>(.461,.30,.17),max(face,bib));
        if m==10.{paint=mix(paint,vec3<f32>(.61,.451,.287),face*(.28+.22*c.g));}
        if m==9.{paint=vec3<f32>(.068,.029,.016);}
        // The coat follows the spine, then flares around the cheek.
        let cheek=exp(-47.*(p.x-.35)*(p.x-.35));
        let pad=vec2<f32>(p.x,p.y+.57*abs(p.z)+.026*cheek+.006*b.g);
        let fur=hide_noise(pad*vec2<f32>(4.7,49.)+pores.gb*.029,px*39.);
        let hair=hide_noise(pad*vec2<f32>(9.2,95.)+fur.rg*.061,px*76.);
        let strands=smoothstep(.49,.72,hair.b+.15*(fur.g-.5));
        paint+=vec3<f32>(.108,.082,.046)*(face+.26)*strands*tiny_grain;
        paint*=1.+.57*detail*(hair.g-.5);
        paint*=.51+.77*fur.b+.28*(c.g-.5)+.18*tiny.r;
        let orbital=length((vec3<f32>(p.xy,abs(p.z))-vec3<f32>(.434,.08,.061))*vec3<f32>(.85,1.,1.));
        paint*=.61+.39*smoothstep(.016,.038,orbital);
        gloss=.085;sharp=33.;
    }else if k==1.{
        let shade=smoothstep(-.113,.09,p.y+.023*(a.g-.5));
        paint=mix(vec3<f32>(.67,.613,.477),vec3<f32>(.139,.144,.15),shade);
        let spots=.48*smoothstep(.56,.706,pores.b+.19*(b.r-.51))+.29*smoothstep(.61,.78,tiny.g)+.18*smoothstep(.53,.73,a.g);
        paint*=1.12-spots+.21*(c.g-.5);
        // Rosettes break into lighter islands on the flank. Small
        // individual clusters follow the curve of the shoulder and jaw.
        let shaft=vec2<f32>(p.x,p.y+.51*abs(p.z)-.05*cos(p.x*6.14));
        let spot=tessera(shaft*vec2<f32>(32.,39.)+seed+.3*(a.rg-.5));
        let width=.085+.19*spot.w;
        let d=length(spot.xy)+.09*(tiny.r-.51);
        let freckled=1.-smoothstep(width*.65,width+.087,d);
        let halo=1.-smoothstep(.0,.085,abs(d-width-.046));
        paint*=1.+detail*(halo*.133-freckled*(.43+.29*spot.w));
        paint+=vec3<f32>(.093,.117,.13)*freckled*detail*shade*(1.-spot.w);
        if m==9.{paint*=.46;}
        gloss=.22;
    }else if k==2.{
        let back=smoothstep(-.014,.034,p.y+.006*a.g);
        paint=mix(vec3<f32>(.72,.82,.86),vec3<f32>(.017,.059,.158),back);
        let azure=exp(-abs(p.y-.012+.018*p.x)*170.);
        paint+=vec3<f32>(.012,.13,.275)*azure;
        if m==8.||m==9.{paint=vec3<f32>(.028,.049,.14)+vec3<f32>(.026,.079,.134)*(.5+.5*ripple);}
        if m==17.{paint=vec3<f32>(.04,.15,.31);}
        if m==18.{paint=vec3<f32>(.024,.044,.065);}
        let iridescent=.5+.5*cos(vec3<f32>(1.1,.4,4.)+p.y*93.+p.x*4.6+a.r*1.7+nv*6.);
        let flank=exp(-2250.*(p.y-.012)*(p.y-.012));
        let hatch=.5+.5*sin((p.x-.19*p.y)*172.+a.r*.63);
        paint+=vec3<f32>(.021,.16,.27)*iridescent*flank*(.54+.62*nv);
        paint*=1.-.17*detail*back*flank*pow(hatch,3.);
        gloss=.56;sharp=81.;
        paint+=.26*water_radiance(reflect(-v,n));
    }else if k==3.{
        paint=mix(vec3<f32>(.059,.033,.116),vec3<f32>(.341,.135,.072),.62*freckles+.37*b.r);
        paint*=.39+.55*c.g+.74*pores.b+.18*tiny.g;
        let row=p.y-.066*sin(7.*p.x-.74);
        let lamps=exp(-116.*pow(abs(fract(p.x*13.)-.5),2.)-12500.*row*row);
        emitted+=vec3<f32>(.032,.76,.98)*lamps*smoothstep(.08,.15,abs(p.z));
        let wart=tessera(q*29.1+.18*pores.rb+seed);
        let gland=1.-smoothstep(.063,.246,length(wart.xy));
        let fold=1.-smoothstep(.013,.151,wart.z);
        paint*=1.+detail*(gland*.66-.49*fold);
        paint+=vec3<f32>(.08,.032,.001)*detail*gland*(.33+wart.w);
        emitted+=vec3<f32>(.018,.32,.37)*gland*smoothstep(.86,.999,wart.w)*detail;
        if m==8.||m==9.{paint*=1.+.28*ripple;}
    }else if k==4.{
        let crease=.5+.5*detail*sin(209.*p.x+2.3*sin(p.z*67.+1.7*b.b)+a.r*.86);
        paint=mix(vec3<f32>(.078,.112,.15),vec3<f32>(.346,.362,.379),smoothstep(.005,.09,-p.y));
        let fluting=.5+.5*detail*cos(304.*p.x+13.*c.g+5.*pores.r);
        paint*=.59+.21*crease+.21*c.b+.19*fluting+.35*tiny.b;
        let scratches=p.y+.55*p.x-.153+.013*(pores.r-.5);
        let rake=pow(.5+.5*sin(650.*scratches),16.)*exp(-1050.*scratches*scratches-480.*(p.x-.283)*(p.x-.283));
        paint+=vec3<f32>(.214,.18,.13)*rake*detail;
        // Puckered scars curve across the blunt forehead. The older
        // circular wounds retain a pale lip, and a darker centre.
        let pock=tessera(vec2<f32>(p.x,p.y+.36*abs(p.z))*29.+seed+.14*(pores.rg-.5));
        let size=.14+.092*pock.w;
        let d=length(pock.xy);
        let scar=(1.-smoothstep(.017,.079,abs(d-size)))*smoothstep(.7,.97,pock.w);
        let temple=smoothstep(.04,.35,p.x)*detail;
        paint+=vec3<f32>(.17,.155,.117)*scar*temple;
        paint*=1.-(1.-smoothstep(.06,.2,d))*.21*temple;
        let pale=pow(abs(.5+.5*sin(69.*p.x-45.*p.y+a.g*.66)),31.)*freckles;
        paint+=.18*pale;
        if m==8.||m==9.{paint*=.69;}
        gloss=.24;
    }else{
        paint=shell.paint;
        gloss=shell.gloss;
        sharp=select(57.,86.,m==15.);
    }
    if (m==1. || m==19.) && k<5. {
        paint=mix(vec3<f32>(.461,.393,.276),vec3<f32>(.78,.687,.52),a.r);
        if k<=1. && m==1. {
            // Ten follicles on each cheek, paired with the actual staggered
            // roots in the seal and otter rigs.
            let j=clamp(round((p.y-.034)*375.),0.,9.);
            let x=.463+.014*(j-2.*floor(j*.5));
            let d=length(vec2<f32>(p.x-x,(p.y-.034-j/375.)*1.28));
            let patchWeight=smoothstep(.022,.043,abs(p.z))*tiny_grain;
            let bulb=1.-smoothstep(.0007,.0028,d);
            let lip=1.-smoothstep(.0002,.0014,abs(d-.0031));
            paint*=1.+patchWeight*(.18*lip-.72*bulb+.27*(tiny.g-.5));
        }
    }
    if m==2.||m==7.{paint=vec3<f32>(.023,.015,.011);gloss=.14;}
    if m==3.{paint=select(vec3<f32>(.326,.183,.061),vec3<f32>(.064,.48,.34),k==3.);gloss=.56;}
    if m==4.{paint=vec3<f32>(.004,.008,.011);gloss=.7;sharp=97.;}
    if m==5.{paint=vec3<f32>(1.);emitted=vec3<f32>(.46,.66,.83);}
    if m==6.{paint=vec3<f32>(.689,.639,.571);}
    if m==12.{paint=vec3<f32>(.084,.015,.026);gloss=.24;}
    if m==13.{paint=vec3<f32>(.836,.77,.651);}
    if m==14.{
        let pulse=.77+.23*cos(g.eye.w*2.58+seed);
        let filaments=.5+.5*sin(305.*p.y+81.*abs(p.z)+2.*pores.g-1.7*g.eye.w);
        emitted=mix(vec3<f32>(.178,3.57,3.18),vec3<f32>(1.23,2.76,3.78),filaments*detail)*pulse;
    }
    if m==3. {
        let fleck=smoothstep(.27,.74,tiny.b+.33*pores.g);
        paint*=.76+.72*fleck;
        paint+=vec3<f32>(.128,.094,.031)*fleck*detail*glancing;
    }
    let sun=sun_light(i.wpos);
    let light=ambient_light(n,i.wpos)+vec3<f32>(.181,.188,.205)*(.77+.23*n.y)+sun*(.066+.91*max(0.,dot(n,l)));
    let wet=pow(max(0.,dot(n,normalize(l+v))),sharp)*gloss;
    let caustic=water_radiance(reflect(-v,n));
    var color=paint*light+wet*(sun+.27)+glancing*(.035+.51*gloss)*(.21+caustic);
    if m==3. || m==4. {
        let sky=water_radiance(reflect(-v,n));
        let cornea=pow(max(0.,dot(n,normalize(v+vec3<f32>(-.4,.74,.36)))),108.);
        color+=.15*sky+vec3<f32>(.58,.88,.92)*(.68*cornea+.12*glancing);
    }
    if k>=5. && (m==15. || m==16.) {
        let film=.5+.5*cos(vec3<f32>(1.,2.,4.5)+6.*nv+.86*a.r);
        color+=gloss*(.036+.19*glancing)*film*(.27+caustic);
    }
    if k==3.{
        let halo=exp(-14.*dot(p-vec3<f32>(.44,.317,0.),p-vec3<f32>(.44,.317,0.)));
        color+=vec3<f32>(.017,.436,.415)*halo*max(0.,.49+.44*n.y);
    }
    return vec4<f32>(apply_fog(color+emitted,i.wpos),i.lens);
}
