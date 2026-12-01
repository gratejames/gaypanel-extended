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
