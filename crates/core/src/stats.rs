//! Measures for the results panel (PLAN.md row 14), in whole numbers:
//! permille for shares and the Gini coefficient, thousandths for kurtosis
//! and autocorrelation. Also the zero-intelligence closed run, the review's
//! baseline ("Statistical mechanics of money").

use crate::layout::Layout;
use crate::rng::Rng;

/// The Gini coefficient, permille: 0 when everyone holds the same, near
/// 1000 when one holds everything. With values sorted ascending and ranks
/// i = 1..n, G = 2 sum(i x_i) / (n sum x) - (n + 1) / n.
pub fn gini(values: &[i64]) -> i64 {
    let n = values.len() as i128;
    let mut v: Vec<i128> = values.iter().map(|&x| x.max(0) as i128).collect();
    v.sort();
    let sum: i128 = v.iter().sum();
    if n == 0 || sum == 0 {
        return 0;
    }
    let ranked: i128 = v.iter().enumerate().map(|(i, &x)| (i as i128 + 1) * x).sum();
    ((2000 * ranked - 1000 * (n + 1) * sum) / (n * sum)) as i64
}

/// The share held by the top `count`, permille.
pub fn top_share(values: &[i64], count: usize) -> i64 {
    let mut v = values.to_vec();
    v.sort_by(|a, b| b.cmp(a));
    let total: i64 = v.iter().sum();
    if total <= 0 {
        return 0;
    }
    v.iter().take(count).sum::<i64>() * 1000 / total
}

/// Excess kurtosis, thousandths: n sum d^4 / (sum d^2)^2 - 3, with d the
/// deviations from the mean. Computed on n x value - sum, which scales every
/// deviation by n and leaves the ratio unchanged, so no rounding enters
/// before the division. A normal distribution gives 0; fat tails give more.
/// Fits in i128 for up to about 30,000 values of size up to 1,000.
pub fn excess_kurtosis(values: &[i64]) -> i64 {
    let n = values.len() as i128;
    if n < 2 {
        return 0;
    }
    let sum: i128 = values.iter().map(|&x| x as i128).sum();
    let d: Vec<i128> = values.iter().map(|&x| n * x as i128 - sum).collect();
    let m2: i128 = d.iter().map(|x| x * x).sum();
    if m2 == 0 {
        return 0;
    }
    let m4: i128 = d.iter().map(|x| x * x * x * x).sum();
    // n m4 / m2^2 x 1000, divided in two steps so it fits in i128
    (n * m4 / m2 * 1000 / m2) as i64 - 3000
}

/// Lag-1 autocorrelation pooled over several series, thousandths:
/// sum d_t d_(t-1) / sum d_t^2, with each series' deviations from its own
/// mean (scaled by its length so no rounding enters).
pub fn autocorrelation(series: &[Vec<i64>]) -> i64 {
    let mut num: i128 = 0;
    let mut den: i128 = 0;
    for s in series {
        let n = s.len() as i128;
        if n < 2 {
            continue;
        }
        let sum: i128 = s.iter().map(|&x| x as i128).sum();
        let d: Vec<i128> = s.iter().map(|&x| n * x as i128 - sum).collect();
        for i in 1..d.len() {
            num += d[i] * d[i - 1];
        }
        den += d.iter().map(|x| x * x).sum::<i128>();
    }
    if den == 0 {
        0
    } else {
        (num * 1000 / den) as i64
    }
}

/// Price change, permille of the earlier price.
pub fn change(before: i64, after: i64) -> i64 {
    if before == 0 {
        0
    } else {
        (after - before) * 1000 / before
    }
}

/// The zero-intelligence closed run: every circle starts with the same
/// cash, nothing enters or leaves, and each week every link pools its two
/// circles' cash and splits it at a random point. Returns every circle's
/// cash after `weeks`. Money is conserved exactly.
pub fn zero_intelligence(layout: Layout, seed: u64, weeks: u32, exchange: bool) -> Vec<i64> {
    let mut cash = vec![1000i64; layout.circles() as usize];
    for w in 0..weeks {
        for (i, l) in layout.links(w).iter().enumerate() {
            if !exchange {
                continue;
            }
            let (a, b) = (l.a as usize, l.b as usize);
            let pool = cash[a] + cash[b];
            let cut = Rng::keyed(seed, w, i as u32, crate::econ::purpose::EXCHANGE).below(1001) as i64;
            cash[a] = pool * cut / 1000;
            cash[b] = pool - cash[a];
        }
    }
    cash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gini_of_hand_made_sets() {
        assert_eq!(gini(&[5, 5, 5, 5]), 0);
        // one holds all of 4: 2 x 4 x 4 / (4 x 4) - 5/4 = 2 - 1.25 = 0.75
        assert_eq!(gini(&[0, 0, 0, 4]), 750);
        // 1, 2, 3: ranked sum 1 + 4 + 9 = 14; 2 x 14 / (3 x 6) - 4/3 = 1.556 - 1.333 = 0.222
        assert_eq!(gini(&[3, 1, 2]), 222);
    }

    #[test]
    fn top_share_of_a_hand_made_set() {
        // top 1 of 10, 30, 60: 600 permille; top 2: 900
        assert_eq!(top_share(&[10, 30, 60], 1), 600);
        assert_eq!(top_share(&[10, 30, 60], 2), 900);
    }

    #[test]
    fn kurtosis_of_hand_made_sets() {
        // two values, -1 and 1: d^4 sum 2, d^2 sum 2, n = 2: 2 x 2 / 4 - 3 = -2
        assert_eq!(excess_kurtosis(&[-1, 1, -1, 1]), -2000);
        // one spike in eight zeros, [8,0,...]: mean 1, d = 7, -1 x 7:
        // d^2 sum 49 + 7 = 56, d^4 sum 2401 + 7 = 2408; 8 x 2408 / 3136 = 6.143, - 3 = 3.143
        let k = excess_kurtosis(&[8, 0, 0, 0, 0, 0, 0, 0]);
        assert!((3130..=3150).contains(&k), "{k}");
    }

    #[test]
    fn autocorrelation_of_hand_made_series() {
        // alternating: d = 1, -1, 1, -1: products -1 x 3, squares 4: -0.75
        assert_eq!(autocorrelation(&[vec![1, -1, 1, -1]]), -750);
        // 0, 0, 2, 2 (mean 1): d = -1, -1, 1, 1: products 1 - 1 + 1 = 1; squares 4: 0.25
        assert_eq!(autocorrelation(&[vec![0, 0, 2, 2]]), 250);
    }

    #[test]
    fn the_closed_random_exchange_run_conserves_money_and_reaches_gini_near_one_half() {
        let layout = Layout { people: 8, cubes: 8 };
        let cash = zero_intelligence(layout, 1, 520, true);
        assert_eq!(cash.iter().sum::<i64>(), 512 * 1000);
        let g = gini(&cash);
        assert!((400..=600).contains(&g), "Gini {g}");
    }

    #[test]
    fn without_exchange_the_closed_run_stays_equal() {
        let layout = Layout { people: 8, cubes: 8 };
        assert_eq!(gini(&zero_intelligence(layout, 1, 520, false)), 0);
    }
}
