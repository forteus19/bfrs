use std::{
    collections::{HashMap, HashSet},
    time::SystemTime,
};

use bytes::{Buf, BytesMut};
use enum_ordinalize::Ordinalize;
use uuid::Uuid;

use crate::{
    buf::{PacketBuf, PacketBufMut},
    common::{PunishmentType, SearchGame, SearchRegion},
};

#[repr(u8)]
#[derive(Debug, Eq, Ordinalize, PartialEq)]
pub enum PlayerDataContextType {
    PlayerRequest,
    ServerRequest,
}

#[derive(Debug)]
pub struct PlayerDataContext {
    pub is_self: bool,
    pub context_type: PlayerDataContextType,
}

impl PlayerDataContext {
    pub(crate) fn from_bytes(buf: &mut BytesMut) -> Self {
        let is_self = buf.get_bool();
        let context_type = buf.get_ordinal();
        Self {
            is_self,
            context_type,
        }
    }

    pub(crate) fn put_bytes(&self, buf: &mut BytesMut) {
        buf.put_bool(&self.is_self);
        buf.put_ordinal(&self.context_type);
    }
}

#[derive(Debug)]
pub struct PlayerCloudData {
    pub username: String,
    pub exp: i32,
    pub trophies: i32,
    pub prestige_level: i32,
    pub match_karma: i32,
    pub total_games: i32,
    pub time_played: i32,
    pub completed_bootcamp: bool,
    pub kills: i32,
    pub assists: i32,
    pub deaths: i32,
    pub back_stabs: i32,
    pub cases_opened: i32,
    pub kill_streak: i32,
    pub death_streak: i32,
    pub infected_rounds_won: i32,
    pub infected_matches_won: i32,
    pub bot_kills: i32,
    pub infected_kills: i32,
    pub vehicle_kills: i32,
    pub head_shots: i32,
    pub first_bloods: i32,
    pub fire_kills: i32,
    pub no_scopes: i32,
    pub clan_id: Option<Uuid>,
    pub mood: Option<String>,
    pub achievements: Vec<i32>,
    pub class_exp: HashMap<i32, i32>,
    pub group: Option<PlayerGroup>,
    pub party: Option<Party>,
    pub punishments: Option<Vec<Punishment>>,
}

impl PlayerCloudData {
    pub fn from_bytes(buf: &mut BytesMut, context: &PlayerDataContext) -> Self {
        let username = buf.get_string();
        let exp = buf.get_i32();
        let trophies = buf.get_i32();
        let prestige_level = buf.get_i32();
        let match_karma = buf.get_i32();
        let total_games = buf.get_i32();
        let time_played = buf.get_i32();
        let completed_bootcamp = buf.get_bool();
        let kills = buf.get_i32();
        let assists = buf.get_i32();
        let deaths = buf.get_i32();
        let back_stabs = buf.get_i32();
        let cases_opened = buf.get_i32();
        let kill_streak = buf.get_i32();
        let death_streak = buf.get_i32();
        let infected_rounds_won = buf.get_i32();
        let infected_matches_won = buf.get_i32();
        let bot_kills = buf.get_i32();
        let infected_kills = buf.get_i32();
        let vehicle_kills = buf.get_i32();
        let head_shots = buf.get_i32();
        let first_bloods = buf.get_i32();
        let fire_kills = buf.get_i32();
        let no_scopes = buf.get_i32();
        let clan_id = buf.get_option(BytesMut::get_uuid);
        let mood = buf.get_option(BytesMut::get_string);
        let achievements = buf.get_vec(BytesMut::get_i32);
        let class_exp = buf.get_hash_map(BytesMut::get_i32, BytesMut::get_i32);
        let group = buf.get_option(PlayerGroup::from_bytes);
        let party = if context.is_self && buf.get_bool() {
            Some(Party::from_bytes(buf))
        } else {
            None
        };
        let punishments =
            if context.context_type == PlayerDataContextType::ServerRequest || context.is_self {
                Some(buf.get_vec(Punishment::from_bytes))
            } else {
                None
            };
        Self {
            username,
            exp,
            trophies,
            prestige_level,
            match_karma,
            total_games,
            time_played,
            completed_bootcamp,
            kills,
            assists,
            deaths,
            back_stabs,
            cases_opened,
            kill_streak,
            death_streak,
            infected_rounds_won,
            infected_matches_won,
            bot_kills,
            infected_kills,
            vehicle_kills,
            head_shots,
            first_bloods,
            fire_kills,
            no_scopes,
            clan_id,
            mood,
            achievements,
            class_exp,
            group,
            party,
            punishments,
        }
    }
}

#[derive(Debug)]
pub struct PlayerGroup {
    pub name: String,
    pub tag: String,
    pub color: u32,
    pub permissions: Vec<String>,
    pub discord_role_id: i64,
}

impl PlayerGroup {
    fn from_bytes(buf: &mut BytesMut) -> Self {
        let name = buf.get_string();
        let tag = buf.get_string();
        let color = buf.get_u32();
        let permissions = buf.get_vec(BytesMut::get_string);
        let discord_role_id = buf.get_i64();
        Self {
            name,
            tag,
            color,
            permissions,
            discord_role_id,
        }
    }
}

#[derive(Debug)]
pub struct Party {
    pub id: Uuid,
    pub host: Uuid,
    pub join_secret: String,
    pub members: HashSet<Uuid>,
    pub searching: bool,
    pub game: SearchGame,
    pub region: SearchRegion,
}

impl Party {
    fn from_bytes(buf: &mut BytesMut) -> Self {
        let id = buf.get_uuid();
        let host = buf.get_uuid();
        let join_secret = buf.get_string();
        let members = buf.get_hash_set(BytesMut::get_uuid);
        let searching = buf.get_bool();
        let game = buf.get_ordinal();
        let region = buf.get_ordinal();
        Self {
            id,
            host,
            join_secret,
            members,
            searching,
            game,
            region,
        }
    }
}

#[derive(Debug)]
pub struct Punishment {
    pub id: Uuid,
    pub reason: String,
    pub created: SystemTime,
    pub ending: SystemTime,
    pub punishment_type: PunishmentType,
    pub closed: bool,
    pub issuer: Uuid,
}

impl Punishment {
    fn from_bytes(buf: &mut BytesMut) -> Self {
        let id = buf.get_uuid();
        let reason = buf.get_string();
        let created = buf.get_java_date();
        let ending = buf.get_java_date();
        let punishment_type = buf.get_ordinal();
        let closed = buf.get_bool();
        let issuer = buf.get_uuid();
        Self {
            id,
            reason,
            created,
            ending,
            punishment_type,
            closed,
            issuer,
        }
    }
}
