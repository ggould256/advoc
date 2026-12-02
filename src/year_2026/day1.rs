use std::collections::HashMap;

use regex::Regex;

use crate::common::parsing::read_regex_records;

fn read_input(source: Option<String>) -> Vec<u32> {
    let regex = Regex::new(r"(\d*)");
    let records = read_regex_records(source, regex.unwrap());
    let mut result: Vec<u32> = vec![];
    for record in records {
        assert_eq!(record.len(), 2);
        if record[0] == "" {break;}
        result.push(record[1].parse::<u32>().unwrap());
    }
    result
}

pub fn solve(source: Option<String>) -> (i32, i32) {
    let records = read_input(source);
    let counts: HashMap<u32, u32> = records.iter().fold(HashMap::new(), |mut acc, &x| {
        *acc.entry(x).or_insert(0) += 1;
        acc
    });
    let mut sorted_by_count: Vec<(&u32, &u32)> = counts.iter().collect::<Vec<_>>();
    sorted_by_count.sort_by({
        |a, b| b.1.cmp(a.1)
    });
    assert!(sorted_by_count.len() >= 3);
    let top_three_prod: i32 = sorted_by_count.iter().take(3).map(|(k, _v)| **k as i32).product();
    let bottom_three_prod: i32 = sorted_by_count.iter().rev().take(3).map(|(k, _v)| **k as i32).product();
    (top_three_prod, bottom_three_prod)
}

pub fn solution_a(source: Option<String>) -> i64 {
    solve(source).0 as i64
}

pub fn solution_b(source: Option<String>) -> i64 {
    solve(source).1 as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_helpers::TestDataConfig;

    const CONFIG: TestDataConfig = TestDataConfig {
        year: 2026,
        day: 1,
        single_example: true,
        single_test_data: true,
    };

    #[test]
    pub fn test_example_a() {
        let result = solution_a(Some(CONFIG.example_a_filename()));
        assert_eq!(result, 186276);
    }

    #[test]
    pub fn test_example_b() {
        let result = solution_b(Some(CONFIG.example_b_filename()));
        assert_eq!(result, 193050);
    }

    #[test]
    pub fn test_test_a() {
        let result = solution_a(Some(CONFIG.test_a_filename()));
        assert_eq!(result, 20065374);
    }

    #[test]
    pub fn test_test_b() {
        let result = solution_b(Some(CONFIG.test_b_filename()));
        assert_eq!(result, 226130328);
    }
}
