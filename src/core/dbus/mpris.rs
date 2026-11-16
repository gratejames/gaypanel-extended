use std::sync::LazyLock;

use doobs_mpris::{
    Enumerator, MediaPlayer, Player,
    types::{
        Metadata,
        PlaybackStatus::{self, Playing},
    },
};
use futures::{future::abortable, join, prelude::*};
use tokio::sync::{
    Mutex,
    broadcast::{self, Receiver, Sender},
};
use zbus::names::OwnedBusName;

use crate::core::RUNTIME;

static BUS: LazyLock<Sender<Event>> = LazyLock::new(|| {
    let (tx, rx) = broadcast::channel(32);
    drop(rx);
    tx
});
static ACTIONS: LazyLock<(
    async_channel::Sender<Action>,
    async_channel::Receiver<Action>,
)> = LazyLock::new(|| async_channel::unbounded::<Action>());

// Caches the active player
static ACTIVE: LazyLock<Mutex<Option<Player>>> = LazyLock::new(|| Default::default());

#[derive(Clone)]
pub enum Event {
    Play,
    Pause,
    Stop,
    Created,
    Destroyed,
    Metadata(Metadata),
}

#[derive(Clone)]
pub enum Action {
    PlayPause,
}

pub fn init() {
    RUNTIME.spawn(async move {
        if let Ok(connection) = zbus::Connection::session().await
            && let Ok(enumerator) = Enumerator::new(&connection).await
            && let Ok(mut stream) = enumerator.receive_changes().await
        {
            let mut async_handle =
                check_listen(&connection, &enumerator, ACTIONS.1.clone(), BUS.clone()).await;
            while stream.next().await.is_some() {
                if let Some(handle) = async_handle {
                    handle.0.abort();
                    handle.1.abort();
                    let _ = BUS.send(Event::Destroyed);
                }
                async_handle =
                    check_listen(&connection, &enumerator, ACTIONS.1.clone(), BUS.clone()).await;
            }
        }
    });
}

pub fn rx() -> Receiver<Event> {
    BUS.subscribe()
}

pub fn tx() -> async_channel::Sender<Action> {
    ACTIONS.0.clone()
}

/// Checks for an active player and then listens to it (or not)
async fn check_listen(
    conn: &zbus::Connection,
    enumerator: &Enumerator,
    action_rx: async_channel::Receiver<Action>,
    listen_tx: Sender<Event>,
) -> Option<(stream::AbortHandle, stream::AbortHandle)> {
    if let Ok(players) = enumerator.players().await
        && let Some(playing) = get_active(conn, players).await
    {
        ACTIVE.lock().await.replace(playing.1.clone());
        let sender = {
            let playing = playing.clone();
            abortable(async move {
                listen_player(playing.1, listen_tx).await;
            })
        };
        let receiver = abortable(async move {
            while let Ok(action) = action_rx.recv().await {
                match action {
                    Action::PlayPause => playing.1.play_pause().await.unwrap(),
                }
            }
        });
        tokio::spawn(sender.0);
        tokio::spawn(receiver.0);
        Some((sender.1, receiver.1))
    } else {
        *ACTIVE.lock().await = None;
        None
    }
}

/// Gets the active player
async fn get_active(
    conn: &zbus::Connection,
    players: Vec<OwnedBusName>,
) -> Option<(MediaPlayer, Player)> {
    // Gets the first playing player, or the first player
    let mut first = None;
    for name in players {
        if let Ok(media_player) = MediaPlayer::new(conn, name).await
            && let Ok(player) = media_player.player().await
        {
            if first.is_none() {
                first = Some((media_player.clone(), player.clone()));
            }
            if player.playback_status().await.unwrap() == Playing {
                return Some((media_player, player));
            }
        }
    }
    // Else gets the first player
    first
}

/// Listens for events on a player
async fn listen_player(player: Player, listen_tx: Sender<Event>) {
    // Get immediate info
    let _ = listen_tx.send(Event::Created);
    let _ = listen_tx.send(match player.playback_status().await {
        Ok(PlaybackStatus::Paused) => Event::Pause,
        Ok(PlaybackStatus::Playing) => Event::Play,
        _ => Event::Stop,
    });
    if let Ok(metadata) = player.metadata().await {
        let _ = listen_tx.send(Event::Metadata(metadata));
    }
    // Listen for events...
    let (playback, metadata) = join!(
        player.receive_playback_status_changed(),
        player.receive_metadata_changed()
    );
    futures::pin_mut!(playback);
    futures::pin_mut!(metadata);
    loop {
        let _ = match future::select(playback.next(), metadata.next()).await {
            future::Either::Left((Some(playback), _)) => {
                listen_tx.send(match playback.get().await {
                    Ok(PlaybackStatus::Paused) => Event::Pause,
                    Ok(PlaybackStatus::Playing) => Event::Play,
                    _ => Event::Stop,
                })
            }
            future::Either::Right((Some(metadata), _)) => {
                listen_tx.send(Event::Metadata(metadata.get().await.unwrap()))
            }
            _ => break,
        };
    }
}

/// Returns a cache of events from the active player
pub async fn cache() -> Vec<Event> {
    let mut events = vec![];
    if let Some(ref player) = *ACTIVE.lock().await {
        events.push(Event::Created);
        events.push(match player.playback_status().await {
            Ok(PlaybackStatus::Paused) => Event::Pause,
            Ok(PlaybackStatus::Playing) => Event::Play,
            _ => Event::Stop,
        });
        if let Ok(metadata) = player.metadata().await {
            events.push(Event::Metadata(metadata));
        }
    }
    events
}
