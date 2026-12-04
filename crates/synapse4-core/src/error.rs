use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("外层 .synapse4 JSON 解析失败: {0}")]
    InvalidOuterJson(#[from] serde_json::Error),
    #[error("Profile[{index}] Base64 解码失败: {source}")]
    InvalidBase64 {
        index: usize,
        #[source]
        source: base64::DecodeError,
    },
    #[error("Profile[{index}] payload 不是合法 UTF-8: {source}")]
    InvalidUtf8 {
        index: usize,
        #[source]
        source: std::string::FromUtf8Error,
    },
    #[error("Profile[{index}] payload JSON 解析失败: {source}")]
    InvalidPayloadJson {
        index: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("曲线控制点数量无效（至少 2 个，实际 {0} 个）")]
    InvalidCurvePoints(usize),
    #[error("曲线控制点必须为有限数值，且 X 坐标不得为负或重复")]
    InvalidCurveCoordinates,
}
