use std::path::PathBuf;
use synapse4_core::codec::{decode_synapse4_str, encode_synapse4_compact, encode_synapse4_pretty};
use synapse4_core::model::DecodedDocument;

const MOUSE_FIXTURES: [&str; 2] = [
    "mouse/v3p_1600×0.175.synapse4",
    "mouse/v3p_1600×0.225.synapse4",
];

fn read_fixture(name: &str) -> DecodedDocument {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures/synapse4")
        .join(name);
    let text = std::fs::read_to_string(&path).expect("read fixture");
    decode_synapse4_str(&text).expect("decode fixture")
}

#[test]
fn all_real_fixture_profiles_pass_md5_verification_7_of_7() {
    let mut total = 0;
    for name in MOUSE_FIXTURES
        .into_iter()
        .chain(["keyboard/Huntsman V3 HE Magnetic 8KHz.synapse4"])
    {
        let doc = read_fixture(name);
        for profile in &doc.profiles {
            assert!(
                profile.hash_valid,
                "{name} / {}: expected {}, got {}",
                profile.name, profile.original_hash, profile.computed_hash
            );
            total += 1;
        }
        let encoded = encode_synapse4_pretty(&doc).expect("encode fixture");
        assert_eq!(decode_synapse4_str(&encoded).expect("decode export"), doc);
    }
    assert_eq!(total, 7);
}

#[test]
fn compact_export_preserves_unknown_keys_and_resigns_edited_payload() {
    use base64::{Engine as _, engine::general_purpose::STANDARD};
    use serde_json::json;

    let raw = json!({
        "productId": 999,
        "profiles": [{
            "name": "原名",
            "payload": STANDARD.encode(r#"{"name":"原名","future":{"nested":[1,2]}}"#),
            "hash": "invalid",
            "futureProfile": {"variant": true}
        }],
        "macros": [{"futureMacro": true}],
        "futureOuter": [null, "中文"]
    });
    let mut doc = decode_synapse4_str(&raw.to_string()).unwrap();
    assert!(!doc.profiles[0].hash_valid);
    doc.profiles[0].data["name"] = json!("新名称");
    let exported = decode_synapse4_str(&encode_synapse4_compact(&doc).unwrap()).unwrap();
    assert!(exported.profiles[0].hash_valid);
    assert_eq!(exported.profiles[0].name, "新名称");
    assert_eq!(exported.profiles[0].data, doc.profiles[0].data);
    assert_eq!(exported.profiles[0].extra, doc.profiles[0].extra);
    assert_eq!(exported.extra, doc.extra);
    assert_eq!(exported.macros, doc.macros);
}

#[test]
fn dynamic_sensitivity_lut_matches_fixtures_bit_for_bit() {
    use synapse4_core::{CurvePoint, spline::compute_lut_250};

    let mut checked_samples = 0;
    for name in MOUSE_FIXTURES {
        for profile in read_fixture(name).profiles {
            let curve = &profile.data["dynamicSensitivity"];
            let points: Vec<CurvePoint> = serde_json::from_value(curve["points"].clone()).unwrap();
            let expected: Vec<f64> =
                serde_json::from_value(curve["customSensorAccelerations"].clone()).unwrap();
            let actual = compute_lut_250(&points).unwrap();
            assert_eq!(actual.len(), 250);
            assert_eq!(expected.len(), 250);
            for (i, (actual, expected)) in actual.iter().zip(expected).enumerate() {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "{name} / {} speed {}: actual={actual} expected={expected}",
                    profile.name,
                    i + 1,
                );
                checked_samples += 1;
            }
        }
    }
    assert_eq!(checked_samples, 1000);
}
