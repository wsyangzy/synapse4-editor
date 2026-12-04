use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;

use crate::canonical::compute_profile_hash;
use crate::error::CoreError;
use crate::model::{DecodedDocument, DecodedProfile, RawProfileEntry, RawSynapse4File};

pub fn decode_synapse4_str(content: &str) -> Result<DecodedDocument, CoreError> {
    let raw: RawSynapse4File = serde_json::from_str(content)?;
    let mut profiles = Vec::with_capacity(raw.profiles.len());

    for (index, entry) in raw.profiles.into_iter().enumerate() {
        let bytes = STANDARD
            .decode(entry.payload.as_bytes())
            .map_err(|source| CoreError::InvalidBase64 { index, source })?;
        let text =
            String::from_utf8(bytes).map_err(|source| CoreError::InvalidUtf8 { index, source })?;
        let data: Value = serde_json::from_str(&text)
            .map_err(|source| CoreError::InvalidPayloadJson { index, source })?;
        let computed_hash = compute_profile_hash(&data);
        let hash_valid = computed_hash.eq_ignore_ascii_case(&entry.hash);

        profiles.push(DecodedProfile {
            name: entry.name,
            original_hash: entry.hash,
            computed_hash,
            hash_valid,
            data,
            extra: entry.extra,
        });
    }

    Ok(DecodedDocument {
        product_id: raw.product_id,
        device_name: raw.device_name,
        category: raw.category,
        profiles,
        macros: raw.macros,
        extra: raw.extra,
    })
}

pub fn to_raw_file(doc: &DecodedDocument) -> Result<RawSynapse4File, CoreError> {
    let mut profiles = Vec::with_capacity(doc.profiles.len());
    for profile in &doc.profiles {
        let name = profile
            .data
            .get("name")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| profile.name.clone());
        let json_str = serde_json::to_string(&profile.data)?;
        let payload = STANDARD.encode(json_str.as_bytes());
        let hash = compute_profile_hash(&profile.data);
        profiles.push(RawProfileEntry {
            name,
            payload,
            hash,
            extra: profile.extra.clone(),
        });
    }

    Ok(RawSynapse4File {
        product_id: doc.product_id,
        device_name: doc.device_name.clone(),
        category: doc.category.clone(),
        profiles,
        macros: doc.macros.clone(),
        extra: doc.extra.clone(),
    })
}

pub fn encode_synapse4_pretty(doc: &DecodedDocument) -> Result<String, CoreError> {
    let raw = to_raw_file(doc)?;
    Ok(serde_json::to_string_pretty(&raw)?)
}

pub fn encode_synapse4_compact(doc: &DecodedDocument) -> Result<String, CoreError> {
    Ok(serde_json::to_string(&to_raw_file(doc)?)?)
}
