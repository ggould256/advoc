
use log::debug;

use num::abs;
use regex::Regex;

use crate::common::grid_board::Xy;
use crate::common::parsing::read_regex_records;

fn read_input(source: Option<String>) -> Vec<Xy> {
    let re = Regex::new(r"(\d+),(\d+)").unwrap();
    let point_records = read_regex_records(source, re);
    let mut result: Vec<Xy> = Vec::new();
    for record_strings in point_records {
        assert_eq!(record_strings.len(), 3);
        let record: Xy = Xy::new(
            record_strings[1].parse::<i64>().unwrap(),
            record_strings[2].parse::<i64>().unwrap(),
        );
        result.push(record);
    }
    debug!("Read {} points", result.len());
    result
}

fn area(a: Xy, b:Xy) -> i64 {
    let diff = a - b;
    (abs(diff[0]) + 1) * (abs(diff[1]) + 1)
}

pub fn solution_a(source: Option<String>) -> i64 {
    let points = read_input(source);
    let mut best_area= 0;
    for &from in &points { for &to in &points { if area(from, to) > best_area { best_area = area(from, to); } }}
    best_area
}

pub fn solution_b(_: Option<String>) -> i64 {
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    use const_format::concatcp;
    use log::info;
    use std::fs::File;

    const DAY: &str = "9";
    const EXAMPLE_A_DATA: &str = concatcp!("data/2025/day", DAY, "a_example.txt");
    const EXAMPLE_B_DATA: &str = concatcp!("data/2025/day", DAY, "a_example.txt");
    const INPUT_A_DATA: &str = concatcp!("inputs/2025/day", DAY, "_test.txt");
    const INPUT_B_DATA: &str = concatcp!("inputs/2025/day", DAY, "_test.txt");

    #[test]
    #[ignore = "This module is incomplete and does not pass."]
    fn test_example() {
        assert_eq!(solution_a(Some(EXAMPLE_A_DATA.to_string())), 40);
    }

    #[test]
    #[ignore = "This module is incomplete and does not pass."]
    fn test_test_a() {
        if File::open(INPUT_A_DATA).is_err() {
            info!("Skipping test that requires input not in repository");
            return;
        }
        assert_eq!(solution_a(Some(INPUT_A_DATA.to_string())), 123234);
    }

    #[test]
    #[ignore = "This module is incomplete and does not pass."]
    fn test_example_b() {
        assert_eq!(solution_b(Some(EXAMPLE_B_DATA.to_string())), 25272);
    }

    #[test]
    #[ignore = "This module is incomplete and does not pass."]
    fn test_test_b() {
        if File::open(INPUT_B_DATA).is_err() {
            info!("Skipping test that requires input not in repository");
            return;
        }
        assert_eq!(solution_b(Some(INPUT_B_DATA.to_string())), 9259958565);
    }
}
