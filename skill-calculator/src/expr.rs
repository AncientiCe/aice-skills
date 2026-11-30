//! Arithmetic expression evaluator for the calculator skill.
//!
//! Grammar, loosest binding first:
//!
//! ```text
//! sum     = product (("+" | "-") product)*
//! product = unary (("*" | "/" | "%") unary)*
//! unary   = ("-" | "+") unary | power
//! power   = atom ("^" unary)?          right-associative; -2^2 is -(2^2)
//! atom    = number | name | name "(" sum ("," sum)* ")" | "(" sum ")"
//! ```
//!
//! Names are the constants `pi` and `e` and the functions in [`call`].
//! Division by zero yields an infinite value; the caller decides what to do
//! with non-finite results.

/// Evaluate `input`, or describe why it is not a valid expression.
pub(crate) fn eval(input: &str) -> Result<f64, String> {
    let mut parser = Parser {
        chars: input.chars().collect(),
        pos: 0,
    };
    let value = parser.sum()?;
    parser.skip_spaces();
    match parser.peek() {
        None => Ok(value),
        Some(c) => Err(format!("unexpected '{c}' at position {}", parser.pos)),
    }
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_spaces(&mut self) {
        while self.peek().is_some_and(char::is_whitespace) {
            self.pos += 1;
        }
    }

    /// Consume `expected` (after any spaces) if it is next.
    fn eat(&mut self, expected: char) -> bool {
        self.skip_spaces();
        if self.peek() == Some(expected) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn sum(&mut self) -> Result<f64, String> {
        let mut value = self.product()?;
        loop {
            if self.eat('+') {
                value += self.product()?;
            } else if self.eat('-') {
                value -= self.product()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn product(&mut self) -> Result<f64, String> {
        let mut value = self.unary()?;
        loop {
            if self.eat('*') {
                value *= self.unary()?;
            } else if self.eat('/') {
                value /= self.unary()?;
            } else if self.eat('%') {
                value %= self.unary()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn unary(&mut self) -> Result<f64, String> {
        if self.eat('-') {
            Ok(-self.unary()?)
        } else if self.eat('+') {
            self.unary()
        } else {
            self.power()
        }
    }

    fn power(&mut self) -> Result<f64, String> {
        let base = self.atom()?;
        if self.eat('^') {
            Ok(base.powf(self.unary()?))
        } else {
            Ok(base)
        }
    }

    fn atom(&mut self) -> Result<f64, String> {
        self.skip_spaces();
        match self.peek() {
            Some('(') => {
                self.pos += 1;
                let value = self.sum()?;
                if self.eat(')') {
                    Ok(value)
                } else {
                    Err(format!("missing ')' at position {}", self.pos))
                }
            }
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() => self.name(),
            Some(c) => Err(format!("unexpected '{c}' at position {}", self.pos)),
            None => Err("expression ends too early".to_string()),
        }
    }

    fn number(&mut self) -> Result<f64, String> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit() || c == '.') {
            self.pos += 1;
        }
        if matches!(self.peek(), Some('e' | 'E')) {
            let after_e = self.pos + 1;
            let mut end = after_e;
            if matches!(self.chars.get(end), Some('+' | '-')) {
                end += 1;
            }
            if self.chars.get(end).is_some_and(char::is_ascii_digit) {
                self.pos = end;
                while self.peek().is_some_and(|c| c.is_ascii_digit()) {
                    self.pos += 1;
                }
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        text.parse()
            .map_err(|_| format!("'{text}' is not a number"))
    }

    fn name(&mut self) -> Result<f64, String> {
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.pos += 1;
        }
        let name: String = self.chars[start..self.pos].iter().collect();
        if self.eat('(') {
            let mut args = vec![self.sum()?];
            while self.eat(',') {
                args.push(self.sum()?);
            }
            if !self.eat(')') {
                return Err(format!("missing ')' after arguments to {name}"));
            }
            call(&name, &args)
        } else {
            match name.as_str() {
                "pi" => Ok(std::f64::consts::PI),
                "e" => Ok(std::f64::consts::E),
                _ => Err(format!("unknown name '{name}'")),
            }
        }
    }
}

fn call(name: &str, args: &[f64]) -> Result<f64, String> {
    let one = |f: fn(f64) -> f64| match args {
        [x] => Ok(f(*x)),
        _ => Err(format!("{name} takes 1 argument, got {}", args.len())),
    };
    match name {
        "sqrt" => one(f64::sqrt),
        "abs" => one(f64::abs),
        "exp" => one(f64::exp),
        "ln" => one(f64::ln),
        "sin" => one(f64::sin),
        "cos" => one(f64::cos),
        "tan" => one(f64::tan),
        "asin" => one(f64::asin),
        "acos" => one(f64::acos),
        "atan" => one(f64::atan),
        "sinh" => one(f64::sinh),
        "cosh" => one(f64::cosh),
        "tanh" => one(f64::tanh),
        "asinh" => one(f64::asinh),
        "acosh" => one(f64::acosh),
        "atanh" => one(f64::atanh),
        "floor" => one(f64::floor),
        "ceil" => one(f64::ceil),
        "round" => one(f64::round),
        "signum" => one(f64::signum),
        "atan2" => match args {
            [y, x] => Ok(y.atan2(*x)),
            _ => Err(format!("atan2 takes 2 arguments, got {}", args.len())),
        },
        "max" => args
            .iter()
            .copied()
            .reduce(f64::max)
            .ok_or_else(|| "max needs at least 1 argument".to_string()),
        "min" => args
            .iter()
            .copied()
            .reduce(f64::min)
            .ok_or_else(|| "min needs at least 1 argument".to_string()),
        _ => Err(format!("unknown function '{name}'")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(input: &str) -> f64 {
        match eval(input) {
            Ok(value) => value,
            Err(err) => panic!("{input:?} failed: {err}"),
        }
    }

    fn approx(input: &str, expected: f64) {
        let got = ok(input);
        assert!(
            (got - expected).abs() < 1e-9,
            "{input:?}: expected {expected} got {got}"
        );
    }

    #[test]
    fn follows_operator_precedence() {
        approx("2 + 3 * 4", 14.0);
        approx("(2 + 3) * 4", 20.0);
        approx("10 - 4 - 3", 3.0);
        approx("10 / 4", 2.5);
        approx("2 * 3 / 4", 1.5);
    }

    #[test]
    fn remainder_keeps_the_sign_of_the_dividend() {
        approx("10 % 3", 1.0);
        approx("-7 % 3", -1.0);
    }

    #[test]
    fn powers_group_from_the_right() {
        approx("3 ^ 4", 81.0);
        approx("2 ^ 3 ^ 2", 512.0);
        approx("2 ^ -1", 0.5);
    }

    #[test]
    fn unary_minus_binds_looser_than_power() {
        approx("-3 + 1", -2.0);
        approx("2 * -3", -6.0);
        approx("-2 ^ 2", -4.0);
        approx("--2", 2.0);
        approx("+2", 2.0);
    }

    #[test]
    fn reads_decimals_and_scientific_notation() {
        approx("1.5 + .5", 2.0);
        approx("1.5e3", 1500.0);
        approx("2E-2", 0.02);
    }

    #[test]
    fn knows_pi_and_e() {
        approx("pi", std::f64::consts::PI);
        approx("2 * pi", std::f64::consts::TAU);
        approx("e", std::f64::consts::E);
    }

    #[test]
    fn calls_math_functions() {
        approx("sqrt(16)", 4.0);
        approx("abs(-2)", 2.0);
        approx("ln(e)", 1.0);
        approx("exp(0)", 1.0);
        approx("sin(0) + cos(0)", 1.0);
        approx("floor(2.7) + ceil(2.1) + round(2.5)", 8.0);
        approx("max(1, 7, 3)", 7.0);
        approx("min(4, -2)", -2.0);
        approx("atan2(1, 1)", std::f64::consts::FRAC_PI_4);
    }

    #[test]
    fn division_by_zero_is_infinite_not_an_error() {
        assert!(ok("1 / 0").is_infinite());
    }

    #[test]
    fn rejects_unknown_names() {
        let err = eval("two + three").err().unwrap_or_default();
        assert!(err.contains("two"), "{err}");
    }

    #[test]
    fn rejects_malformed_input() {
        for input in [
            "",
            "not math at all",
            "2 3",
            "2(3)",
            "3!",
            "(1 + 2",
            "1 + 2)",
            "1 +",
            "sqrt(",
            "max()",
            "sqrt(1, 2)",
            "1..2",
        ] {
            assert!(eval(input).is_err(), "{input:?} should be rejected");
        }
    }
}
