use dsv_writer::share_writer::ShareWriter;
use dsv_writer::{Encoder, NewLine, RawWriter};
use playground::random_walk::bool_iter::BoolIter;
use playground::random_walk::record::Record;
use std::fs::File;
use std::io;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::SyncSender;
use std::thread::JoinHandle;

fn thread_proc(
	tx: SyncSender<Record>,
	proc_id: u8,
	max_travel: Arc<AtomicUsize>,
	cancellation: Arc<AtomicBool>,
) {
	let iter: BoolIter<_> = rand::rng().into();
	let mut iteration = 0usize;
	let mut cnt = 0usize;

	let mut pos = 0i64;
	let mut report = false;

	for (ttl_cnt, b) in iter.enumerate() {
		if cancellation.load(Ordering::Relaxed) {
			break;
		}

		if ttl_cnt & 0x3f_ff == 0 {
			report = true;
		}

		if ttl_cnt & 0xff_ff == 0 {
			println!("id:{proc_id} ttl_cnt:{ttl_cnt}");
		}

		pos += if b { 1 } else { -1 };
		cnt += 1;

		if pos == 0 {
			if report {
				report = false;

				println!(
					"id:{proc_id} max:{} ttl:{ttl_cnt} iter:{iteration} cnt:{cnt} ",
					max_travel.load(Ordering::Relaxed)
				)
			}

			let rec = Record {
				proc_id,
				iteration,
				ttl_cnt,
				cnt,
			};

			let mut current = max_travel.load(Ordering::Relaxed);

			while cnt > current {
				match max_travel.compare_exchange_weak(
					current,
					cnt,
					Ordering::Relaxed,
					Ordering::Relaxed,
				) {
					Ok(_) => {
						println!("{proc_id} MaxTravel:{cnt}");
						break;
					}
					Err(actual) => current = actual,
				}
			}

			tx.send(rec).unwrap();
			iteration += 1;
			cnt = 0;
		}
	}
}
fn main() {
	use std::thread::spawn;

	let file = File::create("random_walk.tsv").unwrap();
	let mut writer = RawWriter::try_new(file, '\t', NewLine::Lf).unwrap();

	writer.write_str_field("proc_id").unwrap();
	writer.write_str_field("iteration").unwrap();
	writer.write_str_field("ttl_cnt").unwrap();
	writer.write_str_field("cnt").unwrap();
	writer.end_of_record().unwrap();

	let share: ShareWriter<Record> = ShareWriter::new(writer, 100_000);
	let canceller = Arc::new(AtomicBool::new(false));
	let max_travel = Arc::new(AtomicUsize::new(0));

	let c = canceller.clone();
	let input_handle = spawn(move || {
		let mut input = String::default();
		io::stdin().read_line(&mut input).unwrap();
		c.store(true, Ordering::Relaxed);
	});

	let proc_handles: Vec<JoinHandle<()>> = (0..4u8)
		.map(|id| {
			let tx = share.tx();
			let t = max_travel.clone();
			let c = canceller.clone();
			spawn(move || thread_proc(tx, id, t, c))
		})
		.collect();

	input_handle.join().unwrap();
	proc_handles.into_iter().for_each(|h| h.join().unwrap());
}
