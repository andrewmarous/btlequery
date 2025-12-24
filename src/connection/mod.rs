use uuid::Uuid;
use btleplug::{
    api::{Central, Manager as ManagerTrait, Peripheral as PeripheralTrait, ScanFilter},
    platform::{Adapter, Manager, Peripheral}
};

mod error;
pub use error::ConnectionError;

#[derive(Debug, Clone)]
pub struct BTConnectionIntermediate {
    pub manager: Manager,
    pub adapter: Adapter
}

#[derive(Debug, Clone)]
pub struct BTConnection {
    pub manager: Manager,
    pub adapter: Adapter,
    pub peripheral: Peripheral,
}

impl BTConnection {
    fn from_connection_intermediate(
        bti: BTConnectionIntermediate,
        peripheral: Peripheral
    ) -> Self {
        BTConnection { manager: bti.manager.clone(), adapter: bti.adapter.clone(), peripheral }
    }
}


pub async fn start_peripheral_scan(service_id: Uuid)
    -> Result<BTConnectionIntermediate, ConnectionError> {
    let manager = Manager::new().await?;
    let adapters = manager.adapters().await?;
    let adapter = adapters.into_iter()
        .next()
        .expect("No Bluetooth adapters found after NoAdaptersFound error returned.");

    let filter = ScanFilter {
        services: vec![service_id]
    };
    adapter.start_scan(filter).await?;

    Ok(BTConnectionIntermediate {
        manager,
        adapter,
    })
}

pub async fn try_find_peripheral(btconn: BTConnectionIntermediate, service_id: Uuid)
    -> Result<BTConnection, ConnectionError> {
    let mut peripheral = None;
    let peripherals = btconn.adapter.peripherals().await?;
    for p in peripherals {
        let properties = p.properties().await?.expect("peripheral should have a property");
        // btleplug needs us to double check that the service ID is valid
        if properties.services.contains(&service_id) {
            peripheral = Some(p);
        }
    }

    let peripheral = peripheral
        .ok_or(ConnectionError::NoPeripheralsFound)?;
    peripheral.connect().await?;
    peripheral.discover_services().await?;

    Ok(BTConnection::from_connection_intermediate(btconn, peripheral))
}
