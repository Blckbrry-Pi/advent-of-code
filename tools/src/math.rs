use std::{iter::{Product, Sum}, ops::{Add, Div, Mul, Neg, Rem, Sub}};

pub use num_traits::{ Num, One, Zero };
use num_traits::{ ConstOne, ConstZero };

pub fn gcd<T: Num + Clone>(a: T, b: T) -> T {
    if b.is_zero() {
        a
    } else {
        gcd(b.clone(), a % b)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Rational<T: Num + Clone> { n: T, d: T }
impl<T: Num + Clone + PartialOrd> Rational<T> {
    pub fn new(num: T, den: T) -> Self {
        debug_assert!(!den.is_zero());
        Self { n: num, d: den }.reduced()
    }
    pub fn whole(num: T) -> Self {
        Self { n: num, d: T::one() }.reduced()
    }
    #[inline(always)]
    fn reduced(self) -> Self {
        if self.d.is_one() { return self; }

        let is_neg = (self.n < T::zero()) ^ (self.d < T::zero());
        let n_mul = if is_neg { T::zero() - T::one() } else { T::one() };

        let n_abs = if self.n < T::zero() { T::zero() - self.n } else { self.n };
        let d_abs = if self.d < T::zero() { T::zero() - self.d } else { self.d };

        let gcd = gcd(n_abs.clone(), d_abs.clone());
        Self {
            n: n_mul * n_abs / gcd.clone(),
            d: d_abs / gcd,
        }
    }
    pub fn n(&self) -> &T { &self.n }
    pub fn d(&self) -> &T { &self.d }

    pub fn is_neg(&self) -> bool { self.n < T::zero() }
    pub fn is_whole(&self) -> bool { self.d == T::one() }
}
impl<T: Num + Clone + PartialOrd + ConstZero + ConstOne> Rational<T> {
    pub const ZERO: Self = Self { n: T::ZERO, d: T::ONE };
    pub const ONE : Self = Self { n: T::ONE , d: T::ONE };
}
impl<T: Num + Clone + PartialOrd + Neg<Output = T>> Rational<T> {
    pub fn abs(self) -> Self {
        Self {
            n: if self.n < T::zero() { -self.n } else { self.n },
            d: if self.d < T::zero() { -self.d } else { self.d },
        }
    }
}

impl<T: Num + Clone + PartialOrd> Zero for Rational<T> {
    fn zero() -> Self {
        Self { n: T::zero(), d: T::one() }
    }
    fn is_zero(&self) -> bool {
        self.n.is_zero()
    }
}
impl<T: Num + Clone + PartialOrd> One for Rational<T> {
    fn one() -> Self {
        Self { n: T::one(), d: T::one() }
    }
    fn is_one(&self) -> bool {
        self.n == self.d
    }
}
impl<T: Num + Clone + PartialOrd> Add for Rational<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        let Self { n: n_l, d: d_l } = self;
        let Self { n: n_r, d: d_r } = rhs;
        if d_l.is_one() && d_r.is_one() {
            return Self { n: n_l + n_r, d: d_l };
        }
        let mul_n_l = n_l * d_r.clone();
        let mul_n_r = n_r * d_l.clone();
        let mul_d = d_l * d_r;
        Self {
            n: mul_n_l + mul_n_r,
            d: mul_d,
        }.reduced()
    }
}
impl<T: Num + Clone + PartialOrd> Sub for Rational<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        let Self { n: n_l, d: d_l } = self;
        let Self { n: n_r, d: d_r } = rhs;
        if d_l.is_one() && d_r.is_one() {
            return Self { n: n_l - n_r, d: d_l };
        }
        let mul_n_l = n_l * d_r.clone();
        let mul_n_r = n_r * d_l.clone();
        let mul_d = d_l * d_r;
        Self {
            n: mul_n_l - mul_n_r,
            d: mul_d,
        }.reduced()
    }
}
impl<T: Num + Clone + PartialOrd> Mul for Rational<T> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        let Self { n: n_l, d: d_l } = self;
        let Self { n: n_r, d: d_r } = rhs;
        if d_l.is_one() && d_r.is_one() {
            return Self { n: n_l * n_r, d: d_l };
        }
        Self {
            n: n_l * n_r,
            d: d_l * d_r,
        }.reduced()
    }
}
impl<T: Num + Clone + PartialOrd> Div for Rational<T> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self::Output {
        let Self { n: n_l, d: d_l } = self;
        let Self { n: n_r, d: d_r } = rhs;
        Self {
            n: n_l * d_r,
            d: d_l * n_r,
        }.reduced()
    }
}
impl<T: Num + Clone + PartialOrd> Rem for Rational<T> {
    type Output = Self;
    fn rem(self, rhs: Self) -> Self::Output {
        let Self { n: n_l, d: d_l } = self;
        let Self { n: n_r, d: d_r } = rhs;
        let mul_n_l = n_l * d_r.clone();
        let mul_n_r = n_r * d_l.clone();
        let mul_d = d_l * d_r;
        Self {
            n: mul_n_l % mul_n_r,
            d: mul_d,
        }.reduced()
    }
}
impl<T: Num + Clone + PartialOrd + Neg<Output = T>> Neg for Rational<T> {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            n: -self.n,
            d: self.d,
        }
    }
}

