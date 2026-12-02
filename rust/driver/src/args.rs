use clap::Parser;
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
	#[arg(short, long)]
	pub env_id: u8,
	/// Name of the person to greet
	#[arg(short, long)]
	pub batch_id: u8,

	#[arg(short, long)]
	pub year: u8,
}
