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
