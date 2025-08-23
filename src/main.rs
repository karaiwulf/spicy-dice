use clap::Parser;
use rand::Rng;
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
  /// The number of times to make rolls with given settings
  #[arg(short = 't', long, value_name = "HANDS", default_value = "1")]
  hands: u64,
  /// The number of dice to roll
  #[arg(short, long, value_name = "DICE", default_value = "1")]
  num: u64,
  /// Rolls with advantage
  #[arg(short, long)]
  advantage: bool,
  /// Rolls with disadvantage
  #[arg(short = 'i', long)]
  disadvantage: bool,
  /// The number of faces the dice has
  #[arg(short = 'd', long, default_value = "20", value_name = "FACES")]
  faces: u64,
  /// Sums the rolls at the end
  #[arg(short = 's', long)]
  sum: bool,
  /// be verbose
  #[arg(short, long)]
  verbose: bool,
}
#[inline]
fn roll(faces: u64) -> u64 {
  rand::rng().random_range(1..=faces)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
  let args = Args::parse();
  if args.advantage && args.disadvantage {
    panic!(
      "Cannot specify advantage and disadvantage at the same time!\nPlease see --help"
    );
  }
  for h in 0..args.hands {
    if args.hands != 1 {
      println!("Hand: {}", h + 1);
    }
    if args.advantage || args.disadvantage {
      let rolls = match args.num {
        0 => 2,
        1 => 2,
        n => n,
      };
      let mut v: Vec<u64> = Vec::new();
      for _i in 0..rolls {
        v.push(roll(args.faces));
      }
      if args.verbose {
        v.iter().for_each(|r| println!("Rolled: {r}"));
      }
      let n = {
        if args.advantage {
          v.iter().max().unwrap_or(&0)
        } else {
          v.iter().min().unwrap_or(&0)
        }
      };
      println!("Result: {n}");
    } else {
      let mut v: Vec<u64> = Vec::new();
      for _i in 0..args.num {
        v.push(roll(args.faces));
      }
      if args.sum {
        if args.verbose {
          v.iter().for_each(|r| println!("Rolled: {r}"));
        }
        println!("Result: {}", v.iter().sum::<u64>());
      } else {
        v.iter().for_each(|r| println!("Rolled: {r}"));
      }
    }
  }
  Ok(())
}
