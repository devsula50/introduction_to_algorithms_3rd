fn insertion_sort(input: &mut [i32]) {
    for j in 1..input.len() {
        let key = input[j];

        // Insert input[j] into the sorted sequence input[1..j-1]
        let mut i = j - 1;

        loop {
            if input[i] > key {
                input[i + 1] = input[i]; 

                if i == 0 {
                    input[i] = key;
                    break;
                }
                else { i -= 1; }

            } else {
                input[i + 1] = key;
                break;
            }
        }
    }
}

fn main() {
    let mut input = [5, 2, 4, 6, 1, 3];

    insertion_sort(&mut input);

    let mut flag = true;

    for i in 0..6 {
        if input[i] as usize != i + 1 { flag = false; }
    }
}
