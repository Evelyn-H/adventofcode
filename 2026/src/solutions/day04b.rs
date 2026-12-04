const MISSING: char = '?';

pub fn solve(input: &str) -> String {
    // ezpz, basically exactly the same as the previous day
    // except we read the input as one long barcode and therefore also don't iterate over barcodes
    let barcode: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();

    // even on the long barcode we're still finishing in ~100ms, but that feels excessive.
    // i suspect it's largely because of all the collect_vec we're doing.
    // it's a lot of unecessary allocation and iterator shenanigans...
    // so let's use the same core strategy, but just write the imperative loop ourself
    // turns out this gets us well below 1ms! much better ^^
    // also arguably cleaner :p

    let check_length = |barcode: &[char], length: usize| {
        // calculate total number of rows to check
        let rows = barcode.len() / length + if barcode.len() % length > 0 { 1 } else { 0 };
        // then check each row to see if there's a conflict
        for col in 0..length {
            // to keep track of potential conflicts
            let mut instruction: Option<char> = None;
            for row in 0..rows {
                let code = barcode.get(col + row * length).filter(|c| **c != MISSING);
                if let Some(code) = code {
                    if let Some(i) = instruction
                        && i != *code
                    {
                        // we found a conflict, this length program is too short
                        return false;
                    } else {
                        // remember this code to see if the rest of the column stays valid
                        instruction = Some(*code);
                    }
                }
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
