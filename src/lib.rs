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

pub fn int_to_9trit(mut val: i32) -> Word9 {
    let neg = val < 0;
    if neg {
        val = -val;
    }
    let mut out = [0i8; 9];
    for slot in &mut out {
        let mut r = val % 3;
        val /= 3;
        if r == 2 {
            r = -1;
            val += 1;
        }
        *slot = if neg { -r as i8 } else { r as i8 };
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
        Level { id: 1, start: 0, target: 13, par_ops: 3 },
        Level { id: 2, start: 10, target: -17, par_ops: 4 },
        Level { id: 3, start: -42, target: 121, par_ops: 5 },
        Level { id: 4, start: 81, target: -200, par_ops: 6 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_and_9trit_addition() {
        for &(a, b) in &[(0, 13), (10, -27), (-42, 163), (500, -1234)] {
            let wa = int_to_9trit(a);
            let wb = int_to_9trit(b);
            let sum = add_9trit(&wa, &wb);
            assert_eq!(trits_to_int(&sum), a + b);
        }
    }
}
