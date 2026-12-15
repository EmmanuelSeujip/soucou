pub(crate) const ORDER: usize = 5;
const SERIES_RANGE: usize = 64;

/// Coefficients d'un développement de Taylor, sous la forme
/// `f(x + h) = c[0] + c[1]h + ...`.
#[derive(Clone, Copy, Debug)]
pub struct Jet {
    pub c: [f64; ORDER],
}

/// Série tronquée pouvant aussi contenir des puissances négatives de `h`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Series {
    coefficients: [f64; 2 * SERIES_RANGE + 1],
    truncated: bool,
}

impl Series {
    const MIN_POWER: i32 = -(SERIES_RANGE as i32);
    const MAX_POWER: i32 = SERIES_RANGE as i32;

    pub(crate) fn zero() -> Self {
        Self {
            coefficients: [0.0; 2 * SERIES_RANGE + 1],
            truncated: false,
        }
    }

    pub(crate) fn constant(value: f64) -> Self {
        let mut result = Self::zero();
        result.set(0, value);
        result
    }

    pub(crate) fn variable_at_zero(direction: f64) -> Self {
        let mut result = Self::zero();
        result.set(1, direction);
        result
    }

    pub(crate) fn variable_at_infinity(direction: f64) -> Self {
        let mut result = Self::zero();
        result.set(-1, direction);
        result
    }

    pub(crate) fn coefficient(&self, power: i32) -> f64 {
        if !(Self::MIN_POWER..=Self::MAX_POWER).contains(&power) {
            return 0.0;
        }
        self.coefficients[(power - Self::MIN_POWER) as usize]
    }

    fn set(&mut self, power: i32, value: f64) {
        if (Self::MIN_POWER..=Self::MAX_POWER).contains(&power) {
            self.coefficients[(power - Self::MIN_POWER) as usize] = value;
        }
    }

    pub(crate) fn leading_power(&self) -> Option<i32> {
        (Self::MIN_POWER..=Self::MAX_POWER).find(|&power| self.coefficient(power) != 0.0)
    }

    pub(crate) fn is_truncated(&self) -> bool {
        self.truncated
    }

    pub(crate) fn is_constant(&self) -> bool {
        (Self::MIN_POWER..=Self::MAX_POWER)
            .filter(|&power| power != 0)
            .all(|power| self.coefficient(power) == 0.0)
    }

    pub(crate) fn add(self, other: Self) -> Self {
        let mut result = Self::zero();
        result.truncated = self.truncated || other.truncated;
        for power in Self::MIN_POWER..=Self::MAX_POWER {
            result.set(power, self.coefficient(power) + other.coefficient(power));
        }
        result
    }

    pub(crate) fn neg(self) -> Self {
        let mut result = Self::zero();
        result.truncated = self.truncated;
        for power in Self::MIN_POWER..=Self::MAX_POWER {
            result.set(power, -self.coefficient(power));
        }
        result
    }

    pub(crate) fn mul(self, other: Self) -> Self {
        let mut result = Self::zero();
        result.truncated = self.truncated || other.truncated;
        for left_power in Self::MIN_POWER..=Self::MAX_POWER {
            for right_power in Self::MIN_POWER..=Self::MAX_POWER {
                let power = left_power + right_power;
                let product = self.coefficient(left_power) * other.coefficient(right_power);
                if (Self::MIN_POWER..=Self::MAX_POWER).contains(&power) {
                    result.set(power, result.coefficient(power) + product);
                } else if power < Self::MIN_POWER && product != 0.0 {
                    result.truncated = true;
                }
            }
        }
        result
    }

    pub(crate) fn div(self, denominator: Self) -> Option<Self> {
        let denominator_power = denominator.leading_power()?;
        let Some(numerator_power) = self.leading_power() else {
            let mut result = Self::zero();
            result.truncated = self.truncated || denominator.truncated;
            return Some(result);
        };
        let quotient_power = numerator_power - denominator_power;
        let mut result = Self::zero();
        result.truncated = self.truncated || denominator.truncated;
        let denominator_leading = denominator.coefficient(denominator_power);
        if quotient_power < Self::MIN_POWER {
            result.truncated = true;
        }

        for offset in 0..=(2 * SERIES_RANGE) as i32 {
            let power = quotient_power + offset;
            let mut value = self.coefficient(numerator_power + offset);
            for i in 1..=offset {
                value -= denominator.coefficient(denominator_power + i)
                    * result.coefficient(quotient_power + offset - i);
            }
            if power > Self::MAX_POWER {
                break;
            }
            result.set(power, value / denominator_leading);
        }
        Some(result)
    }

    pub(crate) fn powi(self, exponent: i32) -> Option<Self> {
        if exponent == 0 {
            return Some(Self::constant(1.0));
        }
        if exponent < 0 {
            return Self::constant(1.0).div(self.powi(-exponent)?);
        }

        let mut power = exponent;
        let mut base = self;
        let mut result = Self::constant(1.0);
        while power > 0 {
            if power % 2 == 1 {
                result = result.mul(base);
            }
            power /= 2;
            if power > 0 {
                base = base.mul(base);
            }
        }
        Some(result)
    }

    pub(crate) fn to_jet(self) -> Option<Jet> {
        if self.truncated || (Self::MIN_POWER..0).any(|power| self.coefficient(power) != 0.0) {
            return None;
        }
        let mut coefficients = [0.0; ORDER];
        for (power, coefficient) in coefficients.iter_mut().enumerate() {
            *coefficient = self.coefficient(power as i32);
        }
        Some(Jet { c: coefficients })
    }

    pub(crate) fn from_jet(jet: Jet) -> Self {
        let mut result = Self::zero();
        for (power, coefficient) in jet.c.into_iter().enumerate() {
            result.set(power as i32, coefficient);
        }
        result
    }
}
