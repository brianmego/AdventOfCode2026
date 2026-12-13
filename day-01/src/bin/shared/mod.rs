#![allow(dead_code)]
use std::collections::HashMap;

#[cfg(test)]
pub const PUZZLE_INPUT: &str = include_str!("../../data/sample_input.txt");

#[cfg(not(test))]
pub const PUZZLE_INPUT: &str = include_str!("../../data/puzzle_input.txt");

#[derive(PartialEq, Eq, Clone, Debug)]
pub struct InstructionSet(Vec<usize>);

impl From<&str> for InstructionSet {
    fn from(value: &str) -> Self {
        Self(value.lines().map(|id| id.parse().unwrap()).collect())
    }
}

impl InstructionSet {
    fn most_common_ids(&self, count: u8) -> Vec<usize> {
        let mut map = HashMap::new();
        for i in &self.0 {
            map.entry(i).and_modify(|c| *c += 1).or_insert(0);
        }
        let mut count_vec: Vec<_> = map.iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(a.1));
        count_vec[..count.into()]
            .iter()
            .map(|(k, _)| ***k)
            .collect()
    }

    fn least_common_ids(&self, count: u8) -> Vec<usize> {
        let mut map = HashMap::new();
        for i in &self.0 {
            map.entry(i).and_modify(|c| *c += 1).or_insert(0);
        }
        let mut count_vec: Vec<_> = map.iter().collect();
        count_vec.sort_by(|a, b| b.1.cmp(a.1));
        count_vec[count_vec.len() - count as usize..count_vec.len()]
            .iter()
            .map(|(k, _)| ***k)
            .collect()
    }

    pub fn most_common_product(&self, count: u8) -> usize {
        self.most_common_ids(count).iter().product()
    }

    pub fn least_common_product(&self, count: u8) -> usize {
        self.least_common_ids(count).iter().product()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_input() {
        let inp: InstructionSet = PUZZLE_INPUT.into();
        assert_eq!(inp.0.len(), 21)
    }

    #[test]
    fn test_most_common_ids() {
        let inp: InstructionSet = PUZZLE_INPUT.into();
        let actual = inp.most_common_ids(3);
        assert_eq!(actual, vec![57, 43, 76])
    }

    #[test]
    fn test_least_common_ids() {
        let inp: InstructionSet = PUZZLE_INPUT.into();
        let actual = inp.least_common_ids(3);
        assert_eq!(actual, vec![78, 45, 55])
    }

    #[test]
    fn test_most_common_product() {
        let inp: InstructionSet = PUZZLE_INPUT.into();
        let actual = inp.most_common_product(3);
        assert_eq!(actual, 186276);
    }

    #[test]
    fn test_least_common_product() {
        let inp: InstructionSet = PUZZLE_INPUT.into();
        let actual = inp.least_common_product(3);
        assert_eq!(actual, 193050);
    }
}
