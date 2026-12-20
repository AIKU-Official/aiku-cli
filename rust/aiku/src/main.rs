fn main() {
    let code = aiku::cli::run(std::env::args_os().collect());
    std::process::exit(code);
}
