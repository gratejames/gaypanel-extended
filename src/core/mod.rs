pub mod dbus;
pub mod system;
pub mod wayland;

use std::sync::LazyLock;

use tokio::runtime::Runtime;

pub static RUNTIME: LazyLock<Runtime> = LazyLock::new(|| Runtime::new().unwrap());

// #[macro_export]
// macro_rules! module {
//     (
//         state($e: ident): $state: expr,
//         act($wah: ident): $act: expr,
//         init(): $init: expr,
//     ) => {};
// }
