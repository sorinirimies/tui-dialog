//! Rules a text field must satisfy, and a strength estimate for passwords.
//!
//! A [`Validator`] is a list of [`Rule`]s; it never prints anything. Ask it for the problems of
//! the current text and hand the first one to [`Input::error`](crate::Input::error).
//!
//! ```
//! use tui_dialogs::{Strength, Validator};
//!
//! let policy = Validator::password();
//! assert!(policy.check("hunter2").contains(&"At least 8 characters".to_string()));
//! assert!(policy.is_valid("Correct-Horse-9"));
//! assert_eq!(Strength::of("Correct-Horse-9"), Strength::Strong);
//! ```

use std::fmt;

/// One requirement on a text. [`Rule::check`] gives the message to show when it fails.
#[derive(Debug, Clone, Copy)]
#[non_exhaustive]
pub enum Rule {
    /// Not empty (spaces only do not count).
    Required,
    /// At least this many characters.
    MinLen(usize),
    /// At most this many characters.
    MaxLen(usize),
    /// An upper-case letter.
    Uppercase,
    /// A lower-case letter.
    Lowercase,
    /// A digit.
    Digit,
    /// A character that is neither a letter nor a digit nor whitespace.
    Symbol,
    /// No whitespace anywhere.
    NoWhitespace,
    /// Not one of the passwords everybody tries first.
    NotCommon,
    /// Your own check: `None` when the text is fine, else the message.
    Custom(fn(&str) -> Option<String>),
}

impl Rule {
    /// `None` when `text` satisfies the rule, else why it does not.
    #[must_use]
    pub fn check(&self, text: &str) -> Option<String> {
        let fail = |msg: String| Some(msg);
        match *self {
            Self::Required if text.trim().is_empty() => fail("Required".into()),
            Self::MinLen(n) if text.chars().count() < n => fail(format!("At least {n} characters")),
            Self::MaxLen(n) if text.chars().count() > n => fail(format!("At most {n} characters")),
            Self::Uppercase if !text.chars().any(char::is_uppercase) => {
                fail("An upper-case letter".into())
            }
            Self::Lowercase if !text.chars().any(char::is_lowercase) => {
                fail("A lower-case letter".into())
            }
            Self::Digit if !text.chars().any(|c| c.is_ascii_digit()) => fail("A digit".into()),
            Self::Symbol if !text.chars().any(is_symbol) => fail("A symbol such as ! or -".into()),
            Self::NoWhitespace if text.chars().any(char::is_whitespace) => fail("No spaces".into()),
            Self::NotCommon if is_common(text) => fail("Too common".into()),
            Self::Custom(f) => f(text),
            _ => None,
        }
    }
}

fn is_symbol(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace() && !c.is_control()
}

const COMMON: [&str; 24] = [
    "password",
    "passw0rd",
    "password1",
    "123456",
    "1234567",
    "12345678",
    "123456789",
    "1234567890",
    "qwerty",
    "qwerty123",
    "qwertyuiop",
    "abc123",
    "letmein",
    "welcome",
    "admin",
    "administrator",
    "iloveyou",
    "monkey",
    "dragon",
    "sunshine",
    "princess",
    "football",
    "changeme",
    "secret",
];

fn is_common(text: &str) -> bool {
    let t = text.trim().to_lowercase();
    COMMON.contains(&t.as_str())
}

/// A list of [`Rule`]s. Build one, or start from [`Validator::password`].
///
/// ```
/// use tui_dialogs::{Rule, Validator};
/// let username = Validator::new().rule(Rule::Required).rule(Rule::MaxLen(16)).rule(Rule::NoWhitespace);
/// assert!(username.is_valid("ada"));
/// assert_eq!(username.first_error("a b"), Some("No spaces".to_string()));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Validator {
    rules: Vec<Rule>,
}

impl Validator {
    /// A validator that accepts everything.
    #[must_use]
    pub const fn new() -> Self {
        Self { rules: Vec::new() }
    }

    /// Adds a rule; rules are reported in the order they were added.
    #[must_use]
    pub fn rule(mut self, rule: Rule) -> Self {
        self.rules.push(rule);
        self
    }

    /// A sensible password policy: 8+ characters with a lower-case letter, an upper-case letter
    /// and a digit, and not a common password.
    #[must_use]
    pub fn password() -> Self {
        Self::new()
            .rule(Rule::MinLen(8))
            .rule(Rule::Lowercase)
            .rule(Rule::Uppercase)
            .rule(Rule::Digit)
            .rule(Rule::NotCommon)
    }

    /// A strict policy: 12+ characters, every character class, no spaces, not common.
    #[must_use]
    pub fn password_strict() -> Self {
        Self::new()
            .rule(Rule::MinLen(12))
            .rule(Rule::Lowercase)
            .rule(Rule::Uppercase)
            .rule(Rule::Digit)
            .rule(Rule::Symbol)
            .rule(Rule::NoWhitespace)
            .rule(Rule::NotCommon)
    }

    /// The messages of every rule `text` breaks, in order.
    #[must_use]
    pub fn check(&self, text: &str) -> Vec<String> {
        self.rules.iter().filter_map(|r| r.check(text)).collect()
    }

    /// The first broken rule's message.
    #[must_use]
    pub fn first_error(&self, text: &str) -> Option<String> {
        self.rules.iter().find_map(|r| r.check(text))
    }

    /// Whether `text` breaks no rule.
    #[must_use]
    pub fn is_valid(&self, text: &str) -> bool {
        self.first_error(text).is_none()
    }

