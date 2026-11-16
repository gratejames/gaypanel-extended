pub mod clock;
pub mod mpris;
pub mod system;
pub mod tray;
pub mod workspaces;

use super::*;

pub fn bind() {
    clock::ClockWidget::static_type();
    mpris::MprisWidget::static_type();
    tray::SystemTrayWidget::static_type();
    workspaces::WorkspacesWidget::static_type();
    system::ControlCenter::static_type();
}
