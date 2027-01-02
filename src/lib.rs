pub mod funtor;
pub mod moix;
pub mod nobit;

pub fn exit_error(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(0)
}
