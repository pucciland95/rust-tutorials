fn main() {
    println!("Hello, world!");
    let res = another_function(42, 31);
    println!("Result is: {res}!");
}

fn another_function(x: i32, y: u64) -> i32 {
    println!("SWAG with x={}", x);
    println!("SWAG with x={x}");
    5
}