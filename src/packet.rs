use crate::buf::{PacketBuf, PacketBufMut};
use crate::common::{ConnectionStatus, RequestType};
use anyhow::{Ok, anyhow};
use bytes::{Buf, BufMut, BytesMut};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

const CLIENT_HEART_BEAT_ID: u32 = 0xB11DC662;
const CLIENT_LOGIN_ID: u32 = 0x6CD45F04;
const CLIENT_LOGOUT_ID: u32 = 0x69AA521D;
const CLIENT_REQUEST_ID: u32 = 0x24AD25D9;
const CLOUD_CONNECTION_STATUS_ID: u32 = 0x155E3EAB;
const CLOUD_DISCONNECTED_ID: u32 = 0x4D2F34BD;
const CLOUD_HEART_BEAT_ID: u32 = 0x343884DB;
const FEATURE_FLAGS_ID: u32 = 0x126FC399;

#[derive(Debug)]
pub enum Packet {
    ClientHeartBeat,
    ClientLogin {
        token: String,
        port: i32,
    },
    ClientLogout,
    ClientRequest {
        types: HashSet<RequestType>,
        identifiable_types: Vec<(Uuid, HashSet<RequestType>)>,
    },
    CloudConnectionStatus {
        status: ConnectionStatus,
    },
    CloudDisconnected {
        reason: String,
    },
    CloudHeartBeat,
    FeatureFlags {
        flags: HashMap<String, bool>,
    },
}

impl Packet {
    pub(crate) fn from_bytes(buf: &mut BytesMut) -> anyhow::Result<Self> {
        if buf.remaining() < 4 {
            return Err(anyhow!("not enough bytes remaining"));
        }

        let id = buf.get_u32();
        match id {
            CLIENT_HEART_BEAT_ID => Ok(Packet::ClientHeartBeat),
            CLIENT_LOGIN_ID => {
                let token = buf.get_string();
                let port = buf.get_i32();
                Ok(Packet::ClientLogin { token, port })
            }
            CLIENT_LOGOUT_ID => Ok(Packet::ClientLogout),
            CLIENT_REQUEST_ID => {
                let types = buf.get_hash_set(BytesMut::get_ordinal);
                let identifiable_types = buf.get_vec(|b| {
                    let uuid = b.get_uuid();
                    let set = b.get_hash_set(BytesMut::get_ordinal);
                    (uuid, set)
                });
                Ok(Packet::ClientRequest {
                    types,
                    identifiable_types,
                })
            }
            CLOUD_CONNECTION_STATUS_ID => {
                let status = buf.get_ordinal();
                Ok(Packet::CloudConnectionStatus { status })
            }
            CLOUD_DISCONNECTED_ID => {
                let reason = buf.get_string();
                Ok(Packet::CloudDisconnected { reason })
            }
            CLOUD_HEART_BEAT_ID => Ok(Packet::CloudHeartBeat),
            FEATURE_FLAGS_ID => {
                let flags = buf.get_hash_map(BytesMut::get_string, BytesMut::get_bool);
                Ok(Packet::FeatureFlags { flags })
            }
            _ => Err(anyhow!("invalid packet id: {:#08X}", id)),
        }
    }

    pub(crate) fn put_bytes(&self, buf: &mut BytesMut) {
        buf.put_u32(self.get_id());
        match self {
            Packet::ClientLogin { token, port } => {
                buf.put_string(token);
                buf.put_i32(*port);
            }
            Packet::ClientRequest {
                types,
                identifiable_types,
            } => {
                buf.put_hash_set(types, BytesMut::put_ordinal);
                buf.put_vec(identifiable_types, |b, t| {
                    b.put_uuid(&t.0);
                    b.put_hash_set(&t.1, BytesMut::put_ordinal);
                });
            }
            Packet::CloudConnectionStatus { status } => {
                buf.put_ordinal(status);
            }
            Packet::CloudDisconnected { reason } => {
                buf.put_string(reason);
            }
            Packet::FeatureFlags { flags } => {
                buf.put_hash_map(flags, BytesMut::put_string, BytesMut::put_bool);
            }
            _ => {}
        }
    }

    fn get_id(&self) -> u32 {
        match self {
            Packet::ClientHeartBeat => CLIENT_HEART_BEAT_ID,
            Packet::ClientLogin { .. } => CLIENT_LOGIN_ID,
            Packet::ClientLogout => CLIENT_LOGOUT_ID,
            Packet::ClientRequest { .. } => CLIENT_REQUEST_ID,
            Packet::CloudConnectionStatus { .. } => CLOUD_CONNECTION_STATUS_ID,
            Packet::CloudDisconnected { .. } => CLOUD_DISCONNECTED_ID,
            Packet::CloudHeartBeat => CLOUD_HEART_BEAT_ID,
            Packet::FeatureFlags { .. } => FEATURE_FLAGS_ID,
        }
    }
}
