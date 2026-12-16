//! Study of SMK KAS2232, plaster cast after Michelangelo's David.
use super::*;
fn bell(x: f32, width: f32) -> f32 {
    (-(x / width).powi(2)).exp()
}

fn stone(p: Vec3, n: Vec3, ao: f32, age: f32) -> [f32; 3] {
    let grit = fbm3(p * 22., 3, 381) - 0.5;
    let cloud = fbm3(p * 3.1, 4, 171) - 0.5;
    let vein = bell(
        ((p.y * 3.3 + p.x * 2.48 + p.z * 1.12 + cloud * 1.72 + 0.096 * grit) * PI).sin(),
        0.099,
    );
    let pores = smoothstep(0.152, 0.33, grit) * age;
    let occlusion = (1. - ao * 0.86) * (1. - 0.27 * vein - 0.39 * pores);
    let limestone = mix3(
        hex(0xb9ab9b),
        hex(0xf4e1c3),
        0.36 + 0.28 * n.y + 0.45 * cloud,
    );
    let glaze = smoothstep(0.09, 0.32, cloud + 0.23 * grit - 0.15 * n.y + 0.054 * age);
    let moss = saturate(0.22 * age + 0.68 * smoothstep(0.74, -0.13, p.y) + 0.37 * ao);
    let verdigris = mix3(hex(0x606840), hex(0x237a69), 0.49 + 0.47 * grit);
    mul3(
        mix3(limestone, verdigris, (glaze + moss * 0.57) * moss),
        occlusion,
    )
}


pub(super) fn build(m:&mut Mb){
    let data=std::fs::read(std::env::var_os("STUDY_MESH").expect("Set STUDY_MESH")).expect("Missing SMK cast");
    let mut blocks=data.chunks_exact(4).map(|w|u32::from_le_bytes(w.try_into().unwrap()));
    let count=blocks.next().unwrap();
    let triangles=blocks.next().unwrap();
    let phi=std::env::var("STUDY_ANGLE").ok().and_then(|s|s.parse::<f32>().ok()).unwrap_or(0.63);
    let rot=Quat::from_rotation_z(0.05)*Quat::from_rotation_y(phi);
    let start=m.verts.len() as u32;
    for _ in 0..count{
        let mut f=||f32::from_bits(blocks.next().unwrap());
        let local=v(f(),f(),f());
        let n=rot*v(f(),f(),f()).try_normalize().unwrap_or(Vec3::Y);
        let cavity=f().clamp(0.,1.);
        let pos=rot*(local*0.01485)-Vec3::Y*0.183;
        let wear=0.067+0.81*smoothstep(0.82,0.0,pos.y);
        let rgb=stone(pos,n,0.88*cavity,wear);
        m.v(pos,n,rgb,STONE,[0.;4]);
    }
    for _ in 0..triangles{
        m.tri(start+blocks.next().unwrap(),start+blocks.next().unwrap(),start+blocks.next().unwrap());
    }
}
