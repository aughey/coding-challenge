// read data from stdin
// for each line
//    decide what if that line matches some pattern
//         for each char in that line
//                  keep track of stuff/state

use coding_challenge::ValidChar;

pub fn process_line(line: &str) -> Result<bool, String> {
    let chars = line.chars();

    let mut abc_count = 0usize;
    let mut xyz_count = 0usize;

    for ch in chars {
        match ValidChar::try_from(ch)? {
            ValidChar::Abc(_) => abc_count += 1,
            ValidChar::Xyz(_) => xyz_count += 1
        }
    }

    Ok(abc_count == xyz_count)
}

pub fn process_line2(line: &str) -> Result<bool, String> {
    let chars = line.chars();

    let mut abc_count = 0usize;
    let mut xyz_count = 0usize;

    for ch in chars {
        match ch {
            'a' | 'b' | 'c' => abc_count += 1,
            'x' | 'y' | 'z' => xyz_count += 1,
            _ => return Err(format!("bad ch {ch}"))
        }
    }

    Ok(abc_count == xyz_count)
}


fn main() -> Result<(), String> {
    let lines_to_process = std::io::stdin().lines();

    for line in lines_to_process {
        let line = line.map_err(|e| format!("Error reading from stdin: {e:?}"))?;
        let matches = process_line(&line)?;
        println!("{}", if matches { "True" } else { "False" });
    }

    Ok(())
}
