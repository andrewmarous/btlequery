use btleplug::api::{Characteristic, Peripheral, WriteType};
mod connection;
pub use connection::*;

mod error;
pub use error::*;

/// Read the data stored at `characteristic` on the peripheral stored in `conn`.
pub async fn characteristic_read(conn: &BTConnection,
    characteristic: &Characteristic) -> Result<Vec<u8>, RWError> {
        let result = conn.peripheral.read(characteristic).await?;
        // TODO: do some characteristic validation

        Ok(result)
}

/// Write `data` to `characteristic` on the peripheral stored in `conn`.
pub async fn characteristic_write(
    conn: &BTConnection,
    characteristic: &Characteristic,
    data: &[u8],
) -> Result<(), RWError> {
        conn.peripheral.write(characteristic, data,
            WriteType::WithoutResponse).await?;
        // TODO: really should be WithResponse

        Ok(())
}


#[cfg(test)]
mod tests {
    // TODO: how would I even do these
}
