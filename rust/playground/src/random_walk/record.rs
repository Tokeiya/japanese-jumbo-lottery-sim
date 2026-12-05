use dsv_writer::{Encoder, ToDsv, ToDsvResult};

pub struct Record {
	pub proc_id: u8,
	pub iteration: usize,
	pub ttl_cnt: usize,
	pub cnt: usize,
}

impl ToDsv for Record {
	type Error = dsv_writer::Error;

	fn to_dsv<T: Encoder>(&self, writer: &mut T) -> ToDsvResult<(), Self::Error> {
		writer.write_value_field(&self.proc_id)?;
		writer.write_value_field(&self.iteration)?;
		writer.write_value_field(&self.ttl_cnt)?;
		writer.write_value_field(&self.cnt)?;
		writer.end_of_record()?;

		Ok(())
	}
}
