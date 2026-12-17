use super::*;

fn plan_report(data: &[u8], vbuild: bool) -> Parsed<Value> {
    let mut assembly = Assembly::default();
    let header = blueprint::parse(data, vbuild, &mut assembly)?;
    serde_json::from_str(&assembly.attach(header)).map_err(|e| e.to_string())
}

#[test]
fn plans_preserve_tilt_fractional_positions_scale_and_snap_points() {
    let data="\u{feff}#Name: Tilted frame\r\n#SnapPoints\n1;2;3\n#Pieces\npost;Building;1,25;0;0;0;0.1950903;0;0.9807853;;1;2;3\nbeam;Building;0;0;0;0.1;0.2;0.3;0.9;\n";
    let plan = plan_report(data.as_bytes(), false).unwrap();
    assert_eq!(plan["piece_count"], 2);
    assert_eq!(plan["snap_points"][0], json!([1., 2., 3.]));
    let post = &plan["pieces"][0];
    assert_eq!(post["position"], json!([1.25, 0., 0.]));
    assert_eq!(post["scale"], json!([1., 2., 3.]));
    assert_eq!(
        post["quaternion_xyzw"][1].as_f64().unwrap() as f32,
        0.1950903_f32
    );
    assert_eq!(
        plan["pieces"][1]["quaternion_xyzw"][2].as_f64().unwrap() as f32,
        0.3_f32
    );
}

#[test]
fn optional_mod_fields_preserve_alternatives_without_exposing_data() {
    let plan = plan_report(b"beam;Building;0;1;2;0;0;0;1;;2;2;2;opaque;0.25_a", false).unwrap();
    let item = &plan["pieces"][0];
    assert_eq!(item["group"], "a");
    assert_eq!(item["chance"], 0.25);
    assert_eq!(item["has_object_data"], true);
    assert!(!plan.to_string().contains("opaque"));
    let build = plan_report(b"post 0 0 0 1 0 0 0 entry 0.5_b", true).unwrap();
    assert_eq!(build["pieces"][0]["chance"], 0.5);
}

#[test]
fn vbuild_quaternion_is_before_position() {
    let report = plan_report(b"beam(Clone) 0 0.5 0 0.8660254 4 5 6", true).unwrap();
    let item = &report["pieces"][0];
    assert_eq!(item["prefab"], "beam");
    assert_eq!(item["position"], json!([4., 5., 6.]));
    assert_eq!(item["quaternion_xyzw"][1], 0.5);
}

#[test]
fn invalid_input_fails_instead_of_emitting_a_partial_plan() {
    for item in [
        "",
        "x;y;0;0;0;0;0;0;0;",
        "x;y;NaN;0;0;0;0;0;1;",
        "x;y;0;0;0;0;0;0;1;\nbroken",
    ] {
        assert!(plan_report(item.as_bytes(), false).is_err())
    }
    assert!(Input(&[255; 5]).string().is_err());
    assert!(Input(&[255; 4]).blob().is_err());
}

fn append_package(buf: &mut Vec<u8>, data: &[u8]) {
    buf.extend((data.len() as i32).to_le_bytes());
    buf.extend(data);
}

#[test]
fn profile_requires_matching_digest_and_complete_body() {
    use sha2::{Digest, Sha512};
    let mut payload = 37_i32.to_le_bytes().to_vec();
    payload.extend([0; 20]); // old statistics and world count
    payload.extend(b"\x04Test");
    payload.extend([0; 10]);
    let mut file = Vec::new();
    append_package(&mut file, &payload);
    append_package(&mut file, &Sha512::digest(&payload));
    let report = profile::character(&mut Input(&file)).unwrap();
    assert_eq!(report["name"], "Test");
    assert_eq!(report["worlds"], json!([]));
    file[10] ^= 1;
    assert!(profile::character(&mut Input(&file))
        .unwrap_err()
        .contains("SHA-512"));
    file.pop();
    assert!(profile::character(&mut Input(&file)).is_err());
}

#[test]
fn metadata_retains_full_world_id_and_checks_version() {
    let mut data = 35_i32.to_le_bytes().to_vec();
    data.extend(b"\x03Bay\x04Tide");
    data.extend(4_i32.to_le_bytes());
    data.extend(i64::MAX.to_le_bytes());
    data.extend([0; 9]);
    let mut file = Vec::new();
    append_package(&mut file, &data);
    let metadata = profile::metadata(&mut Input(&file), false).unwrap();
    assert_eq!(metadata["world_uid"], i64::MAX.to_string());
    assert_eq!(metadata["seed"], "Tide");
    file[4] = 99;
    assert!(profile::metadata(&mut Input(&file), false).is_err());
}

