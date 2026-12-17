use super::*;
impl Yard<'_> {
    pub(super) fn skipper(&mut self, b: Boat) {
        let r = rig(b.k);
        let h = r.length * 0.5;
        let deck = board_height(b.k);
        let root = vec3(0., deck + 0.276, -0.55 * h);
        let oar = b.k <= 262;
        let (s, c) = b.stroke.sin_cos();
        let row = if oar {
            (b.speed.abs() / 3.).min(1.)
        } else {
            0.
        };
        let lean = vec3(0.083 * b.rudder, 0., 0.055 + row * s * 0.10);
        let collar = root + Y * 0.47 + lean;
        let skin = vec3(0.53, 0.22, 0.085);
        let coat = vec3(0.025, 0.225, 0.25);
        self.ball(root, vec3(0.194, 0.126, 0.155), INK, MATTE);
        self.tube(root, collar - Y * 0.045, 0.153, 0.192, coat, FABRIC, 10);
        self.ball(collar - Y * 0.065, vec3(0.225, 0.12, 0.152), coat, FABRIC);
        self.tube(root, root + Y * 0.077, 0.173, 0.162, TAR, TIMBER, 14);
        self.post(
            root + Y * 0.042 - X * 0.053 - Z * 0.165,
            root + Y * 0.042 + X * 0.053 - Z * 0.165,
            0.026,
            BRASS,
        );
        self.tube(collar, collar + Y * 0.141, 0.072, 0.076, skin, MATTE, 9);
        let face = collar + Y * 0.202 + Z * 0.036;
        self.ball(face, vec3(0.122, 0.158, 0.134), skin, MATTE);
        self.ball(
            face + Y * 0.043 - Z * 0.048,
            vec3(0.135, 0.151, 0.115),
            TAR,
            MATTE,
        );
        self.ball(face + Y * 0.086, vec3(0.136, 0.102, 0.145), SCARLET, FABRIC);
        self.ball(face + Z * 0.131, vec3(0.029, 0.038, 0.028), skin, MATTE);
        let tail = face + Y * 0.067 - Z * 0.156;
        self.ball(tail, Vec3::splat(0.042), SCARLET, FABRIC);
        for d in [-1., 1.] {
            let edge = tail + vec3(d * 0.115 + s * 0.037, -0.093 - d * 0.048, -0.165);
            self.fabric(
                [
                    tail - X * 0.024,
                    tail + X * 0.024,
                    edge + X * 0.036,
                    edge - X * 0.036,
                ],
                SCARLET,
            );
            self.ball(
                face + Y * 0.019 + X * d * 0.056 + Z * 0.119,
                vec3(0.015, 0.010, 0.011),
                TAR,
                MATTE,
            );
            let thigh = root + X * 0.093 * d;
            let knee = thigh + vec3(0.056 * d, 0.08, 0.35);
            let boot = knee + vec3(0., -0.28, 0.076);
            self.tube(thigh, knee, 0.098, 0.087, INK, FABRIC, 8);
            self.tube(knee, boot, 0.076, 0.055, TAR, TIMBER, 8);
            self.ball(boot + Z * 0.05, vec3(0.072, 0.064, 0.128), TAR, TIMBER);
            let shoulder = collar + X * d * 0.188 - Y * 0.068;
            let hand = if oar {
                let hand = root + vec3(d * 0.26, 0.255 + row * c * 0.095, 0.282 + row * s * 0.22);
                let fulcrum = root + vec3(d * (r.beam * 0.49 + 0.165), 0.065, 0.33);
                let tip = fulcrum + (fulcrum - hand).normalize() * 1.18;
                self.post(hand, tip, 0.021, HONEY);
                self.beam(tip.lerp(fulcrum, 0.40), tip, 0.044, 0.134, self.primary);
                self.beam(tip.lerp(fulcrum, 0.10), tip, 0.047, 0.139, self.trim);
                hand
            } else if d > 0. {
                vec3(0.10 + b.rudder * 0.39, deck + 0.67, -0.55 * h)
            } else {
                knee + Y * 0.127
            };
            let elbow = (shoulder + hand) * 0.5 + vec3(d * 0.086, -0.11, -0.057);
            self.tube(shoulder, elbow, 0.089, 0.065, LINEN, FABRIC, 9);
            self.tube(elbow, hand, 0.058, 0.042, skin, MATTE, 8);
            self.ball(hand, Vec3::splat(0.057), skin, MATTE);
        }
    }
}
