use async_channel::Receiver;
use mpris::{DBusError, Metadata, PlaybackStatus, Player, PlayerFinder};

pub enum Event {
    MprisEvent(mpris::Event),
    Created(PlaybackStatus, Option<Metadata>),
    Destroyed,
}

pub fn run() -> Receiver<Event> {
    // Sender/receiver for listening for MPRIS events
    let (listen_tx, listen_rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let player_finder = PlayerFinder::new().expect("[fatal] MPRIS D-Bus connection failed!");
        while let Ok(player) = active_player(&player_finder) {
            let mut events = player
                .events()
                .expect("[fatal] MPRIS D-Bus could not read player events!");
            listen_tx
                .send_blocking(Event::Created(
                    player.get_playback_status().unwrap(),
                    player.get_metadata().ok(),
                ))
                .unwrap();
            while let Some(Ok(event)) = events.next() {
                listen_tx.send_blocking(Event::MprisEvent(event)).unwrap();
            }
            listen_tx.send_blocking(Event::Destroyed).unwrap();
        }
    });
    return listen_rx;
}

/// Returns an active player -- the first playing player, then the first paused player.
/// If there are no players, like, at all, this blocks until a player is found.
pub fn active_player(finder: &PlayerFinder) -> Result<Player, DBusError> {
    match finder.find_active() {
        Err(mpris::FindingError::DBusError(err @ DBusError::EnumParseError(_))) => Err(err),
        Err(mpris::FindingError::DBusError(err @ DBusError::TypeMismatchError(_))) => Err(err),
        Err(mpris::FindingError::DBusError(err @ DBusError::Miscellaneous(_))) => Err(err),
        Err(_) => loop {
            if let Ok(player) = finder.iter_players().unwrap().next().unwrap() {
                return Ok(player);
            }
        },
        Ok(player) => Ok(player),
    }
}
