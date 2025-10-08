fn main() {
    println!("Hello, javad shabani. Below are several `for`-loop examples in Rust:");

    // 1) Range (exclusive)
    println!("\n1) Range exclusive 0..5:");
    for i in 0..5 {
        println!("i = {}", i);
    }

    // 2) Inclusive range
    println!("\n2) Inclusive range 1..=5:");
    for i in 1..=5 {
        println!("i = {}", i);
    }

    // 3) Iterate over an array/slice (by reference)
    let arr = [10, 20, 30];
    println!("\n3) Iterate slice by reference:");
    for &x in &arr {
        println!("value = {}", x);
    }

    // 4) enumerate() to get index and value
    let v = vec!["a", "b", "c"];
    println!("\n4) enumerate() over a Vec:");
    for (i, val) in v.iter().enumerate() {
        println!("index {}: {}", i, val);
    }

    // 5) Mutable iteration with iter_mut()
    let mut nums = vec![1, 2, 3];
    for n in nums.iter_mut() {
        *n *= 2; // double each element
    }
    println!("\n5) After iter_mut() doubled: {:?}", nums);

    // 6) into_iter() consumes the collection
    println!("\n6) into_iter() consumes the Vec:");
    let v2 = vec![100, 200, 300];
    for n in v2.into_iter() {
        println!("{}", n);
    }

    // 7) step_by on ranges (step_by requires a usize step)
    println!("\n7) step_by(2) over 0..10:");
    for i in (0..10).step_by(2) {
        print!("{} ", i);
    }
    println!();

    // 8) Labeled loops and break/continue
    println!("\n8) Labeled loops with break/continue:");
    'outer: for i in 0..3 {
        for j in 0..5 {
            if j == 3 {
                println!("breaking outer at i={}", i);
                break 'outer; // breaks the outer loop
            }
            if j % 2 == 0 {
                continue; // skip even j values
            }
            println!("i={}, j={}", i, j);
        }
    }

    // 9) Use an iterator with take() to mimic a counted loop from an infinite iterator
    println!("\n9) for with iterator.take(3):");
    for x in (0..).take(3) {
        println!("{}", x);
    }

    println!("\nDone with for-loop examples.");
}
