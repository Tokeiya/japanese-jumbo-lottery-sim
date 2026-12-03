use dsv_writer::{Encoder, Error, NewLine, QuoteMode};
use dsv_writer::{RawWriter, ToDsv};
use std::fs::File;
use std::sync::mpsc::*;
use std::thread::{self, JoinHandle};
pub struct AsyncWriter<T: ToDsv> {
	tx: Option<SyncSender<T>>,
	handle: Option<JoinHandle<()>>,
}

impl<T: ToDsv<Error = Error> + std::marker::Send + 'static> AsyncWriter<T> {
	fn thread_proc(mut writer: RawWriter<File>, rx: Receiver<T>) {
		for elem in rx.iter() {
			elem.to_dsv(&mut writer).unwrap();
			writer.end_of_record(false).unwrap();
		}
	}

	pub fn new(file: File, header: &[&str], threshold: usize) -> Self {
		let mut writer = RawWriter::try_new(file, '\t', NewLine::Lf).unwrap();
		for h in header.iter() {
			writer.write_str_field(h, QuoteMode::AutoDetect).unwrap();
		}

		writer.end_of_record(false).unwrap();

		let (tx, rx) = sync_channel::<T>(threshold);
		let handle = thread::spawn(move || Self::thread_proc(writer, rx));

		Self {
			tx: Some(tx),
			handle: Some(handle),
		}
	}

	pub fn tx(&self) -> SyncSender<T> {
		self.tx.clone().unwrap()
	}

	pub fn wait(&mut self) {
		if let Some(tx) = self.tx.take() {
			drop(tx);
			self.handle.take().unwrap().join().unwrap()
		} else {
			panic!("wait duplicated")
		}
	}
}
