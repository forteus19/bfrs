use std::{str::FromStr, time::Duration};

use bfrs::{
    common::ConnectionStatus,
    connection::{Connection, ConnectionType, Credentials},
    packet::Packet,
};
use clap::Parser;
use hex::FromHex;
use tokio::net::TcpStream;
use uuid::Uuid;

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    address: String,
    #[arg(long)]
    uuid: String,
    #[arg(long)]
    username: String,
    #[arg(long)]
    version: String,
    #[arg(long)]
    version_hash: String,
    #[arg(long)]
    hardware_id: String,
    #[arg(long)]
    login_token: String,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    let hardware_id = Vec::from_hex(cli.hardware_id).unwrap();

    let mut connection = Connection::new(TcpStream::connect(cli.address).await.unwrap());

    let credentials = Credentials {
        connection_type: ConnectionType::Player,
        uuid: Uuid::from_str(&cli.uuid).unwrap(),
        username: cli.username,
        version: cli.version,
        version_hash: cli.version_hash,
        hardware_id,
    };

    connection.send_credentials(credentials).await.unwrap();

    let mut loop_conn = connection.clone();
    let loop_task = tokio::spawn(async move {
        loop {
            match loop_conn.next_packet().await {
                Ok(Some(packet)) => {
                    println!("Received packet: {:?}", packet);
                    match packet {
                        Packet::CloudConnectionStatus { status } => {
                            handle_connection_status(&mut loop_conn, status, &cli.login_token)
                                .await;
                        }
                        _ => {}
                    }
                }
                Ok(None) => {
                    println!("Server closed connection");
                    break;
                }
                Err(e) => {
                    eprintln!("Error reading packet: {:?}", e);
                }
            }
        }
    });

    tokio::signal::ctrl_c().await.unwrap();
    println!("Sending client logout packet");

    connection.send_packet(Packet::ClientLogout).await.unwrap();
    loop_task.await.unwrap();
}

async fn handle_connection_status(
    connection: &mut Connection,
    status: ConnectionStatus,
    login_token: &String,
) {
    match status {
        ConnectionStatus::ConnectedNotVerified => {
            println!("Verifying connection");
            connection
                .send_packet(Packet::ClientLogin {
                    token: login_token.clone(),
                    port: 0,
                })
                .await
                .unwrap();
        }
        ConnectionStatus::ConnectedVerified => {
            println!("Spawning heartbeat task");
            connection.spawn_heartbeat(Duration::from_secs(10));
        }
        _ => {}
    }
}
