fn main() {
    // let s = String::from("Boa noite Galeriiinha");
    // let pos = first_word(&s);
    // println!("{pos}");
}

// fn first_word(s: &String) -> usize {
//     let bytes = s.as_bytes();

//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return i
//         }
//     }

//     s.len();
// }

// fn slice_out_of_array(a: &[i32; 5]) -> [i32; 3] {
//     return a[1..3];
// }

#[cfg(test)]
mod tests {
    #[test]
    fn slice_out_of_array() {
        let a = [1, 2, 3, 4, 5];

        // TODO: Get a slice called `nice_slice` out of the array `a` so that the test passes.
        let nice_slice = &a[1..4];

        assert_eq!([2, 3, 4], nice_slice);
    }
}
