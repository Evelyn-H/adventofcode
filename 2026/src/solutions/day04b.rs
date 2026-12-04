use itertools::Itertools;

const MISSING: char = '?';

pub fn solve(input: &str) -> String {
    // ezpz, basically exactly the same as the previous day
    // except we read the input as one long barcode and therefore also don't iterate over barcodes
    // all the processing is identical
    let barcode: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();

    // the intuition here is that after chunking the barcode, we put the chunks underneath each other
    // and then check each column for conflicts. if there are none then a program of this length exists
    let check_length = |barcode: &[char], program_length: usize| {
        // println!("checking length {program_length}");

        // chunk barcode based on the given length
        let chunks = barcode
            .chunks(program_length)
            .map(|chunk| {
                chunk
                    .into_iter()
                    .pad_using(program_length, |_| &MISSING)
                    .collect_vec()
            })
            .collect_vec();

        // and then flip our perspective to columns instead
        let cols = (0..program_length)
            .map(|i| chunks.iter().map(|c| c[i]).collect_vec())
            .collect_vec();

        // then we just filter out and ? and see if there's more than one unique element left
        // if so, a program of this length cannot exist so we can exit early
        for col in cols {
            // println!("col: {col:?}");
            let unique = col.iter().filter(|&&&c| c != MISSING).unique().count();
            if unique > 1 {
                return false;
            }
        }
        true
    };

    let check_barcode = |barcode: &[char]| -> usize {
        for len in 1..barcode.len() {
            if check_length(&barcode, len) {
                return len;
            }
        }
        barcode.len()
    };

    check_barcode(&barcode).to_string()
}
