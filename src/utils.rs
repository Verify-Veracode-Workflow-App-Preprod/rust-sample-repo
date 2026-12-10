use std::collections::HashMap;

/// String utilities
pub struct StringUtils;

impl StringUtils {
    pub fn reverse(s: &str) -> String {
        s.chars().rev().collect()
    }

    pub fn to_uppercase(s: &str) -> String {
        s.to_uppercase()
    }

    pub fn to_lowercase(s: &str) -> String {
        s.to_lowercase()
    }

    pub fn word_count(s: &str) -> usize {
        s.split_whitespace().count()
    }

    pub fn capitalize(s: &str) -> String {
        let mut chars = s.chars();
        match chars.next() {
            None => String::new(),
            Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        }
    }
}

/// Array/Vector utilities
pub struct ArrayUtils;

impl ArrayUtils {
    pub fn sum(arr: &[i32]) -> i32 {
        arr.iter().sum()
    }

    pub fn average(arr: &[i32]) -> f64 {
        if arr.is_empty() {
            return 0.0;
        }
        Self::sum(arr) as f64 / arr.len() as f64
    }

    pub fn max(arr: &[i32]) -> Option<i32> {
        arr.iter().copied().max()
    }

    pub fn min(arr: &[i32]) -> Option<i32> {
        arr.iter().copied().min()
    }

    pub fn unique(arr: &[i32]) -> Vec<i32> {
        let mut result: Vec<i32> = arr.to_vec();
        result.sort();
        result.dedup();
        result
    }
}

/// Frequency counter for elements
pub fn count_frequency<T: Eq + std::hash::Hash + Clone>(items: &[T]) -> HashMap<T, usize> {
    let mut freq = HashMap::new();
    for item in items {
        *freq.entry(item.clone()).or_insert(0) += 1;
    }
    freq
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reverse() {
        assert_eq!(StringUtils::reverse("hello"), "olleh");
    }

    #[test]
    fn test_capitalize() {
        assert_eq!(StringUtils::capitalize("rust"), "Rust");
    }

    #[test]
    fn test_word_count() {
        assert_eq!(StringUtils::word_count("hello world rust"), 3);
    }

    #[test]
    fn test_sum() {
        assert_eq!(ArrayUtils::sum(&[1, 2, 3, 4]), 10);
    }

    #[test]
    fn test_average() {
        assert_eq!(ArrayUtils::average(&[1, 2, 3, 4]), 2.5);
    }

    #[test]
    fn test_max() {
        assert_eq!(ArrayUtils::max(&[1, 5, 3, 2]), Some(5));
    }

    #[test]
    fn test_unique() {
        assert_eq!(ArrayUtils::unique(&[3, 1, 2, 1, 3]), vec![1, 2, 3]);
    }
}
