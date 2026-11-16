pub static LOG_DOMAIN: &'static str = "Shell";

#[macro_export]
macro_rules! warn {
    ($format:literal $(,$arg:expr)* $(,)?) => {
        gtk::glib::g_log!(
            crate::log::LOG_DOMAIN,
            gtk::glib::LogLevel::Warning,
            $format
        )
    };
}

#[macro_export]
macro_rules! error {
    ($format:literal $(,$arg:expr)* $(,)?) => {
        gtk::glib::g_log!(crate::log::LOG_DOMAIN, gtk::glib::LogLevel::Error, $format)
    };
}

#[macro_export]
macro_rules! info {
    ($format:literal $(,$arg:expr)* $(,)?) => {
        gtk::glib::g_log!(
            crate::log::LOG_DOMAIN,
            gtk::glib::LogLevel::Message,
            $format
        )
    };
}
