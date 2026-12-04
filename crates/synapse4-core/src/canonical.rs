use md5::{Digest, Md5};
use serde_json::Value;

pub fn stable_stringify(value: &Value) -> String {
    let mut output = String::new();
    write_canonical(value, &mut output);
    output
}

fn write_canonical(value: &Value, output: &mut String) {
    match value {
        Value::Array(items) => {
            output.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                write_canonical(item, output);
            }
            output.push(']');
        }
        Value::Object(object) => {
            let mut keys: Vec<_> = object.keys().collect();
            keys.sort_unstable();
            output.push('{');
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    output.push(',');
                }
                output.push_str(&serde_json::to_string(key).expect("JSON key"));
                output.push(':');
                write_canonical(&object[key], output);
            }
            output.push('}');
        }
        Value::Number(number) if number.is_f64() => {
            let number = number.as_f64().expect("finite JSON float");
            output.push_str(ryu_js::Buffer::new().format_finite(number));
        }
        _ => output.push_str(&serde_json::to_string(value).expect("JSON primitive")),
    }
}

pub fn compute_profile_hash(profile_data: &Value) -> String {
    format!(
        "{:x}",
        Md5::digest(stable_stringify(profile_data).as_bytes())
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn sorts_nested_object_keys_without_escaping_utf8() {
        let value = json!({"z": 1, "a": {"d": "游戏", "b": [2, 1]}});
        assert_eq!(
            stable_stringify(&value),
            r#"{"a":{"b":[2,1],"d":"游戏"},"z":1}"#
        );
    }

    #[test]
    fn signs_canonical_json_with_lowercase_md5() {
        assert_eq!(
            compute_profile_hash(&json!({"b": 2, "a": 1})),
            "608de49a4600dbb5b173492759792e4a"
        );
    }

    #[test]
    fn normalizes_integral_floats_and_uses_json_number_notation() {
        let value = json!([1.0, -0.0, 1e-6, 1e-7, 1e20, 1e21]);
        assert_eq!(
            stable_stringify(&value),
            "[1,0,0.000001,1e-7,100000000000000000000,1e+21]"
        );
        assert_eq!(
            compute_profile_hash(&json!(1.0)),
            compute_profile_hash(&json!(1))
        );
    }
}
