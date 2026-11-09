use std::str::FromStr;

use arg::Args;

#[derive(Debug, Clone)]
pub enum ColorScheme {
    Light,
    Dark,
    System,
}

#[derive(Args, Debug, Clone)]
pub struct GaypanelArgs {
    #[arg(long, default_value = "ColorScheme::System")]
    ///Force a light or dark colorscheme, or use the system one.
    pub scheme: ColorScheme,

    #[arg(
        long,
        default_value = r#"format!("{}/.config/gaypanel", std::env::var("HOME").unwrap())"#
    )]
    ///Specify a path for the config directory, which contains a style CSS file and a list of bars.
    pub config: String,
    ///Specify a GTK application ID. Useful for spawning multiple instances. Default is ca.potatoe.Gaypanel
    #[arg(long, default_value = r#"format!("ca.potatoe.Gaypanel")"#)]
    pub app_id: String,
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
