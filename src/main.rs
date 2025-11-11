use std::process;

mod envctl;

fn main() {
    if let Err(e) = envctl::envctl_main() {
        eprint!("envctrl error {e}");
        process::exit(-1);
    }
}
