use std::{env, time::Duration};

use runner::day;
use shared::{parse::Parsable, *};
use std::panic;

extern crate shared;

fn main() {
    let args: Vec<String> = env::args().collect();

    if let Some(arg) = args.last()
        && let Result::Ok(i) = arg.parse::<u32>()
    {
        let (function, input, id) = day(i);
        let day = id.bytes().next_number().unwrap();

        let result = panic::catch_unwind(|| execute(function, input, id, day_name(day)));

        match result {
            Ok(_) => (),
            Err(_) => {
                println!("Day {} failed", day);
            }
        }
    } else {
        let mut time: Duration = Duration::new(0, 0);
        for i in 1..=50 {
            let (function, input, id) = day(i);
            let day = id.bytes().next_number().unwrap();

            let result = panic::catch_unwind(|| execute(function, input, id, day_name(day)));

            match result {
                Ok(duration) => time += duration,
                Err(_) => {
                    println!("Day {} failed", day);
                }
            }
        }
        total(time);
    }
}
