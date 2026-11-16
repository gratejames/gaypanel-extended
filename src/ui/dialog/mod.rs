pub mod base;
pub mod impls;

use super::*;

pub fn bind() {
    base::ShellDialog::static_type();
    impls::launcher::Launcher::static_type();
}
