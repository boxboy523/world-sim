use thiserror::Error;
use crate::health::WoundId;

#[derive(Debug, Error)]
pub enum SimError {
    #[error("해당 Body에서 BodyType을 찾지 못했습니다.")]
    BodyPartNotFound,
    #[error("해당 WoundId를 가진 Wound를 찾지 못했습니다.")]
    WoundNotFound(WoundId),
    #[error("이미 치료된 상처를 치유하려 하고 있습니다.")]
    WoundAlReadyHealed(WoundId),
    #[error("Mult값은 0.0 이상이여야 합니다. 입력값: {0}")]
    InvalidMult(f32),
    #[error("Rate값은 0.0~1.0 사이여야 합니다. 입력값: {0}")]
    InvalidRate(f32),
    #[error("Amt값은 0.0 이상이여야 합니다. 입력값: {0}")]
    InvalidAmt(f32),
    #[error("Clmp 값이 범위 안에 없습니다. 입력값: {0}, 범위: {1} ~ {2}")]
    InvalidClmp(f32, f32, f32)
}
