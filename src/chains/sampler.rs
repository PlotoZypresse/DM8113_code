use rand::RngExt;
pub use crate::graph::*;

#[derive(Clone)]
pub struct Sampler {
    max: u64,
    reject_threshold: u64,
}

impl Sampler {
    pub fn new(max: u64) -> Self {
        assert!(max <= 0xffff);

        let square = (max as u64) * (max as u64);
        let reject_threshold = if square == 0 {
            0
        } else {
            square.wrapping_neg() % square
        };

        Self {
            max: max as u64,
            reject_threshold,
        }
    }

    #[inline]
    pub fn sample(&self, rng: &mut impl rand::Rng) -> (u32, u32) {
        loop {
            let x0 = (rng.random::<u32>() as u64) * self.max;
            let l0 = x0 & 0xffff_ffff;
            let h0 = x0 >> 32;

            let x1 = l0 * self.max;
            let l1 = x1 & 0xffff_ffff;
            let h1 = x1 >> 32;

            if l1 >= self.reject_threshold {
                debug_assert!(h0 <= self.max);
                debug_assert!(h1 <= self.max);

                return (h0 as u32, h1 as u32);
            }
        }
    }
}

#[cfg(test)]
mod test {
    use rand::SeedableRng;
    use rand_pcg::Pcg64;

    use super::*;

    #[test]
    fn test_within_limits() {
        const NUM_REPEATS: u32 = 10000;

        let mut rng = Pcg64::seed_from_u64(0x123456);

        for max in [5, 100, 12345] {
            let sampler = Sampler::new(max);
            let mut suma = 0;
            let mut sumb = 0;

            for _ in 0..NUM_REPEATS {
                let (a, b) = sampler.sample(&mut rng);
                assert!(a <= max as u32);
                assert!(b <= max as u32);

                suma += a;
                sumb += b;
            }

            assert!((max as u32) * NUM_REPEATS / 4 < suma);
            assert!(3 * (max as u32) * NUM_REPEATS / 4 > suma);
            assert!((max as u32) * NUM_REPEATS / 4 < sumb);
            assert!(3 * (max as u32)* NUM_REPEATS / 4 > sumb);
        }
    }
}