impl<T: Num + Clone + PartialOrd> PartialOrd for Rational<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        let l = self.n.clone() * other.d.clone();
        let r = other.n.clone() * self.d.clone();
        l.partial_cmp(&r)
    }
}

impl<T: Num + Clone + PartialOrd> num_traits::Num for Rational<T> {
    type FromStrRadixErr = T::FromStrRadixErr;

    fn from_str_radix(str: &str, radix: u32) -> Result<Self, Self::FromStrRadixErr> {
        let (n, d) = str.split_once('/').unwrap_or((str, "1"));
        let n = T::from_str_radix(n, radix)?;
        let d = T::from_str_radix(d, radix)?;
        Ok(Self { n, d }.reduced())
    }
}

impl<T: Num + Clone + PartialOrd + std::fmt::Debug> std::fmt::Debug for Rational<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.d == T::one() {
            return self.n.fmt(f);
        }

        if let Some(width) = f.width() {
            use std::fmt::Write;
            let mut d_fmt = String::new();
            if f.alternate() {
                write!(&mut d_fmt, "{:#?}", self.d)?;
            } else {
                write!(&mut d_fmt, "{:?}", self.d)?;
            }
            if f.alternate() {
                let remaining = width - d_fmt.chars().count() - 3;
                write!(f, "{:#remaining$?} / {d_fmt}", self.n)
            } else {
                let remaining = width - d_fmt.chars().count() - 1;
                write!(f, "{:remaining$?}/{d_fmt}", self.n)
            }
        } else {
            if f.alternate() {
                write!(f, "{:#?} / {:#?}", self.n, self.d)
            } else {
                write!(f, "{:?}/{:?}", self.n, self.d)
            }
        }
    }
}

impl<T: Num + Clone> From<T> for Rational<T> {
    fn from(value: T) -> Self {
        Self { n: value, d: T::one() }
    }
}

impl<T: Num + Clone + PartialOrd> Sum for Rational<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        let mut curr = Self::zero();
        for v in iter {
            curr = curr + v;
        }
        curr
    }
}
impl<T: Num + Clone + PartialOrd> Product for Rational<T> {
    fn product<I: Iterator<Item = Self>>(iter: I) -> Self {
        let mut curr = Self::one();
        for v in iter {
            curr = curr * v;
        }
        curr
    }
}

#[test]
fn test_rational() {
    let a = Rational::from_str_radix("10/7", 10).unwrap();
    let b = Rational::from_str_radix("3/4", 10).unwrap();
    let c = Rational::from_str_radix("9/10", 10).unwrap();

    assert_eq!(a + b, Rational::new(2, 1) + Rational::new(5, 28));
    assert_eq!(a + b, Rational::new(61, 28));

    assert_eq!(b - c, Rational::new(-3, 20));

    assert_eq!(a * c, Rational::new(9, 7));

    assert_eq!(b / c, Rational::new(5, 6));

    assert_eq!(a % b, Rational::new(19, 28));

    assert_eq!(
        Rational::<i32>::from_str_radix("-5/6", 10).unwrap(),
        Rational::<i32>::from_str_radix("5/-6", 10).unwrap(),
    );
}
