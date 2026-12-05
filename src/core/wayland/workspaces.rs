use std::{cmp::Ordering, sync::RwLock};

use smithay_client_toolkit::workspace_manager::*;
use wayland_client::{Connection, QueueHandle};
use wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;

use crate::wayland_senders;

// Cache workspace lists. Solves race condition of widgets/listeners being created after workspace events, albeit cursed.
pub static INFOS_CACHE: RwLock<Vec<(WorkspaceInfo, Option<String>)>> = RwLock::new(Vec::new());

pub enum Event {
    /// A workspace was created.
    Create,
    /// A workspace was destroyed.
    Remove,
    /// Workspace metadata was updated.
    Update(Vec<(WorkspaceInfo, Option<String>)>),
}

fn infos(state: &super::State) -> Vec<(WorkspaceInfo, Option<String>)> {
    let mut infos = state
        .workspace_manager
        .groups()
        .iter()
        .flat_map(|group| {
            let info = state.workspace_manager.info_group(group).unwrap();
            info.workspaces
                .iter()
                .flat_map(|w| {
                    if let Some(w_info) = state.workspace_manager.info(w) {
                        Some((
                            w_info,
                            if !info.outputs.is_empty() {
                                state.output_state.info(&info.outputs[0]).unwrap().name
                            } else {
                                Some("wa".to_string())
                            },
                        ))
                    } else {
                        None
                    }
                })
                .collect::<Vec<(WorkspaceInfo, Option<String>)>>()
        })
        .collect::<Vec<(WorkspaceInfo, Option<String>)>>();
    // TODO configure sort order e.g. https://github.com/Alexays/Waybar/wiki/Module:-Workspaces
    infos.sort_by(|a, b| {
        let ref a = a.0;
        let ref b = b.0;
        let a_int = a.name.parse::<i32>();
        let b_int = b.name.parse::<i32>();
        if (a_int.is_ok() && b_int.is_ok()) {
            return a_int.unwrap().cmp(&b_int.unwrap());
        } else if (a_int.is_ok() == b_int.is_ok()) {
            let mut idx = 0;
            while a.coordinates.len() > idx && b.coordinates.len() > idx {
                match a.coordinates[idx].cmp(&b.coordinates[idx]) {
                    Ordering::Equal => idx += 1,
                    ordering => return ordering,
                }
            }
            return a.name.cmp(&b.name);
        } else {
            // Swap these to change the priority between text and numbers
            return if a_int.is_ok() {
                Ordering::Less
            } else {
                Ordering::Greater
            };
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

pub fn is_urgent(info: &WorkspaceInfo) -> bool {
    if let Some(wayland_client::WEnum::Value(state)) = info.state
        && state.bits() & 0b010 != 0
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
        for tx in senders.iter() {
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
        for tx in senders.iter() {
            tx.send_blocking(Event::Remove).unwrap();
        }
    }

    fn new_group(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _group_handle: wayland_protocols::ext::workspace::v1::client::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
    ) {
    }

    fn update_group(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _group_handle: wayland_protocols::ext::workspace::v1::client::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
    ) {
    }

    fn group_removed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _group_handle: wayland_protocols::ext::workspace::v1::client::ext_workspace_group_handle_v1::ExtWorkspaceGroupHandleV1,
    ) {
    }

    fn done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>) {
        let senders = senders().read().unwrap().clone();
        let infos = infos(self);
        for tx in senders.iter() {
            tx.send_blocking(Event::Update(infos.clone())).unwrap();
        }
        // Cache workspaces list
        *INFOS_CACHE.write().unwrap() = infos;
    }
}
