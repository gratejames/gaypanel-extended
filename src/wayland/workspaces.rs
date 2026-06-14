use smithay_client_toolkit::workspace_manager::*;
use wayland_client::{Connection, QueueHandle};
use wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;

use crate::wayland_senders;

pub enum Event {
    /// A workspace was created or destroyed.
    Modify(Vec<WorkspaceInfo>),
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
    infos.sort_by(|a, b| a.coordinates[4].cmp(&b.coordinates[4]));
    infos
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
        let infos = infos(&self);
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Modify(infos.clone())).unwrap();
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
        let infos = infos(&self);
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Modify(infos.clone())).unwrap();
        }
    }

    fn done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>) {
        let senders = senders().read().unwrap().clone();
        let infos = infos(&self);
        for ref tx in senders.iter() {
            tx.send_blocking(Event::Update(infos.clone())).unwrap();
        }
    }
}
