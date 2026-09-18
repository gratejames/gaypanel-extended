use std::str::FromStr;

use arg::Args;

#[derive(Debug)]
pub enum ColorScheme {
    Light,
    Dark,
    System,
}

#[derive(Args, Debug)]
pub struct GaypanelArgs {
    #[arg(long, default_value = "ColorScheme::System")]
    ///Force a light or dark colorscheme, or use the system one.
    pub scheme: ColorScheme,
}

impl FromStr for ColorScheme {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "light" => Ok(ColorScheme::Light),
            "dark" => Ok(ColorScheme::Dark),
            "system" => Ok(ColorScheme::System),
            _ => Err(()),
        }
    }
}
