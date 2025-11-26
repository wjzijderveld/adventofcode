pub(crate) struct ParsedLine {
    length: usize,
    history: Vec<isize>,
}

impl ParsedLine {
    pub(crate) fn new(history: Vec<isize>) -> Self {
        ParsedLine{
            length: history.len(),
            history,
        }
    }

    pub(crate) fn extrapolated(&self) -> isize {
        println!("extrapolating {:?}", self.history);
        loop {
            let history = self.history.clone();
            self.diffs(history);
            break;
        }

        0
    }

    fn diffs(&self, history: Vec<isize>) -> Vec<isize> {
        vec![]
    }
}
