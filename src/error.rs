use thiserror;
use btleplug::Error as BTError;

#[derive(Debug, thiserror::Error)]
pub enum RWError {
    #[error("Characteristic does not exist on current peripheral.")]
    CharacteristicDNE,
    #[error("{0}")]
    RuntimeError(BTError),
    #[error("{0}")]
    InvalidUUID(BTError),
    #[error("{0}")]
    TimedOut(BTError),
    #[error("Permission denied for this characteristic.")]
    PermissionDenied,
    #[error("Unknown read error: {0}")]
    Unknown(BTError),
}

impl From<BTError> for RWError {
    fn from(e: BTError) -> Self {
        match e {
            BTError::NoSuchCharacteristic => Self::CharacteristicDNE,
            BTError::RuntimeError(_) => Self::RuntimeError(e),
            BTError::Uuid(_) => Self::InvalidUUID(e),
            BTError::TimedOut(_) => Self::TimedOut(e),
            BTError::PermissionDenied => Self::PermissionDenied,
            BTError::NotSupported(_)
                | BTError::InvalidBDAddr(_)
                | BTError::Other(_) => Self::Unknown(e),
            BTError::DeviceNotFound
                | BTError::NotConnected
                | BTError::UnexpectedCallback
                | BTError::UnexpectedCharacteristic => panic!("Error {} should not occur on read.", e)

        }
    }
}
