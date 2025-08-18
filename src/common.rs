use enum_ordinalize::Ordinalize;

#[repr(u8)]
#[derive(Debug, Eq, Hash, Ordinalize, PartialEq)]
pub enum ConnectionStatus {
    ConnectedNotVerified,
    ConnectedVerified,
    Closed,
}

#[repr(u8)]
#[derive(Debug, Eq, Hash, Ordinalize, PartialEq)]
pub enum PunishmentType {
    Mute,
    Warning,
    CompetitiveBan,
    MatchMakingBan,
    CloudBan,
}

#[repr(u8)]
#[derive(Debug, Eq, Hash, Ordinalize, PartialEq)]
pub enum RequestType {
    None,
    PlayerData,
    PlayerInventory,
    CloudStats,
    PlayerInventoryDefaults,
    PlayerInventoryShowcase,
    PlayerFriends,
    Events,
    ClanData,
    PlayerChallenges,
    PlayerStatus,
}

#[repr(u8)]
#[derive(Debug, Eq, Hash, Ordinalize, PartialEq)]
pub enum SearchGame {
    Bootcamp,
    Domination,
    Conquest,
    TeamDeathmatch,
    GunGame,
    FreeForAll,
    Infected,
    SurvivalGames,
    TroubleTown,
    Defusal,
    MovieStudio,
    Campaign,
}

#[repr(u8)]
#[derive(Debug, Eq, Hash, Ordinalize, PartialEq)]
pub enum SearchRegion {
    All,
    Europe,
    UnitedStates,
}
