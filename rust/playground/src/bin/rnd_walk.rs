use driver::async_writer::AsyncWriter;
use dsv_writer::{Encoder, QuoteMode, ToDsv, ToDsvResult};
use rand::prelude::*;
use std::fs::File;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::SyncSender;
use std::thread::JoinHandle;
pub struct Record {
	proc_id: u8,
	iteration: usize,
	ttl_cnt: usize,
	cnt: usize,
}

impl ToDsv for Record {
	type Error = dsv_writer::Error;

	fn to_dsv<T: Encoder>(&self, writer: &mut T) -> ToDsvResult<(), Self::Error> {
		writer.write_value_field(&self.proc_id, QuoteMode::AutoDetect)?;
		writer.write_value_field(&self.iteration, QuoteMode::AutoDetect)?;
		writer.write_value_field(&self.ttl_cnt, QuoteMode::AutoDetect)?;
		writer.write_value_field(&self.cnt, QuoteMode::AutoDetect)?;
		writer.end_of_record(false)?;

		Ok(())
	}
}

struct BitBool(u64, u8);

impl From<u64> for BitBool {
	fn from(value: u64) -> Self {
		Self(value, 0)
	}
}

impl Iterator for BitBool {
	type Item = i8;

	fn next(&mut self) -> Option<Self::Item> {
		todo!()
	}
}

impl ExactSizeIterator for BitBool {
	fn len(&self) -> usize {
		todo!()
	}
}

fn thread_proc(tx: SyncSender<Record>, cancellation: Arc<AtomicBool>) {
	let mut rng = rand::rng();

	todo!()
}
fn main() {
	let mut rng = rand::rng();
	let mut value = rng.random::<u8>();
	println!("{value}");

	for i in 0..8 {
		println!("{i}:{} {}", value & 1, value);
		value >>= 1;
	}
}
