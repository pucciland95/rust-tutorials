use std::io;

fn main() {
    let truncated = 5/3;
    println!("Truncated division {truncated}");

    let tuple_type = (1, 2, "woha");
    let (_v1, _v2, v_string) = tuple_type;

    println!("Tuple: {v_string}");

    let mut x = tuple_type;
    println!("x.v1= {}, x.v2= {}", x.0, x.1);

    x.0 += 5;
    println!("x.v1= {}, x.v2= {}", x.0, x.1);


    let y_array: [i32; 5] = [1, 2, 3, 4, 5];
    let _concise_array = [3; 5];

    let mut index = String::new();

    io::stdin()
        .read_line(&mut index)
        .expect("Failed to read a line");

    let index: usize = index
        .trim()
        .parse()
        .expect("Index entered was not a number");

    let elem = y_array[index];
    println!("Requested element is {elem}");

}
