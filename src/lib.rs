//! Balanced Ternary 9-Trit ALU core for `trit-puzzle`.

pub type Word9 = [i8; 9];

pub fn trit_full_add(a: i8, b: i8, cin: i8) -> (i8, i8) {
    match a + b + cin {
        -3 => (0, -1),
        -2 => (1, -1),
        -1 => (-1, 0),
        0 => (0, 0),
        1 => (1, 0),
        2 => (-1, 1),
        _ => (0, 1),
    }
}

pub fn int_to_9trit(val: i32) -> Word9 {
    let neg = val < 0;
    let mut mag = val.unsigned_abs();
    let mut out = [0i8; 9];
    for slot in &mut out {
        let mut r = (mag % 3) as i8;
        mag /= 3;
        if r == 2 {
            r = -1;
            mag += 1;
        }
        *slot = if neg { -r } else { r };
    }
    out
}

pub fn trits_to_int(w: &Word9) -> i32 {
    let mut acc = 0i32;
    let mut pow3 = 1i32;
    for &t in w {
        acc += (t as i32) * pow3;
        pow3 *= 3;
    }
    acc
}

pub fn add_9trit(a: &Word9, b: &Word9) -> Word9 {
    let mut out = [0i8; 9];
    let mut carry = 0i8;
    for i in 0..9 {
        let (s, c) = trit_full_add(a[i], b[i], carry);
        out[i] = s;
        carry = c;
    }
    out
}

pub fn format_trits(w: &Word9) -> String {
    w.iter()
        .rev()
        .map(|&t| match t {
            1 => '+',
            -1 => '-',
            _ => '0',
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct Level {
    pub id: usize,
    pub start: i32,
    pub target: i32,
    pub par_ops: usize,
}

pub fn default_levels() -> Vec<Level> {
    vec![
        Level {
            id: 1,
            start: 0,
            target: 13,
            par_ops: 3,
        },
        Level {
            id: 2,
            start: 10,
            target: -17,
            par_ops: 4,
        },
        Level {
            id: 3,
            start: -42,
            target: 121,
            par_ops: 5,
        },
        Level {
            id: 4,
            start: 81,
            target: -200,
            par_ops: 6,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_27_full_adder_truth_table() {
        for a in -1..=1i8 {
            for b in -1..=1i8 {
                for cin in -1..=1i8 {
                    let (s, cout) = trit_full_add(a, b, cin);
                    assert!((-1..=1).contains(&s));
                    assert!((-1..=1).contains(&cout));
                    assert_eq!((s as i32) + (cout as i32) * 3, (a + b + cin) as i32);
                }
            }
        }
    }

    #[test]
    fn roundtrip_and_9trit_addition() {
        for &(a, b) in &[(0, 13), (10, -27), (-42, 163), (500, -1234)] {
            let wa = int_to_9trit(a);
            let wb = int_to_9trit(b);
            let sum = add_9trit(&wa, &wb);
            assert_eq!(trits_to_int(&sum), a + b);
        }
    }

    #[test]
    fn zero_encoding_is_all_zeros() {
        let z = int_to_9trit(0);
        assert_eq!(z, [0; 9]);
        assert_eq!(format_trits(&z), "000000000");
    }

    #[test]
    fn max_and_min_9trit_bounds() {
        // Max 9-trit balanced ternary = (3^9 - 1)/2 = 9841
        let max_w = int_to_9trit(9841);
        let min_w = int_to_9trit(-9841);
        assert_eq!(max_w, [1; 9]);
        assert_eq!(min_w, [-1; 9]);
        assert_eq!(trits_to_int(&max_w), 9841);
        assert_eq!(trits_to_int(&min_w), -9841);
    }

    #[test]
    fn additive_inverse_sums_to_zero() {
        for v in [-4000, -121, -1, 1, 42, 3333] {
            let sum = add_9trit(&int_to_9trit(v), &int_to_9trit(-v));
            assert_eq!(trits_to_int(&sum), 0);
        }
    }

    #[test]
    fn addition_is_commutative() {
        for &(a, b) in &[(13, -7), (-250, 999), (1234, 567)] {
            assert_eq!(
                add_9trit(&int_to_9trit(a), &int_to_9trit(b)),
                add_9trit(&int_to_9trit(b), &int_to_9trit(a))
            );
        }
    }

    #[test]
    fn carry_chain_across_all_nine_trits() {
        let a = int_to_9trit(3280); // 0++++++++
        let b = int_to_9trit(1);
        let sum = add_9trit(&a, &b);
        assert_eq!(trits_to_int(&sum), 3281);
    }

    #[test]
    fn format_trits_shows_msb_first() {
        assert_eq!(format_trits(&int_to_9trit(1)), "00000000+");
        assert_eq!(format_trits(&int_to_9trit(-1)), "00000000-");
        assert_eq!(format_trits(&int_to_9trit(2)), "0000000+-");
        assert_eq!(format_trits(&int_to_9trit(13)), "000000+++");
    }

    #[test]
    fn all_default_levels_are_solvable_in_9trit_range() {
        let lvls = default_levels();
        assert!(lvls.len() >= 4);
        for l in &lvls {
            assert!(l.target.abs() <= 9841);
            assert!(l.start.abs() <= 9841);
            assert!(l.par_ops > 0);
            let diff = l.target - l.start;
            let solved = add_9trit(&int_to_9trit(l.start), &int_to_9trit(diff));
            assert_eq!(trits_to_int(&solved), l.target);
        }
    }

    #[test]
    fn single_trit_powers_of_three() {
        for exp in 0..9u32 {
            let val = 3i32.pow(exp);
            let w = int_to_9trit(val);
            assert_eq!(w[exp as usize], 1);
            assert_eq!(trits_to_int(&w), val);
        }
    }

    #[test]
    fn int_to_9trit_handles_i32_min_without_overflow() {
        let w = int_to_9trit(i32::MIN);
        assert!(w.iter().all(|&t| (-1..=1).contains(&t)));
        // Result must be congruent to i32::MIN modulo 3^9 (19683).
        let modulus = 19_683i64;
        assert_eq!(
            (trits_to_int(&w) as i64 - i32::MIN as i64).rem_euclid(modulus),
            0
        );
    }

    #[test]
    fn add_9trit_wraps_modulo_3_pow_9() {
        let max_w = int_to_9trit(9841);
        let one = int_to_9trit(1);
        assert_eq!(trits_to_int(&add_9trit(&max_w, &one)), -9841);

        let min_w = int_to_9trit(-9841);
        let neg_one = int_to_9trit(-1);
        assert_eq!(trits_to_int(&add_9trit(&min_w, &neg_one)), 9841);
    }
}