fn creator(bytes: &mut Vec<u8>) {
    bytes.push(1);
    bytes.extend(881008290_i32.to_le_bytes());
    bytes.extend(123_i64.to_le_bytes());
}

fn objects(data: &[u8], ext: &str) -> Parsed<Value> {
    let mut assembly = Assembly::default();
    let header = world::parse(&mut Input(data), ext, Path::new("test"), &mut assembly)?;
    serde_json::from_str(&assembly.attach(header)).map_err(|e| e.to_string())
}

#[test]
fn modern_world_filters_objects_without_creators_and_retains_tilt() {
    let mut db = 35_i32.to_le_bytes().to_vec();
    db.extend([0; 20]);
    db.extend(2_i32.to_le_bytes());
    db.extend([0; 22]); // an untagged object
    db.extend(0x1124_u16.to_le_bytes());
    db.extend([0; 4]);
    for v in [1_f32, 2., 3.] {
        db.extend(v.to_le_bytes());
    }
    db.extend((-1109248277_i32).to_le_bytes());
    for v in [10_f32, 22.5, 40.] {
        db.extend(v.to_le_bytes());
    }
    db.push(1);
    db.extend((-528916476_i32).to_le_bytes());
    for v in [1_f32, 2., 1.] {
        db.extend(v.to_le_bytes());
    }
    creator(&mut db);
    db.extend([0; 42]); // empty zone and event sections
    let report = objects(&db, "db").unwrap();
    assert_eq!(report["object_count"], 2);
    assert_eq!(report["piece_count"], 1);
    let item = &report["pieces"][0];
    assert_eq!(item["prefab"], "wood_beam");
    assert_eq!(item["euler_xyz_deg"], json!([10., 22.5, 40.]));
    assert_eq!(item["scale"], json!([1., 2., 1.]));
    for end in 0..db.len() {
        assert!(objects(&db[..end], "db").is_err());
    }
}

#[test]
fn legacy_world_reads_utf8_property_counts_and_quaternions() {
    let mut db = 27_i32.to_le_bytes().to_vec();
    db.extend([0; 20]);
    db.extend(1_i32.to_le_bytes());
    db.extend([0; 12]);
    let mut record = vec![0; 31];
    record.extend((-1109248277_i32).to_le_bytes());
    record.extend([0; 20]);
    for v in [0_f32, 0.5, 0., 0.8660254] {
        record.extend(v.to_le_bytes());
    }
    record.extend([0, 0, 0, 0xc2, 0x85]); // 133 integer properties
    record.extend([0; 133 * 8]);
    creator(&mut record);
    record.extend([0; 2]);
    append_package(&mut db, &record);
    db.extend([0; 46]);
    let report = objects(&db, "db").unwrap();
    assert_eq!(report["pieces"][0]["quaternion_xyzw"][1], 0.5);
}

#[test]
fn chunk_preserves_half_degree_rotation_and_signed_coordinates() {
    let mut b = 42_i16.to_le_bytes().to_vec();
    b.extend(1_i32.to_le_bytes());
    b.extend(0x3120_u16.to_le_bytes());
    b.extend((-8_i16).to_le_bytes());
    b.extend(12_i16.to_le_bytes());
    b.extend(123_i32.to_le_bytes());
    b.extend(0x802d_u16.to_le_bytes());
    creator(&mut b);
    let report = objects(&b, "chunk").unwrap();
    let item = &report["pieces"][0];
    assert_eq!(item["position"], json!([-8., 0., 12.]));
    assert_eq!(item["euler_xyz_deg"], json!([0., 22.5, 0.]));
    assert_eq!(item["prefab_hash"], 123);
    assert!(item["prefab"].is_null());
    b.push(1);
    assert!(objects(&b, "chunk").is_err());
    b[0] = 50;
    assert!(objects(&b, "chunk").is_err());
}

#[test]
fn zone_summary_validates_gzip() {
    use std::io::Write;
    let mut gzip = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gzip.write_all(&[0; 17]).unwrap();
    let mut db = 42_i32.to_le_bytes().to_vec();
    db.extend([0; 8]);
    append_package(&mut db, &gzip.finish().unwrap());
    db.extend([0; 25]);
    let mut assembly = Assembly::default();
    let report =
        world::parse(&mut Input(&db), "db2", Path::new("test.db2"), &mut assembly).unwrap();
    assert_eq!(report["generated_zones"], 0);
    db[16] ^= 1;
    assert!(world::parse(&mut Input(&db), "db2", Path::new("test.db2"), &mut assembly).is_err());
}
