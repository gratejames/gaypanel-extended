use async_channel::{Receiver, Sender};
use mpris::{DBusError, Metadata, PlaybackStatus, Player, PlayerFinder};

pub enum Event {
    MprisEvent(mpris::Event),
    Created(PlaybackStatus, Option<Metadata>),
    Destroyed,
}

pub enum Action {
    PlayPause,
    Active(String),
}

pub fn run() -> (Receiver<Event>, Sender<Action>) {
    let sender = actions();
    let listener = listen(sender.clone());
    (listener, sender)
}

/// Listen for MPRIS events
fn listen(action_sender: Sender<Action>) -> Receiver<Event> {
    let (listen_tx, listen_rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let player_finder = PlayerFinder::new().expect("[fatal] MPRIS D-Bus connection failed!");
        while let Ok(player) = active_player(&player_finder) {
            let mut events = player
                .events()
                .expect("[fatal] MPRIS D-Bus could not read player events!");
            action_sender
                .send_blocking(Action::Active(player.identity().to_string()))
                .unwrap();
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
    listen_rx
}

/// Listen for actions
fn actions() -> Sender<Action> {
    let (action_tx, action_rx) = async_channel::unbounded();
    std::thread::spawn(move || {
        let player_finder = PlayerFinder::new().expect("[fatal] MPRIS D-Bus connection failed!");
        let mut active_id = String::new();
        while let Ok(action) = action_rx.recv_blocking() {
            match action {
                Action::Active(active) => active_id = active,
                Action::PlayPause => {
                    if let Ok(player) = player_finder.find_by_name(&active_id) {
                        player.play_pause().expect("[fatal] MPRIS playpause failed");
                    }
                }
            }
        }
    });
    action_tx
}

/// Returns an active player -- the first playing player, then the first paused player.
/// If there are no players, like, at all, this blocks until a player is found.
fn active_player(finder: &PlayerFinder) -> Result<Player, DBusError> {
    match finder.find_active() {
        Err(mpris::FindingError::DBusError(err @ DBusError::EnumParseError(_))) => Err(err),
        Err(mpris::FindingError::DBusError(err @ DBusError::TypeMismatchError(_))) => Err(err),
        Err(mpris::FindingError::DBusError(err @ DBusError::Miscellaneous(_))) => Err(err),
        Err(_) => loop {
            match finder.iter_players().unwrap().next() {
                None => continue,
                Some(res) => if let Ok(player) = res {
                    return Ok(player);
                },
            };
        },
        Ok(player) => Ok(player),
    }
}
