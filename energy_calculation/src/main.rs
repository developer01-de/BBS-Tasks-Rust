use clap::{Parser, value_parser};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(long, value_parser = value_parser!(u32).range(0..=24))]
    ///hours per day
    hours: u32,

    #[arg(short, long, value_parser = value_parser!(f32))]
    ///electrical power
    power: f32,

    #[arg(short, long, value_parser = value_parser!(u32).range(0..=365))]
    ///days per year
    days: u32,

}


fn main() {
    let args = Args::parse();
    calculate_consumption(args.hours as f32, args.power, args.days as f32);
}

fn calculate_consumption(hours: f32, energy: f32, time: f32) {
    let consumption: f32 = energy * hours * time;
    println!("The energy consumption is: {}, with a runtime of: {} per day, {} days per year.", consumption,
        hours, time);
}
