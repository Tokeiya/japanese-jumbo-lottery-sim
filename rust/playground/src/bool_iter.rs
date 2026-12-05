use rand::Rng;
pub struct BoolIter<R> {
	rng: R,
	cnt: usize,
	buff: u64,
}

impl<R: Rng> From<R> for BoolIter<R> {
	fn from(mut value: R) -> Self {
		let buff = value.next_u64();
		Self {
			rng: value,
			cnt: 0,
			buff,
		}
	}
}

impl<R: Rng> Iterator for BoolIter<R> {
	type Item = bool;

	fn next(&mut self) -> Option<Self::Item> {
		let ret = Some(self.buff & 0x01 == 0x01);
		self.cnt += 1;
		self.buff >>= 1;
		self.cnt &= 0x3f;

		if self.cnt == 0 {
			dbg!("reset");
			self.buff = self.rng.next_u64();
		}

		ret
	}
}

#[cfg(test)]
mod test {
	use super::*;
	use mockall::{Sequence, mock};
	use rand::{Rng, TryRng};
	use std::convert::Infallible;

	mock! {
		Dummy {}

		impl TryRng for Dummy {
			type Error = Infallible;

			fn try_next_u32(&mut self) -> Result<u32, Infallible>;
			fn try_next_u64(&mut self) -> Result<u64, Infallible>;
			fn try_fill_bytes(
				&mut self,
				dst: &mut [u8]
			) -> Result<(), Infallible>;
		}
	}
	#[test]
	fn from() {
		let mut rng = MockDummy::new();
		rng.expect_try_next_u64().return_const(Ok(42));

		let fixture = BoolIter::from(rng);
		assert_eq!(fixture.buff, 42);
		assert_eq!(fixture.cnt, 0);
	}

	#[test]
	fn next() {
		let mut rng = MockDummy::new();
		let mut seq = Sequence::new();
		rng.expect_try_next_u64()
			.in_sequence(&mut seq)
			.times(1)
			.return_const(Ok(1));
		rng.expect_try_next_u64()
			.in_sequence(&mut seq)
			.times(1)
			.return_const(Ok(2));

		rng.expect_try_next_u64()
			.in_sequence(&mut seq)
			.times(1)
			.return_const(Ok(4));

		let mut fixture: BoolIter<_> = rng.into();

		assert!(fixture.next().unwrap());

		for _ in 0..63 {
			assert!(!fixture.next().unwrap());
		}

		assert!(!fixture.next().unwrap());
		assert!(fixture.next().unwrap());

		for _ in 0..62 {
			assert!(!fixture.next().unwrap());
		}
	}
}
