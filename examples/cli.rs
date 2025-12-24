use btleplug::api::Peripheral;
use clap::Parser;
use tokio;
use tokio::io::{AsyncBufReadExt, BufReader};
use uuid::uuid;
use std::io::{self, Write};

use btlequery::*;

const SERVICE: &'static str = "11111111-1111-1111-1111-111111111111";
const CHARACTERISTIC: &'static str = "22222222-2222-2222-2222-222222222222";

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Run in interactive mode
    #[arg(short, long)]
    interactive: bool,
}

#[tokio::main]
async fn main () {
    let args = Args::parse();
    let service_id = uuid!(SERVICE);
    let characteristic_id = uuid!(CHARACTERISTIC);

    println!("Scanning for service: {}", SERVICE);
    let bli = start_peripheral_scan(service_id)
        .await
        // NOTE: unwrap is used here b/c we want error info displayed to user
        .unwrap();

    tokio::time::sleep(std::time::Duration::from_millis(500)).await;

    println!("Connecting...");
    let conn = try_find_peripheral(bli.clone(), service_id).await.unwrap();
    println!("Connected.");

    let peripheral = &conn.peripheral;
    let chars = peripheral.characteristics();
    let characteristic = chars.iter()
        .find(|c| c.uuid == characteristic_id)
        .unwrap();

    if args.interactive {
        let stdin = tokio::io::stdin();
        let mut reader = BufReader::new(stdin);
        let mut line = String::new();

        println!("Interactive mode. Type text and press Enter to write.");

        loop {
            print!("> ");
            io::stdout().flush().unwrap();
            line.clear();

            let n = reader.read_line(&mut line).await.expect("Failed to read from stdin");
            if n == 0 {
                break;
            }

            let input = line.trim();

            if let Err(e) = characteristic_write(&conn, characteristic, input.as_bytes()).await {
                 eprintln!("Failed to write: {:?}", e);
                 continue;
            }

            tokio::time::sleep(std::time::Duration::from_millis(500)).await;

            match characteristic_read(&conn, characteristic).await {
                Ok(result) => {
                     let register = String::from_utf8_lossy(&result);
                     println!("Read back: {}", register);
                },
                Err(e) => eprintln!("Failed to read: {:?}", e),
            }
        }
    } else {
        let input = String::from("test").into_bytes();
        characteristic_write(&conn, characteristic, &input).await.unwrap();

        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let result = characteristic_read(
            &conn, characteristic).await.unwrap();

        let register = String::from_utf8(result).unwrap();
        println!("Register value: {}", register);
    }
}