    /// For a "type it twice" form: the password must satisfy the rules and the confirmation must
    /// equal it. The error is the message to show.
    ///
    /// ```
    /// use tui_dialogs::Validator;
    /// let v = Validator::password();
    /// assert!(v.check_confirmed("Correct-Horse-9", "Correct-Horse-9").is_ok());
    /// assert_eq!(v.check_confirmed("Correct-Horse-9", "Correct-Horse-8").unwrap_err(), "Passwords do not match");
    /// ```
    ///
    /// # Errors
    /// The first broken rule of `text`, or `Passwords do not match`.
    pub fn check_confirmed(&self, text: &str, confirm: &str) -> Result<(), String> {
        if let Some(e) = self.first_error(text) {
            return Err(e);
        }
        if text == confirm {
            Ok(())
        } else {
            Err("Passwords do not match".into())
        }
    }
}

/// How hard a password is to guess, from the character classes used, its length, and how many
/// different characters it has. A rough guide for the user, not a security guarantee.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Strength {
    /// Short, one class, repeated, or a password everybody tries first.
    Weak,
    /// Better than nothing.
    Fair,
    /// Good for most accounts.
    Good,
    /// Long and varied.
    Strong,
}

impl Strength {
    /// Rates `password`; the empty string is [`Weak`](Self::Weak).
    #[must_use]
    pub fn of(password: &str) -> Self {
        if password.is_empty() || is_common(password) {
            return Self::Weak;
        }
        let mut pool = 0.0_f64;
        for (has, size) in [
            (password.chars().any(char::is_lowercase), 26.0),
            (password.chars().any(char::is_uppercase), 26.0),
            (password.chars().any(|c| c.is_ascii_digit()), 10.0),
            (password.chars().any(is_symbol), 33.0),
        ] {
            if has {
                pool += size;
            }
        }
        let pool = pool.max(2.0);
        let len = password.chars().count();
        let mut seen: Vec<char> = password.chars().collect();
        seen.sort_unstable();
        seen.dedup();
        // Repeats add little: count a repeated character a quarter.
        let effective = seen.len() as f64 + (len - seen.len()) as f64 / 4.0;
        let bits = effective * pool.log2();
        if bits < 40.0 {
            Self::Weak
        } else if bits < 60.0 {
            Self::Fair
        } else if bits < 72.0 {
            Self::Good
        } else {
            Self::Strong
        }
    }

    /// How many of the four bars are filled.
    #[must_use]
    pub const fn bars(self) -> usize {
        match self {
            Self::Weak => 1,
            Self::Fair => 2,
            Self::Good => 3,
            Self::Strong => 4,
        }
    }
}

impl fmt::Display for Strength {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Weak => "Weak",
            Self::Fair => "Fair",
            Self::Good => "Good",
            Self::Strong => "Strong",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_report_their_messages_in_order() {
        let v = Validator::new()
            .rule(Rule::MinLen(4))
            .rule(Rule::Digit)
            .rule(Rule::Symbol);
        assert_eq!(
            v.check("ab"),
            [
                "At least 4 characters",
                "A digit",
                "A symbol such as ! or -"
            ]
        );
        assert!(v.is_valid("ab1-"));
    }

    #[test]
    fn length_counts_chars_not_bytes() {
        assert!(Rule::MinLen(3).check("日本語").is_none());
        assert!(Rule::MaxLen(2).check("日本語").is_some());
    }

    #[test]
    fn required_ignores_spaces_and_symbol_ignores_whitespace() {
        assert!(Rule::Required.check("   ").is_some());
        assert!(Rule::Symbol.check("a b").is_some());
        assert!(Rule::Symbol.check("a_b").is_none());
        assert!(Rule::NoWhitespace.check("a\tb").is_some());
    }

    #[test]
    fn custom_rules_work() {
        fn even(t: &str) -> Option<String> {
            (!t.len().is_multiple_of(2)).then(|| "Even length".to_owned())
        }
        assert_eq!(
            Validator::new().rule(Rule::Custom(even)).first_error("abc"),
            Some("Even length".into())
        );
    }

    #[test]
    fn presets_accept_good_and_refuse_bad_passwords() {
        assert!(Validator::password().is_valid("Correct-Horse-9"));
        assert!(!Validator::password().is_valid("password"));
        assert!(
            !Validator::password().is_valid("Passw0rd"),
            "a common password, however it is spelled"
        );
        assert!(Validator::password().is_valid("Sunny-Day-42"));
        assert!(
            !Validator::password_strict().is_valid("Short-1Aa"),
            "under 12 characters"
        );
        assert!(
            !Validator::password_strict().is_valid("Correct Horse 9"),
            "spaces"
        );
        assert!(Validator::password_strict().is_valid("Correct-Horse-99"));
    }

    #[test]
    fn confirmation_must_match() {
        let v = Validator::password();
        assert_eq!(
            v.check_confirmed("short", "short").unwrap_err(),
            "At least 8 characters"
        );
        assert!(
            v.check_confirmed("Correct-Horse-9", "Correct-Horse-9")
                .is_ok()
        );
        assert!(v.check_confirmed("Correct-Horse-9", "").is_err());
    }

    #[test]
    fn strength_grows_with_length_and_variety_and_penalises_repeats() {
        assert_eq!(Strength::of(""), Strength::Weak);
        assert_eq!(Strength::of("password"), Strength::Weak);
        assert_eq!(Strength::of("aaaaaaaaaaaa"), Strength::Weak);
        assert_eq!(Strength::of("abcdefgh"), Strength::Weak);
        assert!(Strength::of("Abcdefg1") >= Strength::Fair);
        assert_eq!(Strength::of("Correct-Horse-9"), Strength::Strong);
        assert!(Strength::of("Tr0ub4dor&3") > Strength::of("tr0ub4d"));
        assert_eq!(Strength::Good.bars(), 3);
        assert_eq!(Strength::Fair.to_string(), "Fair");
    }
}
