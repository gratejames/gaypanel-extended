use std::{cmp::Ordering, sync::RwLock};

use smithay_client_toolkit::workspace_manager::*;
use wayland_client::{Connection, QueueHandle};
use wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;

use crate::wayland_senders;

// Cache workspace lists. Solves race condition of widgets/listeners being created after workspace events, albeit cursed.
pub static INFOS_CACHE: RwLock<Vec<WorkspaceInfo>> = RwLock::new(Vec::new());

pub enum Event {
    /// A workspace was created.
    Create,
    /// A workspace was destroyed.
    Remove,
    /// Workspace metadata was updated.
    Update(Vec<WorkspaceInfo>),
}

fn infos(state: &super::State) -> Vec<WorkspaceInfo> {
    let mut infos = state
        .workspace_manager
        .workspaces()
        .iter()
        .flat_map(|w| state.workspace_manager.info(&w))
        .collect::<Vec<WorkspaceInfo>>();
    infos.sort_by(|a, b| {
        if a.coordinates.len() >= 5 && b.coordinates.len() >= 5 {
            a.coordinates[4].cmp(&b.coordinates[4])
        } else {
            Ordering::Equal
        }
    });
    infos
}

pub fn is_active(info: &WorkspaceInfo) -> bool {
    if let Some(wayland_client::WEnum::Value(state)) = info.state
        && state.bits() & 1 != 0
    {
        true
    } else {
        false
    }
}

pub fn is_hidden(info: &WorkspaceInfo) -> bool {
    if let Some(wayland_client::WEnum::Value(state)) = info.state
        && state.bits() & 0b100 != 0
    {
        true
    } else {
        false
    }
}

wayland_senders!(Event);

impl WorkspaceHandler for super::State {
    fn ext_workspace_state(&mut self) -> &mut WorkspaceManager {
        &mut self.workspace_manager
    }

    fn new_workspace(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _workspace_handle: wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1::ExtWorkspaceHandleV1,
    ) {
        let senders = senders().read().unwrap().clone();
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Create).unwrap();
        }
    }

    fn update_workspace(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _workspace_handle: ext_workspace_handle_v1::ExtWorkspaceHandleV1,
    ) {
    }

    fn workspace_removed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _workspace_handle: wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1::ExtWorkspaceHandleV1,
    ) {
        let senders = senders().read().unwrap().clone();
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Remove).unwrap();
        }
    }

    fn done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>) {
        let senders = senders().read().unwrap().clone();
        let infos = infos(&self);
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Update(infos.clone())).unwrap();
        }
        // Cache workspaces list
        *INFOS_CACHE.write().unwrap() = infos;
    }
}
