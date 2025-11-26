use std::process;

mod envctl;
mod shell;

fn main() {
    if let Err(e) = envctl::envctl_main() {
        eprint!("[Envctrl Error] {e}");
        process::exit(-1);
    }
}
