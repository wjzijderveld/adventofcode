pub mod day01 {
    use crate::input::get_input_lines;

    pub fn run() {
        let input = get_input_lines("day01".to_string());
        let lines = input.lines();

        let mut left = Vec::new();
        let mut right = Vec::new();
        for line in lines.clone() {
            let mut iter = line.split_whitespace().take(2);
            let l: u64 = iter.next().unwrap().parse().unwrap();
            let r: u64 = iter.next().unwrap().parse().unwrap();
            left.push(l);
            right.push(r);
        }

        if left.len() != right.len() {
            panic!("Mismatched lengths: {} != {}", left.len(), right.len());
        }

        left.sort();
        right.sort();

        let mut total_diff = 0;
        for i in 0..left.len() {
            total_diff = total_diff + left[i].abs_diff(right[i]);
        }

        println!("Total difference: {}", total_diff);
    }
}
