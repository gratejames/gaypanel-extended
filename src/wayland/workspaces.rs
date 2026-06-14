use smithay_client_toolkit::workspace_manager::*;
use wayland_client::{Connection, QueueHandle};
use wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;

fn print_all(state: &super::State) {
    let mut infos = state
        .workspace_manager
        .workspaces()
        .iter()
        .flat_map(|w| state.workspace_manager.info(&w))
        .collect::<Vec<WorkspaceInfo>>();
    infos.sort_by(|a, b| a.coordinates[4].cmp(&b.coordinates[4]));
    infos.iter().for_each(|info| {
        if let Some(wayland_client::WEnum::Value(state)) = info.state
            && !state.is_empty()
        {
            print!("[{}] ", info.name);
        } else {
            print!("{} ", info.name);
        }
    });
    println!();
}

// TODO replace println statements, obviously..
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
        println!("New workspace...");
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
        println!("Workspace removed...");
    }

    fn done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>) {
        print_all(&self);
    }
}
