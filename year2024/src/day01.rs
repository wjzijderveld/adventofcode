pub mod day01 {
    use crate::input::get_input_lines;

    pub fn run() {
        let input = get_input_lines("day01".to_string());
        let lines = input.lines();

        let mut left = Vec::new();
        let mut right = Vec::new();
        for line in lines.clone() {
            let mut iter = line.split_whitespace().take(2);
            let l: usize = iter.next().unwrap().parse().unwrap();
            let r: usize = iter.next().unwrap().parse().unwrap();
            left.push(l);
            right.push(r);
        }

        if left.len() != right.len() {
            panic!("Mismatched lengths: {} != {}", left.len(), right.len());
        }

        left.sort();
        right.sort();

        let mut total_similarity = 0;
        let mut right_index = 0;
        for x in 0..left.len() {
            let i = left[x];
            // skip all smaller numbers
            while right_index < right.len() && right[right_index] < i { right_index += 1; }

            let original_index= right_index;
            let mut similarity = 0;
            while right[right_index] == i {
                similarity = similarity + i;
                right_index += 1;
            }
            total_similarity = total_similarity + similarity;
            // reset right index if next left number is the same
            if x < left.len() - 1 && left[x+1] == i {
                right_index = original_index;
            }
        }

        println!("Total similarity: {}", total_similarity);
    }
}
