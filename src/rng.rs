/// Small deterministic PRNG (xorshift64*). No cryptographic claims.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    pub(crate) state: u64,
}

impl Rng {
    pub fn from_seed(seed: u64) -> Self {
        Self {
            state: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn from_state(state: u64) -> Self {
        Self::from_seed(state)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    pub fn range(&mut self, upper: u64) -> u64 {
        if upper == 0 {
            return 0;
        }
        self.next_u64() % upper
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_gives_same_sequence() {
        let mut a = Rng::from_seed(42);
        let mut b = Rng::from_seed(42);
        assert_eq!(a.next_u64(), b.next_u64());
        assert_eq!(a.next_u64(), b.next_u64());
    }

    #[test]
    fn zero_seed_is_replaced() {
        let mut rng = Rng::from_seed(0);
        assert_ne!(rng.state, 0);
        assert_ne!(rng.next_u64(), 0);
    }

    #[test]
    fn range_stays_in_bounds() {
        let mut rng = Rng::from_seed(7);
        for _ in 0..100 {
            assert!(rng.range(9) < 9);
        }
        assert_eq!(rng.range(0), 0);
    }
}
