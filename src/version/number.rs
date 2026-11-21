/// A version number extracted from a folder name, compared component-wise and numerically.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(Vec<u64>);

impl Version {
    /// Pull the version out of a folder name, or `None` when it holds no digits.
    pub fn parse(name: &str) -> Option<Self> {
        let mut parts = Vec::new();
        let mut current: Option<u64> = None;

        for ch in name.chars() {
            match ch.to_digit(10) {
                Some(digit) => {
                    let value = current.unwrap_or(0);
                    current = Some(value.saturating_mul(10).saturating_add(u64::from(digit)));
                }
                None => {
                    if let Some(value) = current.take() {
                        parts.push(value);
                    }
                }
            }
        }
        if let Some(value) = current {
            parts.push(value);
        }

        (!parts.is_empty()).then_some(Self(parts))
    }

    /// The numeric components, most significant first.
    pub fn parts(&self) -> &[u64] {
        &self.0
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = self.0.iter();
        if let Some(first) = parts.next() {
            write!(f, "{first}")?;
        }
        for part in parts {
            write!(f, ".{part}")?;
        }
        Ok(())
    }
}
