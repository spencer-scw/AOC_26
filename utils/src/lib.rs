pub trait Parse {
    fn int_per_line(self) -> Vec<i64>;
}

impl Parse for std::str::Lines<'_> {
    fn int_per_line(self) -> Vec<i64> {
        self.map(|line| line.parse::<i64>().unwrap()).collect()
    }
}

pub fn report_time(timer: std::time::Instant) {
    let elapsed = timer.elapsed();
    println!("Ran in {:?}", elapsed);
}
