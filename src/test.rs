fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn test() {
    let mut number = 10;
    loop {
        number += 1;
        if (number == 10) {
            break;
        }
    }

    for number in 1..4 {
        println("{}!", number);
    }
}

struct User {
    username: String,
    email: String,
    sign_in_count: u64,
    active: bool,
}
