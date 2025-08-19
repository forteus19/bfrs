use crate::buf::{PacketBuf, PacketBufMut};
use crate::common::{ConnectionStatus, NotificationType, PopupType, ReportType, RequestType};
use crate::player::PlayerDataContext;
use anyhow::{Ok, anyhow};
use bytes::{Buf, BufMut, BytesMut};
use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use uuid::Uuid;

#[derive(Debug)]
pub enum Packet {
    ClanKick {
        player: String,
    },
    ClanInvite {
        player: String,
    },
    ClientHeartBeat,
    ClientLogin {
        token: String,
        port: i32,
    },
    ClientLogout,
    ClientMessagePopup {
        title: String,
        message: String,
        popup_type: PopupType,
    },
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
    EditMood {
        mood: String,
    },
    FeatureFlags {
        flags: HashMap<String, bool>,
    },
    FriendPoke {
        uuid: Uuid,
        message: String,
    },
    NotificationFromCloud {
        message: String,
        notification_type: NotificationType,
    },
    PlayerRandomDrop {
        uuid: Uuid,
    },
    PunishPlayer {
        uuid: Uuid,
        report_type: ReportType,
    },
    RequestedPlayerData {
        uuid: Uuid,
        data: Vec<u8>,
    },
    RequestedPlayerDataSet {
        context: PlayerDataContext,
        data_set: HashMap<Uuid, Vec<u8>>,
    },
}

impl Packet {
    const CLAN_KICK_ID: u32 = 0x862662D6;
    const CLAN_INVITE_ID: u32 = 0xA040CE74;
    const CLIENT_HEART_BEAT_ID: u32 = 0xB11DC662;
    const CLIENT_LOGIN_ID: u32 = 0x6CD45F04;
    const CLIENT_LOGOUT_ID: u32 = 0x69AA521D;
    const CLIENT_MESSAGE_POPUP_ID: u32 = 0x70AEE1C6;
    const CLIENT_REQUEST_ID: u32 = 0x24AD25D9;
    const CLOUD_CONNECTION_STATUS_ID: u32 = 0x155E3EAB;
    const CLOUD_DISCONNECTED_ID: u32 = 0x4D2F34BD;
    const CLOUD_HEART_BEAT_ID: u32 = 0x343884DB;
    const EDIT_MOOD_ID: u32 = 0x7CBD2C36;
    const FEATURE_FLAGS_ID: u32 = 0x126FC399;
    const FRIEND_POKE_ID: u32 = 0x239A5DB7;
    const NOTIFICATION_FROM_CLOUD_ID: u32 = 0xF9459A9D;
    const PLAYER_RANDOM_DROP_ID: u32 = 0xFDD57E2F;
    const PUNISH_PLAYER_ID: u32 = 0xDE75FA51;
    const REQUESTED_PLAYER_DATA_ID: u32 = 0x12094CA3;
    const REQUESTED_PLAYER_DATA_SET_ID: u32 = 0x30F2102E;

