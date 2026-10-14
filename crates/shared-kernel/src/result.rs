use crate::DomainError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Result<T> {
    Ok(T),
    Err(Vec<DomainError>),
}

const NO_ERRORS: &[DomainError] = &[];

impl<T> Result<T> {
    pub fn ok(value: T) -> Self {
        Self::Ok(value)
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self::Err(vec![DomainError::new(message)])
    }

    pub fn fail(errors: Vec<DomainError>) -> Self {
        Self::Err(errors)
    }

    pub fn is_ok(&self) -> bool {
        matches!(self, Self::Ok(_))
    }

    pub fn is_err(&self) -> bool {
        matches!(self, Self::Err(_))
    }

    pub fn errors(&self) -> &[DomainError] {
        match self {
            Self::Ok(_) => NO_ERRORS,
            Self::Err(errors) => errors.as_slice(),
        }
    }

    /// Joins all error messages into a single `String` (useful for `TryFrom` adapters).
    pub fn errors_message(&self) -> String {
        self.errors()
            .iter()
            .map(|e| e.0.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Returns the value or panics with the joined error messages (for tests and infallible contexts).
    pub fn unwrap(self) -> T {
        match self {
            Self::Ok(value) => value,
            Self::Err(errors) => panic!(
                "called `Result::unwrap()` on an `Err` value: {}",
                errors
                    .iter()
                    .map(|e| e.0.as_str())
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        }
    }
}

impl<T> Result<T> {
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Result<U> {
        match self {
            Result::Ok(v) => Result::Ok(f(v)),
            Result::Err(errors) => Result::Err(errors),
        }
    }
}

pub fn combine_errors(results: &[Result<()>]) -> Vec<DomainError> {
    results
        .iter()
        .flat_map(|r| match r {
            Result::Err(errors) => errors.clone(),
            Result::Ok(_) => Vec::new(),
        })
        .collect()
}

pub fn combine2<T1, T2>(r1: Result<T1>, r2: Result<T2>) -> Result<(T1, T2)> {
    let mut errors = Vec::new();
    let v1 = match r1 {
        Result::Ok(v) => Some(v),
        Result::Err(e) => {
            errors.extend(e);
            None
        }
    };
    let v2 = match r2 {
        Result::Ok(v) => Some(v),
        Result::Err(e) => {
            errors.extend(e);
            None
        }
    };
    if !errors.is_empty() {
        return Result::Err(errors);
    }
    Result::Ok((v1.unwrap(), v2.unwrap()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ok_wraps_value() {
        let r: Result<i32> = Result::ok(2);
        assert!(r.is_ok());
        assert!(!r.is_err());
        assert_eq!(r.errors().len(), 0);
    }

    #[test]
    fn err_wraps_single_error() {
        let r: Result<()> = Result::err("boom");
        assert!(r.is_err());
        assert!(!r.is_ok());
        assert_eq!(r.errors().len(), 1);
        assert_eq!(r.errors_message(), "boom");
    }

    #[test]
    fn fail_wraps_error_list() {
        let r: Result<()> = Result::fail(vec![DomainError::new("e1"), DomainError::new("e2")]);
        assert!(r.is_err());
        assert_eq!(r.errors().len(), 2);
        assert_eq!(r.errors_message(), "e1; e2");
    }

    #[test]
    fn errors_on_ok_is_empty() {
        let r: Result<i32> = Result::ok(1);
        assert!(r.errors().is_empty());
        assert_eq!(r.errors_message(), "");
    }

    #[test]
    fn unwrap_returns_value() {
        let r: Result<i32> = Result::ok(42);
        assert_eq!(r.unwrap(), 42);
    }

    #[test]
    #[should_panic(expected = "called `Result::unwrap()` on an `Err` value: e1; e2")]
    fn unwrap_panics_with_joined_messages() {
        let r: Result<()> = Result::fail(vec![DomainError::new("e1"), DomainError::new("e2")]);
        r.unwrap();
    }

    #[test]
    fn maps_ok() {
        let r: Result<i32> = Result::ok(2);
        let mapped = r.map(|n| n + 1);
        assert!(matches!(mapped, Result::Ok(3)));
    }

    #[test]
    fn map_propagates_errors() {
        let r: Result<i32> = Result::err("boom");
        let mapped: Result<i32> = r.map(|n| n + 1);
        assert!(mapped.is_err());
        assert_eq!(mapped.errors_message(), "boom");
    }

    #[test]
    fn combine_aggregates_errors() {
        let r1: Result<()> = Result::err("e1");
        let r2: Result<()> = Result::err("e2");
        let errors = combine_errors(&[r1, r2]);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn combine_errors_skips_ok() {
        let r1: Result<()> = Result::ok(());
        let r2: Result<()> = Result::err("e2");
        let errors = combine_errors(&[r1, r2]);
        assert_eq!(errors.len(), 1);
    }

    #[test]
    fn combine2_ok_pairs_values() {
        let r1: Result<i32> = Result::ok(1);
        let r2: Result<&str> = Result::ok("a");
        let paired = combine2(r1, r2);
        assert!(paired.is_ok());
        assert_eq!(paired.unwrap(), (1, "a"));
    }

    #[test]
    fn combine2_aggregates_errors_from_both() {
        let r1: Result<i32> = Result::err("e1");
        let r2: Result<&str> = Result::err("e2");
        let paired = combine2(r1, r2);
        assert!(paired.is_err());
        assert_eq!(paired.errors_message(), "e1; e2");
    }

    #[test]
    fn combine2_partial_error_keeps_errors() {
        let r1: Result<i32> = Result::ok(1);
        let r2: Result<&str> = Result::err("e2");
        let paired: Result<(i32, &str)> = combine2(r1, r2);
        assert!(paired.is_err());
        assert_eq!(paired.errors().len(), 1);
    }
}
