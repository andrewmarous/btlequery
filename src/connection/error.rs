use thiserror;
use btleplug::Error as BTLEError;

#[derive(Debug, thiserror::Error)]
pub enum ConnectionError {
    #[error("Connection failed to initialize: {0}")]
    InitializationFailed(BTLEError),
    #[error("Connection unexpectedly closed: {0}")]
    ConnectionClosed(BTLEError),
    #[error("{0}")]
    InvalidUUID(BTLEError),
    #[error("No valid peripherals found.")]
    NoPeripheralsFound,
    #[error("Unknown connection error: {0}")]
    Unknown(BTLEError)
}

impl From<btleplug::Error> for ConnectionError {
    fn from(e: btleplug::Error) -> ConnectionError {
        match e {
            BTLEError::PermissionDenied
                | BTLEError::DeviceNotFound
                | BTLEError::InvalidBDAddr(_)
                | BTLEError::NotSupported(_) => Self::InitializationFailed(e),
            BTLEError::TimedOut(_)
                | BTLEError::NotConnected
                | BTLEError::UnexpectedCallback
                | BTLEError::RuntimeError(_) => Self::ConnectionClosed(e),
            BTLEError::Uuid(_) => Self::InvalidUUID(e),
            BTLEError::Other(_) => Self::Unknown(e),
            BTLEError::UnexpectedCharacteristic
                | BTLEError::NoSuchCharacteristic => panic!("Characteristic error within BTConnection.")
        }
    }
}
