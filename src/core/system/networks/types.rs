#[derive(Clone, Debug, Default)]
pub struct State {
    pub devices: Vec<Device>,
    pub networks: Vec<Network>,
}

#[derive(Clone, Debug)]
pub enum Event {
    Devices(Vec<Device>),
    Networks(Vec<Network>),
}

#[derive(Clone, Debug)]
pub enum Action {
    Scan,
    /// Sets (all) radio devices to be enabled/disabled
    Radio(bool),
}

#[derive(Clone, Debug)]
pub enum DeviceState {
    Disabled,
    Enabled,
    Loading,
    Active,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub state: DeviceState,
    pub name: String,
    pub radio: bool,
}

#[derive(Clone, Debug)]
pub enum NetworkKind {
    Wireless {
        ssid: String,
        band: u32,
        strength: Option<u8>,
        //security: nmrs::SecurityFeatures,
    },
    Wired {
        id: String,
    },
}

#[derive(Debug, Clone)]
pub enum NetworkIdentity {
    Known { uuid: String, active: bool },
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Network {
    pub kind: NetworkKind,
    pub ident: NetworkIdentity,
}
