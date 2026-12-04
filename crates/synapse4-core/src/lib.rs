pub mod canonical;
pub mod codec;
pub mod error;
pub mod model;
pub mod spline;

pub use error::CoreError;
pub use model::{CurvePoint, DecodedDocument, DecodedProfile, RawProfileEntry, RawSynapse4File};
