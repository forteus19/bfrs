use std::{sync::Arc, time::Duration};

use crate::buf::PacketBufMut;
use crate::packet::Packet;
use bytes::{BufMut, Bytes, BytesMut};
use futures::{
    SinkExt, StreamExt,
    stream::{SplitSink, SplitStream},
};
use tokio::{net::TcpStream, sync::Mutex};
use tokio_util::codec::{Framed, LengthDelimitedCodec};
use uuid::Uuid;

#[derive(Clone)]
pub struct Connection {
    sink: Arc<Mutex<SplitSink<Framed<TcpStream, LengthDelimitedCodec>, Bytes>>>,
    stream: Arc<Mutex<SplitStream<Framed<TcpStream, LengthDelimitedCodec>>>>,
}

impl Connection {
    pub fn new(stream: TcpStream) -> Self {
        let framed = Framed::new(
            stream,
            LengthDelimitedCodec::builder()
                .max_frame_length(1024 * 1024)
                .length_field_length(4)
                .length_field_type::<u32>()
                .big_endian()
                .new_codec(),
        );
        let (sink, stream) = framed.split();

        Self {
            sink: Arc::new(Mutex::new(sink)),
            stream: Arc::new(Mutex::new(stream)),
        }
    }

    pub async fn send_credentials(&mut self, credentials: Credentials) -> tokio::io::Result<()> {
        let mut frame = BytesMut::new();
        credentials.put_bytes(&mut frame);

        let mut guard = self.sink.lock().await;
        guard.send(frame.freeze()).await
    }

    pub async fn next_packet(&mut self) -> anyhow::Result<Option<Packet>> {
        let mut guard = self.stream.lock().await;
        if let Some(result) = guard.next().await {
            let mut frame = result?;
            if frame.len() < 4 {
                return Ok(None);
            }

            let packet = Packet::from_bytes(&mut frame);
            return match packet {
                Ok(packet) => Ok(Some(packet)),
                Err(e) => Err(e),
            };
        }
        Ok(None)
    }

    pub async fn send_packet(&mut self, packet: Packet) -> tokio::io::Result<()> {
        let mut frame = BytesMut::new();
        packet.put_bytes(&mut frame);

        let mut guard = self.sink.lock().await;
        guard.send(frame.freeze()).await
    }

    pub fn spawn_heartbeat(&self, interval: Duration) {
        let mut conn = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(interval).await;

                println!("Sending client heartbeat packet");
                conn.send_packet(Packet::ClientHeartBeat).await.unwrap();
            }
        });
    }
}

#[derive(Debug)]
pub struct Credentials {
    pub connection_type: ConnectionType,
    pub uuid: Uuid,
    pub username: String,
    pub version: String,
    pub version_hash: String,
    pub hardware_id: Vec<u8>,
}

impl Credentials {
    pub fn put_bytes(&self, buf: &mut BytesMut) {
        buf.put_u8(self.connection_type as u8);
        buf.put_slice(self.uuid.as_bytes());
        buf.put_string(&self.username);
        buf.put_string(&self.version);
        buf.put_string(&self.version_hash);
        buf.put_byte_array(&self.hardware_id);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum ConnectionType {
    Player,
    Server,
}
