#[macro_export]
macro_rules! cross_println {
    () => {
        crossterm::execute!(
            std::io::stdout(),
            crossterm::style::Print("\r\n")
        ).unwrap();
    };
    ($fmt:expr $(, $($arg:tt)*)?)  => {
        crossterm::execute!(
            std::io::stdout(),
            crossterm::style::Print(core::format_args!(concat!($fmt, "\r\n") $(, $($arg)*)?))
        ).unwrap();
    }
}