use clap::{Parser, value_parser};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, value_parser = value_parser!(u32))]
    ///capital
    capital: u32,

    #[arg(short, long, value_parser = value_parser!(f32))]
    ///interest rate
    irate: f32,

    #[arg(short, long, value_parser = value_parser!(u32), default_value_t = 1)]
    ///runtime
    runtime: u32,

}
fn main() {
   let args = Args::parse();
   calculate_interests(args.capital as f32, args.irate, args.runtime as f32);
}

fn calculate_interests(cap: f32, rate: f32, time: f32) {
    let interests: f32 = cap * (rate / 100f32) * time;
    println!("The capital {} with a rate of {} in {} years, has {} of interests.", cap, rate, time,
    interests);
    println!("Interests per year: {}", interests / 10f32);
}
