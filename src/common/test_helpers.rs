use std::fs;

pub struct TestDataConfig {
    pub year: usize,
    pub day: usize,
    pub single_example: bool,
    pub single_test_data: bool,
}

impl TestDataConfig {
    pub fn test_data_filenames(&self) -> (String, String, String, String) {
        (
            format!("data/{}/day{}a_example.txt", self.year, self.day).to_string(),
            if self.single_example {
                format!("data/{}/day{}a_example.txt", self.year, self.day).to_string()
            } else {
                format!("data/{}/day{}b_example.txt", self.year, self.day).to_string()
            },
            format!("inputs/{}/day{}a_test.txt", self.year, self.day).to_string(),
            if self.single_test_data {
                format!("inputs/{}/day{}a_test.txt", self.year, self.day).to_string()
            } else {
                format!("inputs/{}/day{}b_test.txt", self.year, self.day).to_string()
            },
        )
    }

    fn check(&self, path: &str) {
        let metadata = fs::metadata(path).unwrap_or_else(
            |_| {
                panic!("No such file: {}", path);
            }
        );
        assert!(metadata.is_file());
    }

    pub fn example_a_filename(&self) -> String {
        let path = self.test_data_filenames().0;
        self.check(&path);
        path
    }

    pub fn example_b_filename(&self) -> String {
        let path = self.test_data_filenames().1;
        self.check(&path);
        path
    }

    pub fn test_a_filename(&self) -> String {
        let path = self.test_data_filenames().2;
        self.check(&path);
        path
    }

    pub fn test_b_filename(&self) -> String {
        let path = self.test_data_filenames().3;
        self.check(&path);
        path
    }
}
