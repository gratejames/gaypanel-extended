use async_channel::{Receiver, Sender};
use doobs_mpris::{
    Enumerator, MediaPlayer, Player,
    types::{
        Metadata,
        PlaybackStatus::{self, Playing},
    },
};
use futures::{future::abortable, join, prelude::*};
use zbus::names::OwnedBusName;

pub enum Event {
    Play,
    Pause,
    Stop,
    Created,
    Destroyed,
    Metadata(Metadata),
}

pub enum Action {
    PlayPause,
}

pub fn run() -> (Receiver<Event>, Sender<Action>) {
    let (action_tx, action_rx) = async_channel::unbounded::<Action>();
    let (listen_tx, listen_rx) = async_channel::unbounded::<Event>();

    crate::system::runtime().spawn(async move {
        if let Ok(connection) = zbus::Connection::session().await
            && let Ok(enumerator) = Enumerator::new(&connection).await
            && let Ok(mut stream) = enumerator.receive_changes().await
        {
            let mut async_handle = check_listen(
                &connection,
                &enumerator,
                action_rx.clone(),
                listen_tx.clone(),
            )
            .await;
            while let Some(_) = stream.next().await {
                if let Some(handle) = async_handle {
                    handle.0.abort();
                    handle.1.abort();
                    listen_tx.send(Event::Destroyed).await.unwrap();
                }
                async_handle = check_listen(
                    &connection,
                    &enumerator,
                    action_rx.clone(),
                    listen_tx.clone(),
                )
                .await;
            }
        }
    });

    (listen_rx, action_tx)
}

/// Checks for an active player and then listens to it (or not)
async fn check_listen(
    conn: &zbus::Connection,
    enumerator: &Enumerator,
    action_rx: Receiver<Action>,
    listen_tx: Sender<Event>,
) -> Option<(stream::AbortHandle, stream::AbortHandle)> {
    if let Ok(players) = enumerator.players().await
        && let Some(playing) = get_active(&conn, players).await
    {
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
    listen_tx.send(Event::Created).await.unwrap();
    listen_tx
        .send(match player.playback_status().await {
            Ok(PlaybackStatus::Paused) => Event::Pause,
            Ok(PlaybackStatus::Playing) => Event::Play,
            _ => Event::Stop,
        })
        .await
        .unwrap();
    if let Ok(metadata) = player.metadata().await {
        listen_tx.send(Event::Metadata(metadata)).await.unwrap();
    }
    // Listen for events...
    let (playback, metadata) = join!(
        player.receive_playback_status_changed(),
        player.receive_metadata_changed()
    );
    futures::pin_mut!(playback);
    futures::pin_mut!(metadata);
    loop {
        match future::select(playback.next(), metadata.next()).await {
            future::Either::Left((Some(playback), _)) => listen_tx
                .send(match playback.get().await {
                    Ok(PlaybackStatus::Paused) => Event::Pause,
                    Ok(PlaybackStatus::Playing) => Event::Play,
                    _ => Event::Stop,
                })
                .await
                .unwrap(),
            future::Either::Right((Some(metadata), _)) => listen_tx
                .send(Event::Metadata(metadata.get().await.unwrap()))
                .await
                .unwrap(),
            _ => break,
        }
    }
}
