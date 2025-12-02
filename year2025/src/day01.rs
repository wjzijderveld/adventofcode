pub fn run() {
    let input = crate::input::get_input_lines("day01".to_string());
    let lines = input.lines();

    fn limit(current: i16) -> i16 {
        if current >= 0 && current <= 99 {
            return current;
        }

        if current > 99 {
            return current % 100;
        }

        return (current  % 100) + 100;
    }

    let mut current: i16 = 50;
    let mut zeros: usize = 0;
    for line in lines.clone() {
        let mut chars = line.chars();
        let direction = chars.nth(0).unwrap();
        let nr: i16 = limit(chars.as_str().parse().unwrap());

        current = limit(match direction {
            'L' => current - nr,
            'R' => current + nr,
            _ => panic!("invalid direction"),
        });
        println!("new current {}", current);

        if current == 0 {
            zeros = zeros + 1;
        }
    }
    println!("zeros: {}", zeros);
}