    pub(crate) fn from_bytes(buf: &mut BytesMut) -> anyhow::Result<Self> {
        if buf.remaining() < 4 {
            return Err(anyhow!("not enough bytes remaining"));
        }

        let id = buf.get_u32();
        match id {
            Packet::CLAN_KICK_ID => {
                let player = buf.get_string();
                Ok(Packet::ClanKick { player })
            }
            Packet::CLAN_INVITE_ID => {
                let player = buf.get_string();
                Ok(Packet::ClanInvite { player })
            }
            Packet::CLIENT_HEART_BEAT_ID => Ok(Packet::ClientHeartBeat),
            Packet::CLIENT_LOGIN_ID => {
                let token = buf.get_string();
                let port = buf.get_i32();
                Ok(Packet::ClientLogin { token, port })
            }
            Packet::CLIENT_LOGOUT_ID => Ok(Packet::ClientLogout),
            Packet::CLIENT_MESSAGE_POPUP_ID => {
                let title = buf.get_string();
                let message = buf.get_string();
                let popup_type = buf.get_ordinal();
                Ok(Packet::ClientMessagePopup {
                    title,
                    message,
                    popup_type,
                })
            }
            Packet::CLIENT_REQUEST_ID => {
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
            Packet::CLOUD_CONNECTION_STATUS_ID => {
                let status = buf.get_ordinal();
                Ok(Packet::CloudConnectionStatus { status })
            }
            Packet::CLOUD_DISCONNECTED_ID => {
                let reason = buf.get_string();
                Ok(Packet::CloudDisconnected { reason })
            }
            Packet::CLOUD_HEART_BEAT_ID => Ok(Packet::CloudHeartBeat),
            Packet::EDIT_MOOD_ID => {
                let mood = buf.get_string();
                Ok(Packet::EditMood { mood })
            }
            Packet::FEATURE_FLAGS_ID => {
                let flags = buf.get_hash_map(BytesMut::get_string, BytesMut::get_bool);
                Ok(Packet::FeatureFlags { flags })
            }
            Packet::FRIEND_POKE_ID => {
                let uuid = buf.get_uuid();
                let message = buf.get_string();
                Ok(Packet::FriendPoke { uuid, message })
            }
            Packet::NOTIFICATION_FROM_CLOUD_ID => {
                let message = buf.get_string();
                let notification_type = buf.get_ordinal();
                Ok(Packet::NotificationFromCloud {
                    message,
                    notification_type,
                })
            }
            Packet::PLAYER_RANDOM_DROP_ID => {
                let uuid = buf.get_uuid();
                Ok(Packet::PlayerRandomDrop { uuid })
            }
            Packet::PUNISH_PLAYER_ID => {
                let uuid = buf.get_uuid();
                let report_type = buf.get_ordinal();
                Ok(Packet::PunishPlayer { uuid, report_type })
            }
            Packet::REQUESTED_PLAYER_DATA_ID => {
                let uuid = buf.get_uuid();
                let data = buf.get_byte_array();
                Ok(Packet::RequestedPlayerData { uuid, data })
            }
            Packet::REQUESTED_PLAYER_DATA_SET_ID => {
                let context = PlayerDataContext::from_bytes(buf);
                let data_set = buf.get_hash_map(BytesMut::get_uuid, BytesMut::get_byte_array);
                Ok(Packet::RequestedPlayerDataSet { context, data_set })
            }
            _ => Err(anyhow!("invalid packet id: {:#08X}", id)),
        }
    }

    pub(crate) fn put_bytes(&self, buf: &mut BytesMut) {
        buf.put_u32(self.id());
        match self {
            Packet::ClanKick { player } => {
                buf.put_string(player);
            }
            Packet::ClanInvite { player } => {
                buf.put_string(player);
            }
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
            Packet::ClientMessagePopup {
                title,
                message,
                popup_type,
            } => {
                buf.put_string(title);
                buf.put_string(message);
                buf.put_ordinal(popup_type);
            }
            Packet::CloudConnectionStatus { status } => {
                buf.put_ordinal(status);
            }
            Packet::CloudDisconnected { reason } => {
                buf.put_string(reason);
            }
            Packet::EditMood { mood } => {
                buf.put_string(mood);
            }
            Packet::FeatureFlags { flags } => {
                buf.put_hash_map(flags, BytesMut::put_string, BytesMut::put_bool);
            }
            Packet::FriendPoke { uuid, message } => {
                buf.put_uuid(uuid);
                buf.put_string(message);
            }
            Packet::NotificationFromCloud {
                message,
                notification_type,
            } => {
                buf.put_string(message);
                buf.put_ordinal(notification_type);
            }
            Packet::PlayerRandomDrop { uuid } => {
                buf.put_uuid(uuid);
            }
            Packet::PunishPlayer { uuid, report_type } => {
                buf.put_uuid(uuid);
                buf.put_ordinal(report_type);
            }
            Packet::RequestedPlayerData { uuid, data } => {
                buf.put_uuid(uuid);
                buf.put_byte_array(data);
            }
            Packet::RequestedPlayerDataSet { context, data_set } => {
                context.put_bytes(buf);
                buf.put_hash_map(data_set, BytesMut::put_uuid, BytesMut::put_byte_array);
            }
            _ => {}
        }
    }

    fn id(&self) -> u32 {
        match self {
            Packet::ClanKick { .. } => Packet::CLAN_KICK_ID,
            Packet::ClanInvite { .. } => Packet::CLAN_INVITE_ID,
            Packet::ClientHeartBeat => Packet::CLIENT_HEART_BEAT_ID,
            Packet::ClientLogin { .. } => Packet::CLIENT_LOGIN_ID,
            Packet::ClientLogout => Packet::CLIENT_LOGOUT_ID,
            Packet::ClientMessagePopup { .. } => Packet::CLIENT_MESSAGE_POPUP_ID,
            Packet::ClientRequest { .. } => Packet::CLIENT_REQUEST_ID,
            Packet::CloudConnectionStatus { .. } => Packet::CLOUD_CONNECTION_STATUS_ID,
            Packet::CloudDisconnected { .. } => Packet::CLOUD_DISCONNECTED_ID,
            Packet::CloudHeartBeat => Packet::CLOUD_HEART_BEAT_ID,
            Packet::EditMood { .. } => Packet::EDIT_MOOD_ID,
            Packet::FeatureFlags { .. } => Packet::FEATURE_FLAGS_ID,
            Packet::FriendPoke { .. } => Packet::FRIEND_POKE_ID,
            Packet::NotificationFromCloud { .. } => Packet::NOTIFICATION_FROM_CLOUD_ID,
            Packet::PlayerRandomDrop { .. } => Packet::PLAYER_RANDOM_DROP_ID,
            Packet::PunishPlayer { .. } => Packet::PUNISH_PLAYER_ID,
            Packet::RequestedPlayerData { .. } => Packet::REQUESTED_PLAYER_DATA_ID,
            Packet::RequestedPlayerDataSet { .. } => Packet::REQUESTED_PLAYER_DATA_SET_ID,
        }
    }
}
