use nyc_taxi_fare::cli;

fn main() {
    let args = cli::parse_args().unwrap_or_else(|err| err.exit());

    cli::execute_command(args);
}
