#[derive(Clone, Default)]
pub struct State {
    pub adapters: Vec<Adapter>,
    pub devices: Vec<Device>,
}

#[derive(Clone)]
pub struct Adapter {
    pub name: String,
    pub powered: bool,
}

#[derive(Clone)]
pub struct Device {
    pub addr: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    pub battery: Option<u8>,
}

#[derive(Clone)]
pub enum Event {
    Adapter { id: String, event: AdapterEvent },
    Device { id: String, event: DeviceEvent },
}

#[derive(Clone)]
pub enum AdapterEvent {
    /// A Bluetooth adapter is added to the system.
    Added,
    /// A Bluetooth adapter is removed from the system.
    Removed,
    /// A Bluetooth adapter has been powered or unpowered.
    Power(bool),
}

#[derive(Clone)]
pub enum DeviceEvent {
    // Device was added to an adapter with a given ID
    Added(String),
    // Device was removed from an adapter with a given ID
    Removed(String),
    // Device was given a name
    Named(String),
    // Device was paired/unpaired
    Pair(bool),
    // Device was connected/disconnected
    Connect(bool),
    // Device battery level changed
    Battery(u8),
}

#[derive(Clone)]
pub enum Action {
    Power { id: Option<String>, state: bool },
}
