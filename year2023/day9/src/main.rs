mod domain;

use domain::ParsedLine;
use input;

fn main() {
    let input = input::get_input_lines();
    
    for line in input.lines() {
        let parsed_line = parse_line(line.to_owned());

        let extrapolated = parsed_line.extrapolated();
    }
}


fn parse_line(line: String) -> ParsedLine {
    let history = line.split(" ").map(|s| s.parse::<isize>().unwrap()).collect::<Vec<isize>>();

    ParsedLine::new(history)
}
