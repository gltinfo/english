//! Exact Spearman rank correlation using average midranks for tied values.

/// Assign 1-based midranks to finite values (tied values share their mean rank).
fn average_ranks(values: &[f64]) -> Vec<f64> {
    let mut indexed: Vec<(usize, f64)> = values.iter().copied().enumerate().collect();
    indexed.sort_by(|a, b| a.1.total_cmp(&b.1));

    let mut ranks = vec![0.0; values.len()];
    let mut i = 0;
    while i < indexed.len() {
        let mut j = i + 1;
        while j < indexed.len() && indexed[j].1 == indexed[i].1 {
            j += 1;
        }
        // Average of 1-based ranks (i + 1)..=j.
        let avg_rank = ((i + 1 + j) as f64) / 2.0;
        for &(orig_idx, _) in &indexed[i..j] {
            ranks[orig_idx] = avg_rank;
        }
        i = j;
    }

    ranks
}

/// Compute Spearman's rank correlation coefficient `rho` in `[-1.0, 1.0]`.
///
/// Returns `None` when lengths differ, fewer than 2 samples exist, any input is non-finite,
/// or either series has zero variance (constant values).
pub fn spearman_rho(xs: &[f64], ys: &[f64]) -> Option<f64> {
    if xs.len() != ys.len() || xs.len() < 2 {
        return None;
    }
    if !xs.iter().all(|v| v.is_finite()) || !ys.iter().all(|v| v.is_finite()) {
        return None;
    }

    let rx = average_ranks(xs);
    let ry = average_ranks(ys);
    let n = rx.len() as f64;
    let mean_x = rx.iter().sum::<f64>() / n;
    let mean_y = ry.iter().sum::<f64>() / n;

    let mut num = 0.0;
    let mut den_x = 0.0;
    let mut den_y = 0.0;

    for (x, y) in rx.iter().zip(ry.iter()) {
        let dx = x - mean_x;
        let dy = y - mean_y;
        num += dx * dy;
        den_x += dx * dx;
        den_y += dy * dy;
    }

    let denom = (den_x * den_y).sqrt();
    if denom == 0.0 {
        None
    } else {
        Some((num / denom).clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_positive_and_negative_correlation() {
        let xs = [10.0, 20.0, 45.0, 90.0];
        let ys_pos = [1.0, 2.0, 3.0, 5.0];
        let ys_neg = [5.0, 4.0, 2.0, 1.0];

        assert!((spearman_rho(&xs, &ys_pos).unwrap() - 1.0).abs() < 1e-12);
        assert!((spearman_rho(&xs, &ys_neg).unwrap() + 1.0).abs() < 1e-12);
    }

    #[test]
    fn tied_ranks_match_exact_formula() {
        // Ranks for xs: [1.0, 2.5, 2.5, 4.0]; ranks for ys: [1.0, 2.0, 3.0, 4.0].
        // Pearson(rx, ry) = 4.5 / sqrt(4.5 * 5.0) = sqrt(0.9).
        let xs = [1.0, 2.0, 2.0, 4.0];
        let ys = [10.0, 20.0, 30.0, 40.0];
        let rho = spearman_rho(&xs, &ys).unwrap();
        assert!((rho - 0.9_f64.sqrt()).abs() < 1e-12);
    }

    #[test]
    fn invalid_and_constant_inputs_return_none() {
        assert_eq!(spearman_rho(&[], &[]), None);
        assert_eq!(spearman_rho(&[1.0], &[1.0]), None);
        assert_eq!(spearman_rho(&[1.0, 2.0], &[1.0]), None);
        assert_eq!(spearman_rho(&[3.0, 3.0, 3.0], &[1.0, 2.0, 3.0]), None);
        assert_eq!(spearman_rho(&[1.0, f64::NAN], &[1.0, 2.0]), None);
    }
}
