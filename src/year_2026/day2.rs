
use crate::common::parsing::read_one_string;

const STEPS: &str = "roygbv";

const OPTIMAL_STEP_ORDER: &str = "rvbgyo";

fn step_length(from: char, to:char) -> i32 {
    assert!(STEPS.contains(from));
    if !STEPS.contains(to) { return 0;}
    let from_index = STEPS.find(from).unwrap();
    let to_index = STEPS.find(to).unwrap();
    let diff = to_index as i32 - from_index as i32;
    if diff <= 0 {
        (diff + STEPS.len() as i32) as i32
    } else {
        diff as i32
    }
}

pub fn solve(source: Option<String>) -> (i32, i32) {
    let commands: Vec<char> = 
        read_one_string(source).chars()
        .filter(|c| STEPS.contains(*c)).collect();

    let mut part_1_current_step = 'r';
    let mut part_1_total_steps = 0;
    for command in commands.iter() {
        part_1_total_steps += step_length(part_1_current_step, *command);
        part_1_current_step = *command;
    }

    let mut part_2_commands = commands.clone();
    part_2_commands.sort_by_cached_key(|c| OPTIMAL_STEP_ORDER.find(*c).unwrap());

    let mut part_2_current_step = 'r';
    let mut part_2_total_steps = 0;
    for command in part_2_commands.iter() {
        part_2_total_steps += step_length(part_2_current_step, *command);
        part_2_current_step = *command;
    }

    (part_1_total_steps as i32, part_2_total_steps as i32)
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
        day: 2,
        single_example: false,
        single_test_data: true,
    };

    #[test]
    pub fn test_example_a() {
        let result = solution_a(Some(CONFIG.example_a_filename()));
        assert_eq!(result, 30);
    }

    #[test]
    pub fn test_test_a() {
        let result = solution_a(Some(CONFIG.test_a_filename()));
        assert_eq!(result, 3701);
    }

    #[test]
    pub fn test_example_b() {
        let result = solution_b(Some(CONFIG.example_b_filename()));
        assert_eq!(result, 103);
    }

    #[test]
    pub fn test_test_b() {
        let result = solution_b(Some(CONFIG.test_b_filename()));
        assert_eq!(result, 6091);
    }
}
