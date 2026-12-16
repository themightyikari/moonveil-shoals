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
