//! The progress of a transfer as events: every byte count comes in, about a hundred go out.

/// Passes on the first report, one per hundredth of the whole and the last.
pub fn hundredths(mut tell: impl FnMut(u64, u64)) -> impl FnMut(u64, u64) {
    let mut next = Some(0);
    move |done, total| {
        if next.is_some_and(|next| done >= next) {
            next = (done < total).then(|| (done + total / 100 + 1).min(total));
            tell(done, total);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::hundredths;

    #[test]
    fn a_hundred_steps_and_the_end_once() {
        let mut told = Vec::new();
        let mut progress = hundredths(|done, total| told.push((done, total)));
        for done in (0..=1_000_000).step_by(100) {
            progress(done, 1_000_000);
        }
        progress(1_000_000, 1_000_000);
        drop(progress);
        assert!((50..=102).contains(&told.len()), "{} reports", told.len());
        assert_eq!(told.last(), Some(&(1_000_000, 1_000_000)));
        assert_eq!(told.iter().filter(|(done, total)| done == total).count(), 1);
    }
}
