use itertools::Itertools;

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct Interval {
    pub(crate) start: i64,
    pub(crate) end: i64,
}

impl Interval {
    pub const fn count(&self) -> i64 {
        self.end - self.start + 1
    }
}

pub fn merge(intervals: &[Interval]) -> Vec<Interval> {
    let mut merged = Vec::default();

    let sorted = intervals.iter().copied().sorted().collect_vec();
    let Some((&(mut current), intervals)) = sorted.split_first() else {
        return vec![];
    };

    for interval in intervals {
        if interval.start <= current.end + 1 {
            current.end = current.end.max(interval.end);
        } else {
            merged.push(current);
            current = *interval;
        }
    }
    merged.push(current);

    merged
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn leaves_empty() {
        let intervals = Vec::<Interval>::default();
        let merged = Vec::<Interval>::default();

        assert_eq!(merged, merge(&intervals));
    }

    #[test]
    fn leaves_single() {
        let intervals = vec![Interval { start: 0, end: 0 }];
        let merged = vec![Interval { start: 0, end: 0 }];

        assert_eq!(merged, merge(&intervals));
    }

    #[test]
    fn leaves_disjoint() {
        let intervals = vec![
            Interval { start: 20, end: 30 },
            Interval { start: 0, end: 1 },
            Interval { start: 5, end: 10 },
        ];
        let merged = vec![
            Interval { start: 0, end: 1 },
            Interval { start: 5, end: 10 },
            Interval { start: 20, end: 30 },
        ];

        assert_eq!(merged, merge(&intervals));
    }

    #[test]
    fn merges_overlapping() {
        let intervals = vec![
            Interval { start: 20, end: 30 },
            Interval { start: 0, end: 4 },
            Interval { start: 2, end: 10 },
        ];
        let merged = vec![
            Interval { start: 0, end: 10 },
            Interval { start: 20, end: 30 },
        ];

        assert_eq!(merged, merge(&intervals));
    }

    #[test]
    fn merges_adjacent() {
        let intervals = vec![
            Interval { start: 20, end: 30 },
            Interval { start: 0, end: 4 },
            Interval { start: 5, end: 10 },
        ];
        let merged = vec![
            Interval { start: 0, end: 10 },
            Interval { start: 20, end: 30 },
        ];

        assert_eq!(merged, merge(&intervals));
    }

    #[test]
    fn merges_same_start() {
        let intervals = vec![
            Interval { start: 20, end: 30 },
            Interval { start: 0, end: 10 },
            Interval { start: 0, end: 5 },
        ];
        let merged = vec![
            Interval { start: 0, end: 10 },
            Interval { start: 20, end: 30 },
        ];

        assert_eq!(merged, merge(&intervals));
    }
}
