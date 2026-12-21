use std::ops::{Add, Neg, Sub};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct IRange {
    pub from: isize,
    pub to: isize,
}

impl IRange {
    pub fn new(a: isize, b: isize) -> Self {
        let (from, to) = match a.cmp(&b) {
            std::cmp::Ordering::Less => (a, b),
            std::cmp::Ordering::Equal => (a, b),
            std::cmp::Ordering::Greater => (b, a),
        };

        IRange { from, to }
    }

    pub fn slice(&self, threshold: isize) -> (Option<Self>, Option<Self>) {
        if self.to < threshold {
            return (Some(*self), None);
        }

        if self.from < threshold {
            return (
                Some(IRange::new(self.from, threshold - 1)),
                Some(IRange::new(threshold, self.to)),
            );
        }

        (None, Some(*self))
    }

    pub fn len(&self) -> usize {
        (self.to - self.from + 1) as usize
    }
}

impl Sub<isize> for IRange {
    type Output = IRange;

    fn sub(self, rhs: isize) -> Self::Output {
        IRange {
            from: self.from - rhs,
            to: self.to - rhs,
        }
    }
}

impl Add<isize> for IRange {
    type Output = IRange;

    fn add(self, rhs: isize) -> Self::Output {
        IRange {
            from: self.from + rhs,
            to: self.to + rhs,
        }
    }
}

impl Neg for IRange {
    type Output = IRange;

    fn neg(self) -> Self::Output {
        IRange::new(-self.from, -self.to)
    }
}

impl std::fmt::Debug for IRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[ {} ..= {} ]", self.from, self.to)
    }
}
